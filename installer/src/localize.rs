use std::collections::{HashMap, HashSet};
use std::path::Path;

use anyhow::{bail, Context, Result};
use image::ImageFormat;
use libgm::gml::instruction::PushValue;
use libgm::gml::Instruction;
use libgm::wad::elements::font::{FontSize, Glyph, Kerning};
use libgm::wad::elements::sprite::MaskEntry;
use libgm::wad::elements::texture_page::{GMImage, GMTexturePage};
use libgm::wad::elements::texture_page_item::GMTexturePageItem;
use libgm::wad::elements::GMListChunk;
use libgm::wad::{GMData, GMRef, ParsingOptions};

#[derive(Debug, Clone)]
struct ChunkSpan {
    start: usize,
    end: usize,
}

fn read_u8_at(bytes: &[u8], pos: usize) -> Result<u8> {
    bytes
        .get(pos)
        .copied()
        .with_context(|| format!("Unexpected EOF reading u8 at offset 0x{pos:08X}"))
}

fn read_u16_at(bytes: &[u8], pos: usize) -> Result<u16> {
    let slice: [u8; 2] = bytes
        .get(pos..pos + 2)
        .with_context(|| format!("Unexpected EOF reading u16 at offset 0x{pos:08X}"))?
        .try_into()
        .unwrap();
    Ok(u16::from_le_bytes(slice))
}

fn read_i16_at(bytes: &[u8], pos: usize) -> Result<i16> {
    let slice: [u8; 2] = bytes
        .get(pos..pos + 2)
        .with_context(|| format!("Unexpected EOF reading i16 at offset 0x{pos:08X}"))?
        .try_into()
        .unwrap();
    Ok(i16::from_le_bytes(slice))
}

fn read_u32_at(bytes: &[u8], pos: usize) -> Result<u32> {
    let slice: [u8; 4] = bytes
        .get(pos..pos + 4)
        .with_context(|| format!("Unexpected EOF reading u32 at offset 0x{pos:08X}"))?
        .try_into()
        .unwrap();
    Ok(u32::from_le_bytes(slice))
}

fn read_u32_be_at(bytes: &[u8], pos: usize) -> Result<u32> {
    let slice: [u8; 4] = bytes
        .get(pos..pos + 4)
        .with_context(|| format!("Unexpected EOF reading big-endian u32 at offset 0x{pos:08X}"))?
        .try_into()
        .unwrap();
    Ok(u32::from_be_bytes(slice))
}

fn read_i32_at(bytes: &[u8], pos: usize) -> Result<i32> {
    let slice: [u8; 4] = bytes
        .get(pos..pos + 4)
        .with_context(|| format!("Unexpected EOF reading i32 at offset 0x{pos:08X}"))?
        .try_into()
        .unwrap();
    Ok(i32::from_le_bytes(slice))
}

fn read_f32_at(bytes: &[u8], pos: usize) -> Result<f32> {
    let slice: [u8; 4] = bytes
        .get(pos..pos + 4)
        .with_context(|| format!("Unexpected EOF reading f32 at offset 0x{pos:08X}"))?
        .try_into()
        .unwrap();
    Ok(f32::from_le_bytes(slice))
}

fn read_gm_string_opt(bytes: &[u8], ptr: u32) -> Result<Option<String>> {
    if ptr == 0 {
        return Ok(None);
    }
    let ptr = ptr as usize;
    if ptr < 4 || ptr > bytes.len() {
        bail!("Invalid GM string pointer 0x{ptr:08X}");
    }
    let len = read_u32_at(bytes, ptr - 4)? as usize;
    let end = ptr
        .checked_add(len)
        .filter(|&e| e <= bytes.len())
        .with_context(|| format!("String at 0x{ptr:08X} overflows file length"))?;
    Ok(Some(String::from_utf8_lossy(&bytes[ptr..end]).into_owned()))
}

fn read_gm_string(bytes: &[u8], ptr: u32) -> Result<String> {
    read_gm_string_opt(bytes, ptr)?.context("Unexpected null GM string pointer")
}

fn parse_iff_chunks(bytes: &[u8]) -> Result<HashMap<[u8; 4], ChunkSpan>> {
    if bytes.len() < 12 || &bytes[..4] != b"FORM" {
        bail!("Not a valid GameMaker IFF FORM data.win file");
    }
    let declared_rem = read_u32_at(bytes, 4)? as usize;
    let total_end = 8usize
        .checked_add(declared_rem)
        .filter(|&end| end <= bytes.len())
        .unwrap_or(bytes.len());

    let mut pos = 8usize;
    let mut map = HashMap::new();
    while pos + 8 <= total_end {
        let name: [u8; 4] = bytes[pos..pos + 4].try_into().unwrap();
        let len = read_u32_at(bytes, pos + 4)? as usize;
        let start = pos + 8;
        let end = start
            .checked_add(len)
            .filter(|&e| e <= total_end)
            .with_context(|| {
                format!(
                    "Chunk {} at 0x{:08X} length {} exceeds file size",
                    String::from_utf8_lossy(&name),
                    pos,
                    len
                )
            })?;
        map.insert(name, ChunkSpan { start, end });
        pos = end;
    }
    Ok(map)
}

