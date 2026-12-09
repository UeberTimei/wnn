use crate::launch::start_directory;

#[test]
fn missing_start_directory_is_created_with_parents() {
    let root = tempfile::tempdir().unwrap();
    let requested = root.path().join("a").join("b");
    let start = start_directory(Some(&requested)).unwrap();
    assert!(requested.is_dir());
    assert!(start.ends_with("b"));
}
