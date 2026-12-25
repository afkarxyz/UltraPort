#!/usr/bin/env bash
# Builds one game program from your own disc image, in Git Bash: build-game.sh <ufe2|ufe3|rebirth> <iso>
# The result is ps2-native-recomp/build/native-<name>. Fetch the engine and its tools first: get-engine.ps1, get-tools.ps1.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/env.sh"
[ $# = 2 ] || { sed -n 2,3p "$0"; exit 2; }
case "$1" in
  ufe2) id=SLPS-25155 crc=BF42F7B6 ;;
  ufe3) id=SLPS-25441 crc=128CF8F4 ;;
  rebirth) id=SLPS-25529 crc=4E811100 ;;
  *) echo "unknown game: $1 (ufe2, ufe3 or rebirth)" >&2; exit 2 ;;
esac
[ -f "$2" ] || { echo "$2: no such file" >&2; exit 1; }
[ -d "$ENGINE" ] || { echo "the engine is missing: run scripts/get-engine.ps1 first" >&2; exit 1; }
iso="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
# Code that is only reached through a patch or a table; one found while testing stays in the list too.
mkdir -p "$ENGINE/games/$1"; entries="$ENGINE/games/$1/entries.txt"; touch "$entries"
known="$ULTRAPORT/patches/build/$id.entries.txt"
[ ! -f "$known" ] || { sort -u "$entries" "$known" > "$entries.new"; mv "$entries.new" "$entries"; }
cd "$ENGINE"
bash scripts/port.sh "$1" "$iso" --native-only --no-explore --pnach "$ULTRAPORT/patches/build/${id}_$crc.pnach"
