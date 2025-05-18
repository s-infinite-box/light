use axum::Router;
use axum::routing::get;
use light_common::conf::get_sqlite_conn;
use light_migration::sea_orm_migration::MigratorTrait;
use light_migration::Migrator;
use crate::api::passwd_api::page_password;

pub mod api;
pub mod entity;
pub mod service;

pub async fn start() -> anyhow::Result<()> {
  let conn = get_sqlite_conn().expect("get db conn error");

  #[cfg(debug_assertions)]
  Migrator::down(&conn, None).await?;
  Migrator::up(&conn, None).await?;

  // Create the router
  let router = Router::new()
    .route("/passwd", get(page_password))
    .with_state(conn);

  // Start server
  let addr = "0.0.0.0:8008";
  let listener = tokio::net::TcpListener::bind(addr).await?;
  #[cfg(debug_assertions)]
  println!("Server listening on {}", listener.local_addr()?);
  axum::serve(listener, router).await?;
  Ok(())
}
