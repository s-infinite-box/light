use rocket::get;
use sea_orm::DatabaseConnection;
use sea_orm::prelude::Json;
use super::service::passwd;

#[get("/")]
pub async  fn get_all_passwd(db: &DatabaseConnection) -> Json {
  passwd::find_all_passwd(db).await.iter().map(|p| p.password().clone())
}

