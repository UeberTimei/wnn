use std::fs;
use std::path::PathBuf;

use wnn_session::Exit;

use crate::exit::record;

#[test]
fn quit_and_cd_writes_the_directory() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("cd.txt");
    record(
        Some(&file),
        None,
        &Exit::ChangeDir(PathBuf::from("C:\\work")),
    )
    .unwrap();
    assert_eq!(fs::read_to_string(file).unwrap(), "C:\\work");
}

#[test]
fn plain_quit_leaves_the_files_alone() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("cd.txt");
    record(Some(&file), Some(&file), &Exit::Plain).unwrap();
    assert!(!file.exists());
}

#[test]
fn without_a_file_nothing_is_written() {
    assert!(record(None, None, &Exit::ChangeDir(PathBuf::from("x"))).is_ok());
}

#[test]
fn a_pick_writes_one_path_per_line() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("pick.txt");
    let picked = Exit::Pick(vec![PathBuf::from("C:\\a.txt"), PathBuf::from("C:\\b.txt")]);
    record(None, Some(&file), &picked).unwrap();
    assert_eq!(fs::read_to_string(file).unwrap(), "C:\\a.txt\nC:\\b.txt\n");
}

#[test]
fn a_pick_without_a_target_is_dropped() {
    assert!(record(None, None, &Exit::Pick(vec![PathBuf::from("x")])).is_ok());
}
