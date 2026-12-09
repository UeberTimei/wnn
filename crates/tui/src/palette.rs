use wnn_session::CONTEXT_COUNT;

const FOREGROUND_BASE: u8 = 30;
const DEFAULT_COLOR: u8 = 4;
const COLOR_COUNT: u8 = 8;

/// The color of each context, one digit from 0 to 7 apiece, as in nnn's `NNN_COLORS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette([u8; CONTEXT_COUNT]);

impl Palette {
    pub fn parse(spec: &str) -> Self {
        let mut digits = spec
            .bytes()
            .map(|byte| byte.checked_sub(b'0').filter(|digit| *digit < COLOR_COUNT));
        Self(std::array::from_fn(|_| {
            digits.next().flatten().unwrap_or(DEFAULT_COLOR)
        }))
    }

    pub fn from_env() -> Self {
        Self::parse(&std::env::var("NNN_COLORS").unwrap_or_default())
    }

    pub fn foreground(&self, context: usize) -> u8 {
        FOREGROUND_BASE + self.0[context]
    }
}
