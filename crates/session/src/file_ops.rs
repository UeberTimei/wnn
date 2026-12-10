use std::path::{Path, PathBuf};

use wnn_fileops::{copy_into, create, duplicate, link_into, move_into, remove, trash, OpError};

use crate::clipboard_sources::clipboard_sources;
use crate::report::summarize;
use crate::session::Session;

pub(crate) type Named = fn(&Path, &Path, &str) -> Result<PathBuf, OpError>;
type Placement = fn(&Path, &Path) -> Result<PathBuf, OpError>;

#[derive(Debug, Clone, Copy)]
pub(crate) enum Transfer {
    Copy,
    Move,
    Link,
}

impl Session {
    pub(crate) fn paste(&mut self, transfer: Transfer) {
        let mut sources = self.selection.to_vec();
        if sources.is_empty() {
            sources = clipboard_sources();
        }
        if sources.is_empty() {
            return self.notify("nothing selected");
        }
        let destination = self.context().cwd().to_path_buf();
        let (verb, apply): (&str, Placement) = match transfer {
            Transfer::Copy => ("copied", copy_into),
            Transfer::Move => ("moved", move_into),
            Transfer::Link => ("linked", link_into),
        };
        let results: Vec<_> = sources
            .iter()
            .map(|source| apply(source, &destination).map(drop))
            .collect();
        if results.iter().all(Result::is_ok) {
            self.selection.clear();
        }
        self.refresh();
        self.notify(summarize(verb, &results));
    }

    pub(crate) fn delete_pending(&mut self) {
        let targets = std::mem::take(&mut self.pending_delete);
        let discard = if std::env::var_os("NNN_TRASH").is_some() {
            trash
        } else {
            remove
        };
        let results: Vec<_> = targets.iter().map(|path| discard(path)).collect();
        targets
            .iter()
            .zip(&results)
            .filter(|(_, result)| result.is_ok())
            .for_each(|(path, _)| self.selection.remove(path));
        self.refresh();
        self.notify(summarize("deleted", &results));
    }

    pub(crate) fn duplicate_current(&mut self) {
        let Some(path) = self.current_path() else {
            return;
        };
        self.show_created(duplicate(&path));
    }

    pub(crate) fn place_current_as(&mut self, name: &str, place: Named) {
        let Some(path) = self.current_path() else {
            return;
        };
        let destination = self.context().cwd().to_path_buf();
        let placed = place(&path, &destination, name);
        self.selection.remove(&path);
        self.show_created(placed);
    }

    pub(crate) fn create_entry(&mut self, name: &str) {
        let created = create(self.context().cwd(), name);
        self.show_created(created);
    }

    fn show_created(&mut self, created: Result<PathBuf, OpError>) {
        match created {
            Ok(path) => {
                self.refresh();
                self.focus_on(&path);
            }
            Err(error) => self.notify(error.message()),
        }
    }
}
