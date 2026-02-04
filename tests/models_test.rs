use wp_scan_rust::models::{WpVersion, Plugin, Theme, User, Vulnerability};

#[test]
fn test_wp_version_creation() {
    let version = WpVersion::new("5.0".to_string(), 90, "Test".to_string());
    assert_eq!(version.number, "5.0");
    assert_eq!(version.confidence, 90);
    assert_eq!(version.found_by, "Test");
    assert!(!version.is_vulnerable());
}

#[test]
fn test_wp_version_vulnerable() {
    let mut version = WpVersion::new("5.0".to_string(), 90, "Test".to_string());
    version.vulnerabilities.push(Vulnerability::new(
        "CVE-2020-12345".to_string(),
        "Test Vulnerability".to_string(),
    ));
    assert!(version.is_vulnerable());
}

#[test]
fn test_plugin_creation() {
    let plugin = Plugin::new(
        "test-plugin".to_string(),
        "/wp-content/plugins/test-plugin/".to_string(),
        "Test".to_string(),
    );
    assert_eq!(plugin.slug, "test-plugin");
    assert!(!plugin.is_vulnerable());
}

#[test]
fn test_theme_creation() {
    let theme = Theme::new(
        "test-theme".to_string(),
        "/wp-content/themes/test-theme/".to_string(),
        "Test".to_string(),
    );
    assert_eq!(theme.slug, "test-theme");
    assert!(!theme.is_vulnerable());
}

#[test]
fn test_user_creation() {
    let user = User::new(1, "admin".to_string(), "Test".to_string());
    assert_eq!(user.id, 1);
    assert_eq!(user.login, "admin");
}
