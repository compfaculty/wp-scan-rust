#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Response {
    pub status: u16,
    pub headers: reqwest::header::HeaderMap,
    pub body: String,
    pub url: url::Url,
    pub elapsed: std::time::Duration,
}

impl Response {
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }
    
    pub fn is_redirect(&self) -> bool {
        (300..400).contains(&self.status)
    }
    
    #[allow(dead_code)]
    pub fn is_client_error(&self) -> bool {
        (400..500).contains(&self.status)
    }
    
    #[allow(dead_code)]
    pub fn is_server_error(&self) -> bool {
        (500..600).contains(&self.status)
    }
    
    pub fn header(&self, name: &str) -> Option<&reqwest::header::HeaderValue> {
        self.headers.get(name)
    }
    
    #[allow(dead_code)]
    pub fn content_type(&self) -> Option<&str> {
        self.headers
            .get("content-type")
            .and_then(|v| v.to_str().ok())
    }
}
