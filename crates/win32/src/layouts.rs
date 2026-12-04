use std::ffi::c_void;

pub(crate) type Handle = isize;

pub(crate) const NAME_CAPACITY: usize = 260;

#[repr(C)]
pub(crate) struct FindData {
    pub attributes: u32,
    pub _created: [u32; 2],
    pub _accessed: [u32; 2],
    pub written: [u32; 2],
    pub size_high: u32,
    pub size_low: u32,
    pub _reparse_tag: u32,
    pub _reserved: u32,
    pub name: [u16; NAME_CAPACITY],
    pub _alternate: [u16; 14],
}

#[repr(C)]
pub(crate) struct StartupInfo {
    pub size: u32,
    pub reserved: *mut u16,
    pub desktop: *mut u16,
    pub title: *mut u16,
    pub position: [u32; 2],
    pub dimensions: [u32; 2],
    pub console_chars: [u32; 2],
    pub fill_attribute: u32,
    pub flags: u32,
    pub show_window: u16,
    pub reserved_len: u16,
    pub reserved_bytes: *mut u8,
    pub standard_handles: [Handle; 3],
}

#[repr(C)]
pub(crate) struct ProcessInformation {
    pub process: Handle,
    pub thread: Handle,
    pub process_id: u32,
    pub thread_id: u32,
}

/// One console key event as the OS reports it.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct KeyRecord {
    pub key_down: i32,
    pub _repeat: u16,
    pub virtual_key: u16,
    pub _scan: u16,
    pub unicode: u16,
    pub control_state: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct InputRecord {
    pub event_type: u16,
    pub _padding: u16,
    pub key: KeyRecord,
}

#[repr(C)]
#[derive(Default)]
pub(crate) struct ScreenInfo {
    pub _size_and_cursor: [i16; 4],
    pub _attributes: u16,
    pub window: [i16; 4],
    pub _maximum: [i16; 2],
}

#[repr(C)]
#[derive(Default)]
pub(crate) struct SystemTime {
    pub year: u16,
    pub month: u16,
    pub _day_of_week: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub _second: u16,
    pub _milliseconds: u16,
}

pub(crate) type Opaque = *const c_void;
