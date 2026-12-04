use wnn_text::lowercase;

#[test]
fn lowercases_ascii() {
    assert_eq!(lowercase("ReadMe.TXT"), "readme.txt");
}

#[test]
fn lowercases_cyrillic() {
    assert_eq!(lowercase("Файл.ТХТ"), "файл.тхт");
}

#[test]
fn keeps_empty_text() {
    assert_eq!(lowercase(""), "");
}
