use axum::routing::get;
use axum::Router;
use light_common::conf::get_sqlite_conn;
use light_migration::sea_orm_migration::MigratorTrait;
use light_migration::Migrator;

pub mod api;
pub mod entity;
pub mod service;

pub struct ApiRoute {
  pub router: Router,
}

pub async fn start() -> anyhow::Result<()> {
  let conn = get_sqlite_conn().expect("get db conn error");

  #[cfg(debug_assertions)]
  Migrator::down(&conn, None)
    .await
    .expect("down: panic message");
  Migrator::up(&conn, None).await.expect("up: panic message");
  let router = Router::new();
  let router = router.route("/", get(|| async { "Hello, World!" }));

  let listener = tokio::net::TcpListener::bind("0.0.0.0:8008")
    .await
    .expect("bind error");
  axum::serve(listener, router).await?;
  Ok(())
}
