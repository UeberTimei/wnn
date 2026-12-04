use std::fs;

use wnn_fileops::{move_into, OpError};

#[test]
fn moves_a_file_and_removes_the_original() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("dest")).unwrap();
    fs::write(root.path().join("a.txt"), "data").unwrap();

    let moved = move_into(&root.path().join("a.txt"), &root.path().join("dest")).unwrap();

    assert_eq!(fs::read_to_string(moved).unwrap(), "data");
    assert!(!root.path().join("a.txt").exists());
}

#[test]
fn moving_into_the_same_directory_is_a_no_op() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a.txt"), "data").unwrap();

    let moved = move_into(&root.path().join("a.txt"), root.path()).unwrap();

    assert_eq!(moved, root.path().join("a.txt"));
    assert!(moved.exists());
}

#[test]
fn refuses_to_move_a_directory_into_itself() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("a/b")).unwrap();

    let result = move_into(&root.path().join("a"), &root.path().join("a/b"));

    assert!(matches!(result, Err(OpError::IntoItself(_))));
}
