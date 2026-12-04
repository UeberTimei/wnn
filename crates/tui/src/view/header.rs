use wnn_session::{Session, CONTEXT_COUNT};
use wnn_text::decimal;

use crate::term::{Frame, Style};

pub fn render(frame: &mut Frame, session: &Session) {
    let after_tabs = (0..CONTEXT_COUNT).fold(0, |column, index| {
        let style = if index == session.active_index() {
            Style::PLAIN.reversed()
        } else {
            Style::PLAIN.dim()
        };
        let label = [" ", &decimal(index as u64 + 1), " "].concat();
        frame.put(column, 0, &label, style)
    });
    let path = [" ", &*session.context().cwd().to_string_lossy()].concat();
    frame.put(after_tabs, 0, &path, Style::PLAIN.bold());
}
