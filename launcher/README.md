# UltraPort Launcher (Rust / Rune)

Windows x64 launcher for UltraPort, on the same base as PistonPort's: [Rune](https://github.com/anomalyco/rune) and the vendored Astryx (`src/bin/ultraport/astryx/`, not edited here).

- `disc.rs`: which game a disc image holds. A new game gets a row in `GAMES`: its program file, its backdrops and the way to them. Its patches are found by serial in `UltraPort.Runtime`; a setting whose patch is missing is not shown. Reprints of a disc are listed with it.
- `extras.rs`: the optional downloads (English patch, HD textures), by the list `assets/extras.txt` that `scripts\build-extras.ps1` writes. Windows' own `curl.exe` and `tar.exe` do the work.
- `settings.rs`: settings and controls. The game's own `keys.ini` holds them, so its F1 menu and the launcher change the same file; `ultraport.ini` only has the display mode, the language and intro switches, and the disc and save slot of each game.
- `cards.rs`: save slots, one PS2 memory card file each. The slot "100% Complete" is a copy of `UltraPort.Runtime/saves/<serial>.ps2`, made by `scripts/make_save_cards.py`.
- `runtime.rs`: starts and stops the game, logs, crash report, backdrops.
- `main.rs`, `view.rs`: window and pages.
- `assets/`: Kenney's pad icons (CC0), Lucide icons, and the art of `scripts/make_launcher_art.py`.

No picture from the game is in the launcher. Hidden runs of the game go into a few story missions, in 16:9 and without gauges (Rebirth: the middle of its 4:3 films, some of which are videos), and draw the backdrops from the player's disc into the profile's `cache/scenes`. `artwork` in `disc.rs` lists the missions and frames, `bare` the lines of the widescreen patch that are changed to leave the gauges out.

## Building

Needs Rust 1.100.1 (x64 MSVC), the Windows SDK and the three built games (`ps2-native-recomp\build\native-ufe2`, `native-ufe3` and `native-rebirth`, see [Building UltraPort](../docs/BUILD.md)):

```powershell
scripts\build-launcher.ps1
```

This makes `dist\UltraPort`; `-Zip` also packs it. `scripts\build-extras.ps1` makes the optional downloads in `dist\extras`; run it before the launcher when a patch or texture changed. Tests, from `launcher\ultraport`:

```powershell
cargo test --target-dir ..\target
```

`ULTRAPORT_TEST_ISO=<retail iso>;<retail iso>;<retail iso>` adds the check of the real discs.

## Switches for testing

- `ULTRAPORT_PROFILE`: another profile folder. `ULTRAPORT_GAME_EXE`: another game program.
- `ULTRAPORT_SMOKE_PAGE` (`welcome`, `arena`, `settings`, `controls`, `saves`, `extras`) and `ULTRAPORT_SMOKE_TAB` (`sound`, `system`) with `--snap <png>`: a page as a picture, without a window.
- `ULTRAPORT_EXTRAS_URL`: another place for the optional downloads.
- `ULTRAPORT_TEST_HIDDEN=1`: the game runs without showing its window.
