pub mod updater;
pub mod fingerprints;
pub mod plugins;
pub mod themes;
pub mod dynamic_finders;

use crate::error::{Result, WpscanError};
use dirs::home_dir;
use std::path::PathBuf;

pub const DB_DIR_NAME: &str = ".wpscan";
pub const DB_SUBDIR: &str = "db";

pub fn db_directory() -> Result<PathBuf> {
    let home = home_dir().ok_or_else(|| WpscanError::Config("Could not find home directory".to_string()))?;
    Ok(home.join(DB_DIR_NAME).join(DB_SUBDIR))
}

pub fn ensure_db_directory() -> Result<PathBuf> {
    let db_dir = db_directory()?;
    std::fs::create_dir_all(&db_dir)?;
    Ok(db_dir)
}
