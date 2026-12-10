use crate::layouts::Handle;

#[link(name = "user32")]
extern "system" {
    pub(crate) fn OpenClipboard(owner: Handle) -> i32;
    pub(crate) fn EmptyClipboard() -> i32;
    pub(crate) fn SetClipboardData(format: u32, memory: Handle) -> Handle;
    pub(crate) fn GetClipboardData(format: u32) -> Handle;
    pub(crate) fn CloseClipboard() -> i32;
    pub(crate) fn LockWorkStation() -> i32;
}
