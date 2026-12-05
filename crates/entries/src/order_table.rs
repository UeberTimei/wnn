use std::env;
use std::path::Path;

use wnn_text::semicolon_items;

use crate::sort::{Sort, SortMode};

/// The `NNN_ORDER` table: `key:absolute-path` pairs separated by semicolons.
#[derive(Debug, Clone, Default)]
pub struct OrderTable {
    spec: String,
}

impl OrderTable {
    pub fn from_env() -> Self {
        Self::parse(&env::var("NNN_ORDER").unwrap_or_default())
    }

    pub fn parse(spec: &str) -> Self {
        Self {
            spec: spec.to_string(),
        }
    }

    pub fn lookup(&self, dir: &Path) -> Option<Sort> {
        let wanted = bare(dir.to_str()?);
        semicolon_items(&self.spec).find_map(|entry| {
            let [letter, b':', ..] = *entry.as_bytes() else {
                return None;
            };
            let matches = bare(&entry[2..]).eq_ignore_ascii_case(wanted);
            matches.then(|| sort_for(letter)).flatten()
        })
    }
}

fn bare(path: &str) -> &str {
    path.strip_suffix('\\').unwrap_or(path)
}

fn sort_for(letter: u8) -> Option<Sort> {
    let mode = match letter.to_ascii_lowercase() {
        b'c' => SortMode::Name,
        b's' => SortMode::Size,
        b't' => SortMode::Modified,
        b'e' => SortMode::Extension,
        _ => return None,
    };
    Some(Sort {
        mode,
        reverse: letter.is_ascii_uppercase() && letter != b'C',
    })
}
