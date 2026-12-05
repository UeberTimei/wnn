use std::path::Path;

use crate::files;
use crate::release_info::{asset_url, AUTHOR, DESCRIPTION, LICENSE, REPOSITORY};

const NUSPEC: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2015/06/nuspec.xsd">
  <metadata>
    <id>wnn</id>
    <version>@VERSION@</version>
    <title>wnn</title>
    <authors>@AUTHOR@</authors>
    <projectUrl>@REPOSITORY@</projectUrl>
    <projectSourceUrl>@REPOSITORY@</projectSourceUrl>
    <bugTrackerUrl>@REPOSITORY@/issues</bugTrackerUrl>
    <licenseUrl>@REPOSITORY@/blob/v@VERSION@/LICENSE</licenseUrl>
    <requireLicenseAcceptance>false</requireLicenseAcceptance>
    <tags>file-manager terminal tui nnn cli</tags>
    <summary>@DESCRIPTION@</summary>
    <description>@DESCRIPTION@. Released under the @LICENSE@ license.</description>
  </metadata>
  <files>
    <file src="tools\**" target="tools" />
  </files>
</package>
"#;

const VERIFICATION: &str = "\
wnn.exe is built from the sources at @REPOSITORY@ and published in the
GitHub release v@VERSION@.

1. Download @URL@
2. Compute its SHA256 checksum; it must equal @HASH@
3. Extract wnn.exe; it must be identical to the one in this package.
";

pub fn render_nuspec(version: &str) -> String {
    fill(NUSPEC, version, "")
}

pub fn render_verification(version: &str, sha256: &str) -> String {
    fill(VERIFICATION, version, sha256)
}

fn fill(template: &str, version: &str, sha256: &str) -> String {
    template
        .replace("@VERSION@", version)
        .replace("@AUTHOR@", AUTHOR)
        .replace("@DESCRIPTION@", DESCRIPTION)
        .replace("@REPOSITORY@", REPOSITORY)
        .replace("@LICENSE@", LICENSE)
        .replace("@URL@", &asset_url(version))
        .replace("@HASH@", sha256)
}

pub fn write(
    directory: &Path,
    version: &str,
    sha256: &str,
    executable: &[u8],
    license: &[u8],
) -> Result<(), String> {
    let tools = directory.join("tools");
    files::write(directory.join("wnn.nuspec"), render_nuspec(version))?;
    files::write(tools.join("wnn.exe"), executable)?;
    files::write(tools.join("LICENSE.txt"), license)?;
    files::write(
        tools.join("VERIFICATION.txt"),
        render_verification(version, sha256),
    )
}
