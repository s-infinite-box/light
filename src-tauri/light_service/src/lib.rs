use crate::api::passwd_api::page_password;
use axum::routing::get;
use axum::Router;
use light_common::conf::get_sqlite_conn;
use tracing::info;
pub mod api;
pub mod entity;
pub mod service;

pub async fn start() {
  let conn = get_sqlite_conn().expect("get db conn error");

  info!("Starting server");

  // Create the router
  let router = Router::new()
    .route("/passwd", get(page_password))
    .fallback(async |uri: axum::http::Uri| {
      (
        axum::http::StatusCode::NOT_FOUND,
        format!("404 NOT FOUND, URI: {}", uri),
      )
    })
    .with_state(conn);
  // light_common::axum_util::DB.set(conn).expect("db init err");
  // let router = app(None, Some("/api/"));
  // Start server
  let addr = "0.0.0.0:8008";
  let listener = tokio::net::TcpListener::bind(addr)
    .await
    .expect("TcpListener bind error");

  info!(
    "Server listening on {}",
    listener.local_addr().expect("local_addr error")
  );

  axum::serve(listener, router)
    .await
    .expect("axum server error");
}
