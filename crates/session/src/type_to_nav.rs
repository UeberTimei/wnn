use crate::mode::Mode;
use crate::session::Session;

impl Session {
    pub(crate) fn toggle_type_to_nav(&mut self) {
        self.type_to_nav = !self.type_to_nav;
        self.mode = Mode::Browse;
        self.resume_type_to_nav();
    }

    pub(crate) fn resume_type_to_nav(&mut self) {
        if self.type_to_nav && self.mode == Mode::Browse {
            self.start_filter();
        }
    }
}
