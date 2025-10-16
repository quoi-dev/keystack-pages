use assert_matches::assert_matches;
use uuid::Uuid;
use crate::model::{
	CollectionMarkupRef, PageCreateReq, PageLookupOutcome, PageType, PageUpdateReq, SiteCreateReq,
};
use crate::service::{AppState, PageService, PageServiceError};

#[tokio::test]
async fn reserved_paths_are_rejected() {
	let state = AppState::new_test().await;
	for path in [
		"/static",
		"/static/any",
		"/uploads",
		"/uploads/any",
		"/api",
		"/api/any",
	] {
		assert_matches!(
			state.pages.normalize_path(path),
			Err(PageServiceError::InvalidPath(err_path)) if err_path == path
		);
	}
	assert_matches!(state.pages.normalize_path("/allowed"), Ok(value) if value == "/allowed");
}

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
			not_found_path: None,
			sitemap_enabled: true,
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
			ty: PageType::Text,
			text: "First text".into(),
			collections: vec![],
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
			ty: PageType::Text,
			text: "Second text".into(),
			collections: vec![],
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
				ty: PageType::Text,
				text: page_two.text.clone(),
				collections: vec![],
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
			not_found_path: None,
			sitemap_enabled: true,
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
			ty: PageType::Text,
			text: "English text".into(),
			collections: vec![],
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
			ty: PageType::Text,
			text: "German text".into(),
			collections: vec![],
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
				ty: PageType::Text,
				text: page_two.text.clone(),
				collections: vec![],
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
async fn test_page_lookup() {
	let state = AppState::new_test().await;
	let domain = format!("{}.example.com", Uuid::now_v7());
	let site = state
		.sites
		.create(SiteCreateReq {
			domain: domain.clone(),
			fallback_lang: Some("en".into()),
			google_tag_id: None,
			privacy_policy_url: None,
			favicon_url: None,
			not_found_path: None,
			sitemap_enabled: true,
		})
		.await
		.unwrap();

	state
		.pages
		.create(PageCreateReq {
			site_uuid: site.uuid,
			path: "/foo".into(),
			lang: Some("en".into()),
			title: "English".into(),
			ty: PageType::Text,
			text: "".into(),
			collections: vec![],
			published: true,
		})
		.await
		.unwrap();

	state
		.pages
		.create(PageCreateReq {
			site_uuid: site.uuid,
			path: "/foo".into(),
			lang: Some("fr".into()),
			title: "French".into(),
			ty: PageType::Text,
			text: "".into(),
			collections: vec![],
			published: true,
		})
		.await
		.unwrap();

	state
		.pages
		.create(PageCreateReq {
			site_uuid: site.uuid,
			path: "/bar".into(),
			lang: None,
			title: "Neutral".into(),
			ty: PageType::Text,
			text: "".into(),
			collections: vec![],
			published: true,
		})
		.await
		.unwrap();

	let redirect = state
		.pages
		.lookup(&domain, "/foo", &["fr"], &Default::default())
		.await
		.unwrap();
	match redirect {
		PageLookupOutcome::Redirect { url, .. } => assert_eq!(url, "/fr/foo"),
		_ => panic!("Unexpected result: {redirect:?}"),
	}

	let redirect = state
		.pages
		.lookup(&domain, "/foo", &["en"], &Default::default())
		.await
		.unwrap();
	match redirect {
		PageLookupOutcome::Redirect { url, .. } => assert_eq!(url, "/en/foo"),
		_ => panic!("Unexpected result: {redirect:?}"),
	}

	let redirect = state
		.pages
		.lookup(&domain, "/foo", &["ru"], &Default::default())
		.await
		.unwrap();
	match redirect {
		PageLookupOutcome::Redirect { url, .. } => assert_eq!(url, "/en/foo"),
		_ => panic!("Unexpected result: {redirect:?}"),
	}

	let found = state
		.pages
		.lookup(&domain, "/fr/foo", &[], &Default::default())
		.await
		.unwrap();
	match found {
		PageLookupOutcome::PageFound {
			page,
			available_langs,
			..
		} => {
			assert_eq!(page.title, "French");
			assert_eq!(available_langs.contains(&Some("en".into())), true);
			assert_eq!(available_langs.contains(&Some("fr".into())), true);
		}
		_ => panic!("Unexpected result: {found:?}"),
	}

	let found = state
		.pages
		.lookup(&domain, "/bar", &[], &Default::default())
		.await
		.unwrap();
	match found {
		PageLookupOutcome::PageFound {
			page,
			available_langs,
			..
		} => {
			assert_eq!(page.title, "Neutral");
			assert_eq!(available_langs.contains(&None), true);
		}
		_ => panic!("Unexpected result: {found:?}"),
	}

	let not_found = state
		.pages
		.lookup(&domain, "/", &[], &Default::default())
		.await
		.unwrap();
	assert_matches!(not_found, PageLookupOutcome::PageNotFound { .. });

	let not_found = state
		.pages
		.lookup(
			&format!("{}.example.com", Uuid::now_v7()),
			"/",
			&[],
			&Default::default(),
		)
		.await
		.unwrap();
	assert_matches!(not_found, PageLookupOutcome::DomainNotFound { .. });
}

