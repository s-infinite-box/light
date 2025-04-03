use cmds::*;
use tauri::menu::{MenuBuilder, MenuId, MenuItemBuilder, SubmenuBuilder};
use tauri::{Emitter, Manager};
pub mod service;
pub mod cmds;
pub mod utils;
pub mod api;
pub mod entity;
/// tauri 启动
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub async fn run() {
  tauri::Builder::default()
    .setup(|app| {
      let about_id = MenuId::new("about");
      let refresh_id = MenuId::new("refresh");
      let close_id = MenuId::new("close");

      let about_item = MenuItemBuilder::with_id(about_id.clone(), "关于").build(app)?;
      let refresh_item = MenuItemBuilder::with_id(refresh_id.clone(), "强制刷新")
        .accelerator("cmdOrControl+R")
        .build(app)?;
      let close_item = MenuItemBuilder::with_id(close_id.clone(), "退出")
        .accelerator("cmdOrControl+Q")
        .build(app)?;

      let file_submenu = SubmenuBuilder::new(app, "File")
        .item(&about_item)
        .item(&refresh_item)
        .item(&close_item)
        .build()?;

      let menu = MenuBuilder::new(app).item(&file_submenu).build()?;

      app.set_menu(menu)?;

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

      Ok(())
    })
    // 绑定前后端通信函数
    .invoke_handler(tauri::generate_handler![encrypt_data, decrypt_data,])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}


