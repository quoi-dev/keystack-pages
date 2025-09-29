use std::sync::Arc;
use sqlx::PgPool;
use thiserror::Error;
use uuid::Uuid;
use crate::model::{
	PageCreateReq, PageDetailsRow, PageInsertParams, PageRow, PageUpdateParams, PageUpdateReq,
};
use crate::repository::{
	delete_page, find_details_by_domain_and_path, find_page_by_uuid, find_pages_by_site_uuid,
	insert_page, update_page, update_page_published_at, PageRepositoryError,
};

#[derive(Debug, Error)]
pub enum PageServiceError {
	#[error(transparent)]
	PageRepositoryError(PageRepositoryError),

	#[error("Page with uuid={0} not found")]
	PageNotFound(Uuid),

	#[error("Site with uuid={0} not found")]
	SiteNotFound(Uuid),

	#[error("Page with site_uuid={site_uuid} and path={path:?} already exists")]
	PathExists { site_uuid: Uuid, path: String },

	#[error("Page with domain {0:?} and path {1:?} not found")]
	SitePathNotFound(String, String),
}

impl From<PageRepositoryError> for PageServiceError {
	fn from(err: PageRepositoryError) -> Self {
		match err {
			PageRepositoryError::UuidNotFound(uuid) => PageServiceError::PageNotFound(uuid),
			PageRepositoryError::SiteUuidNotFound(site_uuid) => {
				PageServiceError::SiteNotFound(site_uuid)
			}
			PageRepositoryError::PathExists(site_uuid, path) => {
				PageServiceError::PathExists { site_uuid, path }
			}
			PageRepositoryError::SitePathNotFound(domain, path) => {
				PageServiceError::SitePathNotFound(domain, path)
			}
			_ => PageServiceError::PageRepositoryError(err),
		}
	}
}

pub struct PageService {
	pool: PgPool,
}

impl PageService {
	pub fn new(pool: PgPool) -> Arc<Self> {
		Arc::new(Self { pool })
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

	pub async fn find_details_by_domain_and_path(
		&self,
		domain: &str,
		path: &str,
	) -> Result<PageDetailsRow, PageServiceError> {
		let row = find_details_by_domain_and_path(&self.pool, domain, path).await?;
		Ok(row)
	}

	pub async fn create(&self, req: PageCreateReq) -> Result<PageDetailsRow, PageServiceError> {
		let row = insert_page(
			&self.pool,
			PageInsertParams {
				site_uuid: req.site_uuid,
				path: req.path.trim(),
				title: req.title.trim(),
				text: req.text.trim(),
				published: req.published,
			},
		)
		.await?;
		Ok(row)
	}

	pub async fn update(
		&self,
		uuid: Uuid,
		req: PageUpdateReq,
	) -> Result<PageDetailsRow, PageServiceError> {
		let row = update_page(
			&self.pool,
			uuid,
			PageUpdateParams {
				site_uuid: req.site_uuid,
				path: req.path.trim(),
				title: req.title.trim(),
				text: req.text.trim(),
			},
		)
		.await?;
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
