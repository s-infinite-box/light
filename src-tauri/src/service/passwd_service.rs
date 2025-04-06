use super::entity::prelude::Passwd;
use crate::entity::passwd::{ActiveModel, Model};
use crate::service::{passwd_service, DB};
use sea_orm::{
  ActiveModelTrait, DbErr, DeleteResult, EntityTrait, InsertResult,
};
use serde_json::{json, Value};

/// 查询所有密码
pub async fn find_all_passwd() -> Result<Vec<Model>, DbErr> {
  Passwd::find().all(&DB).await
}

/// 新增
pub async fn insert_passwd(passwd: Value) -> Result<InsertResult<ActiveModel>, DbErr> {
  let result = Passwd::find().into_json().all(&DB).await.expect("Passwd::find_all_passwd");
  let passwd = serde_json::from_value::<Model>(passwd).unwrap();
  Passwd::insert(passwd).exec(&DB).await
}

/// 修改
pub async fn update_passwd(passwd: ActiveModel) -> Result<Model, DbErr> {
  passwd.update(&DB).await
}
/// 删除
pub async fn delete_passwd(id: String) -> Result<DeleteResult, DbErr> {
  Passwd::delete_by_id(id).exec(&DB).await
}
