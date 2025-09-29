use sqlx::{query, PgExecutor};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum PageFilesRepositoryError {
	#[error(transparent)]
	Sqlx(#[from] sqlx::Error),
}

pub async fn insert_page_files<'a, E: PgExecutor<'a>>(
	executor: E,
	page_uuid: Uuid,
	file_uuids: &[Uuid],
) -> Result<(), PageFilesRepositoryError> {
	if file_uuids.is_empty() {
		return Ok(());
	}
	query(
		"INSERT INTO page_files (page_uuid, file_uuid) \
		SELECT $1::UUID, f.uuid \
		FROM UNNEST($2::UUID[]) AS u(uuid) JOIN files AS f ON f.uuid = u.uuid \
		ON CONFLICT DO NOTHING",
	)
	.bind(page_uuid)
	.bind(file_uuids)
	.execute(executor)
	.await?;
	Ok(())
}

pub async fn delete_unused_page_files<'a, E: PgExecutor<'a>>(
	executor: E,
	page_uuid: Uuid,
	used_file_uuids: &[Uuid],
) -> Result<(), PageFilesRepositoryError> {
	if used_file_uuids.is_empty() {
		query("DELETE FROM page_files WHERE page_uuid = $1")
			.bind(page_uuid)
			.execute(executor)
			.await?;
	} else {
		query("DELETE FROM page_files WHERE page_uuid = $1 AND NOT file_uuid = ANY($2::UUID[])")
			.bind(page_uuid)
			.bind(used_file_uuids)
			.execute(executor)
			.await?;
	}
	Ok(())
}
