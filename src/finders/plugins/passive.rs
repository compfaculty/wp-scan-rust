use crate::error::Result;
use crate::finders::base::extract_slugs_from_content;
use crate::finders::regex_patterns::PLUGIN_PATH_PATTERN;
use crate::models::Plugin;
use crate::scanner::target::Target;

pub async fn find_passive(target: &Target) -> Result<Vec<Plugin>> {
    // Fetch homepage
    let response = target.http_client.fetch(&target.url.to_string()).await?;
    
    // Extract plugin slugs from content
    let found_slugs = extract_slugs_from_content(&response.body, &PLUGIN_PATH_PATTERN);
    
    // Convert to Plugin models
    let plugins: Vec<Plugin> = found_slugs
        .into_iter()
        .map(|slug| {
            Plugin::new(
                slug,
                format!("{}/wp-content/plugins/", target.url),
                "Passive Detection".to_string(),
            )
        })
        .collect();
    
    Ok(plugins)
}
