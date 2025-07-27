use crate::api::passwd_api::page_password;
use axum::Router;
use axum::routing::get;
use light_common::conf::get_sqlite_conn;
use tracing::{info, warn};
pub mod api;
pub mod entity;
pub mod service;

pub async fn start() {
  let conn = get_sqlite_conn().expect("get db conn error");

  info!("Starting server");

  // Create the router
  let mut router = Router::new()
    // .route("/passwd", get(page_password))
    .fallback(async |uri: axum::http::Uri| {
      warn!("404 NOT FOUND, URI: {}", uri);
      (
        axum::http::StatusCode::NOT_FOUND,
        format!("404 NOT FOUND, URI: {}", uri),
      )
    });
  // .with_state(conn);
  router = entity::passwd::app(Some(router), Some("/api/"));
  router = entity::dict::app(Some(router), Some("/api/"));
  router = entity::passwd_tag::app(Some(router), Some("/api/"));

  light_common::axum_util::DB.set(conn).expect("db init err");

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
