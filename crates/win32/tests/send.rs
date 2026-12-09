use std::fs;

use wnn_win32::send_to_existing;

#[test]
fn sends_only_to_files_that_exist() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("pipe");
    assert!(send_to_existing(&target, b"x").is_err());
    fs::write(&target, "").unwrap();
    send_to_existing(&target, b"hello").unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "hello");
    assert!(!root.path().join("other").exists());
}
