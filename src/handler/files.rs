use axum::extract::{multipart::MultipartError, Multipart, Path, State};
use axum::http::StatusCode;
use axum::Json;
use std::sync::Arc;
use axum::response::Response;
use crate::extractor::Auth;
use crate::model::{ErrorResp, UploadResp};
use crate::service::{AppState, FileServiceError};

pub async fn upload_file(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	mut multipart: Multipart,
) -> Result<Json<UploadResp>, ErrorResp> {
	loop {
		let field = match multipart.next_field().await {
			Ok(Some(field)) => field,
			Ok(None) => break,
			Err(err) => {
				let status = err.status();
				return Err(match status {
					StatusCode::PAYLOAD_TOO_LARGE => ErrorResp::new_static(
						StatusCode::PAYLOAD_TOO_LARGE,
						"Uploaded file too large",
					),
					StatusCode::BAD_REQUEST => {
						ErrorResp::new_static(StatusCode::BAD_REQUEST, "Invalid multipart payload")
					}
					_ => err.into(),
				});
			}
		};
		if field.name() == Some("file") {
			let res = state.files.upload(field).await?;
			return Ok(Json(res));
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
