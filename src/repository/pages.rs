use sqlx::{query, query_as, query_scalar, PgExecutor};
use thiserror::Error;
use uuid::Uuid;
use crate::model::{CollectionPageRow, PageDetailsRow, PageInsertParams, PageRow, PageUpdateParams};
use crate::repository::get_failed_constraint;

#[derive(Debug, Error)]
pub enum PageRepositoryError {
	#[error(transparent)]
	Sqlx(#[from] sqlx::Error),

	#[error("Page with uuid {0} not found")]
	UuidNotFound(Uuid),

	#[error("Site with uuid {0} not found")]
	SiteUuidNotFound(Uuid),

	#[error("Page with site_uuid {0}, path {1:?} and lang {2:?} already exists")]
	PathExists(Uuid, String, Option<String>),
}

pub async fn find_page_count_by_site_uuid<'a, E: PgExecutor<'a>>(
	executor: E,
	site_uuid: Uuid,
) -> Result<i64, PageRepositoryError> {
	let count = query_scalar::<_, i64>("SELECT COUNT(*) FROM pages	WHERE site_uuid = $1")
		.bind(site_uuid)
		.fetch_one(executor)
		.await?;
	Ok(count)
}

pub async fn find_pages_by_site_uuid<'a, E: PgExecutor<'a>>(
	executor: E,
	site_uuid: Uuid,
	limit: i32,
	offset: i32,
) -> Result<Vec<PageRow>, PageRepositoryError> {
	let rows = query_as::<_, PageRow>(
		"SELECT uuid, site_uuid, path, lang, title, type, created_at, updated_at, published_at \
		FROM pages \
		WHERE site_uuid = $1 \
		ORDER BY path, lang \
		LIMIT $2 OFFSET $3",
	)
	.bind(site_uuid)
	.bind(limit)
	.bind(offset)
	.fetch_all(executor)
	.await?;
	Ok(rows)
}

pub async fn find_published_pages_by_site_uuid<'a, E: PgExecutor<'a>>(
	executor: E,
	site_uuid: Uuid,
) -> Result<Vec<PageRow>, PageRepositoryError> {
	let rows = query_as::<_, PageRow>(
		"SELECT uuid, site_uuid, path, lang, title, type, created_at, updated_at, published_at \
		FROM pages \
		WHERE site_uuid = $1 AND published_at IS NOT NULL AND published_at <= CURRENT_TIMESTAMP \
		ORDER BY path, lang",
	)
	.bind(site_uuid)
	.fetch_all(executor)
	.await?;
	Ok(rows)
}

pub async fn find_pages_by_collection_uuid<'a, E: PgExecutor<'a>>(
	executor: E,
	collection_uuid: Uuid,
	site_uuid: Uuid,
) -> Result<Vec<CollectionPageRow>, PageRepositoryError> {
	let rows = query_as::<_, CollectionPageRow>(
		"SELECT p.uuid, p.site_uuid, p.path, p.lang, p.title, p.type, p.teaser, \
		p.created_at, p.updated_at, p.published_at, cp.position \
		FROM collection_pages cp \
		JOIN pages p ON p.uuid = cp.page_uuid \
		WHERE cp.collection_uuid = $1 AND p.site_uuid = $2 \
		ORDER BY cp.position NULLS LAST, p.published_at DESC NULLS LAST, p.created_at DESC",
	)
	.bind(collection_uuid)
	.bind(site_uuid)
	.fetch_all(executor)
	.await?;
	Ok(rows)
}

pub async fn find_published_pages_by_collection_uuid<'a, E: PgExecutor<'a>>(
	executor: E,
	collection_uuid: Uuid,
	site_uuid: Uuid,
	fallback_teasers: bool,
	limit: Option<i64>,
	offset: Option<i64>,
) -> Result<Vec<CollectionPageRow>, PageRepositoryError> {
	let rows = query_as::<_, CollectionPageRow>(
		"SELECT p.uuid, p.site_uuid, p.path, p.lang, p.title, p.type, \
		CASE WHEN $3 THEN COALESCE(p.teaser, p.text) ELSE p.teaser END AS teaser, \
		p.created_at, p.updated_at, p.published_at, cp.position \
		FROM collection_pages cp \
		JOIN pages p ON p.uuid = cp.page_uuid \
		WHERE cp.collection_uuid = $1 AND p.site_uuid = $2 AND \
		p.published_at IS NOT NULL AND p.published_at <= CURRENT_TIMESTAMP \
		ORDER BY cp.position NULLS LAST, p.published_at DESC \
		LIMIT $4 OFFSET $5",
	)
	.bind(collection_uuid)
	.bind(site_uuid)
	.bind(fallback_teasers)
	.bind(limit)
	.bind(offset)
	.fetch_all(executor)
	.await?;
	Ok(rows)
}

pub async fn find_page_by_uuid<'a, E: PgExecutor<'a>>(
	executor: E,
	uuid: Uuid,
) -> Result<Option<PageDetailsRow>, PageRepositoryError> {
	let row = query_as::<_, PageDetailsRow>(
		"SELECT uuid, site_uuid, path, lang, title, type, text, created_at, updated_at, published_at \
		FROM pages \
		WHERE uuid = $1",
	)
	.bind(uuid)
	.fetch_optional(executor)
	.await?;
	Ok(row)
}

pub async fn find_page_details_by_site_uuid_path_and_lang<'a, E: PgExecutor<'a>>(
	executor: E,
	site_uuid: Uuid,
	path: &'a str,
	lang: Option<&'a str>,
) -> Result<Option<PageDetailsRow>, PageRepositoryError> {
	let row = query_as::<_, PageDetailsRow>(
		"SELECT uuid, site_uuid, path, lang, title, type, text, \
		created_at, updated_at, published_at \
		FROM pages \
		WHERE site_uuid = $1
		AND path = $2 \
		AND (($3 IS NOT NULL AND lang = $3) OR ($3 IS NULL AND lang IS NULL)) \
		AND published_at IS NOT NULL \
		AND published_at <= CURRENT_TIMESTAMP",
	)
	.bind(site_uuid)
	.bind(path)
	.bind(lang)
	.fetch_optional(executor)
	.await?;
	Ok(row)
}

pub async fn find_all_page_langs<'a, E: PgExecutor<'a>>(
	executor: E,
	site_uuid: Uuid,
	path: &str,
) -> Result<Vec<Option<String>>, PageRepositoryError> {
	let rows = query_scalar::<_, Option<String>>(
		"SELECT DISTINCT lang \
		FROM pages \
		WHERE site_uuid = $1 AND path = $2 AND \
		published_at IS NOT NULL AND published_at <= CURRENT_TIMESTAMP",
	)
	.bind(site_uuid)
	.bind(path)
	.fetch_all(executor)
	.await?;
	Ok(rows)
}

pub async fn insert_page<'a, E: PgExecutor<'a>>(
	executor: E,
	params: PageInsertParams<'_>,
) -> Result<PageDetailsRow, PageRepositoryError> {
	let row = query_as::<_, PageDetailsRow>(
		"INSERT INTO pages (site_uuid, path, lang, title, type, teaser, text, published_at) \
		VALUES ($1, $2, $3, $4, $5, $6, $7, CASE WHEN $8 THEN CURRENT_TIMESTAMP ELSE NULL END) \
		RETURNING uuid, site_uuid, path, lang, title, type, text, created_at, updated_at, published_at",
	)
	.bind(params.site_uuid)
	.bind(params.path)
	.bind(params.lang)
	.bind(params.title)
	.bind(params.ty.to_string())
	.bind(params.teaser)
	.bind(params.text)
	.bind(params.published)
	.fetch_one(executor)
	.await
	.map_err(|err| match get_failed_constraint(&err) {
		Some("pages_site_uuid_path") | Some("pages_site_uuid_path_lang") => {
			PageRepositoryError::PathExists(
				params.site_uuid,
				params.path.into(),
				params.lang.map(str::to_owned),
			)
		}
		Some("pages_site_uuid_fkey") => PageRepositoryError::SiteUuidNotFound(params.site_uuid),
		_ => err.into(),
	})?;
	Ok(row)
}

pub async fn update_page<'a, E: PgExecutor<'a>>(
	executor: E,
	uuid: Uuid,
	params: PageUpdateParams<'_>,
) -> Result<PageDetailsRow, PageRepositoryError> {
	let row = query_as::<_, PageDetailsRow>(
		"UPDATE pages \
		SET site_uuid = $2, path = $3, lang = $4, title = $5, type = $6, teaser = $7, text = $8, \
		updated_at = CURRENT_TIMESTAMP \
		WHERE uuid = $1 \
		RETURNING uuid, site_uuid, path, lang, title, type, text, created_at, updated_at, published_at",
	)
	.bind(uuid)
	.bind(params.site_uuid)
	.bind(params.path)
	.bind(params.lang)
	.bind(params.title)
	.bind(params.ty.to_string())
	.bind(params.teaser)
	.bind(params.text)
	.fetch_optional(executor)
	.await
	.map_err(|err| match get_failed_constraint(&err) {
		Some("pages_site_uuid_path") | Some("pages_site_uuid_path_lang") => {
			PageRepositoryError::PathExists(
				params.site_uuid,
				params.path.into(),
				params.lang.map(str::to_owned),
			)
		}
		Some("pages_site_uuid_fkey") => PageRepositoryError::SiteUuidNotFound(params.site_uuid),
		_ => err.into(),
	})?;
	row.ok_or(PageRepositoryError::UuidNotFound(uuid))
}

pub async fn update_page_published_at<'a, E: PgExecutor<'a>>(
	executor: E,
	uuid: Uuid,
	published: bool,
) -> Result<PageDetailsRow, PageRepositoryError> {
	let row = query_as::<_, PageDetailsRow>(
		"UPDATE pages \
		SET published_at = CASE WHEN $2 THEN CURRENT_TIMESTAMP ELSE NULL END, \
			updated_at = CURRENT_TIMESTAMP \
		WHERE uuid = $1 \
		RETURNING uuid, site_uuid, path, lang, title, type, text, created_at, updated_at, published_at",
	)
	.bind(uuid)
	.bind(published)
	.fetch_optional(executor)
	.await?;
	row.ok_or(PageRepositoryError::UuidNotFound(uuid))
}

pub async fn delete_page<'a, E: PgExecutor<'a>>(
	executor: E,
	uuid: Uuid,
) -> Result<(), PageRepositoryError> {
	let res = query("DELETE FROM pages WHERE uuid = $1")
		.bind(uuid)
		.execute(executor)
		.await?;
	if res.rows_affected() < 1 {
		return Err(PageRepositoryError::UuidNotFound(uuid));
	}
	Ok(())
}
