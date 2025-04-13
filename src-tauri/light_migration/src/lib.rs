pub mod mgt;

use light_common::conf::get_sqlite_conn;
use sea_orm::DbErr;
use sea_orm_migration::prelude::*;
use std::path::MAIN_SEPARATOR_STR;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
  fn migrations() -> Vec<Box<dyn MigrationTrait>> {
    vec![
      Box::new(mgt::table_create_dict_202504021::Migration),
      Box::new(mgt::table_create_passwd_202504021::Migration),
      Box::new(mgt::table_create_passwd_tag_202504021::Migration),
    ]
  }
}

pub async fn db_proc() -> Result<(), DbErr> {
  let conn = get_sqlite_conn().expect("get db conn error");
  // https://www.sea-ql.org/SeaORM/docs/migration/running-migration/#migrating-programmatically
  // up all
  // Migrator::up(&conn, None).await?;

  // down所有
  // Migrator::reset(&conn).await?;

  // 先down所有再up所有
  Migrator::refresh(&conn).await?;

  // 校验
  // let schema_manager = SchemaManager::new(&conn); // To investigate the schema
  // assert!(schema_manager.has_table("dict").await?);
  // assert!(schema_manager.has_table("passwd").await?);
  // assert!(schema_manager.has_table("passwd_tag").await?);
  Ok(())
}


pub fn get_entity_path() -> String {
  let mut app_path_str = String::new();
  let curr_dir = std::env::current_dir().expect("get current dir error");
  let curr_dir_str = curr_dir.to_str().expect("");
  if let Some(idx) = curr_dir_str.rfind("src-tauri") {
    app_path_str = app_path_str + &curr_dir_str[0..idx + "src-tauri".len()];
  } else {
    let entity_path = curr_dir.join("src-tauri");
    if entity_path.exists() {
      app_path_str = app_path_str + entity_path.to_str().expect("");
    }
  }

  if app_path_str.is_empty() {
    panic!("get entity path error")
  }
  app_path_str + MAIN_SEPARATOR_STR + "light_orm" + MAIN_SEPARATOR_STR + "src" + MAIN_SEPARATOR_STR + "entity"

  // env::current_dir()
  //   .expect("get current dir error")
  //   .parent()
  //   .expect("get parent dir error")
  //   .join("src")
  //   .as_path()
  //   .join("entity")
  //   .to_str()
  //   .expect("get entity path error")
  //   .to_string()
  // use std::path::MAIN_SEPARATOR_STR;
  // "..".to_string() + MAIN_SEPARATOR_STR + "src" + MAIN_SEPARATOR_STR + "entity"
}

// test
#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test() {
    get_entity_path();
  }


}
