use std::fmt::Debug;
use std::str::FromStr;
use std::sync::Arc;

#[cfg(test)]
pub const INVALID_TEST_URL_PREFIX: &str = "https://auth.invalid";

#[derive(Debug)]
pub struct AppConfig {
	pub bind_address: String,
	pub admin_bind_address: String,
	pub database_url: String,
	pub oauth_client_id: String,
	pub oauth_client_secret: String,
	pub oauth_authorize_url: String,
	pub oauth_token_endpoint_url: String,
	pub oauth_token_info_endpoint_url: String,
}

fn env_or_none(name: &str) -> Option<String> {
	std::env::var(name).ok()
}

fn env_or_default(name: &str, default: &str) -> String {
	env_or_none(name).unwrap_or_else(|| default.into())
}

fn env(name: &str) -> String {
	env_or_none(name).expect(&format!("{name} must be set"))
}

#[allow(dead_code)]
fn parse_env_or_none<T: FromStr<Err: Debug>>(name: &str) -> Option<T> {
	env_or_none(name).map(|value| {
		value
			.parse::<T>()
			.expect(&format!("Unable to parse {name}"))
	})
}

impl AppConfig {
	pub fn load_from_env() -> Arc<Self> {
		Arc::new(Self {
			bind_address: env_or_default("BIND_ADDRESS", "127.0.0.1:8080"),
			admin_bind_address: env_or_default("ADMIN_BIND_ADDRESS", "127.0.0.1:8081"),
			database_url: env("DATABASE_URL"),
			oauth_client_id: env("OAUTH_CLIENT_ID"),
			oauth_client_secret: env("OAUTH_CLIENT_SECRET"),
			oauth_authorize_url: env("OAUTH_AUTHORIZE_URL"),
			oauth_token_endpoint_url: env("OAUTH_TOKEN_ENDPOINT_URL"),
			oauth_token_info_endpoint_url: env("OAUTH_TOKEN_INFO_ENDPOINT_URL"),
		})
	}

	#[cfg(test)]
	pub async fn load_from_test_env() -> Arc<Self> {
		use crate::repository::get_test_pg_url;

		Arc::new(Self {
			bind_address: "127.0.0.1:8080".into(),
			admin_bind_address: "127.0.0.1:8081".into(),
			database_url: get_test_pg_url().await,
			oauth_client_id: "keystack".into(),
			oauth_client_secret: "secret".into(),
			oauth_authorize_url: format!("{}/authorize", INVALID_TEST_URL_PREFIX),
			oauth_token_endpoint_url: format!("{}/token", INVALID_TEST_URL_PREFIX),
			oauth_token_info_endpoint_url: format!("{}/token_info", INVALID_TEST_URL_PREFIX),
		})
	}
}
