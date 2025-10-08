use sqlx::{query, query_as, PgExecutor};
use thiserror::Error;
use uuid::Uuid;
use crate::repository::get_failed_constraint;
use crate::model::CollectionRefRow;

#[derive(Debug, Error)]
pub enum CollectionPagesRepositoryError {
	#[error(transparent)]
	Sqlx(#[from] sqlx::Error),

	#[error("Collection uuid not found")]
	CollectionUuidNotFound,
}

pub async fn insert_page_collections<'a, E: PgExecutor<'a>>(
	executor: E,
	page_uuid: Uuid,
	collection_uuids: &[Uuid],
) -> Result<(), CollectionPagesRepositoryError> {
	if collection_uuids.is_empty() {
		return Ok(());
	}
	query(
		"INSERT INTO collection_pages (collection_uuid, page_uuid) \
		SELECT uuid, $1::UUID \
		FROM UNNEST($2::UUID[]) AS u(uuid) \
		ON CONFLICT DO NOTHING",
	)
	.bind(page_uuid)
	.bind(collection_uuids)
	.execute(executor)
	.await
	.map_err(|err| match get_failed_constraint(&err) {
		Some("collection_pages_collection_uuid_fkey") => {
			CollectionPagesRepositoryError::CollectionUuidNotFound
		}
		_ => err.into(),
	})?;
	Ok(())
}

pub async fn delete_unused_page_collections<'a, E: PgExecutor<'a>>(
	executor: E,
	page_uuid: Uuid,
	collection_uuids: &[Uuid],
) -> Result<(), CollectionPagesRepositoryError> {
	if collection_uuids.is_empty() {
		query("DELETE FROM collection_pages WHERE page_uuid = $1")
			.bind(page_uuid)
			.execute(executor)
			.await?;
	} else {
		query(
			"DELETE FROM collection_pages \
			WHERE page_uuid = $1 \
			AND NOT collection_uuid = ANY($2::UUID[])",
		)
		.bind(page_uuid)
		.bind(collection_uuids)
		.execute(executor)
		.await?;
	}
	Ok(())
}

pub async fn find_page_collections<'a, E: PgExecutor<'a>>(
	executor: E,
	page_uuid: Uuid,
	site_uuid: Uuid,
) -> Result<Vec<CollectionRefRow>, CollectionPagesRepositoryError> {
	let rows = query_as::<_, CollectionRefRow>(
		"SELECT c.uuid, c.name \
		FROM collection_pages cp \
		JOIN collections c ON c.uuid = cp.collection_uuid \
		WHERE cp.page_uuid = $1 AND c.site_uuid = $2 \
		ORDER BY c.name",
	)
	.bind(page_uuid)
	.bind(site_uuid)
	.fetch_all(executor)
	.await?;
	Ok(rows)
}

pub async fn reset_collection_page_positions<'a, E: PgExecutor<'a>>(
	executor: E,
	collection_uuid: Uuid,
) -> Result<(), CollectionPagesRepositoryError> {
	query("UPDATE collection_pages SET position = NULL WHERE collection_uuid = $1")
		.bind(collection_uuid)
		.execute(executor)
		.await?;
	Ok(())
}

pub async fn set_collection_page_position<'a, E: PgExecutor<'a>>(
	executor: E,
	collection_uuid: Uuid,
	page_uuid: Uuid,
	position: i32,
) -> Result<(), CollectionPagesRepositoryError> {
	query(
		"UPDATE collection_pages \
		SET position = $3 \
		WHERE collection_uuid = $1 AND page_uuid = $2",
	)
	.bind(collection_uuid)
	.bind(page_uuid)
	.bind(position)
	.execute(executor)
	.await?;
	Ok(())
}
