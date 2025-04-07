use crate::utils::error;
use once_cell::sync::OnceCell;
use parking_lot::RwLock;
use sea_orm::DatabaseConnection;
use std::sync::Arc;
use tauri::menu::{MenuBuilder, MenuId, MenuItemBuilder, SubmenuBuilder};
use tauri::{App, AppHandle, Emitter, Manager};
use light_common::conf::get_sqlite_conn;

pub static VERSION: OnceCell<String> = OnceCell::new();

#[derive(Debug, Default, Clone)]
pub struct Light {
  pub app_handle: Arc<RwLock<Option<AppHandle>>>,
  pub is_exiting: Arc<RwLock<bool>>,
  // sea表明conn为线程安全，应该可以去掉读写锁，待优化 TODO
  pub db_conn: Arc<RwLock<Option<DatabaseConnection>>>,
}

impl Light {
  pub fn global() -> &'static Light {
    static LIGHT: OnceCell<Light> = OnceCell::new();

    LIGHT.get_or_init(|| Light {
      app_handle: Arc::new(RwLock::new(None)),
      is_exiting: Arc::new(RwLock::new(false)),
      db_conn: Arc::new(RwLock::new(None)),
    })
  }

  pub fn init(&self, app_handle: &AppHandle, db_conn: DatabaseConnection) {
    let mut handle = self.app_handle.write();
    *handle = Some(app_handle.clone());
    //  sqlite初始化失败处理
    *(self.db_conn.write()) = Some(db_conn);
  }

  pub fn get_db(&self) -> DatabaseConnection {
    self.db_conn.read().clone().unwrap()
  }
}

pub async fn resolve_setup(app: &mut App) {
  error::redirect_panic_to_log();
  //  初始化版本号
  VERSION.get_or_init(|| app.package_info().version.to_string().clone());
  //  初始化核心对象
  Light::global().init(app.app_handle(), get_sqlite_conn().unwrap());
}

pub fn init_menu(app: &mut App) -> Result<(), Box<dyn std::error::Error>>{
  //  菜单按钮
  let about_id = MenuId::new("about");
  let refresh_id = MenuId::new("refresh");
  let close_id = MenuId::new("close");

  app.set_menu(
    MenuBuilder::new(app)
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
        .build()?,
  )?;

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
  // 菜单按钮 end
}
