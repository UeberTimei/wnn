use crate::effects::Effect;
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

    pub(crate) fn current_file(&self) -> Option<std::path::PathBuf> {
        self.context()
            .current()
            .filter(|entry| !entry.is_dir())
            .map(|entry| entry.path.clone())
    }
}
