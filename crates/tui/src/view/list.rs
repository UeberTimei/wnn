use std::path::MAIN_SEPARATOR;

use wnn_entries::{Class, Entry};
use wnn_session::{Context, Mode, Session};
use wnn_text::{decimal, display_width, pad_left, pad_right};

use crate::format::{fit, format_time, human_size};
use crate::term::{Frame, Style};

const FIRST_ROW: usize = 1;
const NARROW_WIDTH: usize = 50;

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
            let offset = index.abs_diff(context.cursor());
            let text = row_text(session, entry, (frame.width(), offset));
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

fn row_text(session: &Session, entry: &Entry, (width, offset): (usize, usize)) -> String {
    let context = session.context();
    let marker = if session.selection().contains(&entry.path) {
        "+ "
    } else {
        "  "
    };
    let gutter = if session.mode() == Mode::Jump {
        pad_left(&decimal(offset as u64), 2)
    } else {
        marker.to_owned()
    };
    let detail = if (context.detail() || context.usage()) && width >= NARROW_WIDTH {
        detail_text(entry, context.usage(), entry.measuring)
    } else {
        String::new()
    };
    let name_width = width.saturating_sub(2 + display_width(&detail));
    let name = fit(&display_name(entry, context.icons()), name_width);
    [&*gutter, &*pad_right(&name, name_width), &*detail].concat()
}

fn display_name(entry: &Entry, icons: bool) -> String {
    let mut name = if icons {
        [entry.icon(), " ", &entry.name].concat()
    } else {
        entry.name.clone()
    };
    if entry.is_dir() {
        name.push(MAIN_SEPARATOR);
    }
    name
}

fn detail_text(entry: &Entry, usage: bool, measuring: bool) -> String {
    let size = if measuring {
        "...".to_string()
    } else if entry.is_dir() && !usage {
        "-".to_string()
    } else {
        human_size(entry.size)
    };
    let flag = if entry.readonly { "r" } else { " " };
    [
        " ",
        flag,
        " ",
        &*pad_left(&size, 8),
        "  ",
        &*format_time(entry.modified),
    ]
    .concat()
}

fn row_style(entry: &Entry, is_cursor: bool) -> Style {
    let base = class_style(entry.class());
    if is_cursor {
        base.reversed()
    } else {
        base
    }
}

fn class_style(class: Class) -> Style {
    match class {
        Class::Directory => Style::PLAIN.blue().bold(),
        Class::Symlink => Style::PLAIN.cyan(),
        Class::Executable => Style::PLAIN.green(),
        Class::Hidden => Style::PLAIN.dim(),
        Class::Regular => Style::PLAIN,
    }
}
