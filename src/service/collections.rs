use std::sync::Arc;
use sqlx::PgPool;
use thiserror::Error;
use uuid::Uuid;
use crate::model::{
	CollectionCreateReq, CollectionDetailsRow, CollectionInsertParams, CollectionPageRow,
	CollectionRow, CollectionUpdateParams, CollectionUpdateReq,
};
use crate::repository::{
	delete_collection, find_collection_by_uuid, find_collections_by_site_uuid, insert_collection,
	update_collection, CollectionRepositoryError, find_pages_by_collection_uuid,
	reset_collection_page_positions, set_collection_page_position, CollectionPagesRepositoryError,
};
use crate::repository::PageRepositoryError;

#[derive(Debug, Error)]
pub enum CollectionServiceError {
	#[error(transparent)]
	Sqlx(#[from] sqlx::Error),

	#[error(transparent)]
	CollectionRepository(CollectionRepositoryError),

	#[error(transparent)]
	PageRepository(PageRepositoryError),

	#[error(transparent)]
	CollectionPagesRepository(#[from] CollectionPagesRepositoryError),

	#[error("Collection with uuid={0} not found")]
	CollectionNotFound(Uuid),

	#[error("Site with uuid={0} not found")]
	SiteNotFound(Uuid),

	#[error("Invalid collection name")]
	InvalidName,
}

impl From<CollectionRepositoryError> for CollectionServiceError {
	fn from(err: CollectionRepositoryError) -> Self {
		match err {
			CollectionRepositoryError::UuidNotFound(uuid) => {
				CollectionServiceError::CollectionNotFound(uuid)
			}
			CollectionRepositoryError::SiteUuidNotFound(site_uuid) => {
				CollectionServiceError::SiteNotFound(site_uuid)
			}
			_ => CollectionServiceError::CollectionRepository(err),
		}
	}
}

impl From<PageRepositoryError> for CollectionServiceError {
	fn from(err: PageRepositoryError) -> Self {
		CollectionServiceError::PageRepository(err)
	}
}
pub struct CollectionService {
	pool: PgPool,
}

impl CollectionService {
	pub fn new(pool: PgPool) -> Arc<Self> {
		Arc::new(Self { pool })
	}

	fn normalize_name<'a>(&self, name: &'a str) -> Result<&'a str, CollectionServiceError> {
		let name = name.trim();
		if name.is_empty() {
			return Err(CollectionServiceError::InvalidName);
		}
		Ok(name)
	}

	pub async fn find_all_by_site_uuid(
		&self,
		site_uuid: Uuid,
	) -> Result<Vec<CollectionRow>, CollectionServiceError> {
		let rows = find_collections_by_site_uuid(&self.pool, site_uuid).await?;
		Ok(rows)
	}

	pub async fn find_details(
		&self,
		uuid: Uuid,
	) -> Result<CollectionDetailsRow, CollectionServiceError> {
		let row = find_collection_by_uuid(&self.pool, uuid).await?;
		row.ok_or(CollectionServiceError::CollectionNotFound(uuid))
	}

	pub async fn create(
		&self,
		req: CollectionCreateReq,
	) -> Result<CollectionDetailsRow, CollectionServiceError> {
		let name = self.normalize_name(&req.name)?;
		let row = insert_collection(
			&self.pool,
			CollectionInsertParams {
				site_uuid: req.site_uuid,
				name,
			},
		)
		.await?;
		Ok(row)
	}

	pub async fn update(
		&self,
		uuid: Uuid,
		req: CollectionUpdateReq,
	) -> Result<CollectionDetailsRow, CollectionServiceError> {
		let name = self.normalize_name(&req.name)?;
		let row = update_collection(
			&self.pool,
			uuid,
			CollectionUpdateParams {
				site_uuid: req.site_uuid,
				name,
			},
		)
		.await?;
		Ok(row)
	}

	pub async fn delete(&self, uuid: Uuid) -> Result<(), CollectionServiceError> {
		delete_collection(&self.pool, uuid).await?;
		Ok(())
	}

	pub async fn find_pages(
		&self,
		uuid: Uuid,
	) -> Result<Vec<CollectionPageRow>, CollectionServiceError> {
		let mut tx = self.pool.begin().await?;
		let Some(collection) = find_collection_by_uuid(&mut *tx, uuid).await? else {
			return Err(CollectionServiceError::CollectionNotFound(uuid));
		};
		let rows = find_pages_by_collection_uuid(&mut *tx, uuid, collection.site_uuid).await?;
		Ok(rows)
	}

	pub async fn update_page_positions(
		&self,
		uuid: Uuid,
		page_order: &[Uuid],
	) -> Result<Vec<CollectionPageRow>, CollectionServiceError> {
		let mut tx = self.pool.begin().await?;
		let Some(collection) = find_collection_by_uuid(&mut *tx, uuid).await? else {
			return Err(CollectionServiceError::CollectionNotFound(uuid));
		};
		reset_collection_page_positions(&mut *tx, uuid).await?;
		for (i, page_uuid) in page_order.iter().enumerate() {
			set_collection_page_position(&mut *tx, uuid, *page_uuid, i as i32).await?;
		}
		let rows = find_pages_by_collection_uuid(&mut *tx, uuid, collection.site_uuid).await?;
		tx.commit().await?;
		Ok(rows)
	}
}
