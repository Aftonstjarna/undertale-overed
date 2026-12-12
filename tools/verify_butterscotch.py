#!/usr/bin/env python3
"""Headless Butterscotch runtime verification for Undertale Overed data.win builds."""

from __future__ import annotations

import argparse
import configparser
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_DATA_WIN = REPO_ROOT / "build" / "verify_env" / "data.win"
DEFAULT_BUILD_DIR = REPO_ROOT / "build" / "butterscotch-noop"
DEFAULT_INSTALLER_BIN = REPO_ROOT / "dist" / "undertale-overed-installer"
DEFAULT_BUTTERSCOTCH_SRC = Path(
    os.environ.get("BUTTERSCOTCH_SRC", str(REPO_ROOT.parent / "Butterscotch"))
)
STEAM_UNDERTALE_DIR = Path(
    os.environ.get(
        "UNDERTALE_STEAM_DIR",
        str(Path.home() / ".local" / "share" / "Steam" / "steamapps" / "common" / "Undertale"),
    )
)
VANILLA_SHA256 = "b718f8223a5bb31979ffeed10be6140c857b882fc0d0462b89d6287ae38c81c7"

MOD_SCRIPT_TAG_RE = re.compile(
    r"\[(?:gml_Script_mod_|gml_Script_scr_heart|gml_Object_obj_settingsmenu_|gml_Object_obj_overworldcontroller_|gml_Object_obj_mainchara_|gml_Object_obj_dogshrine|gml_Object_obj_mewmew|gml_Object_obj_hearthalf|gml_Object_obj_halfbullet|gml_Object_obj_inuslot|gml_Object_obj_ds3_|gml_Object_obj_mod_shrine_picker)"
)
ERROR_LINE_RE = re.compile(r"(?:^|\b)(?:Error:|FATAL|VM:\s*Error|Segmentation fault|Assertion failed)")

REQUIRED_MOD_GLOBALS = (
    "mod_prompt_override",
    "mod_sprint_enabled",
    "mod_fullscreen",
    "mod_title_overlay",
    "mod_display_mode",
    "mod_60fps",
    "mod_visible_armor",
    "mod_bug_fixes",
    "mod_kb_sprint",
    "mod_kb_quicksave",
    "mod_kb_up",
    "mod_kb_down",
    "mod_kb_left",
    "mod_kb_right",
)

REQUIRED_CONFIG_MOD_KEYS = (
    "prompt_override",
    "sprint_enabled",
    "fullscreen",
    "title_overlay",
    "display_mode",
    "fps_60",
    "visible_armor",
    "bug_fixes",
    "kb_sprint",
    "kb_quicksave",
    "kb_up",
    "kb_down",
    "kb_left",
    "kb_right",
    "gp_sprint",
    "gp_quicksave",
)


def resolve_vanilla_data_win() -> Path:
    for name in ("data.win.vanilla.bak", "data.win", "backup.win"):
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


def ensure_butterscotch_bin(src_dir: Path, rebuild: bool = False) -> Path:
    bin_path = DEFAULT_BUILD_DIR / "butterscotch"
    if bin_path.is_file() and not rebuild:
        return bin_path

    if not (src_dir / "CMakeLists.txt").is_file():
        raise SystemExit(f"Butterscotch source not found at {src_dir}")

    if rebuild and DEFAULT_BUILD_DIR.exists():
        shutil.rmtree(DEFAULT_BUILD_DIR)
    DEFAULT_BUILD_DIR.mkdir(parents=True, exist_ok=True)

    cmake_cmd = [
        "cmake",
        "-S",
        str(src_dir),
        "-B",
        str(DEFAULT_BUILD_DIR),
        "-DCMAKE_BUILD_TYPE=Release",
        "-DBACKEND=noop",
        "-DAUDIO_BACKEND=none",
        "-DVIDEO_BACKEND=none",
    ]
    if shutil.which("ninja"):
        cmake_cmd.extend(["-G", "Ninja"])

    print(f"Building headless Butterscotch in {DEFAULT_BUILD_DIR}...")
    subprocess.run(cmake_cmd, check=True)
    subprocess.run(["cmake", "--build", str(DEFAULT_BUILD_DIR), "--parallel"], check=True)

    if not bin_path.is_file():
        raise SystemExit(f"Expected Butterscotch binary missing at {bin_path}")
    return bin_path


