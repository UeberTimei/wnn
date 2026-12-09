use crate::term::{Frame, Style};

const LINES: &[&str] = &[
    " Move      j/k arrows PgUp/PgDn g/G Ctrl+U/D",
    " Jump      J, count, then j or k",
    " Open      Enter l Right   Up  h Left Bksp",
    " Go        ~ home  - back  \\ root  @ start",
    " Mark      B+0-9 save  b+0-9 or drive jump",
    " Tabs      1-4 or Tab",
    " Filter    /  Enter keeps  Esc clears",
    " Auto      Ctrl+N type-nav  Ctrl+J next",
    " Select    Space  m range  a all  A invert  Esc",
    " Paste     p copy  v move  L link  P/V copy/move as",
    " Change    x delete  r rename  E batch  n new  C dup",
    " Run       o open with  e edit  ! shell",
    " Remote    c  host[:dir] or \\\\unc",
    #[cfg(feature = "plugins")]
    " Plugin    ; then a key from NNN_PLUG",
    " View      . hidden  d details  i icons  t sort  T rev  f stats",
    " Usage     S sizes  D apparent/block",
    " Preview   P  (other key moves, Esc closes)",
    " Reload    R or Ctrl+R",
    " Quit      q   cd on exit: Q or Ctrl+G",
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
