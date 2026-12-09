use crate::action::Action;
use crate::mode::Mode;
use crate::session::Session;

impl Session {
    pub(crate) fn start_jump(&mut self) {
        self.input.clear();
        self.mode = Mode::Jump;
    }

    pub(crate) fn jumping(&mut self, action: Action) {
        match action {
            Action::Char('0'..='9') | Action::Backspace => {
                self.input.edit(action);
            }
            Action::Char('j') | Action::Down => self.jump_by(1),
            Action::Char('k') | Action::Up => self.jump_by(-1),
            _ => self.finish_jump(),
        }
    }

    fn jump_by(&mut self, direction: isize) {
        let count = self.input.text().parse::<isize>().unwrap_or(1);
        self.context_mut().move_by(direction * count);
        self.finish_jump();
    }

    fn finish_jump(&mut self) {
        self.input.clear();
        self.mode = Mode::Browse;
    }
}
