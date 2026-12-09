use wnn_session::Session;

use crate::term::{Frame, Style};

const FIRST_ROW: usize = 1;

pub fn render(frame: &mut Frame, rows: usize, session: &Session) {
    let left = frame.width() / 2;
    let width = frame.width() - left;
    frame.clear(left, FIRST_ROW, width, rows);
    let Some(entry) = session.context().current() else {
        return;
    };
    frame.put(left, FIRST_ROW - 1, "│", Style::PLAIN);
    entry
        .preview(rows)
        .iter()
        .enumerate()
        .for_each(|(index, line)| {
            let visible: String = line.chars().take(width.saturating_sub(2)).collect();
            frame.put(left + 1, FIRST_ROW + index, &visible, Style::PLAIN);
        });
}
