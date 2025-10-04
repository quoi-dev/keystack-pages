use std::sync::Arc;
use regex::Regex;
use sqlx::PgPool;
use thiserror::Error;
use uuid::Uuid;
use crate::model::{
	PageCreateReq, PageDetailsRow, PageInsertParams, PageRow, PageUpdateParams, PageUpdateReq,
};
use crate::repository::{
	delete_page, delete_unused_page_files, find_page_details_by_domain_path_and_lang,
	find_page_by_uuid, find_pages_by_site_uuid, insert_page, insert_page_files, update_page,
	update_page_published_at, PageFilesRepositoryError, PageRepositoryError,
	find_all_page_details_by_domain_and_path, find_all_page_langs,
};
use crate::service::FileService;

#[derive(Debug, Error)]
pub enum PageServiceError {
	#[error(transparent)]
	Sqlx(#[from] sqlx::Error),

	#[error(transparent)]
	PageRepositoryError(PageRepositoryError),

	#[error(transparent)]
	PageFilesRepositoryError(#[from] PageFilesRepositoryError),

	#[error("Page with uuid={0} not found")]
	PageNotFound(Uuid),

	#[error("Site with uuid={0} not found")]
	SiteNotFound(Uuid),

	#[error("Page with site_uuid={0}, path={1:?} and lang {2:?} already exists")]
	PathExists(Uuid, String, Option<String>),

	#[error("Page with domain {0:?}, path {1:?} and lang {2:?} not found")]
	SitePathNotFound(String, String, Option<String>),

	#[error("Invalid page path: {0}")]
	InvalidPath(String),

	#[error("Invalid page language: {0}")]
	InvalidLang(String),
}

impl From<PageRepositoryError> for PageServiceError {
	fn from(err: PageRepositoryError) -> Self {
		match err {
			PageRepositoryError::UuidNotFound(uuid) => PageServiceError::PageNotFound(uuid),
			PageRepositoryError::SiteUuidNotFound(site_uuid) => {
				PageServiceError::SiteNotFound(site_uuid)
			}
			PageRepositoryError::PathExists(site_uuid, path, lang) => {
				PageServiceError::PathExists(site_uuid, path, lang)
			}
			PageRepositoryError::SitePathNotFound(domain, path, lang) => {
				PageServiceError::SitePathNotFound(domain, path, lang)
			}
			_ => PageServiceError::PageRepositoryError(err),
		}
	}
}

pub struct PageService {
	pool: PgPool,
	files: Arc<FileService>,
	path_pattern: Regex,
	lang_pattern: Regex,
}

impl PageService {
	pub fn new(pool: PgPool, files: Arc<FileService>) -> Arc<Self> {
		let path_pattern = Regex::new("^/.*$").expect("Unable to compile page path pattern");
		let lang_pattern = Regex::new("^[^/]+$").expect("Unable to compile page language pattern");

		Arc::new(Self {
			pool,
			files,
			path_pattern,
			lang_pattern,
		})
	}

	pub fn normalize_path<'a>(&self, path: &'a str) -> Result<&'a str, PageServiceError> {
		let path = path.trim();
		if !self.path_pattern.is_match(path) {
			return Err(PageServiceError::InvalidPath(path.into()));
		}
		Ok(path)
	}

	pub fn normalize_lang<'a>(
		&self,
		lang: Option<&'a str>,
	) -> Result<Option<&'a str>, PageServiceError> {
		let Some(lang) = lang else { return Ok(None) };
		let lang = lang.trim();
		if lang.is_empty() {
			return Ok(None);
		}
		if !self.lang_pattern.is_match(lang) {
			return Err(PageServiceError::InvalidLang(lang.into()));
		}
		Ok(Some(lang))
	}

	pub async fn find_all_by_site_uuid(
		&self,
		site_uuid: Uuid,
	) -> Result<Vec<PageRow>, PageServiceError> {
		let rows = find_pages_by_site_uuid(&self.pool, site_uuid).await?;
		Ok(rows)
	}

	pub async fn find_details(&self, uuid: Uuid) -> Result<PageDetailsRow, PageServiceError> {
		let row = find_page_by_uuid(&self.pool, uuid).await?;
		row.ok_or(PageServiceError::PageNotFound(uuid))
	}

	pub async fn find_details_by_domain_path_and_lang(
		&self,
		domain: &str,
		path: &str,
		lang: Option<&str>,
	) -> Result<PageDetailsRow, PageServiceError> {
		let mut tx = self.pool.begin().await?;
		let mut row =
			find_page_details_by_domain_path_and_lang(&mut *tx, domain, path, lang).await?;
		row.available_langs = find_all_page_langs(&mut *tx, row.site_uuid, &row.path).await?;
		Ok(row)
	}

	pub async fn find_all_details_by_domain_and_path(
		&self,
		domain: &str,
		path: &str,
	) -> Result<Vec<PageDetailsRow>, PageServiceError> {
		let mut rows = find_all_page_details_by_domain_and_path(&self.pool, domain, path).await?;
		let langs: Vec<_> = rows.iter().map(|row| row.lang.clone()).collect();
		for row in &mut rows {
			row.available_langs = langs.clone();
		}
		Ok(rows)
	}

	pub async fn create(&self, req: PageCreateReq) -> Result<PageDetailsRow, PageServiceError> {
		let path = self.normalize_path(&req.path)?;
		let lang = self.normalize_lang(req.lang.as_deref())?;
		let mut tx = self.pool.begin().await?;
		let row = insert_page(
			&mut *tx,
			PageInsertParams {
				site_uuid: req.site_uuid,
				path,
				lang,
				title: req.title.trim(),
				text: req.text.trim(),
				published: req.published,
			},
		)
		.await?;
		let file_uuids: Vec<Uuid> = self
			.files
			.extract_file_uuids(&row.text)
			.into_iter()
			.collect();
		insert_page_files(&mut *tx, row.uuid, &file_uuids).await?;
		tx.commit().await?;
		Ok(row)
	}

	pub async fn update(
		&self,
		uuid: Uuid,
		req: PageUpdateReq,
	) -> Result<PageDetailsRow, PageServiceError> {
		let path = self.normalize_path(&req.path)?;
		let lang = self.normalize_lang(req.lang.as_deref())?;
		let mut tx = self.pool.begin().await?;
		let row = update_page(
			&mut *tx,
			uuid,
			PageUpdateParams {
				site_uuid: req.site_uuid,
				path,
				lang,
				title: req.title.trim(),
				text: req.text.trim(),
			},
		)
		.await?;
		let file_uuids: Vec<Uuid> = self
			.files
			.extract_file_uuids(&row.text)
			.into_iter()
			.collect();
		delete_unused_page_files(&mut *tx, row.uuid, &file_uuids).await?;
		insert_page_files(&mut *tx, row.uuid, &file_uuids).await?;
		tx.commit().await?;
		Ok(row)
	}

	pub async fn delete(&self, uuid: Uuid) -> Result<(), PageServiceError> {
		delete_page(&self.pool, uuid).await?;
		Ok(())
	}

	pub async fn publish(&self, uuid: Uuid) -> Result<PageDetailsRow, PageServiceError> {
		let row = update_page_published_at(&self.pool, uuid, true).await?;
		Ok(row)
	}

	pub async fn unpublish(&self, uuid: Uuid) -> Result<PageDetailsRow, PageServiceError> {
		let row = update_page_published_at(&self.pool, uuid, false).await?;
		Ok(row)
	}
}

#[cfg(test)]
#[path = "pages_tests.rs"]
mod tests;
