use crate::service::passwd_service;
use crate::utils::encrypt;
use crate::wrap_err;

/// tauri/js交互层

/// 封装Result，方便前端处理
type CmdResult<T = ()> = Result<T, String>;

// 加密解密
#[tauri::command]
pub fn encrypt_data(data: &str) -> CmdResult<String> {
  wrap_err!(encrypt::encrypt_data(data))
}

#[tauri::command]
pub fn decrypt_data(data: &str) -> CmdResult<String> {
  wrap_err!(encrypt::decrypt_data(data))
}

// 密码管理
#[tauri::command]
pub fn get_all_passwd() -> CmdResult<Vec<serde_json::Value>> {

  wrap_err!(passwd_service::find_all_passwd())
}
#[tauri::command]
pub fn insert_passwd(passwd: serde_json::Value) -> CmdResult<serde_json::Value> {
  wrap_err!(passwd_service::insert_passwd(passwd))
}
#[tauri::command]
pub fn remove_passwd(passwd: &str) -> CmdResult<serde_json::Value> {
  wrap_err!(passwd_service::remove_passwd(passwd))
}