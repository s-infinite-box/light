use light_common::conf::get_sqlite_conn;
use light_migration::Migrator;
use sea_orm_migration::MigratorTrait;

#[async_std::main]
async fn main() {
  // 数据库表重置
  let conn = get_sqlite_conn().expect("get db conn error");
  // https://www.sea-ql.org/SeaORM/docs/migration/running-migration/#migrating-programmatically
  // up all
  // Migrator::up(&conn, None).await?;

  // down所有
  // Migrator::reset(&conn).await?;
  // 先down所有再up所有
  Migrator::refresh(&conn)
    .await
    .expect("refresh: panic message");

  // 校验
  // let schema_manager = SchemaManager::new(&conn); // To investigate the schema
  // assert!(schema_manager.has_table("dict").await?);
  // assert!(schema_manager.has_table("passwd").await?);
  // assert!(schema_manager.has_table("passwd_tag").await?);
}
