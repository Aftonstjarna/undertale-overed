#!/usr/bin/env python3
"""Generate pixel-art controller prompts, PlayStation trophy icons, and Frisk run sprites."""

import os
from pathlib import Path
import subprocess
import zipfile
from PIL import Image, ImageDraw

REPO_ROOT = Path(__file__).resolve().parent.parent
UNDERTALE_REF_DIR = Path(os.environ.get("UNDERTALE_REF_DIR", str(REPO_ROOT.parent)))
RUN_MOD_ZIP = Path(os.environ.get("RUN_MOD_ZIP", str(UNDERTALE_REF_DIR / "run_mod.zip")))

TEXTURES_DIR = REPO_ROOT / "mod" / "mods" / "textures"
PROPS_DIR = REPO_ROOT / "mod" / "mods" / "config" / "textures_properties"

TRANSPARENT = (0, 0, 0, 0)
BLACK = (0, 0, 0, 255)
WHITE = (255, 255, 255, 255)
LIGHT_GRAY = (210, 210, 210, 255)
MID_GRAY = (128, 128, 128, 255)
DARK_GRAY = (64, 64, 64, 255)
DIM_FILL = (24, 24, 24, 255)

XBOX_GREEN = (92, 230, 92, 255)
XBOX_RED = (255, 76, 76, 255)
XBOX_BLUE = (76, 166, 255, 255)
XBOX_YELLOW = (255, 230, 76, 255)

NSW_RED = (255, 92, 92, 255)
NSW_FILL = (242, 242, 242, 255)
NSW_DARK = (24, 24, 28, 255)

DECK_DARK = (28, 30, 36, 255)
DECK_ACCENT = (120, 200, 255, 255)

GEN_ACTIVE = (255, 235, 90, 255)
GEN_DIM = (88, 88, 96, 255)

# 5x7 crisp pixel font bitmaps for button letters/labels
GLYPHS_5X7 = {
    "A": [
        ".###.",
        "#...#",
        "#...#",
        "#####",
        "#...#",
        "#...#",
        "#...#",
    ],
    "B": [
        "####.",
        "#...#",
        "#...#",
        "####.",
        "#...#",
        "#...#",
        "####.",
    ],
    "X": [
        "#...#",
        "#...#",
        ".#.#.",
        "..#..",
        ".#.#.",
        "#...#",
        "#...#",
    ],
    "Y": [
        "#...#",
        "#...#",
        ".#.#.",
        "..#..",
        "..#..",
        "..#..",
        "..#..",
    ],
    "L": [
        "#....",
        "#....",
        "#....",
        "#....",
        "#....",
        "#....",
        "#####",
    ],
    "R": [
        "####.",
        "#...#",
        "#...#",
        "####.",
        "#.#..",
        "#..#.",
        "#...#",
    ],
    "Z": [
        "#####",
        "....#",
        "...#.",
        "..#..",
        ".#...",
        "#....",
        "#####",
    ],
    "+": [
        ".....",
        "..#..",
        "..#..",
        "#####",
        "..#..",
        "..#..",
        ".....",
    ],
    "-": [
        ".....",
        ".....",
        ".....",
        "#####",
        ".....",
        ".....",
        ".....",
    ],
}

# Compact 3x5 digits/letters for shoulder/bumper/stick pairs (LB, L1, ZR, etc.)
GLYPHS_3X5 = {
    "L": ["100", "100", "100", "100", "111"],
    "R": ["110", "101", "110", "101", "101"],
    "B": ["110", "101", "110", "101", "110"],
    "T": ["111", "010", "010", "010", "010"],
    "S": ["011", "100", "010", "001", "110"],
    "Z": ["111", "001", "010", "100", "111"],
    "1": ["010", "110", "010", "010", "111"],
    "2": ["110", "001", "010", "100", "111"],
    "3": ["110", "001", "010", "001", "110"],
    "M": ["101", "111", "111", "101", "101"],
    "V": ["101", "101", "101", "101", "010"],
    "+": ["000", "010", "111", "010", "000"],
    "-": ["000", "000", "111", "000", "000"],
    "<": ["001", "010", "100", "010", "001"],
    ">": ["100", "010", "001", "010", "100"],
}


def write_sprite_yaml(
    name: str,
    width: int,
    height: int,
    frames: int = 1,
    bbox: tuple[int, int, int, int] | None = None,
) -> None:
    if bbox is None:
        bbox_type = 0
        bl, bt, br, bb = 0, 0, max(0, width - 1), max(0, height - 1)
    else:
        bbox_type = 2
        bl, bt, br, bb = bbox
    content = (
        f"{name}:\n"
        f"  frames: {frames}\n"
        "  x: 0\n"
        "  y: 0\n"
        "  speed_type: 0\n"
        "  frame_speed: 15\n"
        f"  bounding_box_type: {bbox_type}\n"
        f"  bbox_left: {bl}\n"
        f"  bbox_right: {br}\n"
        f"  bbox_bottom: {bb}\n"
        f"  bbox_top: {bt}\n"
        "  sepmasks: 0\n"
        "  transparent: false\n"
        "  smooth: false\n"
        "  preload: false\n"
    )
    (PROPS_DIR / f"{name}.yaml").write_text(content, encoding="utf-8")


