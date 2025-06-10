use crate::entity::passwd::{ActiveModel, Column, Entity, Model};
use sea_orm::QueryFilter;
use sea_orm::{
  ActiveModelTrait, ColumnTrait, DatabaseConnection, DbErr, DeleteResult, EntityTrait,
  IntoActiveModel, PaginatorTrait, Set,
};
use serde_json::Value;
use std::error::Error;
use uuid::Uuid;

/// 查询所有密码
pub async fn find_all_passwd(db: &DatabaseConnection) -> Result<Vec<Value>, DbErr> {
  Entity::find().into_json().all(db).await
}

/// 分页查询所有密码
pub async fn page_passwd(
  db: &DatabaseConnection,
  current_page: u64,
  page_count: u64,
  category: Option<Vec<String>>,
  username: String,
) -> Result<(Vec<Value>, u64), DbErr> {
  #[cfg(debug_assertions)]
  println!(
    "current_page: {}, page_count: {}, category: {:?}",
    current_page, page_count, category
  );

  let mut select = Entity::find();
  if let Some(category) = category {
    select = select.filter(Column::Category.is_in(&category));
  }
  if !username.is_empty() {
    select = select.filter(Column::Username.contains(username));
  }
  // Setup paginator
  let paginator = select.into_json().paginate(db, page_count);
  // 总数
  let num_pages = paginator.num_pages().await?;

  // Fetch paginated posts
  let page_data = paginator.fetch_page(current_page - 1).await?;
  Ok((page_data, num_pages))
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
  use chrono::NaiveDateTime;
  use sea_orm::NotSet;
  use super::*;
  use crate::entity::passwd::{InsertModel, UpdateModel};
  use light_common::conf::get_sqlite_conn;
  use light_macro::init_id;
  use serde_json::json;

  macro_rules! aw {
    ($e:expr) => {
      // tokio 异步测试
      tokio_test::block_on($e)
    };
  }

  #[tokio::test]
  async fn test_findall_passwd_success() {}
  #[tokio::test]
  async fn test_page_passwd_success() {
    let db = &get_sqlite_conn().unwrap();

    // Act
    let result = page_passwd(&db, 1, 1, None, "".into()).await;
    if result.is_err() {
      println!("{:?}", result.err().unwrap().to_string());
      panic!("{}", "test_page_passwd_success error")
    }
    // Assert
    let (data, num_pages) = result.unwrap();
    assert_eq!(data.len(), 1);
    println!(
      "page_passwd_success: {:?}",
      serde_json::to_string(&data).expect("json error")
    );
    println!("num_pages: {:?}", num_pages)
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
    let uuid = Uuid::new_v4();

    let active_model = ActiveModel {
      username: Set(Some("test".to_owned())),
      password: Set("123456".to_owned()),
      category: Set(Some("test".to_owned())),
      id: Set(uuid),
      // created_date: Set(chrono::Local::now().naive_local()),
      created_date: NotSet::<NaiveDateTime>,
      created_by: NotSet::<String>,
      updated_date: Set(chrono::Local::now().naive_local()),
      updated_by: Set("admin".to_string()),
      is_delete: Set(0),
    };

    let result = active_model.insert(db).await;

    if result.is_err() {
      println!("{:?}", result.err().unwrap().to_string());
      return;
    }
    println!("insert result: {:?}", result.unwrap());

    let result = Entity::find_by_id(uuid)
      .one(db)
      .await
      .expect("find error")
      .unwrap();
    println!("find: {:?}", result);
    let mut active_model = result.into_active_model();
    active_model.username = Set(Some("update".to_owned()));
    let model = active_model.update(db).await.expect("update error");
    println!("update: {:?}", model);

    let result = model
      .into_active_model()
      .delete(db)
      .await
      .expect("delete error");
    println!("delete: {:?}", result);
  }

  // string json model 转换
  #[tokio::test]
  async fn test_passwd_json() {
    let input = r#"{
      "username": "test",
      "password": "123456",
      "category": "test"
    }"#;
    // 序列化为json
    let p: Value = serde_json::from_str(input).unwrap();
    assert_eq!(
      p,
      json!({
        "password": "123456",
        "username": "test",
        "category": "test"
      })
    );
    assert_eq!(p["password"], "123456".to_string());
    println!("password: {:?}", p["password"]);
    assert_eq!(
      p.get("password").unwrap().to_string(),
      "\"123456\"".to_string()
    );
    println!("password: {:?}", p.get("password"));
    // 直接序列化为Model 需要有全部字段 否则会panic
    // let input = r#"{
    //   "username": "test",
    //   "password": "123456",
    //   "category": "test",
    //   "id": "1",
    // }"#;
    // let p: Model = serde_json::from_str(input).unwrap();
    let db1 = get_sqlite_conn().unwrap();
    let db = &db1;
    let uuid = Uuid::new_v4();

    let result = ActiveModel {
      username: Set(Some("json".to_owned())),
      password: Set("json123".to_owned()),
      category: Set(Some("json".to_owned())),
      id: Set(uuid),
      created_date: Set(chrono::Local::now().naive_local()),
      created_by: Set("admin".to_string()),
      updated_date: Set(chrono::Local::now().naive_local()),
      updated_by: Set("admin".to_string()),
      is_delete: Set(0),
    }
    .insert(db)
    .await
    .expect("insert error");
    println!("insert result: {:?}", result);
    let result = Entity::find_by_id(uuid).one(db).await.unwrap().unwrap();

    // model 转 json str
    let rlt_str = serde_json::to_string(&result).unwrap();
    println!("model ==> json_str: {}", rlt_str);
    // model 转 json
    let json = serde_json::to_value(result).unwrap();
    println!("model ==> json: {:?}", json);
    // json 转 json str
    let json_str = serde_json::to_string(&json).unwrap();
    println!("json ==> json_str: {}", json_str);
    // json 转 model
    let model: Model = serde_json::from_value(json).unwrap();
    println!("json ==> model: {:?}", model);
    // json str 转model
    let model: Model = serde_json::from_str(rlt_str.as_str()).unwrap();
    println!("json_str ==> model: {:?}", model);
    // json str 转 json
    let json: Value = serde_json::from_str(rlt_str.as_str()).unwrap();
    println!("json_str ==> json: {:?}", json);
  }

  #[test]
  fn test_passwd_macro() {
    let model = ActiveModel {
      username: Set(Some("test".to_owned())),
      password: Set("123456".to_owned()),
      category: Set(Some("test".to_owned())),
      created_date: Set(chrono::Local::now().naive_local()),
      created_by: Set("admin".to_string()),
      updated_date: Set(chrono::Local::now().naive_local()),
      updated_by: Set("admin".to_string()),
      is_delete: Set(0),
      id: Set(Uuid::new_v4()),
    };
    println!("aaa: {:?}", model.id);
    let mut model = Model::try_from(model).expect("");
    init_id! { Model:id }
    model.init_id();
    println!("model: {:?}", model.id);
    InsertModel::new();
    let insert_model = InsertModel {
      username: Default::default(),
      password: Default::default(),
      category: Default::default(),
    };
    let update_model = UpdateModel {
      username: Default::default(),
      password: Default::default(),
      category: Default::default(),
      id: Default::default(),
      created_date: Default::default(),
      created_by: Default::default(),
      is_delete: Default::default(),
    };
  }
}
