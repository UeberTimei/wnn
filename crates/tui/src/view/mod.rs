mod footer;
mod header;
mod help;
mod list;

use ratatui::layout::{Constraint, Layout};
use ratatui::Frame;
use wnn_session::{Mode, Session};

const CHROME_ROWS: u16 = 2;

pub fn list_height(total_rows: u16) -> usize {
    usize::from(total_rows.saturating_sub(CHROME_ROWS))
}

pub fn render(frame: &mut Frame, session: &Session) {
    let area = frame.area();
    let [head, body, foot] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(area);
    header::render(frame, head, session);
    list::render(frame, body, session);
    footer::render(frame, foot, session);
    if session.mode() == Mode::Help {
        help::render(frame, area);
    }
}
