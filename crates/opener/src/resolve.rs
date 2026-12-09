use std::env;
use std::path::{Path, PathBuf};

use wnn_text::semicolon_items;
use wnn_win32::is_file;

pub fn resolve_program(program: &str) -> PathBuf {
    let path = Path::new(program);
    if program.contains(['\\', '/', ':']) || wnn_text::split_extension(program).1.is_some() {
        return path.to_path_buf();
    }
    let extensions = env::var("PATHEXT").unwrap_or_else(|_| ".EXE;.CMD;.BAT".to_string());
    let directories = env::var_os("PATH")
        .map(|paths| env::split_paths(&paths).collect::<Vec<_>>())
        .unwrap_or_default();
    let found = directories
        .iter()
        .flat_map(|dir| {
            semicolon_items(&extensions)
                .map(move |extension| wnn_text::join(dir, [program, extension].concat()))
        })
        .find(|candidate| is_file(candidate));
    found.unwrap_or_else(|| path.to_path_buf())
}
