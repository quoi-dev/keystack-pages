use cipher::{BlockDecrypt, BlockEncrypt, KeyInit};
use std::io;
use std::sync::{Arc, Mutex};
use aes::Aes256;
use async_compat::CompatExt;
use axum::body::Body;
use thiserror::Error;
use axum::extract::multipart;
use axum::extract::multipart::MultipartError;
use axum::http::{header, HeaderValue};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use bytes::Bytes;
use chrono::Duration;
use futures::{TryStream, TryStreamExt};
use log::{error, info};
use regex::Regex;
use rustc_hash::FxHashSet;
use s3::error::S3Error;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use tokio::io::AsyncRead;
use uuid::Uuid;
use crate::config::AppConfig;
use crate::model::{FileInsertParams, FileRow, FileUpdateParams, UploadResp, UploadToBucketResult};
use crate::repository::{
	delete_file, find_file_by_hash, find_file_by_uuid, find_unused_files, insert_file, update_file,
	update_file_hash_and_size, FileRepositoryError,
};

#[derive(Debug, Error)]
pub enum FileServiceError {
	#[error(transparent)]
	Sqlx(#[from] sqlx::Error),

	#[error(transparent)]
	FileRepository(#[from] FileRepositoryError),

	#[error(transparent)]
	Multipart(#[from] MultipartError),

	#[error(transparent)]
	S3(#[from] S3Error),

	#[error("File not found")]
	FileNotFound,

	#[error("Multithreading error")]
	Multithreading,
}

pub struct FileService {
	config: Arc<AppConfig>,
	pool: PgPool,
	s3_bucket: s3::Bucket,
	upload_url_pattern: Regex,
}

impl FileService {
	fn s3_region(region: Option<&str>, endpoint: Option<&str>) -> s3::Region {
		let region_str = region.unwrap_or("us-east-1");
		if let Some(endpoint) = endpoint {
			s3::Region::Custom {
				region: region_str.into(),
				endpoint: endpoint.into(),
			}
		} else {
			region_str
				.parse()
				.expect("Invalid S3 region and no S3 endpoint provided")
		}
	}

	fn s3_credentials(access_key: &str, secret_key: &str) -> s3::creds::Credentials {
		s3::creds::Credentials::new(Some(access_key), Some(secret_key), None, None, None)
			.expect("Unable to create S3 credentials")
	}

	fn s3_bucket(
		endpoint: Option<&str>,
		region: Option<&str>,
		access_key: &str,
		secret_key: &str,
		name: &str,
	) -> s3::Bucket {
		let region = Self::s3_region(region, endpoint);
		let credentials = Self::s3_credentials(access_key, secret_key);
		let bucket = s3::Bucket::new(name, region, credentials)
			.expect("Unable to create S3 bucket instance");
		if endpoint.is_some() {
			*bucket.with_path_style()
		} else {
			*bucket
		}
	}

	pub fn new(config: Arc<AppConfig>, pool: PgPool) -> Arc<FileService> {
		let s3_bucket = Self::s3_bucket(
			config.s3_endpoint.as_deref(),
			config.s3_region.as_deref(),
			&config.s3_access_key,
			&config.s3_secret_key,
			&config.s3_bucket,
		);
		info!(
			"Using S3 bucket {:?} in region {:?}",
			s3_bucket.name, s3_bucket.region
		);

		let upload_url_pattern = Regex::new("/uploads/([A-Za-z0-9_-]{22})(?:[^A-Za-z0-9_-]|$)")
			.expect("Unable to compile upload url pattern");

		Arc::new(FileService {
			config,
			pool,
			s3_bucket,
			upload_url_pattern,
		})
	}

	fn filename_suffix(filename: Option<&str>) -> &str {
		filename
			.and_then(|s| s.rfind('.').map(|i| &s[i..]))
			.map(|s| s.split_once('/').map(|(s, _)| s).unwrap_or(s))
			.map(|s| s.split_once('?').map(|(s, _)| s).unwrap_or(s))
			.map(|s| s.split_once('#').map(|(s, _)| s).unwrap_or(s))
			.unwrap_or("")
	}

	fn field_mimetype<'a>(field: &'a multipart::Field<'_>) -> Option<&'a str> {
		field
			.content_type()
			.map(str::trim)
			.filter(|s| !s.is_empty())
	}

	fn normalize_mimetype(mimetype: Option<&str>) -> &str {
		mimetype.unwrap_or("application/octet-stream")
	}

	fn encode_upload_filename(&self, uuid: Uuid, suffix: &str) -> String {
		let secret = blake3::hash(self.config.upload_paths_secret.as_bytes());
		let cipher = Aes256::new(secret.as_bytes().into());
		let mut buffer = *uuid.as_bytes();
		cipher.encrypt_block(buffer.as_mut_slice().into());
		let name = BASE64_URL_SAFE_NO_PAD.encode(&buffer);
		format!("{name}{suffix}")
	}

	fn decode_upload_filename<'a>(&self, path: &'a str) -> Option<(Uuid, &'a str)> {
		let path = path.trim_start_matches('/');
		let (name, suffix) = path
			.find('.')
			.map(|pos| (&path[..pos], &path[pos..]))
			.unwrap_or((path, ""));
		let mut bytes = uuid::Bytes::default();
		if BASE64_URL_SAFE_NO_PAD
			.decode_slice(name.as_bytes(), &mut bytes)
			.is_err()
		{
			return None;
		}
		let secret = blake3::hash(self.config.upload_paths_secret.as_bytes());
		let cipher = Aes256::new(secret.as_bytes().into());
		cipher.decrypt_block(bytes.as_mut_slice().into());
		Some((Uuid::from_bytes(bytes), suffix))
	}

	async fn create_pending_upload(
		&self,
		path_suffix: &str,
		name: Option<&str>,
		mimetype: Option<&str>,
	) -> Result<FileRow, FileServiceError> {
		let row = insert_file(
			&self.pool,
			FileInsertParams {
				path_suffix,
				name,
				mimetype,
			},
		)
		.await?;
		Ok(row)
	}

	fn bucket_upload_path(uuid: Uuid, suffix: &str) -> String {
		let encoded_uuid = BASE64_URL_SAFE_NO_PAD.encode(uuid.as_bytes());
		format!(
			"/uploads/{}/{}/{}{}",
			&encoded_uuid[encoded_uuid.len() - 2..],
			&encoded_uuid[encoded_uuid.len() - 4..encoded_uuid.len() - 2],
			&encoded_uuid,
			suffix
		)
	}

	fn create_hasher() -> Arc<Mutex<Sha256>> {
		Arc::new(Mutex::new(Sha256::new()))
	}

	fn hashing_reader<S, E>(stream: S, hasher: Arc<Mutex<Sha256>>) -> impl AsyncRead
	where
		S: TryStream<Ok = Bytes, Error = E>,
		E: std::error::Error + Send + Sync + 'static,
	{
		stream
			.map_ok(move |chunk| {
				if let Ok(mut digest) = hasher.lock() {
					digest.update(&chunk);
				}
				chunk
			})
			.map_err(|err| io::Error::other(err))
			.into_async_read()
			.compat()
	}

	fn finish_hasher(hasher: Arc<Mutex<Sha256>>) -> Result<Vec<u8>, FileServiceError> {
		let hasher = Arc::into_inner(hasher).ok_or_else(|| FileServiceError::Multithreading)?;
		let hasher = hasher
			.into_inner()
			.map_err(|_| FileServiceError::Multithreading)?;
		Ok(hasher.finalize().to_vec())
	}

	async fn cleanup_failed_upload(&self, uuid: Uuid, upload_path: &str) {
		if let Err(err) = self.s3_bucket.delete_object(upload_path).await {
			error!("Error deleting upload {upload_path:?} from S3 bucket: {err}");
		}
		if let Err(err) = delete_file(&self.pool, uuid).await {
			error!("Error deleting upload {upload_path:?} ({uuid}) from database: {err}");
		}
	}

	async fn upload_to_bucket(
		&self,
		uuid: Uuid,
		upload_path: &str,
		field: multipart::Field<'_>,
	) -> Result<UploadToBucketResult, FileServiceError> {
		let mimetype = Self::field_mimetype(&field).map(str::to_owned);
		let hasher = Self::create_hasher();
		let mut reader = Self::hashing_reader(field, hasher.clone());
		let res = match self
			.s3_bucket
			.put_object_stream_with_content_type(
				&mut reader,
				&upload_path,
				Self::normalize_mimetype(mimetype.as_deref()),
			)
			.await
		{
			Ok(res) => res,
			Err(err) => {
				self.cleanup_failed_upload(uuid, &upload_path).await;
				return Err(match err {
					S3Error::Io(err) => match err.downcast::<MultipartError>() {
						Ok(err) => err.into(),
						Err(err) => S3Error::Io(err).into(),
					},
					_ => err.into(),
				});
			}
		};
		drop(reader);
		let hash = match Self::finish_hasher(hasher) {
			Ok(hash) => Ok(hash),
			Err(err) => {
				self.cleanup_failed_upload(uuid, &upload_path).await;
				Err(err)
			}
		}?;
		Ok(UploadToBucketResult {
			size: res.uploaded_bytes(),
			hash,
		})
	}

	async fn try_upsert_completed_upload(
		&self,
		uuid: Uuid,
		hash: &[u8],
		size: i64,
		name: Option<&str>,
		mimetype: Option<&str>,
	) -> Result<Option<FileRow>, FileServiceError> {
		match update_file_hash_and_size(&self.pool, uuid, hash, size).await {
			Ok(row) => Ok(Some(row)),
			Err(FileRepositoryError::HashNonUnique) => {
				let row = find_file_by_hash(&self.pool, hash).await?;
				if let Some(row) = &row {
					if row.name.as_deref() != name || row.mimetype.as_deref() != mimetype {
						return match update_file(
							&self.pool,
							row.uuid,
							FileUpdateParams {
								name: name.or(row.name.as_deref()),
								mimetype: mimetype.or(row.mimetype.as_deref()),
							},
						)
						.await
						{
							Ok(row) => Ok(Some(row)),
							Err(FileRepositoryError::FileNotFound(_)) => Ok(None),
							Err(err) => Err(err.into()),
						};
					}
				}
				Ok(row)
			}
			Err(err) => Err(err.into()),
		}
	}

	async fn upsert_completed_upload(
		&self,
		uuid: Uuid,
		hash: &[u8],
		size: i64,
		name: Option<&str>,
		mimetype: Option<&str>,
		upload_path: &str,
	) -> Result<FileRow, FileServiceError> {
		loop {
			match self
				.try_upsert_completed_upload(uuid, hash, size, name, mimetype)
				.await
			{
				Ok(Some(row)) => {
					if row.uuid != uuid {
						self.cleanup_failed_upload(uuid, upload_path).await;
					}
					return Ok(row);
				}
				Ok(None) => {}
				Err(err) => {
					self.cleanup_failed_upload(uuid, upload_path).await;
					return Err(err);
				}
			}
		}
	}

	pub async fn upload(
		&self,
		field: multipart::Field<'_>,
	) -> Result<UploadResp, FileServiceError> {
		let filename = field.file_name().map(str::to_owned);
		let mimetype = Self::field_mimetype(&field).map(str::to_owned);
		let suffix = Self::filename_suffix(filename.as_deref());
		let row = self
			.create_pending_upload(suffix, filename.as_deref(), mimetype.as_deref())
			.await?;
		let upload_path = Self::bucket_upload_path(row.uuid, suffix);
		let res = self.upload_to_bucket(row.uuid, &upload_path, field).await?;
		let row = self
			.upsert_completed_upload(
				row.uuid,
				&res.hash,
				res.size as i64,
				filename.as_deref(),
				mimetype.as_deref(),
				&upload_path,
			)
			.await?;
		Ok(UploadResp {
			url: format!(
				"/uploads/{}",
				self.encode_upload_filename(row.uuid, &row.path_suffix)
			),
		})
	}

	fn add_header<T: AsRef<str>>(
		response: &mut Response,
		name: header::HeaderName,
		value: Option<T>,
	) {
		let Some(value) = value else { return };
		let Ok(value) = HeaderValue::from_str(value.as_ref()) else {
			return;
		};
		response.headers_mut().insert(name, value);
	}

	pub async fn download(&self, path: &str) -> Result<Response, FileServiceError> {
		let Some((uuid, suffix)) = self.decode_upload_filename(path) else {
			return Err(FileServiceError::FileNotFound);
		};
		let Some(row) = find_file_by_uuid(&self.pool, uuid).await? else {
			return Err(FileServiceError::FileNotFound);
		};
		if suffix != row.path_suffix {
			return Err(FileServiceError::FileNotFound);
		}
		let Some(size) = row.size else {
			return Err(FileServiceError::FileNotFound);
		};
		let upload_path = Self::bucket_upload_path(uuid, suffix);
		let res = self.s3_bucket.get_object_stream(&upload_path).await?;
		match res.status_code {
			200..=299 => Ok(()),
			404 => Err(FileServiceError::FileNotFound),
			_ => Err(FileServiceError::S3(S3Error::HttpFail)),
		}?;
		let mut res = Body::from_stream(res.bytes).into_response();
		Self::add_header(&mut res, header::CONTENT_TYPE, row.mimetype.as_deref());
		Self::add_header(&mut res, header::CONTENT_LENGTH, Some(size.to_string()));
		/* Self::add_header(
			&mut res,
			header::CONTENT_DISPOSITION,
			row.name
				.map(|s| format!("attachment; filename=\"{}\"", urlencoding::encode(&s))),
		); */
		Self::add_header(
			&mut res,
			header::CACHE_CONTROL,
			Some("public, max-age=31536000, immutable"), // 1 year
		);
		Ok(res)
	}

	pub fn extract_file_uuids(&self, text: &str) -> FxHashSet<Uuid> {
		self.upload_url_pattern
			.captures_iter(text)
			.flat_map(|caps| {
				self.decode_upload_filename(&caps[1])
					.map(|(uuid, _)| uuid)
					.into_iter()
			})
			.collect()
	}

	pub fn extract_file_uuid(&self, url: &str) -> Option<Uuid> {
		let Some(cap) = self.upload_url_pattern.captures(url) else {
			return None;
		};
		if !url.starts_with(&cap[0]) {
			return None;
		}
		let Some((uuid, _)) = self.decode_upload_filename(&cap[1]) else {
			return None;
		};
		Some(uuid)
	}

	pub async fn delete_unused_files(&self) -> Result<(), FileServiceError> {
		loop {
			let rows = find_unused_files(&self.pool, Duration::days(1), 1024).await?;
			if rows.is_empty() {
				return Ok(());
			}
			for row in rows {
				let upload_path = Self::bucket_upload_path(row.uuid, &row.path_suffix);
				self.s3_bucket.delete_object(&upload_path).await?;
				info!("Deleted {upload_path:?} from S3 bucket");
				match delete_file(&self.pool, row.uuid).await {
					Ok(()) => Ok(()),
					Err(FileRepositoryError::FileNotFound(_)) => Ok(()),
					Err(err) => Err(err),
				}?;
			}
		}
	}

	pub fn start_unused_file_deleter(self: &Arc<Self>) {
		let cloned_self = self.clone();
		tokio::spawn(async move {
			let mut interval = tokio::time::interval(
				tokio::time::Duration::from_secs(60 * 60), // 1 hour
			);
			loop {
				interval.tick().await;
				if let Err(err) = cloned_self.delete_unused_files().await {
					error!("Unable to find and delete unused files: {err}");
				}
			}
		});
	}
}

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;
