use crate::action::Action;

#[derive(Debug, Clone, Default)]
pub struct Input {
    before: String,
    after: String,
}

impl Input {
    pub fn text(&self) -> String {
        [self.before.as_str(), self.after.as_str()].concat()
    }

    pub fn before_cursor(&self) -> &str {
        &self.before
    }

    pub fn after_cursor(&self) -> &str {
        &self.after
    }

    /// Returns whether the text itself changed, as opposed to only the cursor.
    pub fn edit(&mut self, action: Action) -> bool {
        match action {
            Action::Char(symbol) => self.before.push(symbol),
            Action::Backspace => return self.before.pop().is_some(),
            Action::CursorLeft => {
                if let Some(symbol) = self.before.pop() {
                    self.after.insert(0, symbol);
                }
                return false;
            }
            Action::CursorRight if !self.after.is_empty() => {
                let symbol = self.after.remove(0);
                self.before.push(symbol);
                return false;
            }
            _ => return false,
        }
        true
    }

    pub fn set(&mut self, text: String) {
        self.before = text;
        self.after.clear();
    }

    pub fn clear(&mut self) {
        self.set(String::new());
    }

    pub fn take(&mut self) -> String {
        let text = self.text();
        self.clear();
        text
    }
}
