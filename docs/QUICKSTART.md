# UltraPort — Player Guide

## Quick Start

1. Extract the entire ZIP, keeping `UltraPort.exe` beside `UltraPort.Runtime`.
2. Open `UltraPort.exe` and choose your own disc image (`.iso`) of *Ultraman Fighting Evolution 2* (`SLPS-25155`), *Ultraman Fighting Evolution 3* (`SLPS-25441`) or *Ultraman Fighting Evolution Rebirth* (`SLPS-25529`). Keep the file where it is: the game reads it while you play.
3. Click **Play**.

**Evolution 2 | Evolution 3 | Rebirth**, beside Play, switches between the games. The first time it asks for that game's disc image. Each game has its own settings, controls and saves; a new game starts with the ones you use.

The start page shows scenes from the story. The game draws them from your disc the first time, in the background, which takes one and a half to three minutes for each game; you can play at once, and the rest follows after the game.

`UltraPort.exe --play` starts the game directly (Steam, Playnite). It starts the game used last. `--game <iso>` and `--data-dir <folder>` choose another disc image and another profile folder.

## Controls

| | Keyboard | DualShock | Xbox |
|---|---|---|---|
| Move | W A S D, arrow keys | Left stick, D-pad | Left stick, D-pad |
| Circle (confirms in menus) | L | Circle | B |
| Cross (goes back in menus) | K | Cross | A |
| Square / Triangle | J / I | Square / Triangle | X / Y |
| L1 / R1 | U / O | L1 / R1 | LB / RB |
| L2 / R2 | Q / E | L2 / R2 | LT / RT |
| Start / Select | Enter / Backspace | Options / Share | Menu / View |

Change them in **Controls**, then click **Save Controls**.

**Settings → Sound & Input → Button Icons** picks the buttons the game's own pictures show: **PlayStation**, **Xbox**, or **Auto**, which shows Xbox letters while an Xbox-style controller is in port 1. The letters follow your own button mapping. When you plug in another controller, the icons change with the next screen.

In the game:

- **F1** quick menu (picture, sound, keys). What you change there also shows in the launcher.
- **F5** quick save, **F8** quick load, **F11** full screen.

## Saves

**100% Complete** comes with UltraPort for all three games: every character unlocked, every story and mission finished. Press **Use Card**, then start the game. My Progress is not touched. The game saves on your own copy of this card; to start over with a fresh one, delete `100% Complete.ps2` in the game's folder under `%LOCALAPPDATA%\UltraPort\saves` and press **Use Card** again.

Each entry in **Saves** is one PS2 memory card. **Import Memory Card…** takes an 8 MB `.ps2` file, the kind PCSX2 keeps in its `memcards` folder. It copies the file, so the original stays as it is. In the game, the question whether to save starts on **NO**: press left first.

Everything is in `%LOCALAPPDATA%\UltraPort` (**Settings → Source & Support → Open Folder**).

## Extras

The **Extras** page has two optional downloads for each game. UltraPort works without them.

- **English Patch**: the game's text in English. Your ISO is not changed. **Use English** switches back to the original Japanese, from the next start. The translation is unofficial; quick saves made in the other language can show old text until the next screen loads.
- **HD Textures**: sharper pictures for the Ultras' bodies and the arenas, from the next start; F1 (*Texture pack*) switches them for a moment to compare. Use them with 3x or 4x Internal Resolution. Monsters, eyes, chest lamps, effects and moving water keep the original pictures. A quick save made without them keeps the original bodies until the next fight loads.

You can play while a file downloads. **Install From File…** installs ZIPs you downloaded in a browser, several at once. Extras are kept in your UltraPort folder, so a new version of UltraPort still has them.

## Discs

The three games were sold in Japan only, so there is no USA or European version. These discs work:

| Game | First edition | Reprints of the same program |
|---|---|---|
| Evolution 2 | SLPS-25155 | SLPS-73422 (PlayStation 2 the Best), SCPS-55046 (Asian edition) |
| Evolution 3 | SLPS-25441 | SLPS-25799 (Banpresto Best) |
| Rebirth | SLPS-25529 | SLPS-25800 (Banpresto Best) |

The launcher checks the program on a reprint and says so if it differs. Trial discs (SLPM-60190, SLPM-61093) do not work. **Settings → Source & Support → Game Sources** lists the disc image of each game.

## Settings tips

- **Internal Resolution** is the setting that matters most for the picture. 2x is the default.
- **Frame Rate** shows more pictures a second: 60 to 360, **Match Display** or **Unlimited**; **Original** is the game's own rate (60, in Rebirth 30). It is one choice for all three games. The window title shows the pictures a second and the game's speed; *held back* there means the PC cannot reach the rate at this resolution. The game keeps its speed: the pictures in between are worked out from the game's own, so movement looks smoother while timing and combos stay the same. F1 also changes it while you play. **Match Display** is the best choice for most monitors; Unlimited only makes the graphics card work harder. When the PC cannot keep up, fewer pictures are shown and the game keeps its speed. In Rebirth controls react slightly later (about 8 to 17 ms), and at 3x and 4x the launcher switches to the much faster **PCSX2** renderer when you choose a higher rate there.
- **Skip Intro** goes straight from the memory card check to the main menu. It also skips the game's warning about flashing lights: turn it off to see that, the logo and the opening film. Evolution 2 still plays the film when its main menu is left alone.
- **Widescreen 16:9** shows more of the arena at the sides, with fighters in their right shape. Health bars, menus, the VS screen, mission briefings, the Tutorial and the marks after a mission keep their shape too. In Evolution 3 only the opening film and the first notices look wider than they should. The films of Evolution 2 and Rebirth are 4:3 videos: they keep their shape, with dimmed sides. F1 also switches it while you play.
- **Renderer**: keep **Built-In**, unless you want a high Frame Rate in Rebirth or at 4x. **PCSX2** shows thin lines in the HUD at 4x and is silent for a few seconds the first time.
- **Modified discs** work as long as the game program was only changed in its data. The launcher marks them *Modified*.
- **Rebirth** draws 30 pictures a second, as on the console. With Skip Intro off, **Start** leaves its notices and the opening film.
