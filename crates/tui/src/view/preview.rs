use wnn_session::Session;

use crate::term::{Frame, Style};

const FIRST_ROW: usize = 1;

pub fn render(frame: &mut Frame, rows: usize, session: &Session) {
    let left = frame.width() / 2;
    frame.clear(left, FIRST_ROW, frame.width() - left, rows);
    let Some(entry) = session.context().current() else {
        return;
    };
    frame.put(left, FIRST_ROW - 1, "│", Style::PLAIN);
    entry
        .preview(rows)
        .iter()
        .enumerate()
        .for_each(|(index, line)| {
            frame.put(left + 1, FIRST_ROW + index, line, Style::PLAIN);
        });
}
