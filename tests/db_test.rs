use wp_scan_rust::db::{db_directory, ensure_db_directory};

#[test]
fn test_db_directory() {
    let db_dir = db_directory();
    assert!(db_dir.is_ok());
    let path = db_dir.unwrap();
    assert!(path.to_string_lossy().contains(".wpscan"));
}

#[test]
fn test_ensure_db_directory() {
    let db_dir = ensure_db_directory();
    assert!(db_dir.is_ok());
    let path = db_dir.unwrap();
    assert!(path.exists() || path.parent().unwrap().exists());
}
