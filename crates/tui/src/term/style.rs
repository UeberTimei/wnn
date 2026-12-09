use wnn_text::decimal;

const BLUE: u8 = 34;
const YELLOW: u8 = 33;
const GRAY: u8 = 90;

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

    pub const fn yellow(self) -> Self {
        self.colored(YELLOW)
    }

    pub const fn gray(self) -> Self {
        self.colored(GRAY)
    }

    pub const fn colored(self, code: u8) -> Self {
        Self {
            color: Some(code),
            ..self
        }
    }

    pub fn escape(self) -> String {
        let color = self.color.map(|code| decimal(u64::from(code)));
        let codes = [
            self.bold.then_some("1"),
            self.dim.then_some("2"),
            self.reverse.then_some("7"),
            color.as_deref(),
        ];
        codes
            .into_iter()
            .flatten()
            .fold(String::from("\x1b[0"), |text, code| text + ";" + code)
            + "m"
    }
}