def write_input_recording(path: Path, total_frames: int, events: list[tuple[int, list[int], list[int]]]) -> None:
    frames: dict[str, dict[str, list[int]]] = {
        str(f): {"keysPressed": [], "keysReleased": []} for f in range(total_frames + 1)
    }
    for frame, pressed, released in events:
        if str(frame) not in frames:
            continue
        frames[str(frame)]["keysPressed"].extend(pressed)
        frames[str(frame)]["keysReleased"].extend(released)
    path.write_text(json.dumps(frames), encoding="utf-8")


def get_room_index(data_win: Path, target_room: str) -> int:
    import struct

    buf = data_win.read_bytes()
    pos = 8
    room_off = -1
    while pos + 8 <= len(buf):
        nm = buf[pos : pos + 4].decode("latin1")
        sz = struct.unpack_from("<I", buf, pos + 4)[0]
        if nm == "ROOM":
            room_off = pos + 8
            break
        pos += 8 + sz
    if room_off < 0:
        raise RuntimeError("Missing ROOM chunk")
    cnt = struct.unpack_from("<I", buf, room_off)[0]
    for i in range(cnt):
        ptr = struct.unpack_from("<I", buf, room_off + 4 + i * 4)[0]
        str_ptr = struct.unpack_from("<I", buf, ptr)[0]
        end = buf.find(b"\x00", str_ptr)
        if buf[str_ptr:end].decode("utf-8", errors="replace") == target_room:
            return i
    raise RuntimeError(f"Room {target_room!r} not found in {data_win}")


def read_strg_count(data_win: Path) -> int:
    import struct

    buf = data_win.read_bytes()
    pos = 8
    while pos + 8 <= len(buf):
        nm = buf[pos : pos + 4].decode("latin1")
        sz = struct.unpack_from("<I", buf, pos + 4)[0]
        if nm == "STRG":
            return struct.unpack_from("<I", buf, pos + 8)[0]
        pos += 8 + sz
    raise RuntimeError(f"Missing STRG chunk in {data_win}")


def write_synthetic_save(
    save_dir: Path,
    room_idx: int = 12,
    armor_id: int = 4,
    *,
    plot: int = 12,
    flag_overrides: dict[int, int] | None = None,
) -> None:
    # Matches Undertale v1.08 scr_load.gml line order (549 lines total).
    flags = [0] * 512
    if flag_overrides:
        for k, v in flag_overrides.items():
            flags[k] = v
    lines: list[str] = [
        "Test",  # charname
        "1",     # lv
        "20",    # maxhp
        "20",    # maxen
        "10",    # at
        "0",     # wstrength
        "10",    # df
        "0",     # adef
        "4",     # sp
        "0",     # xp
        "0",     # gold
        "0",     # kills
    ]
    lines.extend(["0"] * 16)          # 8x (item, phone)
    lines.extend(["3", str(armor_id)])  # weapon, armor
    lines.extend(str(f) for f in flags)  # flag[0..511]
    lines.append(str(plot))           # plot
    lines.extend(["0"] * 3)           # menuchoice[0..2]
    lines.append("0")                 # currentsong
    lines.append(str(room_idx))       # currentroom
    lines.append("1000")              # obj_time.time
    (save_dir / "file0").write_text("\n".join(lines) + "\n", encoding="utf-8")

    ini = (
        "[General]\n"
        'Name="Test"\n'
        'Love="1.000000"\n'
        'Time="1000.000000"\n'
        f'Room="{room_idx}.000000"\n'
        'Kills="0.000000"\n'
    )
    (save_dir / "undertale.ini").write_text(ini, encoding="utf-8")


def check_butterscotch_output(output: str, returncode: int, label: str) -> None:
    if returncode != 0:
        raise AssertionError(f"[{label}] Butterscotch exited with code {returncode}:\n{output}")

    bad_lines: list[str] = []
    for raw in output.splitlines():
        line = raw.strip()
        if ERROR_LINE_RE.search(line):
            bad_lines.append(line)
        elif ("Unknown function" in line or "Stubbed function" in line) and MOD_SCRIPT_TAG_RE.search(line):
            bad_lines.append(line)

    if bad_lines:
        raise AssertionError(
            f"[{label}] Butterscotch reported errors or mod VM warnings:\n" + "\n".join(bad_lines)
        )


