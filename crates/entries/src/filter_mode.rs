#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FilterMode {
    #[default]
    Substring,
    Fuzzy,
    Regex,
}

impl FilterMode {
    pub fn next(self) -> Self {
        match self {
            Self::Substring => Self::Fuzzy,
            Self::Fuzzy => Self::Regex,
            Self::Regex => Self::Substring,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Substring => "str",
            Self::Fuzzy => "fzy",
            Self::Regex => "reg",
        }
    }
}
