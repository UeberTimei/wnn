use std::fs;

use wnn_entries::{read_dir, Kind};

#[test]
fn lists_files_and_directories_with_metadata() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a.txt"), "hello").unwrap();
    fs::create_dir(root.path().join("sub")).unwrap();

    let mut entries = read_dir(root.path()).unwrap();
    entries.sort_by(|a, b| a.name.cmp(&b.name));

    assert_eq!(entries.len(), 2);
    assert_eq!(
        (entries[0].name.as_str(), entries[0].kind),
        ("a.txt", Kind::File)
    );
    assert_eq!(entries[0].size, 5);
    assert_eq!(entries[1].kind, Kind::Dir);
}

#[test]
fn dot_files_are_flagged_hidden() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join(".env"), "").unwrap();
    let entries = read_dir(root.path()).unwrap();
    assert!(entries[0].hidden);
}

#[test]
fn missing_directory_is_an_error() {
    let root = tempfile::tempdir().unwrap();
    assert!(read_dir(&root.path().join("nope")).is_err());
}
