use sea_orm_migration::cli;
use light_migration::Migrator;

#[async_std::main]
async fn main() {
    // 调用cli命令行主函数，解析命令参数执行相应命令
    cli::run_cli(Migrator).await; // 执行cli 从执行命令行获取参数
}