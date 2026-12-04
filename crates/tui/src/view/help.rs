use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Block, Clear, Paragraph};
use ratatui::Frame;

const LINES: [&str; 15] = [
    " Move       j/k arrows  PgUp/PgDn  g/G  Ctrl+U/D",
    " Open       Enter l Right   Parent  h Left Backspace",
    " Go         ~ home   - previous   \\ drive root",
    " Bookmark   B+digit saves here, b+digit jumps",
    " Drives     b+letter jumps to that drive",
    " Contexts   1-4 or Tab",
    " Filter     /  (Enter keeps it, Esc clears it)",
    " Select     Space  a all  A invert  Esc clear",
    " Transfer   p copy  v move  (selection -> here)",
    " Change     x delete  r rename  n new (end with \\ = folder)",
    " Launch     o open with  e edit ($EDITOR)  ! shell",
    " View       . hidden  d details  t sort  T reverse",
    " Usage      S disk usage per directory",
    " Reload     R or Ctrl+R",
    " Quit       q   quit and cd: Q or Ctrl+G",
];

pub fn render(frame: &mut Frame, area: Rect) {
    let popup = centered(area, 62, LINES.len() as u16 + 2);
    let lines: Vec<Line> = LINES.iter().map(|line| Line::raw(*line)).collect();
    frame.render_widget(Clear, popup);
    frame.render_widget(
        Paragraph::new(lines).block(Block::bordered().title(" wnn keys ")),
        popup,
    );
}

fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}
