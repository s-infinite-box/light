#[async_std::main]
async fn main() {
    // 生成实体类
    light_migration::db_proc().await.expect("db proc error");
}