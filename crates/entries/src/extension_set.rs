pub(crate) fn contains(set: &str, extension: &str) -> bool {
    set.split(' ')
        .any(|known| known.eq_ignore_ascii_case(extension))
}
