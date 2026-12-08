# EmuLuna

<p align="center">
  <img src="screenshots/emuluna-gameplay.png" alt="EmuLuna library and gameplay">
</p>

[Website](https://emuluna-retro-library.turgo82.chatgpt.site/) ·
[GitHub releases](https://github.com/Turgo82/EmuLuna/releases)
<br>
<a href="https://www.buymeacoffee.com/turgo"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" style="height: 60px; width: 217px;"></a>

EmuLuna is an independent Linux game library and libretro frontend inspired by OpenEmu. The Rust application is now the main development version, with native GPU presentation, controller configuration, themes, and a gameplay overlay.

## Supported libretro cores

Choose a console and its playback core in **Settings → Cores**. Install cores there as needed. Some cores and games require BIOS files, which you can check in **Settings → System Files**.

| Console | Supported cores |
| --- | --- |
| Arcade | MAME 2003-Plus |
| Atari 2600 | Stella |
| Atari 5200 | a5200 |
| Atari 7800 | ProSystem |
| Atari Lynx | Handy |
| ColecoVision | Gearcoleco |
| Famicom Disk System | FCEUmm, Nestopia |
| Game Boy | Gambatte, mGBA, SameBoy |
| Game Boy Advance | mGBA |
| Game Boy Color | Gambatte, mGBA, SameBoy |
| Game Gear | Genesis Plus GX |
| Intellivision | FreeIntv |
| NEC PC-FX | Beetle PC-FX |
| NEC SuperGrafx | Beetle SuperGrafx |
| Neo Geo Pocket Color | Beetle NeoPop |
| NeoGeo Pocket | Beetle NeoPop |
| Nintendo (NES) | FCEUmm, Nestopia |
| Nintendo 64 | Mupen64Plus-Next (GLideN64), ParaLLEl N64 |
| Nintendo DS | DeSmuME |
| Nintendo GameCube | Dolphin |
| Odyssey² | O2EM |
| Sega 32X | PicoDrive |
| Sega CD / Mega-CD | Genesis Plus GX, PicoDrive |
| Sega Dreamcast | Flycast |
| Sega Genesis / Mega Drive | Genesis Plus GX, PicoDrive |
| Sega Master System | Genesis Plus GX, PicoDrive |
| Sega Saturn | Beetle Saturn |
| SG-1000 | Genesis Plus GX |
| Sony PlayStation | Beetle PSX, Beetle PSX HW, PCSX ReARMed |
| Sony PSP | PPSSPP |
| Super Nintendo (SNES) | bsnes, Snes9x, Snes9x 2010 |
| TurboGrafx-16 | Beetle PCE FAST |
| TurboGrafx-CD | Beetle PCE FAST |
| Vectrex | vecx |
| Virtual Boy | Beetle VB |
| WonderSwan | Beetle Wonderswan |
| WonderSwan Color | Beetle Wonderswan |

See the [core catalog](data/cores.json) for BIOS requirements and core options.

### PC-FX, SuperGrafx, and arcade setup

- **NEC PC-FX** uses Beetle PC-FX. Add `pcfx.rom` through **Settings → System Files** and import a CUE with its tracks, a CCD with its companion files, or a CHD. Select **NEC PC-FX** if automatic detection needs help.
- **NEC SuperGrafx** uses Beetle SuperGrafx. Import `.sgx` directly or choose **NEC SuperGrafx** when importing a SuperGrafx game with a `.pce` extension.
- **Arcade** uses MAME 2003-Plus. Select **Arcade** in **Import games** before importing a compatible ROM-set ZIP. Keep its original filename. For a managed library, use full non-merged sets and keep any CHDs in a sibling folder named after the ZIP without its extension, such as `game/disk.chd` beside `game.zip`. For split sets, use the library's option to keep games in their original location and leave the required parent and BIOS ZIPs in the same directory. See the [MAME 2003-Plus ROM-set guide](https://docs.libretro.com/library/mame2003_plus/).

### Nintendo GameCube setup

1. Select **Nintendo GameCube** and install **Dolphin** in **Settings → Cores**.
2. In **Settings → System Files**, click **Download Dolphin system files**. EmuLuna installs the official Libretro archive into `dolphin-emu/Sys` and keeps existing files. For manual setup, click **Open folder** and copy the contents of `Sys` from the [official archive](https://buildbot.libretro.com/assets/system/Dolphin.zip) into the prepared folder.
3. Import a GameCube disc image such as `.iso`, `.gcm`, or `.rvz`. For compressed images with an ambiguous extension, choose **Nintendo GameCube** in the import dialog.

GameCube playback uses OpenGL. See the [Dolphin core documentation](https://docs.libretro.com/library/dolphin/) for system-file details.

## Build and run

Install Rust, CMake, Ninja, a C++ compiler, and the platform libraries described in [the Rust development guide](docs/RUST_DEVELOPMENT.md). Run:

```sh
./build.sh
./run.sh
```

`Launch EmuLuna.sh` opens the same Rust application. On first run, choose
`~/EmuLuna`, create the folder on another drive, or open a portable EmuLuna
library. Games, saved progress, BIOS files, and settings live under the chosen
root. The only system configuration entry is the location pointer in
`${XDG_CONFIG_HOME:-~/.config}/emuluna/library-location.json`.

To migrate the previous default library from the terminal, close EmuLuna and
run `./run.sh --migrate-library "$HOME/EmuLuna"`. The migration copies the
library, checks the new index, and switches to the new location. It keeps the
original for rollback. To relocate a portable library later, use **Settings →
Library → Move library…**.

Import games with **Library → Import games…**, the bottom-left **+**, Ctrl+O, or by dropping ROMs/folders into the window. Folder imports use Ctrl+Shift+O. The native importer follows the copy/external-file preference, copies managed files into the console library, skips duplicates, supports cartridge ZIPs, and keeps CUE/GDI/CCD/M3U disc sets together. Choose the console if a disc cannot be identified automatically.

**Library → Back up disc…** and **+ → Back up disc…** open the native physical-CD wizard. It uses the read-only Direct MMC helper, preserves CD audio tracks, and offers BIN/CUE or verified CHD output. CHD requires `chdman`; artwork conversion uses FFmpeg. The cdrdao compatibility reader and its 0–3 audio-checking levels are also available. Completed backups are added with **Done**. Hardware validation of this new port remains pending.

The main window remembers its normal size, position (when exposed by the window manager), and maximized state. Download the Linux AppImage from [GitHub releases](https://github.com/Turgo82/EmuLuna/releases).

## Source layout

- `apps/` and `crates/`: active Rust application and shared crates.
- `Cargo.toml`: root Rust workspace.
- `tools/`: development and validation scripts.
- `native/`: shared native libretro host and CHD support, used by Rust.
- `data/`: active artwork, controller layouts, themes, core catalogs, and shader sources.
- `tests/`: native contract fixtures and ROM generators used by Rust validation.

See [Rust validation](docs/VALIDATION.md), [hands-on testing](docs/HANDS_ON.md), and [third-party notices](THIRD_PARTY_NOTICES.md). Existing parity/export developer scripts may consult archived Python code; the running Rust app does not load it.
