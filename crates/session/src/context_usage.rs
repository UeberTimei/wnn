use std::io;
use std::path::PathBuf;

use wnn_entries::{SizeBasis, Sort, SortMode};

use crate::context::Context;

impl Context {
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

    pub fn cycle_basis(&mut self) -> io::Result<()> {
        self.basis = self.basis.next();
        if self.usage {
            self.reload()
        } else {
            Ok(())
        }
    }

    pub fn basis(&self) -> SizeBasis {
        self.basis
    }

    pub(crate) fn take_scan_request(&mut self) -> Option<(Vec<(usize, PathBuf)>, SizeBasis)> {
        let wanted = std::mem::take(&mut self.scan_wanted);
        wanted.then(|| {
            let dirs = (self.raw.iter().enumerate())
                .filter(|(_, entry)| entry.measuring)
                .map(|(index, entry)| (index, entry.path.clone()))
                .collect();
            (dirs, self.basis)
        })
    }

    pub(crate) fn apply_sizes(&mut self, sizes: Vec<(usize, u64)>) {
        if sizes.is_empty() {
            return;
        }
        self.keeping_focus(|context| {
            for (index, size) in sizes {
                if let Some(entry) = context.raw.get_mut(index) {
                    entry.size = size;
                    entry.measuring = false;
                }
            }
        });
    }
}
