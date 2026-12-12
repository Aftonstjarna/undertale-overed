# Undertale QoL Mod (GMLoader)

A GMLoader mod for **Undertale (PC Steam v1.08)** that adds four quality-of-life features to the Windows build:

1. **Dynamic Controller Prompts with In-Game Stepper Override**
2. **In-Game Achievements (based on the 30 PlayStation Trophies)**
3. **Overworld Menu Quicksave & `F5` Hotkey**
4. **Overworld Sprint**

> **Status:** Implemented and verified against Undertale v1.08 (`data.win` compiled cleanly via GMLoader with zero errors/warnings, and all generated sprites, scripts, and patched bytecode entries passed automated decompilation checks). Interactive in-game gameplay testing is pending human verification.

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
- Hold **X**, **Shift**, or your controller's **Cancel** button while moving in the overworld to smoothly accelerate into a sprint using Frisk's custom 4-way running animation.
- Collides safely against walls, preserves Waterfall dark silhouettes and puddle ripples/splashes, keeps the Waterfall umbrella animations intact, and can be toggled `ON` / `OFF` anytime from Settings or the in-game `CFG` menu.

---

## Controls

| Action | Keyboard | Controller (Default) |
| --- | --- | --- |
| Confirm | `Z` / `Enter` | South (`A` / `Cross` / `B` on Switch) |
| Cancel / Hold to Sprint | `X` / `Shift` | East (`B` / `Circle` / `A` on Switch) |
| Overworld Menu | `C` / `Ctrl` | North (`Y` / `Triangle` / `X` on Switch) |
| Instant Quicksave | `F5` | — (use `SAVE` in Overworld Menu) |

---

## Installation (GMLoader)

1. Install **GMLoader** (`v1.0.8` or compatible) into your Undertale PC Steam v1.08 game folder.
2. Copy the `mods/` folder from `mod/mods` (or extract `dist/undertale-qol-gmloader.zip`) into your Undertale folder, merging with GMLoader's `mods/` directory.
3. Run `GMLoader.exe` once to patch `data.win` (GMLoader keeps your original file backed up as `backup.win`), then launch Undertale normally.

### Linux / Steam Deck (Proton)

1. **Force Proton in Steam:** Open **Undertale → Properties → Compatibility** and enable **Force the use of a specific Steam Play compatibility tool** (e.g., Proton 10.0 or Proton Experimental). GMLoader patches the Windows `data.win` (v1.08); Undertale's older native Linux `assets/game.unx` depot is incompatible.
2. **Patch from a terminal:** Extract GMLoader and `mods/` (from `mod/mods` or `dist/undertale-qol-gmloader.zip`) into `~/.local/share/Steam/steamapps/common/Undertale/`, set `AutoGameStart=false` in `GMLoader.ini` so GMLoader skips launching `UNDERTALE.exe` outside Steam, and run `GMLoader.exe` once in an interactive terminal (it requires a real terminal for console input/title calls):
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

Requires Python 3 (with Pillow), ImageMagick (`magick`), and Proton Wine (tested with Proton 10.0) along with the reference archives in `/home/afton/.dev/undertale/`.

```bash
# Regenerate pixel-art prompt sprites, trophy icons, and Frisk running strips
python3 tools/generate_assets.py

# Build and verify in an isolated temporary directory (never touches Steam's data.win)
python3 tools/build_and_verify.py --package
```

`build_and_verify.py` outputs the distributable archive at `dist/undertale-qol-gmloader.zip`.

---

## Credits & Contributors

- **Toby Fox & 8-4 Ltd.** — *Undertale*, PlayStation trophy system, Dog Shrine, and PS4/Vita button sprites.
- **带猫 (`@daimaouwu`)** — Frisk running sprites (`spr_friskrund`, `spr_friskrunr`, `spr_friskrunu`) and smooth sprint design from `run_mod`.
- **`undertale_quicksave_mod`** — Overworld menu quicksave pattern reference.
- **Al. Lopez (`AL2009man`)** — [Gamepad Prompt Asset Pack](https://github.com/AL2009man/Gamepad-Prompt-Asset-Pack) (MIT License) for positional/controller prompt references.
- **Senjay-id** — [GMLoader](https://github.com/Senjay-id/GMLoader).
- **UndertaleModTool Team** — [UndertaleModLib & Underanalyzer](https://github.com/UnderminersTeam/UndertaleModTool).
