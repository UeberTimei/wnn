use std::ffi::c_void;

use crate::layouts::{
    FindData, Handle, InputRecord, Opaque, ProcessInformation, ScreenInfo, StartupInfo, SystemTime,
};

#[link(name = "kernel32")]
extern "system" {
    pub(crate) fn GetFileAttributesW(path: *const u16) -> u32;
    pub(crate) fn SetFileAttributesW(path: *const u16, attributes: u32) -> i32;
    pub(crate) fn CopyFileW(source: *const u16, target: *const u16, fail_if_exists: i32) -> i32;
    pub(crate) fn MoveFileExW(source: *const u16, target: *const u16, flags: u32) -> i32;
    pub(crate) fn CreateDirectoryW(path: *const u16, security: Opaque) -> i32;
    pub(crate) fn RemoveDirectoryW(path: *const u16) -> i32;
    pub(crate) fn DeleteFileW(path: *const u16) -> i32;
    pub(crate) fn CreateSymbolicLinkW(link: *const u16, target: *const u16, flags: u32) -> u8;
    pub(crate) fn GetFullPathNameW(
        path: *const u16,
        size: u32,
        buffer: *mut u16,
        part: *mut *mut u16,
    ) -> u32;

    pub(crate) fn CreateFileW(
        path: *const u16,
        access: u32,
        share: u32,
        security: Opaque,
        disposition: u32,
        flags: u32,
        template: Handle,
    ) -> Handle;
    pub(crate) fn WriteFile(
        handle: Handle,
        buffer: *const u8,
        length: u32,
        written: *mut u32,
        overlapped: *mut c_void,
    ) -> i32;
    pub(crate) fn ReadFile(
        handle: Handle,
        buffer: *mut u8,
        length: u32,
        read: *mut u32,
        overlapped: *mut c_void,
    ) -> i32;
    pub(crate) fn CloseHandle(handle: Handle) -> i32;
    pub(crate) fn GetFileTime(
        handle: Handle,
        created: *mut u64,
        accessed: *mut u64,
        written: *mut u64,
    ) -> i32;

    pub(crate) fn FindFirstFileW(pattern: *const u16, data: *mut FindData) -> Handle;
    pub(crate) fn FindNextFileW(handle: Handle, data: *mut FindData) -> i32;
    pub(crate) fn FindClose(handle: Handle) -> i32;

    pub(crate) fn CreateProcessW(
        application: *const u16,
        command_line: *mut u16,
        process_attributes: Opaque,
        thread_attributes: Opaque,
        inherit_handles: i32,
        flags: u32,
        environment: Opaque,
        current_directory: *const u16,
        startup: *const StartupInfo,
        info: *mut ProcessInformation,
    ) -> i32;
    pub(crate) fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;

    pub(crate) fn GetStdHandle(id: u32) -> Handle;
    pub(crate) fn SetStdHandle(id: u32, handle: Handle) -> i32;
    pub(crate) fn GetConsoleMode(handle: Handle, mode: *mut u32) -> i32;
    pub(crate) fn SetConsoleMode(handle: Handle, mode: u32) -> i32;
    pub(crate) fn ReadConsoleInputW(
        handle: Handle,
        records: *mut InputRecord,
        length: u32,
        read: *mut u32,
    ) -> i32;
    pub(crate) fn GetNumberOfConsoleInputEvents(handle: Handle, count: *mut u32) -> i32;
    pub(crate) fn GetConsoleScreenBufferInfo(handle: Handle, info: *mut ScreenInfo) -> i32;
    pub(crate) fn WriteConsoleW(
        handle: Handle,
        buffer: *const u16,
        length: u32,
        written: *mut u32,
        reserved: *mut c_void,
    ) -> i32;

    pub(crate) fn FileTimeToSystemTime(file_time: *const u64, utc: *mut SystemTime) -> i32;
    pub(crate) fn SystemTimeToTzSpecificLocalTime(
        zone: Opaque,
        utc: *const SystemTime,
        local: *mut SystemTime,
    ) -> i32;

    pub(crate) fn GlobalAlloc(flags: u32, bytes: usize) -> Handle;
    pub(crate) fn GlobalLock(memory: Handle) -> *mut c_void;
    pub(crate) fn GlobalUnlock(memory: Handle) -> i32;

    pub(crate) fn LCMapStringEx(
        locale: *const u16,
        flags: u32,
        source: *const u16,
        source_len: i32,
        destination: *mut u16,
        destination_len: i32,
        version: Opaque,
        reserved: Opaque,
        sort_handle: Handle,
    ) -> i32;
}
