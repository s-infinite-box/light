use crate::constants::*;
use sea_orm::{Database, DatabaseConnection, DbErr};
use std::path::PathBuf;
pub fn get_config_path() -> Option<PathBuf> {

  // #[cfg(not(debug_assertions))]
  match dirs::home_dir() {
    None => None,
    Some(home) => {
      let config_path = home.join(CONFIG_DIR);
      // 目录不存在，创建目录
      if !config_path.exists() {
        match std::fs::create_dir_all(&config_path) {
          Ok(_) => {}
          Err(e) => {
            eprintln!("create config dir error:{}", e);
            return None;
          }
        }
      }
      Some(config_path)
    },
  }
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
      Some(SQLITE_DB_URL_PREFIX.to_string() + db_path.to_str().unwrap() + "?mode=rwc")
    }
  }
}

// 连接参数 
pub fn get_sqlite_conn() -> Result<DatabaseConnection, DbErr> {
  // 另起线程，避免当前线程执行future,future又等待当前线程释放资源，导致死锁
  // https://huanglei.rocks/posts/bridging-sync-and-async-rust/
  std::thread::spawn(move || {
    // 创建tokio::runtime，因为此方法应该只在系统启动时调用一次，故而创建临时rt
    // todo, 考虑复用，创建全局静态rt
    let rt = tokio::runtime::Builder::new_current_thread()
      .enable_all()
      .build()
      .unwrap();
    futures::executor::block_on(async {
      // 这里使用 runtime 来 block
      rt.block_on(Database::connect(
        get_sqlite_db_url().expect("get db url error")
      ))
    })
  })
  .join()
  .unwrap()
}

// test
#[cfg(test)]
mod test {
  #[test]
  fn test_get_sqlite_db_conn() {
    let db = super::get_sqlite_conn().expect("get db conn error");
  }
  
  #[test]
  fn test_get_sqlite_db_url() {
    let db_url = super::get_sqlite_db_url().expect("get db url error");
    println!("db_url:{}", db_url);
  }
}
