use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::Mutex;

pub const CONFIG_DIR: &str = ".pphome";
pub const SQLITE_DB_URL_PREFIX: &str = "sqlite://";
pub const ENTITY_DIR: &str = "entity";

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
