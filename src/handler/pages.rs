use std::sync::Arc;
use axum::extract::{Path, State};
use axum::http::Uri;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::Json;
use axum_extra::extract::{Form, Host};
use reqwest::StatusCode;
use rustc_hash::FxHashMap;
use uuid::Uuid;
use crate::extractor::{AcceptLanguages, Auth};
use crate::model::{ErrorResp, Page, PageCreateReq, PageDetails, PageDetailsRow, PageUpdateReq};
use crate::service::{AppState, PageServiceError};

pub async fn get_page_html(
	State(state): State<Arc<AppState>>,
	Host(host): Host,
	AcceptLanguages(languages): AcceptLanguages,
	uri: Uri,
) -> Result<Response, ErrorResp> {
	let trimmed_path = uri.path().trim_start_matches('/');
	let (lang, subpath) = trimmed_path.split_once('/').unwrap_or((trimmed_path, ""));
	let query_suffix = uri
		.query()
		.map(|value| format!("?{}", value))
		.unwrap_or_else(String::new);
	let row = match state
		.pages
		.find_details_by_domain_path_and_lang(&host, &format!("/{subpath}"), Some(lang))
		.await
	{
		Ok(details) => Ok(Some(details)),
		Err(PageServiceError::SitePathNotFound(_, _, _)) => Ok(None),
		Err(err) => Err(err),
	}?;
	if let Some(row) = row {
		let html = state.templates.render_page(row.into())?;
		return Ok(Html(html).into_response());
	}
	let rows = state
		.pages
		.find_all_details_by_domain_and_path(&host, uri.path())
		.await?;
	let fallback_lang = rows
		.iter()
		.filter_map(|row| row.fallback_lang.clone())
		.next();
	let mut pages: FxHashMap<Option<String>, PageDetailsRow> = rows
		.into_iter()
		.map(|row| (row.lang.clone(), row))
		.collect();
	if let Some(page) = pages.remove(&None) {
		let html = state.templates.render_page(page.into())?;
		return Ok(Html(html).into_response());
	}
	for lang in languages {
		let Some(page) = pages.remove(&Some(lang.clone())) else {
			continue;
		};
		return Ok(
			Redirect::to(&format!("/{}{}{}", lang, page.path, query_suffix)).into_response(),
		);
	}
	if let Some(fallback_lang) = fallback_lang {
		if let Some(page) = pages.remove(&Some(fallback_lang.clone())) {
			return Ok(
				Redirect::to(&format!("/{}{}{}", fallback_lang, page.path, query_suffix))
					.into_response(),
			);
		}
	}
	Err(ErrorResp::new_static(
		StatusCode::NOT_FOUND,
		"Page not found",
	))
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
		Err(PageServiceError::PathExists(_, _, _)) => Err(ErrorResp::new_static(
			StatusCode::CONFLICT,
			"Page path already exists",
		)),
		Err(PageServiceError::InvalidPath(_)) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Invalid page path",
		)),
		Err(PageServiceError::InvalidLang(_)) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Invalid page language",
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
		Err(PageServiceError::PathExists(_, _, _)) => Err(ErrorResp::new_static(
			StatusCode::CONFLICT,
			"Page path already exists",
		)),
		Err(PageServiceError::InvalidPath(_)) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Invalid page path",
		)),
		Err(PageServiceError::InvalidLang(_)) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Invalid page language",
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
