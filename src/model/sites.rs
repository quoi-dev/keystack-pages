use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct SiteRow {
	pub uuid: Uuid,
	pub domain: String,
	pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub struct SiteDetailsRow {
	pub uuid: Uuid,
	pub domain: String,
	pub fallback_lang: Option<String>,
	pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Site {
	pub uuid: Uuid,
	pub domain: String,
	pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SiteDetails {
	pub uuid: Uuid,
	pub domain: String,
	pub fallback_lang: Option<String>,
	pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SiteCreateReq {
	pub domain: String,
	pub fallback_lang: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SiteUpdateReq {
	pub domain: String,
	pub fallback_lang: Option<String>,
}

#[derive(Debug, Copy, Clone)]
pub struct SiteInsertParams<'a> {
	pub domain: &'a str,
	pub fallback_lang: Option<&'a str>,
}

#[derive(Debug, Copy, Clone)]
pub struct SiteUpdateParams<'a> {
	pub domain: &'a str,
	pub fallback_lang: Option<&'a str>,
}

impl From<SiteRow> for Site {
	fn from(row: SiteRow) -> Self {
		Self {
			uuid: row.uuid,
			domain: row.domain,
			created_at: row.created_at,
		}
	}
}

impl From<SiteDetailsRow> for SiteDetails {
	fn from(row: SiteDetailsRow) -> Self {
		Self {
			uuid: row.uuid,
			domain: row.domain,
			fallback_lang: row.fallback_lang,
			created_at: row.created_at,
		}
	}
}
