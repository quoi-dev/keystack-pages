use chrono::Duration;
use sqlx::{query, query_as, PgExecutor};
use thiserror::Error;
use uuid::Uuid;
use crate::model::{FileInsertParams, FileRow, FileUpdateParams};
use crate::repository::get_failed_constraint;

#[derive(Debug, Error)]
pub enum FileRepositoryError {
	#[error(transparent)]
	Sqlx(#[from] sqlx::Error),

	#[error("File hash is non unique")]
	HashNonUnique,

	#[error("File {0} not found")]
	FileNotFound(Uuid),
}

pub async fn insert_file<'a, E: PgExecutor<'a>>(
	executor: E,
	params: FileInsertParams<'_>,
) -> Result<FileRow, FileRepositoryError> {
	let row = query_as::<_, FileRow>(
		"INSERT INTO files (path_suffix, name, mimetype) \
		VALUES ($1, $2, $3) \
		RETURNING uuid, path_suffix, size, hash, name, mimetype, created_at",
	)
	.bind(params.path_suffix)
	.bind(params.name)
	.bind(params.mimetype)
	.fetch_one(executor)
	.await?;
	Ok(row)
}

pub async fn find_file_by_hash<'a, E: PgExecutor<'a>>(
	executor: E,
	hash: &[u8],
) -> Result<Option<FileRow>, FileRepositoryError> {
	let row = query_as::<_, FileRow>(
		"SELECT uuid, path_suffix, size, hash, name, mimetype, created_at \
		FROM files \
		WHERE hash = $1",
	)
	.bind(hash)
	.fetch_optional(executor)
	.await?;
	Ok(row)
}

pub async fn find_file_by_uuid<'a, E: PgExecutor<'a>>(
	executor: E,
	uuid: Uuid,
) -> Result<Option<FileRow>, FileRepositoryError> {
	let row = query_as::<_, FileRow>(
		"SELECT uuid, path_suffix, size, hash, name, mimetype, created_at \
		FROM files \
		WHERE uuid = $1",
	)
	.bind(uuid)
	.fetch_optional(executor)
	.await?;
	Ok(row)
}

pub async fn update_file_hash_and_size<'a, E: PgExecutor<'a>>(
	executor: E,
	uuid: Uuid,
	hash: &[u8],
	size: i64,
) -> Result<FileRow, FileRepositoryError> {
	let row = query_as::<_, FileRow>(
		"UPDATE files \
		SET hash = $2, size = $3 \
		WHERE uuid = $1 \
		RETURNING uuid, path_suffix, size, hash, name, mimetype, created_at",
	)
	.bind(uuid)
	.bind(hash)
	.bind(size)
	.fetch_optional(executor)
	.await
	.map_err(|err| match get_failed_constraint(&err) {
		Some("files_hash_key") => FileRepositoryError::HashNonUnique,
		_ => err.into(),
	})?;
	row.ok_or(FileRepositoryError::FileNotFound(uuid))
}

pub async fn update_file<'a, E: PgExecutor<'a>>(
	executor: E,
	uuid: Uuid,
	params: FileUpdateParams<'_>,
) -> Result<FileRow, FileRepositoryError> {
	let row = query_as::<_, FileRow>(
		"UPDATE files \
		SET name = $2, mimetype = $3 \
		WHERE uuid = $1 \
		RETURNING uuid, path_suffix, size, hash, name, mimetype, created_at",
	)
	.bind(uuid)
	.bind(params.name)
	.bind(params.mimetype)
	.fetch_optional(executor)
	.await?;
	row.ok_or(FileRepositoryError::FileNotFound(uuid))
}

pub async fn delete_file<'a, E: PgExecutor<'a>>(
	executor: E,
	uuid: Uuid,
) -> Result<(), FileRepositoryError> {
	let res = query("DELETE FROM files WHERE uuid = $1")
		.bind(uuid)
		.execute(executor)
		.await?;
	if res.rows_affected() < 1 {
		return Err(FileRepositoryError::FileNotFound(uuid));
	}
	Ok(())
}

pub async fn find_unused_files<'a, E: PgExecutor<'a>>(
	executor: E,
	min_age: Duration,
	limit: usize,
) -> Result<Vec<FileRow>, FileRepositoryError> {
	let rows = query_as::<_, FileRow>(
		"SELECT f.uuid, f.path_suffix, f.size, f.hash, f.name, f.mimetype, f.created_at \
		FROM files f \
		WHERE NOT EXISTS (SELECT 1 FROM page_files pf WHERE pf.file_uuid = f.uuid) AND \
		NOT EXISTS (SELECT 1 FROM sites s WHERE s.favicon_file_uuid = f.uuid) AND \
		f.created_at < NOW() - ($1 * INTERVAL '1 second') \
		LIMIT $2",
	)
	.bind(min_age.as_seconds_f64())
	.bind(limit as i64)
	.fetch_all(executor)
	.await?;
	Ok(rows)
}