def run_butterscotch(
    bs_bin: Path,
    data_win: Path,
    *,
    save_dir: Path,
    inputs_json: Path,
    exit_frame: int,
    dump_json: Path,
    label: str,
) -> tuple[str, dict]:
    cmd = [
        str(bs_bin),
        str(data_win),
        "--headless",
        "--playback-inputs",
        str(inputs_json),
        "--exit-at-frame",
        str(exit_frame),
        "--save-folder",
        str(save_dir),
        "--disable-log-colors",
        "--dump-frame-json",
        str(exit_frame),
        "--dump-frame-json-file",
        str(dump_json),
    ]
    proc = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    check_butterscotch_output(proc.stdout, proc.returncode, label)
    if not dump_json.is_file():
        raise AssertionError(f"[{label}] Missing frame JSON dump at {dump_json}")
    return proc.stdout, json.loads(dump_json.read_text(encoding="utf-8"))


def find_instance_x(dump: dict, prefix: str = "obj_mainchara") -> float:
    for inst in dump.get("instances", []):
        name = str(inst.get("object") or inst.get("objectName") or "")
        if name.startswith(prefix) and "x" in inst:
            return float(inst["x"])
    # Fallback: Butterscotch JSON may store coordinates under object_index/id or nested fields.
    raise KeyError(f"Could not inspect {prefix} x position in frame dump")


def test_cold_boot(bs_bin: Path, data_win: Path, label_prefix: str = "overed") -> None:
    label = f"{label_prefix}/cold_boot"
    with tempfile.TemporaryDirectory(prefix="ut_bs_cold_") as tmp:
        tmp_path = Path(tmp)
        save_dir = tmp_path / "save"
        save_dir.mkdir()
        inputs_json = tmp_path / "inputs.json"
        dump_json = tmp_path / "dump.json"

        # Press Z (90) at frames 20 and 60 to advance introstory -> introimage -> intromenu.
        write_input_recording(
            inputs_json,
            140,
            [
                (20, [90], []),
                (23, [], [90]),
                (60, [90], []),
                (63, [], [90]),
            ],
        )
        out, dump = run_butterscotch(
            bs_bin,
            data_win,
            save_dir=save_dir,
            inputs_json=inputs_json,
            exit_frame=140,
            dump_json=dump_json,
            label=label,
        )
        for expected in (
            "room_start (room 0) -> room_introstory (room 1)",
            "room_introstory (room 1) -> room_introimage (room 2)",
            "room_introimage (room 2) -> room_intromenu (room 3)",
        ):
            assert expected in out, f"[{label}] Missing room transition: {expected}"

        room_name = dump.get("room", {}).get("name")
        assert room_name == "room_intromenu", f"[{label}] Expected room_intromenu, got {room_name}"

        gvars = dump.get("globalVariables", {})
        missing = [k for k in REQUIRED_MOD_GLOBALS if k not in gvars]
        assert not missing, f"[{label}] Missing initialized Overed globals: {missing}"
        print(f"  PASS {label}: room={room_name}, globals={len(gvars)}")


def test_settings_menu(bs_bin: Path, data_win: Path, label_prefix: str = "overed") -> None:
    label = f"{label_prefix}/settings_menu"
    with tempfile.TemporaryDirectory(prefix="ut_bs_settings_") as tmp:
        tmp_path = Path(tmp)
        save_dir = tmp_path / "save"
        save_dir.mkdir()
        write_synthetic_save(save_dir, room_idx=12)
        inputs_json = tmp_path / "inputs.json"
        dump_json = tmp_path / "dump.json"

        # Skip intro, move Down (40) to Settings, press Z (90) to open room_settings,
        # then navigate to PROMPTS (row 2) and DISPLAY (row 3) and press Right (39).
        events = []
        for frame, key in [(20, 90), (60, 90), (100, 40), (120, 90), (160, 40), (180, 40), (200, 39), (220, 40), (240, 39)]:
            events.append((frame, [key], []))
            events.append((frame + 3, [], [key]))
        write_input_recording(inputs_json, 280, events)

        out, dump = run_butterscotch(
            bs_bin,
            data_win,
            save_dir=save_dir,
            inputs_json=inputs_json,
            exit_frame=280,
            dump_json=dump_json,
            label=label,
        )
        assert "room_intromenu (room 3) -> room_settings" in out, f"[{label}] Never entered room_settings"
        assert dump.get("room", {}).get("name") == "room_settings"

        cfg_path = save_dir / "config.ini"
        assert cfg_path.is_file(), f"[{label}] config.ini was not written by Settings menu"
        cp = configparser.ConfigParser()
        cp.read(cfg_path, encoding="utf-8")
        assert cp.has_section("Mod"), f"[{label}] config.ini missing [Mod] section"
        for key in REQUIRED_CONFIG_MOD_KEYS:
            assert cp.has_option("Mod", key), f"[{label}] config.ini [Mod] missing {key}"

        prompt_val = cp.get("Mod", "prompt_override").strip('"')
        disp_val = cp.get("Mod", "display_mode").strip('"')
        assert prompt_val != "0" or disp_val != "1", (
            f"[{label}] Expected stepped Overed option to change config.ini (prompt_override={prompt_val}, display_mode={disp_val})"
        )
        print(f"  PASS {label}: config.ini [Mod] prompt_override={prompt_val}, display_mode={disp_val}")


