# Builds the launcher and puts it together with the game program into dist\UltraPort.
#   scripts\build-launcher.ps1          the launcher and the folder
#   scripts\build-launcher.ps1 -Zip     also dist\UltraPort-Windows-x64.zip
# The English patch and the HD textures are not in it: scripts\build-extras.ps1 makes them, and the Extras page downloads them.
# The game programs must exist already: ps2-native-recomp\build\native-ufe3\ps2run.exe, native-rebirth\ps2run.exe
# and native-ufe2\ps2run.exe.
[CmdletBinding()]
param([switch]$Zip)
$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$engine = Join-Path $root 'ps2-native-recomp'
$game = Join-Path $engine 'build\native-ufe3'
$rebirth = Join-Path $engine 'build\native-rebirth'
$evolution2 = Join-Path $engine 'build\native-ufe2'
$dist = Join-Path $root 'dist\UltraPort'
$runtime = Join-Path $dist 'UltraPort.Runtime'
$target = Join-Path $root 'launcher\target'

foreach ($build in $game, $rebirth, $evolution2) {
    if (!(Test-Path -LiteralPath (Join-Path $build 'ps2run.exe'))) { throw "Build the game first: $build\ps2run.exe is missing (docs\BUILD.md)." }
}

# Cargo reads .cargo\config.toml (static C runtime) from the folder it runs in.
Push-Location (Join-Path $root 'launcher\ultraport')
try {
    & cargo +1.100.1 build --locked --release --bin ultraport --target-dir $target
    if ($LASTEXITCODE) { throw 'UltraPort launcher compilation failed.' }
} finally { Pop-Location }

$null = New-Item -ItemType Directory -Force $runtime
Copy-Item -LiteralPath (Join-Path $target 'release\ultraport.exe') -Destination (Join-Path $dist 'UltraPort.exe')
Copy-Item -LiteralPath (Join-Path $game 'ps2run.exe') -Destination (Join-Path $runtime 'UltraPort.Game.exe')
Copy-Item -LiteralPath (Join-Path $rebirth 'ps2run.exe') -Destination (Join-Path $runtime 'UltraPort.Game.Rebirth.exe')
Copy-Item -LiteralPath (Join-Path $evolution2 'ps2run.exe') -Destination (Join-Path $runtime 'UltraPort.Game.Evolution2.exe')
foreach ($file in 'SDL2.dll', 'dxcompiler.dll', 'dxil.dll') {
    Copy-Item -LiteralPath (Join-Path $game $file) -Destination $runtime
}
$null = New-Item -ItemType Directory -Force (Join-Path $runtime 'widescreen'), (Join-Path $runtime 'skip-intro'), (Join-Path $runtime 'buttons'), (Join-Path $runtime 'saves')
Copy-Item -Path (Join-Path $root 'patches\saves\*.ps2') -Destination (Join-Path $runtime 'saves')
Copy-Item -Path (Join-Path $root 'patches\buttons\*.bin') -Destination (Join-Path $runtime 'buttons')
Copy-Item -Path (Join-Path $root 'patches\widescreen\*.txt') -Destination (Join-Path $runtime 'widescreen')
Copy-Item -Path (Join-Path $root 'patches\skip-intro\*.txt') -Destination (Join-Path $runtime 'skip-intro')
# The English patch and the HD textures are downloads of their own (scripts\build-extras.ps1). Copies an older build left here go.
foreach ($extra in 'english', 'textures') {
    $old = Join-Path $runtime $extra
    if (Test-Path -LiteralPath $old) { Remove-Item -LiteralPath $old -Recurse }
}
foreach ($file in 'LICENSE', 'LICENSE-MIT.txt', 'NOTICE.txt') {
    Copy-Item -LiteralPath (Join-Path $engine $file) -Destination $runtime
}
Copy-Item -LiteralPath (Join-Path $root 'docs\QUICKSTART.md') -Destination $dist
if ($Zip) {
    $archive = Join-Path $root 'dist\UltraPort-Windows-x64.zip'
    if (Test-Path -LiteralPath $archive) { Remove-Item -LiteralPath $archive }
    Compress-Archive -Path (Join-Path $dist '*') -DestinationPath $archive
}
Get-ChildItem -Recurse -File $dist | ForEach-Object { '{0,8:N1} MB  {1}' -f ($_.Length / 1MB), $_.FullName.Substring($dist.Length + 1) }
