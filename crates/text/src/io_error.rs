use std::io::{self, ErrorKind};

use crate::decimal::decimal;

pub fn describe_io(error: &io::Error) -> String {
    match error.kind() {
        ErrorKind::NotFound => "not found".to_string(),
        ErrorKind::PermissionDenied => "permission denied".to_string(),
        ErrorKind::AlreadyExists => "already exists".to_string(),
        ErrorKind::InvalidInput => "invalid input".to_string(),
        ErrorKind::Unsupported => "not supported".to_string(),
        _ => os_code(error),
    }
}

fn os_code(error: &io::Error) -> String {
    error.raw_os_error().map_or_else(
        || "i/o error".to_string(),
        |code| ["os error ", &decimal(u64::from(code.unsigned_abs()))].concat(),
    )
}
