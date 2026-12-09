use std::fs;

use wnn_fileops::trash;

#[test]
fn moves_a_file_out_of_its_directory() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("recycled.txt");
    fs::write(&file, "").unwrap();
    trash(&file).unwrap();
    assert!(!file.exists());
}

#[test]
fn moves_a_directory_tree_out_of_its_parent() {
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().join("tree");
    fs::create_dir_all(directory.join("inner")).unwrap();
    fs::write(directory.join("inner").join("leaf"), "").unwrap();
    trash(&directory).unwrap();
    assert!(!directory.exists());
}
