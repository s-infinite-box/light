use cmds::*;
use core::light;
use tauri::{AppHandle, Manager};
use tracing::debug;
use tracing_subscriber::fmt::time::OffsetTime;

pub mod cmds;
pub mod core;
pub mod utils;

/// tauri 启动
#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[allow(clippy::panic)]
pub fn run() {
  let builder = tauri::Builder::default();
  //  devtools
  // #[cfg(debug_assertions)]
  // let builder = builder.plugin(tauri_plugin_devtools::init());
  #[cfg(not(debug_assertions))]
  let level = tracing::Level::INFO;
  #[cfg(debug_assertions)]
  let level = tracing::Level::DEBUG;
  tracing_subscriber::fmt()
    .with_max_level(level)
    .with_test_writer()
    .with_timer(OffsetTime::local_rfc_3339().expect("could not get local offset!"))
    .init();

  //  任何panic后，退出程序
  let default_panic = std::panic::take_hook();
  std::panic::set_hook(Box::new(move |info| {
    default_panic(info);
    debug!("程序异常退出");
    std::process::exit(1);
  }));

  builder
    // .plugin(
    //   //  单例进程
    //   tauri_plugin_single_instance::init(|app, _args, _cwd| {
    //     let _ = show_window(app);
    //   }),
    // )
    .setup(|app| {
      //  初始化菜单
      light::init_menu(app).expect("初始化菜单失败");
      //  初始化核心对象
      tauri::async_runtime::block_on(async move {
        light::resolve_setup(app).await;
      });
      //  启动web服务
      tauri::async_runtime::spawn(async move {
        light_service::start().await;
      });
      Ok(())
    })
    // 注册rust方法到前端
    .invoke_handler(tauri::generate_handler![encrypt_data, decrypt_data,])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}

fn _show_window(app: &AppHandle) {
  let windows = app.webview_windows();
  windows
    .values()
    .next()
    .expect("Sorry, no window found")
    .set_focus()
    .expect("Can't Bring Window to Focus");
}
