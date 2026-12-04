use std::fs;

use tempfile::tempdir;
use wnn_win32::{
    attributes, copy_file, create_dir_all, create_new_file, exists, full_path, is_file, move_path,
    remove_dir, remove_file, write_file, DIRECTORY,
};

#[test]
fn write_file_creates_then_replaces_contents() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("note.txt");
    write_file(&file, b"first version").unwrap();
    write_file(&file, b"second").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "second");
}

#[test]
fn create_new_file_refuses_to_overwrite() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("once");
    create_new_file(&file).unwrap();
    assert!(create_new_file(&file).is_err());
}

#[test]
fn files_and_directories_are_told_apart() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("a.txt");
    write_file(&file, b"").unwrap();
    assert!(is_file(&file));
    assert!(!is_file(dir.path()));
    assert!(attributes(dir.path()).unwrap() & DIRECTORY != 0);
    assert!(!exists(&dir.path().join("missing")));
}

#[test]
fn nested_directories_are_created_in_one_call() {
    let dir = tempdir().unwrap();
    let nested = dir.path().join("a").join("b").join("c");
    create_dir_all(&nested).unwrap();
    assert!(exists(&nested));
    remove_dir(&nested).unwrap();
    assert!(!exists(&nested));
}

#[test]
fn copy_keeps_the_source_and_move_replaces_an_existing_target() {
    let dir = tempdir().unwrap();
    let (source, copy, moved) = (
        dir.path().join("s"),
        dir.path().join("c"),
        dir.path().join("m"),
    );
    write_file(&source, b"data").unwrap();
    copy_file(&source, &copy).unwrap();
    write_file(&moved, b"old").unwrap();
    move_path(&copy, &moved).unwrap();
    assert_eq!(fs::read_to_string(&moved).unwrap(), "data");
    assert!(exists(&source) && !exists(&copy));
    remove_file(&source).unwrap();
    assert!(!exists(&source));
}

#[test]
fn full_path_makes_relative_names_absolute() {
    let resolved = full_path(std::path::Path::new("some\\relative")).unwrap();
    assert!(resolved.is_absolute());
    assert!(resolved.ends_with("some\\relative"));
}
