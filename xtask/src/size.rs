use std::fs;

use crate::shell::cargo_with_env;

const TARGET: &str = "x86_64-pc-windows-msvc";
const BINARY: &str = "target/x86_64-pc-windows-msvc/release/wnn.exe";
const RUSTFLAGS: &str =
    "-Zunstable-options -Cpanic=immediate-abort -Zlocation-detail=none -Zfmt-debug=none \
    -Clink-arg=/OPT:REF -Clink-arg=/OPT:ICF -Clink-arg=/MERGE:.rdata=.text \
    -Zmerge-functions=aliases -Zinline-mir=no -Cno-vectorize-loops -Cno-vectorize-slp \
    -Clink-arg=/MANIFEST:NO -Clink-arg=/INCREMENTAL:NO -Clink-arg=/DEBUG:NONE";

pub fn run() -> Result<(), String> {
    cargo_with_env(
        &[
            "+nightly",
            "build",
            "--release",
            "-p",
            "wnn",
            "--target",
            TARGET,
            "-Z",
            "build-std=std,panic_abort",
            "-Z",
            "build-std-features=optimize_for_size",
        ],
        &[("RUSTFLAGS", RUSTFLAGS)],
    )?;
    let bytes = fs::metadata(BINARY)
        .map_err(|error| format!("{BINARY}: {error}"))?
        .len();
    println!("{BINARY}: {bytes} bytes ({:.1} KiB)", bytes as f64 / 1024.0);
    Ok(())
}
