use crate::entity::passwd::{ActiveModel, Entity, Model};
use sea_orm::{ActiveModelTrait, DatabaseConnection, DbErr, DeleteResult, EntityTrait, Set};
use std::error::Error;
use serde_json::Value;
use uuid::Uuid;

/// 查询所有密码
pub async fn find_all_passwd(db: &DatabaseConnection,) -> Result<Vec<Value>, DbErr> {
  Entity::find().into_json().all(db).await
}

/// 新增
pub async fn insert_passwd(
  db: &DatabaseConnection,
  input: &str,
) -> Result<ActiveModel, Box<dyn Error>> {
  let p: Model = serde_json::from_str(input)?;
  ActiveModel {
    username: Set(p.username.to_owned()),
    password: Set(p.password.to_owned()),
    category: Set(p.category.to_owned()),
    id: Set(Uuid::new_v4().to_string()),
    ..Default::default()
  }
  .save(db)
  .await
  .map_err(|e| e.into())
}

/// 修改
pub async fn update_passwd(db: &DatabaseConnection, input: &str) -> Result<Model, Box<dyn Error>> {
  let p: Model = serde_json::from_str(input)?;
  ActiveModel {
    username: Set(p.username.to_owned()),
    password: Set(p.password.to_owned()),
    category: Set(p.category.to_owned()),
    ..ActiveModel::from(p)
  }
  .update(db)
  .await
  .map_err(|e| e.into())
}

/// 删除
pub async fn delete_passwd(db: &DatabaseConnection, id: &str) -> Result<DeleteResult, DbErr> {
  Entity::delete_by_id(id)
    .exec(db)
    .await
}

#[cfg(test)]
mod test {
  use light_common::conf::get_sqlite_conn;
  use super::*;
  macro_rules! aw {
    ($e:expr) => {
      // tokio 异步测试
        tokio_test::block_on($e)
    };
  }
  
  // 同步
  #[test]
  fn test_sync() {
    let db = get_sqlite_conn().unwrap();
    let res = aw!(find_all_passwd(&db));
    println!("{:?}", res);
  }

  // 插入
  #[tokio::test]
  async fn test_proc_passwd() {
    let db = get_sqlite_conn().unwrap();
    // 插入
    let input = r#"{"username": "test", "password": "123456", "category": "test"}"#;
    let res = insert_passwd(&db, input).await.unwrap();
    println!("{:?}", res);
    let res = aw!(find_all_passwd(&db));
    println!("{:?}", res);
    // 修改
    // let input = r#"{"id": 1, "username": "test1", "password": "123456", "category": "test"}"#;
    // let res = update_passwd(&db, input).await.unwrap();
    // println!("{:?}", res);
  }
}