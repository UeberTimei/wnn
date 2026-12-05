use std::env;
use std::io;
use std::path::PathBuf;

use wnn_opener::resolve_program;
use wnn_win32::is_file;

/// Plain scripts need a POSIX shell, which Windows only has through Git for Windows or similar.
pub fn posix_shell() -> io::Result<PathBuf> {
    let on_path = resolve_program("sh");
    let git =
        env::var_os("ProgramFiles").map(|files| PathBuf::from(files).join(r"Git\usr\bin\sh.exe"));
    std::iter::once(on_path)
        .chain(git)
        .find(|candidate| is_file(candidate))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "sh.exe not found (install Git for Windows)",
            )
        })
}
