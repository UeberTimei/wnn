use std::fs;

use tempfile::tempdir;
use wnn_win32::{find_all, DIRECTORY};

#[test]
fn lists_names_sizes_and_attributes_without_dot_entries() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("file.txt"), b"12345").unwrap();
    fs::create_dir(dir.path().join("folder")).unwrap();
    let mut found = find_all(dir.path()).unwrap();
    found.sort_by(|a, b| a.name.cmp(&b.name));
    let names: Vec<_> = found.iter().map(|record| record.name.as_str()).collect();
    assert_eq!(names, ["file.txt", "folder"]);
    assert_eq!(found[0].size, 5);
    assert!(found[0].written > 0);
    assert!(found[1].attributes & DIRECTORY != 0);
}

#[test]
fn non_ascii_names_survive() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("файл.txt"), b"").unwrap();
    assert_eq!(find_all(dir.path()).unwrap()[0].name, "файл.txt");
}

#[test]
fn missing_directory_is_an_error() {
    let dir = tempdir().unwrap();
    assert!(find_all(&dir.path().join("nope")).is_err());
}
