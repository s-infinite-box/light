use light_common::conf::get_sqlite_db_url;
use light_migration::get_entity_path;
use sea_orm_cli::{DateTimeCrate, GenerateSubcommands, run_generate_command};

/**
# 根据数据库表生成实体类
## 在 **[`light_migration::build_generate_command()`]** 方法修改相关参数
## 在 **[`get_entity_path()`]** 方法修改实体类生成路径
*/
#[async_std::main]
async fn main() {
  // 执行cli 从执行命令行获取参数
  // cli::run_cli(Migrator).await;
  let db_url = get_sqlite_db_url().expect("get db url error");
  let generate_subcommands = GenerateSubcommands::Entity {
    compact_format: true,
    expanded_format: true,
    include_hidden_tables: false,
    tables: vec![], // 表名集合 如果为空则生成所有表
    ignore_tables: vec!["seaql_migrations".to_owned()],
    max_connections: 1,
    acquire_timeout: 30,
    output_dir: get_entity_path(), // 输出目录
    database_schema: None,
    database_url: db_url,           // 数据库连接
    with_prelude: "all".to_owned(), // 生成prelude.rs 将entity结构体as为实体类名称
    with_serde: "both".to_owned(),  // 序列化
    serde_skip_deserializing_primary_key: false,
    serde_skip_hidden_column: false,
    with_copy_enums: false,
    date_time_crate: DateTimeCrate::Chrono, // 时间框架
    lib: false,                             // lib or mod
    model_extra_derives: vec![],
    model_extra_attributes: vec![], //
    enum_extra_derives: vec![],     // enum拓展派生宏
    enum_extra_attributes: vec![],  // enum拓展属性
    seaography: true,
    impl_active_model_behavior: true,
  };
  // match &generate_subcommands {
  //   GenerateSubcommands::Entity {
  //     compact_format: _,
  //     expanded_format,
  //     include_hidden_tables,
  //     tables,
  //     ignore_tables,
  //     max_connections,
  //     acquire_timeout,
  //     output_dir,
  //     database_schema,
  //     database_url,
  //     with_prelude,
  //     with_serde,
  //     serde_skip_deserializing_primary_key,
  //     serde_skip_hidden_column,
  //     with_copy_enums,
  //     date_time_crate,
  //     lib,
  //     model_extra_derives,
  //     model_extra_attributes,
  //     enum_extra_derives,
  //     enum_extra_attributes,
  //     seaography,
  //     impl_active_model_behavior,
  //   } => {
  //     println!("{database_url}");
  //   }
  // };

  let _ = run_generate_command(generate_subcommands, true)
    .await
    .is_err_and(|err| {
      println!("{}", err);
      true
    });
}
