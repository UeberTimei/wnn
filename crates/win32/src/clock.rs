use std::ptr::null;

use crate::kernel32::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
use crate::layouts::SystemTime;

pub struct LocalTime {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
}

/// Converts FILETIME ticks to the local time zone; `None` for unknown (zero) or invalid ticks.
pub fn local_time(ticks: u64) -> Option<LocalTime> {
    if ticks == 0 {
        return None;
    }
    let (mut utc, mut local) = (SystemTime::default(), SystemTime::default());
    let converted = unsafe {
        FileTimeToSystemTime(&ticks, &mut utc) != 0
            && SystemTimeToTzSpecificLocalTime(null(), &utc, &mut local) != 0
    };
    converted.then_some(LocalTime {
        year: local.year,
        month: local.month,
        day: local.day,
        hour: local.hour,
        minute: local.minute,
    })
}
