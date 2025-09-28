mod auth;
mod pages;

use std::sync::Arc;
use axum::Router;
use axum::routing::get;
use tower_http::services::{ServeDir, ServeFile};
use crate::service::AppState;

use auth::*;
use pages::*;

pub fn build_router(state: Arc<AppState>) -> Router {
	let spec: serde_json::Value = serde_yaml::from_str(include_str!("../../openapi.yaml"))
		.expect("Unable to parse OpenAPI spec");

	Router::new()
		// Auth
		.route("/api/auth/oauth-ctx", get(get_oauth_context))
		.route("/api/auth", get(get_my_details))
		// Static
		.fallback(get(get_admin_page))
		.nest_service("/favicon.ico", ServeFile::new("./dist/favicon.ico"))
		.nest_service(
			"/static",
			ServeDir::new("./dist/static").precompressed_gzip(),
		)
		// OpenAPI
		.merge(
			utoipa_swagger_ui::SwaggerUi::new("/swagger-ui")
				.external_url_unchecked("/api/docs", spec)
				.config(utoipa_swagger_ui::Config::default().persist_authorization(true))
				.oauth(
					utoipa_swagger_ui::oauth::Config::default()
						.client_id(&state.config.oauth_client_id)
						.client_secret(&state.config.oauth_client_secret),
				),
		)
		.with_state(state)
}
