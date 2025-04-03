use light_common::conf::{get_sqlite_conn, get_sqlite_db_url};
use light_migration::Migrator;
use light_migration::generate::{build_generate_command, get_entity_path};
use sea_orm::DbErr;
use sea_orm_cli::run_generate_command;
use sea_orm_migration::prelude::*;
use std::error::Error;

async fn db_proc() -> Result<(), DbErr> {
  let conn = get_sqlite_conn().await.expect("get db conn error");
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

async fn entity_proc() -> Result<(), Box<dyn Error>> {
  println!("{}", get_entity_path());
  run_generate_command(
    build_generate_command(
      // db url
      get_sqlite_db_url().expect("get db url error"),
      // entity dir
      get_entity_path(),
      vec![],
    ),
    true,
  )
  .await
}

#[async_std::main]
async fn main() {
  // cli::run_cli(Migrator).await; // 执行cli 从执行命令行获取参数
  db_proc().await.expect("db proc error"); // 直接调用方法
  entity_proc().await.expect("entity proc error");
}
