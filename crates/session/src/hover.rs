use std::path::{Path, PathBuf};

use crate::session::Session;

impl Session {
    pub fn take_hover(&mut self) -> Option<PathBuf> {
        let current = self.context().current().map(|entry| entry.path.clone());
        if current.as_deref().map(Path::as_os_str) == self.hovered.as_deref().map(Path::as_os_str) {
            return None;
        }
        self.hovered.clone_from(&current);
        current
    }
}
