use log::info;
use tokio::net::TcpListener;
use crate::config::AppConfig;
use crate::handler::{build_admin_router, build_router};
use crate::service::AppState;

mod handler;
mod config;
mod repository;
mod service;
mod model;
mod extractor;

#[tokio::main]
async fn main() {
	let _ = dotenvy::dotenv();
	env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

	let config = AppConfig::load_from_env();
	let state = AppState::new(config.clone()).await;
	state.files.start_unused_file_deleter();

	let router = build_router(state.clone());
	let admin_router = build_admin_router(state.clone());

	tokio::spawn(async move {
		info!(
			"Listening on http://{} (admin)",
			state.config.admin_bind_address
		);
		let listener = TcpListener::bind(&state.config.admin_bind_address)
			.await
			.expect("Unable to bind TCP listener");
		axum::serve(listener, admin_router)
			.await
			.expect("Unable to start Axum server");
	});

	info!("Listening on http://{}", config.bind_address);
	let listener = TcpListener::bind(&config.bind_address)
		.await
		.expect("Unable to bind TCP listener");
	axum::serve(listener, router)
		.await
		.expect("Unable to start Axum server");
}
