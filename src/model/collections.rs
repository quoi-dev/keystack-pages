use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct CollectionRow {
	pub uuid: Uuid,
	pub site_uuid: Uuid,
	pub name: String,
	pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct CollectionDetailsRow {
	pub uuid: Uuid,
	pub site_uuid: Uuid,
	pub name: String,
	pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct CollectionRefRow {
	pub uuid: Uuid,
	pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Collection {
	pub uuid: Uuid,
	pub site_uuid: Uuid,
	pub name: String,
	pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CollectionDetails {
	pub uuid: Uuid,
	pub site_uuid: Uuid,
	pub name: String,
	pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionRef {
	pub uuid: Uuid,
	pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CollectionCreateReq {
	pub site_uuid: Uuid,
	pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CollectionUpdateReq {
	pub site_uuid: Uuid,
	pub name: String,
}

#[derive(Debug, Copy, Clone)]
pub struct CollectionInsertParams<'a> {
	pub site_uuid: Uuid,
	pub name: &'a str,
}

#[derive(Debug, Copy, Clone)]
pub struct CollectionUpdateParams<'a> {
	pub site_uuid: Uuid,
	pub name: &'a str,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CollectionPageOrderUpdateReq {
	#[serde(default)]
	pub page_order: Vec<Uuid>,
}

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
pub struct CollectionMarkupRef {
	pub uuid: Uuid,
	pub show_teasers: bool,
	pub page_size: Option<usize>,
	pub pagination_id: Option<usize>,
}

impl From<CollectionRow> for Collection {
	fn from(row: CollectionRow) -> Self {
		Self {
			uuid: row.uuid,
			site_uuid: row.site_uuid,
			name: row.name,
			created_at: row.created_at,
		}
	}
}

impl From<CollectionDetailsRow> for CollectionDetails {
	fn from(row: CollectionDetailsRow) -> Self {
		Self {
			uuid: row.uuid,
			site_uuid: row.site_uuid,
			name: row.name,
			created_at: row.created_at,
		}
	}
}

impl From<CollectionRefRow> for CollectionRef {
	fn from(row: CollectionRefRow) -> Self {
		Self {
			uuid: row.uuid,
			name: row.name,
		}
	}
}
