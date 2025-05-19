use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

pub mod passwd_api;

/// 分页查询参数
#[derive(Deserialize)]
pub struct PageParams {
  page: Option<u64>,
  per_page: Option<u64>,
}

/// 分页查询resp
#[derive(Serialize)]
pub struct PageData<T: Serialize> {
  total: Option<u64>,
  data: Option<T>,
}

impl<T: Serialize> IntoResponse for PageData<T> {
  fn into_response(self) -> Response{
    serde_json::to_string(&self).unwrap().into_response()
  }
}
