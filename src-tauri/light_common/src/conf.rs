use crate::constants::*;
use sea_orm::{Database, DatabaseConnection, DbErr};
use std::path::PathBuf;
use tracing::info;

pub fn get_config_path() -> Option<PathBuf> {
  if let Some(home) = dirs::home_dir() {
    return Some(home.join(CONFIG_DIR));
  }
  None
}

pub fn get_sqlite_db_path() -> Option<PathBuf> {
  match get_config_path() {
    None => None,
    Some(conf_path) => Some(conf_path.join("sqlite.db")),
  }
}

pub fn get_sqlite_db_url() -> Option<String> {
  match get_sqlite_db_path() {
    None => None,
    Some(db_path) => {
      // 不加参数"?mode=rwc"，强制手动初始化
      Some(SQLITE_DB_URL_PREFIX.to_string() + db_path.to_str().unwrap())
    }
  }
}

// 连接参数 todo
pub async fn get_sqlite_conn() -> Result<DatabaseConnection, DbErr> {
  info!("get conn");
  Database::connect(get_sqlite_db_url().expect("get db url error")).await
}
