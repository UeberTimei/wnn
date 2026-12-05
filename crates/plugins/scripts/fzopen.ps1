$ErrorActionPreference = 'Stop'
$here = if ($args.Count -ge 2 -and $args[1]) { $args[1] } else { (Get-Location).Path }
Set-Location -LiteralPath $here

$finder = Get-Command fzf, sk -CommandType Application -ErrorAction SilentlyContinue |
    Select-Object -First 1
if (-not $finder) { exit 1 }

$globalList = $env:GLOBAL_LIST
$fd = Get-Command fd -CommandType Application -ErrorAction SilentlyContinue

function Find-Files($root) {
    if ($fd) { & $fd.Source -t f . $root 2>$null }
    else { Get-ChildItem -LiteralPath $root -Recurse -File -ErrorAction SilentlyContinue |
        ForEach-Object { $_.FullName } }
}

if ($globalList -and (Test-Path -LiteralPath $globalList -PathType Leaf) -and
    (Get-Item -LiteralPath $globalList).Length -gt 0 -and
    (Split-Path -Parent (Resolve-Path -LiteralPath $globalList)) -eq $here) {
    $candidates = Get-Content -LiteralPath $globalList | ForEach-Object {
        if (Test-Path -LiteralPath $_ -PathType Container) { Find-Files $_ }
        elseif (Test-Path -LiteralPath $_ -PathType Leaf) { Find-Files (Split-Path -Parent $_) }
    }
    $entry = $candidates | & $finder.Source --delimiter '[\\/]' '--nth=-1' '--with-nth=-1'
}
else {
    $entry = Find-Files $here | & $finder.Source
}

$entry = @($entry)[0]
if (-not $entry) { exit 0 }

$full = [IO.Path]::GetFullPath([IO.Path]::Combine($here, $entry))
[IO.File]::WriteAllText($env:NNN_PIPE, "0o$full", (New-Object Text.UTF8Encoding($false)))
