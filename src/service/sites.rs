use std::sync::Arc;
use regex::Regex;
use sqlx::PgPool;
use thiserror::Error;
use uuid::Uuid;
use crate::model::{
	SiteCreateReq, SiteDetailsRow, SiteInsertParams, SiteRow, SiteUpdateParams, SiteUpdateReq,
};
use crate::repository::{
	delete_site, find_all_sites, find_site_by_uuid, insert_site, update_site, SiteRepositoryError,
};
use super::{FileService, PageService, PageServiceError};

#[derive(Debug, Error)]
pub enum SiteServiceError {
	#[error(transparent)]
	SiteRepositoryError(SiteRepositoryError),

	#[error("Site with uuid={0} not found")]
	SiteNotFound(Uuid),

	#[error("Site with domain={0:?} already exists")]
	DomainExists(String),

	#[error("Invalid domain: {0}")]
	InvalidDomain(String),

	#[error("Invalid Google Tag Id: {0}")]
	InvalidGoogleTagId(String),

	#[error("Invalid site fallback language: {0}")]
	InvalidFallbackLang(String),

	#[error("Favicon file not found")]
	FaviconNotFound,

	#[error("Invalid not found path")]
	InvalidNotFoundPath,
}

impl From<SiteRepositoryError> for SiteServiceError {
	fn from(err: SiteRepositoryError) -> Self {
		match err {
			SiteRepositoryError::UuidNotFound(uuid) => SiteServiceError::SiteNotFound(uuid),
			SiteRepositoryError::DomainExists(domain) => SiteServiceError::DomainExists(domain),
			SiteRepositoryError::FaviconFileNotFound => SiteServiceError::FaviconNotFound,
			_ => SiteServiceError::SiteRepositoryError(err),
		}
	}
}

pub struct SiteService {
	pool: PgPool,
	files: Arc<FileService>,
	pages: Arc<PageService>,
	domain_pattern: Regex,
	google_tag_id_pattern: Regex,
}

impl SiteService {
	pub fn new(pool: PgPool, files: Arc<FileService>, pages: Arc<PageService>) -> Arc<Self> {
		let domain_pattern =
			Regex::new("^[a-zA-Z0-9.-]+(:[0-9]+)?$").expect("Unable to compile domain pattern");
		let google_tag_id_pattern =
			Regex::new("^G-[A-Z0-9]+$").expect("Unable to compile Google Tag ID pattern");

		Arc::new(Self {
			pool,
			files,
			pages,
			domain_pattern,
			google_tag_id_pattern,
		})
	}

	pub async fn find_all(&self) -> Result<Vec<SiteRow>, SiteServiceError> {
		let rows = find_all_sites(&self.pool).await?;
		Ok(rows)
	}

	pub async fn find_details(&self, uuid: Uuid) -> Result<SiteDetailsRow, SiteServiceError> {
		let row = find_site_by_uuid(&self.pool, uuid).await?;
		row.ok_or(SiteServiceError::SiteNotFound(uuid))
	}

	fn normalize_domain(&self, domain: &str) -> Result<String, SiteServiceError> {
		let domain = domain.trim();
		if !self.domain_pattern.is_match(domain) {
			return Err(SiteServiceError::InvalidDomain(domain.into()));
		}
		Ok(domain.to_ascii_lowercase())
	}

	fn normalize_fallback_lang(
		&self,
		lang: Option<&str>,
	) -> Result<Option<String>, SiteServiceError> {
		match self.pages.normalize_lang(lang) {
			Ok(lang) => Ok(lang),
			Err(PageServiceError::InvalidLang(lang)) => {
				Err(SiteServiceError::InvalidFallbackLang(lang))
			}
			Err(_) => unreachable!(),
		}
	}

	fn normalize_google_tag_id<'a>(
		&self,
		id: Option<&'a str>,
	) -> Result<Option<&'a str>, SiteServiceError> {
		let Some(id) = id else { return Ok(None) };
		let id = id.trim();
		if id.is_empty() {
			return Ok(None);
		};
		if !self.google_tag_id_pattern.is_match(id) {
			return Err(SiteServiceError::InvalidGoogleTagId(id.into()));
		}
		Ok(Some(id))
	}

	fn normalize_not_found_path<'a>(
		&self,
		path: Option<&'a str>,
	) -> Result<Option<&'a str>, SiteServiceError> {
		let Some(path) = path else { return Ok(None) };
		let path = path.trim();
		if path.is_empty() {
			return Ok(None);
		}
		let path = self
			.pages
			.normalize_path(path)
			.map_err(|_| SiteServiceError::InvalidNotFoundPath)?;
		Ok(Some(path))
	}

	pub async fn create(&self, req: SiteCreateReq) -> Result<SiteDetailsRow, SiteServiceError> {
		let domain = self.normalize_domain(&req.domain)?;
		let fallback_lang = self.normalize_fallback_lang(req.fallback_lang.as_deref())?;
		let google_tag_id = self.normalize_google_tag_id(req.google_tag_id.as_deref())?;
		let favicon_url = req
			.favicon_url
			.as_deref()
			.map(str::trim)
			.filter(|s| !s.is_empty());
		let favicon_file_uuid = favicon_url.and_then(|s| self.files.extract_file_uuid(s));
		let not_found_path = self.normalize_not_found_path(req.not_found_path.as_deref())?;
		let row = insert_site(
			&self.pool,
			SiteInsertParams {
				domain: &domain,
				fallback_lang: fallback_lang.as_deref(),
				google_tag_id,
				privacy_policy_url: req
					.privacy_policy_url
					.as_deref()
					.map(str::trim)
					.filter(|s| !s.is_empty()),
				favicon_url,
				favicon_file_uuid,
				not_found_path,
				sitemap_enabled: req.sitemap_enabled,
			},
		)
		.await?;
		Ok(row)
	}

	pub async fn update(
		&self,
		uuid: Uuid,
		req: SiteUpdateReq,
	) -> Result<SiteDetailsRow, SiteServiceError> {
		let domain = self.normalize_domain(&req.domain)?;
		let fallback_lang = self.normalize_fallback_lang(req.fallback_lang.as_deref())?;
		let google_tag_id = self.normalize_google_tag_id(req.google_tag_id.as_deref())?;
		let favicon_url = req
			.favicon_url
			.as_deref()
			.map(str::trim)
			.filter(|s| !s.is_empty());
		let favicon_file_uuid = favicon_url.and_then(|s| self.files.extract_file_uuid(s));
		let not_found_path = self.normalize_not_found_path(req.not_found_path.as_deref())?;
		let row = update_site(
			&self.pool,
			uuid,
			SiteUpdateParams {
				domain: &domain,
				fallback_lang: fallback_lang.as_deref(),
				google_tag_id,
				privacy_policy_url: req
					.privacy_policy_url
					.as_deref()
					.map(str::trim)
					.filter(|s| !s.is_empty()),
				favicon_url,
				favicon_file_uuid,
				not_found_path,
				sitemap_enabled: req.sitemap_enabled,
			},
		)
		.await?;
		Ok(row)
	}

	pub async fn delete(&self, uuid: Uuid) -> Result<(), SiteServiceError> {
		delete_site(&self.pool, uuid).await?;
		Ok(())
	}
}

#[cfg(test)]
#[path = "sites_tests.rs"]
mod tests;
