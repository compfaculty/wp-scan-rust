use crate::error::Result;
use crate::models::User;
use crate::scanner::target::Target;
use regex::Regex;

pub async fn enumerate_users(target: &Target, user_ids: &[u32]) -> Result<Vec<User>> {
    let mut users = Vec::new();
    
    // Try author enumeration via author pages
    for &user_id in user_ids {
        let author_url = target.url(&format!("?author={}", user_id));
        let response = target.http_client.fetch(&author_url.to_string()).await?;
        
        // Check if redirected to author archive
        if response.is_redirect() {
            if let Some(location) = response.header("location") {
                if let Ok(location_str) = location.to_str() {
                    // Extract username from URL
                    if let Some(username) = extract_username_from_url(location_str) {
                        users.push(User::new(
                            user_id,
                            username,
                            "Author ID Brute Forcing".to_string(),
                        ));
                    }
                }
            }
        }
    }
    
    Ok(users)
}

fn extract_username_from_url(url: &str) -> Option<String> {
    // Extract username from URLs like /author/username/
    let re = Regex::new(r"/author/([^/]+)/?").ok()?;
    re.captures(url)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
}
