use std::iter::repeat_n;

const MAX_DIGITS: usize = 20;

pub fn decimal(value: u64) -> String {
    let mut text = String::new();
    push_decimal(&mut text, value);
    text
}

pub fn push_decimal(out: &mut String, value: u64) {
    push_zero_padded(out, value, 0);
}

pub fn push_zero_padded(out: &mut String, value: u64, width: usize) {
    let (buffer, start) = digits(value);
    let digits = &buffer[start..];
    out.extend(repeat_n('0', width.saturating_sub(digits.len())));
    out.extend(digits.iter().copied().map(char::from));
}

fn digits(mut value: u64) -> ([u8; MAX_DIGITS], usize) {
    let mut buffer = [b'0'; MAX_DIGITS];
    let mut start = MAX_DIGITS;
    loop {
        start -= 1;
        buffer[start] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            return (buffer, start);
        }
    }
}
