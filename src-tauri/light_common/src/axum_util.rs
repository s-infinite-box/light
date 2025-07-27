use axum::response::IntoResponse;
use once_cell::sync::OnceCell;
use sea_orm::DatabaseConnection;
use serde::{Deserialize, Serialize};
use serde_json::Error;

pub static DB: OnceCell<DatabaseConnection> = OnceCell::new();

pub const RESPONSE_SUCCESS: &str = "success";
pub const RESPONSE_ERROR: &str = "error";

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct CommonResponse<'a, T: serde::Serialize> {
  code: u8,
  data: Option<T>,
  state: &'a str,
  message: String,
}

impl<T: serde::Serialize> CommonResponse<'_, T> {
  pub fn success(data: Option<T>) -> Self {
    CommonResponse {
      code: 0,
      data,
      state: RESPONSE_SUCCESS,
      message: RESPONSE_SUCCESS.to_string(),
    }
  }

  pub fn from_result<E>(result: Result<T, E>) -> Self
  where
    E: ToString,
  {
    match result {
      Ok(data) => CommonResponse {
        code: 0,
        data: Some(data),
        state: RESPONSE_SUCCESS,
        message: RESPONSE_SUCCESS.to_string(),
      },
      Err(e) => CommonResponse {
        code: 1,
        data: None,
        state: RESPONSE_ERROR,
        message: e.to_string(),
      },
    }
  }

  pub fn error<E>(err: E) -> Self
  where
    E: Into<String>,
  {
    Self::error_data(None, err.into())
  }

  pub fn error_data(data: Option<T>, message: String) -> Self {
    Self::error_data_code(data, message, 1)
  }

  pub fn error_data_code(data: Option<T>, message: String, code: u8) -> Self {
    CommonResponse {
      code,
      data,
      state: RESPONSE_ERROR,
      message,
    }
  }
}

impl<T: serde::Serialize> IntoResponse for CommonResponse<'_, T> {
  fn into_response(self) -> axum::response::Response {
    let body = serde_json::to_string(&self).unwrap();
    axum::response::Response::builder()
      .status(axum::http::StatusCode::OK)
      .header(axum::http::header::CONTENT_TYPE, "application/json")
      .body(body.into())
      .unwrap()
  }
}

pub fn parse<T>(src: std::collections::HashMap<String, String>) -> Result<T, Error>
where
  T: serde::de::DeserializeOwned,
{
  serde_json::from_value(serde_json::to_value(&src)?)
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Pagination<T> {
  pub total_items: u64,
  pub total_pages: u64,
  pub page_data: Vec<T>,
}

impl<T> Pagination<T> {
  pub fn new(page_data: Vec<T>, total_pages: u64, total_items: u64) -> Self {
    Pagination {
      total_items,
      total_pages,
      page_data,
    }
  }
}
