use wnn_text::{char_width, display_width, pad_left, pad_right};

#[test]
fn ascii_and_latin_take_one_column() {
    assert_eq!(char_width('a'), 1);
    assert_eq!(char_width('é'), 1);
    assert_eq!(display_width("hello"), 5);
}

#[test]
fn east_asian_characters_take_two_columns() {
    assert_eq!(char_width('日'), 2);
    assert_eq!(char_width('한'), 2);
    assert_eq!(char_width('ア'), 2);
    assert_eq!(display_width("日本語"), 6);
}

#[test]
fn combining_marks_and_controls_take_no_columns() {
    assert_eq!(char_width('\u{0301}'), 0);
    assert_eq!(char_width('\u{200B}'), 0);
    assert_eq!(char_width('\n'), 0);
    assert_eq!(display_width("e\u{0301}"), 1);
}

#[test]
fn padding_counts_columns_not_characters() {
    assert_eq!(pad_right("日本", 6), "日本  ");
    assert_eq!(pad_left("日", 4), "  日");
}
