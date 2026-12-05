mod ci;
mod install_plugins;
mod shell;
mod size;

use std::process::ExitCode;

fn main() -> ExitCode {
    let outcome = match std::env::args().nth(1).as_deref() {
        Some("ci") => ci::run(),
        Some("size") => size::run(),
        Some("install-plugins") => install_plugins::run(),
        _ => Err("usage: cargo xtask <ci|size|install-plugins>".to_string()),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
