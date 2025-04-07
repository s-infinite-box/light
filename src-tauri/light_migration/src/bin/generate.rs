use light_common::conf::get_sqlite_db_url;
use light_migration::get_entity_path;

/**
# 根据数据库表生成实体类
## 在 **[`light_migration::build_generate_command()`]** 方法修改相关参数
## 在 **[`get_entity_path()`]** 方法修改实体类生成路径
*/
#[async_std::main]
async fn main() {
  // 执行cli 从执行命令行获取参数
  // cli::run_cli(Migrator).await;
  light_migration::entity_proc(
    // db url
    get_sqlite_db_url().expect("get db url error"),
    // entity dir
    get_entity_path(),
    // tables, 如果为空则处理所有
    vec![],
  )
  .await
  .expect("entity proc error");
}
