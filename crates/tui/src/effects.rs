use std::io;
use std::path::Path;

use ratatui::DefaultTerminal;
use wnn_opener::{editor_line, open_default, run_foreground, shell_line};
use wnn_session::{Action, Effect, Session};

pub fn perform(terminal: &mut DefaultTerminal, session: &mut Session, effect: Effect) {
    let cwd = session.context().cwd().to_path_buf();
    let outcome = match effect {
        Effect::OpenDefault(path) => open_default(&path),
        Effect::Edit(path) => foreground(terminal, &editor_line(), Some(&path), &cwd),
        Effect::OpenWith { command, path } => foreground(terminal, &command, Some(&path), &cwd),
        Effect::Shell(dir) => foreground(terminal, &shell_line(), None, &dir),
    };
    session.apply(Action::Reload);
    if let Err(error) = outcome {
        session.notify(error.to_string());
    }
}

fn foreground(
    terminal: &mut DefaultTerminal,
    line: &str,
    target: Option<&Path>,
    cwd: &Path,
) -> io::Result<()> {
    ratatui::restore();
    let outcome = run_foreground(line, target, cwd);
    *terminal = ratatui::init();
    outcome
}
