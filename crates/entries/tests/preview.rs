use std::fs;

use wnn_entries::read_dir;

#[test]
fn previews_text_directories_and_binaries() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a.txt"), "one\r\ntwo\nthree").unwrap();
    fs::write(root.path().join("b.bin"), [1u8, 0, 2]).unwrap();
    fs::create_dir(root.path().join("sub")).unwrap();
    fs::write(root.path().join("sub").join("inner.txt"), "x").unwrap();
    let entries = read_dir(root.path()).unwrap();
    let find = |name: &str| entries.iter().find(|entry| entry.name == name).unwrap();
    assert_eq!(find("a.txt").preview(2), ["one", "two"]);
    assert_eq!(find("b.bin").preview(5), ["(binary file)"]);
    assert_eq!(find("sub").preview(5), ["inner.txt "]);
}
