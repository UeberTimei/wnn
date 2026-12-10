use wnn_win32::{lock_workstation, wait_input};

pub fn lock_when_idle() {
    let seconds = std::env::var("NNN_IDLE_TIMEOUT")
        .ok()
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|&seconds| seconds > 0);
    if let Some(seconds) = seconds {
        if !wait_input(seconds.saturating_mul(1000)) {
            lock_workstation();
        }
    }
}
