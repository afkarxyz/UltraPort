# UltraPort

[![Stars](https://img.shields.io/github/stars/afkarxyz/UltraPort?color=ffcb47&labelColor=black&logo=github&label=Stars)](https://github.com/afkarxyz/UltraPort/stargazers)
[![Downloads](https://img.shields.io/github/downloads/afkarxyz/UltraPort/total?color=22c55e&labelColor=black&logo=github&label=Downloads)](https://github.com/afkarxyz/UltraPort/releases)
[![Release](https://img.shields.io/github/v/release/afkarxyz/UltraPort?color=8b5cf6&labelColor=black&logo=github&label=Release)](https://github.com/afkarxyz/UltraPort/releases/latest)
![Renderer: Direct3D 12](https://img.shields.io/badge/Renderer-Direct3D%2012-0078d4?labelColor=black)

An unofficial native PC port (Windows x64 static recompilation) of *Ultraman Fighting Evolution 2*, *Ultraman Fighting Evolution 3*, and *Ultraman Fighting Evolution Rebirth* for the PlayStation 2.

[**Download for Windows (Latest)**](https://github.com/afkarxyz/UltraPort/releases/latest)

> **No disc image is included.** You need a disc image of your own disc: *Evolution 2* (**SLPS-25155**), *Evolution 3* (**SLPS-25441**), or *Rebirth* (**SLPS-25529**). This project is not affiliated with or endorsed by Tsuburaya Productions, Banpresto, Bandai Namco Entertainment, or Sony Interactive Entertainment. All trademarks belong to their respective owners.

![UltraPort launcher showing the Arena](docs/images/UltraPort-Launcher.png)

## Getting Started

You need a Direct3D 12-capable graphics driver and an ISO of at least one of the games. Extract the full ZIP, open `UltraPort.exe`, select your ISO, and click **Play**. The English patch and HD textures are optional downloads on the **Extras** page.

[Settings Screenshot](docs/images/UltraPort-Settings.png) · [Evolution 2 Screenshot](docs/images/UltraPort-Evolution-2.jpg) · [Evolution 3 Screenshot](docs/images/UltraPort-Evolution-3.jpg) · [Rebirth Screenshot](docs/images/UltraPort-Rebirth.jpg)

[Player Guide](docs/QUICKSTART.md) · [Building UltraPort](docs/BUILD.md)

## Credits

UltraPort uses [ps2-native-recomp](https://github.com/exoteric33/ps2-native-recomp) for the recompiler and runtime, PCSX2’s graphics code for the second renderer, and Rune and Astryx for the launcher. The 16:9 camera of *Evolution 3* follows Little Giant’s PCSX2 patch.
