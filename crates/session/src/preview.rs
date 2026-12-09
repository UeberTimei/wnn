use crate::action::Action;
use crate::mode::Mode;
use crate::session::Session;

impl Session {
    pub(crate) fn previewing(&mut self, action: Action) {
        match action {
            Action::TogglePreview | Action::Escape | Action::Cancel => self.mode = Mode::Browse,
            other => self.browse(other),
        }
    }
}
