use axum::http::StatusCode;
use axum::Json;
use axum::response::{IntoResponse, Response};
use log::error;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ErrorResp {
	pub status_code: u16,
	pub status: &'static str,
	pub error: String,
}

impl ErrorResp {
	pub fn new(status_code: StatusCode, error: String) -> Self {
		Self {
			status_code: status_code.as_u16(),
			status: status_code.canonical_reason().unwrap_or("Unknown"),
			error,
		}
	}

	pub fn new_static(status_code: StatusCode, error: &'static str) -> Self {
		Self::new(status_code, error.into())
	}
}

impl<E: std::error::Error> From<E> for ErrorResp {
	fn from(value: E) -> Self {
		Self::new(StatusCode::INTERNAL_SERVER_ERROR, value.to_string())
	}
}

impl IntoResponse for ErrorResp {
	fn into_response(self) -> Response {
		let status_code =
			StatusCode::from_u16(self.status_code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
		if status_code == StatusCode::INTERNAL_SERVER_ERROR {
			error!("Internal Server Error: {}", self.error);
		}
		(status_code, Json(self)).into_response()
	}
}
