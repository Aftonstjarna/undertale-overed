#!/usr/bin/env python3
"""Extract console-exclusive Undertale assets locally from Xbox/Switch dumps.

Keeps copyrighted sprites, borders, audio, and dialogue out of Git by writing
all extracted outputs into gitignored ``build/console_assets/``.
"""

from io import BytesIO
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import zlib
from PIL import Image

REPO_ROOT = Path(__file__).resolve().parent.parent
REF_ROOT = Path(os.environ.get("UNDERTALE_REF_DIR", str(REPO_ROOT.parent)))
STEAM_UNDERTALE_DIR = Path(
    os.environ.get(
        "UNDERTALE_STEAM_DIR",
        str(Path.home() / ".local" / "share" / "Steam" / "steamapps" / "common" / "Undertale"),
    )
)
VANILLA_SHA256 = "b718f8223a5bb31979ffeed10be6140c857b882fc0d0462b89d6287ae38c81c7"

XBOX_PORT_DIR = Path(
    os.environ.get("XBOX_PORT_DIR", str(REF_ROOT / "example mods" / "UT XBOX PC PORT"))
)
XBOX_XDELTA = XBOX_PORT_DIR / "ut_xbox_fix_pcport.xdelta"
XBOX_MUSIC_OGG = XBOX_PORT_DIR / "mus_dogshrine_xbox.ogg"

SWITCH_ROMFS_DIR = Path(
    os.environ.get("SWITCH_ROMFS_DIR", str(REF_ROOT / "example mods" / "Undertale -NSP-" / "romfs"))
)
LOCAL_BONUS_DIRS = tuple(
    p
    for p in (
        Path(os.environ.get("UNDERTALE_OST_BONUS_DIR", "")),
        Path(os.environ.get("UNDERTALE_OST_DIR", "")),
        Path.home() / "Music" / "rufin" / "Toby Fox" / "UNDERTALE Soundtrack Bonus",
        Path.home() / "Music" / "rufin" / "Toby Fox" / "UNDERTALE Soundtrack",
    )
    if str(p) not in ("", ".")
)

OUT_DIR = REPO_ROOT / "build" / "console_assets"
XBOX_DATA_WIN = OUT_DIR / "xbox_data.win"
OUT_TEX_DIR = OUT_DIR / "textures"
OUT_PROP_DIR = OUT_DIR / "textures_properties"
OUT_AUDIO_DIR = OUT_DIR / "audio"
OUT_CODE_DIR = OUT_DIR / "code"
OUT_TEXT_INDEX = OUT_DIR / "console_text_index.json"

GAMEPLAY_SPRITES = [
    "spr_dogshrine_doors",
    "spr_dogdozer",
    "spr_ds3_console",
    "spr_ds3_cashbox",
    "spr_ds3_coinbox",
    "spr_ds3_creams",
    "spr_ds3_drinks",
    "spr_ds3_fastfood",
    "spr_ds3_hat",
    "spr_ds3_heightsign",
    "spr_ds3_kinect",
    "spr_ds3_mewmew",
    "spr_ds3_pokertable",
    "spr_ds3_sans",
    "spr_ds3_selectiontriangle",
    "spr_ds3_sign",
    "spr_ds3_statue",
    "spr_ds3_ticket",
    "spr_ds3_treaty",
    "spr_inuslot",
    "spr_inuslot_particle",
    "spr_inuslot_pre",
    "spr_inuslot_slots",
    "spr_inuslot_slots_win",
    "spr_inuslot1",
    "spr_inuslot_particle1",
    "bg_shrinemockup",
    "bg_shrinemockup_2",
    "bg_shrinemockup_3",
    "spr_npc_mewmew",
    "spr_npc_mewmew_shattered",
    "spr_boss_mewmew_idle",
    "spr_boss_mewmew_hold",
    "spr_boss_mewmew_attack",
    "spr_boss_mewmew_face",
    "spr_boss_mewmew_face_centered",
    "spr_mmbul_full",
    "spr_mmbul_left_bright",
    "spr_mmbul_right_bright",
    "spr_mmbul_nyanya",
    "spr_heart_lefthalf",
    "spr_heart_righthalf",
    "spr_heart_halvesoutline",
    "spr_heart_posmarker",
    "spr_battlebox_cross",
    "spr_ds2_shrine",
    "spr_ds2_lights",
    "spr_ds2_portrait1",
    "spr_ds2_portrait2",
    "spr_ds2_certificate",
    "spr_ds2_boombox",
    "spr_ds2_goldbox",
    "spr_ds2_mascot1",
    "spr_ds2_mascot2",
    "spr_ds2_rope",
    "spr_ds2_blueprint",
    "spr_ds2_dango",
    "spr_ds2_dogtap",
    "spr_ds2_cd",
    "spr_ds2_switchdoor",
    "spr_ds2_doorlock",
    "spr_clam_goner_b",
    "spr_sorry_npc_d",
]

