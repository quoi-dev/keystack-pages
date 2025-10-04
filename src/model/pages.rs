use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct PageRow {
	pub uuid: Uuid,
	pub site_uuid: Uuid,
	pub path: String,
	pub lang: Option<String>,
	pub title: String,
	pub created_at: DateTime<Utc>,
	pub updated_at: DateTime<Utc>,
	pub published_at: Option<DateTime<Utc>>,
}

#[derive(Debug, FromRow)]
pub struct PageDetailsRow {
	pub uuid: Uuid,
	pub site_uuid: Uuid,
	pub path: String,
	pub lang: Option<String>,
	pub title: String,
	pub text: String,
	pub created_at: DateTime<Utc>,
	pub updated_at: DateTime<Utc>,
	pub published_at: Option<DateTime<Utc>>,
	#[sqlx(default)]
	pub fallback_lang: Option<String>,
	#[sqlx(default)]
	pub available_langs: Vec<Option<String>>,
	#[sqlx(default)]
	pub google_tag_id: Option<String>,
	#[sqlx(default)]
	pub privacy_policy_url: Option<String>,
	#[sqlx(default)]
	pub favicon_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Page {
	pub uuid: Uuid,
	pub site_uuid: Uuid,
	pub path: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub lang: Option<String>,
	pub title: String,
	pub created_at: DateTime<Utc>,
	pub updated_at: DateTime<Utc>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub published_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PageDetails {
	pub uuid: Uuid,
	pub site_uuid: Uuid,
	pub path: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub lang: Option<String>,
	pub title: String,
	pub text: String,
	pub created_at: DateTime<Utc>,
	pub updated_at: DateTime<Utc>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub published_at: Option<DateTime<Utc>>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub fallback_lang: Option<String>,
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub available_langs: Vec<Option<String>>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub google_tag_id: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub privacy_policy_url: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub favicon_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PageCreateReq {
	pub site_uuid: Uuid,
	pub path: String,
	pub lang: Option<String>,
	pub title: String,
	pub text: String,
	#[serde(default)]
	pub published: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PageUpdateReq {
	pub site_uuid: Uuid,
	pub path: String,
	pub lang: Option<String>,
	pub title: String,
	pub text: String,
}

#[derive(Debug, Copy, Clone)]
pub struct PageInsertParams<'a> {
	pub site_uuid: Uuid,
	pub path: &'a str,
	pub lang: Option<&'a str>,
	pub title: &'a str,
	pub text: &'a str,
	pub published: bool,
}

#[derive(Debug, Copy, Clone)]
pub struct PageUpdateParams<'a> {
	pub site_uuid: Uuid,
	pub path: &'a str,
	pub lang: Option<&'a str>,
	pub title: &'a str,
	pub text: &'a str,
}

impl From<PageRow> for Page {
	fn from(row: PageRow) -> Self {
		Self {
			uuid: row.uuid,
			site_uuid: row.site_uuid,
			path: row.path,
			lang: row.lang,
			title: row.title,
			created_at: row.created_at,
			updated_at: row.updated_at,
			published_at: row.published_at,
		}
	}
}

impl From<PageDetailsRow> for PageDetails {
	fn from(row: PageDetailsRow) -> Self {
		Self {
			uuid: row.uuid,
			site_uuid: row.site_uuid,
			path: row.path,
			lang: row.lang,
			title: row.title,
			text: row.text,
			created_at: row.created_at,
			updated_at: row.updated_at,
			published_at: row.published_at,
			fallback_lang: row.fallback_lang,
			available_langs: row.available_langs,
			google_tag_id: row.google_tag_id,
			privacy_policy_url: row.privacy_policy_url,
			favicon_url: row.favicon_url,
		}
	}
}
