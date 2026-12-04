use std::process::Command;

pub fn cargo(args: &[&str]) -> Result<(), String> {
    cargo_with_env(args, &[])
}

pub fn cargo_with_env(args: &[&str], env: &[(&str, &str)]) -> Result<(), String> {
    let command = format!("cargo {}", args.join(" "));
    let status = Command::new("cargo")
        .args(args)
        .envs(env.iter().copied())
        .status()
        .map_err(|error| format!("{command}: {error}"))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("{command} failed"))
}
