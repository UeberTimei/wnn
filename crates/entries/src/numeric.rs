use std::cmp::Ordering;

use wnn_text::lowercase;

/// nnn orders names that start with a number by that number, ahead of the rest.
pub(crate) fn compare_names(a: &str, b: &str) -> Ordering {
    match (leading_number(a), leading_number(b)) {
        (Some(left), Some(right)) if left != right => left.cmp(&right),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        _ => lowercase(a).cmp(&lowercase(b)),
    }
}

fn leading_number(name: &str) -> Option<u64> {
    let mut digits = name
        .trim_start()
        .bytes()
        .take_while(u8::is_ascii_digit)
        .peekable();
    digits.peek()?;
    Some(digits.fold(0u64, |number, digit| {
        number
            .saturating_mul(10)
            .saturating_add(u64::from(digit - b'0'))
    }))
}
