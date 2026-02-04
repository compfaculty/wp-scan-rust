pub mod passive;
pub mod aggressive;

use crate::error::Result;
use crate::models::Plugin;
use crate::scanner::target::Target;
use crate::config::DetectionMode;

pub async fn enumerate_plugins(
    target: &Target,
    mode: DetectionMode,
    plugin_slugs: &[String],
) -> Result<Vec<Plugin>> {
    let mut plugins = Vec::new();
    
    // Passive detection: check URLs in page content
    if mode == DetectionMode::Passive || mode == DetectionMode::Mixed {
        let passive_plugins = passive::find_passive(target).await?;
        plugins.extend(passive_plugins);
    }
    
    // Aggressive detection: check known plugin paths
    if mode == DetectionMode::Aggressive || mode == DetectionMode::Mixed {
        let aggressive_plugins = aggressive::find_aggressive(target, plugin_slugs).await?;
        plugins.extend(aggressive_plugins);
    }
    
    Ok(plugins)
}
