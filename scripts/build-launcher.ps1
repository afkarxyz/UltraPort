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
# CARGO_ENCODED_RUSTFLAGS takes the place of the flags in that file, so they are repeated here. The remap keeps the name of the person who
# builds out of the program: panic messages hold the paths of the packages' sources.
$cargoHome = $env:CARGO_HOME ? $env:CARGO_HOME : (Join-Path $env:USERPROFILE '.cargo')
$rustup = $env:RUSTUP_HOME ? $env:RUSTUP_HOME : (Join-Path $env:USERPROFILE '.rustup')
$flagsBefore = $env:CARGO_ENCODED_RUSTFLAGS
$env:CARGO_ENCODED_RUSTFLAGS = @('-C', 'target-feature=+crt-static', "--remap-path-prefix=$cargoHome=cargo", "--remap-path-prefix=$rustup=rustup") -join [char]0x1f
Push-Location (Join-Path $root 'launcher\ultraport')
try {
    & cargo +1.100.1 build --locked --release --bin ultraport --target-dir $target
    if ($LASTEXITCODE) { throw 'UltraPort launcher compilation failed.' }
} finally {
    Pop-Location
    $env:CARGO_ENCODED_RUSTFLAGS = $flagsBefore
}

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
# License texts: UltraPort's own, the engine's, and those of the parts by others in the package.
$licenses = Join-Path $runtime 'licenses'
if (Test-Path -LiteralPath $licenses) { Remove-Item -LiteralPath $licenses -Recurse }
$null = New-Item -ItemType Directory $licenses
foreach ($old in 'LICENSE', 'LICENSE-MIT.txt', 'NOTICE.txt') { Remove-Item -LiteralPath (Join-Path $runtime $old) -ErrorAction Ignore }
$astryx = Join-Path $root 'launcher\src\bin\ultraport\astryx\assets'
$texts = [ordered]@{
    'LICENSE.txt'               = Join-Path $root 'LICENSE'
    'NOTICE.txt'                = Join-Path $root 'NOTICE.txt'
    'ps2-native-recomp-NOTICE.txt' = Join-Path $engine 'NOTICE.txt'
    'ps2-native-recomp-MIT.txt' = Join-Path $engine 'LICENSE-MIT.txt'
    'Play-MPEG-tables.txt'      = Join-Path $engine 'runtime\src\ipu\NOTICE'
    'DirectXShaderCompiler-Microsoft.txt' = Join-Path $engine 'third_party\dxc\LICENSE-MS.txt'
    'DirectXShaderCompiler-LLVM.txt' = Join-Path $engine 'third_party\dxc\LICENSE-LLVM.txt'
    'DirectXShaderCompiler-MIT.txt' = Join-Path $engine 'third_party\dxc\LICENCE-MIT.txt'
    'Astryx.txt'                = Join-Path $astryx 'astryx.LICENSE'
    'Figtree-font.txt'          = Join-Path $astryx 'figtree.OFL'
    'Lucide.txt'                = Join-Path $root 'launcher\assets\lucide\LICENSE'
    'Pad-icons.txt'             = Join-Path $root 'launcher\assets\pads\LICENSE.txt'
}
foreach ($name in $texts.Keys) { Copy-Item -LiteralPath $texts[$name] -Destination (Join-Path $licenses $name) }
foreach ($font in Get-ChildItem -Directory (Join-Path $astryx 'themes\fonts')) {
    Copy-Item -LiteralPath (Join-Path $font.FullName 'OFL.txt') -Destination (Join-Path $licenses "$($font.Name)-font.txt")
}
Copy-Item -LiteralPath (Join-Path $root 'docs\QUICKSTART.md') -Destination $dist
if ($Zip) {
    $archive = Join-Path $root 'dist\UltraPort-Windows-x64.zip'
    if (Test-Path -LiteralPath $archive) { Remove-Item -LiteralPath $archive }
    Compress-Archive -Path (Join-Path $dist '*') -DestinationPath $archive
}
Get-ChildItem -Recurse -File $dist | ForEach-Object { '{0,8:N1} MB  {1}' -f ($_.Length / 1MB), $_.FullName.Substring($dist.Length + 1) }
