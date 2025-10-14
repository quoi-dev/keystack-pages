use std::convert::Infallible;
use std::fmt;
use std::fmt::Formatter;
use std::str::FromStr;
use ahash::AHashMap;
use chrono::{DateTime, Utc};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use crate::model::{CollectionMarkupRef, CollectionRef, CollectionRefRow, SiteDetails};

#[derive(Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PageType {
	Html,
	Text,
}

#[derive(Debug, Clone, FromRow)]
pub struct PageRow {
	pub uuid: Uuid,
	pub site_uuid: Uuid,
	pub path: String,
	pub lang: Option<String>,
	pub title: String,
	#[sqlx(rename = "type")]
	pub ty: String,
	pub created_at: DateTime<Utc>,
	pub updated_at: DateTime<Utc>,
	pub published_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, FromRow)]
pub struct CollectionPageRow {
	pub uuid: Uuid,
	pub site_uuid: Uuid,
	pub path: String,
	pub lang: Option<String>,
	pub title: String,
	#[sqlx(rename = "type")]
	pub ty: String,
	pub teaser: Option<String>,
	pub created_at: DateTime<Utc>,
	pub updated_at: DateTime<Utc>,
	pub published_at: Option<DateTime<Utc>>,
	pub position: Option<i32>,
}

#[derive(Debug, FromRow)]
pub struct PageDetailsRow {
	pub uuid: Uuid,
	pub site_uuid: Uuid,
	pub path: String,
	pub lang: Option<String>,
	pub title: String,
	#[sqlx(rename = "type")]
	pub ty: String,
	pub text: String,
	pub created_at: DateTime<Utc>,
	pub updated_at: DateTime<Utc>,
	pub published_at: Option<DateTime<Utc>>,
	#[sqlx(skip)]
	pub collections: Vec<CollectionRefRow>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Page {
	pub uuid: Uuid,
	pub site_uuid: Uuid,
	pub path: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub lang: Option<String>,
	pub title: String,
	#[serde(rename = "type")]
	pub ty: PageType,
	pub created_at: DateTime<Utc>,
	pub updated_at: DateTime<Utc>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub published_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CollectionPage {
	pub uuid: Uuid,
	pub site_uuid: Uuid,
	pub path: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub lang: Option<String>,
	pub title: String,
	#[serde(rename = "type")]
	pub ty: PageType,
	pub teaser: Option<String>,
	pub created_at: DateTime<Utc>,
	pub updated_at: DateTime<Utc>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub published_at: Option<DateTime<Utc>>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub position: Option<i32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PageDetails {
	pub uuid: Uuid,
	pub site_uuid: Uuid,
	pub path: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub lang: Option<String>,
	pub title: String,
	#[serde(rename = "type")]
	pub ty: PageType,
	pub text: String,
	pub collections: Vec<CollectionRef>,
	pub created_at: DateTime<Utc>,
	pub updated_at: DateTime<Utc>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub published_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PageLookupQuery {
	#[serde(flatten)]
	pub extra: AHashMap<String, String>,
}

#[derive(Debug, Clone)]
pub enum PageLookupOutcome {
	PageFound {
		site: SiteDetails,
		page: PageDetails,
		available_langs: Vec<Option<String>>,
		collection_pages: FxHashMap<CollectionMarkupRef, Vec<CollectionPage>>,
	},
	Redirect {
		url: String,
	},
	PageNotFound {
		site: SiteDetails,
		page: Option<PageDetails>,
		collection_pages: FxHashMap<CollectionMarkupRef, Vec<CollectionPage>>,
	},
	DomainNotFound,
	SitemapFound {
		content: String,
	},
	RobotsFound {
		content: String,
	},
}

#[derive(Debug, Clone, Deserialize)]
pub struct PageCreateReq {
	pub site_uuid: Uuid,
	pub path: String,
	pub lang: Option<String>,
	pub title: String,
	#[serde(rename = "type")]
	pub ty: PageType,
	pub text: String,
	#[serde(default)]
	pub collections: Vec<Uuid>,
	#[serde(default)]
	pub published: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PageUpdateReq {
	pub site_uuid: Uuid,
	pub path: String,
	pub lang: Option<String>,
	pub title: String,
	#[serde(rename = "type")]
	pub ty: PageType,
	pub text: String,
	#[serde(default)]
	pub collections: Vec<Uuid>,
}

#[derive(Debug, Copy, Clone)]
pub struct PageInsertParams<'a> {
	pub site_uuid: Uuid,
	pub path: &'a str,
	pub lang: Option<&'a str>,
	pub title: &'a str,
	pub ty: PageType,
	pub teaser: Option<&'a str>,
	pub text: &'a str,
	pub published: bool,
}

#[derive(Debug, Copy, Clone)]
pub struct PageUpdateParams<'a> {
	pub site_uuid: Uuid,
	pub path: &'a str,
	pub lang: Option<&'a str>,
	pub title: &'a str,
	pub ty: PageType,
	pub teaser: Option<&'a str>,
	pub text: &'a str,
}

impl fmt::Display for PageType {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		write!(
			f,
			"{}",
			match self {
				PageType::Html => "HTML",
				PageType::Text => "TEXT",
			}
		)
	}
}

impl FromStr for PageType {
	type Err = Infallible;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		match s {
			"HTML" => Ok(PageType::Html),
			"TEXT" => Ok(PageType::Text),
			_ => Ok(PageType::Text),
		}
	}
}

impl From<PageRow> for Page {
	fn from(row: PageRow) -> Self {
		Self {
			uuid: row.uuid,
			site_uuid: row.site_uuid,
			path: row.path,
			lang: row.lang,
			title: row.title,
			ty: row.ty.parse().unwrap_or(PageType::Text),
			created_at: row.created_at,
			updated_at: row.updated_at,
			published_at: row.published_at,
		}
	}
}

impl From<CollectionPageRow> for CollectionPage {
	fn from(row: CollectionPageRow) -> Self {
		Self {
			uuid: row.uuid,
			site_uuid: row.site_uuid,
			path: row.path,
			lang: row.lang,
			title: row.title,
			ty: row.ty.parse().unwrap_or(PageType::Text),
			teaser: row.teaser,
			created_at: row.created_at,
			updated_at: row.updated_at,
			published_at: row.published_at,
			position: row.position,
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
			ty: row.ty.parse().unwrap_or(PageType::Text),
			text: row.text,
			collections: row.collections.into_iter().map(Into::into).collect(),
			created_at: row.created_at,
			updated_at: row.updated_at,
			published_at: row.published_at,
		}
	}
}

impl PageLookupQuery {
	pub fn get_page(&self, id: usize) -> Option<usize> {
		self.extra
			.get(&format!("p{id}"))
			.and_then(|s| s.parse().ok())
			.map(|n: usize| n.max(1))
	}

	pub fn set_page(&mut self, id: usize, page: usize) {
		if page > 1 {
			self.extra.insert(format!("p{id}"), page.to_string());
		} else {
			self.extra.remove(&format!("p{id}"));
		}
	}
}
