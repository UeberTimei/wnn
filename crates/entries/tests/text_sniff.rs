use std::fs;

use wnn_entries::looks_like_text;

#[test]
fn text_has_no_nul_bytes() {
    let root = tempfile::tempdir().unwrap();
    let text = root.path().join("a.txt");
    let binary = root.path().join("b.bin");
    fs::write(&text, "hello\nworld").unwrap();
    fs::write(&binary, [1u8, 0, 2]).unwrap();
    assert!(looks_like_text(&text));
    assert!(!looks_like_text(&binary));
    assert!(!looks_like_text(&root.path().join("missing")));
}
