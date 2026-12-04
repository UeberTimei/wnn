use std::fs;

use wnn_fileops::{copy_into, OpError};

#[test]
fn copies_a_file_into_another_directory() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("dest")).unwrap();
    fs::write(root.path().join("a.txt"), "data").unwrap();

    let copied = copy_into(&root.path().join("a.txt"), &root.path().join("dest")).unwrap();

    assert_eq!(fs::read_to_string(copied).unwrap(), "data");
    assert!(root.path().join("a.txt").exists());
}

#[test]
fn copies_directories_recursively() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("src/inner")).unwrap();
    fs::create_dir(root.path().join("dest")).unwrap();
    fs::write(root.path().join("src/inner/f"), "x").unwrap();

    copy_into(&root.path().join("src"), &root.path().join("dest")).unwrap();

    assert!(root.path().join("dest/src/inner/f").is_file());
}

#[test]
fn name_clashes_get_a_numbered_suffix() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a.txt"), "1").unwrap();

    let copied = copy_into(&root.path().join("a.txt"), root.path()).unwrap();

    assert_eq!(copied, root.path().join("a (1).txt"));
}

#[test]
fn refuses_to_copy_a_directory_into_itself() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("a/b")).unwrap();

    let result = copy_into(&root.path().join("a"), &root.path().join("a/b"));

    assert!(matches!(result, Err(OpError::IntoItself(_))));
}
