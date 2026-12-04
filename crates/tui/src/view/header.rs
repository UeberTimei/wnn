use ratatui::layout::Rect;
use ratatui::style::Stylize;
use ratatui::text::{Line, Span};
use ratatui::Frame;
use wnn_session::{Session, CONTEXT_COUNT};

pub fn render(frame: &mut Frame, area: Rect, session: &Session) {
    let tabs = (0..CONTEXT_COUNT).map(|index| tab(index, index == session.active_index()));
    let path = Span::raw(format!(" {}", session.context().cwd().display())).bold();
    frame.render_widget(Line::from_iter(tabs.chain([path])), area);
}

fn tab(index: usize, active: bool) -> Span<'static> {
    let label = Span::raw(format!(" {} ", index + 1));
    if active {
        label.reversed()
    } else {
        label.dim()
    }
}
