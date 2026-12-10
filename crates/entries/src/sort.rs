use std::cmp::Ordering;

use wnn_text::lowercase;

use crate::entry::Entry;
use crate::numeric::compare_names;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortMode {
    #[default]
    Name,
    Size,
    Modified,
    Accessed,
    Created,
    Extension,
}

const MODES: [(SortMode, &str); 6] = [
    (SortMode::Name, "name"),
    (SortMode::Size, "size"),
    (SortMode::Modified, "mtime"),
    (SortMode::Accessed, "atime"),
    (SortMode::Created, "ctime"),
    (SortMode::Extension, "ext"),
];

impl SortMode {
    pub fn next(self) -> Self {
        MODES[(self as usize + 1) % MODES.len()].0
    }

    pub fn label(self) -> &'static str {
        MODES[self as usize].1
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sort {
    pub mode: SortMode,
    pub reverse: bool,
}

pub fn sort_entries(entries: &mut [Entry], sort: Sort) {
    entries.sort_unstable_by(|a, b| compare(a, b, sort));
}

fn compare(a: &Entry, b: &Entry, sort: Sort) -> Ordering {
    b.is_dir()
        .cmp(&a.is_dir())
        .then_with(|| directional(by_mode(a, b, sort.mode), sort.reverse))
        .then_with(|| by_name(a, b))
}

fn directional(order: Ordering, reverse: bool) -> Ordering {
    if reverse {
        order.reverse()
    } else {
        order
    }
}

fn by_mode(a: &Entry, b: &Entry, mode: SortMode) -> Ordering {
    match mode {
        SortMode::Name => by_name(a, b),
        SortMode::Size => b.size.cmp(&a.size),
        SortMode::Modified => b.modified.cmp(&a.modified),
        SortMode::Accessed => b.accessed.cmp(&a.accessed),
        SortMode::Created => b.created.cmp(&a.created),
        SortMode::Extension => by_extension(a, b),
    }
}

fn by_name(a: &Entry, b: &Entry) -> Ordering {
    compare_names(&a.name, &b.name)
}

fn by_extension(a: &Entry, b: &Entry) -> Ordering {
    let lowered = |entry: &Entry| lowercase(entry.extension().unwrap_or_default());
    lowered(a).cmp(&lowered(b))
}
