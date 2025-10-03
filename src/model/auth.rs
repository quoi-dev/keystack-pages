use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct OAuthContext {
	pub client_id: String,
	pub authorize_url: String,
	pub token_endpoint_url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct OAuthTokenInfoReq {
	pub token: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OAuthTokenInfoResp {
	pub active: bool,
	pub sub: Option<String>,
	pub email: Option<String>,
	pub client_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UserDetails {
	pub id: String,
	pub email: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub profile_url: Option<String>,
}
