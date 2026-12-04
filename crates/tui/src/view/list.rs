use std::path::MAIN_SEPARATOR;

use ratatui::layout::Rect;
use ratatui::style::{Style, Stylize};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use wnn_entries::Entry;
use wnn_session::{Context, Session};

use crate::format::{fit, format_time, human_size};

pub fn render(frame: &mut Frame, area: Rect, session: &Session) {
    let context = session.context();
    if context.entries().is_empty() {
        frame.render_widget(empty_notice(context), area);
        return;
    }
    let rows: Vec<Line> = context
        .entries()
        .iter()
        .enumerate()
        .skip(context.offset())
        .take(usize::from(area.height))
        .map(|(index, entry)| row(session, entry, index == context.cursor(), area.width))
        .collect();
    frame.render_widget(Paragraph::new(rows), area);
}

fn empty_notice(context: &Context) -> Line<'static> {
    let message = if context.filter().is_empty() {
        "  (empty)"
    } else {
        "  (no matches)"
    };
    Line::raw(message).dim()
}

fn row(session: &Session, entry: &Entry, is_cursor: bool, width: u16) -> Line<'static> {
    let context = session.context();
    let marker = if session.selection().contains(&entry.path) {
        '+'
    } else {
        ' '
    };
    let detail = if context.detail() || context.usage() {
        detail_text(entry, context.usage())
    } else {
        String::new()
    };
    let name_width = usize::from(width).saturating_sub(2 + detail.chars().count());
    let name = fit(&display_name(entry), name_width);
    Line::styled(
        format!("{marker} {name:<name_width$}{detail}"),
        row_style(entry, is_cursor),
    )
}

fn display_name(entry: &Entry) -> String {
    if entry.is_dir() {
        format!("{}{MAIN_SEPARATOR}", entry.name)
    } else {
        entry.name.clone()
    }
}

fn detail_text(entry: &Entry, usage: bool) -> String {
    let size = if entry.is_dir() && !usage {
        "-".to_string()
    } else {
        human_size(entry.size)
    };
    let flag = if entry.readonly { 'r' } else { ' ' };
    format!(" {flag} {size:>8}  {}", format_time(entry.modified))
}

fn row_style(entry: &Entry, is_cursor: bool) -> Style {
    let base = if entry.is_dir() {
        Style::new().blue().bold()
    } else if entry.hidden {
        Style::new().dark_gray()
    } else {
        Style::new()
    };
    if is_cursor {
        base.reversed()
    } else {
        base
    }
}
