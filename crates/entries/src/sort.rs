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
    Extension,
}

impl SortMode {
    pub fn next(self) -> Self {
        match self {
            Self::Name => Self::Size,
            Self::Size => Self::Modified,
            Self::Modified => Self::Extension,
            Self::Extension => Self::Name,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Size => "size",
            Self::Modified => "time",
            Self::Extension => "ext",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sort {
    pub mode: SortMode,
    pub reverse: bool,
}

pub fn sort_entries(entries: &mut [Entry], sort: Sort) {
    entries.sort_by(|a, b| compare(a, b, sort));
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
