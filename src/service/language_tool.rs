use std::sync::Arc;
use log::info;
use reqwest::header::AUTHORIZATION;
use reqwest::StatusCode;
use thiserror::Error;
use crate::config::AppConfig;
use crate::model::{LanguageToolCheckReq, LanguageToolCheckResp};

#[derive(Debug, Error)]
pub enum LanguageToolServiceError {
	#[error(transparent)]
	Reqwest(#[from] reqwest::Error),

	#[error("Language tool request failed with status {0}")]
	RequestFailed(StatusCode),

	#[error("Language tool is not configured")]
	NotConfiguted,
}

pub struct LanguageToolService {
	config: Arc<AppConfig>,
	client: reqwest::Client,
}

impl LanguageToolService {
	pub fn new(config: Arc<AppConfig>, client: reqwest::Client) -> Arc<Self> {
		if config.language_tool_url.is_some() {
			info!("Language tool is configured");
		} else {
			info!("Language tool is not configured");
		}

		Arc::new(Self { config, client })
	}

	pub async fn check(
		&self,
		req: &LanguageToolCheckReq,
	) -> Result<LanguageToolCheckResp, LanguageToolServiceError> {
		let url = self
			.config
			.language_tool_url
			.as_deref()
			.ok_or(LanguageToolServiceError::NotConfiguted)?;

		let mut request = self.client.post(url);
		if let Some(auth) = &self.config.language_tool_auth {
			request = request.header(AUTHORIZATION, auth);
		}

		let res = request.form(req).send().await?;
		if !res.status().is_success() {
			return Err(LanguageToolServiceError::RequestFailed(res.status()));
		}

		Ok(res.json().await?)
	}
}
