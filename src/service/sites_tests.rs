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
			privacy_policy_url: None,
			favicon_url: None,
			not_found_path: None,
			sitemap_enabled: true,
		})
		.await
		.unwrap();

	let result = state
		.sites
		.create(SiteCreateReq {
			domain: domain.clone(),
			fallback_lang: None,
			google_tag_id: None,
			privacy_policy_url: None,
			favicon_url: None,
			not_found_path: None,
			sitemap_enabled: true,
		})
		.await;

	assert_matches!(result, Err(SiteServiceError::DomainExists(err_domain)) if err_domain == domain);
}

#[tokio::test]
async fn creating_site_with_empty_domain_returns_error() {
	let state = AppState::new_test().await;

	let result = state
		.sites
		.create(SiteCreateReq {
			domain: "  	  ".into(),
			fallback_lang: None,
			google_tag_id: None,
			privacy_policy_url: None,
			favicon_url: None,
			not_found_path: None,
			sitemap_enabled: true,
		})
		.await;

	assert_matches!(
		result,
		Err(SiteServiceError::InvalidDomain(err_domain)) if err_domain.is_empty()
	);
}

#[tokio::test]
async fn creating_site_normalizes_domain() {
	let state = AppState::new_test().await;
	let domain = format!("{}.Example.COM", Uuid::now_v7());
	let expected_domain = domain.to_ascii_lowercase();

	let site = state
		.sites
		.create(SiteCreateReq {
			domain: format!("  {}  ", domain),
			fallback_lang: None,
			google_tag_id: None,
			privacy_policy_url: None,
			favicon_url: None,
			not_found_path: None,
			sitemap_enabled: true,
		})
		.await
		.unwrap();

	assert_eq!(site.domain, expected_domain);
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
			privacy_policy_url: None,
			favicon_url: None,
			not_found_path: None,
			sitemap_enabled: true,
		})
		.await
		.unwrap();

	let site_two = state
		.sites
		.create(SiteCreateReq {
			domain: domain_two,
			fallback_lang: None,
			google_tag_id: None,
			privacy_policy_url: None,
			favicon_url: None,
			not_found_path: None,
			sitemap_enabled: true,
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
				privacy_policy_url: None,
				favicon_url: None,
				not_found_path: None,
				sitemap_enabled: true,
			},
		)
		.await;

	assert_matches!(
		result,
		Err(SiteServiceError::DomainExists(err_domain)) if err_domain == site_one.domain
	);
}

#[tokio::test]
async fn updating_site_with_empty_domain_returns_error() {
	let state = AppState::new_test().await;
	let domain = format!("{}.example.com", Uuid::now_v7());

	let site = state
		.sites
		.create(SiteCreateReq {
			domain,
			fallback_lang: None,
			google_tag_id: None,
			privacy_policy_url: None,
			favicon_url: None,
			not_found_path: None,
			sitemap_enabled: true,
		})
		.await
		.unwrap();

	let result = state
		.sites
		.update(
			site.uuid,
			SiteUpdateReq {
				domain: " 	 ".into(),
				fallback_lang: None,
				google_tag_id: None,
				privacy_policy_url: None,
				favicon_url: None,
				not_found_path: None,
				sitemap_enabled: true,
			},
		)
		.await;

	assert_matches!(
		result,
		Err(SiteServiceError::InvalidDomain(err_domain)) if err_domain.is_empty()
	);
}

#[tokio::test]
async fn updating_site_normalizes_domain() {
	let state = AppState::new_test().await;
	let domain = format!("{}.example.com", Uuid::now_v7());

	let site = state
		.sites
		.create(SiteCreateReq {
			domain,
			fallback_lang: None,
			google_tag_id: None,
			privacy_policy_url: None,
			favicon_url: None,
			not_found_path: None,
			sitemap_enabled: true,
		})
		.await
		.unwrap();

	let updated_domain = format!("{}.Example.COM", Uuid::now_v7());
	let expected_domain = updated_domain.to_ascii_lowercase();

	let site = state
		.sites
		.update(
			site.uuid,
			SiteUpdateReq {
				domain: format!("  {}  ", updated_domain),
				fallback_lang: None,
				google_tag_id: None,
				privacy_policy_url: None,
				favicon_url: None,
				not_found_path: None,
				sitemap_enabled: true,
			},
		)
		.await
		.unwrap();

	assert_eq!(site.domain, expected_domain);
}
