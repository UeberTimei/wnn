use std::fs;

use wnn_fileops::remove;

#[test]
fn removes_files() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a"), "").unwrap();
    remove(&root.path().join("a")).unwrap();
    assert!(!root.path().join("a").exists());
}

#[test]
fn removes_directory_trees() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("d/e")).unwrap();
    fs::write(root.path().join("d/e/f"), "").unwrap();
    remove(&root.path().join("d")).unwrap();
    assert!(!root.path().join("d").exists());
}

#[test]
fn removes_readonly_files() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("locked");
    fs::write(&file, "").unwrap();
    let mut permissions = fs::metadata(&file).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&file, permissions).unwrap();
    remove(&file).unwrap();
    assert!(!file.exists());
}

#[test]
fn missing_path_is_an_error() {
    let root = tempfile::tempdir().unwrap();
    assert!(remove(&root.path().join("ghost")).is_err());
}
