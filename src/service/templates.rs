use std::sync::Arc;
use handlebars::Handlebars;
use serde_json::json;
use thiserror::Error;
use crate::model::{OAuthContext, PageDetails};

#[derive(Debug, Error)]
pub enum TemplateServiceError {
	#[error(transparent)]
	Json(#[from] serde_json::Error),

	#[error(transparent)]
	Render(#[from] handlebars::RenderError),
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

	pub fn render_page(&self, page: PageDetails) -> Result<String, TemplateServiceError> {
		let params = json!({
			"path": &page.path,
			"title": &page.title,
			"text": &page.text,
			"lang": &page.lang,
			"fallback_lang": &page.fallback_lang,
			"available_langs": page.available_langs.iter()
				.filter(|s| s.as_deref() != page.lang.as_deref())
				.collect::<Vec<_>>(),
			"has_multiple_langs": page.available_langs.len() > 1,
			"google_tag_id": &page.google_tag_id,
			"privacy_policy_url": &page.privacy_policy_url,
			"favicon_url": &page.favicon_url,
		});
		let html = self.handlebars.render("page", &params)?;
		Ok(html)
	}
}
