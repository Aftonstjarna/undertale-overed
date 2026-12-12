#!/usr/bin/env python3
"""Generate pixel-art controller prompts, PlayStation trophy icons, and Frisk run sprites."""

from pathlib import Path
import subprocess
import zipfile
from PIL import Image

REPO_ROOT = Path(__file__).resolve().parent.parent
UNDERTALE_REF_DIR = Path("/home/afton/.dev/undertale")
RUN_MOD_ZIP = UNDERTALE_REF_DIR / "example mods" / "run_mod_d3ec5.zip"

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
    print(f"Generated {prompts} prompt sprites, {trophies} trophy sprites, and {run_frames} run sprite frames.")


if __name__ == "__main__":
    main()
