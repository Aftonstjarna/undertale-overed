#!/usr/bin/env python3
"""Isolated GMLoader build, decompilation verification, and mod packaging harness."""

import argparse
import hashlib
import os
from pathlib import Path
import pty
import select
import shutil
import struct
import subprocess
import sys
import time
import zipfile

REPO_ROOT = Path(__file__).resolve().parent.parent
REF_ROOT = Path(os.environ.get("UNDERTALE_REF_DIR", str(REPO_ROOT.parent)))
GMLOADER_ZIP = Path(
    os.environ.get(
        "GMLOADER_ZIP",
        str(REF_ROOT / "GMLoader.zip"),
    )
)
STEAM_UNDERTALE_DIR = Path(
    os.environ.get(
        "UNDERTALE_STEAM_DIR",
        str(Path.home() / ".local" / "share" / "Steam" / "steamapps" / "common" / "Undertale"),
    )
)
VANILLA_SHA256 = "b718f8223a5bb31979ffeed10be6140c857b882fc0d0462b89d6287ae38c81c7"
WINE64_BIN = Path(
    os.environ.get(
        "WINE64_BIN",
        str(
            Path.home()
            / ".local"
            / "share"
            / "Steam"
            / "steamapps"
            / "common"
            / "Proton 10.0"
            / "files"
            / "bin"
            / "wine64"
        ),
    )
)

BUILD_DIR = REPO_ROOT / "build"
VERIFY_ENV = BUILD_DIR / "verify_env"
WINEPREFIX = BUILD_DIR / "wineprefix"
DIST_DIR = REPO_ROOT / "dist"


def resolve_vanilla_data_win() -> Path:
    for name in ("data.win", "data.win.vanilla.bak", "backup.win"):
        cand = STEAM_UNDERTALE_DIR / name
        if not cand.is_file():
            continue
        h = hashlib.sha256()
        with cand.open("rb") as fh:
            for chunk in iter(lambda: fh.read(1024 * 1024), b""):
                h.update(chunk)
        if h.hexdigest() == VANILLA_SHA256:
            return cand
    raise SystemExit(
        f"Could not locate vanilla Undertale v1.08 data.win (SHA-256 {VANILLA_SHA256}) in {STEAM_UNDERTALE_DIR}"
    )


def run_gmloader(env_dir: Path, timeout_s: int = 120) -> str:
    env = os.environ.copy()
    env["WINEPREFIX"] = str(WINEPREFIX)
    env["WINEDEBUG"] = "-all"

    master, slave = pty.openpty()
    proc = subprocess.Popen(
        [str(WINE64_BIN), "GMLoader.exe"],
        cwd=str(env_dir),
        stdin=slave,
        stdout=slave,
        stderr=slave,
        env=env,
        close_fds=True,
    )
    os.close(slave)

    out = bytearray()
    start = time.time()
    sent_key = False
    while proc.poll() is None:
        r, _, _ = select.select([master], [], [], 0.25)
        if r:
            try:
                chunk = os.read(master, 4096)
                if not chunk:
                    break
                out.extend(chunk)
                if b"Press any key" in out and not sent_key:
                    os.write(master, b"\r\n")
                    sent_key = True
            except OSError:
                break
        if time.time() - start > timeout_s:
            proc.kill()
            raise TimeoutError(f"GMLoader timed out after {timeout_s}s")

    os.close(master)
    return out.decode(errors="replace")


