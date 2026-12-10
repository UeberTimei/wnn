use wnn_win32::{lock_workstation, wait_input};

pub fn lock_when_idle() {
    let seconds = std::env::var("NNN_IDLE_TIMEOUT")
        .unwrap_or_default()
        .bytes()
        .fold(0u32, |total, digit| {
            total
                .saturating_mul(10)
                .saturating_add(u32::from(digit & 15))
        });
    if seconds > 0 && !wait_input(seconds.saturating_mul(1000)) {
        lock_workstation();
    }
}
