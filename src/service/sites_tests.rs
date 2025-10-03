use assert_matches::assert_matches;
use uuid::Uuid;
use crate::model::{SiteCreateReq, SiteUpdateReq};
use crate::service::{AppState, SiteServiceError};

#[tokio::test]
async fn creating_site_with_existing_domain_returns_error() {
	let state = AppState::new_test().await;
	let domain = format!("{}.example.com", Uuid::now_v7());

	state
		.sites
		.create(SiteCreateReq {
			domain: domain.clone(),
			fallback_lang: None,
			google_tag_id: None,
		})
		.await
		.unwrap();

	let result = state
		.sites
		.create(SiteCreateReq {
			domain: domain.clone(),
			fallback_lang: None,
			google_tag_id: None,
		})
		.await;

	assert_matches!(result, Err(SiteServiceError::DomainExists(err_domain)) if err_domain == domain);
}

#[tokio::test]
async fn updating_site_to_existing_domain_returns_error() {
	let state = AppState::new_test().await;
	let domain_one = format!("{}.example.com", Uuid::now_v7());
	let domain_two = format!("{}.example.com", Uuid::now_v7());

	let site_one = state
		.sites
		.create(SiteCreateReq {
			domain: domain_one.clone(),
			fallback_lang: None,
			google_tag_id: None,
		})
		.await
		.unwrap();

	let site_two = state
		.sites
		.create(SiteCreateReq {
			domain: domain_two,
			fallback_lang: None,
			google_tag_id: None,
		})
		.await
		.unwrap();

	let result = state
		.sites
		.update(
			site_two.uuid,
			SiteUpdateReq {
				domain: site_one.domain.clone(),
				fallback_lang: None,
				google_tag_id: None,
			},
		)
		.await;

	assert_matches!(
		result,
		Err(SiteServiceError::DomainExists(err_domain)) if err_domain == site_one.domain
	);
}
