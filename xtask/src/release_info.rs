pub const DESCRIPTION: &str = "A Windows-first terminal file manager, a port of nnn";
pub const REPOSITORY: &str = "https://github.com/UeberTimei/wnn";
pub const AUTHOR: &str = "UeberTimei";
pub const LICENSE: &str = "BSD-2-Clause";

pub fn asset_name(version: &str) -> String {
    format!("wnn-{version}-x86_64-pc-windows-msvc.zip")
}

pub fn asset_url(version: &str) -> String {
    format!(
        "{REPOSITORY}/releases/download/v{version}/{}",
        asset_name(version)
    )
}
