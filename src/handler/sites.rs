use std::sync::Arc;
use axum::extract::{Path, State};
use axum::Json;
use axum_extra::extract::Form;
use reqwest::StatusCode;
use uuid::Uuid;
use crate::extractor::Auth;
use crate::model::{ErrorResp, Site, SiteCreateReq, SiteDetails, SiteUpdateReq};
use crate::service::{AppState, SiteServiceError};

pub async fn get_all_sites(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
) -> Result<Json<Vec<Site>>, ErrorResp> {
	let rows = state.sites.find_all().await?;
	Ok(Json(rows.into_iter().map(Into::into).collect()))
}

pub async fn get_site_details(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(uuid): Path<Uuid>,
) -> Result<Json<SiteDetails>, ErrorResp> {
	match state.sites.find_details(uuid).await {
		Ok(site) => Ok(Json(site.into())),
		Err(SiteServiceError::SiteNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Site not found",
		)),
		Err(err) => Err(err.into()),
	}
}

pub async fn create_site(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Form(req): Form<SiteCreateReq>,
) -> Result<Json<SiteDetails>, ErrorResp> {
	match state.sites.create(req).await {
		Ok(row) => Ok(Json(row.into())),
		Err(SiteServiceError::InvalidDomain(_)) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Invalid domain",
		)),
		Err(SiteServiceError::InvalidGoogleTagId(_)) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Invalid Google Tag ID format",
		)),
		Err(SiteServiceError::InvalidFallbackLang(_)) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Invalid site fallback language",
		)),
		Err(SiteServiceError::InvalidNotFoundPath) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Invalid not found path",
		)),
		Err(SiteServiceError::FaviconNotFound) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Site favicon file not found",
		)),
		Err(SiteServiceError::DomainExists(_)) => Err(ErrorResp::new_static(
			StatusCode::CONFLICT,
			"Site domain already exists",
		)),
		Err(err) => Err(err.into()),
	}
}

pub async fn update_site(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(uuid): Path<Uuid>,
	Form(req): Form<SiteUpdateReq>,
) -> Result<Json<SiteDetails>, ErrorResp> {
	match state.sites.update(uuid, req).await {
		Ok(row) => Ok(Json(row.into())),
		Err(SiteServiceError::InvalidDomain(_)) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Invalid domain",
		)),
		Err(SiteServiceError::InvalidGoogleTagId(_)) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Invalid Google Tag ID format",
		)),
		Err(SiteServiceError::InvalidFallbackLang(_)) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Invalid site fallback language",
		)),
		Err(SiteServiceError::InvalidNotFoundPath) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Invalid not found path",
		)),
		Err(SiteServiceError::FaviconNotFound) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Site favicon file not found",
		)),
		Err(SiteServiceError::SiteNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Site not found",
		)),
		Err(SiteServiceError::DomainExists(_)) => Err(ErrorResp::new_static(
			StatusCode::CONFLICT,
			"Site domain already exists",
		)),
		Err(err) => Err(err.into()),
	}
}

pub async fn delete_site(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(uuid): Path<Uuid>,
) -> Result<StatusCode, ErrorResp> {
	match state.sites.delete(uuid).await {
		Ok(_) => Ok(StatusCode::NO_CONTENT),
		Err(SiteServiceError::SiteNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Site not found",
		)),
		Err(err) => Err(err.into()),
	}
}
