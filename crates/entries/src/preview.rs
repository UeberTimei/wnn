use std::path::MAIN_SEPARATOR;

use wnn_win32::read_prefix;

use crate::entry::Entry;
use crate::listing::read_dir;

const SAMPLE_BYTES: usize = 4096;
const BINARY_NOTICE: &str = "(binary file)";
const UNREADABLE_NOTICE: &str = "(cannot read)";

impl Entry {
    pub fn preview(&self, limit: usize) -> Vec<String> {
        if self.is_dir() {
            directory_lines(self, limit)
        } else {
            text_lines(self, limit)
        }
    }
}

fn directory_lines(directory: &Entry, limit: usize) -> Vec<String> {
    read_dir(&directory.path).map_or_else(
        |_| vec![UNREADABLE_NOTICE.to_string()],
        |entries| {
            entries
                .iter()
                .take(limit)
                .map(|entry| {
                    let suffix = if entry.is_dir() { MAIN_SEPARATOR } else { ' ' };
                    [&*entry.name, &*suffix.to_string()].concat()
                })
                .collect()
        },
    )
}

fn text_lines(file: &Entry, limit: usize) -> Vec<String> {
    read_prefix(&file.path, SAMPLE_BYTES).map_or_else(
        |_| vec![UNREADABLE_NOTICE.to_string()],
        |bytes| {
            if bytes.contains(&0) {
                return vec![BINARY_NOTICE.to_string()];
            }
            let text = std::str::from_utf8(&bytes).unwrap_or_else(|error| {
                std::str::from_utf8(&bytes[..error.valid_up_to()]).unwrap_or_default()
            });
            text.lines().take(limit).map(str::to_string).collect()
        },
    )
}