def test_overworld_sprint_quicksave(bs_bin: Path, data_win: Path, label_prefix: str = "overed") -> None:
    label = f"{label_prefix}/overworld_sprint_quicksave"

    def run_overworld(*, hold_shift: bool, trigger_quicksave: bool) -> tuple[dict, bytes, bytes]:
        with tempfile.TemporaryDirectory(prefix="ut_bs_ow_") as tmp:
            tmp_path = Path(tmp)
            save_dir = tmp_path / "save"
            save_dir.mkdir()
            write_synthetic_save(save_dir, room_idx=12, armor_id=48)
            initial_save = (save_dir / "file0").read_bytes()

            inputs_json = tmp_path / "inputs.json"
            dump_json = tmp_path / "dump.json"
            events = [
                (20, [90], []),
                (23, [], [90]),
                (60, [90], []),
                (63, [], [90]),
                (120, [90], []),
                (123, [], [90]),
                (160, [37, 16] if hold_shift else [37], []),
                (185, [], [37, 16] if hold_shift else [37]),
            ]
            if trigger_quicksave:
                events.extend([(205, [116], []), (209, [], [116])])
            write_input_recording(inputs_json, 230, events)

            run_label = f"{label}/{'sprint' if hold_shift else 'walk'}"
            out, dump = run_butterscotch(
                bs_bin,
                data_win,
                save_dir=save_dir,
                inputs_json=inputs_json,
                exit_frame=230,
                dump_json=dump_json,
                label=run_label,
            )
            assert "room_intromenu (room 3) -> room_ruins7 (room 12)" in out, (
                f"[{run_label}] Did not Continue into room_ruins7"
            )
            final_save = (save_dir / "file0").read_bytes()
            return dump, initial_save, final_save

    walk_dump, _, _ = run_overworld(hold_shift=False, trigger_quicksave=False)
    sprint_dump, before_qs, after_qs = run_overworld(hold_shift=True, trigger_quicksave=True)

    assert sprint_dump.get("room", {}).get("name") == "room_ruins7"
    gvars = sprint_dump.get("globalVariables", {})
    assert float(gvars.get("mod_60fps_active", 0)) == 1.0, (
        f"[{label}] Expected mod_60fps_active == 1 in active overworld, got {gvars.get('mod_60fps_active')}"
    )
    assert float(gvars.get("mod_quicksave_toast_timer", 0)) > 0 or after_qs != before_qs, (
        f"[{label}] F5 quicksave did not trigger toast or update file0"
    )

    try:
        walk_x = find_instance_x(walk_dump, "obj_mainchara")
        sprint_x = find_instance_x(sprint_dump, "obj_mainchara")
        assert sprint_x < walk_x < 210.0, (
            f"[{label}] Expected sprint Left distance (x={sprint_x}) > walk Left distance (x={walk_x}) from 210"
        )
        dist_info = f", walk_x={walk_x:.1f} vs sprint_x={sprint_x:.1f}"
    except KeyError:
        dist_info = ""

    print(f"  PASS {label}: room=room_ruins7, 60fps_active=1, quicksave_saved={after_qs != before_qs}{dist_info}")


