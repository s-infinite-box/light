use super::PageData;
use crate::service::passwd_service::page_passwd;
use axum::{
  extract::{Query, State},
  http::StatusCode,
};
use sea_orm::DatabaseConnection;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub struct PagePasswordParams {
  page: Option<u64>,
  per_page: Option<u64>,
  category: Option<String>,
  username: Option<String>,
}

pub async fn page_password(
  db: State<DatabaseConnection>,
  Query(params): Query<PagePasswordParams>,
) -> Result<(StatusCode, PageData<Vec<Value>>), (StatusCode, String)> {
  let (result, total) = page_passwd(
    &db,
    params.page.unwrap_or(1),
    params.per_page.unwrap_or(10),
    params.category.unwrap_or("".into()),
    params.username.unwrap_or("".into()),
  )
  .await
  .expect("查询失败");

  // let result = serde_json::to_string(&result).expect("序列化失败");
  Ok((
    StatusCode::OK,
    PageData {
      total: Some(total),
      data: Some(result),
    },
  ))
}