def write_ini(
    path: Path,
    *,
    check_hash: bool,
    compile_builtin: bool,
    compile_pre: bool,
    compile_gml: bool,
    compile_post: bool = False,
) -> None:
    content = f"""AutoGameStart=false
AutoDeleteBackup=false
CheckHash={"true" if check_hash else "false"}
GameExecutable=UNDERTALE.exe
SupportedDataHash=2737258358963581699
ProcessIsolatedMods=false
ConvertMode=false
ExportMode=false
BackupData=backup.win
GameData=data.win
ModsDirectory=mods
TexturesDirectory=mods\\textures
BackgroundTextureDirectory=mods\\textures\\backgrounds
NoStripTexturesDirectory=mods\\textures\\nostrip
TexturesConfigDirectory=mods\\config\\textures_properties
BackgroundsConfigDirectory=mods\\config\\textures_properties\\backgrounds
AudioDirectory=mods\\audio
AudioConfigDirectory=mods\\config\\audio_properties
ShaderDirectory=mods\\shader
ConfigDirectory=mods\\config
GMLCodeDirectory=mods\\code
GMLCodePatchDirectory=mods\\config\\code_patch
CollisionDirectory=mods\\code\\collision
ASMDirectory=mods\\code\\asm
PrependGMLDirectory=mods\\code\\prependgml
AppendGMLDirectory=mods\\code\\appendgml
AppendGMLCollisionDirectory=mods\\code\\appendgml\\collision
NewObjectDirectory=mods\\config\\new_object
ExistingObjectDirectory=mods\\config\\existing_object
RoomDirectory=mods\\room
ImportPreCSX=mods\\csx\\pre
ImportBuiltinCSX=mods\\csx\\builtin
ImportPostCSX=mods\\csx\\post
ImportAfterCSX=mods\\csx\\after
CompilePreCSX={"true" if compile_pre else "false"}
CompileBuiltinCSX={"true" if compile_builtin else "false"}
CompilePostCSX={"true" if compile_post else "false"}
CompileAfterCSX=false
CompileGML={"true" if compile_gml else "false"}
CompileASM=true
DefaultSpriteX=0
DefaultSpriteY=0
DefaultSpriteSpeedType=0
DefaultSpriteFrameSpeed=15
DefaultSpriteBoundingBoxType=0
DefaultSpriteBoundingBoxLeft=0
DefaultSpriteBoundingBoxRight=0
DefaultSpriteBoundingBoxBottom=0
DefaultSpriteBoundingBoxTop=0
DefaultSpriteSepMasksType=0
DefaultSpriteTransparent=false
DefaultSpriteSmooth=false
DefaultSpritePreload=false
DefaultSpriteSpecialVer=3
"""
    path.write_text(content, encoding="utf-8")


