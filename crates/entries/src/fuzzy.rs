use wnn_text::lowercase;

fn fold(symbol: char) -> char {
    if matches!(symbol, '_' | '-') {
        ' '
    } else {
        symbol
    }
}

pub fn fuzzy_matches(needle: &str, name: &str) -> bool {
    let (needle, name) = (lowercase(needle), lowercase(name));
    let mut wanted = needle.chars().map(fold).peekable();
    name.chars().map(fold).for_each(|symbol| {
        wanted.next_if_eq(&symbol);
    });
    wanted.peek().is_none()
}
