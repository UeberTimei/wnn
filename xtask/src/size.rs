use std::fs;

use crate::shell::cargo_with_env;

const LIMIT_BYTES: u64 = 100 * 1024;
const TARGET: &str = "x86_64-pc-windows-msvc";
pub const BINARY: &str = "target/x86_64-pc-windows-msvc/release/wnn.exe";
const RUSTFLAGS: &str =
    "-Zunstable-options -Cpanic=immediate-abort -Zlocation-detail=none -Zfmt-debug=none \
    -Clink-arg=/OPT:REF -Clink-arg=/OPT:ICF=10 -Clink-arg=/EMITTOOLVERSIONINFO:NO -Clink-arg=/NOCOFFGRPINFO -Clink-arg=/MERGE:.rdata=.text \
    -Zmerge-functions=aliases -Zinline-mir=no -Cno-vectorize-loops -Cno-vectorize-slp \
    -Clink-arg=/MANIFEST:NO -Clink-arg=/INCREMENTAL:NO -Clink-arg=/DEBUG:NONE -Clink-arg=/FIXED -Clink-arg=/DYNAMICBASE:NO";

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
    if bytes > LIMIT_BYTES {
        return Err(format!(
            "binary exceeds the {} KiB limit",
            LIMIT_BYTES / 1024
        ));
    }
    Ok(())
}
