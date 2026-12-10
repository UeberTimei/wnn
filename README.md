# wnn

A port of [nnn](https://github.com/jarun/nnn) to Windows, written in Rust.
nnn only targets Unix. wnn brings its features to PowerShell
and `cmd`.

## Build and run

```powershell
cargo run --release -p wnn -- [DIR]
cargo xtask ci          # fmt, clippy (warnings denied), tests
```

## Install

```powershell
winget install UeberTimaeus.wnn

scoop bucket add wnn https://github.com/UeberTimei/scoop-wnn
scoop install wnn

choco install wnn
```

## Port status

`[x]` ported, `[ ]` still to port. Partly ported items stay unchecked, with the
missing part noted.

### Quality
- [x] Privacy-aware (no user data is collected)
- [x] Static analysis integrated (clippy with warnings denied in CI)

### Frugal
- [x] Tiny binary: ~100 KiB (capped at 100 KiB by `cargo xtask ci`) with `cargo xtask size`, which needs nightly for `build-std`; a plain release build is about 310 KiB
- [x] Works with 8 colors (and 256 colors); only the eight basic SGR colors and attributes are used
- [x] Disk-IO sensitive; switching contexts rereads a directory only when its last-write stamp changed
- [x] Minimizes screen refresh with fast line redraws (only rows that changed since the last frame are sent)
- [x] 1-column mode for smaller terminals (terminals narrower than 50 columns show names only)
- [x] Hackable: compile in/out features and dependencies (`--no-default-features` builds without plugins)

### Portable
- [x] Language-agnostic plugins (`NNN_PLUG`, `;` then a key; see Plugins)
- [x] Single binary available (no need to install)
- [x] Minimal library deps, easy to compile
- [x] No config file, sensible defaults
- [x] Plugin to backup configuration (`nbak.ps1`, zips plugins and `NNN_*` into `%APPDATA%\wnn\backups`)
- [x] Unicode support (wide and combining characters)

### Modes
- [x] Light (default) and detail mode
- [x] Disk usage analyzer (block/apparent sizes with `D`, computed in slices so the UI stays responsive)
- [x] File picker mode (`--pick FILE`, `-` for stdout) and (neo)vim plugin (`crates/wnn/contrib/wnn.vim`)

### Navigation
- [x] Filter with automatic dir entry on unique match
- [x] Type-to-nav (turbo navigation/always filter) mode
- [x] Jump to an entry with visible relative offset
- [x] Contexts with custom colors
- [x] Sessions, bookmarks, mark and visit a dir
- [x] Remote mounts
- [x] Familiar shortcuts (arrows, `~`, `-`, `@`)
- [x] `cd` on quit (shell integration)
- [x] Proceed to next file on file open and selection

### Search
- [x] Instant filtering with search-as-you-type (substring)
- [x] Fuzzy and regex filters (`/` inside the filter prompt cycles str, fzy, reg)
- [x] Subtree search plugin to open or edit files (`fzopen.ps1`, needs `fzf` or `sk`; picker mode is not supported)

### Sort
- [x] Ordered pure numeric names by default
- [x] Case-insensitive (natural) sort
- [x] By name, access/change/mod time, size, extension; Windows has no inode change time, so ctime uses the creation time
- [x] Reverse sort
- [x] Directory-specific ordering (`NNN_ORDER`, keys c/s/t/e, uppercase reverses)

### Mimes
- [x] Built-in previewer for directory and text files
- [x] FIFO-based previewer plugins
- [x] Open with the default app or a custom opener
- [x] File-specific colors (directories, symlinks, executables, hidden files)
- [x] Icons and emojis
- [x] Plugin for image, video and audio thumbnails
- [x] Create, list, extract (to), mount archives
- [x] Option to open all text files in `$EDITOR`

### Convenience
- [x] Detailed file stats (`f` shows size, attributes and timestamps; `d` toggles the detail columns; mime type is not shown)
- [x] Run plugins and custom commands with hotkeys (`NNN_PLUG`, including `!command` entries)
- [x] Trash utility integration (set `NNN_TRASH` and confirmed deletes go to the Recycle Bin)
- [x] Cross-dir file/all/range selection (the selection persists across directories; `m` selects a range)
- [x] Create (with parents), rename, duplicate files and dirs
- [x] Create new file or directory (tree) on startup
- [x] Batch renamer for selection or dir (`E` edits the names in `$EDITOR`)
- [x] List input stream of file paths from stdin (`find ... | wnn` lists them as a flat pane; entering a directory leaves the list)
- [x] Copy (as), move (as), delete, archive, link selection (`Y`/`V` copy/move as, `L` link, `nzip` plugin)
- [x] Copy, move paths in system clipboard to current dir (`p` or `v` with nothing selected uses the clipboard)
- [x] Dir updates, notification on `cp`, `mv`, `rm` completion
- [x] Copy file paths to system clipboard on select
- [x] Launch apps, run commands, spawn a shell; toggle exe has no Windows equivalent because files carry no executable bit
- [x] Access context paths/files at prompt or spawned shell (`%nnn%` holds the hovered path)
- [x] Lock terminal after configurable idle timeout (`NNN_IDLE_TIMEOUT` seconds locks the Windows session)
- [x] Capture and show output of a program in help screen (`NNN_HELP` runs before the key list and waits for a key)
- [ ] Basic support for screen readers and braille displays

## Keys

| Key | Action |
| --- | --- |
| `j` `k` / arrows, `PgUp` `PgDn`, `g` `G` | move |
| `Enter` `l` `Right` / `h` `Left` `Backspace` | open / parent |
| `~` `-` `\` | home / previous directory / drive root |
| `B`+digit, `b`+digit, `b`+letter | save bookmark / jump to bookmark / jump to drive |
| `1`-`4`, `Tab` | switch context |
| `/` | filter as you type (`Left`/`Right` move the cursor, `Enter` keeps, `Esc` clears) |
| `Space` `m` `a` `A` `Esc` | select / select range / select all / invert / clear |
| `p` `v` | copy / move the selection into the current directory |
| `x` `r` `E` `n` `c` | delete (confirmed) / rename / batch rename / new (end with `\` for a folder) / duplicate |
| `o` `e` `!` | open with / edit (`%VISUAL%`, `%EDITOR%`, else notepad) / shell (`%WNN_SHELL%`, else `%COMSPEC%`) |
| `.` `d` `t` `T` `S` `D` | hidden / details / sort mode / reverse / disk usage / apparent or block sizes |
| `?` `q` | help / quit |
| `Q` `Ctrl+G` | quit and `cd` (see below) |

## Changing the shell directory on exit

A program cannot change its parent shell's directory, so wnn writes the final
directory to the file named by `--cd-file` or `%WNN_CD_FILE%` when you quit with
`Q` or `Ctrl+G`. For PowerShell, add to `$PROFILE`:

```powershell
function n {
    $env:WNN_CD_FILE = Join-Path $env:TEMP 'wnn.cd'
    wnn.exe @args
    if (Test-Path $env:WNN_CD_FILE) {
        Set-Location (Get-Content $env:WNN_CD_FILE -Raw)
        Remove-Item $env:WNN_CD_FILE
    }
}
```

## Picker mode

`wnn --pick FILE` turns wnn into a file chooser: opening a file (or `Enter` with a selection) writes the chosen paths, one per line, to `FILE` and quits. Use `-` as `FILE` to print them to stdout. `q` quits without choosing.

For (neo)vim, copy `crates/wnn/contrib/wnn.vim` into a `plugin` directory on your `runtimepath` and run `:Wnn [dir]`. The picked files open in the editor; set `g:wnn_command` when `wnn` is not on `PATH`.

## Layout

| Crate | Responsibility |
| --- | --- |
| `entries` | directory listing, sorting, filtering, disk usage |
| `fileops` | copy, move, delete, rename, create |
| `plugins` | nnn-compatible plugin lookup, launch and `NNN_PIPE` replies |
| `opener` | default-app launch and foreground programs |
| `session` | terminal-independent state: contexts, selection, modes, actions |
| `tui` | keymap, own console layer, rendering and the event loop |
| `text` | number, padding and case helpers without `core::fmt` |
| `win32` | the only crate with `unsafe`: every kernel32 call behind safe functions |
| `wnn` | binary: argument parsing and shell integration |

## Plugins

wnn speaks nnn's plugin protocol, so scripts written for nnn work when they do not need Unix tools.

- Plugins live in `%APPDATA%\wnn\plugins`.
- Bind keys with `NNN_PLUG`, for example `set NNN_PLUG=f:finder;o:fzopen`, then press `;` and the key.
- A plugin receives the hovered name as `%1` and the directory as `%2`. The selection is in the NUL-separated file `%NNN_SEL%`.
- A plugin replies by writing `[-]<context><op><path>` to `%NNN_PIPE%`. Operations `c` (change directory) and `o` (open file) are supported.
- `.exe` runs directly, `.ps1` through PowerShell, and everything else through `cmd`, so `.cmd`, `.bat` and anything with a file association (`.py`, ...) work. POSIX `sh` scripts and `/c/dir` style paths are not supported; reply paths must be Windows paths.
- `!command` entries run through `cmd` in the current directory. The `l` and `p` operations are not supported.

Bundled plugins live in `crates/plugins/scripts`; `cargo xtask install-plugins` copies them into the plugin directory. Bind `nbak` with `set NNN_PLUG=b:nbak` and `fzopen` (fuzzy find in the subtree, needs `fzf` or `sk` on `PATH`) with `set NNN_PLUG=o:fzopen`. `nzip` zips the selection (or the hovered entry) into the current directory (`set NNN_PLUG=z:nzip`); `narchive` is the archive menu (create, list, extract).
