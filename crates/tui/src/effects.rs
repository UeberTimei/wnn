use std::path::Path;

use wnn_opener::{editor_line, open_default, run_foreground, shell_line};
use wnn_session::{Action, Effect, Session};
use wnn_text::describe_io;

use crate::batch_rename::batch_rename;
#[cfg(feature = "plugins")]
use crate::plugins::run_plugin;
use crate::term;

pub fn perform(session: &mut Session, effect: Effect) {
    let cwd = session.context().cwd().to_path_buf();
    if let Some(entry) = session.context().current() {
        std::env::set_var("nnn", &entry.path);
    }
    let outcome = match effect {
        Effect::OpenDefault(path) => open_default(&path).map_err(|error| describe_io(&error)),
        Effect::Edit(path) => foreground(&editor_line(), Some(&path), &cwd),
        Effect::OpenWith { command, path } => foreground(&command, Some(&path), &cwd),
        Effect::Shell(dir) => foreground(&shell_line(), None, &dir),
        #[cfg(feature = "plugins")]
        Effect::Plugin(key) => run_plugin(session, key),
        Effect::BatchRename(paths) => batch_rename(session, &paths),
    };
    session.apply(Action::Reload);
    if let Err(message) = outcome {
        session.notify(message);
    }
}

pub(crate) fn foreground(line: &str, target: Option<&Path>, cwd: &Path) -> Result<(), String> {
    term::suspend();
    let outcome = run_foreground(line, target, cwd);
    term::resume().map_err(|error| describe_io(&error))?;
    outcome.map_err(|error| [line, ": ", &describe_io(&error)].concat())
}
