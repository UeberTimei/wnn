use std::iter::repeat_n;

pub fn command_line<'a>(arguments: impl IntoIterator<Item = &'a str>) -> String {
    arguments
        .into_iter()
        .map(quote_argument)
        .collect::<Vec<_>>()
        .join(" ")
}

fn needs_quotes(character: char) -> bool {
    matches!(character, ' ' | '\t' | '"')
}

pub fn quote_argument(argument: &str) -> String {
    if !argument.is_empty() && !argument.contains(needs_quotes) {
        return argument.to_string();
    }
    let mut quoted = String::from('"');
    let mut backslashes = 0;
    for character in argument.chars() {
        match character {
            '\\' => backslashes += 1,
            '"' => {
                quoted.extend(repeat_n('\\', backslashes * 2 + 1));
                quoted.push('"');
                backslashes = 0;
            }
            other => {
                quoted.extend(repeat_n('\\', backslashes));
                quoted.push(other);
                backslashes = 0;
            }
        }
    }
    quoted.extend(repeat_n('\\', backslashes * 2));
    quoted.push('"');
    quoted
}