BORDER_MAP = {
    "bg_border_line_1080": "spr_mod_border_line",
    "bg_border_sepia_1080": "spr_mod_border_sepia",
    "bg_border_ruins_1080": "spr_mod_border_ruins",
    "bg_border_tundra_1080": "spr_mod_border_tundra",
    "bg_border_water1_1080": "spr_mod_border_water",
    "bg_border_fire_1080": "spr_mod_border_fire",
    "bg_border_castle_1080": "spr_mod_border_castle",
    "bg_border_truelab_1080": "spr_mod_border_truelab",
    "bg_border_rad_1080": "spr_mod_border_rad",
    "bg_border_xbox_1080": "spr_mod_border_xbox",
    "bg_border_anime_1080": "spr_mod_border_anime",
    "bg_border_dog_1080": "spr_mod_border_dog",
    "bg_border_sepia_1080_glow": "spr_mod_border_sepia_glow",
}
for _i in range(1, 10):
    for _ab in ("a", "b"):
        BORDER_MAP[f"bg_border_sepia_1080_{_i}{_ab}"] = f"spr_mod_border_sepia_{_i}{_ab}"

EMBEDDED_WAV_SOUNDS = [
    "snd_slot_bigiwn",
    "snd_slot_get",
    "snd_slot_set",
    "snd_slot_start",
    "snd_slot_win",
]


def _sha256_file(path: Path) -> str:
    import hashlib

    h = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def resolve_vanilla_data_win() -> Path:
    for name in ("data.win", "data.win.vanilla.bak", "backup.win"):
        cand = STEAM_UNDERTALE_DIR / name
        if cand.is_file() and _sha256_file(cand) == VANILLA_SHA256:
            return cand
    raise SystemExit(f"Could not find vanilla Undertale v1.08 data.win in {STEAM_UNDERTALE_DIR}")


def _build_vcdiff_table():
    tbl = [((2, 0, 0), (0, 0, 0))]
    for s in range(0, 18):
        tbl.append(((1, s, 0), (0, 0, 0)))
    for m in range(9):
        tbl.append(((3, 0, m), (0, 0, 0)))
        for s in range(4, 19):
            tbl.append(((3, s, m), (0, 0, 0)))
    for m in range(6):
        for sa in range(1, 5):
            for sc in range(4, 7):
                tbl.append(((1, sa, 0), (3, sc, m)))
    for m in range(6, 9):
        for sa in range(1, 5):
            tbl.append(((1, sa, 0), (3, 4, m)))
    for m in range(9):
        tbl.append(((3, 4, m), (1, 1, 0)))
    assert len(tbl) == 256
    return tbl


_VCDIFF_TABLE = _build_vcdiff_table()


def _read_varint(buf: bytes, pos: int) -> tuple[int, int]:
    v = 0
    while True:
        b = buf[pos]
        pos += 1
        v = (v << 7) | (b & 0x7F)
        if not (b & 0x80):
            return v, pos


