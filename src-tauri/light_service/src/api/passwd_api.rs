use super::Params;
use crate::service::passwd_service;
use axum::{
  Router,
  extract::{Form, Path, Query, State},
  http::StatusCode,
  response::Html,
  routing::{get, get_service, post},
};
use sea_orm::{DatabaseConnection, DbErr};
use serde_json::Value;
use crate::entity::passwd::{ActiveModel, Entity, Model};

pub async fn page_password(
  db: State<DatabaseConnection>,
  Query(params): Query<Params>,
) -> Result<(StatusCode, Vec<Model>), (StatusCode, String)> {
  let result = passwd_service::find_all_passwd(&db).await;
  match result {
    Ok(v) => {
      Ok((StatusCode::OK, v))
    }
    Err(err) => {
      Err((StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))
    }
  }
}
