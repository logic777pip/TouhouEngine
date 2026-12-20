# Fetch the source dependencies of the TH07/TH10 native cores.
# No Touhou game data is downloaded or copied here.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$tmp = Join-Path $env:TEMP 'touhou-engine-deps'
New-Item -ItemType Directory -Force -Path $tmp | Out-Null

function Get-Zip([string]$url, [string]$name) {
    $zip = Join-Path $tmp "$name.zip"
    if (-not (Test-Path $zip)) {
        curl.exe -L --fail --retry 5 --max-time 900 -o $zip $url
        if ($LASTEXITCODE -ne 0) { throw "download failed: $url" }
    }
    $out = Join-Path $tmp $name
    if (Test-Path $out) { Remove-Item -Recurse -Force $out }
    Expand-Archive -LiteralPath $zip -DestinationPath $out -Force
}

function Install-Tree([string]$source, [string]$dest) {
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    robocopy $source $dest /E /NFL /NDL /NJH /NJS /NP | Out-Null
    if ($LASTEXITCODE -ge 8) { throw "robocopy failed: $source -> $dest" }
}

Get-Zip 'https://codeload.github.com/libsdl-org/SDL/zip/refs/tags/release-3.4.22' 'SDL3'
Get-Zip 'https://codeload.github.com/libsdl-org/SDL_image/zip/refs/tags/release-3.4.10' 'SDL3_image'
Get-Zip 'https://codeload.github.com/libsdl-org/SDL_ttf/zip/refs/tags/release-3.2.2' 'SDL3_ttf'
Get-Zip 'https://codeload.github.com/libsdl-org/SDL/zip/refs/tags/release-2.32.10' 'SDL2'
Get-Zip 'https://codeload.github.com/freetype/freetype/zip/refs/tags/VER-2-13-3' 'freetype'

Install-Tree (Join-Path $tmp 'SDL3\SDL-release-3.4.22') (Join-Path $root 'cores\th07\vendored\SDL')
Install-Tree (Join-Path $tmp 'SDL3_image\SDL_image-release-3.4.10') (Join-Path $root 'cores\th07\vendored\SDL_image')
Install-Tree (Join-Path $tmp 'SDL3_ttf\SDL_ttf-release-3.2.2') (Join-Path $root 'cores\th07\vendored\SDL_ttf')
Install-Tree (Join-Path $tmp 'SDL2\SDL-release-2.32.10') (Join-Path $root 'cores\th10\third_party\SDL2')
Install-Tree (Join-Path $tmp 'freetype\freetype-VER-2-13-3') (Join-Path $root 'cores\th10\third_party\freetype')

Write-Host 'Dependencies installed. Run tools/cores/prepare-sdl2-java.ps1 to regenerate the renamed SDL2 Java/JNI glue.'
