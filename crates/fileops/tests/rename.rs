use std::fs;

use wnn_fileops::{rename, OpError};

#[test]
fn renames_in_place() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("old"), "x").unwrap();

    let renamed = rename(&root.path().join("old"), "new").unwrap();

    assert_eq!(renamed, root.path().join("new"));
    assert!(renamed.is_file() && !root.path().join("old").exists());
}

#[test]
fn refuses_to_overwrite_an_existing_entry() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a"), "").unwrap();
    fs::write(root.path().join("b"), "").unwrap();

    let result = rename(&root.path().join("a"), "b");

    assert!(matches!(result, Err(OpError::Exists(_))));
}

#[test]
fn rejects_names_with_separators() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a"), "").unwrap();

    for bad in ["x/y", "x\\y", "..", " ", ""] {
        let result = rename(&root.path().join("a"), bad);
        assert!(matches!(result, Err(OpError::InvalidName(_))), "{bad:?}");
    }
}

#[test]
fn allows_changing_only_the_letter_case() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("file"), "").unwrap();
    assert!(rename(&root.path().join("file"), "FILE").is_ok());
}
