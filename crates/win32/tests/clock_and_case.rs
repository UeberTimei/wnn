use wnn_win32::{local_time, lower_utf16};

fn lower(text: &str) -> String {
    let wide: Vec<u16> = text.encode_utf16().collect();
    String::from_utf16_lossy(&lower_utf16(&wide))
}

#[test]
fn unknown_time_has_no_local_form() {
    assert!(local_time(0).is_none());
}

#[test]
fn a_known_instant_lands_in_the_right_year() {
    const TICKS_2020_01_01: u64 = 132_223_104_000_000_000;
    let time = local_time(TICKS_2020_01_01).unwrap();
    assert!((2019..=2020).contains(&time.year));
}

#[test]
fn lowercasing_covers_latin_and_cyrillic() {
    assert_eq!(lower("MiXeD"), "mixed");
    assert_eq!(lower("ПРИВЕТ"), "привет");
}
