use crate::error::Result;
use crate::finders::base::check_paths_for_slug;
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
        
        if let Ok(Some((found_slug, url))) = check_paths_for_slug(target, slug, &theme_paths).await {
            themes.push(Theme::new(
                found_slug,
                url,
                "Aggressive Detection".to_string(),
            ));
        }
    }
    
    Ok(themes)
}
