use sea_orm_migration::prelude::*;
use std::path::MAIN_SEPARATOR_STR;

use migration::Migrator;
use sea_orm::{Database, DatabaseConnection, DbErr};
async fn run() -> Result<(), DbErr> {

    let conn: DatabaseConnection = Database::connect(get_db_url()).await.expect("db connect error");
    
    // 重置
    Migrator::reset(&conn).await?;
    // 同步
    Migrator::refresh(&conn).await?;
    // 校验
    // let schema_manager = SchemaManager::new(&conn); // To investigate the schema
    // assert!(schema_manager.has_table("bakery").await?);
    // assert!(schema_manager.has_table("chef").await?);
    Ok(())
}
#[async_std::main]
async fn main() {
    // cli::run_cli(Migrator).await; // 执行cli 从执行命令行获取参数
    let _ = run().await; // 直接调用方法
}