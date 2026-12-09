//! The only crate that touches `kernel32`: every `extern` lives in `kernel32.rs`
//! and the rest of the workspace sees safe functions only.

mod attributes;
mod case;
mod check;
mod clipboard;
mod clipboard_read;
mod clock;
mod console;
mod console_write;
mod exit;
mod file_ops;
mod find;
mod full_path;
mod handle;
mod kernel32;
mod layouts;
mod lock;
mod process;
mod shell32;
mod read_prefix;
mod send;
mod stamp;
mod stdin;
mod symlink;
mod trash;
mod user32;
mod wide;

pub use attributes::{
    attributes, exists, is_file, set_attributes, DIRECTORY, READONLY, REPARSE_POINT,
};
pub use case::lower_utf16;
pub use clipboard::set_clipboard_paths;
pub use clipboard_read::clipboard_text;
pub use clock::{local_time, LocalTime};
pub use console::{
    mode, pending_inputs, read_key_press, set_mode, wait_input, window_size, Stream,
};
pub use console_write::write;
pub use exit::exit_process;
pub use file_ops::{
    copy_file, create_dir, create_dir_all, create_new_file, move_path, read_file, remove_dir,
    remove_file, write_file,
};
pub use find::{find_all, find_one, DirReader, Found};
pub use full_path::full_path;
pub use layouts::KeyRecord;
pub use lock::lock_workstation;
pub use process::{spawn, Process, CREATE_NO_WINDOW};
pub use read_prefix::read_prefix;
pub use send::send_to_existing;
pub use stamp::modified_stamp;
pub use stdin::take_piped_stdin;
pub use symlink::symlink;
pub use trash::trash;
