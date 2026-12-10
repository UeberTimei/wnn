use std::fs;

use wnn_entries::{read_paths, Kind};

#[test]
fn lists_the_named_paths_and_skips_missing_ones() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("a.txt");
    fs::write(&file, "hello").unwrap();
    let dir = root.path().join("sub");
    fs::create_dir(&dir).unwrap();
    let missing = root.path().join("gone");

    let text = [file.to_str(), missing.to_str(), dir.to_str()]
        .map(Option::unwrap)
        .join("\n");
    let entries = read_paths(&text);

    assert_eq!(entries.len(), 2);
    assert_eq!(
        (entries[0].path.as_path(), entries[0].size),
        (file.as_path(), 5)
    );
    assert_eq!(entries[1].kind, Kind::Dir);
}
