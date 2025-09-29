use sqlx::{query, query_as, PgExecutor};
use thiserror::Error;
use uuid::Uuid;
use crate::model::{PageDetailsRow, PageInsertParams, PageRow, PageUpdateParams};
use crate::repository::get_failed_constraint;

#[derive(Debug, Error)]
pub enum PageRepositoryError {
	#[error(transparent)]
	Sqlx(#[from] sqlx::Error),

	#[error("Page with uuid {0} not found")]
	UuidNotFound(Uuid),

	#[error("Site with uuid {0} not found")]
	SiteUuidNotFound(Uuid),

	#[error("Page with site_uuid {0} and path {1:?} already exists")]
	PathExists(Uuid, String),

	#[error("Page with domain {0:?} and path {1:?} not found")]
	SitePathNotFound(String, String),
}

pub async fn find_pages_by_site_uuid<'a, E: PgExecutor<'a>>(
	executor: E,
	site_uuid: Uuid,
) -> Result<Vec<PageRow>, PageRepositoryError> {
	let rows = query_as::<_, PageRow>(
		"SELECT uuid, site_uuid, path, title, created_at, updated_at, published_at \
		FROM pages \
		WHERE site_uuid = $1 \
		ORDER BY path",
	)
	.bind(site_uuid)
	.fetch_all(executor)
	.await?;
	Ok(rows)
}

pub async fn find_page_by_uuid<'a, E: PgExecutor<'a>>(
	executor: E,
	uuid: Uuid,
) -> Result<Option<PageDetailsRow>, PageRepositoryError> {
	let row = query_as::<_, PageDetailsRow>(
		"SELECT uuid, site_uuid, path, title, text, created_at, updated_at, published_at \
		FROM pages \
		WHERE uuid = $1",
	)
	.bind(uuid)
	.fetch_optional(executor)
	.await?;
	Ok(row)
}

pub async fn find_page_details_by_domain_and_page<'a, E: PgExecutor<'a>>(
	executor: E,
	domain: &'a str,
	path: &'a str,
) -> Result<Option<PageDetailsRow>, PageRepositoryError> {
	let row = query_as::<_, PageDetailsRow>(
		"SELECT p.uuid, p.site_uuid, p.path, p.title, p.text, p.created_at, p.updated_at, p.published_at \
		FROM pages p \
		INNER JOIN sites s ON s.uuid = p.site_uuid \
		WHERE s.domain = $1 \
			AND p.path = $2 \
			AND p.published_at IS NOT NULL \
			AND p.published_at <= CURRENT_TIMESTAMP",
	)
	.bind(domain)
	.bind(path)
	.fetch_optional(executor)
	.await?;
	Ok(row)
}

pub async fn find_details_by_domain_and_path<'a, E: PgExecutor<'a>>(
	executor: E,
	domain: &'a str,
	path: &'a str,
) -> Result<PageDetailsRow, PageRepositoryError> {
	let row = find_page_details_by_domain_and_page(executor, domain, path).await?;
	row.ok_or(PageRepositoryError::SitePathNotFound(
		domain.to_owned(),
		path.to_owned(),
	))
}

pub async fn insert_page<'a, E: PgExecutor<'a>>(
	executor: E,
	params: PageInsertParams<'_>,
) -> Result<PageDetailsRow, PageRepositoryError> {
	let row = query_as::<_, PageDetailsRow>(
		"INSERT INTO pages (site_uuid, path, title, text, published_at) \
		VALUES ($1, $2, $3, $4, CASE WHEN $5 THEN CURRENT_TIMESTAMP ELSE NULL END) \
		RETURNING uuid, site_uuid, path, title, text, created_at, updated_at, published_at",
	)
	.bind(params.site_uuid)
	.bind(params.path)
	.bind(params.title)
	.bind(params.text)
	.bind(params.published)
	.fetch_one(executor)
	.await
	.map_err(|err| match get_failed_constraint(&err) {
		Some("pages_site_uuid_path") => {
			PageRepositoryError::PathExists(params.site_uuid, params.path.into())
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
		SET site_uuid = $2, path = $3, title = $4, text = $5, updated_at = CURRENT_TIMESTAMP \
		WHERE uuid = $1 \
		RETURNING uuid, site_uuid, path, title, text, created_at, updated_at, published_at",
	)
	.bind(uuid)
	.bind(params.site_uuid)
	.bind(params.path)
	.bind(params.title)
	.bind(params.text)
	.fetch_optional(executor)
	.await
	.map_err(|err| match get_failed_constraint(&err) {
		Some("pages_site_uuid_path") => {
			PageRepositoryError::PathExists(params.site_uuid, params.path.into())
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
		RETURNING uuid, site_uuid, path, title, text, created_at, updated_at, published_at",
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
