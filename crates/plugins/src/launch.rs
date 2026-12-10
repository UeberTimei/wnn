use std::env;
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};

use wnn_text::decimal;
use wnn_win32::{read_file, remove_file, write_file};

use crate::interpreter::command_line;
use crate::locate::locate;
use crate::reply::Reply;

/// What nnn hands a plugin: the hovered name, the directory and the selection.
#[derive(Debug, Clone, Copy)]
pub struct Invocation<'a> {
    pub hovered: Option<&'a str>,
    pub cwd: &'a Path,
    pub selection: &'a [PathBuf],
}

/// A plugin ready to run in the foreground; `finish` collects what it wrote to `$NNN_PIPE`.
#[derive(Debug)]
pub struct Launch {
    line: String,
    cwd: PathBuf,
    pipe: PathBuf,
    selection_file: PathBuf,
}

impl Launch {
    pub fn prepare(directory: &Path, plugin: &str, invocation: Invocation) -> io::Result<Self> {
        let line = match plugin.strip_prefix('!') {
            Some(command) => ["cmd /d /c ", command].concat(),
            None => scripted_line(directory, plugin, &invocation)?,
        };
        let launch = Self {
            line,
            cwd: invocation.cwd.to_path_buf(),
            pipe: scratch_file("pipe"),
            selection_file: scratch_file("sel"),
        };
        launch.publish(invocation.selection)?;
        Ok(launch)
    }

    pub fn command_line(&self) -> &str {
        &self.line
    }

    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    pub fn finish(self) -> Reply {
        let reply = read_file(&self.pipe)
            .map(|bytes| Reply::parse(std::str::from_utf8(&bytes).unwrap_or_default()))
            .unwrap_or_default();
        let _ = remove_file(&self.pipe);
        let _ = remove_file(&self.selection_file);
        reply
    }

    fn publish(&self, selection: &[PathBuf]) -> io::Result<()> {
        write_file(&self.pipe, b"")?;
        write_file(&self.selection_file, &selection_bytes(selection))?;
        env::set_var("NNN_PIPE", &self.pipe);
        env::set_var("NNN_SEL", &self.selection_file);
        Ok(())
    }
}

fn scripted_line(directory: &Path, plugin: &str, invocation: &Invocation) -> io::Result<String> {
    let script = locate(directory, plugin)?;
    let cwd = invocation.cwd.to_string_lossy();
    let arguments = [invocation.hovered.unwrap_or(""), cwd.as_ref()];
    Ok(command_line(&script, &arguments))
}

fn selection_bytes(selection: &[PathBuf]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for path in selection {
        bytes.extend_from_slice(path.as_os_str().as_encoded_bytes());
        bytes.push(0);
    }
    bytes
}

fn scratch_file(kind: &str) -> PathBuf {
    let name = ["nnn-", kind, ".", &decimal(u64::from(std::process::id()))].concat();
    wnn_text::join(&env::temp_dir(), OsStr::new(&name))
}
