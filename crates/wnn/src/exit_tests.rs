use std::fs;
use std::path::PathBuf;

use wnn_session::Exit;

use crate::exit::record;

#[test]
fn quit_and_cd_writes_the_directory() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("cd.txt");
    record(Some(&file), &Exit::ChangeDir(PathBuf::from("C:\\work"))).unwrap();
    assert_eq!(fs::read_to_string(file).unwrap(), "C:\\work");
}

#[test]
fn plain_quit_leaves_the_file_alone() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("cd.txt");
    record(Some(&file), &Exit::Plain).unwrap();
    assert!(!file.exists());
}

#[test]
fn without_a_file_nothing_is_written() {
    assert!(record(None, &Exit::ChangeDir(PathBuf::from("x"))).is_ok());
}
