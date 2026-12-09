use std::path::PathBuf;

use wnn_win32::{clipboard_text, set_clipboard_paths};

#[test]
fn paths_survive_a_round_trip_through_the_clipboard() {
    set_clipboard_paths(&[PathBuf::from(r"C:\one\a.txt"), PathBuf::from(r"D:\two\b c")]);
    assert_eq!(clipboard_text(), "C:\\one\\a.txt\r\nD:\\two\\b c\r\n");
}
