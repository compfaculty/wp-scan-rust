use crate::error::Result;
use crate::scanner::target::Target;
use std::collections::HashSet;

/// Generic passive finder helper that extracts slugs from content using a regex pattern
pub fn extract_slugs_from_content(content: &str, pattern: &regex::Regex) -> HashSet<String> {
    let mut found_slugs = HashSet::new();
    
    for captures in pattern.captures_iter(content) {
        if let Some(slug_match) = captures.get(1) {
            let slug = slug_match.as_str().to_string();
            found_slugs.insert(slug);
        }
    }
    
    found_slugs
}

/// Generic aggressive finder helper that checks a list of paths for a slug
/// Returns (slug, url) pairs for found items
pub async fn check_paths_for_slug(
    target: &Target,
    slug: &str,
    paths: &[String],
) -> Result<Option<(String, String)>> {
    for path in paths {
        let url = target.url(path);
        let response = target.http_client.fetch_head(&url.to_string()).await?;
        
        if response.is_success() || response.status == 403 {
            return Ok(Some((slug.to_string(), url.to_string())));
        }
    }
    
    Ok(None)
}
