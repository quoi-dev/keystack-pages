use std::cell::RefCell;
use std::rc::Rc;
use std::string::FromUtf8Error;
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

	#[error(transparent)]
	FromUtf8(#[from] FromUtf8Error),
}

pub struct TemplateService {
	handlebars: Handlebars<'static>,
	locales: FxHashMap<String, FxHashMap<String, String>>,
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

		let locales =
			std::fs::File::open("./dist/locales.json").expect("Unable to open locales.json");
		let locales = serde_json::from_reader(locales).expect("Unable to parse locales.json");

		Arc::new(Self {
			handlebars,
			locales,
		})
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

	fn get_localized_strings(&self, lang: &str) -> Option<&FxHashMap<String, String>> {
		let mut cur = Some((lang, ""));
		while let Some((code, _)) = cur {
			if let Some(strings) = self.locales.get(code) {
				return Some(strings);
			}
			cur = code.rsplit_once('-');
		}
		None
	}

	fn get_localized_strings_with_fallback(
		&self,
		lang: Option<&str>,
		fallback_lang: Option<&str>,
	) -> Option<&FxHashMap<String, String>> {
		lang.and_then(|lang| self.get_localized_strings(lang))
			.or_else(|| fallback_lang.and_then(|lang| self.get_localized_strings(lang)))
			.or_else(|| self.get_localized_strings("en"))
	}

	fn render_collection(
		&self,
		el: &mut lol_html::html_content::Element,
		collection_pages: &FxHashMap<Uuid, Vec<CollectionPage>>,
		locale: Option<&FxHashMap<String, String>>,
	) -> Result<(), TemplateServiceError> {
		let pages = el
			.get_attribute("uuid")
			.and_then(|s| s.parse::<Uuid>().ok())
			.and_then(|uuid| collection_pages.get(&uuid));
		let Some(pages) = pages else { return Ok(()) };
		let placeholder = el.get_attribute("placeholder");
		let show_published_at = el.has_attribute("show-published-at");
		let show_teasers = el.has_attribute("show-teasers");
		let params = json!({
			"has_pages": !pages.is_empty(),
			"pages": pages,
			"placeholder": placeholder,
			"show_published_at": show_published_at,
			"show_teasers": show_teasers,
			"locale": locale,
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
		locale: Option<&FxHashMap<String, String>>,
	) -> Result<String, TemplateServiceError> {
		let out = Rc::new(RefCell::new(Vec::new()));
		let cloned_out = out.clone();
		let mut rewriter = lol_html::HtmlRewriter::new(
			lol_html::Settings {
				element_content_handlers: vec![
					lol_html::element!("collection[uuid]", move |el| {
						self.render_collection(el, collection_pages, locale)?;
						Ok(())
					}),
					lol_html::element!("oembed[url]", move |el| {
						self.render_oembed(el)?;
						Ok(())
					}),
					lol_html::element!("read-more[mode]", move |el| {
						if let Some(mode) = el.get_attribute("mode") {
							if mode == "split" {
								cloned_out.borrow_mut().clear();
							}
						}
						el.remove();
						Ok(())
					}),
				],
				..lol_html::Settings::default()
			},
			|chunk: &[u8]| {
				out.borrow_mut().extend_from_slice(chunk);
			},
		);
		rewriter.write(page.text.as_bytes())?;
		rewriter.end()?;
		Ok(String::from_utf8(
			Rc::try_unwrap(out)
				.map(RefCell::into_inner)
				.unwrap_or_else(|_| Vec::new()),
		)?)
	}

	pub fn render_page(
		&self,
		site: SiteDetails,
		page: PageDetails,
		available_langs: Vec<Option<String>>,
		collection_pages: FxHashMap<Uuid, Vec<CollectionPage>>,
	) -> Result<String, TemplateServiceError> {
		let locale = self.get_localized_strings_with_fallback(
			page.lang.as_deref(),
			site.fallback_lang.as_deref(),
		);
		let text = self.rewrite_page_html(&page, &collection_pages, locale)?;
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
