#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Blue,
    Yellow,
    Gray,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    bold: bool,
    dim: bool,
    reverse: bool,
    color: Option<Color>,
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
        self.colored(Color::Blue)
    }

    pub const fn yellow(self) -> Self {
        self.colored(Color::Yellow)
    }

    pub const fn gray(self) -> Self {
        self.colored(Color::Gray)
    }

    const fn colored(self, color: Color) -> Self {
        Self {
            color: Some(color),
            ..self
        }
    }

    pub fn escape(self) -> String {
        let color = self.color.map(|color| match color {
            Color::Blue => "34",
            Color::Yellow => "33",
            Color::Gray => "90",
        });
        let codes = [
            self.bold.then_some("1"),
            self.dim.then_some("2"),
            self.reverse.then_some("7"),
            color,
        ];
        codes
            .into_iter()
            .flatten()
            .fold(String::from("\x1b[0"), |text, code| text + ";" + code)
            + "m"
    }
}
