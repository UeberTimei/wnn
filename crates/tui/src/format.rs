use std::iter::once;
use std::time::SystemTime;

use chrono::{DateTime, Local};

const UNITS: [&str; 5] = ["B", "K", "M", "G", "T"];

pub fn human_size(bytes: u64) -> String {
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes}B")
    } else {
        format!("{value:.1}{}", UNITS[unit])
    }
}

pub fn format_time(time: Option<SystemTime>) -> String {
    time.map(|time| DateTime::<Local>::from(time).format("%Y-%m-%d %H:%M"))
        .map_or_else(|| "-".to_string(), |formatted| formatted.to_string())
}

/// Shortens `text` to at most `width` characters, ending in an ellipsis when cut.
pub fn fit(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_string();
    }
    text.chars()
        .take(width.saturating_sub(1))
        .chain(once('…'))
        .take(width)
        .collect()
}
