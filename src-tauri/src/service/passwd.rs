use sea_orm::{DatabaseConnection, DbErr, EntityTrait};
use crate::entity::passwd::Model;
use super::entity::prelude::Passwd;


pub async  fn find_all_passwd(db: &DatabaseConnection) -> Result<Vec<Model>, DbErr> {
  Passwd::find().all(db).await
}

