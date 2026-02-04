use crate::error::Result;
use crate::scanner::target::Target;

#[allow(dead_code)]
pub async fn detect_main_theme(_target: &Target) -> Result<Option<crate::models::Theme>> {
    // Placeholder - will be implemented with finders
    Ok(None)
}
