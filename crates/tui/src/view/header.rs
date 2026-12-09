use wnn_session::{Session, CONTEXT_COUNT};
use wnn_text::decimal;

use crate::palette::Palette;
use crate::term::{Frame, Style};

pub fn render(frame: &mut Frame, session: &Session, palette: &Palette) {
    let active = session.active_index();
    let after_tabs = (0..CONTEXT_COUNT).fold(0, |column, index| {
        let tinted = Style::PLAIN.colored(palette.foreground(index));
        let style = if index == active {
            tinted.reversed()
        } else {
            tinted.dim()
        };
        let label = [" ", &decimal(index as u64 + 1), " "].concat();
        frame.put(column, 0, &label, style)
    });
    let path = [" ", &*session.context().cwd().to_string_lossy()].concat();
    let style = Style::PLAIN.colored(palette.foreground(active)).bold();
    frame.put(after_tabs, 0, &path, style);
}
