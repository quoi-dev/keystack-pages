use std::sync::Arc;
use axum::extract::State;
use axum::response::Html;
use crate::model::ErrorResp;
use crate::service::AppState;

pub async fn get_admin_page(State(state): State<Arc<AppState>>) -> Result<Html<String>, ErrorResp> {
	let oauth_ctx = state.auth.get_oauth_context();
	let html = state.templates.render_index_page(oauth_ctx)?;
	Ok(Html(html))
}
