mod cli;
mod exit;
mod launch;

#[cfg(test)]
mod cli_tests;
#[cfg(test)]
mod exit_tests;

use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

use cli::Invocation;

fn main() -> ExitCode {
    let cd_file = std::env::var_os("WNN_CD_FILE").map(PathBuf::from);
    match cli::parse(std::env::args().skip(1), cd_file) {
        Ok(Invocation::Run(options)) => finish(launch::run(&options)),
        Ok(Invocation::Help) => say(cli::USAGE),
        Ok(Invocation::Version) => say(concat!("wnn ", env!("CARGO_PKG_VERSION"))),
        Err(message) => {
            eprintln!("wnn: {message}\n\n{}", cli::USAGE);
            ExitCode::FAILURE
        }
    }
}

fn say(text: &str) -> ExitCode {
    println!("{text}");
    ExitCode::SUCCESS
}

fn finish(result: io::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("wnn: {error}");
            ExitCode::FAILURE
        }
    }
}
