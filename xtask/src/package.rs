use std::path::Path;

use crate::release_info::asset_name;
use crate::{archive, checksum, choco_package, files, scoop_manifest, size, version};

const DIST: &str = "dist";
const LICENSE: &str = "LICENSE";

pub fn run() -> Result<(), String> {
    size::run()?;
    let version = version::current()?;
    let executable = files::read(size::BINARY)?;
    let license = files::read(LICENSE)?;

    let archive = archive::zip(&[("wnn.exe", &executable), (LICENSE, &license)])?;
    let sha256 = checksum::sha256_hex(&archive);
    let dist = Path::new(DIST);
    let archive_path = dist.join(asset_name(&version));
    files::write(&archive_path, &archive)?;
    files::write(archive_path.with_extension("zip.sha256"), &sha256)?;

    scoop_manifest::write(&dist.join("scoop"), &version, &sha256)?;
    choco_package::write(
        &dist.join("choco"),
        &version,
        &sha256,
        &executable,
        &license,
    )?;
    println!("packaged wnn {version} into {DIST}/ (sha256 {sha256})");
    Ok(())
}
