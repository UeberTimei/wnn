use std::path::Path;

use crate::entry::Entry;
use crate::size_basis::SizeBasis;
use crate::usage_scan::UsageScan;

pub fn dir_size(root: &Path, basis: SizeBasis) -> u64 {
    UsageScan::start(vec![(0, root.to_path_buf())], basis)
        .step(usize::MAX)
        .first()
        .map_or(0, |&(_, size)| size)
}

pub fn apply_basis_to_files(entries: &mut [Entry], basis: SizeBasis) {
    entries
        .iter_mut()
        .filter(|entry| !entry.is_dir())
        .for_each(|entry| entry.size = basis.measure(entry.size));
}
