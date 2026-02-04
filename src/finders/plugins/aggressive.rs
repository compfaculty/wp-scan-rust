use crate::error::Result;
use crate::models::Plugin;
use crate::scanner::target::Target;

pub async fn find_aggressive(target: &Target, plugin_slugs: &[String]) -> Result<Vec<Plugin>> {
    let mut plugins = Vec::new();
    
    // Check common plugin files for each slug
    for slug in plugin_slugs {
        let plugin_paths = vec![
            format!("wp-content/plugins/{}/", slug),
            format!("wp-content/plugins/{}/{}.php", slug, slug),
            format!("wp-content/plugins/{}/readme.txt", slug),
        ];
        
        for path in plugin_paths {
            let url = target.url(&path);
            let response = target.http_client.fetch_head(&url.to_string()).await?;
            
            if response.is_success() || response.status == 403 {
                plugins.push(Plugin::new(
                    slug.clone(),
                    url.to_string(),
                    "Aggressive Detection".to_string(),
                ));
                break; // Found this plugin, move to next
            }
        }
    }
    
    Ok(plugins)
}
