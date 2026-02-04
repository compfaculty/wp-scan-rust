use crate::db::updater::DbUpdater;
use crate::error::Result;

#[allow(dead_code)]
pub async fn check_database() -> Result<bool> {
    let updater = DbUpdater::new()?;
    
    if !updater.missing_files().is_empty() {
        return Ok(true); // Needs update
    }
    
    if updater.is_outdated()? {
        return Ok(true); // Needs update
    }
    
    Ok(false) // Up to date
}
