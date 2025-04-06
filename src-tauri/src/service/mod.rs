pub mod passwd_service;

use sea_orm::DatabaseConnection;
use light_common::conf::get_sqlite_conn;
use super::entity;

// 考虑使用tauri管理连接 todo
pub static DB: DatabaseConnection = get_sqlite_conn().await.unwrap();