def save_sprite(
    name: str,
    img: Image.Image,
    frames: int = 1,
    bbox: tuple[int, int, int, int] | None = None,
) -> None:
    img.save(TEXTURES_DIR / f"{name}.png", format="PNG")
    frame_w = img.width // frames
    write_sprite_yaml(name, frame_w, img.height, frames=frames, bbox=bbox)


def new_canvas(w: int, h: int) -> Image.Image:
    return Image.new("RGBA", (w, h), TRANSPARENT)


def draw_bitmap(img: Image.Image, rows: list[str], x0: int, y0: int, color: tuple[int, int, int, int]) -> None:
    px = img.load()
    w, h = img.size
    for dy, row in enumerate(rows):
        for dx, ch in enumerate(row):
            if ch in ("#", "1"):
                xx, yy = x0 + dx, y0 + dy
                if 0 <= xx < w and 0 <= yy < h:
                    px[xx, yy] = color


def draw_circle_frame(img: Image.Image, border: tuple, fill: tuple, cx: float, cy: float, r_out: float, r_in: float) -> None:
    px = img.load()
    w, h = img.size
    for y in range(h):
        for x in range(w):
            dist2 = (x + 0.5 - cx) ** 2 + (y + 0.5 - cy) ** 2
            if dist2 <= r_in * r_in:
                px[x, y] = fill
            elif dist2 <= r_out * r_out:
                px[x, y] = border


def draw_rounded_box(img: Image.Image, x0: int, y0: int, x1: int, y1: int, border: tuple, fill: tuple) -> None:
    px = img.load()
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            is_corner = (x in (x0, x1)) and (y in (y0, y1))
            if is_corner:
                continue
            on_edge = (x in (x0, x1)) or (y in (y0, y1))
            if not on_edge:
                if (x in (x0 + 1, x1 - 1)) and (y in (y0 + 1, y1 - 1)):
                    px[x, y] = border
                else:
                    px[x, y] = fill
            else:
                px[x, y] = border


def make_face_button(w: int, h: int, letter: str, border: tuple, fill: tuple, fg: tuple) -> Image.Image:
    img = new_canvas(w, h)
    gx = (w - 5) // 2
    gy = (h - 7) // 2
    cx = gx + 2.5
    cy = gy + 3.5
    r_out = min(w, h) / 2.0 - 0.1
    r_in = r_out - 1.1
    draw_circle_frame(img, border, fill, cx, cy, r_out, r_in)
    glyph = GLYPHS_5X7[letter]
    draw_bitmap(img, glyph, gx, gy, fg)
    return img


