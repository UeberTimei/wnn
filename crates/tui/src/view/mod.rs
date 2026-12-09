mod footer;
mod header;
mod help;
mod list;
#[cfg(test)]
mod list_tests;
mod preview;

use wnn_session::{Mode, Session};

use crate::palette::Palette;
use crate::term::Frame;

const CHROME_ROWS: usize = 2;

pub fn list_height(total_rows: usize) -> usize {
    total_rows.saturating_sub(CHROME_ROWS)
}

pub fn render(frame: &mut Frame, session: &Session, palette: &Palette) {
    let last_row = frame.height().saturating_sub(1);
    header::render(frame, session, palette);
    list::render(frame, list_height(frame.height()), session);
    footer::render(frame, last_row, session);
    if session.mode() == Mode::Preview {
        preview::render(frame, list_height(frame.height()), session);
    }
    if session.mode() == Mode::Help {
        help::render(frame);
    }
}
