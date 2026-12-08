use wnn_text::push_decimal;

const BLUE: u8 = 34;
const CYAN: u8 = 36;
const GREEN: u8 = 32;
const YELLOW: u8 = 33;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    bold: bool,
    dim: bool,
    reverse: bool,
    color: Option<u8>,
}

impl Style {
    pub const PLAIN: Self = Self {
        bold: false,
        dim: false,
        reverse: false,
        color: None,
    };

    pub const fn bold(self) -> Self {
        Self { bold: true, ..self }
    }

    pub const fn dim(self) -> Self {
        Self { dim: true, ..self }
    }

    pub const fn reversed(self) -> Self {
        Self {
            reverse: true,
            ..self
        }
    }

    pub const fn blue(self) -> Self {
        self.colored(BLUE)
    }

    pub const fn cyan(self) -> Self {
        self.colored(CYAN)
    }

    pub const fn green(self) -> Self {
        self.colored(GREEN)
    }

    pub const fn yellow(self) -> Self {
        self.colored(YELLOW)
    }

    pub const fn colored(self, code: u8) -> Self {
        Self {
            color: Some(code),
            ..self
        }
    }

    pub fn push_escape(self, out: &mut String) {
        out.push_str("\x1b[0");
        for (enabled, code) in [(self.bold, ";1"), (self.dim, ";2"), (self.reverse, ";7")] {
            if enabled {
                out.push_str(code);
            }
        }
        if let Some(code) = self.color {
            out.push(';');
            push_decimal(out, u64::from(code));
        }
        out.push('m');
    }
}
