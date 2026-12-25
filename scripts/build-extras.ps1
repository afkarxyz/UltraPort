# Packs the optional downloads, one ZIP for each game and kind, into dist\extras, and writes launcher\assets\extras.txt: the names, sizes and
# SHA-256 the launcher downloads and checks them by. Run it only when patches\english or patches\textures changed, then build the launcher again.
# Textures come from patches\textures-packed: run scripts\pack_textures.py first when patches\textures changed.
#   scripts\build-extras.ps1 -Tag extras-2      the tag of the GitHub release the six files are uploaded to; a new one for every change, so
#                                               that launchers already out there keep finding the files they know
[CmdletBinding()]
param([string]$Tag = 'extras-1')
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.IO.Compression.FileSystem
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$out = Join-Path $root 'dist\extras'
$stage = Join-Path $root 'dist\extras-stage'
$games = [ordered]@{ 'SLPS-25155' = 'Evolution-2'; 'SLPS-25441' = 'Evolution-3'; 'SLPS-25529' = 'Rebirth' }
$lines = @("# Made by scripts\build-extras.ps1: kind, game, file, bytes, SHA-256. The first line is the release's tag.", "tag $Tag")
$null = New-Item -ItemType Directory -Force $out
foreach ($kind in 'english', 'textures') {
    foreach ($serial in $games.Keys) {
        $name = "UltraPort-$(if ($kind -eq 'english') { 'English' } else { 'HD-Textures' })-$($games[$serial]).zip"
        $source = Join-Path $root "patches\$(if ($kind -eq 'english') { "english\$serial.patch" } else { "textures-packed\$serial" })"
        if (!(Test-Path -LiteralPath $source)) { throw "$source is missing." }
        if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse }
        # The folders of the launcher's own, so that extracting the ZIP beside UltraPort.exe works as well.
        $folder = Join-Path $stage "UltraPort.Runtime\$kind"
        $null = New-Item -ItemType Directory $folder
        Copy-Item -LiteralPath $source -Destination $folder -Recurse
        $file = Join-Path $out $name
        if (Test-Path -LiteralPath $file) { Remove-Item -LiteralPath $file }
        [IO.Compression.ZipFile]::CreateFromDirectory($stage, $file, 'Optimal', $false)
        $lines += "$kind $serial $name $((Get-Item -LiteralPath $file).Length) $((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLower())"
        Remove-Item -LiteralPath $stage -Recurse
    }
}
[IO.File]::WriteAllText((Join-Path $root 'launcher\assets\extras.txt'), ($lines -join "`n") + "`n")
$lines
