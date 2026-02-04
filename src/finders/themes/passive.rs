use crate::error::Result;
use crate::models::Theme;
use crate::scanner::target::Target;
use regex::Regex;

pub async fn find_passive(target: &Target) -> Result<Vec<Theme>> {
    let mut themes = Vec::new();
    
    // Fetch homepage
    let response = target.http_client.fetch(&target.url.to_string()).await?;
    
    // Look for theme URLs in page content
    // Pattern: /wp-content/themes/THEME_NAME/
    let theme_regex = Regex::new(r#"/wp-content/themes/([^/"']+)/"#).unwrap();
    
    let mut found_slugs = std::collections::HashSet::new();
    
    for captures in theme_regex.captures_iter(&response.body) {
        if let Some(slug_match) = captures.get(1) {
            let slug = slug_match.as_str().to_string();
            if !found_slugs.contains(&slug) {
                found_slugs.insert(slug.clone());
                themes.push(Theme::new(
                    slug,
                    format!("{}/wp-content/themes/", target.url),
                    "Passive Detection".to_string(),
                ));
            }
        }
    }
    
    Ok(themes)
}
