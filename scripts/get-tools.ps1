# Downloads the build tools the engine needs (Ninja, Python, llvm-mingw), using ps2-native-recomp's pinned URLs and SHA-256 sums.
# CMake and Git Bash have to be installed already (docs\BUILD.md).
$engine = Join-Path (Split-Path -Parent $PSScriptRoot) 'ps2-native-recomp'
. (Join-Path $engine 'scripts\portable.ps1') -Dir (Join-Path $engine 'tools\portable')
New-Item -ItemType Directory -Force -Path $archives | Out-Null
foreach ($name in 'ninja', 'python', 'llvm-mingw') {
    $tool = $tools | Where-Object { $_.Name -eq $name }
    if (Is-Installed $tool) { Say "$name already there"; continue }
    Say "$($tool.Title): $(Mb $tool.Size) MB"
    Install-Tool $tool
}
& (Join-Path $Dir 'llvm-mingw\bin\clang++.exe') --version
& (Join-Path $Dir 'ninja\ninja.exe') --version
& (Join-Path $Dir 'python\python.exe') -I --version