#[tokio::test]
async fn test_page_lookup_with_non_ascii_path() {
	let state = AppState::new_test().await;
	let domain = format!("{}.example.com", Uuid::now_v7());
	let site = state
		.sites
		.create(SiteCreateReq {
			domain: domain.clone(),
			fallback_lang: Some("en".into()),
			google_tag_id: None,
			privacy_policy_url: None,
			favicon_url: None,
			not_found_path: None,
			sitemap_enabled: true,
		})
		.await
		.unwrap();

	state
		.pages
		.create(PageCreateReq {
			site_uuid: site.uuid,
			path: "/résumé".into(),
			lang: Some("fr".into()),
			title: "French résumé".into(),
			ty: PageType::Text,
			text: "".into(),
			collections: vec![],
			published: true,
		})
		.await
		.unwrap();

	let redirect = state
		.pages
		.lookup(&domain, "/r%C3%A9sum%C3%A9", &["fr"], &Default::default())
		.await
		.unwrap();
	match redirect {
		PageLookupOutcome::Redirect { url, .. } => assert_eq!(url, "/fr/r%C3%A9sum%C3%A9"),
		_ => panic!("Unexpected result: {redirect:?}"),
	}

	let found = state
		.pages
		.lookup(&domain, "/fr/r%C3%A9sum%C3%A9", &[], &Default::default())
		.await
		.unwrap();
	match found {
		PageLookupOutcome::PageFound { page, .. } => assert_eq!(page.title, "French résumé"),
		_ => panic!("Unexpected result: {found:?}"),
	}
}

#[tokio::test]
async fn test_not_found_page_lookup() {
	let state = AppState::new_test().await;
	let domain = format!("{}.example.com", Uuid::now_v7());
	let site = state
		.sites
		.create(SiteCreateReq {
			domain: domain.clone(),
			fallback_lang: Some("en".into()),
			google_tag_id: None,
			privacy_policy_url: None,
			favicon_url: None,
			not_found_path: Some("/foo".into()),
			sitemap_enabled: true,
		})
		.await
		.unwrap();

	state
		.pages
		.create(PageCreateReq {
			site_uuid: site.uuid,
			path: "/foo".into(),
			lang: Some("en".into()),
			title: "English".into(),
			ty: PageType::Text,
			text: "".into(),
			collections: vec![],
			published: true,
		})
		.await
		.unwrap();

	state
		.pages
		.create(PageCreateReq {
			site_uuid: site.uuid,
			path: "/foo".into(),
			lang: Some("fr".into()),
			title: "French".into(),
			ty: PageType::Text,
			text: "".into(),
			collections: vec![],
			published: true,
		})
		.await
		.unwrap();

	let not_found = state
		.pages
		.lookup(&domain, "/bar", &["fr"], &Default::default())
		.await
		.unwrap();
	match not_found {
		PageLookupOutcome::PageNotFound {
			page: Some(page), ..
		} => {
			assert_eq!(page.title, "French");
		}
		_ => panic!("Unexpected result: {not_found:?}"),
	}

	let not_found = state
		.pages
		.lookup(&domain, "/bar", &[], &Default::default())
		.await
		.unwrap();
	match not_found {
		PageLookupOutcome::PageNotFound {
			page: Some(page), ..
		} => {
			assert_eq!(page.title, "English");
		}
		_ => panic!("Unexpected result: {not_found:?}"),
	}
}

#[test]
fn test_extract_collection_uuids() {
	let uuid1 = Uuid::now_v7();
	let uuid2 = Uuid::now_v7();

	let html = format!(
		"Test\n\
		<collection uuid={uuid1}></collection>\n\
		<collection></collection>\n\
		<collection uuid=abc></collection>\n\
		<collection uuid=\"abc\"></collection>\n\
		<hr>\n\
		<collection uuid=\"{uuid2}\" show-teasers page-size=10 pagination-id=0></collection>"
	);
	let extracted = PageService::extract_collection_refs(&html).unwrap();

	assert_eq!(
		extracted,
		vec![
			CollectionMarkupRef {
				uuid: uuid1,
				show_teasers: false,
				page_size: None,
				pagination_id: None
			},
			CollectionMarkupRef {
				uuid: uuid2,
				show_teasers: true,
				page_size: Some(10),
				pagination_id: Some(0)
			},
		]
	);
}

#[test]
fn test_extract_teaser() {
	let html = "Teaser\n<read-more mode=\"split\"></read-more>\nContent\n";
	let teaser = PageService::extract_teaser(html).unwrap();
	assert_eq!(teaser, Some("Teaser"));

	let html = "Content\n";
	let teaser = PageService::extract_teaser(html).unwrap();
	assert_eq!(teaser, None);
}
