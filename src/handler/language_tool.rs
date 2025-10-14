use std::sync::Arc;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use crate::extractor::Auth;
use crate::model::{ErrorResp, LanguageToolCheckReq, LanguageToolCheckResp};
use crate::service::{AppState, LanguageToolServiceError};

pub async fn language_tool_check(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Json(req): Json<LanguageToolCheckReq>,
) -> Result<Json<LanguageToolCheckResp>, ErrorResp> {
	match state.language_tool.check(&req).await {
		Ok(resp) => Ok(Json(resp)),
		Err(LanguageToolServiceError::NotConfiguted) => Err(ErrorResp::new_static(
			StatusCode::NOT_IMPLEMENTED,
			"Language tool is not configured",
		)),
		Err(err) => Err(err.into()),
	}
}
