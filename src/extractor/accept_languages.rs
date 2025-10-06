use axum::extract::FromRequestParts;
use axum::http::{header, request::Parts, StatusCode};
use std::sync::Arc;
use ahash::AHashSet;
use crate::service::AppState;

pub struct AcceptLanguages(pub Vec<String>);

impl AcceptLanguages {
	fn parse_item(s: &str) -> (&str, f32) {
		if let Some((k, q)) = s.split_once(";q=") {
			if let Ok(q) = q.parse::<f32>() {
				return (k, q);
			}
		}
		(s, 1.0)
	}

	fn expand_item(s: &str) -> impl Iterator<Item = &str> {
		let mut cur = Some((s, ""));
		std::iter::from_fn(move || {
			if let Some((code, _)) = cur {
				cur = code.rsplit_once("-");
				Some(code)
			} else {
				None
			}
		})
	}

	fn parse(value: &str) -> Vec<String> {
		let mut items = value
			.split(',')
			.map(str::trim)
			.map(Self::parse_item)
			.filter(|(code, q)| *code != "*" && *q > 0.0)
			.collect::<Vec<_>>();
		items.sort_by(|(_, a), (_, b)| b.total_cmp(a));
		let mut seen: AHashSet<String> = AHashSet::default();
		items
			.into_iter()
			.flat_map(|(k, _)| Self::expand_item(k))
			.filter_map(|s| {
				let value = s.to_ascii_lowercase();
				if seen.insert(value.clone()) {
					Some(value)
				} else {
					None
				}
			})
			.collect::<Vec<_>>()
	}
}

impl FromRequestParts<Arc<AppState>> for AcceptLanguages {
	type Rejection = StatusCode;

	async fn from_request_parts(
		parts: &mut Parts,
		_state: &Arc<AppState>,
	) -> Result<Self, Self::Rejection> {
		let languages = parts
			.headers
			.get(header::ACCEPT_LANGUAGE)
			.and_then(|value| value.to_str().ok())
			.map(|value| Self::parse(value))
			.unwrap_or_else(Vec::new);
		Ok(Self(languages))
	}
}

#[cfg(test)]
#[path = "accept_languages_tests.rs"]
mod tests;
