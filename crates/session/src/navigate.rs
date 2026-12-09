use std::path::{Path, PathBuf};

use wnn_entries::looks_like_text;

use crate::effects::Effect;
use crate::session::{Session, CONTEXT_COUNT};

impl Session {
    pub(crate) fn open_selected(&mut self) {
        let Some(entry) = self.context().current() else {
            return;
        };
        let path = entry.path.clone();
        if entry.is_dir() {
            self.enter(path);
        } else if self.picker {
            self.pick(path);
        } else if self.edit_text && looks_like_text(&path) {
            self.effect = Some(Effect::Edit(path));
        } else {
            self.effect = Some(Effect::OpenDefault(path));
            if self.auto_next {
                self.context_mut().move_by(1);
            }
        }
    }

    pub(crate) fn enter(&mut self, path: PathBuf) {
        let result = self.context_mut().change_dir(path, None);
        self.report(result);
    }

    pub(crate) fn go_up(&mut self) {
        let result = self.context_mut().go_up();
        self.report(result);
    }

    pub(crate) fn go_back(&mut self) {
        let result = self.context_mut().go_back();
        self.report(result);
    }

    pub(crate) fn go_home(&mut self) {
        match std::env::var_os("USERPROFILE") {
            Some(home) => self.enter(home.into()),
            None => self.notify("no home directory"),
        }
    }

    pub(crate) fn go_root(&mut self) {
        let root = wnn_text::root(self.context().cwd()).map(Path::to_path_buf);
        if let Some(root) = root {
            self.enter(root);
        }
    }

    pub(crate) fn switch_context(&mut self, index: usize) {
        if index < CONTEXT_COUNT && index != self.active {
            self.active = index;
            let result = self.context_mut().reload_if_changed();
            self.report(result);
        }
    }

    pub(crate) fn refresh(&mut self) {
        let result = self.context_mut().reload();
        self.report(result);
    }

    pub(crate) fn focus_on(&mut self, path: &Path) {
        if let Some(name) = wnn_text::file_name(path) {
            self.context_mut().select_name(name);
        }
    }
}
