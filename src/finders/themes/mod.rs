pub mod passive;
pub mod aggressive;

use crate::error::Result;
use crate::models::Theme;
use crate::scanner::target::Target;
use crate::config::DetectionMode;

pub async fn enumerate_themes(
    target: &Target,
    mode: DetectionMode,
    theme_slugs: &[String],
) -> Result<Vec<Theme>> {
    let mut themes = Vec::new();
    
    // Passive detection: check URLs in page content
    if mode == DetectionMode::Passive || mode == DetectionMode::Mixed {
        let passive_themes = passive::find_passive(target).await?;
        themes.extend(passive_themes);
    }
    
    // Aggressive detection: check known theme paths
    if mode == DetectionMode::Aggressive || mode == DetectionMode::Mixed {
        let aggressive_themes = aggressive::find_aggressive(target, theme_slugs).await?;
        themes.extend(aggressive_themes);
    }
    
    Ok(themes)
}
