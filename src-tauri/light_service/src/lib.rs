use crate::api::passwd_api::page_password;
use axum::routing::get;
use axum::Router;
use light_common::conf::get_sqlite_conn;
use light_migration::sea_orm_migration::MigratorTrait;
use light_migration::Migrator;
use sea_orm::DatabaseConnection;

pub mod api;
pub mod entity;
pub mod service;

pub async fn start() {
  let conn = get_sqlite_conn().expect("get db conn error");

  #[cfg(debug_assertions)]
  debug_init(&conn).await.expect("debug init error");

  // Create the router
  let router = Router::new()
    .route("/passwd", get(page_password))
    .with_state(conn);

  // Start server
  let addr = "0.0.0.0:8008";
  let listener = tokio::net::TcpListener::bind(addr)
    .await
    .expect("TcpListener bind error");

  log::info!(
    "Server listening on {}",
    listener.local_addr().expect("local_addr error")
  );
  axum::serve(listener, router)
    .await
    .expect("axum server error");
}
async fn debug_init(conn: &DatabaseConnection) -> anyhow::Result<()> {
  Migrator::down(conn, None).await?;
  Migrator::up(conn, None).await?;
  tracing_subscriber::fmt()
    .with_max_level(tracing::Level::DEBUG)
    .with_test_writer()
    .init();
  Ok(())
}
