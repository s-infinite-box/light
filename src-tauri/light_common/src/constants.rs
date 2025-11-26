use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::Mutex;
use tokio::runtime::Runtime;

/// release 模式下，使用 $HOME/.pphome 作为配置目录
#[cfg(not(debug_assertions))]
pub const CONFIG_DIR: &str = ".pphome";
#[cfg(not(debug_assertions))]
pub const SQLITE_DB_URL_PREFIX: &str = "sqlite://";

/// debug 模式下，使用当前目录作为配置目录
#[cfg(debug_assertions)]
pub const CONFIG_DIR: &str = ".pphome_debug";
#[cfg(debug_assertions)]
pub const SQLITE_DB_URL_PREFIX: &str = "sqlite://";

pub const EXPAND_MODEL_NAME: &str = "LightModel";

pub static RUN_TIEM: Lazy<Runtime> = Lazy::new(|| {
  // tokio::runtime::Builder::new_current_thread()
  //   .enable_all()
  //   .build()
  //   .expect("create runtime err")
  Runtime::new().expect("create runtime err")
});

pub static HOSTNAME: Lazy<String> = Lazy::new(|| {
  // Arc::new(
  hostname::get()
    .expect("get hostname err")
    .to_str()
    .expect("get hostname to str err")
    .to_string()
  // )
});

pub static GLOBAL_DATA: Lazy<Mutex<HashMap<&str, String>>> = Lazy::new(|| {
  let mut m = HashMap::new();
  m.insert(
    "hostname",
    hostname::get()
      .expect("get hostname err")
      .to_str()
      .expect("get hostname to str err")
      .to_string(),
  );
  Mutex::new(m)
});