fn slice_png_at(bytes: &[u8], start: usize, chunk_end: usize) -> Result<Vec<u8>> {
    const PNG_SIG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
    let sig = bytes
        .get(start..start + 8)
        .with_context(|| format!("Texture PNG header out of bounds at 0x{start:08X}"))?;
    if sig != PNG_SIG {
        bail!("Expected PNG texture header at 0x{start:08X}");
    }
    let mut pos = start + 8;
    while pos + 12 <= chunk_end {
        let chunk_len = read_u32_be_at(bytes, pos)? as usize;
        let chunk_type = &bytes[pos + 4..pos + 8];
        let next = pos + 12 + chunk_len;
        if next > chunk_end {
            bail!("PNG chunk overflows TXTR chunk bounds at 0x{pos:08X}");
        }
        pos = next;
        if chunk_type == b"IEND" {
            return Ok(bytes[start..pos].to_vec());
        }
    }
    bail!("PNG IEND marker missing for texture at 0x{start:08X}")
}

#[derive(Debug, Clone)]
struct LocTexturePage {
    scaled: u32,
    png: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LocTexturePageItem {
    source_x: u16,
    source_y: u16,
    source_width: u16,
    source_height: u16,
    target_x: u16,
    target_y: u16,
    target_width: u16,
    target_height: u16,
    bounding_width: u16,
    bounding_height: u16,
    texture_page_id: usize,
}

#[derive(Debug, Clone)]
struct LocFont {
    display_name: Option<String>,
    em_size_raw: u32,
    bold: bool,
    italic: bool,
    range_start: u16,
    charset: u8,
    anti_alias: u8,
    range_end: u32,
    tpag_idx: usize,
    scale_x: f32,
    scale_y: f32,
    glyphs: Vec<Glyph>,
}

#[derive(Debug, Clone)]
struct LocSprite {
    width: u32,
    height: u32,
    margin_left: i32,
    margin_right: i32,
    margin_bottom: i32,
    margin_top: i32,
    transparent: bool,
    smooth: bool,
    preload: bool,
    bbox_mode: i32,
    origin_x: i32,
    origin_y: i32,
    tpag_indices: Vec<Option<usize>>,
    collision_masks: Vec<MaskEntry>,
}

#[derive(Debug, Clone)]
struct LocBackground {
    transparent: bool,
    smooth: bool,
    preload: bool,
    tpag_idx: Option<usize>,
}

#[derive(Debug, Clone)]
struct LocRoom {
    caption: Option<String>,
}

#[derive(Debug, Clone)]
struct LocCode {
    name: String,
    instr_count: usize,
    push_strings: Vec<(usize, String)>,
}

#[derive(Debug)]
struct LocData {
    wad_version: u8,
    display_name: String,
    txtr: Vec<LocTexturePage>,
    tpags: Vec<LocTexturePageItem>,
    fonts: Vec<LocFont>,
    sprites: Vec<LocSprite>,
    backgrounds: Vec<LocBackground>,
    rooms: Vec<LocRoom>,
    codes: Vec<LocCode>,
}

fn read_pointer_table(bytes: &[u8], span: &ChunkSpan) -> Result<Vec<usize>> {
    let count = read_u32_at(bytes, span.start)? as usize;
    let table_end = span.start + 4 + count * 4;
    if table_end > span.end {
        bail!("Pointer table overflows chunk bounds ({count} entries)");
    }
    let mut ptrs = Vec::with_capacity(count);
    for i in 0..count {
        ptrs.push(read_u32_at(bytes, span.start + 4 + i * 4)? as usize);
    }
    Ok(ptrs)
}

fn extract_raw_txtr_pages(bytes: &[u8], chunks: &HashMap<[u8; 4], ChunkSpan>) -> Result<Vec<LocTexturePage>> {
    let span = chunks.get(b"TXTR").context("Missing TXTR chunk")?;
    let ptrs = read_pointer_table(bytes, span)?;
    let mut out = Vec::with_capacity(ptrs.len());
    for ptr in ptrs {
        let scaled = read_u32_at(bytes, ptr)?;
        let blob_ptr = read_u32_at(bytes, ptr + 4)? as usize;
        if blob_ptr == 0 {
            bail!("External texture page encountered in data.win (not supported)");
        }
        let png = slice_png_at(bytes, blob_ptr, span.end)?;
        out.push(LocTexturePage { scaled, png });
    }
    Ok(out)
}

fn extract_raw_txtr_pngs(bytes: &[u8]) -> Result<Vec<Vec<u8>>> {
    let chunks = parse_iff_chunks(bytes)?;
    Ok(extract_raw_txtr_pages(bytes, &chunks)?
        .into_iter()
        .map(|p| p.png)
        .collect())
}

impl LocData {
    fn parse(bytes: &[u8]) -> Result<Self> {
        let chunks = parse_iff_chunks(bytes)?;

        // 1. GEN8
        let gen8 = chunks.get(b"GEN8").context("Missing GEN8 chunk")?;
        if gen8.start + 104 > gen8.end {
            bail!("Truncated GEN8 chunk");
        }
        let wad_version = read_u8_at(bytes, gen8.start + 1)?;
        if wad_version < 15 {
            bail!("Unsupported localization WAD version {wad_version}; expected Undertale v1.08 (WAD 16)");
        }
        let major_version = read_u32_at(bytes, gen8.start + 44)?;
        if major_version >= 2 {
            bail!("Expected GameMaker Studio 1.x Undertale v1.08 data.win, got GMS version {major_version}");
        }
        let display_name_ptr = read_u32_at(bytes, gen8.start + 100)?;
        let display_name = read_gm_string(bytes, display_name_ptr)?;

        // 2. STRG (direct pointer lookup avoids dead padding gaps between strings)
        let strg = chunks.get(b"STRG").context("Missing STRG chunk")?;
        let str_ptrs = read_pointer_table(bytes, strg)?;
        let mut strings = Vec::with_capacity(str_ptrs.len());
        for ptr in str_ptrs {
            if ptr + 4 > strg.end {
                bail!("STRG entry pointer 0x{ptr:08X} out of chunk bounds");
            }
            let len = read_u32_at(bytes, ptr)? as usize;
            let end = ptr + 4 + len;
            if end > strg.end {
                bail!("STRG string at 0x{ptr:08X} overflows STRG chunk");
            }
            strings.push(String::from_utf8_lossy(&bytes[ptr + 4..end]).into_owned());
        }

        // 3. TXTR
        let txtr = extract_raw_txtr_pages(bytes, &chunks)?;

        // 4. TPAG
        let tpag_span = chunks.get(b"TPAG").context("Missing TPAG chunk")?;
        let tpag_ptrs = read_pointer_table(bytes, tpag_span)?;
        let mut tpag_ptr_to_idx = HashMap::with_capacity(tpag_ptrs.len());
        let mut tpags = Vec::with_capacity(tpag_ptrs.len());
        for (idx, ptr) in tpag_ptrs.into_iter().enumerate() {
            if ptr + 22 > tpag_span.end {
                bail!("TPAG item {idx} at 0x{ptr:08X} out of bounds");
            }
            tpag_ptr_to_idx.insert(ptr as u32, idx);
            tpags.push(LocTexturePageItem {
                source_x: read_u16_at(bytes, ptr)?,
                source_y: read_u16_at(bytes, ptr + 2)?,
                source_width: read_u16_at(bytes, ptr + 4)?,
                source_height: read_u16_at(bytes, ptr + 6)?,
                target_x: read_u16_at(bytes, ptr + 8)?,
                target_y: read_u16_at(bytes, ptr + 10)?,
                target_width: read_u16_at(bytes, ptr + 12)?,
                target_height: read_u16_at(bytes, ptr + 14)?,
                bounding_width: read_u16_at(bytes, ptr + 16)?,
                bounding_height: read_u16_at(bytes, ptr + 18)?,
                texture_page_id: read_u16_at(bytes, ptr + 20)? as usize,
            });
        }

        // 5. FONT
        let font_span = chunks.get(b"FONT").context("Missing FONT chunk")?;
        let font_ptrs = read_pointer_table(bytes, font_span)?;
        let mut fonts = Vec::with_capacity(font_ptrs.len());
        for (idx, ptr) in font_ptrs.into_iter().enumerate() {
            if ptr + 44 > font_span.end {
                bail!("FONT[{idx}] at 0x{ptr:08X} out of bounds");
            }
            let _name = read_gm_string(bytes, read_u32_at(bytes, ptr)?)?;
            let display_name = read_gm_string_opt(bytes, read_u32_at(bytes, ptr + 4)?)?;
            let em_size_raw = read_u32_at(bytes, ptr + 8)?;
            let bold = read_u32_at(bytes, ptr + 12)? != 0;
            let italic = read_u32_at(bytes, ptr + 16)? != 0;
            let range_start = read_u16_at(bytes, ptr + 20)?;
            let charset = read_u8_at(bytes, ptr + 22)?;
            let anti_alias = read_u8_at(bytes, ptr + 23)?;
            let range_end = read_u32_at(bytes, ptr + 24)?;
            let tpag_ptr = read_u32_at(bytes, ptr + 28)?;
            let tpag_idx = *tpag_ptr_to_idx
                .get(&tpag_ptr)
                .with_context(|| format!("FONT[{idx}] references unknown TPAG 0x{tpag_ptr:08X}"))?;
            let scale_x = read_f32_at(bytes, ptr + 32)?;
            let scale_y = read_f32_at(bytes, ptr + 36)?;
            let mut cursor = ptr + 40;
            if wad_version >= 17 {
                cursor += 4;
            }
            let g_cnt = read_u32_at(bytes, cursor)? as usize;
            cursor += 4;
            if cursor + g_cnt * 4 > font_span.end {
                bail!("FONT[{idx}] glyph pointer table out of bounds");
            }
            let mut glyphs = Vec::with_capacity(g_cnt);
            for gi in 0..g_cnt {
                let g_ptr = read_u32_at(bytes, cursor + gi * 4)? as usize;
                if g_ptr + 16 > font_span.end {
                    bail!("FONT[{idx}] glyph[{gi}] out of bounds");
                }
                let ch_raw = read_u16_at(bytes, g_ptr)?;
                let character = if ch_raw == 0 {
                    None
                } else {
                    Some(
                        char::from_u32(u32::from(ch_raw))
                            .with_context(|| format!("Invalid char code {ch_raw} in FONT[{idx}]"))?,
                    )
                };
                let x = read_u16_at(bytes, g_ptr + 2)?;
                let y = read_u16_at(bytes, g_ptr + 4)?;
                let width = read_u16_at(bytes, g_ptr + 6)?;
                let height = read_u16_at(bytes, g_ptr + 8)?;
                let shift_modifier = read_i16_at(bytes, g_ptr + 10)?;
                let offset = read_i16_at(bytes, g_ptr + 12)?;
                let k_cnt = read_u16_at(bytes, g_ptr + 14)? as usize;
                let mut kernings = Vec::with_capacity(k_cnt);
                for ki in 0..k_cnt {
                    let kp = g_ptr + 16 + ki * 4;
                    if kp + 4 > font_span.end {
                        bail!("FONT[{idx}] glyph[{gi}] kerning[{ki}] out of bounds");
                    }
                    let kc_raw = read_u16_at(bytes, kp)?;
                    let k_shift = read_i16_at(bytes, kp + 2)?;
                    if let Some(kc) = char::from_u32(u32::from(kc_raw)).filter(|_| kc_raw != 0) {
                        kernings.push(Kerning {
                            character: kc,
                            shift_modifier: k_shift,
                        });
                    }
                }
                glyphs.push(Glyph {
                    character,
                    x,
                    y,
                    width,
                    height,
                    shift_modifier,
                    offset,
                    kernings,
                });
            }

            fonts.push(LocFont {
                display_name,
                em_size_raw,
                bold,
                italic,
                range_start,
                charset,
                anti_alias,
                range_end,
                tpag_idx,
                scale_x,
                scale_y,
                glyphs,
            });
        }

        // 6. SPRT
        let sprt_span = chunks.get(b"SPRT").context("Missing SPRT chunk")?;
        let sprt_ptrs = read_pointer_table(bytes, sprt_span)?;
        let mut sprites = Vec::with_capacity(sprt_ptrs.len());
        for (idx, ptr) in sprt_ptrs.into_iter().enumerate() {
            if ptr + 60 > sprt_span.end {
                bail!("SPRT[{idx}] at 0x{ptr:08X} out of bounds");
            }
            let width = read_u32_at(bytes, ptr + 4)?;
            let height = read_u32_at(bytes, ptr + 8)?;
            let margin_left = read_i32_at(bytes, ptr + 12)?;
            let margin_right = read_i32_at(bytes, ptr + 16)?;
            let margin_bottom = read_i32_at(bytes, ptr + 20)?;
            let margin_top = read_i32_at(bytes, ptr + 24)?;
            let transparent = read_u32_at(bytes, ptr + 28)? != 0;
            let smooth = read_u32_at(bytes, ptr + 32)? != 0;
            let preload = read_u32_at(bytes, ptr + 36)? != 0;
            let bbox_mode = read_i32_at(bytes, ptr + 40)?;
            let origin_x = read_i32_at(bytes, ptr + 48)?;
            let origin_y = read_i32_at(bytes, ptr + 52)?;

            let frame_cnt = read_u32_at(bytes, ptr + 56)? as usize;
            let frames_pos = ptr + 60;
            let masks_pos = frames_pos + frame_cnt * 4;
            if masks_pos + 4 > sprt_span.end {
                bail!("SPRT[{idx}] frames out of bounds (count={frame_cnt})");
            }
            let mut tpag_indices = Vec::with_capacity(frame_cnt);
            for fi in 0..frame_cnt {
                let tp_ptr = read_u32_at(bytes, frames_pos + fi * 4)?;
                if tp_ptr == 0 {
                    tpag_indices.push(None);
                } else {
                    let tp_idx = *tpag_ptr_to_idx.get(&tp_ptr).with_context(|| {
                        format!("SPRT[{idx}] frame[{fi}] references unknown TPAG 0x{tp_ptr:08X}")
                    })?;
                    tpag_indices.push(Some(tp_idx));
                }
            }

            let mask_cnt = read_u32_at(bytes, masks_pos)? as usize;
            let row_bytes = (width as usize).div_ceil(8);
            let mask_byte_len = row_bytes * (height as usize);
            let mut collision_masks = Vec::with_capacity(mask_cnt);
            let mut mp = masks_pos + 4;
            for _ in 0..mask_cnt {
                if mp + mask_byte_len > sprt_span.end {
                    bail!("SPRT[{idx}] collision mask out of bounds");
                }
                collision_masks.push(MaskEntry {
                    data: bytes[mp..mp + mask_byte_len].to_vec(),
                    width,
                    height,
                });
                mp += mask_byte_len;
            }

            sprites.push(LocSprite {
                width,
                height,
                margin_left,
                margin_right,
                margin_bottom,
                margin_top,
                transparent,
                smooth,
                preload,
                bbox_mode,
                origin_x,
                origin_y,
                tpag_indices,
                collision_masks,
            });
        }

        // 7. BGND
        let bgnd_span = chunks.get(b"BGND").context("Missing BGND chunk")?;
        let bgnd_ptrs = read_pointer_table(bytes, bgnd_span)?;
        let mut backgrounds = Vec::with_capacity(bgnd_ptrs.len());
        for (idx, ptr) in bgnd_ptrs.into_iter().enumerate() {
            if ptr + 20 > bgnd_span.end {
                bail!("BGND[{idx}] at 0x{ptr:08X} out of bounds");
            }
            let transparent = read_u32_at(bytes, ptr + 4)? != 0;
            let smooth = read_u32_at(bytes, ptr + 8)? != 0;
            let preload = read_u32_at(bytes, ptr + 12)? != 0;
            let tp_ptr = read_u32_at(bytes, ptr + 16)?;
            let tpag_idx = if tp_ptr == 0 {
                None
            } else {
                Some(*tpag_ptr_to_idx.get(&tp_ptr).with_context(|| {
                    format!("BGND[{idx}] references unknown TPAG 0x{tp_ptr:08X}")
                })?)
            };
            backgrounds.push(LocBackground {
                transparent,
                smooth,
                preload,
                tpag_idx,
            });
        }

        // 8. ROOM (captions only)
        let room_span = chunks.get(b"ROOM").context("Missing ROOM chunk")?;
        let room_ptrs = read_pointer_table(bytes, room_span)?;
        let mut rooms = Vec::with_capacity(room_ptrs.len());
        for (idx, ptr) in room_ptrs.into_iter().enumerate() {
            if ptr + 8 > room_span.end {
                bail!("ROOM[{idx}] at 0x{ptr:08X} out of bounds");
            }
            let caption = read_gm_string_opt(bytes, read_u32_at(bytes, ptr + 4)?)?;
            rooms.push(LocRoom { caption });
        }

        // 9. CODE (instruction count + Push(String) operands per root script)
        let code_span = chunks.get(b"CODE").context("Missing CODE chunk")?;
        let code_ptrs = read_pointer_table(bytes, code_span)?;
        let mut seen_bc_starts: HashSet<usize> = HashSet::with_capacity(code_ptrs.len());
        let mut codes = Vec::with_capacity(code_ptrs.len());
        for (idx, ptr) in code_ptrs.into_iter().enumerate() {
            if ptr + 20 > code_span.end {
                bail!("CODE[{idx}] at 0x{ptr:08X} out of bounds");
            }
            let name = read_gm_string(bytes, read_u32_at(bytes, ptr)?)?;
            let length = read_u32_at(bytes, ptr + 4)? as usize;
            let bc_rel = read_i32_at(bytes, ptr + 12)?;
            let rel_anchor = ptr + 12;
            let bc_abs_i64 = i64::from(rel_anchor as u32) + i64::from(bc_rel);
            if bc_abs_i64 < code_span.start as i64 || bc_abs_i64 + length as i64 > code_span.end as i64 {
                bail!("CODE[{idx}] ({name}) bytecode range out of chunk bounds");
            }
            let bc_abs = bc_abs_i64 as usize;

            if length > 0 && !seen_bc_starts.insert(bc_abs) {
                continue;
            }

            let mut instr_count = 0usize;
            let mut push_strings = Vec::new();
            let mut pc = bc_abs;
            let bc_end = bc_abs + length;
            while pc + 4 <= bc_end {
                let word = read_u32_at(bytes, pc)?;
                let op = ((word >> 24) & 0xFF) as u8;
                let t1 = ((word >> 16) & 0x0F) as u8;
                let lo16 = (word & 0xFFFF) as i16;
                pc += 4;
                match op {
                    0xC0 => match t1 {
                        0 | 3 => pc += 8,
                        15 => {}
                        6 => {
                            let str_id = read_u32_at(bytes, pc)? as usize;
                            let s = strings.get(str_id).with_context(|| {
                                format!("CODE[{idx}] ({name}) string ID {str_id} out of range")
                            })?;
                            push_strings.push((instr_count, s.clone()));
                            pc += 4;
                        }
                        _ => pc += 4,
                    },
                    0xC1..=0xC3 | 0xD9 => pc += 4,
                    0x45 => {
                        if t1 != 15 {
                            pc += 4;
                        }
                    }
                    0xFF => {
                        if lo16 == -11 {
                            pc += 4;
                        }
                    }
                    _ => {}
                }
                instr_count += 1;
            }
            codes.push(LocCode {
                name,
                instr_count,
                push_strings,
            });
        }

        Ok(Self {
            wad_version,
            display_name,
            txtr,
            tpags,
            fonts,
            sprites,
            backgrounds,
            rooms,
            codes,
        })
    }
}

pub fn validate_localization_file(path: &Path) -> Result<()> {
    if !path.is_file() {
        bail!("Localization file not found: {}", path.display());
    }
    let bytes = std::fs::read(path)
        .with_context(|| format!("Failed to read localization file {}", path.display()))?;
    let chunks = parse_iff_chunks(&bytes)?;
    let gen8 = chunks.get(b"GEN8").context("Missing GEN8 chunk")?;
    if gen8.start + 48 > gen8.end {
        bail!("Truncated GEN8 chunk in {}", path.display());
    }
    let wad_version = read_u8_at(&bytes, gen8.start + 1)?;
    let major_version = read_u32_at(&bytes, gen8.start + 44)?;
    if wad_version < 15 || major_version >= 2 {
        bail!(
            "Unsupported localization build in {} (WAD {wad_version}, GM major {major_version}); expected Undertale v1.08",
            path.display()
        );
    }
    Ok(())
}

fn parse_strict(bytes: &[u8]) -> Result<GMData> {
    ParsingOptions::new()
        .parse_bytes(bytes)
        .map_err(|e| anyhow::anyhow!("{e:#}"))
}

fn decode_png_image(png: &[u8], idx: usize) -> Result<GMImage> {
    let dyn_img = image::load_from_memory_with_format(png, ImageFormat::Png)
        .with_context(|| format!("Failed decoding localization texture page #{idx} PNG"))?;
    Ok(GMImage::from_dynamic_image(dyn_img))
}

fn remap_tpag_item(item: &LocTexturePageItem, tex_map: &[usize]) -> Result<GMTexturePageItem> {
    let mapped_tex = *tex_map.get(item.texture_page_id).with_context(|| {
        format!(
            "Localization TPAG references out-of-range texture page {}",
            item.texture_page_id
        )
    })?;
    Ok(GMTexturePageItem {
        source_x: item.source_x,
        source_y: item.source_y,
        source_width: item.source_width,
        source_height: item.source_height,
        target_x: item.target_x,
        target_y: item.target_y,
        target_width: item.target_width,
        target_height: item.target_height,
        bounding_width: item.bounding_width,
        bounding_height: item.bounding_height,
        texture_page: GMRef::from(mapped_tex),
    })
}

fn is_identifier_like(s: &str) -> bool {
    !s.is_empty()
        && !s.contains(' ')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn extract_code_strings(instrs: &[Instruction]) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    for (idx, instr) in instrs.iter().enumerate() {
        if let Instruction::Push {
            value: PushValue::String(s),
        } = instr
        {
            out.push((idx, s.as_str()));
        }
    }
    out
}

fn build_textdata_map<'a>(pairs: &'a [(usize, String)]) -> HashMap<&'a str, &'a str> {
    // Compiled GML pushes ds_map_add(map, key, val) arguments in reverse: val, key, map.
    let mut map = HashMap::new();
    let mut i = 0usize;
    while i + 1 < pairs.len() {
        let (_, ref val) = pairs[i];
        let (_, ref key) = pairs[i + 1];
        map.insert(key.as_str(), val.as_str());
        i += 2;
    }
    map
}

