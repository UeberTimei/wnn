use super::style::Style;

fn escape(style: Style) -> String {
    let mut text = String::new();
    style.push_escape(&mut text);
    text
}

#[test]
fn plain_style_only_resets() {
    assert_eq!(escape(Style::PLAIN), "\x1b[0m");
}

#[test]
fn attributes_are_combined_in_order() {
    assert_eq!(escape(Style::PLAIN.bold().reversed()), "\x1b[0;1;7m");
}

#[test]
fn colors_stay_within_the_eight_basic_ones() {
    let codes = [Style::PLAIN.blue(), Style::PLAIN.yellow()].map(escape);
    assert_eq!(codes, ["\x1b[0;34m", "\x1b[0;33m"]);
}
