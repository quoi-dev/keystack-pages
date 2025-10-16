mod errors;
mod auth;
mod sites;
mod pages;
mod collections;
mod files;
mod language_tool;

use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
pub use errors::*;
pub use auth::*;
pub use sites::*;
pub use pages::*;
pub use collections::*;
pub use files::*;
pub use language_tool::*;

#[derive(Debug, Copy, Clone, Deserialize)]
pub struct PagedQuery {
	pub page: u32,
	pub page_size: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct PagedResp<T> {
	pub total_count: u64,
	pub page_count: u32,
	pub page_size: u32,
	pub page: u32,
	pub items: Vec<T>,
}

impl PagedQuery {
	pub fn validate(&self) -> Result<(), ErrorResp> {
		if self.page_size < 10 {
			return Err(ErrorResp::new_static(
				StatusCode::BAD_REQUEST,
				"Invalid page_size",
			));
		}
		Ok(())
	}
}

impl<T> PagedResp<T> {
	pub fn new(items: Vec<T>, total_count: u64, query: PagedQuery) -> Self {
		let page_count =
			((total_count + (query.page_size as u64) - 1) / (query.page_size as u64)) as u32;
		Self {
			items,
			total_count,
			page_count: page_count.max(1),
			page_size: query.page_size,
			page: query.page,
		}
	}

	pub fn map<S, F>(self, f: F) -> PagedResp<S>
	where
		F: FnMut(T) -> S,
	{
		PagedResp {
			items: self.items.into_iter().map(f).collect(),
			total_count: self.total_count,
			page_count: self.page_count,
			page_size: self.page_size,
			page: self.page,
		}
	}
}
