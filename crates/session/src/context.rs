use std::io;
use std::path::{Path, PathBuf};

use wnn_entries::{
    fill_dir_sizes, filter_entries, read_dir, sort_entries, Entry, FilterMode, OrderTable, Sort,
};

/// One directory pane: its listing, cursor, filter and view settings.
#[derive(Debug, Clone)]
pub struct Context {
    pub(crate) cwd: PathBuf,
    pub(crate) previous: Option<PathBuf>,
    pub(crate) raw: Vec<Entry>,
    pub(crate) view: Vec<Entry>,
    pub(crate) cursor: usize,
    pub(crate) offset: usize,
    pub(crate) filter: String,
    pub(crate) filter_mode: FilterMode,
    pub(crate) sort: Sort,
    pub(crate) sort_pinned: bool,
    pub(crate) orders: OrderTable,
    pub(crate) show_hidden: bool,
    pub(crate) detail: bool,
    pub(crate) usage: bool,
}

impl Context {
    pub fn open(cwd: PathBuf, orders: OrderTable) -> io::Result<Self> {
        let mut context = Self {
            cwd,
            previous: None,
            raw: Vec::new(),
            view: Vec::new(),
            cursor: 0,
            offset: 0,
            filter: String::new(),
            filter_mode: FilterMode::default(),
            sort: Sort::default(),
            sort_pinned: false,
            orders,
            show_hidden: false,
            detail: false,
            usage: false,
        };
        context.apply_directory_order();
        context.load(None)?;
        Ok(context)
    }

    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    pub fn entries(&self) -> &[Entry] {
        &self.view
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn offset(&self) -> usize {
        self.offset
    }

    pub fn filter(&self) -> &str {
        &self.filter
    }

    pub fn filter_mode(&self) -> FilterMode {
        self.filter_mode
    }

    pub fn sort(&self) -> Sort {
        self.sort
    }

    pub fn show_hidden(&self) -> bool {
        self.show_hidden
    }

    pub fn detail(&self) -> bool {
        self.detail
    }

    pub fn usage(&self) -> bool {
        self.usage
    }

    pub fn current(&self) -> Option<&Entry> {
        self.view.get(self.cursor)
    }

    pub fn reload(&mut self) -> io::Result<()> {
        let focus = self.current().map(|entry| entry.name.clone());
        self.load(focus.as_deref())
    }

    pub(crate) fn load(&mut self, focus: Option<&str>) -> io::Result<()> {
        let mut raw = read_dir(&self.cwd)?;
        if self.usage {
            fill_dir_sizes(&mut raw);
        }
        self.raw = raw;
        self.rebuild();
        if let Some(name) = focus {
            self.select_name(name);
        }
        Ok(())
    }

    pub(crate) fn rebuild(&mut self) {
        self.view = filter_entries(&self.raw, self.show_hidden, self.filter_mode, &self.filter);
        sort_entries(&mut self.view, self.sort);
        self.cursor = self.cursor.min(self.view.len().saturating_sub(1));
    }
}
