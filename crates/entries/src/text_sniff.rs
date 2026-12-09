use std::fs::File;
use std::io::Read;
use std::path::Path;

const SAMPLE_BYTES: u64 = 512;

pub fn looks_like_text(path: &Path) -> bool {
    let mut sample = Vec::new();
    File::open(path)
        .and_then(|file| file.take(SAMPLE_BYTES).read_to_end(&mut sample))
        .is_ok_and(|_| !sample.contains(&0))
}
