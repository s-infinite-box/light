use super::entity::prelude::Passwd;
use crate::entity::passwd::Model;
use sea_orm::{DatabaseConnection, DbErr, EntityTrait};

pub async fn find_all_passwd(db: &DatabaseConnection) -> Result<Vec<Model>, DbErr> {
  Passwd::find().all(db).await
}
