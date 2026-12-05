use wnn_text::push_decimal;

use super::frame::{Frame, CONTINUATION};
use super::style::Style;

const RESET: &str = "\x1b[0m";

pub fn encode(frame: &Frame) -> String {
    let mut out = String::with_capacity(frame.width() * frame.height() * 2);
    for (row, cells) in frame.rows().enumerate() {
        move_to_row(&mut out, row);
        let mut current = Style::PLAIN;
        for cell in cells.iter().filter(|cell| cell.symbol != CONTINUATION) {
            if cell.style != current {
                out.push_str(&cell.style.escape());
                current = cell.style;
            }
            out.push(cell.symbol);
        }
    }
    out.push_str(RESET);
    match frame.cursor() {
        Some((column, row)) => {
            out.push_str("\x1b[");
            push_decimal(&mut out, row as u64 + 1);
            out.push(';');
            push_decimal(&mut out, column as u64 + 1);
            out.push_str("H\x1b[?25h");
        }
        None => out.push_str("\x1b[?25l"),
    }
    out
}

fn move_to_row(out: &mut String, row: usize) {
    out.push_str("\x1b[");
    push_decimal(out, row as u64 + 1);
    out.push_str(";1H");
    out.push_str(RESET);
}
