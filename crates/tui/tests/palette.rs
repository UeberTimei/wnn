use wnn_tui::Palette;

fn colors(spec: &str) -> Vec<u8> {
    let palette = Palette::parse(spec);
    (0..4).map(|context| palette.foreground(context)).collect()
}

#[test]
fn each_digit_colors_one_context() {
    assert_eq!(colors("1234"), [31, 32, 33, 34]);
}

#[test]
fn missing_digits_default_to_blue() {
    assert_eq!(colors(""), [34, 34, 34, 34]);
    assert_eq!(colors("62"), [36, 32, 34, 34]);
}

#[test]
fn out_of_range_symbols_default_to_blue() {
    assert_eq!(colors("9x7a"), [34, 34, 37, 34]);
}