def decode_xdelta(src_path: Path, xdelta_path: Path, dst_path: Path) -> None:
    """Decode standard RFC 3284 VCDIFF delta (used by ut_xbox_fix_pcport.xdelta)."""
    src = src_path.read_bytes()
    delta = xdelta_path.read_bytes()
    if delta[:4] != b"\xd6\xc3\xc4\x00":
        raise SystemExit(f"Unexpected VCDIFF magic in {xdelta_path}")
    hdr_ind = delta[4]
    pos = 5
    if hdr_ind & 0x04:
        app_len, pos = _read_varint(delta, pos)
        pos += app_len

    out = bytearray()
    win_idx = 0
    while pos < len(delta):
        win_ind = delta[pos]
        pos += 1
        seg_data = b""
        if win_ind & 0x01:
            src_len, pos = _read_varint(delta, pos)
            src_pos, pos = _read_varint(delta, pos)
            seg_data = src[src_pos : src_pos + src_len]
        elif win_ind & 0x02:
            src_len, pos = _read_varint(delta, pos)
            src_pos, pos = _read_varint(delta, pos)
            seg_data = bytes(out[src_pos : src_pos + src_len])
        delta_len, pos = _read_varint(delta, pos)
        win_end = pos + delta_len
        target_len, pos = _read_varint(delta, pos)
        delta_ind = delta[pos]
        pos += 1
        if delta_ind != 0:
            raise SystemExit(f"Unsupported secondary compression in {xdelta_path}")
        data_len, pos = _read_varint(delta, pos)
        inst_len, pos = _read_varint(delta, pos)
        addr_len, pos = _read_varint(delta, pos)
        adler = None
        if win_ind & 0x04:
            adler = struct.unpack(">I", delta[pos : pos + 4])[0]
            pos += 4
        data_buf = delta[pos : pos + data_len]
        pos += data_len
        inst_buf = delta[pos : pos + inst_len]
        pos += inst_len
        addr_buf = delta[pos : pos + addr_len]
        pos += addr_len
        assert pos == win_end

        near = [0, 0, 0, 0]
        same = [0] * (3 * 256)
        next_slot = 0
        dp = ip = ap = 0
        target = bytearray()
        seg_len = len(seg_data)

        while ip < inst_len:
            code = inst_buf[ip]
            ip += 1
            for typ, sz, mode in _VCDIFF_TABLE[code]:
                if typ == 0:
                    continue
                if sz == 0:
                    sz, ip = _read_varint(inst_buf, ip)
                if typ == 1:
                    target.extend(data_buf[dp : dp + sz])
                    dp += sz
                elif typ == 2:
                    b = data_buf[dp]
                    dp += 1
                    target.extend(bytes([b]) * sz)
                elif typ == 3:
                    here = seg_len + len(target)
                    if mode == 0:
                        addr, ap = _read_varint(addr_buf, ap)
                    elif mode == 1:
                        d, ap = _read_varint(addr_buf, ap)
                        addr = here - d
                    elif mode < 6:
                        d, ap = _read_varint(addr_buf, ap)
                        addr = near[mode - 2] + d
                    else:
                        b = addr_buf[ap]
                        ap += 1
                        addr = same[(mode - 6) * 256 + b]
                    near[next_slot] = addr
                    next_slot = (next_slot + 1) & 3
                    same[addr % (3 * 256)] = addr
                    if addr + sz <= seg_len:
                        target.extend(seg_data[addr : addr + sz])
                    elif addr >= seg_len and addr + sz <= here:
                        off = addr - seg_len
                        target.extend(target[off : off + sz])
                    else:
                        for i in range(sz):
                            a = addr + i
                            target.append(seg_data[a] if a < seg_len else target[a - seg_len])
        assert len(target) == target_len
        if adler is not None:
            assert (zlib.adler32(target) & 0xFFFFFFFF) == adler
        out.extend(target)
        win_idx += 1

    dst_path.parent.mkdir(parents=True, exist_ok=True)
    dst_path.write_bytes(out)


