fn is_symbol(wanted: u8, actual: u8) -> bool {
    wanted == b'.' || wanted == actual
}

fn repeated(symbol: u8, rest: &[u8], text: &[u8], min: usize, max: usize) -> bool {
    let run = text
        .iter()
        .take(max)
        .take_while(|&&byte| is_symbol(symbol, byte))
        .count();
    (min..=run)
        .rev()
        .any(|count| matches_here(rest, &text[count..]))
}

fn matches_here(pattern: &[u8], text: &[u8]) -> bool {
    match pattern {
        [] => true,
        [b'$'] => text.is_empty(),
        [symbol, quantifier @ (b'*' | b'+' | b'?'), rest @ ..] => {
            let max = if *quantifier == b'?' { 1 } else { usize::MAX };
            repeated(*symbol, rest, text, usize::from(*quantifier == b'+'), max)
        }
        [symbol, rest @ ..] => text
            .split_first()
            .is_some_and(|(&byte, tail)| is_symbol(*symbol, byte) && matches_here(rest, tail)),
    }
}

pub fn regex_matches(pattern: &str, name: &str) -> bool {
    let (pattern, text) = (pattern.as_bytes(), name.as_bytes());
    match pattern.strip_prefix(b"^") {
        Some(anchored) => matches_here(anchored, text),
        None => (0..=text.len()).any(|start| matches_here(pattern, &text[start..])),
    }
}
