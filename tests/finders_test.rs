use wp_scan_rust::{config::Config, finders::wp_version, Target};

#[tokio::test]
async fn test_wp_version_finder_structure() {
    let config = Config::default();
    let target = Target::new("https://example.com".to_string(), &config).unwrap();
    // Just test that the function exists and can be called
    let result = wp_version::detect_wp_version(
        &target,
        wp_scan_rust::config::DetectionMode::Mixed,
    ).await;
    // Result may be Ok(None) if example.com is not WordPress, which is fine
    assert!(result.is_ok());
}
