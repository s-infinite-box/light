use crate::entity::passwd::{ActiveModel, Entity, Model};
use sea_orm::{
  ActiveModelTrait, DatabaseConnection, DbErr, DeleteResult, EntityTrait, IntoActiveModel, Set,
};
use serde_json::Value;
use std::error::Error;
use uuid::Uuid;

/// 查询所有密码
pub async fn find_all_passwd(db: &DatabaseConnection) -> Result<Vec<Value>, DbErr> {
  Entity::find().into_json().all(db).await
}

/// 新增
pub async fn insert_passwd(
  db: &DatabaseConnection,
  input: &str,
) -> Result<ActiveModel, Box<dyn Error>> {
  let p: Model = serde_json::from_str(input)?;
  let mut p = p.into_active_model();
  p.id = Set(Uuid::new_v4());
  p.into_active_model().save(db).await.map_err(|e| e.into())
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
pub async fn delete_passwd(
  db: &DatabaseConnection,
  id: &str,
) -> Result<DeleteResult, Box<dyn Error>> {
  Entity::delete_by_id(Uuid::parse_str(id)?)
    .exec(db)
    .await
    .map_err(|e| e.into())
}

#[cfg(test)]
mod test {
  use super::*;
  use light_common::conf::get_sqlite_conn;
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

  // sea 原始 crud
  #[tokio::test]
  async fn test_passwd_crud() {
    let db1 = get_sqlite_conn().unwrap();
    let db = &db1;

    // 插入
    // let input = r#"{"username": "test", "password": "123456", "category": "test"}"#;
    // let p = serde_json::to_value(input).unwrap();
    // println!("{:?}", p);

    let uuid = Uuid::new_v4();

    let result = ActiveModel {
      username: Set(Some("test".to_owned())),
      password: Set("123456".to_owned()),
      category: Set(Some("test".to_owned())),
      id: Set(uuid),
      created_date: Set(chrono::Local::now().naive_local()),
      created_by: Set("admin".to_string()),
      updated_date: Set(chrono::Local::now().naive_local()),
      updated_by: Set("admin".to_string()),
      is_delete: Set(0),
    }
    .insert(db)
    .await;

    if result.is_err() {
      println!("{:?}", result.err().unwrap().to_string());
      return;
    }
    println!("insert result: {:?}", result.unwrap());

    let result = Entity::find_by_id(uuid).one(db).await.expect("find error").unwrap();
    println!("find: {:?}", result);
    let mut active_model = result.into_active_model();
    active_model.username = Set(Some("update".to_owned()));
    let model = active_model.update(db).await.expect("update error");
    println!("update: {:?}", model);
    
    let result = model.into_active_model().delete(db).await.expect("delete error");
    println!("delete: {:?}", result);
    
  }
}
