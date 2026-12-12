use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;

use anyhow::{bail, Context, Result};

const CHUNK_ORDER: [&[u8; 4]; 24] = [
    b"GEN8", b"OPTN", b"LANG", b"EXTN", b"SOND", b"AGRP", b"SPRT", b"BGND", b"PATH", b"SCPT",
    b"GLOB", b"SHDR", b"FONT", b"TMLN", b"OBJT", b"ROOM", b"DAFL", b"TPAG", b"CODE", b"VARI",
    b"FUNC", b"STRG", b"TXTR", b"AUDO",
];

#[derive(Debug, Clone, Copy)]
struct ChunkSpan {
    start: usize,
    end: usize,
}

impl ChunkSpan {
    fn len(self) -> usize {
        self.end - self.start
    }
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

fn write_u32_at(buf: &mut [u8], pos: usize, val: u32) -> Result<()> {
    let dst = buf
        .get_mut(pos..pos + 4)
        .with_context(|| format!("Write out of bounds at 0x{pos:08X}"))?;
    dst.copy_from_slice(&val.to_le_bytes());
    Ok(())
}

fn write_i32_at(buf: &mut [u8], pos: usize, val: i32) -> Result<()> {
    let dst = buf
        .get_mut(pos..pos + 4)
        .with_context(|| format!("Write out of bounds at 0x{pos:08X}"))?;
    dst.copy_from_slice(&val.to_le_bytes());
    Ok(())
}

fn pad_zero_to(buf: &mut Vec<u8>, align: usize) {
    let rem = buf.len() % align;
    if rem != 0 {
        buf.resize(buf.len() + (align - rem), 0);
    }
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

fn read_pointer_table(bytes: &[u8], span: ChunkSpan) -> Result<Vec<usize>> {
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
struct RawTexturePage {
    scaled: u32,
    png: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RawTpagItem {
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

#[derive(Debug, Clone, PartialEq, Eq)]
struct RawGlyph {
    ch_raw: u16,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
    shift: i16,
    offset: i16,
    kernings: Vec<(u16, i16)>,
}

#[derive(Debug, Clone)]
struct RawFont {
    name_str_id: usize,
    display_name: Option<String>,
    em_size_raw: u32,
    bold: u32,
    italic: u32,
    range_start: u16,
    charset: u8,
    anti_alias: u8,
    range_end: u32,
    tpag_idx: usize,
    scale_x: f32,
    scale_y: f32,
    glyphs: Vec<RawGlyph>,
}

#[derive(Debug, Clone)]
struct RawSprite {
    name_str_id: usize,
    width: u32,
    height: u32,
    margin_left: i32,
    margin_right: i32,
    margin_bottom: i32,
    margin_top: i32,
    transparent: u32,
    smooth: u32,
    preload: u32,
    bbox_mode: i32,
    sep_masks: u32,
    origin_x: i32,
    origin_y: i32,
    tpag_indices: Vec<Option<usize>>,
    mask_bytes: Vec<Vec<u8>>,
}

#[derive(Debug, Clone)]
struct RawBackground {
    name_str_id: usize,
    transparent: u32,
    smooth: u32,
    preload: u32,
    tpag_idx: Option<usize>,
}

#[derive(Debug, Clone)]
struct PushStringSite {
    instr_idx: usize,
    /// Byte offset of the 4-byte `u32` string ID operand relative to the start of `CODE` chunk data.
    rel_operand_offset: usize,
    str_id: usize,
    text: String,
}

#[derive(Debug, Clone)]
struct RawCodeEntry {
    name: String,
    instr_count: usize,
    opcodes: Vec<u16>,
    push_strings: Vec<PushStringSite>,
}

#[derive(Debug)]
struct GmsData {
    wad_version: u8,
    chunks: HashMap<[u8; 4], ChunkSpan>,
    strings: Vec<String>,
    str_ptr_to_id: HashMap<u32, usize>,
    display_name: String,
    txtr: Vec<RawTexturePage>,
    tpags: Vec<RawTpagItem>,
    in_chunk_tpag_count: usize,
    winpack_tpag_count: usize,
    fonts: Vec<RawFont>,
    font_tail: Vec<u8>,
    sprites: Vec<RawSprite>,
    backgrounds: Vec<RawBackground>,
    room_captions: Vec<Option<String>>,
    codes: Vec<RawCodeEntry>,
}

impl GmsData {
    fn resolve_str_id(str_ptr_to_id: &HashMap<u32, usize>, ptr: u32) -> Result<usize> {
        str_ptr_to_id
            .get(&ptr)
            .copied()
            .with_context(|| format!("Unknown GM string pointer 0x{ptr:08X}"))
    }

    fn resolve_str_text_opt(
        bytes: &[u8],
        strings: &[String],
        str_ptr_to_id: &HashMap<u32, usize>,
        ptr: u32,
    ) -> Result<Option<String>> {
        if ptr == 0 {
            return Ok(None);
        }
        if let Some(&id) = str_ptr_to_id.get(&ptr) {
            return Ok(Some(strings[id].clone()));
        }
        let start = ptr as usize;
        if start < bytes.len() {
            let max_end = bytes.len().min(start.saturating_add(65_536));
            if let Some(rel_nul) = bytes[start..max_end].iter().position(|&b| b == 0) {
                return Ok(Some(
                    String::from_utf8_lossy(&bytes[start..start + rel_nul]).into_owned(),
                ));
            }
        }
        bail!("Unknown GM string pointer 0x{ptr:08X}")
    }

    fn resolve_or_parse_tpag(
        bytes: &[u8],
        tp_ptr: u32,
        txtr_len: usize,
        tpags: &mut Vec<RawTpagItem>,
        tpag_ptr_to_idx: &mut HashMap<u32, usize>,
        winpack_tpag_count: &mut usize,
    ) -> Result<usize> {
        if tp_ptr == 0 {
            bail!("Unexpected null TPAG pointer");
        }
        if let Some(&idx) = tpag_ptr_to_idx.get(&tp_ptr) {
            return Ok(idx);
        }
        // WinPack / TranslaTale places extra TPAG entries outside the TPAG chunk with
        // texturePageId offset by +1.
        let pos = tp_ptr as usize;
        if !pos.checked_add(22).is_some_and(|end| end <= bytes.len()) {
            bail!("Out-of-chunk WinPack TPAG pointer 0x{tp_ptr:08X} out of file bounds");
        }
        let raw_page_id = read_i16_at(bytes, pos + 20)?;
        let adjusted = i32::from(raw_page_id) - 1;
        if adjusted < 0 || (adjusted as usize) >= txtr_len {
            bail!(
                "WinPack TPAG at 0x{tp_ptr:08X} texture page ID {raw_page_id} (adjusted {adjusted}) out of range (txtr_len={txtr_len})"
            );
        }
        let item = RawTpagItem {
            source_x: read_u16_at(bytes, pos)?,
            source_y: read_u16_at(bytes, pos + 2)?,
            source_width: read_u16_at(bytes, pos + 4)?,
            source_height: read_u16_at(bytes, pos + 6)?,
            target_x: read_u16_at(bytes, pos + 8)?,
            target_y: read_u16_at(bytes, pos + 10)?,
            target_width: read_u16_at(bytes, pos + 12)?,
            target_height: read_u16_at(bytes, pos + 14)?,
            bounding_width: read_u16_at(bytes, pos + 16)?,
            bounding_height: read_u16_at(bytes, pos + 18)?,
            texture_page_id: adjusted as usize,
        };
        let new_idx = tpags.len();
        tpags.push(item);
        tpag_ptr_to_idx.insert(tp_ptr, new_idx);
        *winpack_tpag_count += 1;
        Ok(new_idx)
    }

    fn parse(bytes: &[u8]) -> Result<Self> {
        let chunks = parse_iff_chunks(bytes)?;

        // 1. GEN8
        let gen8 = *chunks.get(b"GEN8").context("Missing GEN8 chunk")?;
        if gen8.start + 104 > gen8.end {
            bail!("Truncated GEN8 chunk");
        }
        let wad_version = read_u8_at(bytes, gen8.start + 1)?;
        if wad_version < 15 {
            bail!(
                "Unsupported WAD version {wad_version}; expected Undertale v1.08 (WAD 16)"
            );
        }
        let major_version = read_u32_at(bytes, gen8.start + 44)?;
        if major_version >= 2 {
            bail!("Expected GameMaker Studio 1.x Undertale v1.08 data.win, got GMS version {major_version}");
        }

        // 2. STRG (direct pointer lookup ignores inter-string dead-byte gaps and cross-chunk WinPack strings)
        let strg = *chunks.get(b"STRG").context("Missing STRG chunk")?;
        let str_ptrs = read_pointer_table(bytes, strg)?;
        let mut strings = Vec::with_capacity(str_ptrs.len());
        let mut str_ptr_to_id = HashMap::with_capacity(str_ptrs.len());
        for (id, ptr) in str_ptrs.into_iter().enumerate() {
            if ptr == 0 {
                strings.push(String::new());
                continue;
            }
            if ptr + 4 > bytes.len() {
                bail!("STRG entry pointer 0x{ptr:08X} out of file bounds");
            }
            let len = read_u32_at(bytes, ptr)? as usize;
            let text_start = ptr + 4;
            let text_end = text_start
                .checked_add(len)
                .filter(|&end| end <= bytes.len())
                .with_context(|| format!("STRG string at 0x{ptr:08X} overflows file bounds"))?;
            strings.push(String::from_utf8_lossy(&bytes[text_start..text_end]).into_owned());
            str_ptr_to_id.insert(text_start as u32, id);
        }

        let display_name = Self::resolve_str_text_opt(
            bytes,
            &strings,
            &str_ptr_to_id,
            read_u32_at(bytes, gen8.start + 100)?,
        )?
        .context("Missing GEN8 display_name string")?;

        // 3. TXTR
        let txtr_span = *chunks.get(b"TXTR").context("Missing TXTR chunk")?;
        let txtr_ptrs = read_pointer_table(bytes, txtr_span)?;
        let mut txtr = Vec::with_capacity(txtr_ptrs.len());
        for ptr in txtr_ptrs {
            if ptr + 8 > bytes.len() {
                bail!("TXTR entry at 0x{ptr:08X} out of file bounds");
            }
            let scaled = read_u32_at(bytes, ptr)?;
            let blob_ptr = read_u32_at(bytes, ptr + 4)? as usize;
            if blob_ptr == 0 {
                bail!("External texture page encountered in data.win (not supported)");
            }
            let png = slice_png_at(bytes, blob_ptr, bytes.len())?;
            txtr.push(RawTexturePage { scaled, png });
        }

        // 4. TPAG
        let tpag_span = *chunks.get(b"TPAG").context("Missing TPAG chunk")?;
        let tpag_ptrs = read_pointer_table(bytes, tpag_span)?;
        let mut tpag_ptr_to_idx = HashMap::with_capacity(tpag_ptrs.len());
        let mut tpags = Vec::with_capacity(tpag_ptrs.len());
        for (idx, ptr) in tpag_ptrs.into_iter().enumerate() {
            if ptr + 22 > bytes.len() {
                bail!("TPAG item {idx} at 0x{ptr:08X} out of bounds");
            }
            tpag_ptr_to_idx.insert(ptr as u32, idx);
            tpags.push(RawTpagItem {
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
        let in_chunk_tpag_count = tpags.len();
        let mut winpack_tpag_count = 0usize;

        // 5. FONT
        let font_span = *chunks.get(b"FONT").context("Missing FONT chunk")?;
        let font_ptrs = read_pointer_table(bytes, font_span)?;
        let mut fonts = Vec::with_capacity(font_ptrs.len());
        let mut max_glyph_end = (font_span.start + 4 + font_ptrs.len() * 4).min(font_span.end);
        for (idx, ptr) in font_ptrs.into_iter().enumerate() {
            if ptr + 44 > bytes.len() {
                bail!("FONT[{idx}] at 0x{ptr:08X} out of bounds");
            }
            let name_str_id =
                Self::resolve_str_id(&str_ptr_to_id, read_u32_at(bytes, ptr)?)?;
            let display_name = Self::resolve_str_text_opt(
                bytes,
                &strings,
                &str_ptr_to_id,
                read_u32_at(bytes, ptr + 4)?,
            )?;
            let em_size_raw = read_u32_at(bytes, ptr + 8)?;
            let bold = read_u32_at(bytes, ptr + 12)?;
            let italic = read_u32_at(bytes, ptr + 16)?;
            let range_start = read_u16_at(bytes, ptr + 20)?;
            let charset = read_u8_at(bytes, ptr + 22)?;
            let anti_alias = read_u8_at(bytes, ptr + 23)?;
            let range_end = read_u32_at(bytes, ptr + 24)?;
            let tpag_ptr = read_u32_at(bytes, ptr + 28)?;
            let tpag_idx = Self::resolve_or_parse_tpag(
                bytes,
                tpag_ptr,
                txtr.len(),
                &mut tpags,
                &mut tpag_ptr_to_idx,
                &mut winpack_tpag_count,
            )
            .with_context(|| format!("FONT[{idx}] TPAG pointer 0x{tpag_ptr:08X}"))?;
            let scale_x = read_f32_at(bytes, ptr + 32)?;
            let scale_y = read_f32_at(bytes, ptr + 36)?;
            let mut cursor = ptr + 40;
            if wad_version >= 17 {
                cursor += 4;
            }
            let g_cnt = read_u32_at(bytes, cursor)? as usize;
            cursor += 4;
            let glyph_list_end = cursor + g_cnt * 4;
            if glyph_list_end > bytes.len() {
                bail!("FONT[{idx}] glyph pointer table out of bounds");
            }
            if glyph_list_end >= font_span.start && glyph_list_end <= font_span.end {
                max_glyph_end = max_glyph_end.max(glyph_list_end);
            }
            let mut glyphs = Vec::with_capacity(g_cnt);
            for gi in 0..g_cnt {
                let g_ptr = read_u32_at(bytes, cursor + gi * 4)? as usize;
                if g_ptr + 16 > bytes.len() {
                    bail!("FONT[{idx}] glyph[{gi}] out of bounds");
                }
                let ch_raw = read_u16_at(bytes, g_ptr)?;
                let x = read_u16_at(bytes, g_ptr + 2)?;
                let y = read_u16_at(bytes, g_ptr + 4)?;
                let width = read_u16_at(bytes, g_ptr + 6)?;
                let height = read_u16_at(bytes, g_ptr + 8)?;
                let shift = read_i16_at(bytes, g_ptr + 10)?;
                let offset = read_i16_at(bytes, g_ptr + 12)?;
                let k_cnt = read_u16_at(bytes, g_ptr + 14)? as usize;
                let g_end = g_ptr + 16 + k_cnt * 4;
                if g_end > bytes.len() {
                    bail!("FONT[{idx}] glyph[{gi}] kernings out of bounds");
                }
                if g_end >= font_span.start && g_end <= font_span.end {
                    max_glyph_end = max_glyph_end.max(g_end);
                }
                let mut kernings = Vec::with_capacity(k_cnt);
                for ki in 0..k_cnt {
                    let kp = g_ptr + 16 + ki * 4;
                    kernings.push((read_u16_at(bytes, kp)?, read_i16_at(bytes, kp + 2)?));
                }
                glyphs.push(RawGlyph {
                    ch_raw,
                    x,
                    y,
                    width,
                    height,
                    shift,
                    offset,
                    kernings,
                });
            }

            fonts.push(RawFont {
                name_str_id,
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
        let font_tail = if max_glyph_end <= font_span.end {
            bytes[max_glyph_end..font_span.end].to_vec()
        } else {
            Vec::new()
        };

        // 6. SPRT
        let sprt_span = *chunks.get(b"SPRT").context("Missing SPRT chunk")?;
        let sprt_ptrs = read_pointer_table(bytes, sprt_span)?;
        let mut sprites = Vec::with_capacity(sprt_ptrs.len());
        for (idx, ptr) in sprt_ptrs.into_iter().enumerate() {
            if ptr + 60 > bytes.len() {
                bail!("SPRT[{idx}] at 0x{ptr:08X} out of bounds");
            }
            let name_str_id =
                Self::resolve_str_id(&str_ptr_to_id, read_u32_at(bytes, ptr)?)?;
            let width = read_u32_at(bytes, ptr + 4)?;
            let height = read_u32_at(bytes, ptr + 8)?;
            let margin_left = read_i32_at(bytes, ptr + 12)?;
            let margin_right = read_i32_at(bytes, ptr + 16)?;
            let margin_bottom = read_i32_at(bytes, ptr + 20)?;
            let margin_top = read_i32_at(bytes, ptr + 24)?;
            let transparent = read_u32_at(bytes, ptr + 28)?;
            let smooth = read_u32_at(bytes, ptr + 32)?;
            let preload = read_u32_at(bytes, ptr + 36)?;
            let bbox_mode = read_i32_at(bytes, ptr + 40)?;
            let sep_masks = read_u32_at(bytes, ptr + 44)?;
            let origin_x = read_i32_at(bytes, ptr + 48)?;
            let origin_y = read_i32_at(bytes, ptr + 52)?;

            let frame_cnt = read_u32_at(bytes, ptr + 56)? as usize;
            let frames_pos = ptr + 60;
            let masks_pos = frames_pos + frame_cnt * 4;
            if masks_pos + 4 > bytes.len() {
                bail!("SPRT[{idx}] frames out of bounds (count={frame_cnt})");
            }
            let mut tpag_indices = Vec::with_capacity(frame_cnt);
            for fi in 0..frame_cnt {
                let tp_ptr = read_u32_at(bytes, frames_pos + fi * 4)?;
                if tp_ptr == 0 {
                    tpag_indices.push(None);
                } else {
                    let tp_idx = Self::resolve_or_parse_tpag(
                        bytes,
                        tp_ptr,
                        txtr.len(),
                        &mut tpags,
                        &mut tpag_ptr_to_idx,
                        &mut winpack_tpag_count,
                    )
                    .with_context(|| {
                        format!("SPRT[{idx}] frame[{fi}] TPAG pointer 0x{tp_ptr:08X}")
                    })?;
                    tpag_indices.push(Some(tp_idx));
                }
            }

            let mask_cnt = read_u32_at(bytes, masks_pos)? as usize;
            let row_bytes = (width as usize).div_ceil(8);
            let mask_byte_len = row_bytes * (height as usize);
            let mut mask_bytes = Vec::with_capacity(mask_cnt);
            let mut mp = masks_pos + 4;
            for _ in 0..mask_cnt {
                if mp + mask_byte_len > bytes.len() {
                    bail!("SPRT[{idx}] collision mask out of bounds");
                }
                mask_bytes.push(bytes[mp..mp + mask_byte_len].to_vec());
                mp += mask_byte_len;
            }

            sprites.push(RawSprite {
                name_str_id,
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
                sep_masks,
                origin_x,
                origin_y,
                tpag_indices,
                mask_bytes,
            });
        }

        // 7. BGND
        let bgnd_span = *chunks.get(b"BGND").context("Missing BGND chunk")?;
        let bgnd_ptrs = read_pointer_table(bytes, bgnd_span)?;
        let mut backgrounds = Vec::with_capacity(bgnd_ptrs.len());
        for (idx, ptr) in bgnd_ptrs.into_iter().enumerate() {
            if ptr + 20 > bytes.len() {
                bail!("BGND[{idx}] at 0x{ptr:08X} out of bounds");
            }
            let name_str_id =
                Self::resolve_str_id(&str_ptr_to_id, read_u32_at(bytes, ptr)?)?;
            let transparent = read_u32_at(bytes, ptr + 4)?;
            let smooth = read_u32_at(bytes, ptr + 8)?;
            let preload = read_u32_at(bytes, ptr + 12)?;
            let tp_ptr = read_u32_at(bytes, ptr + 16)?;
            let tpag_idx = if tp_ptr == 0 {
                None
            } else {
                Some(
                    Self::resolve_or_parse_tpag(
                        bytes,
                        tp_ptr,
                        txtr.len(),
                        &mut tpags,
                        &mut tpag_ptr_to_idx,
                        &mut winpack_tpag_count,
                    )
                    .with_context(|| format!("BGND[{idx}] TPAG pointer 0x{tp_ptr:08X}"))?,
                )
            };
            backgrounds.push(RawBackground {
                name_str_id,
                transparent,
                smooth,
                preload,
                tpag_idx,
            });
        }

        // 8. ROOM captions
        let room_span = *chunks.get(b"ROOM").context("Missing ROOM chunk")?;
        let room_ptrs = read_pointer_table(bytes, room_span)?;
        let mut room_captions = Vec::with_capacity(room_ptrs.len());
        for (idx, ptr) in room_ptrs.into_iter().enumerate() {
            if ptr + 8 > bytes.len() {
                bail!("ROOM[{idx}] at 0x{ptr:08X} out of bounds");
            }
            let cap = Self::resolve_str_text_opt(
                bytes,
                &strings,
                &str_ptr_to_id,
                read_u32_at(bytes, ptr + 4)?,
            )?;
            room_captions.push(cap);
        }

        // 9. CODE root entries + Push(String) operand positions
        let code_span = *chunks.get(b"CODE").context("Missing CODE chunk")?;
        let code_ptrs = read_pointer_table(bytes, code_span)?;
        let mut seen_bc_starts: HashSet<usize> = HashSet::with_capacity(code_ptrs.len());
        let mut codes = Vec::with_capacity(code_ptrs.len());
        for (idx, ptr) in code_ptrs.into_iter().enumerate() {
            if ptr + 20 > bytes.len() {
                bail!("CODE[{idx}] at 0x{ptr:08X} out of bounds");
            }
            let name = Self::resolve_str_text_opt(
                bytes,
                &strings,
                &str_ptr_to_id,
                read_u32_at(bytes, ptr)?,
            )?
            .with_context(|| format!("CODE[{idx}] missing name string"))?;
            let length = read_u32_at(bytes, ptr + 4)? as usize;
            let bc_rel = read_i32_at(bytes, ptr + 12)?;
            let bc_abs_i64 = i64::from((ptr + 12) as u32) + i64::from(bc_rel);
            if bc_abs_i64 < 0 || bc_abs_i64 + length as i64 > bytes.len() as i64 {
                bail!("CODE[{idx}] ({name}) bytecode range out of file bounds");
            }
            let bc_abs = bc_abs_i64 as usize;

            if length > 0 && !seen_bc_starts.insert(bc_abs) {
                continue;
            }

            let mut instr_count = 0usize;
            let mut opcodes = Vec::new();
            let mut push_strings = Vec::new();
            let mut pc = bc_abs;
            let bc_end = bc_abs + length;
            while pc + 4 <= bc_end {
                let word = read_u32_at(bytes, pc)?;
                let op = ((word >> 24) & 0xFF) as u8;
                let t1 = ((word >> 16) & 0x0F) as u8;
                let lo16 = (word & 0xFFFF) as i16;
                // Mask comparison / branch-target bits out of branch opcodes so shifted
                // branch targets still count as matching control flow.
                let sig = if (0xB6..=0xBB).contains(&op) {
                    u16::from(op) << 8
                } else {
                    (u16::from(op) << 8) | u16::from(t1)
                };
                opcodes.push(sig);

                pc += 4;
                match op {
                    0xC0 => match t1 {
                        0 | 3 => pc += 8,
                        15 => {}
                        6 => {
                            let str_id = read_u32_at(bytes, pc)? as usize;
                            let text = strings
                                .get(str_id)
                                .with_context(|| {
                                    format!("CODE[{idx}] ({name}) string ID {str_id} out of range")
                                })?
                                .clone();
                            push_strings.push(PushStringSite {
                                instr_idx: instr_count,
                                rel_operand_offset: pc.saturating_sub(code_span.start),
                                str_id,
                                text,
                            });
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
            if pc != bc_end {
                bail!(
                    "CODE[{idx}] ({name}) decoded bytecode ended at 0x{pc:08X} != expected 0x{bc_end:08X}"
                );
            }

            codes.push(RawCodeEntry {
                name,
                instr_count,
                opcodes,
                push_strings,
            });
        }

        Ok(Self {
            wad_version,
            chunks,
            strings,
            str_ptr_to_id,
            display_name,
            txtr,
            tpags,
            in_chunk_tpag_count,
            winpack_tpag_count,
            fonts,
            font_tail,
            sprites,
            backgrounds,
            room_captions,
            codes,
        })
    }
}

struct StringPool {
    strings: Vec<String>,
    str_to_id: HashMap<String, usize>,
    free_slots: VecDeque<usize>,
}

impl StringPool {
    #[cfg(test)]
    fn from_base(base: Vec<String>) -> Self {
        Self::from_base_with_free(base, Vec::new())
    }

    fn from_base_with_free(base: Vec<String>, free_slots: Vec<usize>) -> Self {
        let free_set: HashSet<usize> = free_slots.iter().copied().collect();
        let mut str_to_id = HashMap::with_capacity(base.len() + 4096);
        for (id, s) in base.iter().enumerate() {
            if !free_set.contains(&id) {
                str_to_id.entry(s.clone()).or_insert(id);
            }
        }
        Self {
            strings: base,
            str_to_id,
            free_slots: free_slots.into(),
        }
    }

    fn intern(&mut self, s: &str) -> usize {
        if let Some(&id) = self.str_to_id.get(s) {
            return id;
        }
        let owned = s.to_owned();
        if let Some(slot) = self.free_slots.pop_front() {
            self.strings[slot] = owned.clone();
            self.str_to_id.insert(owned, slot);
            return slot;
        }
        let id = self.strings.len();
        self.strings.push(owned.clone());
        self.str_to_id.insert(owned, id);
        id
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

fn is_identifier_like(s: &str) -> bool {
    !s.is_empty()
        && !s.contains(' ')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn push_texts_equal(a: &RawCodeEntry, b: &RawCodeEntry) -> bool {
    a.push_strings.len() == b.push_strings.len()
        && a.push_strings
            .iter()
            .zip(&b.push_strings)
            .all(|(x, y)| x.instr_idx == y.instr_idx && x.text == y.text)
}

fn build_textdata_map<'a>(sites: &'a [PushStringSite]) -> HashMap<&'a str, &'a str> {
    // Compiled GML pushes ds_map_add(map, key, val) arguments in reverse: Push.s val, Conv, Push.s key.
    let mut map = HashMap::new();
    let mut i = 0usize;
    while i + 1 < sites.len() {
        if sites[i + 1].instr_idx == sites[i].instr_idx + 2 {
            map.insert(sites[i + 1].text.as_str(), sites[i].text.as_str());
            i += 2;
        } else {
            i += 1;
        }
    }
    map
}

fn extract_textdata_keys(sites: &[PushStringSite]) -> HashSet<&str> {
    let mut keys = HashSet::new();
    let mut i = 0usize;
    while i + 1 < sites.len() {
        if sites[i + 1].instr_idx == sites[i].instr_idx + 2 {
            keys.insert(sites[i + 1].text.as_str());
            i += 2;
        } else {
            i += 1;
        }
    }
    keys
}

fn collect_pinned_str_ids(qol: &GmsData, qol_bytes: &[u8]) -> Result<HashSet<usize>> {
    let mut pinned = HashSet::with_capacity(20_000);
    let mut pin = |ptr: u32, nullable: bool| -> Result<()> {
        if ptr == 0 {
            if !nullable {
                bail!("Unexpected null pinned string pointer");
            }
            return Ok(());
        }
        let id = GmsData::resolve_str_id(&qol.str_ptr_to_id, ptr)?;
        pinned.insert(id);
        Ok(())
    };

    let gen8 = *qol.chunks.get(b"GEN8").context("Missing GEN8 chunk")?;
    for off in [4usize, 8, 40, 100] {
        pin(read_u32_at(qol_bytes, gen8.start + off)?, false)?;
    }

    let optn = *qol.chunks.get(b"OPTN").context("Missing OPTN chunk")?;
    let const_cnt = read_u32_at(qol_bytes, optn.start + 60)? as usize;
    for i in 0..const_cnt {
        pin(read_u32_at(qol_bytes, optn.start + 64 + i * 8)?, true)?;
        pin(read_u32_at(qol_bytes, optn.start + 68 + i * 8)?, true)?;
    }

    let sond = *qol.chunks.get(b"SOND").context("Missing SOND chunk")?;
    for ptr in read_pointer_table(qol_bytes, sond)? {
        for off in [0usize, 8, 12] {
            pin(read_u32_at(qol_bytes, ptr + off)?, true)?;
        }
    }

    for name in [b"PATH", b"SCPT", b"CODE"] {
        let span = *qol.chunks.get(name).context("Missing pointer chunk")?;
        for ptr in read_pointer_table(qol_bytes, span)? {
            pin(read_u32_at(qol_bytes, ptr)?, false)?;
        }
    }

    let objt = *qol.chunks.get(b"OBJT").context("Missing OBJT chunk")?;
    for obj_p in read_pointer_table(qol_bytes, objt)? {
        pin(read_u32_at(qol_bytes, obj_p)?, false)?;
        let vcnt = read_u32_at(qol_bytes, obj_p + 64)? as usize;
        let ev_pos = obj_p + 80 + vcnt * 8;
        let et_cnt = read_u32_at(qol_bytes, ev_pos)? as usize;
        for et in 0..et_cnt {
            let et_p = read_u32_at(qol_bytes, ev_pos + 4 + et * 4)? as usize;
            let se_cnt = read_u32_at(qol_bytes, et_p)? as usize;
            for se in 0..se_cnt {
                let se_p = read_u32_at(qol_bytes, et_p + 4 + se * 4)? as usize;
                let act_cnt = read_u32_at(qol_bytes, se_p + 4)? as usize;
                for act in 0..act_cnt {
                    let act_p = read_u32_at(qol_bytes, se_p + 8 + act * 4)? as usize;
                    pin(read_u32_at(qol_bytes, act_p + 28)?, true)?;
                }
            }
        }
    }

    let room = *qol.chunks.get(b"ROOM").context("Missing ROOM chunk")?;
    for r_p in read_pointer_table(qol_bytes, room)? {
        pin(read_u32_at(qol_bytes, r_p)?, false)?;
        pin(read_u32_at(qol_bytes, r_p + 4)?, true)?;
    }

    let vari = *qol.chunks.get(b"VARI").context("Missing VARI chunk")?;
    let mut rel = 12usize;
    while rel + 20 <= vari.len() {
        pin(read_u32_at(qol_bytes, vari.start + rel)?, false)?;
        rel += 20;
    }

    let func = *qol.chunks.get(b"FUNC").context("Missing FUNC chunk")?;
    let fcnt = read_u32_at(qol_bytes, func.start)? as usize;
    for i in 0..fcnt {
        pin(read_u32_at(qol_bytes, func.start + 4 + i * 12)?, false)?;
    }
    let mut pos = func.start + 4 + fcnt * 12;
    let cl_cnt = read_u32_at(qol_bytes, pos)? as usize;
    pos += 4;
    for _ in 0..cl_cnt {
        let lcnt = read_u32_at(qol_bytes, pos)? as usize;
        pos += 4;
        pin(read_u32_at(qol_bytes, pos)?, false)?;
        pos += 4;
        for _ in 0..lcnt {
            pin(read_u32_at(qol_bytes, pos + 4)?, false)?;
            pos += 8;
        }
    }

    for sp in &qol.sprites {
        pinned.insert(sp.name_str_id);
    }
    for bg in &qol.backgrounds {
        pinned.insert(bg.name_str_id);
    }
    for f in &qol.fonts {
        pinned.insert(f.name_str_id);
        if let Some(ref d) = f.display_name {
            if let Some(id) = qol.strings.iter().position(|s| s == d) {
                pinned.insert(id);
            }
        }
    }

    Ok(pinned)
}

struct MergedFont {
    name_str_id: usize,
    display_name_str_id: Option<usize>,
    em_size_raw: u32,
    bold: u32,
    italic: u32,
    range_start: u16,
    charset: u8,
    anti_alias: u8,
    range_end: u32,
    tpag_idx: usize,
    scale_x: f32,
    scale_y: f32,
    glyphs: Vec<RawGlyph>,
}

struct MergedChunks {
    txtr: Vec<RawTexturePage>,
    tpags: Vec<RawTpagItem>,
    fonts: Vec<MergedFont>,
    sprites: Vec<RawSprite>,
    backgrounds: Vec<RawBackground>,
    code_bytes: Vec<u8>,
    display_name_override: Option<usize>,
    room_caption_overrides: HashMap<usize, Option<usize>>,
    strings: Vec<String>,
}

struct Serializer {
    out: Vec<u8>,
    str_patches: Vec<(usize, usize)>,
    tpag_patches: Vec<(usize, usize)>,
}

impl Serializer {
    fn new(capacity_hint: usize) -> Self {
        let mut out = Vec::with_capacity(capacity_hint);
        out.extend_from_slice(b"FORM");
        out.extend_from_slice(&0u32.to_le_bytes());
        Self {
            out,
            str_patches: Vec::with_capacity(131_072),
            tpag_patches: Vec::with_capacity(16_384),
        }
    }

    fn write_u8(&mut self, v: u8) {
        self.out.push(v);
    }

    fn write_u16(&mut self, v: u16) {
        self.out.extend_from_slice(&v.to_le_bytes());
    }

    fn write_i16(&mut self, v: i16) {
        self.out.extend_from_slice(&v.to_le_bytes());
    }

    fn write_u32(&mut self, v: u32) {
        self.out.extend_from_slice(&v.to_le_bytes());
    }

    fn write_i32(&mut self, v: i32) {
        self.out.extend_from_slice(&v.to_le_bytes());
    }

    fn write_f32(&mut self, v: f32) {
        self.out.extend_from_slice(&v.to_le_bytes());
    }

    fn record_str_ptr(&mut self, abs_pos: usize, str_id: usize) {
        self.str_patches.push((abs_pos, str_id));
    }

    fn write_str_placeholder(&mut self, str_id: usize) {
        let pos = self.out.len();
        self.write_u32(0);
        self.str_patches.push((pos, str_id));
    }

    fn write_opt_str_placeholder(&mut self, str_id: Option<usize>) {
        if let Some(id) = str_id {
            self.write_str_placeholder(id);
        } else {
            self.write_u32(0);
        }
    }

    fn write_tpag_placeholder(&mut self, tpag_idx: usize) {
        let pos = self.out.len();
        self.write_u32(0);
        self.tpag_patches.push((pos, tpag_idx));
    }

    fn write_opt_tpag_placeholder(&mut self, tpag_idx: Option<usize>) {
        if let Some(idx) = tpag_idx {
            self.write_tpag_placeholder(idx);
        } else {
            self.write_u32(0);
        }
    }

    fn record_qol_str_opt(
        &mut self,
        qol: &GmsData,
        qol_bytes: &[u8],
        src_pos: usize,
        dst_pos: usize,
        nullable: bool,
    ) -> Result<()> {
        let raw_ptr = read_u32_at(qol_bytes, src_pos)?;
        if raw_ptr == 0 {
            if !nullable {
                bail!("Unexpected null string pointer at 0x{src_pos:08X}");
            }
            return Ok(());
        }
        let str_id = GmsData::resolve_str_id(&qol.str_ptr_to_id, raw_ptr)?;
        self.record_str_ptr(dst_pos, str_id);
        Ok(())
    }

    fn relocate_table_at(
        &mut self,
        src_bytes: &[u8],
        src_list_pos: usize,
        dst_list_pos: usize,
        delta: i64,
    ) -> Result<Vec<(usize, usize)>> {
        let count = read_u32_at(src_bytes, src_list_pos)? as usize;
        let mut pairs = Vec::with_capacity(count);
        for i in 0..count {
            let old_p = read_u32_at(src_bytes, src_list_pos + 4 + i * 4)? as usize;
            let new_p = (old_p as i64 + delta) as usize;
            write_u32_at(&mut self.out, dst_list_pos + 4 + i * 4, new_p as u32)?;
            pairs.push((old_p, new_p));
        }
        Ok(pairs)
    }

    fn write_chunk<F>(&mut self, name: &[u8; 4], f: F) -> Result<()>
    where
        F: FnOnce(&mut Self, usize) -> Result<()>,
    {
        self.out.extend_from_slice(name);
        let len_pos = self.out.len();
        self.write_u32(0);
        let data_start = self.out.len();
        f(self, data_start)?;
        let chunk_len = (self.out.len() - data_start) as u32;
        write_u32_at(&mut self.out, len_pos, chunk_len)?;
        Ok(())
    }
}

fn serialize_gms14(qol: &GmsData, qol_bytes: &[u8], merged: &MergedChunks) -> Result<Vec<u8>> {
    let mut s = Serializer::new(qol_bytes.len() + 4 * 1024 * 1024);
    let mut code_delta = 0i64;

    for &chunk_name in &CHUNK_ORDER {
        let old_span = *qol
            .chunks
            .get(chunk_name)
            .with_context(|| format!("Missing chunk {} in QoL data.win", String::from_utf8_lossy(chunk_name)))?;

        match chunk_name {
            b"GEN8" => s.write_chunk(chunk_name, |s, new_start| {
                s.out.extend_from_slice(&qol_bytes[old_span.start..old_span.end]);
                for off in [4usize, 8, 40] {
                    s.record_qol_str_opt(qol, qol_bytes, old_span.start + off, new_start + off, false)?;
                }
                if let Some(id) = merged.display_name_override {
                    s.record_str_ptr(new_start + 100, id);
                } else {
                    s.record_qol_str_opt(qol, qol_bytes, old_span.start + 100, new_start + 100, false)?;
                }
                Ok(())
            })?,

            b"OPTN" => s.write_chunk(chunk_name, |s, new_start| {
                s.out.extend_from_slice(&qol_bytes[old_span.start..old_span.end]);
                let const_cnt = read_u32_at(qol_bytes, old_span.start + 60)? as usize;
                for i in 0..const_cnt {
                    for sub in [64usize, 68] {
                        let rel = sub + i * 8;
                        s.record_qol_str_opt(qol, qol_bytes, old_span.start + rel, new_start + rel, true)?;
                    }
                }
                Ok(())
            })?,

            b"LANG" | b"EXTN" | b"AGRP" | b"GLOB" | b"SHDR" | b"TMLN" | b"DAFL" => {
                s.write_chunk(chunk_name, |s, _new_start| {
                    s.out.extend_from_slice(&qol_bytes[old_span.start..old_span.end]);
                    Ok(())
                })?;
            }

            b"SOND" => s.write_chunk(chunk_name, |s, new_start| {
                s.out.extend_from_slice(&qol_bytes[old_span.start..old_span.end]);
                let delta = new_start as i64 - old_span.start as i64;
                let entries = s.relocate_table_at(qol_bytes, old_span.start, new_start, delta)?;
                for (old_p, new_p) in entries {
                    for off in [0usize, 8, 12] {
                        s.record_qol_str_opt(qol, qol_bytes, old_p + off, new_p + off, true)?;
                    }
                }
                Ok(())
            })?,

            b"SPRT" => s.write_chunk(chunk_name, |s, _new_start| {
                let count = merged.sprites.len();
                s.write_u32(count as u32);
                let table_pos = s.out.len();
                for _ in 0..count {
                    s.write_u32(0);
                }
                for (i, sp) in merged.sprites.iter().enumerate() {
                    let entry_pos = s.out.len();
                    write_u32_at(&mut s.out, table_pos + i * 4, entry_pos as u32)?;
                    s.write_str_placeholder(sp.name_str_id);
                    s.write_u32(sp.width);
                    s.write_u32(sp.height);
                    s.write_i32(sp.margin_left);
                    s.write_i32(sp.margin_right);
                    s.write_i32(sp.margin_bottom);
                    s.write_i32(sp.margin_top);
                    s.write_u32(sp.transparent);
                    s.write_u32(sp.smooth);
                    s.write_u32(sp.preload);
                    s.write_i32(sp.bbox_mode);
                    s.write_u32(sp.sep_masks);
                    s.write_i32(sp.origin_x);
                    s.write_i32(sp.origin_y);
                    s.write_u32(sp.tpag_indices.len() as u32);
                    for &opt_tp in &sp.tpag_indices {
                        s.write_opt_tpag_placeholder(opt_tp);
                    }
                    s.write_u32(sp.mask_bytes.len() as u32);
                    for mask in &sp.mask_bytes {
                        s.out.extend_from_slice(mask);
                    }
                    pad_zero_to(&mut s.out, 4);
                }
                Ok(())
            })?,

            b"BGND" => s.write_chunk(chunk_name, |s, _new_start| {
                let count = merged.backgrounds.len();
                s.write_u32(count as u32);
                let table_pos = s.out.len();
                for _ in 0..count {
                    s.write_u32(0);
                }
                for (i, bg) in merged.backgrounds.iter().enumerate() {
                    let entry_pos = s.out.len();
                    write_u32_at(&mut s.out, table_pos + i * 4, entry_pos as u32)?;
                    s.write_str_placeholder(bg.name_str_id);
                    s.write_u32(bg.transparent);
                    s.write_u32(bg.smooth);
                    s.write_u32(bg.preload);
                    s.write_opt_tpag_placeholder(bg.tpag_idx);
                }
                Ok(())
            })?,

            b"PATH" | b"SCPT" => s.write_chunk(chunk_name, |s, new_start| {
                s.out.extend_from_slice(&qol_bytes[old_span.start..old_span.end]);
                let delta = new_start as i64 - old_span.start as i64;
                let entries = s.relocate_table_at(qol_bytes, old_span.start, new_start, delta)?;
                for (old_p, new_p) in entries {
                    s.record_qol_str_opt(qol, qol_bytes, old_p, new_p, false)?;
                }
                Ok(())
            })?,

            b"FONT" => s.write_chunk(chunk_name, |s, _new_start| {
                let count = merged.fonts.len();
                s.write_u32(count as u32);
                let table_pos = s.out.len();
                for _ in 0..count {
                    s.write_u32(0);
                }
                for (i, font) in merged.fonts.iter().enumerate() {
                    let entry_pos = s.out.len();
                    write_u32_at(&mut s.out, table_pos + i * 4, entry_pos as u32)?;
                    s.write_str_placeholder(font.name_str_id);
                    s.write_opt_str_placeholder(font.display_name_str_id);
                    s.write_u32(font.em_size_raw);
                    s.write_u32(font.bold);
                    s.write_u32(font.italic);
                    s.write_u16(font.range_start);
                    s.write_u8(font.charset);
                    s.write_u8(font.anti_alias);
                    s.write_u32(font.range_end);
                    s.write_tpag_placeholder(font.tpag_idx);
                    s.write_f32(font.scale_x);
                    s.write_f32(font.scale_y);
                    s.write_u32(font.glyphs.len() as u32);
                    let glyph_table_pos = s.out.len();
                    for _ in 0..font.glyphs.len() {
                        s.write_u32(0);
                    }
                    for (gi, g) in font.glyphs.iter().enumerate() {
                        let g_pos = s.out.len();
                        write_u32_at(&mut s.out, glyph_table_pos + gi * 4, g_pos as u32)?;
                        s.write_u16(g.ch_raw);
                        s.write_u16(g.x);
                        s.write_u16(g.y);
                        s.write_u16(g.width);
                        s.write_u16(g.height);
                        s.write_i16(g.shift);
                        s.write_i16(g.offset);
                        s.write_u16(g.kernings.len() as u16);
                        for &(other, shift) in &g.kernings {
                            s.write_u16(other);
                            s.write_i16(shift);
                        }
                    }
                }
                s.out.extend_from_slice(&qol.font_tail);
                Ok(())
            })?,

            b"OBJT" => s.write_chunk(chunk_name, |s, new_start| {
                s.out.extend_from_slice(&qol_bytes[old_span.start..old_span.end]);
                let delta = new_start as i64 - old_span.start as i64;
                let objs = s.relocate_table_at(qol_bytes, old_span.start, new_start, delta)?;
                for (old_p, new_p) in objs {
                    s.record_qol_str_opt(qol, qol_bytes, old_p, new_p, false)?;
                    let vcnt = read_u32_at(qol_bytes, old_p + 64)? as usize;
                    let ev_old = old_p + 80 + vcnt * 8;
                    let ev_new = new_p + 80 + vcnt * 8;
                    let ets = s.relocate_table_at(qol_bytes, ev_old, ev_new, delta)?;
                    for (et_old, et_new) in ets {
                        let ses = s.relocate_table_at(qol_bytes, et_old, et_new, delta)?;
                        for (se_old, se_new) in ses {
                            let acts =
                                s.relocate_table_at(qol_bytes, se_old + 4, se_new + 4, delta)?;
                            for (act_old, act_new) in acts {
                                s.record_qol_str_opt(
                                    qol,
                                    qol_bytes,
                                    act_old + 28,
                                    act_new + 28,
                                    true,
                                )?;
                            }
                        }
                    }
                }
                Ok(())
            })?,

            b"ROOM" => s.write_chunk(chunk_name, |s, new_start| {
                s.out.extend_from_slice(&qol_bytes[old_span.start..old_span.end]);
                let delta = new_start as i64 - old_span.start as i64;
                let rooms = s.relocate_table_at(qol_bytes, old_span.start, new_start, delta)?;
                for (idx, (old_p, new_p)) in rooms.into_iter().enumerate() {
                    s.record_qol_str_opt(qol, qol_bytes, old_p, new_p, false)?;
                    if let Some(&override_cap) = merged.room_caption_overrides.get(&idx) {
                        match override_cap {
                            Some(str_id) => s.record_str_ptr(new_p + 4, str_id),
                            None => write_u32_at(&mut s.out, new_p + 4, 0)?,
                        }
                    } else {
                        s.record_qol_str_opt(qol, qol_bytes, old_p + 4, new_p + 4, true)?;
                    }
                    for off in [40usize, 44, 48, 52] {
                        let old_list_p = read_u32_at(qol_bytes, old_p + off)? as usize;
                        let new_list_p = (old_list_p as i64 + delta) as usize;
                        write_u32_at(&mut s.out, new_p + off, new_list_p as u32)?;
                        s.relocate_table_at(qol_bytes, old_list_p, new_list_p, delta)?;
                    }
                }
                Ok(())
            })?,

            b"TPAG" => s.write_chunk(chunk_name, |s, _new_start| {
                let count = merged.tpags.len();
                s.write_u32(count as u32);
                let table_pos = s.out.len();
                for _ in 0..count {
                    s.write_u32(0);
                }
                let mut item_positions = Vec::with_capacity(count);
                for (i, item) in merged.tpags.iter().enumerate() {
                    let pos = s.out.len();
                    write_u32_at(&mut s.out, table_pos + i * 4, pos as u32)?;
                    item_positions.push(pos as u32);
                    s.write_u16(item.source_x);
                    s.write_u16(item.source_y);
                    s.write_u16(item.source_width);
                    s.write_u16(item.source_height);
                    s.write_u16(item.target_x);
                    s.write_u16(item.target_y);
                    s.write_u16(item.target_width);
                    s.write_u16(item.target_height);
                    s.write_u16(item.bounding_width);
                    s.write_u16(item.bounding_height);
                    s.write_u16(u16::try_from(item.texture_page_id).with_context(|| {
                        format!("Texture page index {} exceeds u16 range", item.texture_page_id)
                    })?);
                }
                pad_zero_to(&mut s.out, 4);
                for &(patch_pos, tpag_idx) in &s.tpag_patches {
                    let target = *item_positions.get(tpag_idx).with_context(|| {
                        format!("TPAG patch refers to out-of-range item {tpag_idx}")
                    })?;
                    write_u32_at(&mut s.out, patch_pos, target)?;
                }
                Ok(())
            })?,

            b"CODE" => s.write_chunk(chunk_name, |s, new_start| {
                if merged.code_bytes.len() != old_span.len() {
                    bail!(
                        "CODE byte length changed unexpectedly ({} != {})",
                        merged.code_bytes.len(),
                        old_span.len()
                    );
                }
                s.out.extend_from_slice(&merged.code_bytes);
                let delta = new_start as i64 - old_span.start as i64;
                code_delta = delta;
                let entries = s.relocate_table_at(qol_bytes, old_span.start, new_start, delta)?;
                for (old_p, new_p) in entries {
                    s.record_qol_str_opt(qol, qol_bytes, old_p, new_p, false)?;
                }
                Ok(())
            })?,

            b"VARI" => s.write_chunk(chunk_name, |s, new_start| {
                s.out.extend_from_slice(&qol_bytes[old_span.start..old_span.end]);
                let mut rel = 12usize;
                while rel + 20 <= old_span.len() {
                    s.record_qol_str_opt(qol, qol_bytes, old_span.start + rel, new_start + rel, false)?;
                    let occ_cnt = read_u32_at(qol_bytes, old_span.start + rel + 12)?;
                    let first_occ = read_i32_at(qol_bytes, old_span.start + rel + 16)?;
                    if occ_cnt > 0 && first_occ >= 0 {
                        let shifted = i64::from(first_occ) + code_delta;
                        write_i32_at(
                            &mut s.out,
                            new_start + rel + 16,
                            i32::try_from(shifted).context("Relocated VARI occurrence overflow")?,
                        )?;
                    }
                    rel += 20;
                }
                if rel != old_span.len() {
                    bail!("VARI chunk length {} not aligned to 12 + 20*N", old_span.len());
                }
                Ok(())
            })?,

            b"FUNC" => s.write_chunk(chunk_name, |s, new_start| {
                s.out.extend_from_slice(&qol_bytes[old_span.start..old_span.end]);
                let fcnt = read_u32_at(qol_bytes, old_span.start)? as usize;
                for i in 0..fcnt {
                    let rel = 4 + i * 12;
                    s.record_qol_str_opt(qol, qol_bytes, old_span.start + rel, new_start + rel, false)?;
                    let occ_cnt = read_u32_at(qol_bytes, old_span.start + rel + 4)?;
                    let first_occ = read_i32_at(qol_bytes, old_span.start + rel + 8)?;
                    if occ_cnt > 0 && first_occ >= 0 {
                        let shifted = i64::from(first_occ) + code_delta;
                        write_i32_at(
                            &mut s.out,
                            new_start + rel + 8,
                            i32::try_from(shifted).context("Relocated FUNC occurrence overflow")?,
                        )?;
                    }
                }
                let mut rel = 4 + fcnt * 12;
                let cl_cnt = read_u32_at(qol_bytes, old_span.start + rel)? as usize;
                rel += 4;
                for _ in 0..cl_cnt {
                    let lcnt = read_u32_at(qol_bytes, old_span.start + rel)? as usize;
                    rel += 4;
                    s.record_qol_str_opt(qol, qol_bytes, old_span.start + rel, new_start + rel, false)?;
                    rel += 4;
                    for _ in 0..lcnt {
                        s.record_qol_str_opt(
                            qol,
                            qol_bytes,
                            old_span.start + rel + 4,
                            new_start + rel + 4,
                            false,
                        )?;
                        rel += 8;
                    }
                }
                if rel != old_span.len() {
                    bail!(
                        "FUNC code_locals ended at {rel} != chunk length {}",
                        old_span.len()
                    );
                }
                Ok(())
            })?,

            b"STRG" => s.write_chunk(chunk_name, |s, _new_start| {
                let count = merged.strings.len();
                s.write_u32(count as u32);
                let table_pos = s.out.len();
                for _ in 0..count {
                    s.write_u32(0);
                }
                let mut text_positions = Vec::with_capacity(count);
                for (id, text) in merged.strings.iter().enumerate() {
                    let entry_pos = s.out.len();
                    write_u32_at(&mut s.out, table_pos + id * 4, entry_pos as u32)?;
                    let text_bytes = text.as_bytes();
                    s.write_u32(text_bytes.len() as u32);
                    text_positions.push((s.out.len()) as u32);
                    s.out.extend_from_slice(text_bytes);
                    s.write_u8(0);
                }
                pad_zero_to(&mut s.out, 128);
                for &(patch_pos, str_id) in &s.str_patches {
                    let target = *text_positions.get(str_id).with_context(|| {
                        format!("STRG patch refers to out-of-range string ID {str_id}")
                    })?;
                    write_u32_at(&mut s.out, patch_pos, target)?;
                }
                Ok(())
            })?,

            b"TXTR" => s.write_chunk(chunk_name, |s, _new_start| {
                let count = merged.txtr.len();
                s.write_u32(count as u32);
                let table_pos = s.out.len();
                for _ in 0..count {
                    s.write_u32(0);
                }
                let entry_table_pos = s.out.len();
                for (i, page) in merged.txtr.iter().enumerate() {
                    let entry_pos = s.out.len();
                    write_u32_at(&mut s.out, table_pos + i * 4, entry_pos as u32)?;
                    s.write_u32(page.scaled);
                    s.write_u32(0);
                }
                for (i, page) in merged.txtr.iter().enumerate() {
                    pad_zero_to(&mut s.out, 128);
                    let blob_pos = s.out.len() as u32;
                    write_u32_at(&mut s.out, entry_table_pos + i * 8 + 4, blob_pos)?;
                    s.out.extend_from_slice(&page.png);
                }
                pad_zero_to(&mut s.out, 4);
                Ok(())
            })?,

            b"AUDO" => s.write_chunk(chunk_name, |s, new_start| {
                s.out.extend_from_slice(&qol_bytes[old_span.start..old_span.end]);
                let delta = new_start as i64 - old_span.start as i64;
                s.relocate_table_at(qol_bytes, old_span.start, new_start, delta)?;
                Ok(())
            })?,

            other => {
                bail!("Unhandled chunk {}", String::from_utf8_lossy(other));
            }
        }
    }

    let total_body = (s.out.len() - 8) as u32;
    write_u32_at(&mut s.out, 4, total_body)?;
    Ok(s.out)
}

#[cfg(test)]
fn identity_rebuild(qol: &GmsData, qol_bytes: &[u8]) -> Result<Vec<u8>> {
    let pool = StringPool::from_base(qol.strings.clone());
    let fonts = qol
        .fonts
        .iter()
        .map(|f| MergedFont {
            name_str_id: f.name_str_id,
            display_name_str_id: f.display_name.as_ref().map(|d| {
                *pool
                    .str_to_id
                    .get(d)
                    .expect("existing display name must be in pool")
            }),
            em_size_raw: f.em_size_raw,
            bold: f.bold,
            italic: f.italic,
            range_start: f.range_start,
            charset: f.charset,
            anti_alias: f.anti_alias,
            range_end: f.range_end,
            tpag_idx: f.tpag_idx,
            scale_x: f.scale_x,
            scale_y: f.scale_y,
            glyphs: f.glyphs.clone(),
        })
        .collect();

    let code_span = *qol.chunks.get(b"CODE").context("Missing CODE chunk")?;
    let merged = MergedChunks {
        txtr: qol.txtr.clone(),
        tpags: qol.tpags.clone(),
        fonts,
        sprites: qol.sprites.clone(),
        backgrounds: qol.backgrounds.clone(),
        code_bytes: qol_bytes[code_span.start..code_span.end].to_vec(),
        display_name_override: None,
        room_caption_overrides: HashMap::new(),
        strings: pool.strings,
    };
    serialize_gms14(qol, qol_bytes, &merged)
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
    let vanilla = GmsData::parse(vanilla_bytes).context("Parsing vanilla data.win")?;
    let qol = GmsData::parse(qol_bytes).context("Parsing patched QoL data.win")?;
    let loc = GmsData::parse(loc_bytes).context("Parsing localization data.win")?;

    if loc.wad_version != vanilla.wad_version {
        bail!(
            "Incompatible localization WAD version {} (expected {})",
            loc.wad_version,
            vanilla.wad_version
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

    // 1. Merge TXTR pages (raw PNG bytes verbatim)
    let van_tx_len = vanilla.txtr.len();
    let mut merged_txtr = qol.txtr.clone();
    let mut tex_map = vec![0usize; loc.txtr.len()];
    let mut replaced_pages = 0usize;
    let mut added_pages = 0usize;

    for (i, page) in loc.txtr.iter().enumerate() {
        if i < van_tx_len && i < merged_txtr.len() {
            tex_map[i] = i;
            if vanilla.txtr[i].png != page.png {
                merged_txtr[i] = page.clone();
                replaced_pages += 1;
            }
        } else {
            let new_idx = merged_txtr.len();
            merged_txtr.push(page.clone());
            tex_map[i] = new_idx;
            added_pages += 1;
        }
    }

    // 2. Merge TPAG items (out-of-chunk WinPack TPAG entries always append as standard IFF TPAGs)
    if loc.winpack_tpag_count > 0 {
        log(&format!(
            "Normalized {} out-of-chunk WinPack/TranslaTale TPAG entries into standard TPAG chunk.",
            loc.winpack_tpag_count
        ));
    }
    let van_tp_len = vanilla.tpags.len();
    let mut merged_tpags = qol.tpags.clone();
    let mut tpag_map = vec![0usize; loc.tpags.len()];
    for (i, item) in loc.tpags.iter().enumerate() {
        let mapped_tex = *tex_map.get(item.texture_page_id).with_context(|| {
            format!(
                "Localization TPAG references out-of-range texture page {}",
                item.texture_page_id
            )
        })?;
        let mut remapped = item.clone();
        remapped.texture_page_id = mapped_tex;
        if i < van_tp_len && i < loc.in_chunk_tpag_count && i < merged_tpags.len() {
            merged_tpags[i] = remapped;
            tpag_map[i] = i;
        } else {
            let new_idx = merged_tpags.len();
            merged_tpags.push(remapped);
            tpag_map[i] = new_idx;
        }
    }

    // 3. Merge SPRTs and BGNDs
    let mut merged_sprites = qol.sprites.clone();
    let mut updated_sprites = 0usize;
    for i in 0..vanilla.sprites.len() {
        let ls = &loc.sprites[i];
        let qs = &mut merged_sprites[i];
        let mut new_tpags = Vec::with_capacity(ls.tpag_indices.len());
        for &opt_tp in &ls.tpag_indices {
            match opt_tp {
                None => new_tpags.push(None),
                Some(tp_idx) => {
                    let mapped = *tpag_map.get(tp_idx).with_context(|| {
                        format!("SPRT[{i}] TPAG index {tp_idx} out of range")
                    })?;
                    new_tpags.push(Some(mapped));
                }
            }
        }
        if qs.tpag_indices != new_tpags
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
        qs.sep_masks = ls.sep_masks;
        qs.origin_x = ls.origin_x;
        qs.origin_y = ls.origin_y;
        qs.tpag_indices = new_tpags;
        qs.mask_bytes = ls.mask_bytes.clone();
    }

    let mut merged_bgs = qol.backgrounds.clone();
    let mut updated_bgs = 0usize;
    for i in 0..vanilla.backgrounds.len() {
        let lb = &loc.backgrounds[i];
        let qb = &mut merged_bgs[i];
        let mapped_tex = lb
            .tpag_idx
            .map(|tp_idx| {
                tpag_map
                    .get(tp_idx)
                    .copied()
                    .with_context(|| format!("BGND[{i}] TPAG index {tp_idx} out of range"))
            })
            .transpose()?;
        if qb.tpag_idx != mapped_tex {
            updated_bgs += 1;
        }
        qb.transparent = lb.transparent;
        qb.smooth = lb.smooth;
        qb.preload = lb.preload;
        qb.tpag_idx = mapped_tex;
    }

    // 4. Plan localized Push.s patches across CODE using key-safe textdata matching
    let van_codes_by_name: HashMap<&str, usize> = vanilla
        .codes
        .iter()
        .enumerate()
        .map(|(i, c)| (c.name.as_str(), i))
        .collect();
    let loc_codes_by_name: HashMap<&str, usize> = loc
        .codes
        .iter()
        .enumerate()
        .map(|(i, c)| (c.name.as_str(), i))
        .collect();

    let vanilla_text_keys: HashSet<&str> = van_codes_by_name
        .get("gml_Script_textdata_en")
        .map(|&idx| extract_textdata_keys(&vanilla.codes[idx].push_strings))
        .unwrap_or_default();

    let mut pending_patches: Vec<(usize, usize, String)> = Vec::new();
    let mut patched_offsets: HashSet<usize> = HashSet::new();
    let mut translated_strings = 0usize;
    let mut translated_scripts = 0usize;

    for q_code in &qol.codes {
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
        let v_code = &vanilla.codes[v_idx];
        let l_code = &loc.codes[l_idx];
        let mut script_changed = false;

        let q_matches_vanilla = q_code.instr_count == v_code.instr_count
            && q_code.opcodes == v_code.opcodes
            && push_texts_equal(q_code, v_code);

        if q_code.name == "gml_Script_textdata_en" || q_code.name == "gml_Script_textdata_ja" {
            let kv = build_textdata_map(&l_code.push_strings);
            let mut i = 0usize;
            while i + 1 < q_code.push_strings.len() {
                let val_site = &q_code.push_strings[i];
                let key_site = &q_code.push_strings[i + 1];
                if key_site.instr_idx == val_site.instr_idx + 2 {
                    if let Some(&loc_val) = kv.get(key_site.text.as_str()) {
                        if val_site.text != loc_val
                            && !vanilla_text_keys.contains(loc_val)
                            && patched_offsets.insert(val_site.rel_operand_offset)
                        {
                            pending_patches.push((
                                val_site.rel_operand_offset,
                                val_site.str_id,
                                loc_val.to_string(),
                            ));
                            translated_strings += 1;
                            script_changed = true;
                        }
                    }
                    i += 2;
                } else {
                    i += 1;
                }
            }
        } else if q_matches_vanilla {
            if l_code.instr_count == q_code.instr_count {
                let l_by_idx: HashMap<usize, &str> = l_code
                    .push_strings
                    .iter()
                    .map(|s| (s.instr_idx, s.text.as_str()))
                    .collect();
                for q_site in &q_code.push_strings {
                    if vanilla_text_keys.contains(q_site.text.as_str()) {
                        continue;
                    }
                    if let Some(&loc_str) = l_by_idx.get(&q_site.instr_idx) {
                        if q_site.text != loc_str
                            && !vanilla_text_keys.contains(loc_str)
                            && patched_offsets.insert(q_site.rel_operand_offset)
                        {
                            pending_patches.push((
                                q_site.rel_operand_offset,
                                q_site.str_id,
                                loc_str.to_string(),
                            ));
                            translated_strings += 1;
                            script_changed = true;
                        }
                    }
                }
            }
        } else if l_code.instr_count == v_code.instr_count {
            let v_by_idx: HashMap<usize, &str> = v_code
                .push_strings
                .iter()
                .map(|s| (s.instr_idx, s.text.as_str()))
                .collect();
            let mut local_map: HashMap<&str, Option<&str>> = HashMap::new();
            for l_site in &l_code.push_strings {
                if let Some(&v_str) = v_by_idx.get(&l_site.instr_idx) {
                    if v_str != l_site.text
                        && !is_identifier_like(v_str)
                        && !vanilla_text_keys.contains(v_str)
                        && !vanilla_text_keys.contains(l_site.text.as_str())
                    {
                        local_map
                            .entry(v_str)
                            .and_modify(|slot| {
                                if *slot != Some(l_site.text.as_str()) {
                                    *slot = None;
                                }
                            })
                            .or_insert(Some(l_site.text.as_str()));
                    }
                }
            }
            for q_site in &q_code.push_strings {
                if let Some(Some(loc_str)) = local_map.get(q_site.text.as_str()) {
                    if q_site.text != *loc_str
                        && patched_offsets.insert(q_site.rel_operand_offset)
                    {
                        pending_patches.push((
                            q_site.rel_operand_offset,
                            q_site.str_id,
                            (*loc_str).to_string(),
                        ));
                        translated_strings += 1;
                        script_changed = true;
                    }
                }
            }
        }

        if script_changed {
            translated_scripts += 1;
        }
    }

    // 5. Reclaim unpinned STRG slots freed by replaced Push.s strings so STRG stays <= 65,535
    let pinned_str_ids = collect_pinned_str_ids(&qol, qol_bytes)?;
    let mut code_ref_count = vec![0usize; qol.strings.len()];
    let mut counted_offsets: HashSet<usize> = HashSet::new();
    for c in &qol.codes {
        for site in &c.push_strings {
            if counted_offsets.insert(site.rel_operand_offset) {
                code_ref_count[site.str_id] += 1;
            }
        }
    }
    for &(_, old_str_id, _) in &pending_patches {
        if code_ref_count[old_str_id] > 0 {
            code_ref_count[old_str_id] -= 1;
        }
    }
    let free_slots: Vec<usize> = (0..qol.strings.len())
        .filter(|id| !pinned_str_ids.contains(id) && code_ref_count[*id] == 0)
        .collect();
    let mut pool = StringPool::from_base_with_free(qol.strings.clone(), free_slots);

    let code_span = *qol.chunks.get(b"CODE").context("Missing CODE chunk")?;
    let mut code_bytes = qol_bytes[code_span.start..code_span.end].to_vec();
    for (rel_off, _old_id, new_text) in pending_patches {
        let new_id = pool.intern(&new_text) as u32;
        write_u32_at(&mut code_bytes, rel_off, new_id)?;
    }

    // 6. Merge FONTs (after free-slot StringPool construction so font display names intern safely)
    let mut updated_fonts = 0usize;
    let mut merged_fonts = Vec::with_capacity(qol.fonts.len());
    for i in 0..qol.fonts.len() {
        let qf = &qol.fonts[i];
        if i < vanilla.fonts.len() {
            let lf = &loc.fonts[i];
            let mapped_tpag = *tpag_map
                .get(lf.tpag_idx)
                .with_context(|| format!("FONT[{i}] TPAG index {} out of range", lf.tpag_idx))?;
            if qf.glyphs != lf.glyphs
                || qf.tpag_idx != mapped_tpag
                || qf.range_end != lf.range_end
            {
                updated_fonts += 1;
            }
            merged_fonts.push(MergedFont {
                name_str_id: qf.name_str_id,
                display_name_str_id: lf.display_name.as_deref().map(|s| pool.intern(s)),
                em_size_raw: lf.em_size_raw,
                bold: lf.bold,
                italic: lf.italic,
                range_start: lf.range_start,
                charset: lf.charset,
                anti_alias: lf.anti_alias,
                range_end: lf.range_end,
                tpag_idx: mapped_tpag,
                scale_x: lf.scale_x,
                scale_y: lf.scale_y,
                glyphs: lf.glyphs.clone(),
            });
        } else {
            merged_fonts.push(MergedFont {
                name_str_id: qf.name_str_id,
                display_name_str_id: qf.display_name.as_deref().map(|s| pool.intern(s)),
                em_size_raw: qf.em_size_raw,
                bold: qf.bold,
                italic: qf.italic,
                range_start: qf.range_start,
                charset: qf.charset,
                anti_alias: qf.anti_alias,
                range_end: qf.range_end,
                tpag_idx: qf.tpag_idx,
                scale_x: qf.scale_x,
                scale_y: qf.scale_y,
                glyphs: qf.glyphs.clone(),
            });
        }
    }

    // 7. Merge captions (GEN8 display_name + ROOM captions)
    let display_name_override = if loc.display_name != vanilla.display_name {
        Some(pool.intern(&loc.display_name))
    } else {
        None
    };

    let mut room_caption_overrides = HashMap::new();
    for i in 0..vanilla.room_captions.len().min(loc.room_captions.len()) {
        if loc.room_captions[i] != vanilla.room_captions[i] {
            let id_opt = loc.room_captions[i].as_deref().map(|s| pool.intern(s));
            room_caption_overrides.insert(i, id_opt);
        }
    }

    log(&format!(
        "Merged localization: {translated_strings} strings across {translated_scripts} scripts, {updated_fonts} fonts, {updated_sprites} sprites, {updated_bgs} backgrounds, {replaced_pages} replaced + {added_pages} extra texture pages."
    ));
    log("Serializing merged data.win...");

    let merged = MergedChunks {
        txtr: merged_txtr,
        tpags: merged_tpags,
        fonts: merged_fonts,
        sprites: merged_sprites,
        backgrounds: merged_bgs,
        code_bytes,
        display_name_override,
        room_caption_overrides,
        strings: pool.strings,
    };
    serialize_gms14(&qol, qol_bytes, &merged)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn collect_chunk_headers(bytes: &[u8]) -> Vec<([u8; 4], usize, usize)> {
        let mut pos = 8usize;
        let mut out = Vec::new();
        while pos + 8 <= bytes.len() {
            let name: [u8; 4] = bytes[pos..pos + 4].try_into().unwrap();
            let len = read_u32_at(bytes, pos + 4).unwrap() as usize;
            out.push((name, pos + 8, len));
            pos = pos + 8 + len;
        }
        assert_eq!(pos, bytes.len(), "FORM chunk sizes must sum to file size");
        out
    }

    fn verify_gms14_structure(bytes: &[u8]) {
        let headers = collect_chunk_headers(bytes);
        let names: Vec<[u8; 4]> = headers.iter().map(|(n, _, _)| *n).collect();
        let expected: Vec<[u8; 4]> = CHUNK_ORDER.iter().map(|&&n| n).collect();
        assert_eq!(names, expected, "Chunk order must match vanilla GMS 1.4 order");

        for (i, (name, start, len)) in headers.iter().enumerate() {
            if i < headers.len() - 1 {
                assert_eq!(
                    (start + len) % 4,
                    0,
                    "Chunk {} end offset must be 4-byte aligned",
                    String::from_utf8_lossy(name)
                );
            }
            if name == b"STRG" {
                assert_eq!(
                    (start + len) % 128,
                    0,
                    "STRG chunk end offset must be 128-byte aligned"
                );
            }
        }

        let chunks = parse_iff_chunks(bytes).unwrap();
        let code = *chunks.get(b"CODE").unwrap();
        let strg = *chunks.get(b"STRG").unwrap();
        let func = *chunks.get(b"FUNC").unwrap();
        let str_cnt = read_u32_at(bytes, strg.start).unwrap() as usize;
        let mut str_id_by_ptr = HashMap::with_capacity(str_cnt);
        for id in 0..str_cnt {
            let p = read_u32_at(bytes, strg.start + 4 + id * 4).unwrap();
            str_id_by_ptr.insert(p + 4, id);
        }

        // Verify every non-empty FUNC occurrence chain terminates at its function's STRG index
        let fcnt = read_u32_at(bytes, func.start).unwrap() as usize;
        for i in 0..fcnt {
            let entry = func.start + 4 + i * 12;
            let name_ptr = read_u32_at(bytes, entry).unwrap();
            let expected_str_id = *str_id_by_ptr.get(&name_ptr).unwrap();
            let occ_cnt = read_u32_at(bytes, entry + 4).unwrap() as usize;
            let first_occ = read_i32_at(bytes, entry + 8).unwrap();
            if occ_cnt == 0 {
                assert_eq!(first_occ, -1);
                continue;
            }
            let mut cur = first_occ as usize;
            for step in 0..occ_cnt {
                assert!(
                    cur >= code.start && cur + 8 <= code.end,
                    "FUNC[{i}] chain step {step} out of CODE bounds: 0x{cur:08X}"
                );
                let w1 = read_u32_at(bytes, cur + 4).unwrap();
                let next_delta = (w1 & 0x07FF_FFFF) as usize;
                if step + 1 < occ_cnt {
                    cur += next_delta;
                } else {
                    assert_eq!(
                        next_delta, expected_str_id,
                        "FUNC[{i}] terminator {next_delta} != STRG ID {expected_str_id}"
                    );
                }
            }
        }

        // Verify TXTR pages are 128-byte aligned valid PNGs
        let txtr = *chunks.get(b"TXTR").unwrap();
        let tx_ptrs = read_pointer_table(bytes, txtr).unwrap();
        for (i, p) in tx_ptrs.into_iter().enumerate() {
            let blob = read_u32_at(bytes, p + 4).unwrap() as usize;
            assert_eq!(blob % 128, 0, "TXTR[{i}] PNG must be 128-byte aligned");
            slice_png_at(bytes, blob, txtr.end).unwrap();
        }
    }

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
    fn parses_real_localization_if_present() {
        let Some(loc_var) = std::env::var_os("UNDERTALE_TEST_LOCALIZATION_DATA_WIN") else {
            return;
        };
        let loc_path = Path::new(&loc_var);
        if loc_path.is_file() {
            validate_localization_file(loc_path).unwrap();
            let bytes = std::fs::read(loc_path).unwrap();
            let loc = GmsData::parse(&bytes).expect("GmsData::parse on localization data.win");
            assert_eq!(loc.wad_version, 16);
            assert_eq!(loc.sprites.len(), 2583);
            assert_eq!(loc.fonts.len(), 20);
            assert_eq!(loc.backgrounds.len(), 249);
            assert_eq!(loc.txtr.len(), 37);
            assert_eq!(loc.tpags.len(), 6592);
            assert_eq!(loc.fonts[0].glyphs.len(), 151);
        }
    }

    #[test]
    fn identity_rebuild_matches_mod_data_win() {
        let mod_path = Path::new("../build/verify_env/data.win");
        if !mod_path.is_file() {
            return;
        }
        let mod_bytes = std::fs::read(mod_path).unwrap();
        let mod_data = GmsData::parse(&mod_bytes).unwrap();
        let rebuilt = identity_rebuild(&mod_data, &mod_bytes).unwrap();
        assert_eq!(rebuilt.len(), mod_bytes.len(), "Identity rebuild size mismatch");
        if rebuilt != mod_bytes {
            let diff_pos = rebuilt
                .iter()
                .zip(mod_bytes.iter())
                .position(|(a, b)| a != b)
                .unwrap();
            panic!(
                "Identity rebuild first byte mismatch at 0x{diff_pos:08X} (got 0x{:02X}, expected 0x{:02X})",
                rebuilt[diff_pos], mod_bytes[diff_pos]
            );
        }
        verify_gms14_structure(&rebuilt);
    }

    #[test]
    fn merges_ptbr_with_valid_gms14_structure() {
        let qol_path = Path::new("../build/verify_env/data.win");
        let (Some(van_var), Some(ptbr_var)) = (
            std::env::var_os("UNDERTALE_VANILLA_BAK"),
            std::env::var_os("UNDERTALE_TEST_LOCALIZATION_DATA_WIN"),
        ) else {
            return;
        };
        let van_path = Path::new(&van_var);
        let ptbr_path = Path::new(&ptbr_var);
        if !qol_path.is_file() || !van_path.is_file() || !ptbr_path.is_file() {
            return;
        }
        let van_bytes = std::fs::read(van_path).unwrap();
        let qol_bytes = std::fs::read(qol_path).unwrap();
        let ptbr_bytes = std::fs::read(ptbr_path).unwrap();

        let mut logs = Vec::new();
        let merged = merge_localization(&van_bytes, &qol_bytes, &ptbr_bytes, &mut |m| {
            logs.push(m.to_string());
        })
        .expect("PT-BR merge must succeed");

        verify_gms14_structure(&merged);

        let q_chunks = parse_iff_chunks(&qol_bytes).unwrap();
        let m_chunks = parse_iff_chunks(&merged).unwrap();
        for name in [b"OBJT", b"BGND", b"CODE", b"VARI", b"FUNC", b"AUDO", b"DAFL"] {
            assert_eq!(
                m_chunks.get(name).unwrap().len(),
                q_chunks.get(name).unwrap().len(),
                "Merged chunk {} size must equal QoL chunk size",
                String::from_utf8_lossy(name)
            );
        }

        let qol = GmsData::parse(&qol_bytes).unwrap();
        let parsed = GmsData::parse(&merged).expect("Merged data.win must parse cleanly");
        assert!(parsed.txtr.len() >= 38);
        assert_eq!(parsed.fonts[0].glyphs.len(), 151);
        assert_eq!(parsed.sprites.len(), qol.sprites.len());
        assert!(
            parsed.strings.len() <= 65_535,
            "STRG count {} exceeded 16-bit threshold 65535",
            parsed.strings.len()
        );

        let draw77 = parsed
            .codes
            .iter()
            .find(|c| c.name == "gml_Object_obj_time_Draw_77")
            .unwrap();
        assert!(
            draw77.push_strings.iter().any(|s| s.text == "trophy_install"),
            "obj_time_Draw_77 must preserve scr_gettext lookup key 'trophy_install'"
        );

        let vanilla = GmsData::parse(&van_bytes).unwrap();
        let van_td = vanilla
            .codes
            .iter()
            .find(|c| c.name == "gml_Script_textdata_en")
            .unwrap();
        let mrg_td = parsed
            .codes
            .iter()
            .find(|c| c.name == "gml_Script_textdata_en")
            .unwrap();
        let van_keys = extract_textdata_keys(&van_td.push_strings);
        let mrg_map = build_textdata_map(&mrg_td.push_strings);
        for key in &van_keys {
            assert!(
                mrg_map.contains_key(key),
                "Merged textdata_en lost key {key:?}"
            );
        }
        assert_eq!(mrg_map.get("item_name_0").copied(), Some(" "));
        assert_eq!(mrg_map.get("item_name_1").copied(), Some("Doce Monstro"));
        assert!(mrg_map["obj_introimage_70"].starts_with("Há muito tempo^1, dois"));
        assert!(mrg_map["obj_introimage_71"].starts_with("Um dia^1, uma guerra"));
    }

    #[test]
    fn parses_winpack_out_of_chunk_tpag_and_cross_chunk_data() {
        fn append_chunk(buf: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
            buf.extend_from_slice(name);
            buf.extend_from_slice(&(data.len() as u32).to_le_bytes());
            buf.extend_from_slice(data);
        }

        let mut wad = Vec::new();
        wad.extend_from_slice(b"FORM");
        wad.extend_from_slice(&0u32.to_le_bytes());

        // 1. STRG chunk with 3 in-chunk entries ("fnt", "spr", "bg")
        let strg_start = wad.len() + 8;
        let mut strg_data = Vec::new();
        let names = [b"fnt".as_slice(), b"spr".as_slice(), b"bg".as_slice()];
        strg_data.extend_from_slice(&(names.len() as u32).to_le_bytes());
        let ptr_table_base = strg_data.len();
        strg_data.resize(ptr_table_base + names.len() * 4, 0);
        let mut str_text_ptrs = Vec::new();
        for (i, n) in names.iter().enumerate() {
            let abs_entry = strg_start + strg_data.len();
            write_u32_at(&mut strg_data, ptr_table_base + i * 4, abs_entry as u32).unwrap();
            strg_data.extend_from_slice(&(n.len() as u32).to_le_bytes());
            str_text_ptrs.push((strg_start + strg_data.len()) as u32);
            strg_data.extend_from_slice(n);
            strg_data.push(0);
        }
        while strg_data.len() % 4 != 0 {
            strg_data.push(0);
        }

        // Reserve placeholders for tail offsets inside an appended blob after AUDO
        // Layout: GEN8, STRG, TXTR, TPAG, FONT, SPRT, BGND, ROOM, CODE, AUDO, [extra WinPack tail]
        let mut gen8_data = vec![0u8; 104];
        gen8_data[1] = 16; // wad_version
        write_u32_at(&mut gen8_data, 44, 1).unwrap(); // GMS 1.x

        let gen8_chunk_start = wad.len() + 8;
        append_chunk(&mut wad, b"GEN8", &gen8_data);
        append_chunk(&mut wad, b"STRG", &strg_data);

        let txtr_data_start = wad.len() + 8;
        let mut txtr_data = vec![0u8; 16];
        write_u32_at(&mut txtr_data, 0, 1).unwrap();
        write_u32_at(&mut txtr_data, 4, (txtr_data_start + 8) as u32).unwrap();
        write_u32_at(&mut txtr_data, 8, 1).unwrap(); // scaled = 1
        // blob_ptr at txtr_data_start + 12 patched once tail position is known
        append_chunk(&mut wad, b"TXTR", &txtr_data);

        append_chunk(&mut wad, b"TPAG", &0u32.to_le_bytes());

        let font_data_start = wad.len() + 8;
        let mut font_data = vec![0u8; 52];
        write_u32_at(&mut font_data, 0, 1).unwrap();
        write_u32_at(&mut font_data, 4, (font_data_start + 8) as u32).unwrap();
        write_u32_at(&mut font_data, 8, str_text_ptrs[0]).unwrap();
        write_u32_at(&mut font_data, 8 + 8, 12).unwrap();
        write_u16_le(&mut font_data, 8 + 20, 32);
        font_data[8 + 22] = 1;
        write_u32_at(&mut font_data, 8 + 24, 127).unwrap();
        write_u32_at(&mut font_data, 8 + 32, 1.0f32.to_bits()).unwrap();
        write_u32_at(&mut font_data, 8 + 36, 1.0f32.to_bits()).unwrap();
        // tpag_ptr at font_data_start + 8 + 28 patched below
        append_chunk(&mut wad, b"FONT", &font_data);

        let sprt_data_start = wad.len() + 8;
        let mut sprt_data = vec![0u8; 76];
        write_u32_at(&mut sprt_data, 0, 1).unwrap();
        write_u32_at(&mut sprt_data, 4, (sprt_data_start + 8) as u32).unwrap();
        write_u32_at(&mut sprt_data, 8, str_text_ptrs[1]).unwrap();
        write_u32_at(&mut sprt_data, 8 + 4, 16).unwrap();
        write_u32_at(&mut sprt_data, 8 + 8, 16).unwrap();
        write_u32_at(&mut sprt_data, 8 + 56, 1).unwrap();
        // tpag_ptr at sprt_data_start + 8 + 60 patched below
        append_chunk(&mut wad, b"SPRT", &sprt_data);

        let bgnd_data_start = wad.len() + 8;
        let mut bgnd_data = vec![0u8; 28];
        write_u32_at(&mut bgnd_data, 0, 1).unwrap();
        write_u32_at(&mut bgnd_data, 4, (bgnd_data_start + 8) as u32).unwrap();
        write_u32_at(&mut bgnd_data, 8, str_text_ptrs[2]).unwrap();
        // tpag_ptr at bgnd_data_start + 8 + 16 patched below
        append_chunk(&mut wad, b"BGND", &bgnd_data);

        append_chunk(&mut wad, b"ROOM", &0u32.to_le_bytes());
        append_chunk(&mut wad, b"CODE", &0u32.to_le_bytes());

        // AUDO contains 0 audio items plus WinPack cross-chunk tail data (out-of-chunk TPAG, PNG, string)
        wad.extend_from_slice(b"AUDO");
        let audo_len_pos = wad.len();
        wad.extend_from_slice(&0u32.to_le_bytes());
        let audo_data_start = wad.len();
        wad.extend_from_slice(&0u32.to_le_bytes()); // audio count = 0

        let winpack_tpag_off = wad.len();
        wad.extend_from_slice(&[
            1, 0, // source_x
            2, 0, // source_y
            16, 0, // source_width
            16, 0, // source_height
            0, 0, // target_x
            0, 0, // target_y
            16, 0, // target_width
            16, 0, // target_height
            16, 0, // bounding_width
            16, 0, // bounding_height
            1, 0, // WinPack off-by-one texture_page_id (1 -> TXTR[0])
        ]);

        let png_off = wad.len();
        let mut minimal_png = Vec::new();
        minimal_png.extend_from_slice(b"\x89PNG\r\n\x1a\n");
        minimal_png.extend_from_slice(&13u32.to_be_bytes());
        minimal_png.extend_from_slice(b"IHDR");
        minimal_png.extend_from_slice(&[0u8; 13 + 4]);
        minimal_png.extend_from_slice(&0u32.to_be_bytes());
        minimal_png.extend_from_slice(b"IEND");
        minimal_png.extend_from_slice(&[0u8; 4]);
        wad.extend_from_slice(&minimal_png);

        let cross_str_off = wad.len();
        wad.extend_from_slice(b"WinPackGame\0");

        let audo_len = (wad.len() - audo_data_start) as u32;
        write_u32_at(&mut wad, audo_len_pos, audo_len).unwrap();
        let form_len = (wad.len() - 8) as u32;
        write_u32_at(&mut wad, 4, form_len).unwrap();
        write_u32_at(&mut wad, gen8_chunk_start + 100, cross_str_off as u32).unwrap();
        write_u32_at(&mut wad, txtr_data_start + 12, png_off as u32).unwrap();
        write_u32_at(&mut wad, font_data_start + 8 + 28, winpack_tpag_off as u32).unwrap();
        write_u32_at(&mut wad, sprt_data_start + 8 + 60, winpack_tpag_off as u32).unwrap();
        write_u32_at(&mut wad, bgnd_data_start + 8 + 16, winpack_tpag_off as u32).unwrap();

        let parsed = GmsData::parse(&wad).expect("WinPack WAD must parse");
        assert_eq!(parsed.display_name, "WinPackGame");
        assert_eq!(parsed.in_chunk_tpag_count, 0);
        assert_eq!(parsed.winpack_tpag_count, 1);
        assert_eq!(parsed.tpags.len(), 1);
        assert_eq!(parsed.tpags[0].texture_page_id, 0);
        assert_eq!(parsed.fonts[0].tpag_idx, 0);
        assert_eq!(parsed.sprites[0].tpag_indices, vec![Some(0)]);
        assert_eq!(parsed.backgrounds[0].tpag_idx, Some(0));
        assert_eq!(parsed.txtr[0].png, minimal_png);

        // An unadjusted texture_page_id == 0 (becomes -1 after WinPack -1) must error
        let mut bad = wad.clone();
        bad[winpack_tpag_off + 20] = 0;
        bad[winpack_tpag_off + 21] = 0;
        assert!(GmsData::parse(&bad).is_err());

        fn write_u16_le(buf: &mut [u8], pos: usize, val: u16) {
            buf[pos..pos + 2].copy_from_slice(&val.to_le_bytes());
        }
    }

    #[test]
    fn merges_winpack_mutated_localization_into_standard_iff() {
        let qol_path = Path::new("../build/verify_env/data.win");
        let Some(van_var) = std::env::var_os("UNDERTALE_VANILLA_BAK") else {
            return;
        };
        let van_path = Path::new(&van_var);
        if !qol_path.is_file() || !van_path.is_file() {
            return;
        }
        let van_bytes = std::fs::read(van_path).unwrap();
        let qol_bytes = std::fs::read(qol_path).unwrap();
        let van = GmsData::parse(&van_bytes).unwrap();
        let chunks = parse_iff_chunks(&van_bytes).unwrap();

        // Build a synthetic WinPack/TranslaTale localization clone from vanilla:
        // relocate TXTR[0]'s PNG and FONT[0]'s TPAG (with +1 page offset) past AUDO.
        let mut wp_loc = van_bytes.clone();
        let wp_tpag_pos = wp_loc.len();
        let orig_tp = &van.tpags[van.fonts[0].tpag_idx];
        for v in [
            orig_tp.source_x,
            orig_tp.source_y,
            orig_tp.source_width,
            orig_tp.source_height,
            orig_tp.target_x,
            orig_tp.target_y,
            orig_tp.target_width,
            orig_tp.target_height,
            orig_tp.bounding_width,
            orig_tp.bounding_height,
            (orig_tp.texture_page_id + 1) as u16,
        ] {
            wp_loc.extend_from_slice(&v.to_le_bytes());
        }

        let wp_png_pos = wp_loc.len();
        wp_loc.extend_from_slice(&van.txtr[0].png);
        // Extend AUDO chunk length and FORM total length so WinPack data sits at the tail of AUDO
        let audo_span = *chunks.get(b"AUDO").unwrap();
        let new_audo_len = (wp_loc.len() - audo_span.start) as u32;
        write_u32_at(&mut wp_loc, audo_span.start - 4, new_audo_len).unwrap();
        let form_len = (wp_loc.len() - 8) as u32;
        write_u32_at(&mut wp_loc, 4, form_len).unwrap();

        let txtr_span = *chunks.get(b"TXTR").unwrap();
        let tx0_ptr = read_u32_at(&van_bytes, txtr_span.start + 4).unwrap() as usize;
        write_u32_at(&mut wp_loc, tx0_ptr + 4, wp_png_pos as u32).unwrap();

        let font_span = *chunks.get(b"FONT").unwrap();
        let f0_ptr = read_u32_at(&van_bytes, font_span.start + 4).unwrap() as usize;
        write_u32_at(&mut wp_loc, f0_ptr + 28, wp_tpag_pos as u32).unwrap();

        let parsed_wp = GmsData::parse(&wp_loc).unwrap();
        assert_eq!(parsed_wp.winpack_tpag_count, 1);

        let mut logs = Vec::new();
        let merged = merge_localization(&van_bytes, &qol_bytes, &wp_loc, &mut |m| {
            logs.push(m.to_string());
        })
        .expect("WinPack merge must succeed");

        assert!(
            logs.iter().any(|l| l.contains("WinPack")),
            "Expected WinPack normalization log, got {logs:?}"
        );
        verify_gms14_structure(&merged);
        let parsed = GmsData::parse(&merged).unwrap();
        assert_eq!(parsed.winpack_tpag_count, 0);
        assert!(parsed.strings.len() <= 65_535);
    }
}
