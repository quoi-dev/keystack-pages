use std::sync::Arc;
use sqlx::PgPool;
use thiserror::Error;
use uuid::Uuid;
use crate::model::{
	SiteCreateReq, SiteDetailsRow, SiteInsertParams, SiteRow, SiteUpdateParams, SiteUpdateReq,
};
use crate::repository::{
	delete_site, find_all_sites, find_site_by_uuid, insert_site, update_site, SiteRepositoryError,
};

#[derive(Debug, Error)]
pub enum SiteServiceError {
	#[error(transparent)]
	SiteRepositoryError(SiteRepositoryError),

	#[error("Site with uuid={0} not found")]
	SiteNotFound(Uuid),

	#[error("Site with domain={0:?} already exists")]
	DomainExists(String),
}

impl From<SiteRepositoryError> for SiteServiceError {
	fn from(err: SiteRepositoryError) -> Self {
		match err {
			SiteRepositoryError::UuidNotFound(uuid) => SiteServiceError::SiteNotFound(uuid),
			SiteRepositoryError::DomainExists(domain) => SiteServiceError::DomainExists(domain),
			_ => SiteServiceError::SiteRepositoryError(err),
		}
	}
}

pub struct SiteService {
	pool: PgPool,
}

impl SiteService {
	pub fn new(pool: PgPool) -> Arc<Self> {
		Arc::new(Self { pool })
	}

	pub async fn find_all(&self) -> Result<Vec<SiteRow>, SiteServiceError> {
		let rows = find_all_sites(&self.pool).await?;
		Ok(rows)
	}

	pub async fn find_details(&self, uuid: Uuid) -> Result<SiteDetailsRow, SiteServiceError> {
		let row = find_site_by_uuid(&self.pool, uuid).await?;
		row.ok_or(SiteServiceError::SiteNotFound(uuid))
	}

	pub async fn create(&self, req: SiteCreateReq) -> Result<SiteDetailsRow, SiteServiceError> {
		let row = insert_site(
			&self.pool,
			SiteInsertParams {
				domain: req.domain.trim(),
				fallback_lang: req
					.fallback_lang
					.as_deref()
					.map(str::trim)
					.filter(|s| !s.is_empty()),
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
		let row = update_site(
			&self.pool,
			uuid,
			SiteUpdateParams {
				domain: req.domain.trim(),
				fallback_lang: req
					.fallback_lang
					.as_deref()
					.map(str::trim)
					.filter(|s| !s.is_empty()),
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
