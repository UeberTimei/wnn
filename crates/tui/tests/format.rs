use wnn_tui::{fit, human_size};

#[test]
fn bytes_stay_exact_below_one_kibibyte() {
    assert_eq!(human_size(0), "0B");
    assert_eq!(human_size(1023), "1023B");
}

#[test]
fn larger_sizes_use_one_decimal_and_a_unit() {
    assert_eq!(human_size(1024), "1.0K");
    assert_eq!(human_size(1536), "1.5K");
    assert_eq!(human_size(5 * 1024 * 1024), "5.0M");
}

#[test]
fn huge_sizes_cap_at_terabytes() {
    assert_eq!(human_size(2048 * 1024 * 1024 * 1024 * 1024), "2048.0T");
}

#[test]
fn short_text_is_left_untouched() {
    assert_eq!(fit("abc", 3), "abc");
    assert_eq!(fit("abc", 10), "abc");
}

#[test]
fn long_text_is_cut_with_an_ellipsis_within_the_width() {
    assert_eq!(fit("abcdefgh", 5), "abcd…");
    assert_eq!(fit("abcdefgh", 1), "…");
    assert_eq!(fit("abcdefgh", 0), "");
}

#[test]
fn width_counts_characters_not_bytes() {
    assert_eq!(fit("привет мир", 6), "приве…");
}

#[test]
fn fit_counts_wide_characters_as_two_columns() {
    assert_eq!(fit("日本語日本語", 5), "日本…");
    assert_eq!(fit("日本", 4), "日本");
}