def build_mod() -> None:
    if VERIFY_ENV.exists():
        shutil.rmtree(VERIFY_ENV)
    VERIFY_ENV.mkdir(parents=True, exist_ok=True)
    WINEPREFIX.mkdir(parents=True, exist_ok=True)

    print("1. Extracting GMLoader into isolated build/verify_env...")
    with zipfile.ZipFile(GMLOADER_ZIP, "r") as zf:
        zf.extractall(VERIFY_ENV)

    vanilla_src = resolve_vanilla_data_win()
    print(f"2. Copying vanilla Undertale v1.08 data.win from {vanilla_src.name}...")
    shutil.copy2(vanilla_src, VERIFY_ENV / "data.win")
    vanilla_size = vanilla_src.stat().st_size

    console_extractor = REPO_ROOT / "tools" / "extract_console_assets.py"
    if console_extractor.is_file():
        subprocess.run([sys.executable, str(console_extractor)], check=True)

    print("3. Installing mod/mods overlay...")
    shutil.copytree(REPO_ROOT / "mod" / "mods", VERIFY_ENV / "mods", dirs_exist_ok=True)

    console_dir = BUILD_DIR / "console_assets"
    text_index_path = console_dir / "console_text_index.json"
    if console_dir.is_dir() and text_index_path.is_file():
        import json
        import re

        print("3b. Staging locally extracted console assets & resolving scr_ctext keys...")
        for sub_src, sub_dst in (
            ("textures", VERIFY_ENV / "mods" / "textures"),
            ("textures_properties", VERIFY_ENV / "mods" / "config" / "textures_properties"),
            ("audio", VERIFY_ENV / "mods" / "console_assets" / "audio"),
            ("code", VERIFY_ENV / "mods" / "code"),
        ):
            src_p = console_dir / sub_src
            if src_p.is_dir():
                shutil.copytree(src_p, sub_dst, dirs_exist_ok=True)

        text_idx = json.loads(text_index_path.read_text(encoding="utf-8"))
        ctext_re = re.compile(r'scr_ctext\("([^"]+)"\)')

        def _rewrite_ctext(match: re.Match[str]) -> str:
            key = match.group(1)
            if key not in text_idx:
                raise SystemExit(f"Unknown scr_ctext key during staging: {key}")
            return f"mod_ctext({text_idx[key]})"

        for target_file in list((VERIFY_ENV / "mods" / "code").glob("*.gml")) + list(
            (VERIFY_ENV / "mods" / "config" / "code_patch").glob("*.yaml")
        ):
            orig_txt = target_file.read_text(encoding="utf-8")
            new_txt = ctext_re.sub(_rewrite_ctext, orig_txt)
            if new_txt != orig_txt:
                target_file.write_text(new_txt, encoding="utf-8")

    write_ini(
        VERIFY_ENV / "GMLoader.ini",
        check_hash=True,
        compile_builtin=True,
        compile_pre=True,
        compile_gml=True,
        compile_post=True,
    )

    print("4. Running GMLoader compile pass under Proton Wine...")
    run_gmloader(VERIFY_ENV, timeout_s=120)

    log_path = VERIFY_ENV / "GMLoader.log"
    log_text = log_path.read_bytes().decode("utf-8", errors="replace")
    errors = [ln for ln in log_text.splitlines() if "[ERR]" in ln or "[WRN]" in ln or "Exception" in ln]
    if errors:
        print("GMLoader reported warnings/errors:")
        for ln in errors[:30]:
            print("  ", ln)
        raise SystemExit(1)

    patched_win = VERIFY_ENV / "data.win"
    with patched_win.open("rb") as fh:
        magic, _ = struct.unpack("<4sI", fh.read(8))
    if magic != b"FORM":
        raise SystemExit(f"Invalid patched data.win header: {magic!r}")

    patched_size = patched_win.stat().st_size
    if patched_size <= vanilla_size:
        raise SystemExit(f"Patched data.win did not grow ({patched_size} <= {vanilla_size})")
    print(f"   Compile succeeded cleanly (data.win {vanilla_size} -> {patched_size} bytes).")


