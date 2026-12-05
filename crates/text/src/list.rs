/// Items of a semicolon-separated environment list.
pub fn semicolon_items(list: &str) -> impl Iterator<Item = &str> {
    list.split(is_semicolon)
}

fn is_semicolon(character: char) -> bool {
    character == ';'
}
