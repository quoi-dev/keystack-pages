use sqlx::{query, query_as, PgExecutor};
use thiserror::Error;
use uuid::Uuid;
use crate::model::{SiteDetailsRow, SiteInsertParams, SiteRow, SiteUpdateParams};
use crate::repository::get_failed_constraint;

#[derive(Debug, Error)]
pub enum SiteRepositoryError {
	#[error(transparent)]
	Sqlx(#[from] sqlx::Error),

	#[error("Site with uuid {0} not found")]
	UuidNotFound(Uuid),

	#[error("Site with domain {0:?} already exists")]
	DomainExists(String),

	#[error("Site favicon file not found")]
	FaviconFileNotFound,
}

pub async fn find_all_sites<'a, E: PgExecutor<'a>>(
	executor: E,
) -> Result<Vec<SiteRow>, SiteRepositoryError> {
	let rows = query_as::<_, SiteRow>(
		"SELECT uuid, domain, favicon_url, created_at FROM sites ORDER BY domain",
	)
	.fetch_all(executor)
	.await?;
	Ok(rows)
}

pub async fn find_site_by_uuid<'a, E: PgExecutor<'a>>(
	executor: E,
	uuid: Uuid,
) -> Result<Option<SiteDetailsRow>, SiteRepositoryError> {
	let row = query_as::<_, SiteDetailsRow>(
		"SELECT uuid, domain, fallback_lang, google_tag_id, privacy_policy_url, \
		favicon_url, not_found_path, sitemap_enabled, created_at \
		FROM sites \
		WHERE uuid = $1",
	)
	.bind(uuid)
	.fetch_optional(executor)
	.await?;
	Ok(row)
}

pub async fn find_site_by_domain<'a, E: PgExecutor<'a>>(
	executor: E,
	domain: &str,
) -> Result<Option<SiteDetailsRow>, SiteRepositoryError> {
	let row = query_as::<_, SiteDetailsRow>(
		"SELECT uuid, domain, fallback_lang, google_tag_id, privacy_policy_url, \
		favicon_url, not_found_path, sitemap_enabled, created_at \
		FROM sites \
		WHERE domain = $1",
	)
	.bind(domain)
	.fetch_optional(executor)
	.await?;
	Ok(row)
}

pub async fn insert_site<'a, E: PgExecutor<'a>>(
	executor: E,
	params: SiteInsertParams<'_>,
) -> Result<SiteDetailsRow, SiteRepositoryError> {
	let row = query_as::<_, SiteDetailsRow>(
		"INSERT INTO sites \
		(domain, fallback_lang, google_tag_id, privacy_policy_url, favicon_url, favicon_file_uuid, \
		not_found_path, sitemap_enabled) \
		VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
		RETURNING uuid, domain, fallback_lang, google_tag_id, privacy_policy_url, \
		favicon_url, not_found_path, sitemap_enabled, created_at",
	)
	.bind(params.domain)
	.bind(params.fallback_lang)
	.bind(params.google_tag_id)
	.bind(params.privacy_policy_url)
	.bind(params.favicon_url)
	.bind(params.favicon_file_uuid)
	.bind(params.not_found_path)
	.bind(params.sitemap_enabled)
	.fetch_one(executor)
	.await
	.map_err(|err| match get_failed_constraint(&err) {
		Some("sites_domain_key") => SiteRepositoryError::DomainExists(params.domain.into()),
		Some("sites_favicon_file_uuid_fkey") => SiteRepositoryError::FaviconFileNotFound,
		_ => err.into(),
	})?;
	Ok(row)
}

pub async fn update_site<'a, E: PgExecutor<'a>>(
	executor: E,
	uuid: Uuid,
	params: SiteUpdateParams<'_>,
) -> Result<SiteDetailsRow, SiteRepositoryError> {
	let row = query_as::<_, SiteDetailsRow>(
		"UPDATE sites \
		SET domain = $2, fallback_lang = $3, google_tag_id = $4, privacy_policy_url = $5, \
		favicon_url = $6, favicon_file_uuid = $7, not_found_path = $8, sitemap_enabled = $9 \
		WHERE uuid = $1 \
		RETURNING uuid, domain, fallback_lang, google_tag_id, privacy_policy_url, \
		favicon_url, not_found_path, sitemap_enabled, created_at",
	)
	.bind(uuid)
	.bind(params.domain)
	.bind(params.fallback_lang)
	.bind(params.google_tag_id)
	.bind(params.privacy_policy_url)
	.bind(params.favicon_url)
	.bind(params.favicon_file_uuid)
	.bind(params.not_found_path)
	.bind(params.sitemap_enabled)
	.fetch_optional(executor)
	.await
	.map_err(|err| match get_failed_constraint(&err) {
		Some("sites_domain_key") => SiteRepositoryError::DomainExists(params.domain.into()),
		Some("sites_favicon_file_uuid_fkey") => SiteRepositoryError::FaviconFileNotFound,
		_ => err.into(),
	})?;
	row.ok_or(SiteRepositoryError::UuidNotFound(uuid))
}

pub async fn delete_site<'a, E: PgExecutor<'a>>(
	executor: E,
	uuid: Uuid,
) -> Result<(), SiteRepositoryError> {
	let res = query("DELETE FROM sites WHERE uuid = $1")
		.bind(uuid)
		.execute(executor)
		.await?;
	if res.rows_affected() < 1 {
		return Err(SiteRepositoryError::UuidNotFound(uuid));
	}
	Ok(())
}
