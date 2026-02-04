use crate::error::Result;
use crate::finders::base::check_paths_for_slug;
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
        
        if let Ok(Some((found_slug, url))) = check_paths_for_slug(target, slug, &plugin_paths).await {
            plugins.push(Plugin::new(
                found_slug,
                url,
                "Aggressive Detection".to_string(),
            ));
        }
    }
    
    Ok(plugins)
}
