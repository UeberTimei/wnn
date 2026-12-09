use crate::layouts::Handle;

#[repr(C)]
pub(crate) struct ShFileOp {
    pub window: Handle,
    pub function: u32,
    pub from: *const u16,
    pub to: *const u16,
    pub flags: u16,
    pub aborted: i32,
    pub mappings: Handle,
    pub title: *const u16,
}

#[link(name = "shell32")]
extern "system" {
    pub(crate) fn SHFileOperationW(operation: *mut ShFileOp) -> i32;
}
