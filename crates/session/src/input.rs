#[derive(Debug, Clone, Default)]
pub struct Input {
    text: String,
}

impl Input {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn push(&mut self, symbol: char) {
        self.text.push(symbol);
    }

    pub fn pop(&mut self) {
        self.text.pop();
    }

    pub fn set(&mut self, text: String) {
        self.text = text;
    }

    pub fn clear(&mut self) {
        self.text.clear();
    }

    pub fn take(&mut self) -> String {
        std::mem::take(&mut self.text)
    }
}
