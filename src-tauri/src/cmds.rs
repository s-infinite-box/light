use crate::entity::passwd;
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
// #[tauri::command]
// pub async fn get_all_passwd() {
//   wrap_err!(passwd_service::find_all_passwd().await);
// }
#[tauri::command]
pub async fn add_passwd(input_str: &str) -> CmdResult<serde_json::Value> {
  wrap_err!(passwd_service::insert_passwd(input_str).await)
}
#[tauri::command]
pub async fn update_passwd(input_str: &str) -> CmdResult<serde_json::Value> {
  wrap_err!(passwd_service::update_passwd(input_str).await)
}
// #[tauri::command]
// pub async fn remove_passwd(id: &str) -> CmdResult<serde_json::Value> {
//   wrap_err!(passwd_service::delete_passwd(id).await)
// }