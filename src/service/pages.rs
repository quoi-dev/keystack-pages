use std::{borrow::Cow, sync::Arc};
use std::cell::{Cell, RefCell};
use std::net::SocketAddr;
use std::num::TryFromIntError;
use std::rc::Rc;
use std::string::FromUtf8Error;
use lol_html::errors::RewritingError;
use regex::Regex;
use rustc_hash::{FxHashMap, FxHashSet};
use sitemap::structs::UrlEntry;
use sitemap::writer::SiteMapWriter;
use sqlx::{PgPool, PgTransaction};
use thiserror::Error;
use uuid::Uuid;
use crate::model::{
	CollectionMarkupRef, CollectionPage, PageCreateReq, PageDetails, PageDetailsRow,
	PageInsertParams, PageLookupOutcome, PageLookupQuery, PageRow, PageType, PageUpdateParams,
	PageUpdateReq, PagedQuery, PagedResp, SiteDetailsRow,
};
use crate::repository::{
	delete_page, delete_unused_page_collections, delete_unused_page_files, find_all_page_langs,
	find_page_by_uuid, find_page_details_by_site_uuid_path_and_lang, find_page_collections,
	find_pages_by_site_uuid, find_site_by_domain, insert_page, insert_page_collections,
	insert_page_files, update_page, update_page_published_at, CollectionPagesRepositoryError,
	PageFilesRepositoryError, PageRepositoryError, SiteRepositoryError,
	find_published_pages_by_collection_uuid, find_published_pages_by_site_uuid,
	find_page_count_by_site_uuid,
};
use crate::service::FileService;

