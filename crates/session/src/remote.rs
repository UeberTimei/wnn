use std::path::PathBuf;

use crate::mode::{Mode, PromptKind};
use crate::session::Session;

impl Session {
    pub(crate) fn start_remote(&mut self) {
        self.input.clear();
        self.mode = Mode::Prompt(PromptKind::Remote);
    }

    pub(crate) fn connect_remote(&mut self, spec: &str) {
        if !spec.trim().is_empty() {
            self.enter(PathBuf::from(wnn_text::remote_target(spec)));
        }
    }
}
