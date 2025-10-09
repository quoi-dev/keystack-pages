use std::borrow::Cow;
use std::sync::Arc;
use handlebars::Handlebars;
use lol_html::errors::RewritingError;
use lol_html::html_content::ContentType;
use rustc_hash::FxHashMap;
use serde_json::json;
use thiserror::Error;
use uuid::Uuid;
use crate::model::{CollectionPage, OAuthContext, PageDetails, SiteDetails};

#[derive(Debug, Error)]
pub enum TemplateServiceError {
	#[error(transparent)]
	Json(#[from] serde_json::Error),

	#[error(transparent)]
	Render(#[from] handlebars::RenderError),

	#[error(transparent)]
	Rewriting(#[from] RewritingError),
}

pub struct TemplateService {
	handlebars: Handlebars<'static>,
}

impl TemplateService {
	pub fn new() -> Arc<Self> {
		let mut handlebars = Handlebars::new();
		handlebars.set_strict_mode(true);
		#[cfg(debug_assertions)]
		handlebars.set_dev_mode(true);
		handlebars
			.register_template_file("index", "./dist/index.html")
			.expect("Unable to load index.html");
		handlebars
			.register_template_file("page", "./dist/page.html")
			.expect("Unable to load page.html");
		handlebars
			.register_template_file("collection", "./dist/collection.html")
			.expect("Unable to load collection.html");
		Arc::new(Self { handlebars })
	}

	pub fn render_index_page(
		&self,
		oauth_context: OAuthContext,
	) -> Result<String, TemplateServiceError> {
		let params = json!({
			"oauth_ctx": serde_json::to_string(&oauth_context)?,
		});
		let html = self.handlebars.render("index", &params)?;
		Ok(html)
	}

	fn render_collection(
		&self,
		pages: Vec<CollectionPage>,
	) -> Result<String, TemplateServiceError> {
		let params = json!({
			"pages": pages,
		});
		let html = self.handlebars.render("collection", &params)?;
		Ok(html)
	}

	pub fn render_page(
		&self,
		site: SiteDetails,
		page: PageDetails,
		available_langs: Vec<Option<String>>,
		collection_pages: FxHashMap<Uuid, Vec<CollectionPage>>,
	) -> Result<String, TemplateServiceError> {
		let mut collections = FxHashMap::default();
		for (uuid, pages) in collection_pages {
			let html = self.render_collection(pages)?;
			collections.insert(uuid, html);
		}
		let text = if collections.is_empty() {
			Cow::Borrowed(&page.text)
		} else {
			let html = lol_html::rewrite_str(
				&page.text,
				lol_html::RewriteStrSettings {
					element_content_handlers: vec![lol_html::element!(
						"collection[uuid]",
						move |el| {
							let html = el
								.get_attribute("uuid")
								.and_then(|s| s.parse().ok())
								.and_then(|uuid| collections.get(&uuid));
							if let Some(html) = html {
								el.replace(html, ContentType::Html);
							} else {
								el.remove();
							};
							Ok(())
						}
					)],
					..lol_html::RewriteStrSettings::default()
				},
			)?;
			Cow::Owned(html)
		};
		let params = json!({
			"path": &page.path,
			"title": &page.title,
			"text": text,
			"lang": &page.lang,
			"fallback_lang": &site.fallback_lang,
			"available_langs": available_langs.iter()
				.filter(|s| s.as_deref() != page.lang.as_deref())
				.collect::<Vec<_>>(),
			"has_multiple_langs": available_langs.len() > 1,
			"google_tag_id": &site.google_tag_id,
			"privacy_policy_url": &site.privacy_policy_url,
			"favicon_url": &site.favicon_url,
		});
		let html = self.handlebars.render("page", &params)?;
		Ok(html)
	}
}
