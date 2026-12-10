$ErrorActionPreference = 'Stop'
$hovered, $directory = $args
$selected = @([IO.File]::ReadAllText($env:NNN_SEL) -split "`0" | Where-Object { $_ })
$paths = if ($selected) { $selected } else { @(Join-Path $directory $hovered) }
$name = if ($selected) { Split-Path $directory -Leaf } else { $hovered }
$archive = Join-Path $directory "$name.zip"

Compress-Archive -LiteralPath $paths -DestinationPath $archive -Force
Write-Host "Archive saved to $archive"
Read-Host 'Press Enter to continue'
