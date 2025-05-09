use crate::mgt::table_create_passwd_202504021;
use crate::mgt::table_create_passwd_202504021::Passwd;
use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::Statement;
use sea_orm_migration::sea_orm::prelude::Uuid;

pub struct Migration;
impl MigrationName for Migration {
  fn name(&self) -> &str {
    "table_insert_test_data"
  }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
  async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    init_test_password_data(manager.get_connection()).await?;

    Ok(())
  }

  async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    let mut sts = Table::truncate();
    sts.table(Passwd::Table);
    manager.truncate_table(sts).await?;
    
    Ok(())
  }
}

async fn init_test_password_data(db: &dyn ConnectionTrait) -> Result<(), DbErr> {
  let (sql, mut values) = build_passwd_sql();
  let insert_sql_str = r#"INSERT INTO passwd (username, password, category, id, created_date, created_by, updated_date, updated_by, is_delete)VALUES "#;
  // Construct a `Statement` if the SQL contains value bindings
  let stmt = Statement::from_sql_and_values(
    db.get_database_backend(),
    insert_sql_str.to_owned() + sql.as_str(),
    values
      .as_mut_slice()
      .into_iter()
      .map(|s| sea_query::Value::from(s.clone())),
  );
  println!("{:?}", stmt.to_string());
  db.execute(stmt).await?;
  Ok(())
}

fn build_passwd_sql() -> (String, Vec<String>) {
  let mut sql_str = "(?,?,?,?,?,?,?,?,?)".to_string();
  fn get_values() -> Vec<String> {
    vec![
      "init_test_username".into(),
      "init_test_password".into(),
      "init_test_category".into(),
      Uuid::new_v4().to_string(),
      chrono::Local::now().naive_local().to_string(),
      "init_test".into(),
      chrono::Local::now().naive_local().to_string(),
      "init_test".into(),
      "0".into(),
    ]
  }
  let mut values = get_values();
  for _ in 0..10 {
    sql_str += ",(?,?,?,?,?,?,?,?,?)";
    values.append(&mut get_values())
  }
  (sql_str, values)
}

#[cfg(test)]
mod tests {
  use super::*;
  use light_common::conf::get_sqlite_conn;

  // 同步
  #[tokio::test]
  async fn test_sync() {
    let db = get_sqlite_conn().unwrap();

    let res = init_test_password_data(&db).await;
    if let Err(e) = res {
      println!("{}", e);
    }
  }
}
