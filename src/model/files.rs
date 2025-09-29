use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct UploadToBucketResult {
	pub size: usize,
	pub hash: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct FileInsertParams<'a> {
	pub path_suffix: &'a str,
	pub name: Option<&'a str>,
	pub mimetype: Option<&'a str>,
}

#[derive(Debug, Clone)]
pub struct FileUpdateParams<'a> {
	pub name: Option<&'a str>,
	pub mimetype: Option<&'a str>,
}

#[derive(Debug, Clone, FromRow)]
pub struct FileRow {
	pub uuid: Uuid,
	pub path_suffix: String,
	pub size: Option<i64>,
	#[allow(dead_code)]
	pub hash: Option<Vec<u8>>,
	pub name: Option<String>,
	pub mimetype: Option<String>,
	#[allow(dead_code)]
	pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UploadResp {
	pub url: String,
}
