use crate::error::Result;
use crate::models::Theme;
use crate::scanner::target::Target;

pub async fn find_aggressive(target: &Target, theme_slugs: &[String]) -> Result<Vec<Theme>> {
    let mut themes = Vec::new();
    
    // Check common theme files for each slug
    for slug in theme_slugs {
        let theme_paths = vec![
            format!("wp-content/themes/{}/", slug),
            format!("wp-content/themes/{}/style.css", slug),
            format!("wp-content/themes/{}/index.php", slug),
        ];
        
        for path in theme_paths {
            let url = target.url(&path);
            let response = target.http_client.fetch_head(&url.to_string()).await?;
            
            if response.is_success() || response.status == 403 {
                themes.push(Theme::new(
                    slug.clone(),
                    url.to_string(),
                    "Aggressive Detection".to_string(),
                ));
                break; // Found this theme, move to next
            }
        }
    }
    
    Ok(themes)
}
