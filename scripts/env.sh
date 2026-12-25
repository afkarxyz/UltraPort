# Source this in Git Bash before running the engine's scripts.
ULTRAPORT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ENGINE="$ULTRAPORT/ps2-native-recomp"
_t="$ENGINE/tools/portable"
export PATH="$_t/llvm-mingw/bin:$_t/ninja:$_t/python:$PATH"