def make_pair_badge(w: int, h: int, text: str, border: tuple, fill: tuple, fg: tuple, top_bevel: bool = False) -> Image.Image:
    img = new_canvas(w, h)
    y_top = 1 if h >= 12 else 0
    y_bot = h - 2 if h >= 12 else h - 1
    draw_rounded_box(img, 0, y_top, w - 1, y_bot, border, fill)
    if top_bevel and y_top + 1 < y_bot:
        px = img.load()
        for x in range(2, w - 2):
            px[x, y_top + 1] = border
    if len(text) == 1:
        if text in GLYPHS_5X7 and h >= 11 and w >= 11:
            draw_bitmap(img, GLYPHS_5X7[text], (w - 5) // 2, (h - 7) // 2, fg)
        else:
            draw_bitmap(img, GLYPHS_3X5[text], (w - 3) // 2, (h - 5) // 2, fg)
    else:
        total_w = len(text) * 3 + (len(text) - 1)
        sx = (w - total_w) // 2
        sy = (h - 5) // 2
        for idx, ch in enumerate(text):
            draw_bitmap(img, GLYPHS_3X5[ch], sx + idx * 4, sy, fg)
    return img


def make_dpad_dir(w: int, h: int, direction: str, border: tuple, fill: tuple, accent: tuple) -> Image.Image:
    img = new_canvas(w, h)
    draw_rounded_box(img, 0, 1, w - 1, h - 2, border, fill)
    cx, cy = w // 2, h // 2
    px = img.load()
    # Cross silhouette inside
    for d in range(-3, 4):
        if 1 <= cx + d < w - 1:
            px[cx + d, cy] = MID_GRAY
        if 2 <= cy + d < h - 2:
            px[cx, cy + d] = MID_GRAY
    # Highlight active arm with crisp arrow pixels
    if direction == "L":
        pts = [(cx - 3, cy), (cx - 2, cy - 1), (cx - 2, cy), (cx - 2, cy + 1), (cx - 1, cy)]
    else:
        pts = [(cx + 3, cy), (cx + 2, cy - 1), (cx + 2, cy), (cx + 2, cy + 1), (cx + 1, cy)]
    for x, y in pts:
        px[x, y] = accent
    return img


def make_positional_face(w: int, h: int, pos: str) -> Image.Image:
    """4-dot diamond positional prompt (S/E/W/N) with active dot highlighted."""
    img = new_canvas(w, h)
    draw_rounded_box(img, 0, 1, w - 1, h - 2, WHITE, DIM_FILL)
    cx, cy = w // 2, h // 2
    offsets = {
        "S": (0, 3),
        "N": (0, -3),
        "W": (-3, 0),
        "E": (3, 0),
    }
    px = img.load()
    for k, (ox, oy) in offsets.items():
        c = GEN_ACTIVE if k == pos else GEN_DIM
        dx0, dy0 = cx + ox, cy + oy
        for yy in range(dy0 - 1, dy0 + 2):
            for xx in range(dx0 - 1, dx0 + 2):
                if abs(xx - dx0) + abs(yy - dy0) <= 1 or k == pos:
                    if 1 <= xx < w - 1 and 2 <= yy < h - 2:
                        px[xx, yy] = c
    return img


def make_start_select(w: int, h: int, kind: str, border: tuple, fill: tuple, fg: tuple) -> Image.Image:
    img = new_canvas(w, h)
    draw_rounded_box(img, 0, 2, w - 1, h - 3, border, fill)
    px = img.load()
    cy = h // 2
    cx = w // 2
    if kind == "menu":
        for row_off in (-2, 0, 2):
            for x in range(cx - 4, cx + 5):
                px[x, cy + row_off] = fg
    elif kind == "view":
        # Two overlapping rectangles icon
        for x in range(cx - 4, cx + 1):
            px[x, cy - 2] = fg
            px[x, cy + 1] = fg
        for y in range(cy - 2, cy + 2):
            px[cx - 4, y] = fg
            px[cx, y] = fg
        for x in range(cx - 1, cx + 5):
            px[x, cy - 1] = fg
            px[x, cy + 2] = fg
        for y in range(cy - 1, cy + 3):
            px[cx - 1, y] = fg
            px[cx + 4, y] = fg
    elif kind == "plus":
        draw_bitmap(img, GLYPHS_3X5["+"], cx - 1, cy - 2, fg)
    elif kind == "minus":
        draw_bitmap(img, GLYPHS_3X5["-"], cx - 1, cy - 2, fg)
    elif kind == "select":
        draw_rounded_box(img, cx - 4, cy - 2, cx + 4, cy + 2, fg, fill)
    elif kind == "start":
        # Right-pointing play triangle
        for dx in range(-3, 4):
            half = max(0, (3 - dx) // 1)
            for dy in range(-(3 - (dx + 3) // 2), (3 - (dx + 3) // 2) + 1):
                if cy - 3 <= cy + dy <= cy + 3:
                    px[cx + dx, cy + dy] = fg
    return img


def generate_prompt_sprites() -> int:
    count = 0

    def emit(prefix: str, suffix: str, normal_img: Image.Image, papyrus_img: Image.Image) -> None:
        nonlocal count
        save_sprite(f"button_{prefix}_{suffix}", normal_img)
        save_sprite(f"buttonL_{prefix}_{suffix}", papyrus_img)
        count += 2

    # 1. Xbox (matches Undertale Xbox screenshot aesthetic: white rim, black fill, colored letter)
    xb_faces = [
        ("a", "A", XBOX_GREEN),
        ("b", "B", XBOX_RED),
        ("x", "X", XBOX_BLUE),
        ("y", "Y", XBOX_YELLOW),
    ]
    for suf, ch, col in xb_faces:
        emit("xbox", suf, make_face_button(13, 14, ch, WHITE, BLACK, col), make_face_button(16, 14, ch, WHITE, BLACK, col))
    for suf, txt, bh, plh in [("lb", "LB", 14, 10), ("rb", "RB", 14, 10), ("lt", "LT", 14, 12), ("rt", "RT", 14, 12)]:
        emit("xbox", suf, make_pair_badge(13, bh, txt, WHITE, BLACK, WHITE), make_pair_badge(16, plh, txt, WHITE, BLACK, WHITE))
    for suf, txt in [("ls", "LS"), ("rs", "RS")]:
        emit("xbox", suf, make_pair_badge(12, 14, txt, WHITE, BLACK, WHITE), make_pair_badge(16, 14, txt, WHITE, BLACK, WHITE))
    emit("xbox", "view", make_start_select(18, 14, "view", WHITE, BLACK, WHITE), make_start_select(16, 14, "view", WHITE, BLACK, WHITE))
    emit("xbox", "menu", make_start_select(18, 14, "menu", WHITE, BLACK, WHITE), make_start_select(16, 14, "menu", WHITE, BLACK, WHITE))
    emit("xbox", "dpad_l", make_dpad_dir(12, 14, "L", WHITE, BLACK, WHITE), make_dpad_dir(16, 14, "L", WHITE, BLACK, WHITE))
    emit("xbox", "dpad_r", make_dpad_dir(12, 14, "R", WHITE, BLACK, WHITE), make_dpad_dir(16, 14, "R", WHITE, BLACK, WHITE))

    # 2. Nintendo Switch (light/white button fill with crisp dark letter, crimson accents on +/-/Dpad)
    for suf, ch in [("a", "A"), ("b", "B"), ("x", "X"), ("y", "Y")]:
        emit("nsw", suf, make_face_button(13, 14, ch, WHITE, NSW_FILL, NSW_DARK), make_face_button(16, 14, ch, WHITE, NSW_FILL, NSW_DARK))
    for suf, txt, plh in [("l", "L", 10), ("r", "R", 10), ("zl", "ZL", 12), ("zr", "ZR", 12)]:
        emit("nsw", suf, make_pair_badge(13, 14, txt, WHITE, NSW_DARK, WHITE), make_pair_badge(16, plh, txt, WHITE, NSW_DARK, WHITE))
    for suf, txt in [("ls", "L3"), ("rs", "R3")]:
        emit("nsw", suf, make_pair_badge(12, 14, txt, WHITE, NSW_DARK, WHITE), make_pair_badge(16, 14, txt, WHITE, NSW_DARK, WHITE))
    emit("nsw", "minus", make_start_select(14, 14, "minus", WHITE, NSW_DARK, WHITE), make_start_select(16, 11, "minus", WHITE, NSW_DARK, WHITE))
    emit("nsw", "plus", make_start_select(14, 14, "plus", WHITE, NSW_DARK, WHITE), make_start_select(16, 11, "plus", WHITE, NSW_DARK, WHITE))
    emit("nsw", "dpad_l", make_dpad_dir(12, 14, "L", WHITE, NSW_DARK, NSW_RED), make_dpad_dir(16, 14, "L", WHITE, NSW_DARK, NSW_RED))
    emit("nsw", "dpad_r", make_dpad_dir(12, 14, "R", WHITE, NSW_DARK, NSW_RED), make_dpad_dir(16, 14, "R", WHITE, NSW_DARK, NSW_RED))

    # 3. Steam Deck (dark matte slate fill, crisp white rim & monochrome letters, Deck cyan accent on menu/dpad)
    for suf, ch in [("a", "A"), ("b", "B"), ("x", "X"), ("y", "Y")]:
        emit("deck", suf, make_face_button(13, 14, ch, WHITE, DECK_DARK, WHITE), make_face_button(16, 14, ch, WHITE, DECK_DARK, WHITE))
    for suf, txt, plh in [("l1", "L1", 10), ("r1", "R1", 10), ("l2", "L2", 12), ("r2", "R2", 12)]:
        emit("deck", suf, make_pair_badge(13, 14, txt, WHITE, DECK_DARK, WHITE), make_pair_badge(16, plh, txt, WHITE, DECK_DARK, WHITE))
    for suf, txt in [("l3", "L3"), ("r3", "R3")]:
        emit("deck", suf, make_pair_badge(12, 14, txt, WHITE, DECK_DARK, WHITE), make_pair_badge(16, 14, txt, WHITE, DECK_DARK, WHITE))
    emit("deck", "view", make_start_select(18, 14, "view", WHITE, DECK_DARK, DECK_ACCENT), make_start_select(16, 14, "view", WHITE, DECK_DARK, DECK_ACCENT))
    emit("deck", "menu", make_start_select(18, 14, "menu", WHITE, DECK_DARK, DECK_ACCENT), make_start_select(16, 14, "menu", WHITE, DECK_DARK, DECK_ACCENT))
    emit("deck", "dpad_l", make_dpad_dir(12, 14, "L", WHITE, DECK_DARK, DECK_ACCENT), make_dpad_dir(16, 14, "L", WHITE, DECK_DARK, DECK_ACCENT))
    emit("deck", "dpad_r", make_dpad_dir(12, 14, "R", WHITE, DECK_DARK, DECK_ACCENT), make_dpad_dir(16, 14, "R", WHITE, DECK_DARK, DECK_ACCENT))

    # 4. Generic / Positional (4-dot diamond positional prompt)
    for suf, pos in [("south", "S"), ("east", "E"), ("west", "W"), ("north", "N")]:
        emit("gen", suf, make_positional_face(12, 14, pos), make_positional_face(16, 14, pos))
    for suf, txt, plh in [("l1", "L1", 10), ("r1", "R1", 10), ("l2", "L2", 12), ("r2", "R2", 12)]:
        emit("gen", suf, make_pair_badge(13, 14, txt, WHITE, DIM_FILL, WHITE), make_pair_badge(16, plh, txt, WHITE, DIM_FILL, WHITE))
    for suf, txt in [("l3", "L3"), ("r3", "R3")]:
        emit("gen", suf, make_pair_badge(12, 14, txt, WHITE, DIM_FILL, WHITE), make_pair_badge(16, 14, txt, WHITE, DIM_FILL, WHITE))
    emit("gen", "select", make_start_select(18, 14, "select", WHITE, DIM_FILL, WHITE), make_start_select(16, 11, "select", WHITE, DIM_FILL, WHITE))
    emit("gen", "start", make_start_select(18, 14, "start", WHITE, DIM_FILL, WHITE), make_start_select(16, 11, "start", WHITE, DIM_FILL, WHITE))
    emit("gen", "dpad_l", make_dpad_dir(12, 14, "L", WHITE, DIM_FILL, GEN_ACTIVE), make_dpad_dir(16, 14, "L", WHITE, DIM_FILL, GEN_ACTIVE))
    emit("gen", "dpad_r", make_dpad_dir(12, 14, "R", WHITE, DIM_FILL, GEN_ACTIVE), make_dpad_dir(16, 14, "R", WHITE, DIM_FILL, GEN_ACTIVE))

    return count


def generate_trophy_sprites() -> int:
    mapping = [
        ("spr_trophy_bronze", "75px-Trophy_sprite_Bronze.png.webp"),
        ("spr_trophy_silver", "75px-Trophy_sprite_Silver.png.webp"),
        ("spr_trophy_gold", "75px-Trophy_sprite_Gold.png.webp"),
        ("spr_trophy_platinum", "75px-Trophy_sprite_Platinum.png.webp"),
    ]
    for spr_name, src_name in mapping:
        src = UNDERTALE_REF_DIR / src_name
        if not src.is_file():
            src = UNDERTALE_REF_DIR / "reference" / src_name
        out_png = TEXTURES_DIR / f"{spr_name}.png"
        subprocess.run(
            ["magick", str(src), "-filter", "point", "-resize", "25x25", f"PNG32:{out_png}"],
            check=True,
        )
        write_sprite_yaml(spr_name, 25, 25, frames=1)

    # Create dark silhouette locked trophy icon based on Bronze sprite
    bronze = Image.open(TEXTURES_DIR / "spr_trophy_bronze.png").convert("RGBA")
    locked = Image.new("RGBA", bronze.size, BLACK)
    bpx = bronze.load()
    lpx = locked.load()
    for y in range(bronze.height):
        for x in range(bronze.width):
            r, g, b, a = bpx[x, y]
            if a > 128 and (r + g + b) > 100:
                lpx[x, y] = (58, 58, 66, 255)
            else:
                lpx[x, y] = (12, 12, 14, 255)
    save_sprite("spr_trophy_locked", locked)
    return 5


def extract_run_sprites() -> int:
    import io

    bbox = (0, 19, 19, 29)
    specs = [
        ("spr_friskrund", 4),
        ("spr_friskrunr", 8),
        ("spr_friskrunu", 4),
    ]
    extracted = 0
    with zipfile.ZipFile(RUN_MOD_ZIP, "r") as zf:
        for spr_name, nframes in specs:
            frames_imgs = []
            for idx in range(nframes):
                entry = f"Frisk Running Sprites/{spr_name}_{idx}.png"
                im = Image.open(io.BytesIO(zf.read(entry))).convert("RGBA")
                frames_imgs.append(im)
                extracted += 1
            fw, fh = frames_imgs[0].size
            strip = Image.new("RGBA", (fw * nframes, fh), TRANSPARENT)
            for idx, im in enumerate(frames_imgs):
                strip.paste(im, (idx * fw, 0))
            save_sprite(spr_name, strip, frames=nframes, bbox=bbox)
    return extracted


def generate_border_sprites() -> int:
    """Generate crisp 960x540 console border overlays (2x-scaled from 480x270 pixel art)."""
    # Inner 320x240 cutout in 480x270 space: x=[80..400), y=[15..255)
    W, H = 480, 270
    IX0, IY0, IX1, IY1 = 80, 15, 400, 255

    def finish_border(im: Image.Image) -> Image.Image:
        # Ensure cutout stays black/transparent and upscale cleanly 2x to 960x540.
        px = im.load()
        for yy in range(IY0, IY1):
            for xx in range(IX0, IX1):
                px[xx, yy] = BLACK
        return im.resize((960, 540), Image.Resampling.NEAREST)

    def frame_rect(draw: ImageDraw.ImageDraw, col, outer=2):
        draw.rectangle([IX0 - outer, IY0 - outer, IX1 + outer - 1, IY1 + outer - 1], fill=col)

    count = 0

    # 1. Simple white line bezel on black
    im = Image.new("RGBA", (W, H), BLACK)
    d = ImageDraw.Draw(im)
    d.rectangle([10, 6, W - 11, H - 7], outline=(90, 90, 96, 255))
    frame_rect(d, WHITE, 1)
    save_sprite("spr_mod_border_line", finish_border(im))
    count += 1

    # 2. Sepia ornate Ruins frame
    im = Image.new("RGBA", (W, H), (22, 16, 12, 255))
    d = ImageDraw.Draw(im)
    for y in range(0, H, 12):
        for x in range(0, W, 24):
            off = 12 if (y // 12) % 2 else 0
            d.rectangle([x + off, y, x + off + 22, y + 10], outline=(46, 34, 24, 255))
    for cx, cy in [(28, 28), (W - 29, 28), (28, H - 29), (W - 29, H - 29)]:
        d.rectangle([cx - 12, cy - 12, cx + 12, cy + 12], outline=(146, 114, 82, 255))
        d.rectangle([cx - 7, cy - 7, cx + 7, cy + 7], fill=(74, 54, 38, 255), outline=(188, 152, 112, 255))
    frame_rect(d, (188, 152, 112, 255), 2)
    save_sprite("spr_mod_border_sepia", finish_border(im))
    count += 1

    # 3. Ruins purple stone brick & pillars
    im = Image.new("RGBA", (W, H), (30, 14, 38, 255))
    d = ImageDraw.Draw(im)
    for y in range(0, H, 14):
        for x in range(0, W, 28):
            off = 14 if (y // 14) % 2 else 0
            d.rectangle([x + off + 1, y + 1, x + off + 26, y + 12], fill=(48, 22, 60, 255), outline=(22, 10, 28, 255))
    for px_x in (20, 44, W - 44, W - 20):
        d.rectangle([px_x - 8, 0, px_x + 8, H - 1], fill=(64, 32, 78, 255), outline=(92, 48, 108, 255))
        for vy in range(10, H - 20, 24):
            d.line([px_x - 4, vy, px_x + 3, vy + 12], fill=(82, 138, 72, 255))
    frame_rect(d, (164, 102, 186, 255), 2)
    save_sprite("spr_mod_border_ruins", finish_border(im))
    count += 1

    # 4. Snowdin night sky, pines, and falling snow
    im = Image.new("RGBA", (W, H), (14, 22, 46, 255))
    d = ImageDraw.Draw(im)
    for sy in range(18, H - 50, 23):
        for sx in (18, 42, 64, W - 64, W - 40, W - 18):
            if (sx + sy) % 5 < 3:
                d.point((sx, sy), fill=(210, 228, 255, 255))
                if (sx * 3 + sy) % 7 == 0:
                    d.point((sx + 1, sy), fill=(245, 250, 255, 255))
    # Pine silhouettes on side margins
    for tx in (22, 54, W - 54, W - 22):
        for tier in range(4):
            top_y = 145 + tier * 18
            half_w = 10 + tier * 5
            d.polygon([(tx, top_y), (tx - half_w, top_y + 22), (tx + half_w, top_y + 22)], fill=(24, 56, 52, 255))
            d.line([(tx, top_y), (tx + half_w - 2, top_y + 18)], fill=(196, 226, 248, 255))
    d.rectangle([0, H - 36, W - 1, H - 1], fill=(208, 224, 242, 255))
    d.rectangle([0, H - 40, W - 1, H - 36], fill=(242, 248, 255, 255))
    frame_rect(d, (186, 220, 248, 255), 2)
    save_sprite("spr_mod_border_tundra", finish_border(im))
    count += 1

    # 5. Waterfall dark slate walls, glowing crystals & echo blooms
    im = Image.new("RGBA", (W, H), (10, 18, 30, 255))
    d = ImageDraw.Draw(im)
    for y in range(0, H, 18):
        for x in range(0, W, 24):
            d.rectangle([x + 1, y + 1, x + 22, y + 16], fill=(16, 28, 44, 255), outline=(8, 14, 24, 255))
    for cy in (44, 118, 198):
        for cx in (26, 58, W - 58, W - 26):
            d.polygon([(cx, cy - 10), (cx + 6, cy), (cx + 3, cy + 10), (cx - 3, cy + 10), (cx - 6, cy)], fill=(54, 198, 232, 255))
            d.point((cx - 1, cy - 4), fill=(180, 248, 255, 255))
    for ey in (78, 162, 232):
        for ex in (40, W - 40):
            d.line([ex, ey, ex, ey + 14], fill=(40, 132, 128, 255))
            d.rectangle([ex - 5, ey - 5, ex + 5, ey + 3], fill=(92, 230, 255, 255))
    frame_rect(d, (72, 196, 230, 255), 2)
    save_sprite("spr_mod_border_water", finish_border(im))
    count += 1

    # 6. Hotland / CORE industrial dark steel & magma conduits
    im = Image.new("RGBA", (W, H), (26, 12, 14, 255))
    d = ImageDraw.Draw(im)
    for x in (14, 48, W - 49, W - 15):
        d.line([x, 0, x, H - 1], fill=(232, 110, 42, 255), width=2)
        d.line([x + 2, 0, x + 2, H - 1], fill=(255, 196, 76, 255))
    for y in range(24, H, 48):
        d.line([0, y, IX0 - 4, y], fill=(82, 46, 52, 255), width=2)
        d.line([IX1 + 4, y, W - 1, y], fill=(82, 46, 52, 255), width=2)
        for rx in (30, W - 30):
            d.rectangle([rx - 4, y - 4, rx + 4, y + 4], fill=(128, 72, 74, 255), outline=(255, 148, 60, 255))
    frame_rect(d, (236, 122, 54, 255), 2)
    save_sprite("spr_mod_border_fire", finish_border(im))
    count += 1

    # 7. New Home / Judgement Hall monochrome stone & warm golden pillars
    im = Image.new("RGBA", (W, H), (24, 24, 28, 255))
    d = ImageDraw.Draw(im)
    for x in (16, 48, W - 48, W - 16):
        d.rectangle([x - 10, 0, x + 10, H - 1], fill=(42, 40, 46, 255), outline=(66, 62, 68, 255))
    for wy in (40, 128):
        for wx in (32, W - 32):
            d.rectangle([wx - 8, wy, wx + 8, wy + 46], fill=(192, 162, 82, 255), outline=(240, 212, 122, 255))
            d.line([wx - 8, wy + 22, wx + 8, wy + 22], fill=(56, 48, 34, 255), width=2)
    frame_rect(d, (226, 202, 128, 255), 2)
    save_sprite("spr_mod_border_castle", finish_border(im))
    count += 1

    # 8. True Lab muted steel tiles & sterile scanlines
    im = Image.new("RGBA", (W, H), (16, 22, 22, 255))
    d = ImageDraw.Draw(im)
    for y in range(0, H, 16):
        for x in range(0, W, 16):
            shade = 26 if ((x // 16 + y // 16) % 2 == 0) else 22
            d.rectangle([x, y, x + 15, y + 15], fill=(shade, shade + 8, shade + 7, 255), outline=(12, 18, 18, 255))
    for sy in range(0, H, 4):
        d.line([0, sy, W - 1, sy], fill=(14, 20, 20, 255))
    frame_rect(d, (112, 146, 138, 255), 2)
    save_sprite("spr_mod_border_truelab", finish_border(im))
    count += 1

    # 9. Rad arcade neon grid & stars
    im = Image.new("RGBA", (W, H), (14, 10, 28, 255))
    d = ImageDraw.Draw(im)
    for y in range(0, H, 16):
        d.line([0, y, W - 1, y], fill=(120, 38, 146, 255))
    for x in range(0, W, 16):
        d.line([x, 0, x, H - 1], fill=(42, 118, 176, 255))
    for sx, sy, col in [
        (24, 32, (255, 92, 212, 255)),
        (56, 88, (92, 240, 255, 255)),
        (36, 196, (255, 232, 92, 255)),
        (W - 32, 44, (92, 240, 255, 255)),
        (W - 58, 132, (255, 92, 212, 255)),
        (W - 26, 210, (255, 232, 92, 255)),
    ]:
        d.rectangle([sx - 2, sy - 2, sx + 2, sy + 2], fill=col)
    frame_rect(d, (92, 236, 255, 255), 2)
    save_sprite("spr_mod_border_rad", finish_border(im))
    count += 1

    return count


def generate_armor_sprites() -> int:
    """Generate 20x30 directional overworld armor overlay sprites aligned to Frisk."""
    W, H = 20, 30
    count = 0

    def emit_armor(key: str, draw_fn) -> None:
        nonlocal count
        for d in ("d", "u", "r"):
            im = Image.new("RGBA", (W, H), TRANSPARENT)
            draw_fn(im, ImageDraw.Draw(im), d)
            save_sprite(f"spr_armor_{key}_{d}", im)
            count += 1

    # Faded Ribbon (pink bow on right side of hair / back of head)
    def draw_ribbon(im, d, dir_):
        out = (96, 36, 68, 255)
        pk = (255, 162, 206, 255)
        hi = (255, 214, 234, 255)
        if dir_ == "d":
            d.rectangle([12, 1, 16, 4], fill=pk, outline=out)
            d.rectangle([13, 2, 15, 3], fill=hi)
            d.point((14, 4), fill=pk)
        elif dir_ == "u":
            d.rectangle([11, 2, 16, 5], fill=pk, outline=out)
            d.point((13, 3), fill=hi)
        else:
            d.rectangle([7, 1, 11, 4], fill=pk, outline=out)
            d.point((9, 2), fill=hi)

    # Manly Bandanna (red headband with white knot ties)
    def draw_bandanna(im, d, dir_):
        out = (96, 20, 20, 255)
        red = (224, 58, 52, 255)
        hi = (248, 124, 108, 255)
        if dir_ == "d":
            d.rectangle([3, 3, 15, 6], fill=red, outline=out)
            d.line([4, 4, 14, 4], fill=hi)
        elif dir_ == "u":
            d.rectangle([3, 3, 16, 6], fill=red, outline=out)
            d.rectangle([8, 4, 11, 6], fill=WHITE)
            d.line([8, 7, 6, 10], fill=red, width=2)
            d.line([11, 7, 13, 10], fill=red, width=2)
        else:
            d.rectangle([2, 3, 16, 6], fill=red, outline=out)
            d.line([2, 5, 0, 8], fill=red)
            d.line([3, 6, 1, 9], fill=out)

    # Old Tutu (lavender/sky-blue pleated tutu skirt around waist)
    def draw_tutu(im, d, dir_):
        out = (64, 58, 128, 255)
        mid = (182, 188, 255, 255)
        hi = (228, 232, 255, 255)
        if dir_ in ("d", "u"):
            d.rectangle([3, 21, 16, 25], fill=mid, outline=out)
            for px in (4, 7, 10, 13, 15):
                d.line([px, 22, px, 24], fill=hi)
        else:
            d.rectangle([4, 21, 14, 25], fill=mid, outline=out)
            for px in (6, 9, 12):
                d.line([px, 22, px, 24], fill=hi)

    # Cloudy Glasses (dark-rimmed glasses over eyes)
    def draw_glasses(im, d, dir_):
        rim = (28, 30, 44, 255)
        lens = (168, 218, 246, 255)
        if dir_ == "d":
            d.rectangle([4, 8, 8, 11], fill=lens, outline=rim)
            d.rectangle([10, 8, 14, 11], fill=lens, outline=rim)
            d.point((9, 9), fill=rim)
            d.line([2, 9, 4, 9], fill=rim)
            d.line([14, 9, 16, 9], fill=rim)
        elif dir_ == "u":
            d.line([2, 9, 3, 9], fill=rim)
            d.line([16, 9, 17, 9], fill=rim)
        else:
            d.rectangle([11, 8, 15, 11], fill=lens, outline=rim)
            d.line([5, 9, 11, 9], fill=rim)

    # Stained Apron (cream chef apron + waist strap)
    def draw_apron(im, d, dir_):
        out = (128, 114, 96, 255)
        cloth = (248, 244, 232, 255)
        stain = (212, 140, 128, 255)
        if dir_ == "d":
            d.rectangle([6, 17, 13, 24], fill=cloth, outline=out)
            d.line([7, 16, 7, 17], fill=cloth)
            d.line([12, 16, 12, 17], fill=cloth)
            d.point((8, 21), fill=stain)
            d.point((11, 20), fill=stain)
        elif dir_ == "u":
            d.line([5, 20, 14, 20], fill=out)
            d.rectangle([8, 19, 11, 21], fill=cloth, outline=out)
            d.line([9, 22, 8, 24], fill=cloth)
            d.line([11, 22, 12, 24], fill=cloth)
        else:
            d.rectangle([8, 17, 13, 24], fill=cloth, outline=out)
            d.line([5, 20, 8, 20], fill=out)
            d.point((11, 21), fill=stain)

    # Cowboy Hat (wide-brimmed brown hat + tan band)
    def draw_cowboy(im, d, dir_):
        out = (64, 34, 14, 255)
        br = (158, 92, 42, 255)
        hi = (198, 126, 66, 255)
        band = (232, 198, 112, 255)
        if dir_ in ("d", "u"):
            d.rectangle([5, 0, 13, 3], fill=br, outline=out)
            d.line([6, 1, 12, 1], fill=hi)
            d.line([6, 2, 12, 2], fill=band)
            d.rectangle([1, 3, 17, 4], fill=br, outline=out)
            d.point((1, 2), fill=br)
            d.point((17, 2), fill=br)
        else:
            d.rectangle([4, 0, 12, 3], fill=br, outline=out)
            d.line([5, 1, 11, 1], fill=hi)
            d.line([5, 2, 11, 2], fill=band)
            d.rectangle([0, 3, 17, 4], fill=br, outline=out)

    # Heart Locket / The Locket
    def make_locket(heart_col, chain_col):
        def draw_locket(im, d, dir_):
            rim = (118, 78, 18, 255)
            if dir_ == "d":
                d.line([7, 16, 12, 16], fill=chain_col)
                d.rectangle([8, 17, 11, 20], fill=heart_col, outline=rim)
                d.point((9, 21), fill=heart_col)
            elif dir_ == "u":
                d.line([7, 16, 12, 16], fill=chain_col)
            else:
                d.line([8, 16, 11, 16], fill=chain_col)
                d.rectangle([10, 17, 13, 20], fill=heart_col, outline=rim)
        return draw_locket

    # Temmie Armor (silver shoulder pauldrons + Temmie blue/yellow chest crest)
    def draw_temmie(im, d, dir_):
        rim = (72, 82, 102, 255)
        steel = (212, 222, 238, 255)
        blue = (72, 152, 240, 255)
        gold = (248, 222, 72, 255)
        if dir_ == "d":
            d.rectangle([3, 17, 6, 20], fill=steel, outline=rim)
            d.rectangle([13, 17, 16, 20], fill=steel, outline=rim)
            d.rectangle([7, 18, 12, 21], fill=blue, outline=rim)
            d.line([8, 19, 11, 19], fill=gold)
        elif dir_ == "u":
            d.rectangle([3, 17, 6, 20], fill=steel, outline=rim)
            d.rectangle([13, 17, 16, 20], fill=steel, outline=rim)
            d.line([7, 18, 12, 18], fill=steel)
        else:
            d.rectangle([5, 17, 10, 20], fill=steel, outline=rim)
            d.rectangle([10, 18, 13, 21], fill=blue, outline=rim)
            d.point((12, 19), fill=gold)

    emit_armor("ribbon", draw_ribbon)
    emit_armor("bandanna", draw_bandanna)
    emit_armor("tutu", draw_tutu)
    emit_armor("glasses", draw_glasses)
    emit_armor("apron", draw_apron)
    emit_armor("cowboy", draw_cowboy)
    emit_armor("locket", make_locket((248, 212, 72, 255), (218, 176, 48, 255)))
    emit_armor("locket_real", make_locket((255, 72, 92, 255), (255, 232, 92, 255)))
    emit_armor("temmie", draw_temmie)
    return count


def main() -> None:
    TEXTURES_DIR.mkdir(parents=True, exist_ok=True)
    PROPS_DIR.mkdir(parents=True, exist_ok=True)

    for old_png in TEXTURES_DIR.glob("*.png"):
        old_png.unlink()
    for old_yaml in PROPS_DIR.glob("*.yaml"):
        old_yaml.unlink()

    prompts = generate_prompt_sprites()
    trophies = generate_trophy_sprites()
    run_frames = extract_run_sprites()
    borders = generate_border_sprites()
    armors = generate_armor_sprites()
    print(
        f"Generated {prompts} prompt sprites, {trophies} trophy sprites, "
        f"{run_frames} run sprite frames, {borders} console borders, and {armors} armor overlays."
    )


if __name__ == "__main__":
    main()
