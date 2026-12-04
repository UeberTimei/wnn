use std::io;
use std::path::Path;
use std::ptr::{null, null_mut};

use crate::handle::close;
use crate::kernel32::{CreateProcessW, WaitForSingleObject};
use crate::layouts::{ProcessInformation, StartupInfo};
use crate::wide::wide;

const INFINITE: u32 = u32::MAX;

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct Process(ProcessInformation);

impl Process {
    pub fn wait(&self) {
        unsafe { WaitForSingleObject(self.0.process, INFINITE) };
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        close(self.0.process);
        close(self.0.thread);
    }
}

/// Starts `command_line` with inherited handles, optionally inside `cwd`.
pub fn spawn(command_line: &str, cwd: Option<&Path>, flags: u32) -> io::Result<Process> {
    let mut line = wide(command_line);
    let directory = cwd.map(wide);
    let startup = startup_info();
    let mut info = ProcessInformation {
        process: 0,
        thread: 0,
        process_id: 0,
        thread_id: 0,
    };
    let created = unsafe {
        CreateProcessW(
            null(),
            line.as_mut_ptr(),
            null(),
            null(),
            1,
            flags,
            null(),
            directory.as_ref().map_or(null(), |text| text.as_ptr()),
            &startup,
            &mut info,
        )
    };
    (created != 0)
        .then(|| Process(info))
        .ok_or_else(io::Error::last_os_error)
}

fn startup_info() -> StartupInfo {
    StartupInfo {
        size: std::mem::size_of::<StartupInfo>() as u32,
        reserved: null_mut(),
        desktop: null_mut(),
        title: null_mut(),
        position: [0; 2],
        dimensions: [0; 2],
        console_chars: [0; 2],
        fill_attribute: 0,
        flags: 0,
        show_window: 0,
        reserved_len: 0,
        reserved_bytes: null_mut(),
        standard_handles: [0; 3],
    }
}
