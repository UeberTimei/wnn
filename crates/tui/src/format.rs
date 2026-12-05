use std::iter::once;

use wnn_text::{char_width, decimal, display_width, push_zero_padded};
use wnn_win32::local_time;

const UNITS: [&str; 5] = ["B", "K", "M", "G", "T"];
const BITS_PER_UNIT: u32 = 10;

pub fn human_size(bytes: u64) -> String {
    let unit = (1..UNITS.len())
        .take_while(|&step| bytes >> (BITS_PER_UNIT * step as u32) > 0)
        .count();
    if unit == 0 {
        return [&decimal(bytes), "B"].concat();
    }
    let shift = BITS_PER_UNIT * unit as u32;
    let tenths = ((u128::from(bytes) * 10 + (1 << (shift - 1))) >> shift) as u64;
    [
        &decimal(tenths / 10),
        ".",
        &decimal(tenths % 10),
        UNITS[unit],
    ]
    .concat()
}

pub fn format_time(ticks: u64) -> String {
    local_time(ticks).map_or_else(
        || "-".to_string(),
        |t| {
            let mut text = String::with_capacity(16);
            let fields = [
                (t.year, 4, '-'),
                (t.month, 2, '-'),
                (t.day, 2, ' '),
                (t.hour, 2, ':'),
                (t.minute, 2, '\0'),
            ];
            for (value, width, separator) in fields {
                push_zero_padded(&mut text, u64::from(value), width);
                text.push(separator);
            }
            text.pop();
            text
        },
    )
}

/// Shortens `text` to at most `width` columns, ending in an ellipsis when cut.
pub fn fit(text: &str, width: usize) -> String {
    if display_width(text) <= width {
        return text.to_string();
    }
    let room = width.saturating_sub(1);
    let mut used = 0;
    let kept: String = text
        .chars()
        .take_while(|&symbol| {
            used += char_width(symbol);
            used <= room
        })
        .chain(once('…'))
        .collect();
    if width == 0 {
        String::new()
    } else {
        kept
    }
}
