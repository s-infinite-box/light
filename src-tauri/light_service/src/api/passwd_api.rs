use super::Params;
use crate::service::passwd_service;
use axum::{
  extract::{Query, State},
  http::StatusCode,
};
use sea_orm::DatabaseConnection;
use serde_json::Value;

pub async fn page_password(
  db: State<DatabaseConnection>,
  // Query(params): Query<Params>,
) -> Result<(StatusCode, String), (StatusCode, String)> {
  let result = passwd_service::find_all_passwd(&db)
    .await
    .expect("查询失败");
  let result = serde_json::to_string(&result).expect("序列化失败");
  Ok((StatusCode::OK, result))
}
