use wnn_opener::quote_argument;

#[test]
fn plain_words_stay_bare() {
    assert_eq!(quote_argument("notepad"), "notepad");
}

#[test]
fn empty_argument_becomes_empty_quotes() {
    assert_eq!(quote_argument(""), "\"\"");
}

#[test]
fn spaces_are_wrapped_in_quotes() {
    assert_eq!(quote_argument("my file.txt"), "\"my file.txt\"");
}

#[test]
fn embedded_quotes_are_escaped() {
    assert_eq!(quote_argument("say \"hi\""), "\"say \\\"hi\\\"\"");
}

#[test]
fn trailing_backslashes_are_doubled_inside_quotes() {
    assert_eq!(quote_argument("C:\\my dir\\"), "\"C:\\my dir\\\\\"");
}

#[test]
fn backslashes_without_spaces_are_untouched() {
    assert_eq!(quote_argument("C:\\dir\\file"), "C:\\dir\\file");
}
