use std::fs;

use wnn_fileops::duplicate;

#[test]
fn duplicates_a_file_next_to_the_original() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a.txt"), "data").unwrap();

    let copy = duplicate(&root.path().join("a.txt")).unwrap();

    assert_eq!(copy, root.path().join("a (1).txt"));
    assert_eq!(fs::read_to_string(copy).unwrap(), "data");
    assert!(root.path().join("a.txt").exists());
}

#[test]
fn duplicates_directories_recursively() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("d/inner")).unwrap();
    fs::write(root.path().join("d/inner/f"), "x").unwrap();

    duplicate(&root.path().join("d")).unwrap();

    assert!(root.path().join("d (1)/inner/f").is_file());
}

#[test]
fn repeated_duplicates_keep_counting() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a"), "1").unwrap();

    duplicate(&root.path().join("a")).unwrap();
    let second = duplicate(&root.path().join("a")).unwrap();

    assert_eq!(second, root.path().join("a (2)"));
}
