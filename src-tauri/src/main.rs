#![cfg_attr(
  all(not(debug_assertions), target_os = "windows"),
  windows_subsystem = "windows"
)]

use light_common::conf::get_sqlite_conn;
use light_tauri_lib::api;
use rocket::{launch, routes};
use std::thread;

///
#[launch]
async fn rocket() -> _ {
  let conn = match get_sqlite_conn().await {
    Ok(conn) => conn,
    Err(err) => panic!("{}", err),
  };

  light_tauri_lib::run();
  
  rocket::build()
    .manage(conn)
    .mount("/", routes![api::index, api::get_all_passwd])
}
