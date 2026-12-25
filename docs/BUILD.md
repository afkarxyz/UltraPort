# Building UltraPort

The game programs are translated from your own disc image. The generated C++ and the built programs belong to the game's owners: keep them on your own PC.

## What you need

- Windows 10 or 11 x64 with PowerShell 7
- [Git for Windows](https://git-scm.com/download/win) (with Git Bash) and [CMake](https://cmake.org/download/)
- [Rust](https://rustup.rs) 1.100.1 for x64 MSVC (`rustup toolchain install 1.100.1`), with the Visual Studio C++ build tools and the Windows SDK
- Disc images of the three games

## Steps

1. Fetch the engine, [ps2-native-recomp](https://github.com/exoteric33/ps2-native-recomp) at the version UltraPort uses, with `patches/0001` to `0006`, and its build tools (Ninja, Python, llvm-mingw):

   ```powershell
   scripts\get-engine.ps1
   scripts\get-tools.ps1
   ```

2. Build the three games, in Git Bash. Each takes several minutes the first time.

   ```sh
   bash scripts/build-game.sh ufe2 "/d/discs/Ultraman Fighting Evolution 2.iso"
   bash scripts/build-game.sh ufe3 "/d/discs/Ultraman Fighting Evolution 3.iso"
   bash scripts/build-game.sh rebirth "/d/discs/Ultraman Fighting Evolution Rebirth.iso"
   ```

3. Build the launcher and put everything together in `dist\UltraPort`:

   ```powershell
   scripts\build-launcher.ps1
   ```

## What is in `patches`

| | |
|---|---|
| `0001`–`0006` | Changes to the engine |
| `build` | For `build-game.sh`: a small code change that lets HD textures be recognised (`.pnach`), and addresses of code the translator does not find by itself (`.entries.txt`) |
| `widescreen` | True 16:9, written by `scripts/make_widescreen*.py` |
| `skip-intro` | Goes straight to the main menu |
| `buttons` | Button pictures, drawn by `scripts/make_button_icons*.py` |
| `saves` | The finished saves as memory cards, made by `scripts/make_save_cards.py` |

The English patch and the HD textures are not in this repository, because they are made from the games' own data. The launcher downloads them from the *Extras* release.
