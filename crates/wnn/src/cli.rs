use std::path::PathBuf;

pub const USAGE: &str = "\
usage: wnn [--cd-file FILE] [--pick FILE] [DIR]

  DIR              directory to start in, created if missing (default: current directory)
  --cd-file FILE   on Q or Ctrl+G, write the final directory to FILE
                   (default: $WNN_CD_FILE)
  -e, --edit-text  open text files in $VISUAL or $EDITOR
  --pick FILE      picker mode: opening a file writes its path (or the
                   selection) to FILE, or to stdout for `-`, and quits
  -h, --help       show this help
  -V, --version    show the version";

#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    pub start: Option<PathBuf>,
    pub cd_file: Option<PathBuf>,
    pub edit_text: bool,
    pub pick: Option<PathBuf>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Invocation {
    Run(Options),
    Help,
    Version,
}

pub fn parse(
    args: impl IntoIterator<Item = String>,
    default_cd_file: Option<PathBuf>,
) -> Result<Invocation, String> {
    let mut options = Options {
        start: None,
        cd_file: default_cd_file,
        edit_text: false,
        pick: None,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Invocation::Help),
            "-V" | "--version" => return Ok(Invocation::Version),
            "-e" | "--edit-text" => options.edit_text = true,
            "--cd-file" => {
                let file = args.next().ok_or("--cd-file needs a path")?;
                options.cd_file = Some(PathBuf::from(file));
            }
            "--pick" | "-p" => {
                let file = args.next().ok_or("--pick needs a path")?;
                options.pick = Some(PathBuf::from(file));
            }
            flag if flag.starts_with('-') => return Err(["unknown option: ", flag].concat()),
            _ if options.start.is_some() => return Err("only one directory allowed".into()),
            _ => options.start = Some(PathBuf::from(&arg)),
        }
    }
    Ok(Invocation::Run(options))
}