class GmsWad:
    def __init__(self, path: Path) -> None:
        self.data = path.read_bytes()
        assert self.data[:4] == b"FORM"
        self.chunks: dict[str, tuple[int, int]] = {}
        pos = 8
        while pos + 8 <= len(self.data):
            nm = self.data[pos : pos + 4].decode("latin1")
            sz = struct.unpack_from("<I", self.data, pos + 4)[0]
            self.chunks[nm] = (pos + 8, sz)
            pos += 8 + sz
        self.strings = self._load_strings()
        self.textures = self._load_textures()

    def read_cstr(self, ptr: int) -> str:
        if ptr <= 0 or ptr >= len(self.data):
            return ""
        end = self.data.find(b"\x00", ptr)
        return self.data[ptr:end].decode("utf-8", errors="replace")

    def _load_strings(self) -> list[str]:
        off, _ = self.chunks["STRG"]
        cnt = struct.unpack_from("<I", self.data, off)[0]
        res = []
        for i in range(cnt):
            ptr = struct.unpack_from("<I", self.data, off + 4 + i * 4)[0]
            slen = struct.unpack_from("<I", self.data, ptr)[0]
            res.append(self.data[ptr + 4 : ptr + 4 + slen].decode("utf-8", errors="replace"))
        return res

    def _load_textures(self) -> list[Image.Image]:
        off, sz = self.chunks["TXTR"]
        cnt = struct.unpack_from("<I", self.data, off)[0]
        is_gms2 = False
        gen_off, _ = self.chunks["GEN8"]
        if self.data[gen_off + 1] >= 17:
            is_gms2 = True
        blob_ptrs = []
        for i in range(cnt):
            ptr = struct.unpack_from("<I", self.data, off + 4 + i * 4)[0]
            if is_gms2:
                blob_ptr = struct.unpack_from("<I", self.data, ptr + 8)[0]
            else:
                blob_ptr = struct.unpack_from("<I", self.data, ptr + 4)[0]
            blob_ptrs.append(blob_ptr)
        # Bound each PNG slice up to next chunk/blob
        audo_off = self.chunks["AUDO"][0] - 8 if "AUDO" in self.chunks else len(self.data)
        sorted_ptrs = sorted(set(blob_ptrs + [audo_off]))
        imgs: list[Image.Image] = []
        for bp in blob_ptrs:
            idx = sorted_ptrs.index(bp)
            end = sorted_ptrs[idx + 1]
            img = Image.open(BytesIO(self.data[bp:end])).convert("RGBA")
            imgs.append(img)
        return imgs

    def extract_sprites(self, name_map: dict[str, str], tex_dir: Path, prop_dir: Path, force_origin_zero: bool = False) -> list[str]:
        off, _ = self.chunks["SPRT"]
        cnt = struct.unpack_from("<I", self.data, off)[0]
        extracted: list[str] = []
        for i in range(cnt):
            ptr = struct.unpack_from("<I", self.data, off + 4 + i * 4)[0]
            orig_name = self.read_cstr(struct.unpack_from("<I", self.data, ptr)[0])
            if orig_name not in name_map:
                continue
            out_name = name_map[orig_name]
            w, h, ml, mr, mb, mt, trans, smooth, preload, bbox_mode, sep_masks, ox, oy = struct.unpack_from(
                "<IIIIIIIIIiiii", self.data, ptr + 4
            )
            marker = struct.unpack_from("<i", self.data, ptr + 56)[0]
            if marker == -1:
                # GMS2 special header: -1(i32), ver(u32), type(u32), spd(f32), spd_type(u32), tpag_cnt(u32)
                tcnt = struct.unpack_from("<I", self.data, ptr + 76)[0]
                tlist_off = ptr + 80
            else:
                tcnt = marker
                tlist_off = ptr + 60
            tptrs = [struct.unpack_from("<I", self.data, tlist_off + 4 * f)[0] for f in range(tcnt)]
            if not tptrs or any(tp == 0 for tp in tptrs):
                continue

            frames_meta = [
                struct.unpack_from("<HHHHHHHHHHH", self.data, tp) for tp in tptrs
            ]
            fw = max(1, w, *(m[8] for m in frames_meta))
            fh = max(1, h, *(m[9] for m in frames_meta))
            strip = Image.new("RGBA", (fw * len(tptrs), fh), (0, 0, 0, 0))
            for fidx, (sx, sy, sw, sh, tx, ty, tw, th, _bw, _bh, sheet_id) in enumerate(frames_meta):
                crop = self.textures[sheet_id].crop((sx, sy, sx + sw, sy + sh))
                if (tw, th) != (sw, sh):
                    crop = crop.resize((tw, th), Image.NEAREST)
                strip.paste(crop, (fidx * fw + tx, ty))
            strip.save(tex_dir / f"{out_name}.png", "PNG")

            if force_origin_zero:
                ox = oy = 0
                bbox_mode = 0
                sep_masks = 0
                ml, mt, mr, mb = 0, 0, max(0, w - 1), max(0, h - 1)

            yaml_text = (
                f"{out_name}:\n"
                f"  frames: {len(tptrs)}\n"
                f"  x: {ox}\n"
                f"  y: {oy}\n"
                f"  speed_type: 0\n"
                f"  frame_speed: 15\n"
                f"  bounding_box_type: {bbox_mode}\n"
                f"  bbox_left: {ml}\n"
                f"  bbox_right: {mr}\n"
                f"  bbox_bottom: {mb}\n"
                f"  bbox_top: {mt}\n"
                f"  sepmasks: {sep_masks}\n"
                f"  transparent: {'true' if trans else 'false'}\n"
                f"  smooth: {'true' if smooth else 'false'}\n"
                f"  preload: {'true' if preload else 'false'}\n"
            )
            (prop_dir / f"{out_name}.yaml").write_text(yaml_text, encoding="utf-8")
            extracted.append(out_name)
        return extracted

    def extract_textdata_en(self) -> dict[str, str]:
        """Parse gml_Script_textdata_en bytecode for ds_map_add(global.text_data_en, key, val)."""
        off, _ = self.chunks["CODE"]
        cnt = struct.unpack_from("<I", self.data, off)[0]
        target_ptr = None
        for i in range(cnt):
            ptr = struct.unpack_from("<I", self.data, off + 4 + i * 4)[0]
            nm = self.read_cstr(struct.unpack_from("<I", self.data, ptr)[0])
            if nm == "gml_Script_textdata_en":
                target_ptr = ptr
                break
        if target_ptr is None:
            raise SystemExit("Missing gml_Script_textdata_en")

        gen_off, _ = self.chunks["GEN8"]
        bc = self.data[gen_off + 1]
        if bc >= 15:
            _, code_len, _locals, rel_off = struct.unpack_from("<IIii", self.data, target_ptr)
            code_start = target_ptr + 12 + rel_off
        else:
            _, code_len = struct.unpack_from("<II", self.data, target_ptr)
            code_start = target_ptr + 8
        code_end = code_start + code_len

        result: dict[str, str] = {}
        push_strs: list[str] = []
        p = code_start
        while p + 4 <= code_end:
            word = struct.unpack_from("<I", self.data, p)[0]
            op = (word >> 24) & 0xFF
            t1 = (word >> 16) & 0x0F
            if op == 0xC0:  # Push
                if t1 == 6:
                    sid = struct.unpack_from("<I", self.data, p + 4)[0]
                    if sid < len(self.strings):
                        push_strs.append(self.strings[sid])
                    p += 8
                elif t1 in (0, 1):
                    p += 12
                elif t1 == 3:
                    p += 4
                else:
                    p += 8
            elif op in (0xC1, 0xC2, 0xC3):  # PushLoc / PushGlb / PushBltn
                p += 8
            elif op == 0x45:  # Pop
                if ((word >> 16) & 0xFF) == 0x05 and (word & 0xFFFF) == 0x0000:
                    p += 4
                else:
                    p += 8
            elif op == 0xD9:  # Call
                argc = word & 0xFFFF
                if argc == 3 and len(push_strs) >= 2:
                    val_s, key_s = push_strs[-2], push_strs[-1]
                    result[key_s] = val_s
                push_strs.clear()
                p += 8
            else:
                p += 4
        return result


