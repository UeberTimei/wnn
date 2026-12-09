$ErrorActionPreference = 'Stop'
$here = if ($args.Count -ge 2 -and $args[1]) { $args[1] } else { (Get-Location).Path }
$source = [IO.Path]::GetFullPath([IO.Path]::Combine($here, $args[0]))
$cache = Join-Path $env:TEMP 'wnn-thumbs'
New-Item -ItemType Directory -Force -Path $cache | Out-Null
$stamp = (Get-Item -LiteralPath $source).LastWriteTimeUtc.Ticks
$thumbnail = Join-Path $cache ("{0}-{1}.png" -f [IO.Path]::GetFileNameWithoutExtension($source), $stamp)

function Resize-Image {
    Add-Type -AssemblyName System.Drawing
    $image = [Drawing.Image]::FromFile($source)
    $scale = [Math]::Min(1.0, 512.0 / [Math]::Max($image.Width, $image.Height))
    $width = [Math]::Max(1, [int]($image.Width * $scale))
    $height = [Math]::Max(1, [int]($image.Height * $scale))
    $small = New-Object Drawing.Bitmap $width, $height
    $canvas = [Drawing.Graphics]::FromImage($small)
    $canvas.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $canvas.DrawImage($image, 0, 0, $width, $height)
    $canvas.Dispose()
    $small.Save($thumbnail, [Drawing.Imaging.ImageFormat]::Png)
    $small.Dispose()
    $image.Dispose()
}

function Invoke-Ffmpeg($filter, $extra) {
    $ffmpeg = Get-Command ffmpeg -CommandType Application -ErrorAction SilentlyContinue
    if (-not $ffmpeg) { throw 'ffmpeg is required for video and audio thumbnails' }
    & $ffmpeg.Source -y -loglevel error -i $source @extra -filter_complex $filter -frames:v 1 $thumbnail
}

if (-not (Test-Path -LiteralPath $thumbnail)) {
    switch -Regex ([IO.Path]::GetExtension($source).ToLowerInvariant()) {
        '^\.(png|jpe?g|gif|bmp|tiff?)$' { Resize-Image }
        '^\.(mp4|mkv|avi|mov|webm|wmv|flv)$' { Invoke-Ffmpeg 'thumbnail,scale=512:-1' @() }
        '^\.(mp3|flac|wav|ogg|m4a|opus|aac)$' { Invoke-Ffmpeg 'showwavespic=s=512x128' @() }
        default { throw 'not an image, video or audio file' }
    }
}
[IO.File]::WriteAllText($env:NNN_PIPE, "0o$thumbnail", (New-Object Text.UTF8Encoding($false)))