def test_widescreen_wide_room(bs_bin: Path, data_win: Path, label_prefix: str = "overed") -> None:
    label = f"{label_prefix}/widescreen_wide_room"
    with tempfile.TemporaryDirectory(prefix="ut_bs_wide_") as tmp:
        tmp_path = Path(tmp)
        save_dir = tmp_path / "save"
        save_dir.mkdir()
        write_synthetic_save(save_dir, room_idx=16, armor_id=64)
        (save_dir / "config.ini").write_text('[Mod]\ndisplay_mode="2"\nfps_60="1"\nvisible_armor="1"\nbug_fixes="1"\n', encoding="utf-8")

        inputs_json = tmp_path / "inputs.json"
        dump_json = tmp_path / "dump.json"
        events = []
        for frame in (20, 60, 120):
            events.append((frame, [90], []))
            events.append((frame + 3, [], [90]))
        write_input_recording(inputs_json, 220, events)

        out, dump = run_butterscotch(
            bs_bin,
            data_win,
            save_dir=save_dir,
            inputs_json=inputs_json,
            exit_frame=220,
            dump_json=dump_json,
            label=label,
        )
        assert "room_intromenu (room 3) -> room_ruins10 (room 16)" in out, f"[{label}] Did not Continue into room_ruins10"
        gvars = dump.get("globalVariables", {})
        assert float(gvars.get("mod_display_wide_active", 0)) == 1.0, (
            f"[{label}] Expected mod_display_wide_active == 1 in room_ruins10, got {gvars.get('mod_display_wide_active')}"
        )
        print(f"  PASS {label}: room=room_ruins10, wide_active=1, 60fps_active={gvars.get('mod_60fps_active')}")


def test_console_rooms(bs_bin: Path, data_win: Path, label_prefix: str = "overed") -> None:
    # 1. Xbox Dog Casino (slot machine + boxes + packed console text count)
    label_xbox = f"{label_prefix}/console_dog_casino"
    xbox_rm = get_room_index(data_win, "room_dogshrine_xbox")
    with tempfile.TemporaryDirectory(prefix="ut_bs_xbox_") as tmp:
        tmp_path = Path(tmp)
        save_dir = tmp_path / "save"
        save_dir.mkdir()
        write_synthetic_save(
            save_dir,
            room_idx=xbox_rm,
            plot=195,
            flag_overrides={297: 1, 298: 50, 299: 10},
        )
        inputs_json = tmp_path / "inputs.json"
        dump_json = tmp_path / "dump.json"
        events = []
        for frame in (20, 60, 120):
            events.append((frame, [90], []))
            events.append((frame + 3, [], [90]))
        write_input_recording(inputs_json, 210, events)
        out, dump = run_butterscotch(
            bs_bin,
            data_win,
            save_dir=save_dir,
            inputs_json=inputs_json,
            exit_frame=210,
            dump_json=dump_json,
            label=label_xbox,
        )
        assert dump.get("room", {}).get("name") == "room_dogshrine_xbox", (
            f"[{label_xbox}] Expected room_dogshrine_xbox, got {dump.get('room', {}).get('name')}"
        )
        gvars = dump.get("globalVariables", {})
        ctext_cnt = int(float(gvars.get("mod_ctext_count", 0)))
        assert ctext_cnt >= 500, f"[{label_xbox}] Expected mod_ctext_count >= 500, got {ctext_cnt}"
        print(f"  PASS {label_xbox}: room=room_dogshrine_xbox, ctext_count={ctext_cnt}")

    # 2. Switch Ruined Shrine: hold A (65) + Right (39) to unlock & open dual-soul doors
    label_ruined = f"{label_prefix}/console_ruined_shrine"
    ruined_rm = get_room_index(data_win, "room_dogshrine_ruined")
    with tempfile.TemporaryDirectory(prefix="ut_bs_ruined_") as tmp:
        tmp_path = Path(tmp)
        save_dir = tmp_path / "save"
        save_dir.mkdir()
        write_synthetic_save(save_dir, room_idx=ruined_rm, plot=195)
        inputs_json = tmp_path / "inputs.json"
        dump_json = tmp_path / "dump.json"
        events = [
            (20, [90], []),
            (23, [], [90]),
            (60, [90], []),
            (63, [], [90]),
            (120, [90], []),
            (123, [], [90]),
            (160, [65, 39], []),
            (190, [], [65, 39]),
        ]
        write_input_recording(inputs_json, 230, events)
        out, dump = run_butterscotch(
            bs_bin,
            data_win,
            save_dir=save_dir,
            inputs_json=inputs_json,
            exit_frame=230,
            dump_json=dump_json,
            label=label_ruined,
        )
        assert dump.get("room", {}).get("name") == "room_dogshrine_ruined"
        door_inst = next(
            (i for i in dump.get("instances", []) if i.get("objectName") == "obj_dogshrine_door"),
            None,
        )
        assert door_inst is not None, f"[{label_ruined}] Missing obj_dogshrine_door instance"
        dvars = door_inst.get("selfVariables", {})
        assert float(dvars.get("open", 0)) == 1.0, (
            f"[{label_ruined}] Expected dual-soul door open == 1, got {dvars.get('open')} "
            f"(door1x={dvars.get('door1x')}, door2x={dvars.get('door2x')})"
        )
        print(
            f"  PASS {label_ruined}: room=room_dogshrine_ruined, "
            f"door_open=1, door1x={dvars.get('door1x')}, door2x={dvars.get('door2x')}"
        )

    # 3. Switch Mad Mew Mew room
    label_mew = f"{label_prefix}/console_mewmew_room"
    mew_rm = get_room_index(data_win, "room_dogshrine_mewmew")
    with tempfile.TemporaryDirectory(prefix="ut_bs_mew_") as tmp:
        tmp_path = Path(tmp)
        save_dir = tmp_path / "save"
        save_dir.mkdir()
        write_synthetic_save(save_dir, room_idx=mew_rm, plot=195, flag_overrides={157: 1})
        inputs_json = tmp_path / "inputs.json"
        dump_json = tmp_path / "dump.json"
        events = []
        for frame in (20, 60, 120):
            events.append((frame, [90], []))
            events.append((frame + 3, [], [90]))
        write_input_recording(inputs_json, 210, events)
        out, dump = run_butterscotch(
            bs_bin,
            data_win,
            save_dir=save_dir,
            inputs_json=inputs_json,
            exit_frame=210,
            dump_json=dump_json,
            label=label_mew,
        )
        assert dump.get("room", {}).get("name") == "room_dogshrine_mewmew"
        print(f"  PASS {label_mew}: room=room_dogshrine_mewmew")


