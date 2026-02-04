use crate::error::Result;
use crate::models::Plugin;
use crate::scanner::target::Target;
use regex::Regex;

pub async fn find_passive(target: &Target) -> Result<Vec<Plugin>> {
    let mut plugins = Vec::new();
    
    // Fetch homepage
    let response = target.http_client.fetch(&target.url.to_string()).await?;
    
    // Look for plugin URLs in page content
    // Pattern: /wp-content/plugins/PLUGIN_NAME/
    let plugin_regex = Regex::new(r#"/wp-content/plugins/([^/"']+)/"#).unwrap();
    
    let mut found_slugs = std::collections::HashSet::new();
    
    for captures in plugin_regex.captures_iter(&response.body) {
        if let Some(slug_match) = captures.get(1) {
            let slug = slug_match.as_str().to_string();
            if !found_slugs.contains(&slug) {
                found_slugs.insert(slug.clone());
                plugins.push(Plugin::new(
                    slug,
                    format!("{}/wp-content/plugins/", target.url),
                    "Passive Detection".to_string(),
                ));
            }
        }
    }
    
    Ok(plugins)
}
