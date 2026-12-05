use std::fs;
use std::path::Path;

use wnn_plugins::plugin_directory;

const SCRIPTS: &str = "crates/plugins/scripts";

pub fn run() -> Result<(), String> {
    let target = plugin_directory();
    fs::create_dir_all(&target).map_err(|error| format!("{}: {error}", target.display()))?;
    let entries = fs::read_dir(SCRIPTS).map_err(|error| format!("{SCRIPTS}: {error}"))?;
    for entry in entries {
        let source = entry.map_err(|error| error.to_string())?.path();
        install(&source, &target)?;
    }
    Ok(())
}

fn install(source: &Path, target: &Path) -> Result<(), String> {
    let name = source.file_name().ok_or("script without a name")?;
    let destination = target.join(name);
    fs::copy(source, &destination).map_err(|error| format!("{}: {error}", source.display()))?;
    println!("installed {}", destination.display());
    Ok(())
}
