use wnn_text::push_decimal;

use super::frame::{Frame, CONTINUATION};
use super::style::Style;

const RESET: &str = "\x1b[0m";

/// Encodes only the rows that differ from `previous`, which must still be on screen.
pub fn encode(frame: &Frame, previous: Option<&Frame>) -> String {
    let mut out = String::with_capacity(frame.width() * frame.height() * 2);
    let mut painted = previous.filter(|old| old.same_size(frame)).map(Frame::rows);
    for (row, cells) in frame.rows().enumerate() {
        if painted.as_mut().and_then(Iterator::next) == Some(cells) {
            continue;
        }
        move_to_row(&mut out, row);
        let mut current = Style::PLAIN;
        for cell in cells.iter().filter(|cell| cell.symbol != CONTINUATION) {
            if cell.style != current {
                cell.style.push_escape(&mut out);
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
