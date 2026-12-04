use ratatui::layout::Rect;
use ratatui::style::Stylize;
use ratatui::text::{Line, Span};
use ratatui::Frame;
use wnn_session::{BookmarkIntent, Mode, PromptKind, Session};

pub fn render(frame: &mut Frame, area: Rect, session: &Session) {
    frame.render_widget(Line::from(content(session)), area);
}

fn content(session: &Session) -> Vec<Span<'static>> {
    match session.mode() {
        Mode::Filter => prompt("/", session),
        Mode::Prompt(kind) => prompt(prompt_label(kind), session),
        Mode::ConfirmDelete => {
            vec![
                format!(" delete {} item(s)? [y/N]", session.pending_delete_count())
                    .yellow()
                    .bold(),
            ]
        }
        Mode::Bookmark(intent) => vec![bookmark_hint(intent).yellow()],
        Mode::Browse | Mode::Help => vec![summary(session)],
    }
}

fn prompt(label: &str, session: &Session) -> Vec<Span<'static>> {
    vec![
        format!(" {label}").bold(),
        session.input().text().to_string().into(),
        "█".into(),
    ]
}

fn prompt_label(kind: PromptKind) -> &'static str {
    match kind {
        PromptKind::Rename => "rename: ",
        PromptKind::New => "new (end with \\ for a folder): ",
        PromptKind::OpenWith => "open with: ",
    }
}

fn bookmark_hint(intent: BookmarkIntent) -> &'static str {
    match intent {
        BookmarkIntent::Jump => " jump to: 0-9 bookmark, letter = drive",
        BookmarkIntent::Set => " save bookmark as: 0-9",
    }
}

fn summary(session: &Session) -> Span<'static> {
    if let Some(message) = session.status() {
        return format!(" {message}").yellow();
    }
    let context = session.context();
    let position = context.cursor() + usize::from(!context.entries().is_empty());
    let mut text = format!(" {position}/{}", context.entries().len());
    if !session.selection().is_empty() {
        text.push_str(&format!("  sel:{}", session.selection().len()));
    }
    let sort = context.sort();
    let direction = if sort.reverse { "^" } else { "v" };
    text.push_str(&format!("  sort:{}{direction}", sort.mode.label()));
    if context.show_hidden() {
        text.push_str("  hidden");
    }
    if !context.filter().is_empty() {
        text.push_str(&format!("  /{}", context.filter()));
    }
    text.push_str("  ?:help");
    Span::raw(text).dim()
}
