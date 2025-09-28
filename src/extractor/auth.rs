use std::sync::Arc;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::StatusCode;
use axum_extra::headers::Authorization;
use axum_extra::headers::authorization::Bearer;
use axum_extra::TypedHeader;
use crate::model::{ErrorResp, UserDetails};
use crate::service::{AppState, AuthServiceError};

pub struct Auth(pub UserDetails);

impl FromRequestParts<Arc<AppState>> for Auth {
	type Rejection = ErrorResp;

	async fn from_request_parts(
		parts: &mut Parts,
		state: &Arc<AppState>,
	) -> Result<Self, Self::Rejection> {
		let token = TypedHeader::<Authorization<Bearer>>::from_request_parts(parts, state)
			.await
			.map_err(|_| ErrorResp::new_static(StatusCode::UNAUTHORIZED, "Unauthorized"))?;
		let user = match state.auth.get_user_details(token.token()).await {
			Ok(user) => Ok(user),
			Err(AuthServiceError::InvalidCredentials) => Err(ErrorResp::new_static(
				StatusCode::UNAUTHORIZED,
				"Unauthorized",
			)),
			Err(err) => Err(err.into()),
		}?;
		Ok(Auth(user))
	}
}
