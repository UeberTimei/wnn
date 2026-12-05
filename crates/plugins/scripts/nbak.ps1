$ErrorActionPreference = 'Stop'
$wnn = Join-Path $env:APPDATA 'wnn'
$plugins = Join-Path $wnn 'plugins'
$backups = Join-Path $wnn 'backups'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$archive = Join-Path $backups "wnn-config-$stamp.zip"
$environment = Join-Path $env:TEMP "nnn-env.$PID.txt"

New-Item -ItemType Directory -Force -Path $backups | Out-Null
$variables = @(Get-ChildItem Env: |
    Where-Object { $_.Name -like 'NNN_*' -or $_.Name -like 'WNN_*' } |
    ForEach-Object { "$($_.Name)=$($_.Value)" })
[IO.File]::WriteAllLines($environment, [string[]]$variables)

Compress-Archive -Path $plugins, $environment -DestinationPath $archive
Remove-Item $environment
Write-Host "Configuration saved to $archive"
Read-Host 'Press Enter to continue'
