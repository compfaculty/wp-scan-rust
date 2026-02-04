use crate::db::{plugins, themes};
use crate::error::Result;
use crate::finders::{plugins as plugin_finders, themes as theme_finders, users as user_finders};
use crate::scanner::target::Target;
use crate::config::DetectionMode;

pub async fn enumerate_plugins(
    target: &Target,
    mode: DetectionMode,
) -> Result<Vec<crate::models::Plugin>> {
    // Load plugin list from database (popular by default)
    let plugin_metadata = plugins::PluginMetadata::load().unwrap_or_else(|_| {
        // Fallback to empty if database not available
        plugins::PluginMetadata {
            popular: Vec::new(),
            vulnerable: Vec::new(),
            all: Vec::new(),
        }
    });
    
    let plugin_slugs = plugin_metadata.popular_slugs();
    plugin_finders::enumerate_plugins(target, mode, plugin_slugs).await
}

pub async fn enumerate_themes(
    target: &Target,
    mode: DetectionMode,
) -> Result<Vec<crate::models::Theme>> {
    // Load theme list from database (popular by default)
    let theme_metadata = themes::ThemeMetadata::load().unwrap_or_else(|_| {
        // Fallback to empty if database not available
        themes::ThemeMetadata {
            popular: Vec::new(),
            vulnerable: Vec::new(),
            all: Vec::new(),
        }
    });
    
    let theme_slugs = theme_metadata.popular_slugs();
    theme_finders::enumerate_themes(target, mode, theme_slugs).await
}

pub async fn enumerate_users(target: &Target) -> Result<Vec<crate::models::User>> {
    // Enumerate users by checking author IDs 1-10
    let user_ids: Vec<u32> = (1..=10).collect();
    user_finders::enumerate_users(target, &user_ids).await
}
