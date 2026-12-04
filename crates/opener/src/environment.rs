use std::env;

pub fn editor_line() -> String {
    first_set(&["VISUAL", "EDITOR"]).unwrap_or_else(|| fallback_editor().to_string())
}

pub fn shell_line() -> String {
    first_set(&["WNN_SHELL", platform_shell_variable()])
        .unwrap_or_else(|| fallback_shell().to_string())
}

fn first_set(names: &[&str]) -> Option<String> {
    names
        .iter()
        .filter_map(|name| env::var(name).ok())
        .find(|value| !value.trim().is_empty())
}

#[cfg(windows)]
fn platform_shell_variable() -> &'static str {
    "COMSPEC"
}

#[cfg(not(windows))]
fn platform_shell_variable() -> &'static str {
    "SHELL"
}

#[cfg(windows)]
fn fallback_editor() -> &'static str {
    "notepad"
}

#[cfg(not(windows))]
fn fallback_editor() -> &'static str {
    "vi"
}

#[cfg(windows)]
fn fallback_shell() -> &'static str {
    "cmd"
}

#[cfg(not(windows))]
fn fallback_shell() -> &'static str {
    "sh"
}
