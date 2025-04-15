use light_common::conf::{get_sqlite_conn, get_sqlite_db_url};
use light_migration::{get_entity_path, Migrator};
use sea_orm_cli::{run_generate_command, DateTimeCrate, GenerateSubcommands};
use sea_orm_migration::MigratorTrait;

/**
# 根据数据库表生成实体类
## 在 **[`light_migration::build_generate_command()`]** 方法修改相关参数
## 在 **[`get_entity_path()`]** 方法修改实体类生成路径
*/
#[async_std::main]
async fn main() {
  // 重新生成数据
  // **注意会清空所有表数据**
  Migrator::refresh(&get_sqlite_conn().expect("get db conn error"))
    .await
    .expect("TODO: panic message");

  //  生成实体类
  let generate_subcommands = GenerateSubcommands::Entity {
    //  看源码这个配置没取这个参数
    compact_format: true,
    //
    expanded_format: true,
    include_hidden_tables: false,
    // 表名集合 如果为空则生成所有表
    tables: vec![],
    // 忽略表集合
    ignore_tables: vec!["seaql_migrations".to_owned()],
    max_connections: 5,
    acquire_timeout: 30,
    // 输出目录
    output_dir: get_entity_path(),
    // 数据库架构
    database_schema: None,
    // 数据库连接
    database_url: get_sqlite_db_url().expect("get db url error"),
    // 生成prelude.rs 将entity结构体as为实体类名称
    with_prelude: "all".to_owned(),
    // 序列化 both：同时添加序列化和反序列化
    with_serde: "both".to_owned(),
    serde_skip_deserializing_primary_key: false,
    serde_skip_hidden_column: false,
    with_copy_enums: false,
    // 时间框架
    date_time_crate: DateTimeCrate::Chrono,
    // 实体类创建lib.rs or mod.rs
    lib: false,
    // 拓展derives
    model_extra_derives: vec![],
    enum_extra_derives: vec![],
    // 拓展attributes
    model_extra_attributes: vec![],
    enum_extra_attributes: vec![],
    //  GraphQL
    seaography: false,
    impl_active_model_behavior: true,
  };

  let _ = run_generate_command(generate_subcommands, true)
    .await
    .is_err_and(|err| {
      println!("{}", err);
      true
    });
}
