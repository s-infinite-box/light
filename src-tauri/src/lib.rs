use cmds::*;
use core::light;
use tauri::menu::{MenuBuilder, MenuId, MenuItemBuilder, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager};

pub mod cmds;
pub mod core;
pub mod entity;
pub mod service;
pub mod utils;

/// tauri 启动
#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[allow(clippy::panic)]
pub fn run() {
  let builder = tauri::Builder::default();
  //  devtools
  #[cfg(debug_assertions)]
  let builder = builder.plugin(tauri_plugin_devtools::init());
  builder
    .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
      let _ = show_window(app);
    }))
    .setup(|app| {
      //  初始化菜单
      light::init_menu?;
      //  初始化核心对象
      tauri::async_runtime::block_on(async move {
        light::resolve_setup(app).await;
      });
      Ok(())
    })
    // rust fn register
    .invoke_handler(tauri::generate_handler![encrypt_data, decrypt_data,])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}

fn show_window(app: &AppHandle) {
  let windows = app.webview_windows();
  windows
    .values()
    .next()
    .expect("Sorry, no window found")
    .set_focus()
    .expect("Can't Bring Window to Focus");
}
