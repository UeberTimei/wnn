use crate::files;

const MANIFEST: &str = "crates/wnn/Cargo.toml";

pub fn current() -> Result<String, String> {
    let manifest = String::from_utf8(files::read(MANIFEST)?).map_err(|error| error.to_string())?;
    parse(&manifest).ok_or_else(|| format!("{MANIFEST}: no package version"))
}

pub fn parse(manifest: &str) -> Option<String> {
    manifest.lines().find_map(|line| {
        line.strip_prefix("version = \"")?
            .strip_suffix('"')
            .map(str::to_string)
    })
}
