use std::path::MAIN_SEPARATOR;

use wnn_entries::Entry;
use wnn_session::{Context, Session};
use wnn_text::{display_width, pad_left, pad_right};

use crate::format::{fit, format_time, human_size};
use crate::term::{Frame, Style};

const FIRST_ROW: usize = 1;

pub fn render(frame: &mut Frame, rows: usize, session: &Session) {
    let context = session.context();
    if context.entries().is_empty() {
        frame.put(0, FIRST_ROW, empty_notice(context), Style::PLAIN.dim());
        return;
    }
    context
        .entries()
        .iter()
        .enumerate()
        .skip(context.offset())
        .take(rows)
        .for_each(|(index, entry)| {
            let is_cursor = index == context.cursor();
            let text = row_text(session, entry, frame.width());
            let line = index - context.offset() + FIRST_ROW;
            frame.put(0, line, &text, row_style(entry, is_cursor));
        });
}

fn empty_notice(context: &Context) -> &'static str {
    if context.filter().is_empty() {
        "  (empty)"
    } else {
        "  (no matches)"
    }
}

fn row_text(session: &Session, entry: &Entry, width: usize) -> String {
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
    let name_width = width.saturating_sub(2 + display_width(&detail));
    let name = fit(&display_name(entry), name_width);
    [
        &*String::from(marker),
        " ",
        &*pad_right(&name, name_width),
        &*detail,
    ]
    .concat()
}

fn display_name(entry: &Entry) -> String {
    let mut name = entry.name.clone();
    if entry.is_dir() {
        name.push(MAIN_SEPARATOR);
    }
    name
}

fn detail_text(entry: &Entry, usage: bool) -> String {
    let size = if entry.is_dir() && !usage {
        "-".to_string()
    } else {
        human_size(entry.size)
    };
    let flag = if entry.readonly { 'r' } else { ' ' };
    [
        " ",
        &*String::from(flag),
        " ",
        &*pad_left(&size, 8),
        "  ",
        &*format_time(entry.modified),
    ]
    .concat()
}

fn row_style(entry: &Entry, is_cursor: bool) -> Style {
    let base = if entry.is_dir() {
        Style::PLAIN.blue().bold()
    } else if entry.hidden {
        Style::PLAIN.gray()
    } else {
        Style::PLAIN
    };
    if is_cursor {
        base.reversed()
    } else {
        base
    }
}
