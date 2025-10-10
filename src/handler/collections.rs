use std::sync::Arc;
use axum::extract::{Path, State};
use axum::Json;
use axum_extra::extract::Form;
use reqwest::StatusCode;
use uuid::Uuid;
use crate::extractor::Auth;
use crate::model::{
	Collection, CollectionCreateReq, CollectionDetails, CollectionPage,
	CollectionPageOrderUpdateReq, CollectionUpdateReq, ErrorResp,
};
use crate::service::{AppState, CollectionServiceError};

pub async fn get_collections_by_site_uuid(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(site_uuid): Path<Uuid>,
) -> Result<Json<Vec<Collection>>, ErrorResp> {
	let rows = state
		.collections
		.find_all_by_site_uuid(site_uuid)
		.await?
		.into_iter()
		.map(Into::into)
		.collect();
	Ok(Json(rows))
}

pub async fn get_collection_pages(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(uuid): Path<Uuid>,
) -> Result<Json<Vec<CollectionPage>>, ErrorResp> {
	match state.collections.find_pages(uuid).await {
		Ok(pages) => Ok(Json(pages.into_iter().map(Into::into).collect())),
		Err(CollectionServiceError::CollectionNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Collection not found",
		)),
		Err(err) => Err(err.into()),
	}
}

pub async fn get_collection_details(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(uuid): Path<Uuid>,
) -> Result<Json<CollectionDetails>, ErrorResp> {
	match state.collections.find_details(uuid).await {
		Ok(collection) => Ok(Json(collection.into())),
		Err(CollectionServiceError::CollectionNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Collection not found",
		)),
		Err(err) => Err(err.into()),
	}
}

pub async fn create_collection(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(site_uuid): Path<Uuid>,
	Form(req): Form<CollectionCreateReq>,
) -> Result<Json<CollectionDetails>, ErrorResp> {
	if req.site_uuid != site_uuid {
		return Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Site uuid from path and body must match",
		));
	}
	match state.collections.create(req).await {
		Ok(collection) => Ok(Json(collection.into())),
		Err(CollectionServiceError::SiteNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Site not found",
		)),
		Err(CollectionServiceError::InvalidName) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Invalid collection name",
		)),
		Err(err) => Err(err.into()),
	}
}

pub async fn update_collection(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(uuid): Path<Uuid>,
	Form(req): Form<CollectionUpdateReq>,
) -> Result<Json<CollectionDetails>, ErrorResp> {
	match state.collections.update(uuid, req).await {
		Ok(collection) => Ok(Json(collection.into())),
		Err(CollectionServiceError::CollectionNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Collection not found",
		)),
		Err(CollectionServiceError::SiteNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Site not found",
		)),
		Err(CollectionServiceError::InvalidName) => Err(ErrorResp::new_static(
			StatusCode::BAD_REQUEST,
			"Invalid collection name",
		)),
		Err(err) => Err(err.into()),
	}
}

pub async fn delete_collection(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(uuid): Path<Uuid>,
) -> Result<StatusCode, ErrorResp> {
	match state.collections.delete(uuid).await {
		Ok(_) => Ok(StatusCode::NO_CONTENT),
		Err(CollectionServiceError::CollectionNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Collection not found",
		)),
		Err(err) => Err(err.into()),
	}
}

pub async fn update_collection_page_order(
	State(state): State<Arc<AppState>>,
	Auth(_): Auth,
	Path(uuid): Path<Uuid>,
	Json(req): Json<CollectionPageOrderUpdateReq>,
) -> Result<Json<Vec<CollectionPage>>, ErrorResp> {
	match state
		.collections
		.update_page_positions(uuid, &req.page_order)
		.await
	{
		Ok(pages) => Ok(Json(pages.into_iter().map(Into::into).collect())),
		Err(CollectionServiceError::CollectionNotFound(_)) => Err(ErrorResp::new_static(
			StatusCode::NOT_FOUND,
			"Collection not found",
		)),
		Err(err) => Err(err.into()),
	}
}
