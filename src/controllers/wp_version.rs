use crate::error::Result;
use crate::finders::wp_version;
use crate::models::WpVersion;
use crate::scanner::target::Target;
use crate::config::DetectionMode;

pub async fn detect_version(target: &Target, mode: DetectionMode) -> Result<Option<WpVersion>> {
    wp_version::detect_wp_version(target, mode).await
}
