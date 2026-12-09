use wnn_session::{BookmarkIntent, Mode, PromptKind, Session};
use wnn_text::decimal;

use crate::term::{Frame, Style};

type Span = (String, Style);

const CURSOR_SPAN: usize = 2;

pub fn render(frame: &mut Frame, row: usize, session: &Session) {
    let mut column = 0;
    for (index, (text, style)) in content(session).iter().enumerate() {
        if index == CURSOR_SPAN && is_text_entry(session) {
            frame.show_cursor_at(column, row);
        }
        column = frame.put(column, row, text, *style);
    }
}

fn is_text_entry(session: &Session) -> bool {
    matches!(session.mode(), Mode::Filter | Mode::Jump | Mode::Prompt(_))
}

fn content(session: &Session) -> Vec<Span> {
    match session.mode() {
        Mode::Filter => prompt(
            &[session.context().filter_mode().label(), "/"].concat(),
            session,
        ),
        Mode::Jump => prompt("jump (count, then j/k): ", session),
        Mode::Prompt(kind) => prompt(prompt_label(kind), session),
        Mode::ConfirmDelete => vec![(
            [
                " delete ",
                &count(session.pending_delete_count()),
                " item(s)? [y/N]",
            ]
            .concat(),
            Style::PLAIN.yellow().bold(),
        )],
        Mode::Bookmark(intent) => vec![(bookmark_hint(intent).to_string(), Style::PLAIN.yellow())],
        #[cfg(feature = "plugins")]
        Mode::Plugin => vec![(" plugin key: ".to_string(), Style::PLAIN.yellow())],
        Mode::Browse | Mode::Help | Mode::Preview => vec![summary(session)],
    }
}

fn prompt(label: &str, session: &Session) -> Vec<Span> {
    let input = session.input();
    let mut after = input.after_cursor().chars();
    let under_cursor = after.next().unwrap_or(' ');
    vec![
        ([" ", label].concat(), Style::PLAIN.bold()),
        (input.before_cursor().to_string(), Style::PLAIN),
        (under_cursor.to_string(), Style::PLAIN),
        (after.collect(), Style::PLAIN),
    ]
}

fn prompt_label(kind: PromptKind) -> &'static str {
    match kind {
        PromptKind::Rename => "rename: ",
        PromptKind::New => "new (\\ = folder): ",
        PromptKind::OpenWith => "open with: ",
        PromptKind::Remote => "remote host[:dir] or \\\\unc: ",
        PromptKind::CopyAs => "copy as: ",
        PromptKind::MoveAs => "move as: ",
    }
}

fn bookmark_hint(intent: BookmarkIntent) -> &'static str {
    match intent {
        BookmarkIntent::Jump => " jump: 0-9 or drive letter",
        BookmarkIntent::Set => " save as: 0-9",
    }
}

fn summary(session: &Session) -> Span {
    if let Some(message) = session.status() {
        return ([" ", message].concat(), Style::PLAIN.yellow());
    }
    let context = session.context();
    let position = context.cursor() + usize::from(!context.entries().is_empty());
    let mut text = [" ", &count(position), "/", &count(context.entries().len())].concat();
    if !session.selection().is_empty() {
        text.push_str(&["  sel:", &count(session.selection().len())].concat());
    }
    let sort = context.sort();
    let direction = if sort.reverse { "^" } else { "v" };
    text.push_str(&["  sort:", sort.mode.label(), direction].concat());
    if context.show_hidden() {
        text.push_str("  hidden");
    }
    if !context.filter().is_empty() {
        text.push_str(&["  /", context.filter()].concat());
    }
    text.push_str("  ?:help");
    (text, Style::PLAIN.dim())
}

fn count(value: usize) -> String {
    decimal(value as u64)
}
