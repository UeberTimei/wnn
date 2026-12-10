use crate::user32::LockWorkStation;

pub fn lock_workstation() {
    unsafe { LockWorkStation() };
}
