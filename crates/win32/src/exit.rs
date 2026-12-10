use crate::kernel32::ExitProcess;

pub fn exit_process(code: i32) -> ! {
    unsafe { ExitProcess(code as u32) }
}
