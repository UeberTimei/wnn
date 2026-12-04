use std::fs;

use wnn_entries::{dir_size, fill_dir_sizes, read_dir};

#[test]
fn dir_size_sums_nested_files() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("a/b")).unwrap();
    fs::write(root.path().join("a/one"), [0u8; 10]).unwrap();
    fs::write(root.path().join("a/b/two"), [0u8; 32]).unwrap();
    assert_eq!(dir_size(root.path()), 42);
}

#[test]
fn fill_dir_sizes_updates_only_directories() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("d")).unwrap();
    fs::write(root.path().join("d/x"), [0u8; 7]).unwrap();
    fs::write(root.path().join("f"), [0u8; 3]).unwrap();

    let mut entries = read_dir(root.path()).unwrap();
    fill_dir_sizes(&mut entries);

    let size_of = |name: &str| entries.iter().find(|e| e.name == name).unwrap().size;
    assert_eq!((size_of("d"), size_of("f")), (7, 3));
}
