use sea_orm_cli::{DateTimeCrate, GenerateSubcommands};
use std::path::MAIN_SEPARATOR_STR;

pub fn build_generate_command(
  database_url: String,
  output_dir: String,
  tables: Vec<String>,
) -> GenerateSubcommands {
  GenerateSubcommands::Entity {
    compact_format: false,
    expanded_format: false,
    include_hidden_tables: false,
    tables, // 表名集合
    ignore_tables: vec!["seaql_migrations".to_owned()],
    max_connections: 1,
    acquire_timeout: 30,
    output_dir, // 输出目录
    database_schema: None,
    database_url, // 数据库连接
    with_prelude: "all".to_owned(),
    with_serde: "none".to_owned(),
    serde_skip_deserializing_primary_key: false,
    serde_skip_hidden_column: false,
    with_copy_enums: false,
    date_time_crate: DateTimeCrate::Time,
    lib: false,
    model_extra_derives: vec![],
    model_extra_attributes: vec![],
    enum_extra_derives: vec![],
    enum_extra_attributes: vec![],
    seaography: false,
    impl_active_model_behavior: true,
  }
}

pub fn get_entity_path() -> String {
  let mut app_path_str = String::new();
  let curr_dir = std::env::current_dir().expect("get current dir error");
  let curr_dir_str = curr_dir.to_str().expect("");
  if let Some(idx) = curr_dir_str.rfind("src-tauri") {
    app_path_str = app_path_str + &curr_dir_str[0..idx + "src-tauri".len()];
  } else {
    let entity_path = curr_dir.join("src-tauri");
    if entity_path.exists() {
      app_path_str = app_path_str + entity_path.to_str().expect("");
    }
  }

  if app_path_str.is_empty() {
    panic!("get entity path error")
  }
  app_path_str + MAIN_SEPARATOR_STR + "src" + MAIN_SEPARATOR_STR + "entity"

  // env::current_dir()
  //   .expect("get current dir error")
  //   .parent()
  //   .expect("get parent dir error")
  //   .join("src")
  //   .as_path()
  //   .join("entity")
  //   .to_str()
  //   .expect("get entity path error")
  //   .to_string()
  // use std::path::MAIN_SEPARATOR_STR;
  // "..".to_string() + MAIN_SEPARATOR_STR + "src" + MAIN_SEPARATOR_STR + "entity"
}

// test
#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test() {
    get_entity_path();
  }
}
