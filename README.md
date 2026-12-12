# Undertale Overed

A GMLoader mod and cross-platform installer for **Undertale (PC Steam v1.08)** that adds quality-of-life upgrades, console-exclusive content, and lossless soundtrack replacement to the Windows build:

1. **Dynamic Controller Prompts with In-Game Stepper Override**
2. **In-Game Achievements (based on the 30 PlayStation Trophies)**
3. **Overworld Menu Quicksave & `F5` Hotkey**
4. **Overworld Sprint**
5. **Press-to-Map Controls Menu**
6. **In-Game Fullscreen Toggle with Startup Persistence**
7. **Window Title Overlay (`TITLE HUD`)**
8. **16:9 Display Modes & Console Borders (`4:3`, `16:9 BORDERS`, `16:9 WIDE`)**
9. **Visible Armor in the Overworld**
10. **60 FPS Render Interpolation**
11. **Optional Vanilla Bug Fixes**
12. **Console-Exclusive Content (PS4, Switch, Xbox)**

> **Status:** Pre-release `v0.1.0-pre.1` verified against Undertale v1.08 (`data.win` compiled cleanly via GMLoader with zero errors, headless Butterscotch tests passed standalone and localized QoL flows including console rooms, and the Rust installer CLI passed isolated patch, restore, and GMLoader overlay verification). Controller proxy changes on Linux/Proton, Steam screenshot capture, soundtrack replacement, and full console shrines (Mad Mew Mew / Dog Casino) are implemented and pending further human gameplay testing.

---

## Download (Pre-Release)

