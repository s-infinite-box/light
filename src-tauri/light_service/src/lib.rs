use axum::routing::get;
use axum::Router;

pub mod entity;
pub mod service;
pub mod api;

pub struct ApiRoute{
  pub router: Router,
  
}

pub async fn start() -> anyhow::Result<()> {
  //  初始化数据库
  light_migration::db_proc().await.expect("db proc error");
  
  let router = Router::new();
  let router = router.route("/", get(|| async { "Hello, World!" }));
  
  let listener = tokio::net::TcpListener::bind(":8008").await?;
  axum::serve(listener, router).await?;
  Ok(())
}
