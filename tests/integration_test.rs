use wp_scan_rust::scanner::Target;
use wp_scan_rust::error::Result;

#[tokio::test]
async fn test_target_creation() {
    let target = Target::new("https://example.com".to_string());
    assert!(target.is_ok());
}

#[tokio::test]
async fn test_target_url_parsing() {
    let target = Target::new("example.com".to_string()).unwrap();
    assert_eq!(target.url.scheme(), "http");
}

#[tokio::test]
async fn test_target_url_join() {
    let target = Target::new("https://example.com".to_string()).unwrap();
    let joined = target.url("wp-admin/");
    assert!(joined.to_string().contains("wp-admin"));
}
