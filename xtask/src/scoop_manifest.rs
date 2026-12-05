use std::path::Path;

use crate::files;
use crate::release_info::{asset_url, DESCRIPTION, LICENSE, REPOSITORY};

const TEMPLATE: &str = r#"{
    "version": "@VERSION@",
    "description": "@DESCRIPTION@",
    "homepage": "@REPOSITORY@",
    "license": "@LICENSE@",
    "architecture": {
        "64bit": {
            "url": "@URL@",
            "hash": "@HASH@"
        }
    },
    "bin": "wnn.exe",
    "checkver": "github",
    "autoupdate": {
        "architecture": {
            "64bit": {
                "url": "@REPOSITORY@/releases/download/v$version/wnn-$version-x86_64-pc-windows-msvc.zip",
                "hash": {
                    "url": "$url.sha256"
                }
            }
        }
    }
}
"#;

pub fn render(version: &str, sha256: &str) -> String {
    TEMPLATE
        .replace("@VERSION@", version)
        .replace("@DESCRIPTION@", DESCRIPTION)
        .replace("@REPOSITORY@", REPOSITORY)
        .replace("@LICENSE@", LICENSE)
        .replace("@URL@", &asset_url(version))
        .replace("@HASH@", sha256)
}

pub fn write(directory: &Path, version: &str, sha256: &str) -> Result<(), String> {
    files::write(directory.join("wnn.json"), render(version, sha256))
}
