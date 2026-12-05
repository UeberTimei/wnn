use std::process::Command;

const HOOKS: &str = "xtask/hooks";

pub fn run() -> Result<(), String> {
    let status = Command::new("git")
        .args(["config", "core.hooksPath", HOOKS])
        .status()
        .map_err(|error| format!("git config: {error}"))?;
    status
        .success()
        .then(|| println!("git hooks now come from {HOOKS}"))
        .ok_or_else(|| "git config failed".to_string())
}