def verify_patched_data() -> None:
    print("5. Running deep decompilation & asset verification pass...")
    backup_win = VERIFY_ENV / "backup.win"
    if backup_win.exists():
        backup_win.unlink()

    pre_dir = VERIFY_ENV / "mods" / "csx" / "pre"
    pre_dir.mkdir(parents=True, exist_ok=True)
    report_path = VERIFY_ENV / "verify_report.txt"

    expected_scripts = [
        "mod_prompts_init",
        "mod_prompts_save",
        "mod_prompts_update",
        "mod_prompts_effective_style",
        "mod_prompts_style_name",
        "scr_replace_buttons_pc",
        "scr_getbuttonsprite",
        "mod_achievements_init",
        "mod_achievements_save",
        "mod_achievements_draw_toast",
        "mod_achievements_draw_menu",
        "trophy_init",
        "trophy_unlock",
        "trophy_get_state",
        "mod_quicksave_can_save",
        "mod_set_fullscreen",
        "mod_draw_window_title",
        "mod_controls_gp_check",
        "mod_controls_gp_any_check",
        "mod_controls_gp_is_ignored",
        "mod_controls_gp_pressed",
        "mod_controls_gp_sprite",
        "mod_controls_key_name",
        "mod_controls_sprint_held",
        "mod_controls_quicksave_pressed",
        "mod_controls_reset_defaults",
        "mod_controls_move_update",
        "mod_controls_draw_menu",
        "mod_display_mode_name",
        "mod_border_name",
        "mod_display_update",
        "mod_draw_screen_border",
        "mod_draw_armor",
        "mod_options_draw_menu",
        "mod_60fps_should_run",
        "mod_60fps_reset",
        "mod_60fps_begin_step",
        "mod_60fps_pre_draw",
        "mod_ctext",
        "mod_console_text_init",
        "mod_border_next",
        "scr_heartl_holdl",
        "scr_heartl_holdr",
        "scr_heartl_holdu",
        "scr_heartl_holdd",
        "scr_heartr_holdl",
        "scr_heartr_holdr",
        "scr_heartr_holdu",
        "scr_heartr_holdd",
        "scr_hb_add",
        "scr_halfheart_damage",
        "scr_rumble_hd",
    ]
    expected_code_checks = {
        "gml_Object_obj_time_Create_0": ["mod_prompts_init", "application_surface_enable"],
        "gml_Object_obj_time_Step_1": ["mod_prompts_update", "mod_display_update", "mod_60fps_begin_step", "mod_controls_quicksave_pressed", "mod_quicksave_can_save", "mod_set_fullscreen", "mod_fullscreen", "mod_bug_fixes", "mod_controls_move_update", "mod_mv_u"],
        "gml_Object_obj_time_Draw_64": ["mod_achievements_draw_toast", "mod_draw_window_title"],
        "gml_Object_obj_time_Draw_76": ["mod_60fps_pre_draw", "display_set_gui_size"],
        "gml_Object_obj_time_Draw_77": ["mod_draw_screen_border", "mod_display_wide_active"],
        "gml_Script_mod_draw_window_title": ["window_get_caption", "mod_title_overlay"],
        "gml_Script_control_update": ["mod_gp_slot", "mod_gp_b0", "mod_kb_b0", "mod_controls_gp_check", "mod_controls_gp_any_check"],
        "gml_Script_scr_replace_buttons_pc": ["mod_prompts_effective_style", "mod_controls_key_name"],
        "gml_Script_scr_getbuttonsprite": ["mod_controls_gp_sprite"],
        "gml_Object_obj_settingsmenu_Create_0": ["mod_ach_open", "mod_ctrl_open", "mod_opt_open"],
        "gml_Object_obj_settingsmenu_Step_0": ["mod_prompts_save"],
        "gml_Object_obj_settingsmenu_Draw_0": ["PROMPTS", "DISPLAY", "BORDER", "OVERED", "TROPHIES", "CONTROLS", "mod_options_draw_menu", "mod_achievements_draw_menu", "mod_controls_draw_menu"],
        "gml_Object_obj_overworldcontroller_Create_0": ["mod_cfg_cursor"],
        "gml_Object_obj_overworldcontroller_Draw_0": ["mod_quicksave_can_save", "mod_options_draw_menu", "mod_achievements_draw_menu", "mod_controls_draw_menu", "DISPLAY", "BORDER", "OVERED", "CONTROLS", "PROMPTS"],
        "gml_Object_obj_mainchara_Create_0": ["frisk_xrun_frame", "rq_sprinting"],
        "gml_Object_obj_mainchara_Step_0": ["mod_60fps_sub", "mod_sprint_enabled", "mod_controls_sprint_held", "spr_friskrunr", "place_meeting", "mod_bug_fixes"],
        "gml_Object_obj_mainchara_Step_2": ["mod_display_wide_active", "clamp"],
        "gml_Object_obj_mainchara_Draw_0": ["spr_friskrunr", "room_water_waterfall3", "inwater", "mod_draw_armor"],
        "gml_Object_obj_heart_Step_0": ["mod_60fps_sub", "mod_bug_fixes", "obj_uborder.y"],
        "gml_Object_obj_heart_sansbattle_Step_0": ["mod_bug_fixes", "mod_mv_u"],
        "gml_Script_mod_controls_draw_menu": ["MOVE UP", "mod_map_gp_prev"],
        "gml_Object_obj_dogshrine_Create_0": ["dogshrine"],
        "gml_Object_obj_kitchenchecker_Create_0": ["obj_doorXmusicfade"],
        "gml_Object_obj_kitchenchecker_Alarm_2": ["obj_doorXmusicfade"],
        "gml_Object_obj_npc_room_Create_0": ["spr_ds_donationbox_trash"],
        "gml_Object_obj_titleimage_Draw_0": ["mod_prompts_effective_style"],
        "gml_Script_scr_namingscreen": ["mod_prompts_effective_style"],
        "gml_Object_obj_pressZ_Draw_0": ["mod_prompts_effective_style"],
        "gml_Object_obj_controlspear_Draw_0": ["mod_prompts_effective_style"],
        "gml_Object_obj_papdate_Step_0": ["mod_prompts_effective_style"],
        "gml_Object_obj_smallfrog_Alarm_0": ["mod_prompts_effective_style"],
        "gml_Object_obj_readable_room1_Alarm_0": ["mod_prompts_effective_style"],
        "gml_Object_obj_piano_Draw_0": ["mod_prompts_effective_style"],
        "gml_Object_obj_paino_Draw_0": ["mod_prompts_effective_style"],
        "gml_Object_obj_doorXmusicfade_Other_19": ["obj_mod_shrine_picker"],
        "gml_Object_obj_doorXmusicfade_Alarm_2": ["room_dogshrine_ruined", "room_dogshrine_xbox"],
        "gml_Script_scr_battlegroup": ["obj_mewmew_boss", "case 141"],
        "gml_Script_scr_monstersetup": ["global.monstertype[myself] == 77"],
        "gml_Object_obj_clamgirl_Step_1": ["spr_clam_goner_b", "snd_mysterygo"],
        "gml_Object_obj_inuslot_Step_0": ["trophy_unlock", "snd_slot_win"],
        "gml_Object_obj_dogshrine3_Step_0": ["caster_loop", "obj_dogdozer", "obj_inuslot"],
        "gml_Object_obj_mewmew_boss_Step_0": ["obj_mewmew_body", "mod_ctext"],
        "gml_Object_obj_mod_shrine_picker_Step_0": ["room_goto", "obj_persistentfader"],
    }

    csx_lines = [
        "using System;",
        "using System.IO;",
        "using System.Linq;",
        "using System.Text;",
        "using System.Collections.Generic;",
        "using UndertaleModLib;",
        "using UndertaleModLib.Models;",
        "using UndertaleModLib.Decompiler;",
        "using Underanalyzer.Decompiler;",
        "",
        "var errors = new List<string>();",
        "var sb = new StringBuilder();",
        "var ctx = new GlobalDecompileContext(Data);",
        "",
        "void CheckSprite(string name, int expectedFrames, int expW, int expH) {",
        "    var s = Data.Sprites.ByName(name);",
        "    if (s == null) { errors.Add(\"Missing sprite: \" + name); return; }",
        "    if (s.Textures.Count != expectedFrames) errors.Add($\"Sprite {name} frames={s.Textures.Count}, expected {expectedFrames}\");",
        "    if (s.Width != expW || s.Height != expH) errors.Add($\"Sprite {name} size={s.Width}x{s.Height}, expected {expW}x{expH}\");",
        "}",
        "CheckSprite(\"spr_friskrunr\", 8, 20, 30);",
        "CheckSprite(\"spr_friskrund\", 4, 20, 30);",
        "CheckSprite(\"spr_friskrunu\", 4, 20, 30);",
        "CheckSprite(\"spr_trophy_bronze\", 1, 25, 25);",
        "CheckSprite(\"spr_trophy_silver\", 1, 25, 25);",
        "CheckSprite(\"spr_trophy_gold\", 1, 25, 25);",
        "CheckSprite(\"spr_trophy_platinum\", 1, 25, 25);",
        "CheckSprite(\"spr_trophy_locked\", 1, 25, 25);",
        "CheckSprite(\"button_xbox_a\", 1, 13, 14);",
        "CheckSprite(\"button_nsw_b\", 1, 13, 14);",
        "CheckSprite(\"button_deck_a\", 1, 13, 14);",
        "CheckSprite(\"button_gen_south\", 1, 12, 14);",
        "var borderLine = Data.Sprites.ByName(\"spr_mod_border_line\");",
        "if (borderLine == null || (borderLine.Width != 960 && borderLine.Width != 1920)) errors.Add(\"Bad spr_mod_border_line dimensions\");",
        "var borderRuins = Data.Sprites.ByName(\"spr_mod_border_ruins\");",
        "if (borderRuins == null || (borderRuins.Width != 960 && borderRuins.Width != 1920)) errors.Add(\"Bad spr_mod_border_ruins dimensions\");",
        "var borderRad = Data.Sprites.ByName(\"spr_mod_border_rad\");",
        "if (borderRad == null || (borderRad.Width != 960 && borderRad.Width != 1920)) errors.Add(\"Bad spr_mod_border_rad dimensions\");",
        "if (Data.Strings.Count > 65535) errors.Add($\"STRG count {Data.Strings.Count} exceeded 65535 limit!\");",
        "sb.AppendLine($\"STRG={Data.Strings.Count}/65535\");",
        "int dsIdx = Data.Rooms.IndexOf(Data.Rooms.ByName(\"room_dogshrine\"));",
        "int r2Idx = Data.Rooms.IndexOf(Data.Rooms.ByName(\"room_dogshrine_ruined\"));",
        "int r3Idx = Data.Rooms.IndexOf(Data.Rooms.ByName(\"room_dogshrine_mewmew\"));",
        "int r4Idx = Data.Rooms.IndexOf(Data.Rooms.ByName(\"room_dogshrine_xbox\"));",
        "if (dsIdx < 0 || r2Idx != dsIdx + 1 || r3Idx != dsIdx + 2 || r4Idx != dsIdx + 3)",
        "    errors.Add($\"Bad console room order: ds={dsIdx} ruined={r2Idx} mewmew={r3Idx} xbox={r4Idx}\");",
        "foreach (var oname in new[] { \"obj_hearthalf\", \"obj_mewmew_body\", \"obj_halfbullet_gen\", \"obj_mewmew_boss\", \"obj_dogshrine2\", \"obj_halfbullet\", \"obj_dogshrine_door\", \"obj_mewmew_npc\", \"obj_dogmarker\", \"obj_dogdozer\", \"obj_dogshrine3\", \"obj_inuslot\", \"obj_ds3_box\", \"obj_ds3_numberpicker\", \"obj_ds3_donationlist\", \"obj_mod_shrine_picker\" }) {",
        "    if (Data.GameObjects.ByName(oname) == null) errors.Add(\"Missing GameObject: \" + oname);",
        "}",
        "foreach (var sname in new[] { \"mus_dogshrine_xbox\", \"mus_dogshrine_xbox_ext\", \"mus_mewmew\", \"mus_mewmew_ext\", \"mus_sfx_dogseal\", \"snd_slot_bigiwn\", \"snd_slot_get\", \"snd_slot_set\", \"snd_slot_start\", \"snd_slot_win\" }) {",
        "    if (Data.Sounds.ByName(sname) == null) errors.Add(\"Missing Sound: \" + sname);",
        "}",
        "if (Data.Backgrounds.ByName(\"bg_shrinemockup\")?.Texture == null) errors.Add(\"Missing bg_shrinemockup background texture\");",
        "if (Data.Backgrounds.ByName(\"bg_shrinemockup_3\")?.Texture == null) errors.Add(\"Missing bg_shrinemockup_3 background texture\");",
        "CheckSprite(\"spr_armor_ribbon_d\", 1, 20, 30);",
        "CheckSprite(\"spr_armor_cowboy_r\", 1, 20, 30);",
        "CheckSprite(\"spr_armor_temmie_u\", 1, 20, 30);",
        "",
        "var runr = Data.Sprites.ByName(\"spr_friskrunr\");",
        "if (runr != null && (runr.MarginTop != 19 || runr.MarginBottom != 29)) errors.Add($\"spr_friskrunr bbox top={runr.MarginTop} bottom={runr.MarginBottom}\");",
        "",
        "foreach (var sn in new[] { " + ", ".join(f'"{s}"' for s in expected_scripts) + " }) {",
        "    if (Data.Scripts.ByName(sn) == null) errors.Add(\"Missing Data.Scripts entry: \" + sn);",
        "    if (Data.Code.ByName(\"gml_Script_\" + sn) == null) errors.Add(\"Missing Data.Code entry: gml_Script_\" + sn);",
        "}",
        "",
        "string Decompile(string codeName) {",
        "    var c = Data.Code.ByName(codeName);",
        "    if (c == null) { errors.Add(\"Missing code: \" + codeName); return \"\"; }",
        "    try { return new DecompileContext(ctx, c, Data.ToolInfo.DecompilerSettings).DecompileToString(); }",
        "    catch (Exception ex) { errors.Add($\"Decompile failed {codeName}: {ex.Message}\"); return \"\"; }",
        "}",
        "",
    ]

    for cname, needles in expected_code_checks.items():
        csx_lines.append(f"{{")
        csx_lines.append(f"    var txt = Decompile(\"{cname}\");")
        for needle in needles:
            csx_lines.append(f"    if (!txt.Contains(\"{needle}\")) errors.Add(\"Code {cname} missing expected symbol: {needle}\");")
        csx_lines.append(f"}}")

    csx_lines += [
        "var ds = Decompile(\"gml_Object_obj_dogshrine_Create_0\");",
        "if (ds.Contains(\"osflavor != 4\")) errors.Add(\"obj_dogshrine_Create_0 still blocks non-console osflavor\");",
        "var xboxSndIdx = Data.Sounds.IndexOf(Data.Sounds.ByName(\"mus_dogshrine_xbox\"));",
        "var ds3Step = Decompile(\"gml_Object_obj_dogshrine3_Step_0\");",
        "if (!ds3Step.Contains(\"mus_dogshrine_xbox\") && !ds3Step.Contains(xboxSndIdx.ToString())) errors.Add(\"obj_dogshrine3_Step_0 missing mus_dogshrine_xbox reference\");",
        "var pickerStep = Decompile(\"gml_Object_obj_mod_shrine_picker_Step_0\");",
        "if (!pickerStep.Contains(\"room_dogshrine_ruined\") && !pickerStep.Contains(r2Idx.ToString())) errors.Add(\"obj_mod_shrine_picker_Step_0 missing room_dogshrine_ruined reference\");",
        "if (!pickerStep.Contains(\"room_dogshrine_xbox\") && !pickerStep.Contains(r4Idx.ToString())) errors.Add(\"obj_mod_shrine_picker_Step_0 missing room_dogshrine_xbox reference\");",
        "",
        "sb.AppendLine(\"ERRORS=\" + errors.Count);",
        "foreach (var e in errors) sb.AppendLine(\"ERR: \" + e);",
        f"File.WriteAllText(@\"Z:{report_path}\", sb.ToString());",
        "Environment.Exit(0);",
    ]

    (pre_dir / "01_verify_patched.csx").write_text("\n".join(csx_lines), encoding="utf-8")
    write_ini(
        VERIFY_ENV / "GMLoader.ini",
        check_hash=False,
        compile_builtin=False,
        compile_pre=True,
        compile_gml=False,
    )
    run_gmloader(VERIFY_ENV, timeout_s=60)

    if not report_path.exists():
        raise SystemExit("Verification script did not produce verify_report.txt")
    report = report_path.read_text(encoding="utf-8")
    print(report.strip())
    if "ERRORS=0" not in report:
        raise SystemExit("Verification failed!")


