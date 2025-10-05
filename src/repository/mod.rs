mod sites;
mod pages;
mod files;
mod page_files;
mod collections;
mod collection_pages;

pub use sites::*;
pub use pages::*;
pub use files::*;
pub use page_files::*;
pub use collections::*;
pub use collection_pages::*;

use std::sync::Arc;
use sqlx::{migrate, PgPool};
use sqlx::postgres::PgDatabaseError;
use crate::config::AppConfig;

pub async fn connect_pg_pool(config: Arc<AppConfig>) -> PgPool {
	let pool = PgPool::connect(&config.database_url)
		.await
		.expect("Unable to connect to postgres database");
	migrate!("./migrations")
		.run(&pool)
		.await
		.expect("Unable to migrate postgres database");
	pool
}

pub fn get_failed_constraint(err: &sqlx::Error) -> Option<&str> {
	err.as_database_error()
		.and_then(|err| err.try_downcast_ref::<PgDatabaseError>())
		.and_then(PgDatabaseError::constraint)
}

#[cfg(test)]
mod tests {
	use testcontainers_modules::postgres::Postgres;
	use testcontainers_modules::testcontainers::ContainerAsync;
	use testcontainers_modules::testcontainers::runners::AsyncRunner;
	use tokio::sync::OnceCell;
	use crate::config::AppConfig;
	use crate::repository::connect_pg_pool;

	static TEST_PG: OnceCell<(ContainerAsync<Postgres>, String)> = OnceCell::const_new();

	pub async fn get_test_pg_url() -> String {
		if let Ok(url) = std::env::var("TEST_DATABASE_URL") {
			return url;
		}
		let (_, url) = TEST_PG
			.get_or_init(|| async {
				let container = Postgres::default()
					.start()
					.await
					.expect("Unable to start Postgres test container");
				let host = container
					.get_host()
					.await
					.expect("Unable to get Postgres test container host");
				let port = container
					.get_host_port_ipv4(5432)
					.await
					.expect("Unable to get Postgres test container port");
				let url = format!("postgres://postgres:postgres@{host}:{port}/postgres");
				(container, url)
			})
			.await;
		url.clone()
	}

	#[tokio::test]
	async fn test_migrations() {
		connect_pg_pool(AppConfig::load_from_test_env().await).await;
	}
}

#[cfg(test)]
pub use tests::get_test_pg_url;
