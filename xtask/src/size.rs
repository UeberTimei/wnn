use std::fs;

use crate::shell::cargo_with_env;

const LIMIT_BYTES: u64 = 100 * 1024;
// Pinned: newer nightlies reject the target spec and change the binary size.
const TOOLCHAIN: &str = "+nightly-2026-10-30";
const TARGET: &str = "xtask/wnn-msvc.json";
pub const BINARY: &str = "target/wnn-msvc/release/wnn.exe";
const RUSTFLAGS: &str =
    "-Zunstable-options -Cpanic=immediate-abort -Zlocation-detail=none -Zfmt-debug=none \
    -Clink-arg=/OPT:REF -Clink-arg=/OPT:ICF=10 -Clink-arg=/EMITTOOLVERSIONINFO:NO -Clink-arg=/NOCOFFGRPINFO -Clink-arg=/MERGE:.rdata=.text -Clink-arg=/MERGE:.pdata=.data -Clink-arg=/IGNORE:4254 -Clink-arg=/ENTRY:entry -Clink-arg=vcruntime.lib -Clink-arg=ucrt.lib \
    -Zmerge-functions=aliases -Zinline-mir=no -Cllvm-args=-enable-gvn-memdep=false -Cllvm-args=-enable-load-pre=false -Cllvm-args=-enable-machine-outliner=always -Zcross-crate-inline-threshold=never -Cno-vectorize-loops -Cno-vectorize-slp \
    -Clink-arg=/MANIFEST:NO -Clink-arg=/INCREMENTAL:NO -Clink-arg=/DEBUG:NONE -Clink-arg=/FIXED -Clink-arg=/DYNAMICBASE:NO";

pub fn run() -> Result<(), String> {
    cargo_with_env(
        &[
            TOOLCHAIN,
            "build",
            "--release",
            "-p",
            "wnn",
            "--target",
            TARGET,
            "-Z",
            "build-std=std,panic_abort",
            "-Z",
            "json-target-spec",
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
