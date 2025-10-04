use assert_matches::assert_matches;
use uuid::Uuid;
use crate::model::{PageCreateReq, PageUpdateReq, SiteCreateReq};
use crate::service::{AppState, PageServiceError};

#[tokio::test]
async fn updating_page_to_existing_path_returns_error() {
	let state = AppState::new_test().await;
	let domain = format!("{}.example.com", Uuid::now_v7());
	let site = state
		.sites
		.create(SiteCreateReq {
			domain: domain,
			fallback_lang: None,
			google_tag_id: None,
			privacy_policy_url: None,
			favicon_url: None,
		})
		.await
		.unwrap();

	let page_one = state
		.pages
		.create(PageCreateReq {
			site_uuid: site.uuid,
			path: "/first".into(),
			lang: None,
			title: "First".into(),
			text: "First text".into(),
			published: false,
		})
		.await
		.unwrap();

	let page_two = state
		.pages
		.create(PageCreateReq {
			site_uuid: site.uuid,
			path: "/second".into(),
			lang: None,
			title: "Second".into(),
			text: "Second text".into(),
			published: false,
		})
		.await
		.unwrap();

	let existing_path = page_one.path.clone();
	let existing_lang = page_one.lang.clone();
	let result = state
		.pages
		.update(
			page_two.uuid,
			PageUpdateReq {
				site_uuid: site.uuid,
				path: existing_path.clone(),
				lang: existing_lang.clone(),
				title: page_two.title.clone(),
				text: page_two.text.clone(),
			},
		)
		.await;

	assert_matches!(
		result,
		Err(PageServiceError::PathExists(err_site_uuid, err_path, err_lang))
			if err_site_uuid == site.uuid && err_path == existing_path && err_lang == existing_lang
	);
}

#[tokio::test]
async fn updating_page_to_existing_lang_returns_error() {
	let state = AppState::new_test().await;
	let domain = format!("{}.example.com", Uuid::now_v7());
	let site = state
		.sites
		.create(SiteCreateReq {
			domain: domain,
			fallback_lang: None,
			google_tag_id: None,
			privacy_policy_url: None,
			favicon_url: None,
		})
		.await
		.unwrap();

	let page_one = state
		.pages
		.create(PageCreateReq {
			site_uuid: site.uuid,
			path: "/shared".into(),
			lang: Some("en".into()),
			title: "English".into(),
			text: "English text".into(),
			published: false,
		})
		.await
		.unwrap();

	let page_two = state
		.pages
		.create(PageCreateReq {
			site_uuid: site.uuid,
			path: "/shared".into(),
			lang: Some("de".into()),
			title: "German".into(),
			text: "German text".into(),
			published: false,
		})
		.await
		.unwrap();

	let existing_path = page_one.path.clone();
	let existing_lang = page_one.lang.clone();
	let result = state
		.pages
		.update(
			page_two.uuid,
			PageUpdateReq {
				site_uuid: site.uuid,
				path: existing_path.clone(),
				lang: existing_lang.clone(),
				title: page_two.title.clone(),
				text: page_two.text.clone(),
			},
		)
		.await;

	assert_matches!(
		result,
		Err(PageServiceError::PathExists(err_site_uuid, err_path, err_lang))
			if err_site_uuid == site.uuid && err_path == existing_path && err_lang == existing_lang
	);
}
