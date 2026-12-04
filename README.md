# wnn

A terminal file manager for Windows, written in Rust and modelled on
[nnn](https://github.com/jarun/nnn). nnn only targets Unix; wnn keeps its
keyboard-driven workflow and runs natively in Windows Terminal, PowerShell and
`cmd`. The original C sources live in `reference/` until the port is finished.

## Build and run

```powershell
cargo run --release -p wnn -- [DIR]
cargo xtask ci          # fmt, clippy (warnings denied), tests
```

## Keys

| Key | Action |
| --- | --- |
| `j` `k` / arrows, `PgUp` `PgDn`, `g` `G` | move |
| `Enter` `l` `Right` / `h` `Left` `Backspace` | open / parent |
| `~` `-` `\` | home / previous directory / drive root |
| `B`+digit, `b`+digit, `b`+letter | save bookmark / jump to bookmark / jump to drive |
| `1`-`4`, `Tab` | switch context (independent panes) |
| `/` | filter as you type (`Enter` keeps, `Esc` clears) |
| `Space` `a` `A` `Esc` | select / select all / invert / clear |
| `p` `v` | copy / move the selection into the current directory |
| `x` `r` `n` | delete (confirmed) / rename / new (end with `\` for a folder) |
| `o` `e` `!` | open with / edit (`%VISUAL%`, `%EDITOR%`, else notepad) / shell (`%WNN_SHELL%`, else `%COMSPEC%`) |
| `.` `d` `t` `T` `S` | hidden / details / sort mode / reverse / disk usage |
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

## Layout

| Crate | Responsibility |
| --- | --- |
| `entries` | directory listing, sorting, filtering, disk usage |
| `fileops` | copy, move, delete, rename, create |
| `opener` | default-app launch and foreground programs |
| `session` | terminal-independent state: contexts, selection, modes, actions |
| `tui` | keymap, rendering and the event loop (ratatui) |
| `wnn` | binary: argument parsing and shell integration |
