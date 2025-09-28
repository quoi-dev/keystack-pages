use std::sync::Arc;
use axum::extract::State;
use axum::Json;
use crate::extractor::Auth;
use crate::model::{ErrorResp, OAuthContext, UserDetails};
use crate::service::AppState;

pub async fn get_oauth_context(
	State(state): State<Arc<AppState>>,
) -> Result<Json<OAuthContext>, ErrorResp> {
	Ok(Json(state.auth.get_oauth_context()))
}

pub async fn get_my_details(Auth(user): Auth) -> Result<Json<UserDetails>, ErrorResp> {
	Ok(Json(user))
}
