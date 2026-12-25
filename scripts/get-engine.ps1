# Fetches the engine, ps2-native-recomp, at the version UltraPort uses and applies patches\0001 to 0006 to it.
#   scripts\get-engine.ps1
[CmdletBinding()]
param([string]$Destination = (Join-Path $PSScriptRoot '..\ps2-native-recomp'))
$ErrorActionPreference = 'Stop'
$commit = '6472bf51ca8fb1d692d182b6b6c97d91bcb98546'
$engine = [IO.Path]::GetFullPath($Destination)
$patches = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\patches'))
if (Test-Path -LiteralPath $engine) { throw "$engine exists already. Move it away to fetch the engine again." }
function Invoke-Git { & git @args; if ($LASTEXITCODE) { throw "git $($args[0]) failed." } }
# Line endings as they are: the patches need the files byte for byte.
Invoke-Git clone -c core.autocrlf=false https://github.com/exoteric33/ps2-native-recomp.git $engine
Invoke-Git -C $engine checkout --quiet --detach $commit
foreach ($patch in Get-ChildItem -LiteralPath $patches -Filter '000?-*.patch' | Sort-Object Name) {
    Invoke-Git -C $engine apply --whitespace=nowarn $patch.FullName
    "applied $($patch.Name)"
}
