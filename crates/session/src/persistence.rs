use std::env;
use std::path::PathBuf;

use wnn_win32::{read_file, write_file};

use crate::bookmarks::BOOKMARK_SLOTS;
use crate::session::Session;
use crate::snapshot::{decode, encode};

/// `%APPDATA%\wnn.session`; `%APPDATA%` always exists, so no directory has to be created.
pub fn state_file() -> Option<PathBuf> {
    env::var_os("APPDATA").map(|base| PathBuf::from(base).join("wnn.session"))
}

impl Session {
    /// Restores the bookmarks and the other contexts from `file`, then keeps it up to date.
    pub fn persisted_at(mut self, file: PathBuf) -> Self {
        if let Some(text) = read_file(&file)
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
        {
            self.restore(&decode(&text));
        }
        self.state_file = Some(file);
        self
    }

    fn restore(&mut self, saved: &[Option<PathBuf>]) {
        self.bookmarks.restore(saved);
        let panes = saved.iter().skip(BOOKMARK_SLOTS);
        let reopened = self.contexts.iter_mut().skip(1).zip(panes);
        for (context, directory) in reopened {
            if let Some(directory) = directory {
                let _ = context.change_dir(directory.clone(), None);
            }
        }
    }

    pub(crate) fn save_state(&mut self) {
        let Some(file) = &self.state_file else {
            return;
        };
        let panes = self
            .contexts
            .iter()
            .skip(1)
            .map(|context| Some(context.cwd()));
        let text = encode(self.bookmarks.slots().chain(panes));
        let saved = write_file(file, text.as_bytes());
        self.report(saved);
    }
}
