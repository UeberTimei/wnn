use crate::context::Context;

impl Context {
    pub fn move_by(&mut self, delta: isize) {
        let last = self.view.len().saturating_sub(1);
        self.cursor = self.cursor.saturating_add_signed(delta).min(last);
    }

    pub fn first(&mut self) {
        self.cursor = 0;
    }

    pub fn last(&mut self) {
        self.cursor = self.view.len().saturating_sub(1);
    }

    pub fn select_name(&mut self, name: &str) -> bool {
        let found = self.view.iter().position(|entry| entry.name == name);
        if let Some(index) = found {
            self.cursor = index;
        }
        found.is_some()
    }

    pub fn fit_viewport(&mut self, height: usize) {
        let height = height.max(1);
        if self.cursor < self.offset {
            self.offset = self.cursor;
        } else if self.cursor >= self.offset + height {
            self.offset = self.cursor + 1 - height;
        }
    }
}
