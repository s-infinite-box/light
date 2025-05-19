use crate::mgt::table_create_dict_202504021::Dict;
use crate::mgt::table_create_passwd_202504021::Passwd;
use crate::mgt::table_create_passwd_tag_202504021::PasswdTag;
use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::Statement;
use sea_orm_migration::sea_orm::prelude::Uuid;

pub const COUNT: i32 = 10;
pub const CATEGORY: &'static str = "init_test_category";
pub const TAG: &'static str = "init_test_tag";

pub struct Migration;
impl MigrationName for Migration {
  fn name(&self) -> &str {
    "table_insert_test_data"
  }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
  async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    #[cfg(debug_assertions)]
    init_test_data(manager.get_connection()).await?;
    Ok(())
  }

  async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    #[cfg(debug_assertions)]
    reset_init_test_data(manager).await?;
    Ok(())
  }
}

// todo 学习下为什么需要 <'_>
// 使用 <'_> 是为了满足 Rust 的借用检查器的需求，确保引用在使用期间是有效的，同时又不必显式地命名生命周期。
pub async fn reset_init_test_data(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
  // todo sqlite 不支持truncate，添加其他实现
  if let sea_orm::DatabaseBackend::Sqlite = manager.get_database_backend() {
    return Ok(());
  }
  let mut sts = Table::truncate();
  sts.table(Passwd::Table);
  manager.truncate_table(sts).await?;
  let mut sts = Table::truncate();
  sts.table(Dict::Table);
  manager.truncate_table(sts).await?;
  let mut sts = Table::truncate();
  sts.table(PasswdTag::Table);
  manager.truncate_table(sts).await?;
  Ok(())
}

async fn init_test_data(db: &dyn ConnectionTrait) -> Result<(), DbErr> {
  // passwd 表插入测试数据
  let (sql, values) = build_passwd_sql();
  let passwd_insert_sql_str = r#"
INSERT INTO passwd (username, password, category, id, created_date, created_by, updated_date, updated_by, is_delete)
VALUES "#;
  // Construct a `Statement` if the SQL contains value bindings
  let stmt = Statement::from_sql_and_values(
    db.get_database_backend(),
    passwd_insert_sql_str.to_owned() + sql.as_str(),
    // todo values为可变时，map内闭包s也是可变，直接s.into()会编译不通过，why
    // values.as_mut_slice().into_iter().map(|s| sea_query::Value::from(s.clone())),
    values.as_slice().into_iter().map(|s| s.into()),
  );
  println!("{:?}", stmt.to_string());
  db.execute(stmt).await?;

  let tag_uuid = Uuid::new_v4().to_string();

  // 字典表插入tag，category
  let dictionary_insert_sql_str = r#"
INSERT INTO dict (type, name, value, id, created_date, created_by, updated_date, updated_by, is_delete)
VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?),
       (?, ?, ?, ?, ?, ?, ?, ?, ?);"#;
  let date = chrono::Local::now().naive_local().to_string();
  let stmt = Statement::from_sql_and_values(
    db.get_database_backend(),
    dictionary_insert_sql_str,
    [
      "password".into(),
      "category".into(),
      CATEGORY.into(),
      Uuid::new_v4().to_string(),
      date.clone(),
      "init_test".into(),
      date.clone(),
      "init_test".into(),
      "0".into(),
      "password".into(),
      "tag".into(),
      TAG.into(),
      tag_uuid.clone(),
      date.clone(),
      "init_test".into(),
      date.clone(),
      "init_test".into(),
      "0".into(),
    ]
    .map(|s| s.into()),
  );
  println!("{:?}", stmt.to_string());
  db.execute(stmt).await?;

  // 字典表插入tag，category
  // let (sql, values) = build_passwd_tag_sql(&values);
  let stmt = Statement::from_sql_and_values(
    db.get_database_backend(),
    format!(
      r#"
insert into passwd_tag
(tag_id, passwd_id, id, created_date, created_by, updated_date, updated_by, is_delete)
select '{:?}',
       e.id,
       e.id,
       '{:?}',
       e.created_by,
       '{:?}',
       e.updated_by,
       0
from passwd e;
"#,
      tag_uuid,
      date.clone(),
      date.clone()
    ),
    [],
  );
  println!("{:?}", stmt.to_string());
  db.execute(stmt).await?;

  Ok(())
}

fn build_passwd_sql() -> (String, Vec<String>) {
  let mut sql_str = "(?,?,?,?,?,?,?,?,?)".to_string();
  fn get_values(num: i32) -> Vec<String> {
    vec![
      (num.to_string() + "init_test_username").into(),
      (num.to_string() + "init_test_password").into(),
      CATEGORY.into(),
      Uuid::new_v4().to_string(),
      chrono::Local::now().naive_local().to_string(),
      "init_test".into(),
      chrono::Local::now().naive_local().to_string(),
      "init_test".into(),
      "0".into(),
    ]
  }
  let mut values = get_values(0);
  for i in 0..COUNT {
    sql_str += ",(?,?,?,?,?,?,?,?,?)";
    values.append(&mut get_values(i + 1))
  }
  (sql_str, values)
}

#[cfg(test)]
mod tests {
  use super::*;
  use light_common::conf::get_sqlite_conn;

  // 同步
  #[tokio::test]
  async fn test_init_test_data() {
    let db = get_sqlite_conn().unwrap();

    let res = init_test_data(&db).await;
    if let Err(e) = res {
      println!("{}", e);
    }
  }

  #[tokio::test]
  async fn test_reset_init_test_data() {
    let db = get_sqlite_conn().unwrap();
    let db = db.into_schema_manager_connection();

    let res = reset_init_test_data(&SchemaManager::new(db)).await;
    if let Err(e) = res {
      println!("{}", e);
    }
  }
}
