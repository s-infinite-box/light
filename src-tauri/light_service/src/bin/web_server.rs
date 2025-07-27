use axum::Router;
use light_service::entity::*;
use sea_orm::sqlx::encode::IsNull::No;
use std::ops::Add;
#[tokio::main]
async fn main() {
  let router = passwd::app(None, Some("/api"));
  let string = "".to_string().add("123").as_str();
  let url = "0.0.0.0:18989";
  let listener = tokio::net::TcpListener::bind(url).await.unwrap();
  tracing::info!("listen on {}", url);
  axum::serve(listener, router)
    .await
    .expect("err start web server");
}
