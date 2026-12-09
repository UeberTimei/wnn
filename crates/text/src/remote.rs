const SSHFS_HOME: &str = r"\\sshfs\";
const SSHFS_ROOT: &str = r"\\sshfs.r\";

/// Maps `host[:dir]` onto its sshfs-win share; a UNC path is kept as typed.
pub fn remote_target(spec: &str) -> String {
    let spec = spec.trim();
    if spec.starts_with(r"\\") || spec.starts_with("//") {
        return spec.replace('/', "\\");
    }
    let (host, directory) = spec.split_once(':').unwrap_or((spec, ""));
    let prefix = if directory.starts_with('/') {
        SSHFS_ROOT
    } else {
        SSHFS_HOME
    };
    [
        prefix,
        host,
        "\\",
        &directory.trim_start_matches('/').replace('/', "\\"),
    ]
    .concat()
}
