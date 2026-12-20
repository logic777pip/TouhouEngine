# Rename SDL2's Java glue so it can coexist with SDL3's org.libsdl.app glue
# in the one universal APK. Run after replacing third_party/SDL2.
$ErrorActionPreference = 'Stop'
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$sdl2 = Join-Path $root 'cores\th10\third_party\SDL2'
$src = Join-Path $sdl2 'android-project\app\src\main\java\org\libsdl\app'
$dst = Join-Path $root 'cores\th10\sdl-java\com\zun\th10\sdl'
if (-not (Test-Path $src)) { throw "SDL2 Java glue missing: $src" }

if (Test-Path $dst) { Remove-Item -Recurse -Force $dst }
New-Item -ItemType Directory -Force -Path $dst | Out-Null
Copy-Item -Path (Join-Path $src '*') -Destination $dst -Force
Get-ChildItem -LiteralPath $dst -Filter '*.java' | ForEach-Object {
    $text = Get-Content -LiteralPath $_.FullName -Raw
    $text = $text -replace 'org\.libsdl\.app', 'com.zun.th10.sdl'
    [System.IO.File]::WriteAllText($_.FullName, $text, $utf8NoBom)
}

$sources = Get-ChildItem -LiteralPath $sdl2 -Recurse -File -Include '*.c', '*.cc', '*.cpp', '*.h' |
    Select-String -Pattern 'org_libsdl_app|org/libsdl/app' -List |
    Select-Object -ExpandProperty Path
foreach ($path in $sources) {
    $text = Get-Content -LiteralPath $path -Raw
    $text = $text -replace 'org_libsdl_app', 'com_zun_th10_sdl'
    $text = $text -replace 'org/libsdl/app', 'com/zun/th10/sdl'
    [System.IO.File]::WriteAllText($path, $text, $utf8NoBom)
}
Write-Host "Renamed $($sources.Count) SDL2 native files and the Java glue."
