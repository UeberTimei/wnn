use std::io;
use std::path::{Path, PathBuf};

use wnn_entries::{
    apply_basis_to_files, filter_entries, read_dir, sort_entries, Entry, FilterMode, OrderTable,
    SizeBasis, Sort,
};
use wnn_win32::modified_stamp;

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
    pub(crate) icons: bool,
    pub(crate) usage: bool,
    pub(crate) basis: SizeBasis,
    pub(crate) scan_wanted: bool,
    stamp: Option<u64>,
    pub(crate) listed: Option<Vec<Entry>>,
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
            icons: false,
            usage: false,
            basis: SizeBasis::default(),
            scan_wanted: false,
            stamp: None,
            listed: None,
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

    pub fn icons(&self) -> bool {
        self.icons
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

    pub fn reload_if_changed(&mut self) -> io::Result<()> {
        if self.stamp.is_some() && self.stamp == modified_stamp(&self.cwd) {
            return Ok(());
        }
        self.reload()
    }

    pub(crate) fn load(&mut self, focus: Option<&str>) -> io::Result<()> {
        self.stamp = modified_stamp(&self.cwd);
        let mut raw = match &self.listed {
            Some(listed) => listed.clone(),
            None => read_dir(&self.cwd)?,
        };
        if self.usage {
            apply_basis_to_files(&mut raw, self.basis);
            raw.iter_mut()
                .filter(|entry| entry.is_dir())
                .for_each(|entry| entry.measuring = true);
            self.scan_wanted = raw.iter().any(|entry| entry.measuring);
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
