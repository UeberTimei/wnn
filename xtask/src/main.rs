mod archive;
mod checksum;
mod choco_package;
mod ci;
mod files;
mod install_hooks;
mod install_plugins;
mod package;
mod release_info;
mod scoop_manifest;
mod shell;
mod show_version;
mod size;
mod version;

#[cfg(test)]
mod checksum_tests;
#[cfg(test)]
mod choco_package_tests;
#[cfg(test)]
mod scoop_manifest_tests;
#[cfg(test)]
mod version_tests;

use std::process::ExitCode;

fn main() -> ExitCode {
    let outcome = match std::env::args().nth(1).as_deref() {
        Some("ci") => ci::run(),
        Some("size") => size::run(),
        Some("package") => package::run(),
        Some("version") => show_version::run(),
        Some("install-hooks") => install_hooks::run(),
        Some("install-plugins") => install_plugins::run(),
        _ => Err(
            "usage: cargo xtask <ci|size|package|version|install-hooks|install-plugins>"
                .to_string(),
        ),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
