use std::sync::Arc;
use axum::extract::{Path, State};
use axum::http::Uri;
use axum::response::Html;
use axum::Json;
use axum_extra::extract::{Form, Host};
use reqwest::StatusCode;
use uuid::Uuid;
use crate::extractor::Auth;
use crate::model::{ErrorResp, Page, PageCreateReq, PageDetails, PageUpdateReq};
use crate::service::{AppState, PageServiceError};

pub async fn get_page_html(
	State(state): State<Arc<AppState>>,
	Host(host): Host,
	uri: Uri,
) -> Result<Html<String>, ErrorResp> {
	match state
		.pages
		.find_details_by_domain_and_path(&host, uri.path())
		.await
	{
		Ok(page) => {
			let html = state.templates.render_page(page.into())?;
			Ok(Html(html))
		}
		Err(PageServiceError::SitePathNotFound(_, _)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Page not found",
		)),
		Err(err) => Err(err.into()),
	}
}

pub async fn get_admin_page(State(state): State<Arc<AppState>>) -> Result<Html<String>, ErrorResp> {
	let oauth_ctx = state.auth.get_oauth_context();
	let html = state.templates.render_index_page(oauth_ctx)?;
	Ok(Html(html))
}

pub async fn get_pages_by_site_uuid(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(site_uuid): Path<Uuid>,
) -> Result<Json<Vec<Page>>, ErrorResp> {
	let rows = state.pages.find_all_by_site_uuid(site_uuid).await?;
	Ok(Json(rows.into_iter().map(Into::into).collect()))
}

pub async fn get_page_details(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(uuid): Path<Uuid>,
) -> Result<Json<PageDetails>, ErrorResp> {
	match state.pages.find_details(uuid).await {
		Ok(page) => Ok(Json(page.into())),
		Err(PageServiceError::PageNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Page not found",
		)),
		Err(err) => Err(err.into()),
	}
}

pub async fn create_page(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(site_uuid): Path<Uuid>,
	Form(req): Form<PageCreateReq>,
) -> Result<Json<PageDetails>, ErrorResp> {
	if req.site_uuid != site_uuid {
		return Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Site uuid from path and body must match",
		));
	}
	match state.pages.create(req).await {
		Ok(page) => Ok(Json(page.into())),
		Err(PageServiceError::SiteNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Site not found",
		)),
		Err(PageServiceError::PathExists { .. }) => Err(ErrorResp::new_static(
			StatusCode::CONFLICT,
			"Page path already exists",
		)),
		Err(err) => Err(err.into()),
	}
}

pub async fn publish_page(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(uuid): Path<Uuid>,
) -> Result<Json<PageDetails>, ErrorResp> {
	match state.pages.publish(uuid).await {
		Ok(page) => Ok(Json(page.into())),
		Err(PageServiceError::PageNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Page not found",
		)),
		Err(err) => Err(err.into()),
	}
}

pub async fn unpublish_page(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(uuid): Path<Uuid>,
) -> Result<Json<PageDetails>, ErrorResp> {
	match state.pages.unpublish(uuid).await {
		Ok(page) => Ok(Json(page.into())),
		Err(PageServiceError::PageNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Page not found",
		)),
		Err(err) => Err(err.into()),
	}
}

pub async fn update_page(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(uuid): Path<Uuid>,
	Form(req): Form<PageUpdateReq>,
) -> Result<Json<PageDetails>, ErrorResp> {
	match state.pages.update(uuid, req).await {
		Ok(page) => Ok(Json(page.into())),
		Err(PageServiceError::PageNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Page not found",
		)),
		Err(PageServiceError::SiteNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Site not found",
		)),
		Err(PageServiceError::PathExists { .. }) => Err(ErrorResp::new_static(
			StatusCode::CONFLICT,
			"Page path already exists",
		)),
		Err(err) => Err(err.into()),
	}
}

pub async fn delete_page(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(uuid): Path<Uuid>,
) -> Result<StatusCode, ErrorResp> {
	match state.pages.delete(uuid).await {
		Ok(_) => Ok(StatusCode::NO_CONTENT),
		Err(PageServiceError::PageNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Page not found",
		)),
		Err(err) => Err(err.into()),
	}
}