DEFAULT_BUTTERSCOTCH_SRC = Path(
    os.environ.get("BUTTERSCOTCH_SRC", str(REF_ROOT / "Butterscotch"))
)
DEFAULT_LOC_DATA_WIN = (
    Path(os.environ["UNDERTALE_LOC_DATA_WIN"])
    if os.environ.get("UNDERTALE_LOC_DATA_WIN")
    else None
)


def verify_headless_runtime(
    butterscotch_src: Path,
    *,
    localization: Path | None = None,
    installer_bin: Path | None = None,
) -> None:
    cached_bs = BUILD_DIR / "butterscotch-noop" / "butterscotch"
    if not (butterscotch_src / "CMakeLists.txt").is_file() and not cached_bs.is_file():
        print(
            f"5b. Skipping Butterscotch headless runtime check (not found at {butterscotch_src})."
        )
        return

    cmd = [
        sys.executable,
        str(REPO_ROOT / "tools" / "verify_butterscotch.py"),
        "--data-win",
        str(VERIFY_ENV / "data.win"),
        "--butterscotch-src",
        str(butterscotch_src),
    ]
    if localization is not None:
        cmd.extend(["--localization", str(localization)])
    if installer_bin is not None:
        cmd.extend(["--installer-bin", str(installer_bin)])

    print("5b. Running Butterscotch headless runtime verification...")
    subprocess.run(cmd, check=True)


