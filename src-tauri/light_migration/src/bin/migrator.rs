#[async_std::main]
async fn main() {
    // 数据库表生成
    light_migration::db_proc().await.expect("db proc error");
}