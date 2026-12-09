use std::path::PathBuf;

use crate::cli::{parse, Invocation, Options};

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|arg| arg.to_string()).collect()
}

fn run(start: Option<&str>, cd_file: Option<&str>) -> Invocation {
    Invocation::Run(Options {
        start: start.map(PathBuf::from),
        cd_file: cd_file.map(PathBuf::from),
        edit_text: false,
        pick: None,
    })
}

#[test]
fn no_arguments_start_in_the_current_directory() {
    assert_eq!(parse(args(&[]), None), Ok(run(None, None)));
}

#[test]
fn a_positional_argument_is_the_start_directory() {
    assert_eq!(
        parse(args(&["C:\\work"]), None),
        Ok(run(Some("C:\\work"), None))
    );
}

#[test]
fn cd_file_flag_overrides_the_environment_default() {
    let parsed = parse(
        args(&["--cd-file", "new.txt"]),
        Some(PathBuf::from("env.txt")),
    );
    assert_eq!(parsed, Ok(run(None, Some("new.txt"))));
}

#[test]
fn environment_default_is_used_without_the_flag() {
    let parsed = parse(args(&[]), Some(PathBuf::from("env.txt")));
    assert_eq!(parsed, Ok(run(None, Some("env.txt"))));
}

#[test]
fn help_and_version_short_circuit() {
    assert_eq!(parse(args(&["-h"]), None), Ok(Invocation::Help));
    assert_eq!(
        parse(args(&["x", "--version"]), None),
        Ok(Invocation::Version)
    );
}

#[test]
fn pick_flag_names_the_output_file() {
    let Ok(Invocation::Run(options)) = parse(args(&["--pick", "-"]), None) else {
        panic!("expected a run");
    };
    assert_eq!(options.pick, Some(PathBuf::from("-")));
}

#[test]
fn bad_input_is_reported() {
    assert!(parse(args(&["--cd-file"]), None).is_err());
    assert!(parse(args(&["--pick"]), None).is_err());
    assert!(parse(args(&["--nope"]), None).is_err());
    assert!(parse(args(&["a", "b"]), None).is_err());
}

#[test]
fn edit_text_flag_is_recognised() {
    let Ok(Invocation::Run(options)) = parse(args(&["-e"]), None) else {
        panic!("expected a run");
    };
    assert!(options.edit_text);
}
