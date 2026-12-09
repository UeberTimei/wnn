use std::path::Path;

use wnn_win32::read_prefix;

const SAMPLE_BYTES: usize = 512;

pub fn looks_like_text(path: &Path) -> bool {
    read_prefix(path, SAMPLE_BYTES).is_ok_and(|sample| !sample.contains(&0))
}
