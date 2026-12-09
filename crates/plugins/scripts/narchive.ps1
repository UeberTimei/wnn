$ErrorActionPreference = 'Stop'
$here = if ($args.Count -ge 2 -and $args[1]) { $args[1] } else { (Get-Location).Path }
Set-Location -LiteralPath $here
$tar = Get-Command tar -CommandType Application -ErrorAction Stop

function Get-Target { [IO.Path]::GetFullPath([IO.Path]::Combine($here, $args[0])) }

function Show-Menu {
    Write-Host 'a create   l list   x extract here   e extract to...   m mount (extract to temp)'
    (Read-Host 'archive action').Trim().ToLowerInvariant()
}

function Write-Reply($directory) {
    [IO.File]::WriteAllText($env:NNN_PIPE, "0c$directory", (New-Object Text.UTF8Encoding($false)))
}

$target = Get-Target
switch (Show-Menu) {
    'a' {
        $name = Read-Host 'archive name (.zip, .tar, .tar.gz)'
        & $tar.Source -a -c -f $name -- (Split-Path -Leaf $target)
    }
    'l' { & $tar.Source -t -f $target; Read-Host 'Press Enter to continue' }
    'x' { & $tar.Source -x -f $target -C $here }
    'e' {
        $destination = Read-Host 'extract to'
        New-Item -ItemType Directory -Force -Path $destination | Out-Null
        & $tar.Source -x -f $target -C $destination
        Write-Reply ([IO.Path]::GetFullPath([IO.Path]::Combine($here, $destination)))
    }
    'm' {
        $mount = Join-Path $env:TEMP ("wnn-mount-{0}" -f [IO.Path]::GetFileNameWithoutExtension($target))
        New-Item -ItemType Directory -Force -Path $mount | Out-Null
        & $tar.Source -x -f $target -C $mount
        Write-Reply $mount
    }
}
