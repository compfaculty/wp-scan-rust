use wp_scan_rust::{config::Config, Target};

#[tokio::test]
async fn test_target_creation() {
    let config = Config::default();
    let target = Target::new("https://example.com".to_string(), &config);
    assert!(target.is_ok());
}

#[tokio::test]
async fn test_target_url_parsing() {
    let config = Config::default();
    let target = Target::new("example.com".to_string(), &config).unwrap();
    assert_eq!(target.url.scheme(), "http");
}

#[tokio::test]
async fn test_target_url_join() {
    let config = Config::default();
    let target = Target::new("https://example.com".to_string(), &config).unwrap();
    let joined = target.url("wp-admin/");
    assert!(joined.to_string().contains("wp-admin"));
}
