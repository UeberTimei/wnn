use std::path::PathBuf;

pub fn absolute_path(text: &str) -> Option<PathBuf> {
    let bytes = text.as_bytes();
    let on_drive = bytes.get(1) == Some(&b':') && matches!(bytes.get(2), Some(b'\\' | b'/'));
    let on_share = text.starts_with(r"\\") || text.starts_with("//");
    (on_drive || on_share).then(|| PathBuf::from(text))
}
