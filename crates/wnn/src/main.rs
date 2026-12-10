#![cfg_attr(not(test), no_main)]
#![cfg_attr(test, allow(dead_code))]

mod cli;
mod exit;
mod launch;

#[cfg(test)]
mod cli_tests;
#[cfg(test)]
mod exit_tests;
#[cfg(test)]
mod launch_tests;

use std::io;
use std::path::PathBuf;

use cli::Invocation;
use wnn_text::describe_io;
use wnn_tui::{eprint_line, print_line};

/// Skipping std's runtime startup keeps the binary under its size cap.
#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn main(_argc: i32, _argv: *const *const u8) -> i32 {
    run()
}

#[cfg(not(test))]
#[no_mangle]
pub extern "system" fn entry() -> ! {
    wnn_win32::exit_process(run())
}

fn run() -> i32 {
    let cd_file = std::env::var_os("WNN_CD_FILE").map(PathBuf::from);
    match cli::parse(std::env::args().skip(1), cd_file) {
        Ok(Invocation::Run(options)) => finish(launch::run(&options)),
        Ok(Invocation::Help) => say(cli::USAGE),
        Ok(Invocation::Version) => say(concat!("wnn ", env!("CARGO_PKG_VERSION"))),
        Err(message) => fail(
            &[
                &message,
                "

",
                cli::USAGE,
            ]
            .concat(),
        ),
    }
}

const SUCCESS: i32 = 0;
const FAILURE: i32 = 1;

fn say(text: &str) -> i32 {
    let _ = print_line(text);
    SUCCESS
}

fn fail(message: &str) -> i32 {
    let _ = eprint_line(&["wnn: ", message].concat());
    FAILURE
}

fn finish(result: io::Result<()>) -> i32 {
    result.map_or_else(|error| fail(&describe_io(&error)), |()| SUCCESS)
}
