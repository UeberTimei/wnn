use crate::term::{Frame, Style};

const LINES: &[&str] = &[
    " Move       j/k arrows  PgUp/PgDn  g/G  Ctrl+U/D",
    " Jump       J, a count, then j or k",
    " Open       Enter l Right   Parent  h Left Backspace",
    " Go         ~ home   - previous   \\ root   @ start",
    " Bookmark   B+digit saves here, b+digit jumps",
    " Drives     b+letter jumps to that drive",
    " Contexts   1-4 or Tab",
    " Filter     /  (Enter keeps it, Esc clears it)",
    " Type-nav   Ctrl+N toggles an always-on filter",
    " Auto-next  Ctrl+J advances after opening a file",
    " Select     Space  a all  A invert  Esc clear",
    " Transfer   p copy  v move  (selection -> here)",
    " Change     x delete  r rename  n new (end with \\ = folder)",
    " Launch     o open with  e edit ($EDITOR)  ! shell",
    " Remote     c  host[:dir] (sshfs-win) or a \\\\unc path",
    #[cfg(feature = "plugins")]
    " Plugins    ; then the key bound in NNN_PLUG",
    " View       . hidden  d details  t sort  T reverse",
    " Usage      S disk usage per directory, D apparent or block sizes",
    " Reload     R or Ctrl+R",
    " Quit       q   quit and cd: Q or Ctrl+G",
];
const TITLE: &str = " wnn keys ";
const WIDTH: usize = 62;

pub fn render(frame: &mut Frame) {
    let width = WIDTH.min(frame.width());
    let height = (LINES.len() + 2).min(frame.height());
    if width < 3 || height < 3 {
        return;
    }
    let left = (frame.width() - width) / 2;
    let top = (frame.height() - height) / 2;
    frame.clear(left, top, width, height);
    border(frame, (left, top), (width, height));
    LINES
        .iter()
        .take(height.saturating_sub(2))
        .enumerate()
        .for_each(|(index, line)| {
            let visible: String = line.chars().take(width.saturating_sub(2)).collect();
            frame.put(left + 1, top + 1 + index, &visible, Style::PLAIN);
        });
}

fn border(frame: &mut Frame, (left, top): (usize, usize), (width, height): (usize, usize)) {
    let inner = "─".repeat(width.saturating_sub(2));
    frame.put(left, top, &["┌", &inner, "┐"].concat(), Style::PLAIN);
    frame.put(left + 1, top, TITLE, Style::PLAIN);
    for row in top + 1..top + height.saturating_sub(1) {
        frame.put(left, row, "│", Style::PLAIN);
        frame.put(left + width - 1, row, "│", Style::PLAIN);
    }
    let bottom = ["└", &inner, "┘"].concat();
    frame.put(left, top + height - 1, &bottom, Style::PLAIN);
}
