use std::io;
use std::path::{Path, PathBuf};

use crate::context::Context;

impl Context {
    /// Leaves the filter behind and lists `target`; on failure the pane is left untouched.
    pub fn change_dir(&mut self, target: PathBuf, focus: Option<&str>) -> io::Result<()> {
        let saved = (self.cursor, self.offset, std::mem::take(&mut self.filter));
        let listed = self.listed.take();
        let leaving = std::mem::replace(&mut self.cwd, target);
        let previous_sort = self.sort;
        self.apply_directory_order();
        (self.cursor, self.offset) = (0, 0);
        match self.load(focus) {
            Ok(()) => {
                self.previous = Some(leaving);
                Ok(())
            }
            Err(error) => {
                self.cwd = leaving;
                self.listed = listed;
                self.sort = previous_sort;
                (self.cursor, self.offset, self.filter) = saved;
                Err(error)
            }
        }
    }

    pub fn go_up(&mut self) -> io::Result<()> {
        let Some(parent) = wnn_text::parent(&self.cwd).map(Path::to_path_buf) else {
            return Ok(());
        };
        let leaving = wnn_text::file_name(&self.cwd).map(str::to_owned);
        self.change_dir(parent, leaving.as_deref())
    }

    pub fn go_back(&mut self) -> io::Result<()> {
        match self.previous.clone() {
            Some(previous) => self.change_dir(previous, None),
            None => Ok(()),
        }
    }
}
