use super::{PageParams, PageResp};
use crate::service::passwd_service::page_passwd;
use axum::{
  extract::{Query, State},
  http::StatusCode,
};
use sea_orm::DatabaseConnection;
use serde_json::Value;

pub async fn page_password(
  db: State<DatabaseConnection>,
  Query(params): Query<PageParams>,
) -> Result<(StatusCode, PageResp<Vec<Value>>), (StatusCode, String)> {
  let page = params.page.unwrap_or(1);
  let per_page = params.per_page.unwrap_or(10);
  let (result, total) = page_passwd(&db, page, per_page).await.expect("查询失败");

  // let result = serde_json::to_string(&result).expect("序列化失败");
  Ok((
    StatusCode::OK,
    PageResp {
      total: Some(total),
      data: Some(result),
    },
  ))
}
