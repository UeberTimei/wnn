use std::path::PathBuf;

#[cfg(windows)]
pub fn resolve_program(program: &str) -> PathBuf {
    use std::env;
    use std::path::Path;

    let path = Path::new(program);
    if path.components().count() > 1 || path.extension().is_some() {
        return path.to_path_buf();
    }
    let extensions = env::var("PATHEXT").unwrap_or_else(|_| ".EXE;.CMD;.BAT".to_string());
    let directories = env::var_os("PATH")
        .map(|paths| env::split_paths(&paths).collect::<Vec<_>>())
        .unwrap_or_default();
    directories
        .iter()
        .flat_map(|dir| {
            extensions
                .split(';')
                .map(move |extension| dir.join(format!("{program}{extension}")))
        })
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| path.to_path_buf())
}

#[cfg(not(windows))]
pub fn resolve_program(program: &str) -> PathBuf {
    PathBuf::from(program)
}
