use axum::routing::get;
use axum::Router;

pub mod entity;
pub mod service;
pub mod api;

pub struct ApiRoute{
  pub router: Router,
  
}

pub async fn start() -> anyhow::Result<()> {
  let router = Router::new();
  let router = router.route("/", get(|| async { "Hello, World!" }));
  
  let listener = tokio::net::TcpListener::bind("0.0.0.0:8008").await.unwrap();
  axum::serve(listener, router).await?;
  Ok(())
}