def package_dist() -> Path:
    DIST_DIR.mkdir(parents=True, exist_ok=True)
    out_zip = DIST_DIR / "undertale-overed-gmloader.zip"
    mods_root = REPO_ROOT / "mod" / "mods"
    with zipfile.ZipFile(out_zip, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        for file_path in sorted(mods_root.rglob("*")):
            if file_path.is_file():
                rel = file_path.relative_to(REPO_ROOT / "mod")
                zf.write(file_path, rel)
    print(f"6. Packaged GMLoader mod archive: {out_zip}")
    return out_zip


def build_installer() -> Path:
    DIST_DIR.mkdir(parents=True, exist_ok=True)
    installer_dir = REPO_ROOT / "installer"
    exe_name = "undertale-overed-installer.exe" if sys.platform == "win32" else "undertale-overed-installer"
    bin_path = installer_dir / "target" / "release" / exe_name

    subprocess.run(
        ["cargo", "build", "--release", "--locked"],
        cwd=str(installer_dir),
        check=True,
    )

    vanilla_src = resolve_vanilla_data_win()
    patch_path = DIST_DIR / "undertale-overed-v1.08.bsdiff"
    manifest_path = DIST_DIR / "patch-manifest.json"
    patched_data = VERIFY_ENV / "data.win"
    subprocess.run(
        [
            str(bin_path),
            "generate-patch",
            "--vanilla",
            str(vanilla_src),
            "--patched",
            str(patched_data),
            "--output",
            str(patch_path),
            "--manifest",
            str(manifest_path),
        ],
        check=True,
    )

    subprocess.run(
        ["cargo", "build", "--release", "--locked"],
        cwd=str(installer_dir),
        check=True,
    )

    out_bin = DIST_DIR / bin_path.name
    tmp_bin = out_bin.with_name(f"{bin_path.name}.new")
    shutil.copy2(bin_path, tmp_bin)
    tmp_bin.replace(out_bin)
    print(f"7. Built self-contained Rust installer: {out_bin}")
    return out_bin


def main() -> None:
    parser = argparse.ArgumentParser(description="Build and verify Undertale Overed GMLoader mod in isolation.")
    parser.add_argument("--package", action="store_true", help="Create dist/undertale-overed-gmloader.zip")
    parser.add_argument(
        "--build-installer",
        action="store_true",
        help="Generate bsdiff patch/manifest and build self-contained dist/undertale-overed-installer (implies --package)",
    )
    parser.add_argument(
        "--skip-headless",
        action="store_true",
        help="Skip headless Butterscotch runtime verification",
    )
    parser.add_argument(
        "--butterscotch-src",
        type=Path,
        default=DEFAULT_BUTTERSCOTCH_SRC,
        help="Path to Butterscotch source tree (or set BUTTERSCOTCH_SRC)",
    )
    parser.add_argument(
        "--localization",
        type=Path,
        help="Optional Undertale v1.08 localization data.win to verify after building installer",
    )
    args = parser.parse_args()

    build_mod()
    verify_patched_data()
    if not args.skip_headless:
        verify_headless_runtime(args.butterscotch_src)
    if args.package or args.build_installer:
        package_dist()
    if args.build_installer:
        installer_bin = build_installer()
        if not args.skip_headless:
            loc_path = args.localization or (
                DEFAULT_LOC_DATA_WIN
                if DEFAULT_LOC_DATA_WIN is not None and DEFAULT_LOC_DATA_WIN.is_file()
                else None
            )
            if loc_path is not None:
                verify_headless_runtime(
                    args.butterscotch_src,
                    localization=loc_path,
                    installer_bin=installer_bin,
                )
    print("ALL CHECKS PASSED.")


if __name__ == "__main__":
    main()
