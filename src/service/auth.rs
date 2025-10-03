use std::sync::Arc;
use reqwest::{StatusCode, Url};
use thiserror::Error;
use crate::config::AppConfig;
use crate::model::{OAuthContext, OAuthTokenInfoReq, OAuthTokenInfoResp, UserDetails};

#[derive(Debug, Error)]
pub enum AuthServiceError {
	#[error(transparent)]
	Reqwest(#[from] reqwest::Error),

	#[error("HTTP request {0} failed with code {1}")]
	RequestFailed(Url, StatusCode),

	#[error("Missing response field: {0}")]
	MissingResponseField(&'static str),

	#[error("Invalid credentials")]
	InvalidCredentials,
}

pub struct AuthService {
	config: Arc<AppConfig>,
	client: reqwest::Client,
	#[cfg(test)]
	mock_tokens: tokio::sync::RwLock<rustc_hash::FxHashMap<String, UserDetails>>,
}

impl AuthService {
	pub fn new(config: Arc<AppConfig>, client: reqwest::Client) -> Arc<Self> {
		Arc::new(Self {
			config,
			client,
			#[cfg(test)]
			mock_tokens: tokio::sync::RwLock::new(rustc_hash::FxHashMap::default()),
		})
	}

	pub fn get_oauth_context(&self) -> OAuthContext {
		OAuthContext {
			client_id: self.config.oauth_client_id.clone(),
			authorize_url: self.config.oauth_authorize_url.clone(),
			token_endpoint_url: self.config.oauth_token_endpoint_url.clone(),
		}
	}

	#[cfg(test)]
	pub async fn add_mock_token(&self, token: &str, user: UserDetails) {
		let mut tokens = self.mock_tokens.write().await;
		tokens.insert(token.into(), user);
	}

	#[cfg(test)]
	pub async fn delete_mock_token(&self, token: &str) {
		let mut tokens = self.mock_tokens.write().await;
		tokens.remove(token);
	}

	pub async fn get_user_details(&self, token: &str) -> Result<UserDetails, AuthServiceError> {
		#[cfg(test)]
		{
			use crate::config::INVALID_TEST_URL_PREFIX;

			let tokens = self.mock_tokens.read().await;
			if let Some(user) = tokens.get(token) {
				return Ok(user.clone());
			}
			drop(tokens);
			if self
				.config
				.oauth_token_endpoint_url
				.starts_with(INVALID_TEST_URL_PREFIX)
			{
				return Err(AuthServiceError::InvalidCredentials);
			}
		}

		let res = self
			.client
			.post(&self.config.oauth_token_info_endpoint_url)
			.basic_auth(
				&self.config.oauth_client_id,
				Some(&self.config.oauth_client_secret),
			)
			.form(&OAuthTokenInfoReq {
				token: token.into(),
			})
			.send()
			.await?;
		if !res.status().is_success() {
			return Err(AuthServiceError::RequestFailed(
				res.url().clone(),
				res.status(),
			));
		}
		let token_info: OAuthTokenInfoResp = res.json().await?;
		if !token_info.active {
			return Err(AuthServiceError::InvalidCredentials);
		}
		let client_id = token_info
			.client_id
			.ok_or(AuthServiceError::MissingResponseField("client_id"))?;
		if client_id != self.config.oauth_client_id {
			return Err(AuthServiceError::InvalidCredentials);
		}
		let id = token_info
			.sub
			.ok_or(AuthServiceError::MissingResponseField("sub"))?;
		let email = token_info
			.email
			.ok_or(AuthServiceError::MissingResponseField("email"))?;
		Ok(UserDetails {
			id,
			email,
			profile_url: self.config.oauth_user_profile_url.clone(),
		})
	}
}

#[cfg(test)]
#[path = "auth_tests.rs"]
mod tests;
