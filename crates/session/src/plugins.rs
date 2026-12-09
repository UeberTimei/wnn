use std::path::{Path, PathBuf};

use crate::action::Action;
use crate::effects::Effect;
use crate::mode::Mode;
use crate::session::Session;

impl Session {
    pub(crate) fn choosing_plugin(&mut self, action: Action) {
        self.mode = Mode::Browse;
        if let Action::Char(key) = action {
            self.effect = Some(Effect::Plugin(key));
        }
    }

    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    pub fn show_context(&mut self, index: usize) {
        self.switch_context(index);
    }

    pub fn visit(&mut self, directory: PathBuf) {
        self.enter(directory);
    }

    pub fn open_path(&mut self, file: &Path) {
        if let Some(parent) = wnn_text::parent(file) {
            self.enter(parent.to_path_buf());
        }
        self.focus_on(file);
        self.effect = Some(Effect::OpenDefault(file.to_path_buf()));
    }
}
