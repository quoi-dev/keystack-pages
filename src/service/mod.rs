mod auth;
mod templates;

pub use auth::*;
pub use templates::*;
use std::sync::Arc;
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
	pub templates: Arc<TemplateService>,
}

impl AppState {
	pub async fn new(config: Arc<AppConfig>) -> Arc<Self> {
		let pool = connect_pg_pool(config.clone()).await;
		let client = reqwest::Client::new();
		let auth = AuthService::new(config.clone(), client.clone());
		let templates = TemplateService::new();

		Arc::new(AppState {
			config,
			pool,
			client,
			auth,
			templates,
		})
	}

	#[cfg(test)]
	pub async fn new_test() -> Arc<Self> {
		Self::new(AppConfig::load_from_test_env().await).await
	}
}
