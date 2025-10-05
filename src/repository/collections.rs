use sqlx::{query, query_as, PgExecutor};
use thiserror::Error;
use uuid::Uuid;
use crate::model::{
	CollectionDetailsRow, CollectionInsertParams, CollectionRow, CollectionUpdateParams,
};
use crate::repository::get_failed_constraint;

#[derive(Debug, Error)]
pub enum CollectionRepositoryError {
	#[error(transparent)]
	Sqlx(#[from] sqlx::Error),

	#[error("Collection with uuid {0} not found")]
	UuidNotFound(Uuid),

	#[error("Site with uuid {0} not found")]
	SiteUuidNotFound(Uuid),
}

pub async fn find_collections_by_site_uuid<'a, E: PgExecutor<'a>>(
	executor: E,
	site_uuid: Uuid,
) -> Result<Vec<CollectionRow>, CollectionRepositoryError> {
	let rows = query_as::<_, CollectionRow>(
		"SELECT uuid, site_uuid, name, created_at \
		FROM collections \
		WHERE site_uuid = $1 \
		ORDER BY name",
	)
	.bind(site_uuid)
	.fetch_all(executor)
	.await?;
	Ok(rows)
}

pub async fn find_collection_by_uuid<'a, E: PgExecutor<'a>>(
	executor: E,
	uuid: Uuid,
) -> Result<Option<CollectionDetailsRow>, CollectionRepositoryError> {
	let row = query_as::<_, CollectionDetailsRow>(
		"SELECT uuid, site_uuid, name, created_at \
		FROM collections \
		WHERE uuid = $1",
	)
	.bind(uuid)
	.fetch_optional(executor)
	.await?;
	Ok(row)
}

pub async fn insert_collection<'a, E: PgExecutor<'a>>(
	executor: E,
	params: CollectionInsertParams<'_>,
) -> Result<CollectionDetailsRow, CollectionRepositoryError> {
	let row = query_as::<_, CollectionDetailsRow>(
		"INSERT INTO collections (site_uuid, name) \
		VALUES ($1, $2) \
		RETURNING uuid, site_uuid, name, created_at",
	)
	.bind(params.site_uuid)
	.bind(params.name)
	.fetch_one(executor)
	.await
	.map_err(|err| match get_failed_constraint(&err) {
		Some("collections_site_uuid_fkey") => {
			CollectionRepositoryError::SiteUuidNotFound(params.site_uuid)
		}
		_ => err.into(),
	})?;
	Ok(row)
}

pub async fn update_collection<'a, E: PgExecutor<'a>>(
	executor: E,
	uuid: Uuid,
	params: CollectionUpdateParams<'_>,
) -> Result<CollectionDetailsRow, CollectionRepositoryError> {
	let row = query_as::<_, CollectionDetailsRow>(
		"UPDATE collections \
		SET site_uuid = $2, name = $3 \
		WHERE uuid = $1 \
		RETURNING uuid, site_uuid, name, created_at",
	)
	.bind(uuid)
	.bind(params.site_uuid)
	.bind(params.name)
	.fetch_optional(executor)
	.await
	.map_err(|err| match get_failed_constraint(&err) {
		Some("collections_site_uuid_fkey") => {
			CollectionRepositoryError::SiteUuidNotFound(params.site_uuid)
		}
		_ => err.into(),
	})?;
	row.ok_or(CollectionRepositoryError::UuidNotFound(uuid))
}

pub async fn delete_collection<'a, E: PgExecutor<'a>>(
	executor: E,
	uuid: Uuid,
) -> Result<(), CollectionRepositoryError> {
	let res = query("DELETE FROM collections WHERE uuid = $1")
		.bind(uuid)
		.execute(executor)
		.await?;
	if res.rows_affected() < 1 {
		return Err(CollectionRepositoryError::UuidNotFound(uuid));
	}
	Ok(())
}
