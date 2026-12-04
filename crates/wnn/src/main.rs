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
use wnn_text::describe_io;
use wnn_tui::{eprint_line, print_line};

fn main() -> ExitCode {
    let cd_file = std::env::var_os("WNN_CD_FILE").map(PathBuf::from);
    match cli::parse(std::env::args().skip(1), cd_file) {
        Ok(Invocation::Run(options)) => finish(launch::run(&options)),
        Ok(Invocation::Help) => say(cli::USAGE),
        Ok(Invocation::Version) => say(concat!("wnn ", env!("CARGO_PKG_VERSION"))),
        Err(message) => fail(&[&message, "\n\n", cli::USAGE].concat()),
    }
}

fn say(text: &str) -> ExitCode {
    let _ = print_line(text);
    ExitCode::SUCCESS
}

fn fail(message: &str) -> ExitCode {
    let _ = eprint_line(&["wnn: ", message].concat());
    ExitCode::FAILURE
}

fn finish(result: io::Result<()>) -> ExitCode {
    result.map_or_else(|error| fail(&describe_io(&error)), |()| ExitCode::SUCCESS)
}
