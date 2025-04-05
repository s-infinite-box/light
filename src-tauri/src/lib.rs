use cmds::*;
use light_common::conf::get_sqlite_conn;
use rocket::{routes};
use tauri::menu::{MenuBuilder, MenuId, MenuItemBuilder, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager};
use tauri::ipc::private::tracing::{error, info};

pub mod api;
pub mod cmds;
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
  let builder = builder
    .plugin(tauri_plugin_devtools::init())
    .plugin(tauri_plugin_devtools_app::init());

  builder
    .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
      let _ = show_window(app);
    }))
    // appHandle处理，菜单按钮等
    .setup(|app| {
      let about_id = MenuId::new("about");
      let refresh_id = MenuId::new("refresh");
      let close_id = MenuId::new("close");

      app.set_menu(MenuBuilder::new(app)
          .item(
            &SubmenuBuilder::new(app, "File")
                .item(&MenuItemBuilder::with_id(about_id.clone(), "关于").build(app)?)
                .item(
                  &MenuItemBuilder::with_id(refresh_id.clone(), "强制刷新")
                      .accelerator("cmdOrControl+R")
                      .build(app)?,
                )
                .item(
                  &MenuItemBuilder::with_id(close_id.clone(), "退出")
                      .accelerator("cmdOrControl+Q")
                      .build(app)?,
                )
                .build()?,
          )
          .build()?)?;

      app.on_menu_event(move |app, event| {
        if event.id() == &about_id {
          if let Some(window) = app.get_webview_window("main") {
            window.emit("about-event", "aboutClick").unwrap();
          }
        } else if event.id() == &refresh_id {
          if let Some(window) = app.get_webview_window("main") {
            window.eval("location.reload(true);").unwrap();
          }
        } else if event.id() == &close_id {
          if let Some(window) = app.get_webview_window("main") {
            window.close().unwrap();
          }
        }
      });

      tauri::async_runtime::block_on(async move {
        tauri::async_runtime::spawn(async move {

          let conn = get_sqlite_conn().await;
        if conn.is_ok() {
          let rl = rocket::build()
              .manage(conn)
              .mount("/", routes![api::index, api::get_all_passwd])
              .launch()
              .await;
          if rl.is_ok() {
            info!("rocket start ok");
            return;
          }
        }
        error!("rocket start fail");
      })});

      Ok(())
    })
    // rust handler
    .invoke_handler(tauri::generate_handler![
      encrypt_data,
      decrypt_data,
    ])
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
