

/**
# 在 **[`light_migration::build_generate_command()`]** 方法修改相关参数
# 在 **[`light_migration::get_entity_path()`]** 方法修改实体类生成路径
*/
#[async_std::main]
async fn main() {
    // cli::run_cli(Migrator).await; // 执行cli 从执行命令行获取参数
    light_migration::entity_proc().await.expect("entity proc error");
}