def _gms14_escape_chunk(text: str) -> str:
    """Format a GML string expression safely for GMS1.4 (no backslash unescaping)."""
    parts = text.split('"')
    return " + chr(34) + ".join(f'"{p}"' for p in parts)


def write_console_text_artifacts(xbox: GmsWad, vanilla: GmsWad) -> dict[str, int]:
    v_map = vanilla.extract_textdata_en()
    x_map = xbox.extract_textdata_en()

    include_prefixes = (
        "obj_mewmew_",
        "obj_ds3_",
        "obj_inuslot_",
        "obj_readable_room5_ds2_",
        "obj_sign_room_ds2_",
        "obj_sign_room_mew_",
        "SCR_TEXT_mewmew_",
        "SCR_TEXT_xbox_",
        "scr_battlegroup_mewmew_",
        "monstername_77",
        "castroll_name_mewmew",
        "castroll_by_gigi",
        "castroll_white_mewmew",
        "castroll_yellow_mewmew",
    )
    selected: dict[str, str] = {}
    for k, v in x_map.items():
        if (
            k not in v_map
            or k.startswith(include_prefixes)
            or k in ("obj_clamgirl_106", "obj_clamgirl_107")
        ):
            # Also capture obj_readable_room5_0..35 (Xbox Dog Casino rewrote 0..35 in Xbox!)
            if k.startswith("obj_readable_room5_"):
                suffix = k[len("obj_readable_room5_") :]
                if not suffix.startswith("ds2_") and not (suffix.isdigit() and int(suffix) <= 35):
                    continue
            # Exclude platform controller button labels not used in our console rooms
            if k.startswith(("button", "nx_", "joycon_", "xbox_")) and k not in v_map:
                continue
            if "\x1f" in v:
                raise SystemExit(f"Unexpected \\x1f control byte in key {k}")
            selected[k] = v

    sorted_keys = sorted(selected.keys())
    index_map = {k: i for i, k in enumerate(sorted_keys)}
    OUT_TEXT_INDEX.write_text(json.dumps(index_map, indent=2, ensure_ascii=False), encoding="utf-8")

    # Pack into ~4KB chunks separated by chr(31) to keep STRG additions under ~15 total strings
    chunks: list[list[str]] = [[]]
    cur_bytes = 0
    for k in sorted_keys:
        val = selected[k]
        if cur_bytes > 0 and cur_bytes + len(val) + 1 > 3800:
            chunks.append([])
            cur_bytes = 0
        chunks[-1].append(val)
        cur_bytes += len(val) + 1

    lines = [
        "// Auto-generated locally by tools/extract_console_assets.py — do not commit.",
        "if (variable_global_exists(\"mod_ctext_ready\") && global.mod_ctext_ready == 1) exit;",
        "global.mod_ctext_ready = 1;",
        "var _sep = chr(31);",
        "var _idx = 0;",
    ]
    for c_idx, items in enumerate(chunks):
        joined = "\x1f".join(items) + "\x1f"
        lines.append(f"var _raw{c_idx} = {_gms14_escape_chunk(joined)};")
        lines.append(f"while (string_length(_raw{c_idx}) > 0)")
        lines.append("{")
        lines.append(f"    var _p = string_pos(_sep, _raw{c_idx});")
        lines.append("    if (_p <= 0) break;")
        lines.append(f"    global.mod_ctext[_idx] = string_copy(_raw{c_idx}, 1, _p - 1);")
        lines.append(f"    _raw{c_idx} = string_delete(_raw{c_idx}, 1, _p);")
        lines.append("    _idx += 1;")
        lines.append("}")
    lines.append("global.mod_ctext_count = _idx;")

    OUT_CODE_DIR.mkdir(parents=True, exist_ok=True)
    (OUT_CODE_DIR / "gml_Script_mod_console_text_init.gml").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return index_map


