mod auth;
mod language_tool;
mod pages;
mod sites;
mod collections;
mod files;

use std::sync::Arc;
use axum::extract::DefaultBodyLimit;
use axum::Router;
use axum::routing::{delete, get, post, put};
use log::info;
use tower_http::services::{ServeDir, ServeFile};
use crate::service::AppState;

use auth::*;
use language_tool::*;
use pages::*;
use sites::*;
use collections::*;
use files::*;

fn build_spec(state: &AppState) -> serde_json::Value {
	let mut spec: serde_json::Value = serde_yaml::from_str(include_str!("../../openapi.yaml"))
		.expect("Unable to parse OpenAPI spec");

	if let Some(serde_json::Value::Object(flow)) =
		spec.pointer_mut("/components/securitySchemes/oauth/flows/authorizationCode")
	{
		flow.insert(
			"authorizationUrl".into(),
			serde_json::Value::String(state.config.oauth_authorize_url.clone()),
		);
		flow.insert(
			"tokenUrl".into(),
			serde_json::Value::String(state.config.oauth_token_endpoint_url.clone()),
		);
	}

	spec
}

pub fn build_admin_router(state: Arc<AppState>) -> Router {
	let max_upload_size = state.config.max_upload_size.unwrap_or(10 * 1024 * 1024);
	info!("Max upload size: {}", max_upload_size);

	let spec = build_spec(state.as_ref());

	Router::new()
		// Auth
		.route("/api/auth/oauth-ctx", get(get_oauth_context))
		.route("/api/auth", get(get_my_details))
		.route("/api/language-tool/check", post(language_tool_check))
		// Sites
		.route("/api/sites", get(get_all_sites))
		.route("/api/site", post(create_site))
		.route("/api/site/{uuid}", get(get_site_details))
		.route("/api/site/{uuid}", put(update_site))
		.route("/api/site/{uuid}", delete(delete_site))
		// Pages
		.route("/api/site/{site_uuid}/pages", get(get_pages_by_site_uuid))
		.route("/api/site/{site_uuid}/page", post(create_page))
		.route("/api/page/{uuid}", get(get_page_details))
		.route("/api/page/{uuid}", put(update_page))
		.route("/api/page/{uuid}", delete(delete_page))
		.route("/api/page/{uuid}/publish", post(publish_page))
		.route("/api/page/{uuid}/publish", delete(unpublish_page))
		// Collections
		.route(
			"/api/site/{site_uuid}/collections",
			get(get_collections_by_site_uuid),
		)
		.route("/api/site/{site_uuid}/collection", post(create_collection))
		.route("/api/collection/{uuid}", get(get_collection_details))
		.route("/api/collection/{uuid}", put(update_collection))
		.route("/api/collection/{uuid}", delete(delete_collection))
		.route("/api/collection/{uuid}/pages", get(get_collection_pages))
		.route(
			"/api/collection/{uuid}/pages/order",
			put(update_collection_page_order),
		)
		// Files
		.route(
			"/api/upload",
			post(upload_file).layer(DefaultBodyLimit::max(max_upload_size)),
		)
		.route("/uploads/{*path}", get(download_file))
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
						.client_id(&state.config.oauth_client_id),
				),
		)
		.with_state(state)
}

pub fn build_router(state: Arc<AppState>) -> Router {
	Router::new()
		.route("/uploads/{*path}", get(download_file))
		.fallback(get(get_page_content))
		.nest_service(
			"/static",
			ServeDir::new("./dist/static").precompressed_gzip(),
		)
		.with_state(state)
}
