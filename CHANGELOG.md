# Changelog

All notable user-facing changes in Undertale Overed are documented in this file.

## [0.1.0-pre.1] - Pre-Release

Initial public pre-release of **Undertale Overed** for **Undertale PC Steam v1.08** (installer version `0.1.0`).

### Features
- **Dynamic Controller Prompts & Override:** Automatic glyph switching across Xbox, PlayStation, Nintendo Switch, Steam Deck, Generic, and Keyboard prompts, with an in-game stepper override in Settings and Overworld `CFG`.
- **In-Game Trophies:** All 30 PlayStation trophies implemented with slide-in unlock notifications, persisted progress (`achievements.ini`), and a scrollable Trophies viewer.
- **Overworld Quicksave & Sprint:** Instant `F5` (or mapped controller button) quicksave with toast notification, Overworld menu `SAVE` option, and smooth toggleable sprint (`Shift` / East button) with 4-way running animations.
- **Press-to-Map Controls Menu:** Remap Confirm, Cancel, Menu, Sprint, Quicksave, and directional movement keys directly in Settings or `CFG`, with `Start` aliased to Overworld Menu by default.
- **Display Modes & Console Borders:** Switch between `4:3`, `16:9 BORDERS`, and room-clamped `16:9 WIDE`, plus console borders (`DYNAMIC`, `SIMPLE`, `SEPIA`, area borders, `ANIME`, `DOG`, `XBOX`) and fullscreen persistence on startup.
- **Window Title HUD:** Displays Undertale's live window title gags in the top-left corner for fullscreen and Gamescope sessions.
- **60 FPS Render Interpolation & Visible Armor:** Optional 60 FPS overworld/soul smoothing (preserving 30 Hz gameplay timings) and directional overworld armor sprites.
- **Vanilla Bug Fixes & Steam Screenshots:** Fixes vanilla hitbox border typos, Windows gamepad Blue Soul jump release and focus-stuck keys, and hooked GMS 1.4 Steam screenshot requests (`F12` / Steam + R1).
- **Console Content (Pending Human Gameplay Testing):** Kitchen-sink picker for the PS4 Dog Shrine, Nintendo Switch Ruined Shrine & Mad Mew Mew boss fight (with Goner Clam Girl), and Xbox Dog Casino & slot machine.
- **Cross-Platform Installer (`undertale-overed-installer`):** GUI and CLI direct `bsdiff` patching, GMLoader overlay extraction, localization `data.win` merging (standard IFF and WinPack/TranslaTale), FLAC/audio OST replacement (pending human testing), Linux Wayland desktop icon registration, and bundled 32-bit `xinput1_3.dll` SDL3 controller proxy (`xan105/InputFusion` v0.5.0-pre1) with Proton-tuned `InputFusion.ini`.
