use std::path::PathBuf;

use crate::effects::{Effect, Exit};
use crate::session::Session;

impl Session {
    pub(crate) fn edit_current(&mut self) {
        match self.current_file() {
            Some(path) => self.effect = Some(Effect::Edit(path)),
            None => self.notify("not a file"),
        }
    }

    pub(crate) fn open_with(&mut self, command: String) {
        if command.trim().is_empty() {
            return;
        }
        match self.current_file() {
            Some(path) => self.effect = Some(Effect::OpenWith { command, path }),
            None => self.notify("not a file"),
        }
    }

    /// A non-empty selection wins over the file under the cursor.
    pub(crate) fn pick(&mut self, hovered: PathBuf) {
        let picked = if self.selection.is_empty() {
            vec![hovered]
        } else {
            self.selection.to_vec()
        };
        self.exit = Some(Exit::Pick(picked));
    }

    pub(crate) fn current_file(&self) -> Option<PathBuf> {
        self.context()
            .current()
            .filter(|entry| !entry.is_dir())
            .map(|entry| entry.path.clone())
    }
}
