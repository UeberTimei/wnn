use std::iter::repeat_n;

use crate::width::display_width;

pub fn pad_left(text: &str, width: usize) -> String {
    repeat_n(' ', fill(text, width))
        .chain(text.chars())
        .collect()
}

pub fn pad_right(text: &str, width: usize) -> String {
    text.chars()
        .chain(repeat_n(' ', fill(text, width)))
        .collect()
}

fn fill(text: &str, width: usize) -> usize {
    width.saturating_sub(display_width(text))
}
