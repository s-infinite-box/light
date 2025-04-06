// use super::service::passwd;
// use rocket::serde::json::Json;
// use rocket::{State, get};
// use sea_orm::DatabaseConnection;
//
// #[get("/all_passwd")]
// pub async fn get_all_passwd(db: &State<DatabaseConnection>) -> Json<Vec<String>> {
//   let db = db as &DatabaseConnection;
//   Json(
//     passwd::find_all_passwd(db)
//       .await
//       .unwrap()
//       .into_iter()
//       .map(|b| b.password)
//       .collect::<Vec<String>>(),
//   )
// }
