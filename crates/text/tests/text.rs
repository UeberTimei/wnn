use std::io::{Error, ErrorKind};

use wnn_text::{decimal, describe_io, pad_left, pad_right, push_zero_padded};

#[test]
fn decimal_prints_zero_and_large_values() {
    assert_eq!(decimal(0), "0");
    assert_eq!(decimal(1_907), "1907");
    assert_eq!(decimal(u64::MAX), "18446744073709551615");
}

#[test]
fn zero_padding_fills_to_width_without_truncating() {
    let mut text = String::new();
    push_zero_padded(&mut text, 7, 4);
    push_zero_padded(&mut text, 12345, 2);
    assert_eq!(text, "000712345");
}

#[test]
fn padding_counts_characters_not_bytes() {
    assert_eq!(pad_left("é", 3), "  é");
    assert_eq!(pad_right("é", 3), "é  ");
    assert_eq!(pad_left("long", 2), "long");
}

#[test]
fn io_errors_are_described_by_kind_then_os_code() {
    assert_eq!(describe_io(&ErrorKind::NotFound.into()), "not found");
    assert_eq!(describe_io(&Error::from_raw_os_error(32)), "os error 32");
    assert_eq!(describe_io(&Error::other("custom")), "i/o error");
}
