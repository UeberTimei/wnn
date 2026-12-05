use std::io;

use wnn_entries::{Sort, SortMode};

use crate::context::Context;

impl Context {
    pub fn toggle_hidden(&mut self) {
        self.keeping_focus(|context| context.show_hidden = !context.show_hidden);
    }

    pub fn toggle_detail(&mut self) {
        self.detail = !self.detail;
    }

    pub fn cycle_sort(&mut self) {
        self.sort_pinned = true;
        self.keeping_focus(|context| context.sort.mode = context.sort.mode.next());
    }

    pub fn toggle_reverse(&mut self) {
        self.sort_pinned = true;
        self.keeping_focus(|context| context.sort.reverse = !context.sort.reverse);
    }

    /// A directory listed in `NNN_ORDER` gets its own order until the user picks one by hand.
    pub(crate) fn apply_directory_order(&mut self) {
        if !self.sort_pinned && !self.usage {
            self.sort = self.orders.lookup(&self.cwd).unwrap_or_default();
        }
    }

    pub fn set_filter(&mut self, text: &str) {
        self.filter = text.to_string();
        self.cursor = 0;
        self.rebuild();
    }

    pub fn cycle_filter_mode(&mut self) {
        self.filter_mode = self.filter_mode.next();
        self.cursor = 0;
        self.rebuild();
    }

    /// Disk-usage mode sizes every directory recursively and orders by size.
    pub fn toggle_usage(&mut self) -> io::Result<()> {
        self.usage = !self.usage;
        self.sort = if self.usage {
            Sort {
                mode: SortMode::Size,
                reverse: false,
            }
        } else {
            Sort::default()
        };
        self.reload()
    }

    fn keeping_focus(&mut self, change: impl FnOnce(&mut Self)) {
        let focus = self.current().map(|entry| entry.name.clone());
        change(self);
        self.rebuild();
        if let Some(name) = focus {
            self.select_name(&name);
        }
    }
}