def extract_wav_audio(xbox: GmsWad) -> list[str]:
    off, _ = xbox.chunks["SOND"]
    cnt = struct.unpack_from("<I", xbox.data, off)[0]
    audo_off, _ = xbox.chunks["AUDO"]
    audo_cnt = struct.unpack_from("<I", xbox.data, audo_off)[0]
    extracted: list[str] = []
    targets = set(EMBEDDED_WAV_SOUNDS)
    for i in range(cnt):
        ptr = struct.unpack_from("<I", xbox.data, off + 4 + i * 4)[0]
        nm = xbox.read_cstr(struct.unpack_from("<I", xbox.data, ptr)[0])
        if nm not in targets:
            continue
        audo_id = struct.unpack_from("<i", xbox.data, ptr + 32)[0]
        if 0 <= audo_id < audo_cnt:
            aptr = struct.unpack_from("<I", xbox.data, audo_off + 4 + audo_id * 4)[0]
            asz = struct.unpack_from("<I", xbox.data, aptr)[0]
            raw = xbox.data[aptr + 4 : aptr + 4 + asz]
            (OUT_AUDIO_DIR / f"{nm}.wav").write_bytes(raw)
            extracted.append(nm)
    return extracted


def main() -> None:
    if not XBOX_XDELTA.is_file() or not XBOX_MUSIC_OGG.is_file():
        print("Console dump not found in example mods; skipping console asset extraction.")
        return

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    for stale_dir in (OUT_TEX_DIR, OUT_PROP_DIR):
        if stale_dir.exists():
            shutil.rmtree(stale_dir)
    OUT_TEX_DIR.mkdir(parents=True, exist_ok=True)
    OUT_PROP_DIR.mkdir(parents=True, exist_ok=True)
    OUT_AUDIO_DIR.mkdir(parents=True, exist_ok=True)
    OUT_CODE_DIR.mkdir(parents=True, exist_ok=True)

    vanilla_path = resolve_vanilla_data_win()
    if (not XBOX_DATA_WIN.is_file()) or (XBOX_DATA_WIN.stat().st_mtime < XBOX_XDELTA.stat().st_mtime):
        print("Decoding Xbox PC port xdelta against vanilla data.win...")
        decode_xdelta(vanilla_path, XBOX_XDELTA, XBOX_DATA_WIN)

    xbox = GmsWad(XBOX_DATA_WIN)
    vanilla = GmsWad(vanilla_path)

    gp_map = {nm: nm for nm in GAMEPLAY_SPRITES}
    gp_out = xbox.extract_sprites(gp_map, OUT_TEX_DIR, OUT_PROP_DIR, force_origin_zero=False)
    bd_out = xbox.extract_sprites(BORDER_MAP, OUT_TEX_DIR, OUT_PROP_DIR, force_origin_zero=True)

    # Check optional Switch romfs/ for Anime border, Dog border, mus_mewmew.ogg, mus_sfx_dogseal.ogg
    switch_game_win = None
    for cand in (SWITCH_ROMFS_DIR / "game.win", SWITCH_ROMFS_DIR / "data.win"):
        if cand.is_file():
            switch_game_win = cand
            break
    if switch_game_win is not None:
        nx = GmsWad(switch_game_win)
        nx_bd = {k: v for k, v in BORDER_MAP.items() if v not in bd_out}
        bd_out.extend(nx.extract_sprites(nx_bd, OUT_TEX_DIR, OUT_PROP_DIR, force_origin_zero=True))

    wavs = extract_wav_audio(xbox)
    shutil.copy2(XBOX_MUSIC_OGG, OUT_AUDIO_DIR / "mus_dogshrine_xbox.ogg")

    switch_audio = []
    for base in ("mus_mewmew.ogg", "mus_sfx_dogseal.ogg", "mus_sfx_dogseal.wav"):
        for parent in (SWITCH_ROMFS_DIR, SWITCH_ROMFS_DIR / "music", SWITCH_ROMFS_DIR / "music" / "sfx"):
            src = parent / base
            if src.is_file():
                shutil.copy2(src, OUT_AUDIO_DIR / base)
                switch_audio.append(base)
                break

    mew_dest = OUT_AUDIO_DIR / "mus_mewmew.ogg"
    if "mus_mewmew.ogg" not in switch_audio:
        mew_src = None
        for bdir in LOCAL_BONUS_DIRS:
            if not bdir.is_dir():
                continue
            for cand in sorted(bdir.iterdir()):
                if not cand.is_file() or cand.stat().st_size < 128:
                    continue
                low = cand.name.lower()
                if cand.suffix.lower() in (".flac", ".ogg", ".wav") and (
                    "mad mew mew" in low or "mus_mewmew" in low
                ):
                    mew_src = cand
                    break
            if mew_src is not None:
                break
        if mew_src is not None:
            if mew_src.suffix.lower() == ".ogg":
                shutil.copy2(mew_src, mew_dest)
                switch_audio.append("mus_mewmew.ogg(bonus)")
            else:
                ffmpeg_bin = shutil.which("ffmpeg")
                if ffmpeg_bin:
                    if not mew_dest.is_file() or mew_dest.stat().st_mtime < mew_src.stat().st_mtime:
                        tmp_mew = mew_dest.with_suffix(".ogg.tmp")
                        subprocess.run(
                            [
                                ffmpeg_bin,
                                "-y",
                                "-v",
                                "error",
                                "-nostdin",
                                "-i",
                                str(mew_src),
                                "-vn",
                                "-ar",
                                "44100",
                                "-ac",
                                "2",
                                "-c:a",
                                "libvorbis",
                                "-q:a",
                                "8",
                                "-f",
                                "ogg",
                                str(tmp_mew),
                            ],
                            check=True,
                        )
                        tmp_mew.replace(mew_dest)
                    switch_audio.append("mus_mewmew.ogg(bonus-flac)")

    text_index = write_console_text_artifacts(xbox, vanilla)
    print(
        f"Extracted console assets: {len(gp_out)} sprites, {len(bd_out)} 1080p borders/overlays, "
        f"{len(wavs)} WAVs + mus_dogshrine_xbox.ogg (+ {len(switch_audio)} Switch audio), "
        f"{len(text_index)} dialogue entries."
    )


if __name__ == "__main__":
    main()
