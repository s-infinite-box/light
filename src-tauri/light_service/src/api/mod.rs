use axum::http;
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};

pub mod passwd_api;

#[derive(Deserialize)]
struct Params {
  page: Option<u64>,
  posts_per_page: Option<u64>,
}

#[derive(Serialize)]
pub struct ValuedMessage<T: Serialize> {
  #[serde(rename = "_")]
  value: T,
}

/*

impl IntoResponse for ValuedMessage {
  fn into_response(self) -> Response {
    let mut res = ().into_response();
    *res.status_mut() = self;
    res
  }
}
*/