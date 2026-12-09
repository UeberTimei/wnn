use std::path::{Path, PathBuf};

pub fn encode<'a>(paths: impl Iterator<Item = Option<&'a Path>>) -> String {
    paths.fold(String::new(), |mut text, path| {
        text.extend(path.map(|path| path.to_string_lossy()));
        text.push('\n');
        text
    })
}

pub fn decode(text: &str) -> Vec<Option<PathBuf>> {
    text.split('\n')
        .map(|line| (!line.is_empty()).then(|| PathBuf::from(line)))
        .collect()
}
