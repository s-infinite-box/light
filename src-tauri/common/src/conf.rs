use std::path::PathBuf;
use crate::constants::CONFIG_DIR;

pub fn get_config_path() -> Option<PathBuf> {
    if let Some(home) = dirs::home_dir(){
        return Some(home.join(CONFIG_DIR))
    }
    None
}

pub fn get_db_path() -> Option<PathBuf> {
    match get_config_path() {
        None => {None }
        Some(conf_path) => {
            Some(conf_path.join("sqlite.db"))
        }
    }
}
