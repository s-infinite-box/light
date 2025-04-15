use axum::routing::get;
use axum::Router;

pub mod entity;
pub mod service;
pub async fn start() -> anyhow::Result<()> {
  let app = Router::new().route("/", get(|| async { "Hello, World!" }));
  let listener = tokio::net::TcpListener::bind("0.0.0.0:8008").await.unwrap();
  axum::serve(listener, app).await?;
  Ok(())
}
