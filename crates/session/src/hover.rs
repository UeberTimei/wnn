use std::path::PathBuf;

use crate::session::Session;

impl Session {
    pub fn take_hover(&mut self) -> Option<PathBuf> {
        let current = self.context().current().map(|entry| entry.path.clone());
        if current == self.hovered {
            return None;
        }
        self.hovered.clone_from(&current);
        current
    }
}
