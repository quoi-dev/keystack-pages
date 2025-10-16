use std::sync::Arc;
use axum::extract::{Path, State};
use axum::http::Uri;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::Json;
use axum_extra::extract::{Form, Host, Query};
use axum_extra::headers::ContentType;
use axum_extra::TypedHeader;
use reqwest::StatusCode;
use uuid::Uuid;
use crate::extractor::{AcceptLanguages, Auth};
use crate::model::{
	ErrorResp, Page, PageCreateReq, PageDetails, PageLookupOutcome, PageLookupQuery, PageType,
	PageUpdateReq, PagedQuery, PagedResp,
};
use crate::service::{AppState, PageServiceError};

pub async fn get_page_content(
	State(state): State<Arc<AppState>>,
	Host(host): Host,
	AcceptLanguages(languages): AcceptLanguages,
	Query(query): Query<PageLookupQuery>,
	uri: Uri,
) -> Result<Response, ErrorResp> {
	let langs = languages.iter().map(String::as_str).collect::<Vec<_>>();
	match state
		.pages
		.lookup(&host.to_ascii_lowercase(), uri.path(), &langs, &query)
		.await?
	{
		PageLookupOutcome::PageFound {
			page,
			site,
			available_langs,
			collection_pages,
		} => match page.ty {
			PageType::Text => Ok(page.text.into_response()),
			PageType::Html => {
				let html = state.templates.render_page(
					site,
					page,
					available_langs,
					collection_pages,
					query,
				)?;
				Ok(Html(html).into_response())
			}
		},
		PageLookupOutcome::Redirect { url, .. } => {
			let query = uri.query().map(|q| format!("?{q}")).unwrap_or_default();
			Ok(Redirect::to(&format!("{url}{query}")).into_response())
		}
		PageLookupOutcome::PageNotFound {
			page: Some(page),
			site,
			collection_pages,
		} => match page.ty {
			PageType::Text => Ok((StatusCode::NOT_FOUND, page.text).into_response()),
			PageType::Html => {
				let html =
					state
						.templates
						.render_page(site, page, Vec::new(), collection_pages, query)?;
				Ok((StatusCode::NOT_FOUND, Html(html)).into_response())
			}
		},
		PageLookupOutcome::PageNotFound { page: None, .. } | PageLookupOutcome::DomainNotFound => {
			Err(ErrorResp::new_static(
				StatusCode::NOT_FOUND,
				"Page not found",
			))
		}
		PageLookupOutcome::SitemapFound { content } => {
			Ok((TypedHeader(ContentType::xml()), content).into_response())
		}
		PageLookupOutcome::RobotsFound { content } => {
			Ok((TypedHeader(ContentType::text_utf8()), content).into_response())
		}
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
	Query(query): Query<PagedQuery>,
) -> Result<Json<PagedResp<Page>>, ErrorResp> {
	query.validate()?;
	let rows = state.pages.find_all_by_site_uuid(site_uuid, query).await?;
	Ok(Json(rows.map(Into::into)))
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
		Err(PageServiceError::CollectionUuidNotFound) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Collection uuid not found",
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
		Err(PageServiceError::CollectionUuidNotFound) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Collection uuid not found",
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
