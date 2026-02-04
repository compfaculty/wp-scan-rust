use wp_scan_rust::http::HttpClient;

#[tokio::test]
async fn test_http_client_creation() {
    let client = HttpClient::new();
    assert!(client.is_ok());
}

#[tokio::test]
async fn test_http_client_default() {
    let _client = HttpClient::default();
    // Should not panic
    assert!(true);
}
