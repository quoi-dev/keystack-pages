use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageToolCheckReq {
	#[serde(skip_serializing_if = "Option::is_none")]
	pub text: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub data: Option<String>,
	pub language: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub dicts: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub mother_tongue: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub preferred_variants: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub enabled_rules: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub disabled_rules: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub enabled_categories: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub disabled_categories: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub enabled_only: Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub level: Option<LanguageToolCheckLevel>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LanguageToolCheckLevel {
	Default,
	Picky,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageToolCheckResp {
	pub software: LanguageToolSoftware,
	pub language: LanguageToolLanguage,
	#[serde(default)]
	pub matches: Vec<LanguageToolMatch>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageToolSoftware {
	pub name: String,
	pub version: String,
	pub build_date: String,
	pub api_version: i32,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub status: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub premium: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageToolLanguage {
	pub name: String,
	pub code: String,
	pub detected_language: LanguageToolDetectedLanguage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageToolDetectedLanguage {
	pub name: String,
	pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageToolMatch {
	pub message: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub short_message: Option<String>,
	pub offset: i32,
	pub length: i32,
	#[serde(default)]
	pub replacements: Vec<LanguageToolReplacement>,
	pub context: LanguageToolContext,
	pub sentence: String,
	pub rule: LanguageToolRule,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageToolReplacement {
	pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageToolContext {
	pub text: String,
	pub offset: i32,
	pub length: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageToolRule {
	pub id: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub sub_id: Option<String>,
	pub description: String,
	#[serde(default)]
	pub urls: Vec<LanguageToolRuleUrl>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub issue_type: Option<String>,
	pub category: LanguageToolRuleCategory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageToolRuleUrl {
	pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageToolRuleCategory {
	pub id: String,
	pub name: String,
}
