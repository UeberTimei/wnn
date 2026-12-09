use std::path::PathBuf;

use wnn_win32::set_clipboard_paths;

use crate::session::Session;

impl Session {
    pub(crate) fn toggle_select(&mut self) {
        let Some(path) = self.context().current().map(|entry| entry.path.clone()) else {
            return;
        };
        self.selection.toggle(path);
        self.copy_selection_paths();
        self.context_mut().move_by(1);
    }

    fn copy_selection_paths(&self) {
        set_clipboard_paths(&self.selection.to_vec());
    }

    pub(crate) fn select_all(&mut self) {
        let paths = self.visible_paths();
        self.selection.extend(paths);
    }

    pub(crate) fn select_range(&mut self) {
        let context = self.context();
        let cursor = context.cursor();
        let entries = context.entries();
        let anchor = entries[..cursor.min(entries.len())]
            .iter()
            .rposition(|entry| self.selection.contains(&entry.path))
            .unwrap_or(0);
        let paths: Vec<PathBuf> = entries
            .iter()
            .take(cursor + 1)
            .skip(anchor)
            .map(|entry| entry.path.clone())
            .collect();
        self.selection.extend(paths);
    }

    pub(crate) fn invert_selection(&mut self) {
        for path in self.visible_paths() {
            self.selection.toggle(path);
        }
    }

    /// Escape drops the selection first, then the filter.
    pub(crate) fn escape(&mut self) {
        if self.selection.is_empty() {
            self.context_mut().set_filter("");
        } else {
            self.selection.clear();
        }
    }

    /// The selection when there is one, otherwise the entry under the cursor.
    pub(crate) fn targets(&self) -> Vec<PathBuf> {
        if self.selection.is_empty() {
            self.context()
                .current()
                .map(|entry| entry.path.clone())
                .into_iter()
                .collect()
        } else {
            self.selection.to_vec()
        }
    }

    fn visible_paths(&self) -> Vec<PathBuf> {
        self.context()
            .entries()
            .iter()
            .map(|entry| entry.path.clone())
            .collect()
    }
}
