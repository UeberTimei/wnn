use crate::mode::Mode;
use crate::session::Session;

impl Session {
    pub(crate) fn enter_sole_directory(&mut self) {
        let sole_directory = match self.context().entries() {
            [only] if only.is_dir() => only.path.clone(),
            _ => return,
        };
        if self.context_mut().change_dir(sole_directory, None).is_ok() {
            self.input.clear();
            self.mode = Mode::Browse;
        }
    }
}
