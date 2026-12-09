use std::path::PathBuf;

use wnn_win32::{DirReader, Found, DIRECTORY, REPARSE_POINT};

use crate::size_basis::SizeBasis;

/// Sizes directories a slice of records at a time, so the caller keeps handling input between slices.
#[derive(Debug)]
pub struct UsageScan {
    queue: Vec<(usize, PathBuf)>,
    active: Option<Active>,
    basis: SizeBasis,
}

struct Active {
    tag: usize,
    total: u64,
    stack: Vec<PathBuf>,
    reading: Option<(PathBuf, DirReader)>,
}

impl std::fmt::Debug for Active {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Active")
    }
}

impl Active {
    fn new((tag, root): (usize, PathBuf)) -> Self {
        Self {
            tag,
            total: 0,
            stack: vec![root],
            reading: None,
        }
    }

    /// Does one unit of work: reads one record or opens the next directory. True once the root is done.
    fn work(&mut self, basis: SizeBasis) -> bool {
        if let Some((dir, reader)) = &mut self.reading {
            match reader.next() {
                Some(found) => absorb(found, dir, basis, &mut self.total, &mut self.stack),
                None => self.reading = None,
            }
            return false;
        }
        match self.stack.pop() {
            Some(dir) => {
                self.reading = DirReader::open(&dir).ok().map(|reader| (dir, reader));
                false
            }
            None => true,
        }
    }
}

fn absorb(
    found: Found,
    dir: &std::path::Path,
    basis: SizeBasis,
    total: &mut u64,
    stack: &mut Vec<PathBuf>,
) {
    if found.attributes & (DIRECTORY | REPARSE_POINT) == DIRECTORY {
        stack.push(wnn_text::join(dir, &found.name));
    } else {
        *total += basis.measure(found.size);
    }
}

impl UsageScan {
    pub fn start(mut dirs: Vec<(usize, PathBuf)>, basis: SizeBasis) -> Self {
        dirs.reverse();
        Self {
            queue: dirs,
            active: None,
            basis,
        }
    }

    pub fn is_running(&self) -> bool {
        self.active.is_some() || !self.queue.is_empty()
    }

    /// Does at most `records` units of work and returns the tag and size of each root finished meanwhile.
    pub fn step(&mut self, records: usize) -> Vec<(usize, u64)> {
        let mut finished = Vec::new();
        for _ in 0..records {
            if !self.is_running() {
                break;
            }
            finished.extend(self.advance());
        }
        finished
    }

    fn advance(&mut self) -> Option<(usize, u64)> {
        if self.active.is_none() {
            self.active = self.queue.pop().map(Active::new);
        }
        let basis = self.basis;
        let finished = self.active.as_mut()?.work(basis);
        finished
            .then(|| self.active.take())
            .flatten()
            .map(|done| (done.tag, done.total))
    }
}
