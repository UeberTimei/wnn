use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::Mutex;

use tempfile::TempDir;
use wnn_opener::run_foreground;
use wnn_plugins::{Invocation, Launch, Reply, Request};

static SERIAL: Mutex<()> = Mutex::new(());

fn run(script: &str, selection: &[PathBuf]) -> (TempDir, Reply) {
    let _guard = SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let root = tempfile::tempdir().unwrap();
    let plugins = root.path().join("plugins");
    fs::create_dir(&plugins).unwrap();
    fs::write(plugins.join("probe.cmd"), script).unwrap();
    let invocation = Invocation {
        hovered: Some("my file.txt"),
        cwd: root.path(),
        selection,
    };
    let launch = Launch::prepare(&plugins, "probe", invocation).unwrap();
    run_foreground(launch.command_line(), None, launch.cwd()).unwrap();
    (root, launch.finish())
}

#[test]
fn cmd_plugin_receives_arguments_and_replies_through_the_pipe() {
    let script =
        "@echo off\r\n> \"%~dp0args.txt\" echo %~1\r\n<nul set /p =0c%~2> \"%NNN_PIPE%\"\r\n";
    let (root, reply) = run(script, &[]);
    let args = fs::read_to_string(root.path().join("plugins").join("args.txt")).unwrap();
    assert_eq!(args.trim(), "my file.txt");
    assert_eq!(
        reply.request,
        Some(Request::ChangeDir(root.path().to_path_buf()))
    );
}

#[test]
fn selection_file_holds_nul_separated_paths() {
    let script = "@echo off\r\ncopy /y \"%NNN_SEL%\" \"%~dp0sel.bin\" >nul\r\n";
    let selection = [PathBuf::from(r"C:\a"), PathBuf::from(r"C:\b c")];
    let (root, _) = run(script, &selection);
    let bytes = fs::read(root.path().join("plugins").join("sel.bin")).unwrap();
    assert_eq!(bytes, b"C:\\a\0C:\\b c\0");
}

#[test]
fn missing_plugin_is_reported() {
    let root = tempfile::tempdir().unwrap();
    let invocation = Invocation {
        hovered: None,
        cwd: root.path(),
        selection: &[],
    };
    let error = Launch::prepare(root.path(), "absent", invocation).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
}

#[test]
fn bang_entries_run_the_command_through_cmd_in_the_directory() {
    let _guard = SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let root = tempfile::tempdir().unwrap();
    let invocation = Invocation {
        hovered: None,
        cwd: root.path(),
        selection: &[],
    };
    let launch = Launch::prepare(root.path(), "!echo hi> out.txt", invocation).unwrap();
    run_foreground(launch.command_line(), None, launch.cwd()).unwrap();
    launch.finish();
    let written = fs::read_to_string(root.path().join("out.txt")).unwrap();
    assert_eq!(written.trim(), "hi");
}