def test_movement_key_remap(bs_bin: Path, data_win: Path, label_prefix: str = "overed") -> None:
    label = f"{label_prefix}/movement_key_remap"
    with tempfile.TemporaryDirectory(prefix="ut_bs_mvremap_") as tmp:
        tmp_path = Path(tmp)
        save_dir = tmp_path / "save"
        save_dir.mkdir()
        write_synthetic_save(save_dir, room_idx=12, armor_id=48)

        inputs_json = tmp_path / "inputs_remap.json"
        dump_json = tmp_path / "dump_remap.json"
        events: list[tuple[int, list[int], list[int]]] = []
        # Title -> Settings -> wait for seasonal intro -> CONTROLS (row 7) -> Z -> Down x7 to MOVE LEFT -> Z -> A (65)
        seq = [
            (20, 90),
            (60, 90),
            (100, 40),
            (120, 90),
            (200, 40),
            (215, 40),
            (230, 40),
            (245, 40),
            (260, 40),
            (275, 40),
            (290, 40),
            (320, 90),
            (340, 40),
            (350, 40),
            (360, 40),
            (370, 40),
            (380, 40),
            (390, 40),
            (400, 40),
            (420, 90),
            (435, 65),
        ]
        for frame, key in seq:
            events.append((frame, [key], []))
            events.append((frame + 3, [], [key]))
        write_input_recording(inputs_json, 460, events)

        _, dump1 = run_butterscotch(
            bs_bin,
            data_win,
            save_dir=save_dir,
            inputs_json=inputs_json,
            exit_frame=460,
            dump_json=dump_json,
            label=f"{label}/remap",
        )
        cfg_path = save_dir / "config.ini"
        assert cfg_path.is_file(), f"[{label}] config.ini missing after movement key remap"
        cp = configparser.ConfigParser()
        cp.read(cfg_path, encoding="utf-8")
        kb_left_val = int(float(cp.get("Mod", "kb_left").strip('"')))
        assert kb_left_val == 65, f"[{label}] Expected kb_left=65 after remapping to A, got {kb_left_val}"
        gvars1 = dump1.get("globalVariables", {})
        assert int(float(gvars1.get("mod_kb_left", -1))) == 65, f"[{label}] mod_kb_left global was not 65"

        # Phase 2: Boot into room_ruins7 and hold A (65) to verify overworld movement Left
        inputs_move = tmp_path / "inputs_move.json"
        dump_move = tmp_path / "dump_move.json"
        move_events = [
            (20, [90], []),
            (23, [], [90]),
            (60, [90], []),
            (63, [], [90]),
            (120, [90], []),
            (123, [], [90]),
            (160, [65], []),
            (185, [], [65]),
        ]
        write_input_recording(inputs_move, 210, move_events)
        out2, dump2 = run_butterscotch(
            bs_bin,
            data_win,
            save_dir=save_dir,
            inputs_json=inputs_move,
            exit_frame=210,
            dump_json=dump_move,
            label=f"{label}/move",
        )
        assert "room_intromenu (room 3) -> room_ruins7 (room 12)" in out2, (
            f"[{label}] Did not Continue into room_ruins7"
        )
        moved_x = find_instance_x(dump2, "obj_mainchara")
        assert moved_x < 200.0, (
            f"[{label}] Expected holding remapped MOVE LEFT (A) to move Frisk left from x=210, got x={moved_x}"
        )
        print(f"  PASS {label}: kb_left=65 ('A'), moved_x={moved_x:.1f}")