Prebuilt standalone installers (`undertale-overed-installer` for Linux, Windows `.exe`, and macOS) plus the standalone `bsdiff` patch and GMLoader zip are published on the [GitHub Releases](https://github.com/Aftonstjarna/undertale-overed/releases) page.

---

## Screenshots

| Settings Menu & 16:9 Dynamic Border | Overed Options |
| --- | --- |
| ![Settings menu with dynamic Ruins border and prompt preview](images/settings.jpg) | ![Overed Options menu](images/overed-options.jpg) |

| Press-to-Map Controls | Trophies Viewer |
| --- | --- |
| ![Scrollable Press-to-Map Controls menu](images/controls.jpg) | ![In-game Trophies viewer](images/trophies.jpg) |

---

## Features

### Dynamic Controller Prompts & Stepper Override
- Automatically switches button prompts between **Keyboard** (`[Z]`, `[X]`, `[C]`, `[LEFT]`, `[RIGHT]`) and controller glyphs based on your most recent input and connected controller type (`AUTO` mode).
- Supports five controller glyph families in normal dialogue font and Papyrus font:
  - **Xbox** (colored pixel A / B / X / Y, bumpers, triggers, View/Menu, D-pad)
  - **PlayStation** (uses Undertale's built-in PS4 Cross / Circle / Square / Triangle glyphs)
  - **Nintendo Switch** (B / A / Y / X layout, L / R / ZL / ZR, +/-)
  - **Steam Deck** (monochrome A / B / X / Y, cyan-accented View/Menu/D-pad)
  - **Generic** (4-dot diamond positional prompt)
- Includes an **in-game stepper override** (`AUTO` → `KEYBOARD` → `XBOX` → `PLAYSTATION` → `SWITCH` → `STEAM DECK` → `GENERIC`) in both the Title Screen Settings menu and the in-game Overworld `CFG` menu, complete with a live glyph preview. Settings persist to `config.ini`.
- Adds modern `gamepad_*` XInput/DirectInput polling on PC alongside legacy `joystick_*` support.

### In-Game Achievements (PlayStation Trophies)
- Implements all **30 PlayStation trophies** (1 Platinum, 4 Gold, 9 Silver, 16 Bronze):
  - **Items**: 1, 2, 3, and 4 items collected
  - **Story / Areas**: Ruins, Mouse hole, Snowdin, Spaghetti save point, Waterfall, Rain, Hotland, Hotland 2F, Hotland 3F, CORE second save point
  - **Dog Shrine**: Dognation Levels 1–15 (2G through 350G)
  - **Platinum**: *Don't You Have Anything Better to Do?* (unlocks automatically once the other 29 are earned)
- Unlocks the PlayStation **Dog Shrine** under Papyrus's kitchen sink (and the Genocide trash-zone donation box) on PC so every trophy is obtainable.
- Displays slide-in top-right trophy notifications with Annoying Dog rank icons and a chime, persists progress in `achievements.ini`, and adds a scrollable **TROPHIES** viewer accessible from Title Screen Settings and the in-game `CFG` menu.

### Quicksave
- Adds a **SAVE** entry to the Overworld menu (`C` / Menu) and an instant **`F5`** quicksave shortcut (with a `"FILE SAVED."` toast).
- Guards against saving during battles or in rooms excluded by Undertale's Dogcheck (`room_tundra_sansroom`, `room_dogshrine`, ending rooms, etc.) to avoid softlocks.

### Sprint
- Hold **Shift** (or your mapped Sprint key / controller button, defaulting to East / **B** / **Circle** on controller) while moving in the overworld to smoothly accelerate into a sprint using Frisk's custom 4-way running animation.
- Collides safely against walls, preserves Waterfall dark silhouettes and puddle ripples/splashes, keeps the Waterfall umbrella animations intact, and can be toggled `ON` / `OFF` anytime from **OVERED** (`OVERED OPTIONS`) in Title Screen Settings or Overworld `CFG`.

### Display Modes & Console Borders
- Choose between **4:3** (`640x480`), **16:9 BORDERS** (`960x540` with console-style framing), and **16:9 WIDE** (room-clamped widescreen camera on wide overworld maps, automatically falling back to borders on narrow rooms and battles) via **DISPLAY** in Settings or Overworld `CFG`.
- Select a **BORDER** (`NONE`, `SIMPLE`, `SEPIA` with animated corner overlays, `DYNAMIC` area-switching with crossfade, `RUINS`, `SNOWDIN`, `WATERFALL`, `HOTLAND`, `CASTLE`, `TRUE LAB`, `RAD`, `ANIME`, `DOG`, `XBOX`) in Settings or Overworld `CFG`. Uses the full 1920x1080 official console borders when extracted locally from console files (`XBOX` from the Xbox patch; `ANIME`/`DOG` when extracted from Switch `romfs/`), and falls back cleanly if optional assets are absent. Both settings persist to `config.ini`.

### Console-Exclusive Content (Pending Human Testing)
- **Papyrus Kitchen Sink Shrine Picker:** Inspecting the sink under Papyrus's kitchen opens a selector so you can visit the **PS4 Dog Shrine**, **Switch Ruined Shrine / Mad Mew Mew**, and **Xbox Dog Casino** in the same playthrough without locking out the other shrines.
- **Nintendo Switch Content:** Includes the **Ruined Shrine** dual-soul sliding door puzzle, the **Mad Mew Mew** boss fight (split red/cyan soul with independent two-hand movement), and Switch **Goner Clam Girl** dialogue (`fun == 81`). Music cues automatically use extracted `mus_mewmew.ogg` / `mus_sfx_dogseal.ogg` when a local Switch `romfs/` dump is present, or fall back to built-in Undertale tracks.
- **Xbox Content:** Includes the **Dog Casino** room, interactive slot machine (`obj_inuslot`), donation boxes (`obj_ds3_box`), number picker, and donation milestones, with Xbox slot-win flags remapped so they do not conflict with PS4 Dog Shrine progression.

### Visible Armor in the Overworld
- Draws directional overworld overlays on Frisk for **Faded Ribbon**, **Manly Bandanna**, **Old Tutu**, **Cloudy Glasses**, **Stained Apron**, **Cowboy Hat**, **Heart Locket**, **The Locket**, and **Temmie Armor**, synchronized across walking, sprinting, Waterfall silhouettes, and water reflections.
- Toggleable anytime under **OVERED → VISIBLE ARMOR**.

### 60 FPS Render Interpolation
- Smooths overworld exploration and battle soul movement at 60 FPS while keeping authentic 30 Hz gameplay, cutscene, and boss attack timings.
- Toggleable anytime under **OVERED → 60 FPS**.

### Optional Vanilla Bug Fixes
- Fixes several vanilla v1.08 issues (vertical top-border clamping typo on `obj_uborder.y`, Windows gamepad Blue Soul jump release and directional polling conflicts, stuck held direction keys on focus loss, right-walk first-frame animation delay, and handling hooked Steam screenshot requests in `obj_time` so `F12` / controller screenshot chords work without removing `steam_api.dll`, pending human testing).
- Toggleable anytime under **OVERED → BUG FIXES**.

### Press-to-Map Controls Menu (Updated, Pending Human Testing)
- Open **CONTROLS** from Title Screen Settings or the Overworld `CFG` menu to remap **Confirm**, **Cancel**, **Menu**, **Sprint**, **Quicksave**, and **Move Up / Down / Left / Right** (keyboard movement) via a scrollable list.
- Select any row and press Confirm, then press the desired key or controller button (modern XInput/DirectInput slots or legacy WinMM joystick buttons, or press `Esc` to cancel); **RESET DEFAULTS** restores the default bindings and saves them to `config.ini`.

### Fullscreen Toggle & Startup Persistence
- Toggle **OVERED → FULLSCREEN** (`< ON >` / `< OFF >`) from Title Screen Settings or the Overworld `CFG` menu, or press `F4` anytime.
- The current fullscreen state is saved to `config.ini` (`fullscreen` under `[Mod]`) and restored automatically when you launch the game again.

### Window Title Overlay (`TITLE HUD`)
- Displays Undertale's live window caption (such as `UNDERTALE`, `UNDERTALE the Musical`, `Floweytale`, and event-specific title changes) in the top-left corner so caption gags remain visible in fullscreen and Gamescope / Steam Deck Gaming Mode.
- Hides automatically when the window caption is blank or while holding `Esc` to quit, and can be toggled `ON` / `OFF` anytime via **OVERED → TITLE HUD** (saved to `title_overlay` in `config.ini`).

---

## Controls

| Action | Keyboard (Default) | Controller (Default) |
| --- | --- | --- |
| Move (Up / Down / Left / Right) | `Arrow Keys` (mappable) | Left Stick / D-Pad |
| Confirm | `Z` / `Enter` | South (`A` / `Cross` / `B` on Switch) |
| Cancel | `X` | East (`B` / `Circle` / `A` on Switch) |
| Overworld Menu | `C` / `Ctrl` | North (`Y` / `Triangle` / `X` on Switch) or `Start` (default alias) |
| Hold to Sprint | `Shift` (mappable) | East (mappable independently) |
| Instant Quicksave | `F5` (mappable) | Optional (mappable, or use `SAVE` in Overworld Menu) |
| Toggle Fullscreen | `F4` | In Settings / `CFG` menu |
| Split-Soul Left Half (Mew Mew) | `W` / `A` / `S` / `D` | Left Stick / D-Pad |
| Split-Soul Right Half (Mew Mew) | `Arrow Keys` | Right Stick / Face Buttons (`A` / `B` / `X` / `Y`) |

---

## Easy Installer (Windows, Linux, Steam Deck, macOS)

The native Rust installer (`dist/undertale-overed-installer`) supports both a desktop GUI window and headless CLI commands, with two install methods:

- **Direct Patch (Recommended):** Applies the built-in `bsdiff` patch directly to `data.win` v1.08, verifies SHA-256 checksums, creates a verified `data.win.vanilla.bak` backup, and lets you uninstall cleanly back to vanilla. No Wine, Proton wrapper, or `GMLoader.exe` is required during installation on Linux, Steam Deck, or macOS. Optionally choose an existing Undertale v1.08 localization `data.win` (via GUI **Choose...** or CLI `--localization <FILE>`, supporting both standard IFF and older WinPack/TranslaTale localization builds) to merge translated dialogue, accented fonts, and localized sprites/textures directly with Undertale Overed.
- **SDL3 Controller Proxy (Pending Human Testing):** Automatically installs the 32-bit `xinput1_3.dll` SDL3 proxy (`xan105/InputFusion` v0.5.0-pre1 with SDL3 3.4.16 + platform-tuned `InputFusion.ini`, optional via Advanced options / `--no-sdl3-proxy`) next to `UNDERTALE.exe` so XInput slots translate cleanly via SDL3 (disabling Wine WGI and enabling RawInput + HIDAPI on Linux/Proton). Unmodified managed `InputFusion.ini` files upgrade automatically on reinstall; user edits are preserved and managed proxy files are removed on uninstall.
- **GMLoader Overlay:** Extracts the `mods/` archive into your Undertale folder for stacking with other GMLoader mods (and updates `AutoGameStart=false` in `GMLoader.ini` by default on Linux and macOS).
- **Soundtrack Replacement (FLAC / Lossless OST, Pending Human Testing):** Optionally point the installer (`OST:` folder picker in GUI, or `--soundtrack <DIR>` / `replace-soundtrack` in CLI) at an Undertale FLAC/audio album folder (such as `UNDERTALE Soundtrack`). Requires `ffmpeg` on `PATH` and matches tracks by FLAC Vorbis metadata and filename across 121 in-game music tracks with OST timing, volume, splice, and pitch alignment (`libvorbis` `-q:a 9` by default). If your album includes **Mad Mew Mew** (or `mus_mewmew.*` / `mus_dogshrine_xbox.*`), it automatically writes `mus_mewmew.ogg` and switches the Mad Mew Mew battle to it in-game. Original `.ogg` files are backed up in `soundtrack.vanilla.bak/` and restored cleanly on uninstall or `replace-soundtrack --restore`.

### GUI Usage

Launch `undertale-overed-installer` (double-click on desktop or run it from a terminal). It scans Steam's `libraryfolders.vdf` (including Steam Deck SD cards and Flatpak Steam) to pre-select your Undertale folder, shows whether `data.win` is vanilla or already modded, lets you pick optional localization (`LOC:`) and soundtrack album (`OST:`) paths, and provides **Install Mod**, **Replace Music**, and **Restore Vanilla** buttons.

### CLI Usage

```bash
# List auto-detected Undertale folders and save/config directories
./undertale-overed-installer detect

# Check current mod and backup state
./undertale-overed-installer status

# Install directly into auto-detected Undertale (or pass --game-dir <DIR>)
./undertale-overed-installer install

# Install merged with an existing Undertale v1.08 localization data.win
./undertale-overed-installer install --localization /path/to/localization/data.win

# Install mod and replace music from a local FLAC/audio album folder
./undertale-overed-installer install --soundtrack "/path/to/UNDERTALE Soundtrack"

# Replace or restore soundtrack tracks standalone without touching data.win
./undertale-overed-installer replace-soundtrack --soundtrack "/path/to/UNDERTALE Soundtrack"
./undertale-overed-installer replace-soundtrack --restore

# Restore vanilla data.win (and any backed-up soundtrack tracks) from verified backup
./undertale-overed-installer uninstall

# Alternatively, extract the GMLoader mods/ overlay for stacking with other mods
./undertale-overed-installer install --mode gmloader
```

### Linux & Steam Deck Notes

- **Use the Windows build via Proton:** In Steam, open **Undertale → Properties → Compatibility** and enable **Force the use of a specific Steam Play compatibility tool** (e.g., Proton 10.0 or Proton Experimental) so Steam installs `data.win` (v1.08) rather than the incompatible `assets/game.unx` depot. After switching, run **Direct Patch** natively in `undertale-overed-installer` and launch Undertale from Steam.
- **SDL3 Controller Proxy on Proton:** Under **Undertale → Properties → General → Launch Options**, paste:
  ```bash
  WINEDLLOVERRIDES="xinput1_3=n,b" %command%
  ```
  (The installer GUI includes a **LAUNCH:** Copy button right beneath the save folder row on Linux.) This tells Wine/Proton to load the bundled `xinput1_3.dll` next to `UNDERTALE.exe` instead of its built-in library.
- **FLAC soundtrack replacement:** Make sure `ffmpeg` is installed on your system (e.g., `ffmpeg` via your distribution package manager, Flatpak/Toolbox, or Homebrew on macOS / `winget install Gyan.FFmpeg` on Windows) before converting a FLAC OST folder.
- **Desktop heart icon (Wayland / Linux):** The installer registers `undertale-overed.png` and `undertale-overed-installer.desktop` under `~/.local/share/` automatically on GUI startup so Wayland taskbars display the Undertale heart icon (`installer/assets/` also includes the standalone PNG, ICO, and `.desktop` files for manual launcher shortcuts).
- **Steam Input & `AUTO` prompts:** With Steam Input active, Proton exposes controllers as XInput devices so `AUTO` selects Xbox prompts. Pick your controller style in the in-game **PROMPTS** menu or disable Steam Input for Undertale in Steam Properties.
- **Save & config folder:** Under Proton, `config.ini` and `achievements.ini` are stored alongside your saves in `~/.local/share/Steam/steamapps/compatdata/391540/pfx/drive_c/users/steamuser/AppData/Local/UNDERTALE/`.

---

## Manual Installation (GMLoader)

1. Install **GMLoader** (`v1.0.8` or compatible) into your Undertale PC Steam v1.08 game folder.
2. Copy the `mods/` folder from `mod/mods` (or extract `dist/undertale-overed-gmloader.zip`) into your Undertale folder, merging with GMLoader's `mods/` directory, and ensure `CompilePostCSX=true` is enabled in `GMLoader.ini`.
3. Run `GMLoader.exe` once to patch `data.win` (GMLoader keeps your original file backed up as `backup.win`), then launch Undertale normally.

### Linux / Steam Deck (Proton)

1. **Force Proton in Steam:** Open **Undertale → Properties → Compatibility** and enable **Force the use of a specific Steam Play compatibility tool** (e.g., Proton 10.0 or Proton Experimental). GMLoader patches the Windows `data.win` (v1.08); Undertale's older native Linux `assets/game.unx` depot is incompatible.
2. **Patch from a terminal:** Extract GMLoader and `mods/` (from `mod/mods` or `dist/undertale-overed-gmloader.zip`) into `~/.local/share/Steam/steamapps/common/Undertale/`, set `AutoGameStart=false` and `CompilePostCSX=true` in `GMLoader.ini` so GMLoader skips launching `UNDERTALE.exe` outside Steam, and run `GMLoader.exe` once in an interactive terminal (it requires a real terminal for console input/title calls):
   ```bash
   cd ~/.local/share/Steam/steamapps/common/Undertale
   WINEPREFIX="$HOME/.local/share/Steam/steamapps/compatdata/391540/pfx" \
     "$HOME/.local/share/Steam/steamapps/common/Proton 10.0/files/bin/wine64" GMLoader.exe
   ```
   Press any key when GMLoader finishes patching `data.win`, then launch Undertale normally from Steam.
3. **Steam Input & prompts:** When Steam Input is active on Linux or Steam Deck, Proton presents PlayStation, Switch, and Deck controllers as XInput devices, so `AUTO` shows Xbox prompts. Choose your controller in the in-game **PROMPTS** stepper (Title Screen Settings or Overworld `CFG`) or disable Steam Input for Undertale in Steam Properties.
4. **Saves, config, and restoring:** Under Proton, `config.ini` and `achievements.ini` are stored alongside your saves in `~/.local/share/Steam/steamapps/compatdata/391540/pfx/drive_c/users/steamuser/AppData/Local/UNDERTALE/`. To restore vanilla, copy `backup.win` back over `data.win` or verify files in Steam (and delete any stale `backup.win` before re-patching with GMLoader).

---

## Building & Verifying from Source

Requires Python 3 (with Pillow), ImageMagick (`magick`), Proton Wine (tested with Proton 10.0), and Rust/Cargo (`rustc` + `cargo`) along with local Undertale v1.08 and console reference files (override paths via environment variables such as `UNDERTALE_STEAM_DIR`, `GMLOADER_ZIP`, `BUTTERSCOTCH_SRC`, and `UNDERTALE_REF_DIR` if stored outside the default parent directory).

```bash
# Regenerate pixel-art prompt sprites, trophy icons, and Frisk running strips
python3 tools/generate_assets.py

# Extract console sprites, 1080p borders, audio, and packed dialogue locally into
# gitignored build/console_assets/ from the Xbox PC port patch (and optional Switch romfs/)
python3 tools/extract_console_assets.py

# Build mod data.win, verify decompilation, package zip, generate bsdiff patch,
# and compile the self-contained Rust installer into dist/undertale-overed-installer
python3 tools/build_and_verify.py --build-installer

# Optionally run headless Butterscotch runtime checks against Overed and localized builds
python3 tools/verify_butterscotch.py --localization /path/to/localization/data.win
```

Or build the Rust installer crate by itself:

```bash
cd installer
cargo test --offline
cargo build --release --locked
```

When `dist/undertale-overed-v1.08.bsdiff`, `dist/patch-manifest.json`, and `dist/undertale-overed-gmloader.zip` are present before `cargo build`, `installer/build.rs` embeds them into the compiled `undertale-overed-installer` binary automatically.

---

## Credits & Contributors

- **Toby Fox & 8-4 Ltd.** — *Undertale*, PlayStation trophy system, Dog Shrine, Mad Mew Mew, Dog Casino, and official console borders/sprites.
- **Romualdo_123** — *UNDERTALE XBOX VERSION - PC PORT* ([GameBanana #535420](https://gamebanana.com/mods/535420)) used as the local reference for Xbox Dog Casino, Switch Ruined Shrine / Mad Mew Mew, Goner Clam Girl, and 1080p console border parity.
- **带猫 (`@daimaouwu`)** — Frisk running sprites (`spr_friskrund`, `spr_friskrunr`, `spr_friskrunu`) and smooth sprint design from `run_mod`.
- **`undertale_quicksave_mod`** — Overworld menu quicksave pattern reference.
- **Al. Lopez (`AL2009man`)** — [Gamepad Prompt Asset Pack](https://github.com/AL2009man/Gamepad-Prompt-Asset-Pack) (MIT License) for positional/controller prompt references.
- **Senjay-id** — [GMLoader](https://github.com/Senjay-id/GMLoader).
- **UndertaleModTool Team** — [UndertaleModLib & Underanalyzer](https://github.com/UnderminersTeam/UndertaleModTool).
- **SoBiT (`sobitcorp`)** — [FlacMyGame](https://github.com/sobitcorp/FlacMyGame) for the Undertale OST-to-game track mapping, pitch/gain offsets, and splice recipes adapted into the soundtrack replacer.
- **MrPowerGamerBR & Butterscotch Contributors** — [Butterscotch Runner](https://github.com/ButterscotchRunner/Butterscotch) for headless GameMaker runtime verification and WinPack/TranslaTale `TPAG` compatibility reference.
- **`xan105` & SDL Contributors** — [InputFusion](https://github.com/xan105/InputFusion) (LGPL-3.0) and [SDL3](https://github.com/libsdl-org/SDL) for the drop-in 32-bit `xinput1_3.dll` controller proxy.
- **Stefie Justprince (`eifetx`) & Jason Kottke** — [Pixelify Sans](https://github.com/eifetx/Pixelify-Sans) and [Silkscreen](https://github.com/googlefonts/silkscreen) (SIL Open Font License 1.1) embedded in the Rust installer UI.
