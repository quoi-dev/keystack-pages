mod auth;
mod language_tool;
mod templates;
mod sites;
mod pages;
mod collections;
mod files;

pub use auth::*;
pub use language_tool::*;
pub use templates::*;
pub use sites::*;
pub use pages::*;
pub use collections::*;
pub use files::*;
use std::sync::Arc;
use std::time::Duration;
use sqlx::PgPool;
use crate::config::AppConfig;
use crate::repository::connect_pg_pool;

pub struct AppState {
	pub config: Arc<AppConfig>,
	#[allow(dead_code)]
	pub pool: PgPool,
	#[allow(dead_code)]
	pub client: reqwest::Client,
	pub auth: Arc<AuthService>,
	pub language_tool: Arc<LanguageToolService>,
	pub templates: Arc<TemplateService>,
	pub sites: Arc<SiteService>,
	pub pages: Arc<PageService>,
	pub collections: Arc<CollectionService>,
	pub files: Arc<FileService>,
}

impl AppState {
	pub async fn new(config: Arc<AppConfig>) -> Arc<Self> {
		let pool = connect_pg_pool(config.clone()).await;
		let client = reqwest::Client::builder()
			.timeout(Duration::from_secs(config.http_client_timeout))
			.build()
			.expect("Failed to create HTTP client");
		let auth = AuthService::new(config.clone(), client.clone());
		let language_tool = LanguageToolService::new(config.clone(), client.clone());
		let templates = TemplateService::new();
		let files = FileService::new(config.clone(), pool.clone());
		let pages = PageService::new(pool.clone(), files.clone());
		let collections = CollectionService::new(pool.clone());
		let sites = SiteService::new(pool.clone(), files.clone(), pages.clone());

		Arc::new(AppState {
			config,
			pool,
			client,
			auth,
			language_tool,
			templates,
			sites,
			pages,
			collections,
			files,
		})
	}

	#[cfg(test)]
	pub async fn new_test() -> Arc<Self> {
		Self::new(AppConfig::load_from_test_env().await).await
	}
}