#[derive(Debug, Error)]
pub enum PageServiceError {
	#[error(transparent)]
	Sqlx(#[from] sqlx::Error),

	#[error(transparent)]
	PageRepository(PageRepositoryError),

	#[error(transparent)]
	PageFilesRepository(#[from] PageFilesRepositoryError),

	#[error("Collection uuid not found")]
	CollectionUuidNotFound,

	#[error(transparent)]
	CollectionPagesRepository(CollectionPagesRepositoryError),

	#[error(transparent)]
	SiteRepository(#[from] SiteRepositoryError),

	#[error(transparent)]
	Rewriting(#[from] RewritingError),

	#[error(transparent)]
	Sitemap(#[from] sitemap::Error),

	#[error(transparent)]
	Utf8(#[from] FromUtf8Error),

	#[error(transparent)]
	TryFromInt(#[from] TryFromIntError),

	#[error("Page with uuid={0} not found")]
	PageNotFound(Uuid),

	#[error("Site with uuid={0} not found")]
	SiteNotFound(Uuid),

	#[error("Page with site_uuid={0}, path={1:?} and lang {2:?} already exists")]
	PathExists(Uuid, String, Option<String>),

	#[error("Invalid page path: {0}")]
	InvalidPath(String),

	#[error("Invalid page language: {0}")]
	InvalidLang(String),
}

impl From<PageRepositoryError> for PageServiceError {
	fn from(err: PageRepositoryError) -> Self {
		match err {
			PageRepositoryError::UuidNotFound(uuid) => PageServiceError::PageNotFound(uuid),
			PageRepositoryError::SiteUuidNotFound(site_uuid) => {
				PageServiceError::SiteNotFound(site_uuid)
			}
			PageRepositoryError::PathExists(site_uuid, path, lang) => {
				PageServiceError::PathExists(site_uuid, path, lang)
			}
			_ => PageServiceError::PageRepository(err),
		}
	}
}

impl From<CollectionPagesRepositoryError> for PageServiceError {
	fn from(err: CollectionPagesRepositoryError) -> Self {
		match err {
			CollectionPagesRepositoryError::CollectionUuidNotFound => {
				PageServiceError::CollectionUuidNotFound
			}
			err => PageServiceError::CollectionPagesRepository(err),
		}
	}
}

pub struct PageService {
	pool: PgPool,
	files: Arc<FileService>,
	path_pattern: Regex,
	lang_pattern: Regex,
}

impl PageService {
	pub fn new(pool: PgPool, files: Arc<FileService>) -> Arc<Self> {
		let path_pattern = Regex::new("^/.*$").expect("Unable to compile page path pattern");
		let lang_pattern = Regex::new("^[^/]+$").expect("Unable to compile page language pattern");

		Arc::new(Self {
			pool,
			files,
			path_pattern,
			lang_pattern,
		})
	}

	pub fn normalize_path<'a>(&self, path: &'a str) -> Result<&'a str, PageServiceError> {
		let path = path.trim();
		if !self.path_pattern.is_match(path) {
			return Err(PageServiceError::InvalidPath(path.into()));
		}
		if path == "/static"
			|| path == "/uploads"
			|| path == "/api"
			|| path.starts_with("/static/")
			|| path.starts_with("/uploads/")
			|| path.starts_with("/api/")
		{
			return Err(PageServiceError::InvalidPath(path.into()));
		}
		Ok(path)
	}

	pub fn normalize_lang(&self, lang: Option<&str>) -> Result<Option<String>, PageServiceError> {
		let Some(lang) = lang else { return Ok(None) };
		let lang = lang.trim();
		if lang.is_empty() {
			return Ok(None);
		}
		if !self.lang_pattern.is_match(lang) {
			return Err(PageServiceError::InvalidLang(lang.into()));
		}
		Ok(Some(lang.to_ascii_lowercase()))
	}

	fn encode_redirect_url(lang: &str, path: &str) -> String {
		let redirect = if path.starts_with('/') {
			format!("/{lang}{path}")
		} else {
			format!("/{lang}/{path}")
		};
		urlencoding::encode(&redirect).replace("%2F", "/")
	}

	pub async fn find_all_by_site_uuid(
		&self,
		site_uuid: Uuid,
		query: PagedQuery,
	) -> Result<PagedResp<PageRow>, PageServiceError> {
		let mut tx = self.pool.begin().await?;
		let count = find_page_count_by_site_uuid(&mut *tx, site_uuid).await?;
		let rows = find_pages_by_site_uuid(
			&mut *tx,
			site_uuid,
			query.page_size.try_into()?,
			(query.page * query.page_size).try_into()?,
		)
		.await?;
		Ok(PagedResp::new(rows, count as u64, query))
	}

	pub async fn find_details(&self, uuid: Uuid) -> Result<PageDetailsRow, PageServiceError> {
		let mut tx = self.pool.begin().await?;
		let Some(mut row) = find_page_by_uuid(&mut *tx, uuid).await? else {
			return Err(PageServiceError::PageNotFound(uuid));
		};
		row.collections = find_page_collections(&mut *tx, row.uuid, row.site_uuid).await?;
		Ok(row)
	}

	fn extract_teaser(html: &str) -> Result<Option<&str>, PageServiceError> {
		let mut offset = 0;
		let found = Rc::new(Cell::new(false));
		let cloned_found = found.clone();
		let mut rewriter = lol_html::HtmlRewriter::new(
			lol_html::Settings {
				element_content_handlers: vec![lol_html::element!("read-more", move |_el| {
					cloned_found.set(true);
					Ok(())
				})],
				..lol_html::Settings::default()
			},
			|chunk: &[u8]| {
				if !found.get() {
					offset += chunk.len();
				}
			},
		);
		rewriter.write(html.as_bytes())?;
		rewriter.end()?;
		if found.get() {
			Ok(Some(&html[..offset].trim()))
		} else {
			Ok(None)
		}
	}

	pub async fn create(&self, req: PageCreateReq) -> Result<PageDetailsRow, PageServiceError> {
		let path = self.normalize_path(&req.path)?;
		let lang = self.normalize_lang(req.lang.as_deref())?;
		let teaser = Self::extract_teaser(&req.text)?;
		let mut tx = self.pool.begin().await?;
		let mut row = insert_page(
			&mut *tx,
			PageInsertParams {
				site_uuid: req.site_uuid,
				path,
				lang: lang.as_deref(),
				title: req.title.trim(),
				ty: req.ty,
				teaser,
				text: if req.ty != PageType::Text {
					req.text.trim()
				} else {
					&req.text
				},
				published: req.published,
			},
		)
		.await?;
		let file_uuids: Vec<Uuid> = self
			.files
			.extract_file_uuids(&row.text)
			.into_iter()
			.collect();
		insert_page_files(&mut *tx, row.uuid, &file_uuids).await?;
		insert_page_collections(&mut *tx, row.uuid, &req.collections).await?;
		row.collections = find_page_collections(&mut *tx, row.uuid, row.site_uuid).await?;
		tx.commit().await?;
		Ok(row)
	}

	pub async fn update(
		&self,
		uuid: Uuid,
		req: PageUpdateReq,
	) -> Result<PageDetailsRow, PageServiceError> {
		let path = self.normalize_path(&req.path)?;
		let lang = self.normalize_lang(req.lang.as_deref())?;
		let teaser = Self::extract_teaser(&req.text)?;
		let mut tx = self.pool.begin().await?;
		let mut row = update_page(
			&mut *tx,
			uuid,
			PageUpdateParams {
				site_uuid: req.site_uuid,
				path,
				lang: lang.as_deref(),
				title: req.title.trim(),
				ty: req.ty,
				teaser,
				text: if req.ty != PageType::Text {
					req.text.trim()
				} else {
					&req.text
				},
			},
		)
		.await?;
		let file_uuids: Vec<Uuid> = self
			.files
			.extract_file_uuids(&row.text)
			.into_iter()
			.collect();
		delete_unused_page_files(&mut *tx, row.uuid, &file_uuids).await?;
		insert_page_files(&mut *tx, row.uuid, &file_uuids).await?;
		delete_unused_page_collections(&mut *tx, row.uuid, &req.collections).await?;
		insert_page_collections(&mut *tx, row.uuid, &req.collections).await?;
		row.collections = find_page_collections(&mut *tx, row.uuid, row.site_uuid).await?;
		tx.commit().await?;
		Ok(row)
	}

	pub async fn delete(&self, uuid: Uuid) -> Result<(), PageServiceError> {
		delete_page(&self.pool, uuid).await?;
		Ok(())
	}

	pub async fn publish(&self, uuid: Uuid) -> Result<PageDetailsRow, PageServiceError> {
		let mut tx = self.pool.begin().await?;
		let mut row = update_page_published_at(&mut *tx, uuid, true).await?;
		row.collections = find_page_collections(&mut *tx, row.uuid, row.site_uuid).await?;
		tx.commit().await?;
		Ok(row)
	}

	pub async fn unpublish(&self, uuid: Uuid) -> Result<PageDetailsRow, PageServiceError> {
		let mut tx = self.pool.begin().await?;
		let mut row = update_page_published_at(&mut *tx, uuid, false).await?;
		row.collections = find_page_collections(&mut *tx, row.uuid, row.site_uuid).await?;
		tx.commit().await?;
		Ok(row)
	}

	fn extract_collection_refs(html: &str) -> Result<Vec<CollectionMarkupRef>, PageServiceError> {
		let out = Rc::new(RefCell::new(Vec::new()));
		let cloned_out = out.clone();
		let mut rewriter = lol_html::HtmlRewriter::new(
			lol_html::Settings {
				element_content_handlers: vec![lol_html::element!("collection[uuid]", move |el| {
					let uuid = el.get_attribute("uuid").and_then(|s| s.parse().ok());
					let Some(uuid) = uuid else { return Ok(()) };
					let show_teasers = el.has_attribute("show-teasers");
					let page_size = el.get_attribute("page-size").and_then(|s| s.parse().ok());
					let pagination_id = el
						.get_attribute("pagination-id")
						.and_then(|s| s.parse().ok());
					cloned_out.borrow_mut().push(CollectionMarkupRef {
						uuid,
						show_teasers,
						page_size,
						pagination_id,
					});
					Ok(())
				})],
				..lol_html::Settings::default()
			},
			|_chunk: &[u8]| {},
		);
		rewriter.write(html.as_bytes())?;
		rewriter.end()?;
		Ok(Rc::try_unwrap(out)
			.map(RefCell::into_inner)
			.unwrap_or_else(|_| Vec::new()))
	}

	async fn fetch_collection_pages(
		tx: &mut PgTransaction<'_>,
		page: &PageDetails,
		query: &PageLookupQuery,
	) -> Result<FxHashMap<CollectionMarkupRef, Vec<CollectionPage>>, PageServiceError> {
		if page.ty != PageType::Html {
			return Ok(FxHashMap::default());
		}
		let refs = Self::extract_collection_refs(&page.text)?;
		let mut out = FxHashMap::default();
		for collection in refs {
			if out.contains_key(&collection) {
				continue;
			}
			let page_n = collection
				.pagination_id
				.and_then(|id| query.get_page(id))
				.unwrap_or(1);
			let rows = find_published_pages_by_collection_uuid(
				&mut **tx,
				collection.uuid,
				page.site_uuid,
				collection.show_teasers,
				collection
					.page_size
					.and_then(|size| (size + 1).try_into().ok()),
				collection
					.page_size
					.and_then(|size| ((page_n - 1) * size).try_into().ok()),
			)
			.await?;
			out.insert(collection, rows.into_iter().map(Into::into).collect());
		}
		Ok(out)
	}

	fn build_site_base_url(site: &SiteDetailsRow) -> String {
		if site.domain.parse::<SocketAddr>().is_ok()
			|| matches!(site.domain.split_once(':'), Some(("localhost", _)))
		{
			format!("http://{}", site.domain)
		} else {
			format!("https://{}", site.domain)
		}
	}

	async fn build_sitemap(
		tx: &mut PgTransaction<'_>,
		site: &SiteDetailsRow,
	) -> Result<PageLookupOutcome, PageServiceError> {
		let base_url = Self::build_site_base_url(site);
		let mut out = Vec::new();
		let writer = SiteMapWriter::new(&mut out);
		let mut url_writer = writer.start_urlset()?;
		let rows = find_published_pages_by_site_uuid(&mut **tx, site.uuid).await?;
		for row in rows {
			if Some(&row.path) == site.not_found_path.as_ref() {
				continue;
			}
			let url = if let Some(lang) = row.lang {
				format!("{}/{}{}", base_url, lang, row.path)
			} else {
				format!("{}{}", base_url, row.path)
			};
			url_writer.url(UrlEntry::builder().loc(url).lastmod(row.updated_at.into()))?;
		}
		url_writer.end()?;
		Ok(PageLookupOutcome::SitemapFound {
			content: String::from_utf8(out)?,
		})
	}

	fn build_robots(site: &SiteDetailsRow) -> Result<PageLookupOutcome, PageServiceError> {
		let base_url = Self::build_site_base_url(site);
		Ok(PageLookupOutcome::RobotsFound {
			content: format!("Sitemap: {base_url}/sitemap.xml\n"),
		})
	}

	pub async fn lookup(
		&self,
		host: &str,
		path: &str,
		accept_languages: &[&str],
		query: &PageLookupQuery,
	) -> Result<PageLookupOutcome, PageServiceError> {
		let mut tx = self.pool.begin().await?;
		let Some(site) = find_site_by_domain(&mut *tx, host).await? else {
			return Ok(PageLookupOutcome::DomainNotFound);
		};
		let decoded_path = urlencoding::decode(path).unwrap_or_else(|_| Cow::Borrowed(path));
		let trimmed_path = decoded_path.trim_start_matches('/');
		if site.sitemap_enabled {
			match trimmed_path {
				"sitemap.xml" => return Self::build_sitemap(&mut tx, &site).await,
				"robots.txt" => return Self::build_robots(&site),
				_ => {}
			}
		}
		let (lang, subpath) = trimmed_path.split_once('/').unwrap_or((trimmed_path, ""));
		let subpath = format!("/{subpath}");
		let page =
			find_page_details_by_site_uuid_path_and_lang(&mut *tx, site.uuid, &subpath, Some(lang))
				.await?;
		if let Some(page) = page {
			let langs = find_all_page_langs(&mut *tx, site.uuid, &subpath).await?;
			let page = page.into();
			let collection_pages = Self::fetch_collection_pages(&mut tx, &page, query).await?;
			return Ok(PageLookupOutcome::PageFound {
				site: site.into(),
				page,
				available_langs: langs,
				collection_pages,
			});
		}
		let langs = find_all_page_langs(&mut *tx, site.uuid, &decoded_path).await?;
		let langs_set = langs
			.iter()
			.map(|lang| lang.as_deref())
			.collect::<FxHashSet<_>>();
		if langs_set.contains(&None) {
			let page = find_page_details_by_site_uuid_path_and_lang(
				&mut *tx,
				site.uuid,
				&decoded_path,
				None,
			)
			.await?;
			if let Some(page) = page {
				let page = page.into();
				let collection_pages = Self::fetch_collection_pages(&mut tx, &page, query).await?;
				return Ok(PageLookupOutcome::PageFound {
					site: site.into(),
					page,
					available_langs: langs,
					collection_pages,
				});
			}
		}
		for lang in accept_languages {
			if langs_set.contains(&Some(lang)) {
				return Ok(PageLookupOutcome::Redirect {
					url: Self::encode_redirect_url(lang, &decoded_path),
				});
			}
		}
		if let Some(fallback_lang) = site.fallback_lang.as_deref() {
			if langs_set.contains(&Some(fallback_lang)) {
				return Ok(PageLookupOutcome::Redirect {
					url: Self::encode_redirect_url(fallback_lang, &decoded_path),
				});
			}
		}
		if let Some(not_found_path) = &site.not_found_path {
			let langs = find_all_page_langs(&mut *tx, site.uuid, not_found_path).await?;
			let langs_set = langs
				.iter()
				.map(|lang| lang.as_deref())
				.collect::<FxHashSet<_>>();
			let mut found_lang: Option<&str> = None;
			for lang in accept_languages {
				if langs_set.contains(&Some(lang)) {
					found_lang = Some(*lang);
					break;
				}
			}
			if found_lang.is_none() {
				if let Some(fallback_lang) = site.fallback_lang.as_deref() {
					if langs_set.contains(&Some(fallback_lang)) {
						found_lang = Some(fallback_lang);
					}
				}
			}
			let page = find_page_details_by_site_uuid_path_and_lang(
				&mut *tx,
				site.uuid,
				not_found_path,
				found_lang,
			)
			.await?;
			if let Some(page) = page {
				let page = page.into();
				let collection_pages = Self::fetch_collection_pages(&mut tx, &page, query).await?;
				return Ok(PageLookupOutcome::PageNotFound {
					site: site.into(),
					page: Some(page),
					collection_pages,
				});
			}
		}
		Ok(PageLookupOutcome::PageNotFound {
			site: site.into(),
			page: None,
			collection_pages: FxHashMap::default(),
		})
	}
}

#[cfg(test)]
#[path = "pages_tests.rs"]
mod tests;