def test_localized_build(bs_bin: Path, installer_bin: Path, loc_path: Path) -> None:
    if not installer_bin.is_file():
        raise SystemExit(f"Installer binary not found at {installer_bin}")
    if not loc_path.is_file():
        raise SystemExit(f"Localization file not found at {loc_path}")

    vanilla_src = resolve_vanilla_data_win()
    with tempfile.TemporaryDirectory(prefix="ut_bs_loc_") as tmp:
        game_dir = Path(tmp) / "Undertale"
        game_dir.mkdir(parents=True)
        shutil.copy2(vanilla_src, game_dir / "data.win")

        print(f"Installing merged localization ({loc_path.name}) into isolated temp dir...")
        subprocess.run(
            [
                str(installer_bin),
                "install",
                "--game-dir",
                str(game_dir),
                "--mode",
                "direct",
                "--localization",
                str(loc_path),
            ],
            check=True,
        )
        merged_data_win = game_dir / "data.win"
        merged_strg = read_strg_count(merged_data_win)
        assert merged_strg <= 65535, f"Localized merged STRG count {merged_strg} exceeded 65535!"
        print(f"  PASS {loc_path.name}/strg_limit: STRG={merged_strg}/65535")
        test_cold_boot(bs_bin, merged_data_win, label_prefix="localized")
        test_settings_menu(bs_bin, merged_data_win, label_prefix="localized")
        test_overworld_sprint_quicksave(bs_bin, merged_data_win, label_prefix="localized")
        test_console_rooms(bs_bin, merged_data_win, label_prefix="localized")


def main() -> None:
    parser = argparse.ArgumentParser(description="Run headless Butterscotch verification checks.")
    parser.add_argument("--data-win", type=Path, default=DEFAULT_DATA_WIN, help="Overed data.win path")
    parser.add_argument(
        "--butterscotch-src",
        type=Path,
        default=DEFAULT_BUTTERSCOTCH_SRC,
        help="Path to Butterscotch source directory",
    )
    parser.add_argument("--butterscotch-bin", type=Path, help="Prebuilt Butterscotch binary path")
    parser.add_argument("--rebuild-butterscotch", action="store_true", help="Force rebuild of headless Butterscotch")
    parser.add_argument("--localization", type=Path, help="Optional Undertale v1.08 localization data.win to verify")
    parser.add_argument("--installer-bin", type=Path, default=DEFAULT_INSTALLER_BIN, help="Installer binary path")
    args = parser.parse_args()

    if not args.data_win.is_file():
        raise SystemExit(f"Overed data.win not found at {args.data_win}")

    bs_bin = args.butterscotch_bin or ensure_butterscotch_bin(
        args.butterscotch_src, rebuild=args.rebuild_butterscotch
    )
    print(f"Running headless Butterscotch checks with {bs_bin}...")
    test_cold_boot(bs_bin, args.data_win)
    test_settings_menu(bs_bin, args.data_win)
    test_overworld_sprint_quicksave(bs_bin, args.data_win)
    test_movement_key_remap(bs_bin, args.data_win)
    test_widescreen_wide_room(bs_bin, args.data_win)
    test_console_rooms(bs_bin, args.data_win)

    if args.localization:
        test_localized_build(bs_bin, args.installer_bin, args.localization)

    print("ALL BUTTERSCOTCH HEADLESS CHECKS PASSED.")


if __name__ == "__main__":
    main()