pub fn merge_localization(
    vanilla_bytes: &[u8],
    qol_bytes: &[u8],
    loc_bytes: &[u8],
    log: &mut dyn FnMut(&str),
) -> Result<Vec<u8>> {
    if loc_bytes == vanilla_bytes {
        bail!("Selected localization file is identical to vanilla data.win.");
    }

    log("Parsing vanilla, QoL, and localization data.win...");
    let vanilla = parse_strict(vanilla_bytes).context("Parsing vanilla data.win")?;
    let mut qol = parse_strict(qol_bytes).context("Parsing patched QoL data.win")?;
    let van_pngs = extract_raw_txtr_pngs(vanilla_bytes)?;
    let loc = LocData::parse(loc_bytes).context("Parsing localization data.win")?;

    if loc.wad_version != vanilla.general_info.wad_version {
        bail!(
            "Incompatible localization WAD version {} (expected {})",
            loc.wad_version,
            vanilla.general_info.wad_version
        );
    }
    if loc.sprites.len() < vanilla.sprites.len()
        || loc.fonts.len() < vanilla.fonts.len()
        || loc.backgrounds.len() < vanilla.backgrounds.len()
    {
        bail!(
            "Localization asset counts do not match Undertale v1.08 (sprites {}, fonts {}, backgrounds {}).",
            loc.sprites.len(),
            loc.fonts.len(),
            loc.backgrounds.len()
        );
    }

    // 1. Merge TXTR pages
    let van_tx_len = vanilla.texture_pages.len();
    let mut tex_map = vec![0usize; loc.txtr.len()];
    let mut replaced_pages = 0usize;
    let mut added_pages = 0usize;

    for (i, page) in loc.txtr.iter().enumerate() {
        if i < van_tx_len && i < qol.texture_pages.len() {
            tex_map[i] = i;
            if van_pngs.get(i).is_none_or(|vp| vp != &page.png) {
                let img = decode_png_image(&page.png, i)?;
                qol.texture_pages.texture_pages[i].image = Some(img);
                qol.texture_pages.texture_pages[i].scaled = page.scaled;
                replaced_pages += 1;
            }
        } else {
            let new_idx = qol.texture_pages.len();
            let img = decode_png_image(&page.png, i)?;
            qol.texture_pages.texture_pages.push(GMTexturePage {
                scaled: page.scaled,
                generated_mips: None,
                texture_block_size: None,
                data_2022_9: None,
                image: Some(img),
            });
            tex_map[i] = new_idx;
            added_pages += 1;
        }
    }

    // 2. Merge TPAG items
    let van_tp_len = vanilla.texture_page_items.len();
    let mut tpag_map = vec![0usize; loc.tpags.len()];
    for (i, item) in loc.tpags.iter().enumerate() {
        let remapped = remap_tpag_item(item, &tex_map)?;
        if i < van_tp_len && i < qol.texture_page_items.len() {
            qol.texture_page_items.texture_page_items[i] = remapped;
            tpag_map[i] = i;
        } else {
            let new_idx = qol.texture_page_items.len();
            qol.texture_page_items.texture_page_items.push(remapped);
            tpag_map[i] = new_idx;
        }
    }

    // 3. Merge FONTs (preserves accented/localized glyph atlases)
    let mut updated_fonts = 0usize;
    for (i, lf) in loc.fonts.iter().enumerate().take(vanilla.fonts.len()) {
        let qf = &mut qol.fonts.fonts[i];
        let mapped_tpag = *tpag_map
            .get(lf.tpag_idx)
            .with_context(|| format!("FONT[{i}] TPAG index {} out of range", lf.tpag_idx))?;
        let em_size = if lf.em_size_raw & (1 << 31) != 0 {
            FontSize::Float(-f32::from_bits(lf.em_size_raw))
        } else {
            FontSize::Int(lf.em_size_raw)
        };
        if qf.glyphs != lf.glyphs
            || usize::from(qf.texture) != mapped_tpag
            || qf.range_end != lf.range_end
        {
            updated_fonts += 1;
        }
        qf.display_name = lf.display_name.clone();
        qf.em_size = em_size;
        qf.bold = lf.bold;
        qf.italic = lf.italic;
        qf.range_start = lf.range_start;
        qf.charset = lf.charset;
        qf.anti_alias = lf.anti_alias;
        qf.range_end = lf.range_end;
        qf.texture = GMRef::from(mapped_tpag);
        qf.scale_x = lf.scale_x;
        qf.scale_y = lf.scale_y;
        qf.glyphs = lf.glyphs.clone();
    }

    // 4. Merge SPRTs and BGNDs
    let mut updated_sprites = 0usize;
    for i in 0..vanilla.sprites.len() {
        let ls = &loc.sprites[i];
        let qs = &mut qol.sprites.sprites[i];
        let mut new_textures = Vec::with_capacity(ls.tpag_indices.len());
        for &opt_tp in &ls.tpag_indices {
            match opt_tp {
                None => new_textures.push(None),
                Some(tp_idx) => {
                    let mapped = *tpag_map.get(tp_idx).with_context(|| {
                        format!("SPRT[{i}] TPAG index {tp_idx} out of range")
                    })?;
                    new_textures.push(Some(GMRef::from(mapped)));
                }
            }
        }
        if qs.textures != new_textures
            || qs.width != ls.width
            || qs.height != ls.height
            || qs.origin_x != ls.origin_x
            || qs.origin_y != ls.origin_y
        {
            updated_sprites += 1;
        }
        qs.width = ls.width;
        qs.height = ls.height;
        qs.margin_left = ls.margin_left;
        qs.margin_right = ls.margin_right;
        qs.margin_bottom = ls.margin_bottom;
        qs.margin_top = ls.margin_top;
        qs.transparent = ls.transparent;
        qs.smooth = ls.smooth;
        qs.preload = ls.preload;
        qs.bbox_mode = ls.bbox_mode;
        qs.origin_x = ls.origin_x;
        qs.origin_y = ls.origin_y;
        qs.textures = new_textures;
        qs.collision_masks = ls.collision_masks.clone();
    }

    let mut updated_bgs = 0usize;
    for i in 0..vanilla.backgrounds.len() {
        let lb = &loc.backgrounds[i];
        let qb = &mut qol.backgrounds.backgrounds[i];
        let mapped_tex = lb
            .tpag_idx
            .map(|tp_idx| {
                tpag_map
                    .get(tp_idx)
                    .copied()
                    .map(GMRef::from)
                    .with_context(|| format!("BGND[{i}] TPAG index {tp_idx} out of range"))
            })
            .transpose()?;
        if qb.texture != mapped_tex {
            updated_bgs += 1;
        }
        qb.transparent = lb.transparent;
        qb.smooth = lb.smooth;
        qb.preload = lb.preload;
        qb.texture = mapped_tex;
    }

    // 5. Merge localized strings in CODE entries
    let van_codes_by_name: HashMap<&str, usize> = vanilla
        .codes
        .iter()
        .enumerate()
        .filter(|(_, c)| c.is_root())
        .map(|(i, c)| (c.name.as_str(), i))
        .collect();
    let loc_codes_by_name: HashMap<&str, usize> = loc
        .codes
        .iter()
        .enumerate()
        .map(|(i, c)| (c.name.as_str(), i))
        .collect();

    let mut translated_strings = 0usize;
    let mut translated_scripts = 0usize;

    for q_code in &mut qol.codes.codes {
        if !q_code.is_root() {
            continue;
        }
        if matches!(
            q_code.name.as_str(),
            "gml_Script_trophy_init"
                | "gml_Script_trophy_unlock"
                | "gml_Script_trophy_get_state"
                | "gml_Script_trophy_handle_load_state"
        ) {
            continue;
        }

        let Some(&v_idx) = van_codes_by_name.get(q_code.name.as_str()) else {
            continue;
        };
        let Some(&l_idx) = loc_codes_by_name.get(q_code.name.as_str()) else {
            continue;
        };
        let v_code = &vanilla.codes.codes[v_idx];
        let l_code = &loc.codes[l_idx];
        let mut script_changed = false;

        if q_code.instructions == v_code.instructions {
            if l_code.instr_count == q_code.instructions.len() {
                for (instr_idx, loc_str) in &l_code.push_strings {
                    if let Some(Instruction::Push {
                        value: PushValue::String(ref mut q_str),
                    }) = q_code.instructions.get_mut(*instr_idx)
                    {
                        if q_str != loc_str {
                            *q_str = loc_str.clone();
                            translated_strings += 1;
                            script_changed = true;
                        }
                    }
                }
            } else if q_code.name == "gml_Script_textdata_en"
                || q_code.name == "gml_Script_textdata_ja"
            {
                let kv = build_textdata_map(&l_code.push_strings);
                let mut i = 0usize;
                while i + 1 < q_code.instructions.len() {
                    let key_opt = match &q_code.instructions[i + 1] {
                        Instruction::Push {
                            value: PushValue::String(k),
                        } => Some(k.clone()),
                        _ => None,
                    };
                    if let Some(key) = key_opt {
                        if let Some(&loc_val) = kv.get(key.as_str()) {
                            if let Instruction::Push {
                                value: PushValue::String(ref mut val_str),
                            } = q_code.instructions[i]
                            {
                                if val_str != loc_val {
                                    *val_str = loc_val.to_string();
                                    translated_strings += 1;
                                    script_changed = true;
                                }
                            }
                        }
                    }
                    i += 1;
                }
            }
        } else if l_code.instr_count == v_code.instructions.len() {
            // QoL modified this script/event; map unambiguous non-identifier literals
            let mut v_str_by_idx: HashMap<usize, &str> = HashMap::new();
            for (idx, s) in extract_code_strings(&v_code.instructions) {
                v_str_by_idx.insert(idx, s);
            }
            let mut local_map: HashMap<&str, Option<&str>> = HashMap::new();
            for (idx, l_str) in &l_code.push_strings {
                if let Some(&v_str) = v_str_by_idx.get(idx) {
                    if v_str != l_str && !is_identifier_like(v_str) {
                        local_map
                            .entry(v_str)
                            .and_modify(|slot| {
                                if *slot != Some(l_str.as_str()) {
                                    *slot = None;
                                }
                            })
                            .or_insert(Some(l_str.as_str()));
                    }
                }
            }
            for instr in &mut q_code.instructions {
                if let Instruction::Push {
                    value: PushValue::String(ref mut q_str),
                } = instr
                {
                    if let Some(Some(loc_str)) = local_map.get(q_str.as_str()) {
                        if q_str != loc_str {
                            *q_str = (*loc_str).to_string();
                            translated_strings += 1;
                            script_changed = true;
                        }
                    }
                }
            }
        }

        if script_changed {
            translated_scripts += 1;
        }
    }

    // 6. Merge captions (display_name and room captions)
    if loc.display_name != vanilla.general_info.display_name {
        qol.general_info.display_name = loc.display_name.clone();
    }
    for i in 0..vanilla.rooms.len().min(loc.rooms.len()) {
        if loc.rooms[i].caption != vanilla.rooms.rooms[i].caption {
            qol.rooms.rooms[i].caption = loc.rooms[i].caption.clone();
        }
    }

    log(&format!(
        "Merged localization: {translated_strings} strings across {translated_scripts} scripts, {updated_fonts} fonts, {updated_sprites} sprites, {updated_bgs} backgrounds, {replaced_pages} replaced + {added_pages} extra texture pages."
    ));
    log("Serializing merged data.win...");
    libgm::wad::build_bytes(&qol).map_err(|e| anyhow::anyhow!("Failed building merged data.win: {e:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn validate_rejects_non_form_and_missing_files() {
        let tmp = TempDir::new().unwrap();
        let missing = tmp.path().join("nope.win");
        assert!(validate_localization_file(&missing).is_err());

        let bad = tmp.path().join("bad.win");
        std::fs::write(&bad, b"NOT_A_DATA_WIN").unwrap();
        assert!(validate_localization_file(&bad).is_err());
    }

    #[test]
    fn parses_real_ptbr_localization_if_present() {
        let ptbr = Path::new("/home/afton/.dev/undertale/ut-ptbr/data.win");
        if ptbr.is_file() {
            validate_localization_file(ptbr).unwrap();
            let bytes = std::fs::read(ptbr).unwrap();
            let loc = LocData::parse(&bytes).expect("LocData::parse on ut-ptbr");
            assert_eq!(loc.wad_version, 16);
            assert_eq!(loc.sprites.len(), 2583);
            assert_eq!(loc.fonts.len(), 20);
            assert_eq!(loc.backgrounds.len(), 249);
            assert_eq!(loc.txtr.len(), 37);
            assert_eq!(loc.tpags.len(), 6592);
            assert_eq!(loc.fonts[0].glyphs.len(), 151);
        }
    }
}
