use std::path::PathBuf;

use crate::paths::absolute_path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    ChangeDir(PathBuf),
    Open(PathBuf),
}

/// What a plugin asked for through `$NNN_PIPE`: `[-]<context><operation><path>`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reply {
    pub clear_selection: bool,
    pub context: Option<usize>,
    pub request: Option<Request>,
}

impl Reply {
    pub fn parse(text: &str) -> Self {
        let text = text.trim_end_matches(is_terminator);
        let (clear_selection, rest) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let mut symbols = rest.chars();
        let context = symbols.next().and_then(context_index);
        let operation = symbols.next();
        let request = operation.and_then(|operation| request(operation, symbols.as_str()));
        Self {
            clear_selection,
            context,
            request,
        }
    }
}

fn is_terminator(character: char) -> bool {
    matches!(character, '\r' | '\n' | '\0')
}

fn context_index(symbol: char) -> Option<usize> {
    symbol
        .to_digit(10)
        .and_then(|digit| (digit as usize).checked_sub(1))
}

fn request(operation: char, payload: &str) -> Option<Request> {
    let path = absolute_path(payload)?;
    match operation {
        'c' => Some(Request::ChangeDir(path)),
        'o' => Some(Request::Open(path)),
        _ => None,
    }
}
