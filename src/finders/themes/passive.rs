use crate::error::Result;
use crate::finders::base::extract_slugs_from_content;
use crate::finders::regex_patterns::THEME_PATH_PATTERN;
use crate::models::Theme;
use crate::scanner::target::Target;

pub async fn find_passive(target: &Target) -> Result<Vec<Theme>> {
    // Fetch homepage
    let response = target.http_client.fetch(&target.url.to_string()).await?;
    
    // Extract theme slugs from content
    let found_slugs = extract_slugs_from_content(&response.body, &THEME_PATH_PATTERN);
    
    // Convert to Theme models
    let themes: Vec<Theme> = found_slugs
        .into_iter()
        .map(|slug| {
            Theme::new(
                slug,
                format!("{}/wp-content/themes/", target.url),
                "Passive Detection".to_string(),
            )
        })
        .collect();
    
    Ok(themes)
}
