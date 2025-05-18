use cmds::*;
use core::light;
use tauri::{AppHandle, Manager};

pub mod cmds;
pub mod core;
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
      light::init_menu(app)?;
      //  初始化核心对象
      tauri::async_runtime::block_on(async move {
        light::resolve_setup(app).await;
      });
      //  启动web服务
      tauri::async_runtime::spawn(async move {
        let rlt = light_service::start().await;
        #[cfg(debug_assertions)]
        println!("{rlt:?}")
      });
      // let _ = light_service::start();
      Ok(())
    })
    // 注册rust方法到前端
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
