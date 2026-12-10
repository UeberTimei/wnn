use std::fs;

use wnn_fileops::{copy_as, move_as, OpError};

#[test]
fn copy_as_keeps_the_source_and_names_the_copy() {
    let root = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a"), "x").unwrap();

    let copy = copy_as(&root.path().join("a"), other.path(), "b").unwrap();

    assert_eq!(copy, other.path().join("b"));
    assert!(copy.is_file() && root.path().join("a").is_file());
}

#[test]
fn move_as_relocates_under_the_new_name() {
    let root = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a"), "x").unwrap();

    let moved = move_as(&root.path().join("a"), other.path(), "b").unwrap();

    assert!(moved.is_file() && !root.path().join("a").exists());
}

#[test]
fn copy_as_refuses_an_existing_name() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a"), "").unwrap();
    fs::write(root.path().join("b"), "").unwrap();

    let result = copy_as(&root.path().join("a"), root.path(), "b");

    assert!(matches!(result, Err(OpError::Exists(_))));
}
