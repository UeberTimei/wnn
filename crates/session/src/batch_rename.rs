use std::path::PathBuf;

use wnn_fileops::rename;

use crate::effects::Effect;
use crate::report::summarize;
use crate::session::Session;

impl Session {
    pub(crate) fn start_batch_rename(&mut self) {
        let paths = if self.selection.is_empty() {
            self.context()
                .entries()
                .iter()
                .map(|entry| entry.path.clone())
                .collect()
        } else {
            self.selection.to_vec()
        };
        self.effect = Some(Effect::BatchRename(paths));
    }

    pub fn finish_batch_rename(&mut self, paths: &[PathBuf], edited: &str) {
        let names: Vec<&str> = edited.lines().collect();
        if names.len() != paths.len() {
            return self.notify("batch rename: the number of lines changed");
        }
        let results: Vec<_> = paths
            .iter()
            .zip(names)
            .map(|(path, name)| rename(path, name).map(drop))
            .collect();
        self.selection.clear();
        self.refresh();
        self.notify(summarize("renamed", &results));
    }
}
