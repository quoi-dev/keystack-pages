use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct SiteRow {
	pub uuid: Uuid,
	pub domain: String,
	pub favicon_url: Option<String>,
	pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub struct SiteDetailsRow {
	pub uuid: Uuid,
	pub domain: String,
	pub fallback_lang: Option<String>,
	pub google_tag_id: Option<String>,
	pub privacy_policy_url: Option<String>,
	pub favicon_url: Option<String>,
	pub not_found_path: Option<String>,
	pub sitemap_enabled: bool,
	pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Site {
	pub uuid: Uuid,
	pub domain: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub favicon_url: Option<String>,
	pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SiteDetails {
	pub uuid: Uuid,
	pub domain: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub fallback_lang: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub google_tag_id: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub privacy_policy_url: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub favicon_url: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub not_found_path: Option<String>,
	pub sitemap_enabled: bool,
	pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SiteCreateReq {
	pub domain: String,
	pub fallback_lang: Option<String>,
	pub google_tag_id: Option<String>,
	pub privacy_policy_url: Option<String>,
	pub favicon_url: Option<String>,
	pub not_found_path: Option<String>,
	pub sitemap_enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SiteUpdateReq {
	pub domain: String,
	pub fallback_lang: Option<String>,
	pub google_tag_id: Option<String>,
	pub privacy_policy_url: Option<String>,
	pub favicon_url: Option<String>,
	pub not_found_path: Option<String>,
	pub sitemap_enabled: bool,
}

#[derive(Debug, Copy, Clone)]
pub struct SiteInsertParams<'a> {
	pub domain: &'a str,
	pub fallback_lang: Option<&'a str>,
	pub google_tag_id: Option<&'a str>,
	pub privacy_policy_url: Option<&'a str>,
	pub favicon_url: Option<&'a str>,
	pub favicon_file_uuid: Option<Uuid>,
	pub not_found_path: Option<&'a str>,
	pub sitemap_enabled: bool,
}

#[derive(Debug, Copy, Clone)]
pub struct SiteUpdateParams<'a> {
	pub domain: &'a str,
	pub fallback_lang: Option<&'a str>,
	pub google_tag_id: Option<&'a str>,
	pub privacy_policy_url: Option<&'a str>,
	pub favicon_url: Option<&'a str>,
	pub favicon_file_uuid: Option<Uuid>,
	pub not_found_path: Option<&'a str>,
	pub sitemap_enabled: bool,
}

impl From<SiteRow> for Site {
	fn from(row: SiteRow) -> Self {
		Self {
			uuid: row.uuid,
			domain: row.domain,
			favicon_url: row.favicon_url,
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
			google_tag_id: row.google_tag_id,
			privacy_policy_url: row.privacy_policy_url,
			favicon_url: row.favicon_url,
			not_found_path: row.not_found_path,
			sitemap_enabled: row.sitemap_enabled,
			created_at: row.created_at,
		}
	}
}
