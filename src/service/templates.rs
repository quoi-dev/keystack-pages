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
		el: &mut lol_html::html_content::Element,
		collection_pages: &FxHashMap<Uuid, Vec<CollectionPage>>,
	) -> Result<(), TemplateServiceError> {
		let pages = el
			.get_attribute("uuid")
			.and_then(|s| s.parse::<Uuid>().ok())
			.and_then(|uuid| collection_pages.get(&uuid));
		let Some(pages) = pages else { return Ok(()) };
		let placeholder = el.get_attribute("placeholder");
		let show_published_at = el.has_attribute("show-published-at");
		let params = json!({
			"has_pages": !pages.is_empty(),
			"pages": pages,
			"placeholder": placeholder,
			"show_published_at": show_published_at,
		});
		let html = self.handlebars.render("collection", &params)?;
		el.replace(&html, ContentType::Html);
		Ok(())
	}

	fn render_oembed(
		&self,
		el: &mut lol_html::html_content::Element,
	) -> Result<(), TemplateServiceError> {
		let Some(url) = el.get_attribute("url") else {
			return Ok(());
		};
		if let Some(code) = url.strip_prefix("https://www.youtube.com/watch?v=") {
			el.replace(&format!(
				"<iframe \
					src=\"https://www.youtube.com/embed/{code}?rel=0\" \
					allow=\"accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture\" \
					allowfullscreen> \
				</iframe>",
			), ContentType::Html);
		}
		Ok(())
	}

	fn rewrite_page_html(
		&self,
		page: &PageDetails,
		collection_pages: &FxHashMap<Uuid, Vec<CollectionPage>>,
	) -> Result<String, TemplateServiceError> {
		let html = lol_html::rewrite_str(
			&page.text,
			lol_html::RewriteStrSettings {
				element_content_handlers: vec![
					lol_html::element!("collection[uuid]", move |el| {
						self.render_collection(el, collection_pages)?;
						Ok(())
					}),
					lol_html::element!("oembed[url]", move |el| {
						self.render_oembed(el)?;
						Ok(())
					}),
				],
				..lol_html::RewriteStrSettings::default()
			},
		)?;
		Ok(html)
	}

	pub fn render_page(
		&self,
		site: SiteDetails,
		page: PageDetails,
		available_langs: Vec<Option<String>>,
		collection_pages: FxHashMap<Uuid, Vec<CollectionPage>>,
	) -> Result<String, TemplateServiceError> {
		let text = self.rewrite_page_html(&page, &collection_pages)?;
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
