use light_common::conf::get_sqlite_db_url;
use light_migration::get_entity_path;
use sea_orm_cli::{run_generate_command, DateTimeCrate, GenerateSubcommands};
use sea_orm_migration::sea_orm::sqlx::{MySql, Postgres, Sqlite};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::EnvFilter;

/**
# 根据数据库表生成实体类
## 在 **[`light_migration::build_generate_command()`]** 方法修改相关参数
## 在 **[`get_entity_path()`]** 方法修改实体类生成路径
*/
#[tokio::main]
async fn main() {
  tracing_subscriber::fmt()
    .with_max_level(tracing::Level::TRACE)
    .with_test_writer()
    .init();

  // 重新生成数据
  // **注意会清空所有表数据**
  // Migrator::refresh(&get_sqlite_conn().expect("get db conn error"))
  //   .await
  //   .expect("refresh err");

  //  生成实体类
  let generate_subcommands = GenerateSubcommands::Entity {
    //  看源码这个配置貌似没有实际效果
    compact_format: true,
    //
    expanded_format: true,
    frontend_format: true,
    include_hidden_tables: false,
    // 表名集合 如果为空则生成所有表
    tables: vec![],
    // 忽略哪些表
    ignore_tables: vec!["seaql_migrations".to_owned()],
    max_connections: 15,
    acquire_timeout: 30,
    // 输出目录
    output_dir: get_entity_path(),
    // 数据库schema，sqlite用不上
    database_schema: None,
    // 数据库连接
    database_url: get_sqlite_db_url().expect("get db url error"),
    // 生成prelude.rs 通过如下处理来简化引用；
    // pub use super::user::Entity as User;
    with_prelude: "all".to_owned(),
    // 序列化 both：同时添加序列化和反序列化
    with_serde: "both".to_owned(),
    serde_skip_deserializing_primary_key: false,
    serde_skip_hidden_column: false,
    with_copy_enums: true,
    // 时间框架
    date_time_crate: DateTimeCrate::Chrono,
    // 实体类创建lib.rs or mod.rs
    lib: false,
    // 拓展derives
    model_extra_derives: vec!["light_macro::DeriveLightModel".to_owned()],
    enum_extra_derives: vec![],
    // 拓展attributes
    model_extra_attributes: vec![],
    enum_extra_attributes: vec![],
    //  GraphQL
    seaography: false,
    //  类似拦截器 true会生成一个空实现
    impl_active_model_behavior: true,
  };

  tracing::info!("generate_subcommands:{:#?}", generate_subcommands);

  let _ = run_generate_command(generate_subcommands, true)
    .await
    .is_err_and(|err| {
      println!("{}", err);
      true
    });
}
