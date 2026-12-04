use wnn_fileops::{create, OpError};

#[test]
fn creates_an_empty_file() {
    let root = tempfile::tempdir().unwrap();
    let made = create(root.path(), "notes.txt").unwrap();
    assert!(made.is_file());
}

#[test]
fn trailing_separator_creates_a_directory() {
    let root = tempfile::tempdir().unwrap();
    let made = create(root.path(), "folder/").unwrap();
    assert!(made.is_dir());
}

#[test]
fn nested_names_create_parents_and_return_the_top_level_entry() {
    let root = tempfile::tempdir().unwrap();
    let top = create(root.path(), "a/b/c.txt").unwrap();
    assert_eq!(top, root.path().join("a"));
    assert!(root.path().join("a/b/c.txt").is_file());
}

#[test]
fn existing_entries_are_not_overwritten() {
    let root = tempfile::tempdir().unwrap();
    create(root.path(), "x").unwrap();
    assert!(matches!(create(root.path(), "x"), Err(OpError::Exists(_))));
}

#[test]
fn parent_traversal_and_absolute_names_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    for bad in ["../x", "", "/abs"] {
        let result = create(root.path(), bad);
        assert!(matches!(result, Err(OpError::InvalidName(_))), "{bad:?}");
    }
}
