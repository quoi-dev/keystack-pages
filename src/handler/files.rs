use axum::extract::{multipart::MultipartError, Multipart, Path, State};
use axum::http::StatusCode;
use axum::Json;
use std::sync::Arc;
use axum::response::Response;
use crate::extractor::Auth;
use crate::model::{ErrorResp, UploadResp};
use crate::service::{AppState, FileServiceError};

fn map_multipart_error(err: MultipartError) -> ErrorResp {
	ErrorResp::new(err.status(), err.body_text())
}

pub async fn upload_file(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	mut multipart: Multipart,
) -> Result<Json<UploadResp>, ErrorResp> {
	while let Some(field) = multipart.next_field().await.map_err(map_multipart_error)? {
		if field.name() == Some("file") {
			return match state.files.upload(field).await {
				Ok(res) => Ok(Json(res)),
				Err(FileServiceError::Multipart(err)) => Err(map_multipart_error(err)),
				Err(err) => Err(err.into()),
			};
		}
	}
	Err(ErrorResp::new_static(
		StatusCode::BAD_REQUEST,
		"Missing file field",
	))
}

pub async fn download_file(
	State(state): State<Arc<AppState>>,
	Path(path): Path<String>,
) -> Result<Response, ErrorResp> {
	let res = match state.files.download(&path).await {
		Ok(res) => Ok(res),
		Err(FileServiceError::FileNotFound) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"File not found",
		)),
		Err(err) => Err(err.into()),
	}?;
	Ok(res)
}
