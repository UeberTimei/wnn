use std::env;
use std::path::{Path, PathBuf};

use wnn_win32::{read_file, write_file};

use crate::session::Session;
use crate::snapshot::{decode, encode};

/// `%APPDATA%\wnn.session`; `%APPDATA%` always exists, so no directory has to be created.
pub fn state_file() -> Option<PathBuf> {
    env::var_os("APPDATA").map(|base| wnn_text::join(Path::new(&base), "wnn.session"))
}

impl Session {
    /// Restores the bookmarks from `file`, then keeps it up to date.
    pub fn persisted_at(mut self, file: PathBuf) -> Self {
        if let Ok(bytes) = read_file(&file) {
            self.bookmarks
                .restore(&decode(&String::from_utf8_lossy(&bytes)));
        }
        self.state_file = Some(file);
        self
    }

    pub(crate) fn save_state(&mut self) {
        let Some(file) = &self.state_file else {
            return;
        };
        let text = encode(self.bookmarks.slots());
        let saved = write_file(file, text.as_bytes());
        self.report(saved);
    }
}
