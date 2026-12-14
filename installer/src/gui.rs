use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::thread;

use anyhow::Result;
use eframe::egui::{
    self, Align, Color32, FontData, FontDefinitions, FontFamily, FontId, IconData, Layout, Pos2,
    Rect, Rounding, Sense, Stroke, TextStyle, Vec2,
};

use crate::assets::{
    gmloader_zip_available_hint, load_default_manifest, patch_available_hint,
    resolve_gmloader_zip, resolve_patch, resolve_sdl3_xinput_dll, sdl3_proxy_available,
    INPUT_FUSION_INI_BYTES, INPUT_FUSION_LICENSE_BYTES,
};
use crate::patch::{
    inspect_install_state, install_direct_patch, install_gmloader_overlay, install_sdl3_proxy,
    uninstall_mod, InstallInspection, InstallState, PatchManifest,
};
use crate::steam::{detect_save_dir, detect_undertale_installs, infer_steam_root, UndertaleInstall};

// Undertale menu color palette
const PALETTE_GROUND: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
const PALETTE_INK: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
const PALETTE_INK_SOFT: Color32 = Color32::from_rgb(0x80, 0x80, 0x80);
const PALETTE_ACCENT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0x00);
const PALETTE_CURSOR: Color32 = Color32::from_rgb(0xFF, 0x00, 0x00);
const PALETTE_OK: Color32 = Color32::from_rgb(0x22, 0xB1, 0x4C);
const PALETTE_STONE: Color32 = Color32::from_rgb(0x61, 0x2C, 0x61);
const PALETTE_STONE_MID: Color32 = Color32::from_rgb(0x49, 0x1E, 0x49);
const PALETTE_STONE_DARK: Color32 = Color32::from_rgb(0x30, 0x16, 0x30);
const PALETTE_RULE_DARK: Color32 = Color32::from_rgb(0x2B, 0x2B, 0x33);

const FONT_PIXEL_REGULAR: &[u8] = include_bytes!("../assets/fonts/PixelifySans-Regular.ttf");
const FONT_PIXEL_BOLD: &[u8] = include_bytes!("../assets/fonts/PixelifySans-Bold.ttf");
const FONT_MICRO: &[u8] = include_bytes!("../assets/fonts/Silkscreen-Regular.ttf");
const ICON_PNG_256: &[u8] = include_bytes!("../assets/undertale-overed.png");
const APP_ID: &str = "undertale-overed-installer";

/// Pixel-exact 16x16 Undertale soul heart bitmap (`spr_heart`).
const HEART_BITMAP_16X16: [u16; 16] = [
    0b0011_0000_0000_1100,
    0b0111_1100_0011_1110,
    0b1111_1110_0111_1111,
    0b1111_1110_0111_1111,
    0b1111_1111_1111_1111,
    0b1111_1111_1111_1111,
    0b1111_1111_1111_1111,
    0b1111_1111_1111_1111,
    0b1111_1111_1111_1111,
    0b1111_1111_1111_1111,
    0b0011_1111_1111_1100,
    0b0011_1111_1111_1100,
    0b0000_1111_1111_0000,
    0b0000_1111_1111_0000,
    0b0000_0011_1100_0000,
    0b0000_0011_1100_0000,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallMode {
    DirectPatch,
    GmloaderOverlay,
}

enum UiEvent {
    Log(String),
    Inspection(Result<InstallInspection, String>),
    ActionDone(Result<InstallInspection, String>),
    PickedGameFolder(Option<PathBuf>),
    PickedPatchFile(Option<PathBuf>),
    PickedZipFile(Option<PathBuf>),
    PickedLocalizationFile(Option<PathBuf>),
    PickedSoundtrackDir(Option<PathBuf>),
}

pub fn build_pixel_fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "pixel_regular".to_owned(),
        FontData::from_static(FONT_PIXEL_REGULAR),
    );
    fonts.font_data.insert(
        "pixel_bold".to_owned(),
        FontData::from_static(FONT_PIXEL_BOLD),
    );
    fonts
        .font_data
        .insert("micro".to_owned(), FontData::from_static(FONT_MICRO));

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "pixel_regular".to_owned());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "pixel_regular".to_owned());
    fonts.families.insert(
        FontFamily::Name("pixel_bold".into()),
        vec!["pixel_bold".to_owned(), "pixel_regular".to_owned()],
    );
    fonts.families.insert(
        FontFamily::Name("micro".into()),
        vec!["micro".to_owned(), "pixel_regular".to_owned()],
    );

    fonts
}

pub fn make_heart_window_icon() -> IconData {
    const GRID: usize = 16;
    const SCALE: usize = 4;
    const SIZE: usize = GRID * SCALE;
    let mut rgba = vec![0u8; SIZE * SIZE * 4];

    for (by, row_bits) in HEART_BITMAP_16X16.iter().enumerate() {
        for bx in 0..GRID {
            if (row_bits >> (GRID - 1 - bx)) & 1 == 1 {
                for dy in 0..SCALE {
                    for dx in 0..SCALE {
                        let px = bx * SCALE + dx;
                        let py = by * SCALE + dy;
                        let idx = (py * SIZE + px) * 4;
                        rgba[idx] = 0xFF;
                        rgba[idx + 1] = 0x00;
                        rgba[idx + 2] = 0x00;
                        rgba[idx + 3] = 0xFF;
                    }
                }
            }
        }
    }

    IconData {
        rgba,
        width: SIZE as u32,
        height: SIZE as u32,
    }
}

fn font_pixel(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

fn font_pixel_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("pixel_bold".into()))
}

fn font_micro(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("micro".into()))
}

fn configure_ui_style(ctx: &egui::Context) {
    ctx.set_fonts(build_pixel_fonts());

    let mut style = (*ctx.style()).clone();
    style.animation_time = 0.0;

    style.text_styles.insert(TextStyle::Body, font_pixel(16.0));
    style.text_styles.insert(TextStyle::Button, font_pixel(16.0));
    style.text_styles.insert(TextStyle::Small, font_pixel(14.0));
    style
        .text_styles
        .insert(TextStyle::Monospace, font_pixel(14.0));
    style
        .text_styles
        .insert(TextStyle::Heading, font_pixel_bold(22.0));

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = PALETTE_GROUND;
    visuals.window_fill = PALETTE_GROUND;
    visuals.extreme_bg_color = PALETTE_GROUND;
    visuals.faint_bg_color = PALETTE_GROUND;
    visuals.code_bg_color = PALETTE_GROUND;
    visuals.window_rounding = Rounding::ZERO;
    visuals.menu_rounding = Rounding::ZERO;
    visuals.window_shadow = egui::epaint::Shadow::NONE;
    visuals.popup_shadow = egui::epaint::Shadow::NONE;
    visuals.window_stroke = Stroke::new(4.0_f32, PALETTE_INK);
    visuals.selection.bg_fill = PALETTE_STONE;
    visuals.selection.stroke = Stroke::new(2.0_f32, PALETTE_ACCENT);
    visuals.hyperlink_color = PALETTE_ACCENT;
    visuals.warn_fg_color = PALETTE_ACCENT;
    visuals.error_fg_color = PALETTE_CURSOR;

    let configure_widget =
        |w: &mut egui::style::WidgetVisuals, border_color: Color32, text_color: Color32| {
            w.bg_fill = PALETTE_GROUND;
            w.weak_bg_fill = PALETTE_GROUND;
            w.bg_stroke = Stroke::new(2.0_f32, border_color);
            w.fg_stroke = Stroke::new(2.0_f32, text_color);
            w.rounding = Rounding::ZERO;
            w.expansion = 0.0;
        };

    configure_widget(&mut visuals.widgets.noninteractive, PALETTE_RULE_DARK, PALETTE_INK);
    configure_widget(&mut visuals.widgets.inactive, PALETTE_INK, PALETTE_INK);
    configure_widget(&mut visuals.widgets.hovered, PALETTE_ACCENT, PALETTE_ACCENT);
    configure_widget(&mut visuals.widgets.active, PALETTE_ACCENT, PALETTE_ACCENT);
    configure_widget(&mut visuals.widgets.open, PALETTE_ACCENT, PALETTE_ACCENT);

    style.visuals = visuals;
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(12.0, 7.0);
    ctx.set_style(style);
}

fn draw_pixel_heart(painter: &egui::Painter, top_left: Pos2, px_size: f32) {
    for (y, row_bits) in HEART_BITMAP_16X16.iter().enumerate() {
        for x in 0..16usize {
            if (row_bits >> (15 - x)) & 1 == 1 {
                let p = Pos2::new(
                    top_left.x + x as f32 * px_size,
                    top_left.y + y as f32 * px_size,
                );
                painter.rect_filled(
                    Rect::from_min_size(p, Vec2::splat(px_size)),
                    Rounding::ZERO,
                    PALETTE_CURSOR,
                );
            }
        }
    }
}

fn draw_stone_divider(ui: &mut egui::Ui) {
    let width = ui.available_width().max(64.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 8.0), Sense::hover());
    let p = ui.painter();

    p.rect_filled(
        Rect::from_min_size(rect.min, Vec2::new(width, 2.0)),
        Rounding::ZERO,
        PALETTE_STONE,
    );
    p.rect_filled(
        Rect::from_min_size(Pos2::new(rect.min.x, rect.min.y + 2.0), Vec2::new(width, 4.0)),
        Rounding::ZERO,
        PALETTE_STONE_DARK,
    );

    let mut x = rect.min.x;
    while x < rect.max.x {
        let block_w = 24.0_f32.min(rect.max.x - x);
        p.rect_filled(
            Rect::from_min_size(Pos2::new(x, rect.min.y + 2.0), Vec2::new(block_w, 4.0)),
            Rounding::ZERO,
            PALETTE_STONE_MID,
        );
        x += 32.0;
    }

    p.rect_filled(
        Rect::from_min_size(Pos2::new(rect.min.x, rect.min.y + 6.0), Vec2::new(width, 2.0)),
        Rounding::ZERO,
        PALETTE_STONE,
    );
}

fn draw_status_tag(ui: &mut egui::Ui, label: &str, color: Color32) {
    egui::Frame::none()
        .fill(PALETTE_GROUND)
        .stroke(Stroke::new(2.0_f32, color))
        .rounding(Rounding::ZERO)
        .inner_margin(egui::Margin::symmetric(8.0, 4.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                let (sq_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().rect_filled(sq_rect, Rounding::ZERO, color);
                ui.label(
                    egui::RichText::new(label)
                        .font(font_micro(11.0))
                        .color(color),
                );
            });
        });
}

fn draw_dark_rule(ui: &mut egui::Ui) {
    let width = ui.available_width().max(32.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 2.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, Rounding::ZERO, PALETTE_RULE_DARK);
}

fn mode_choice_button(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    let font = if selected {
        font_pixel_bold(18.0)
    } else {
        font_pixel(18.0)
    };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), PALETTE_INK);
    let desired = Vec2::new(galley.size().x + 34.0, galley.size().y.max(20.0) + 10.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());

    let active = selected || resp.hovered();
    let text_color = if active { PALETTE_ACCENT } else { PALETTE_INK };
    let draw_font = if active { font_pixel_bold(18.0) } else { font };
    let y_shift = if resp.is_pointer_button_down_on() {
        2.0
    } else {
        0.0
    };

    if resp.has_focus() {
        ui.painter()
            .rect_stroke(rect, Rounding::ZERO, Stroke::new(2.0_f32, PALETTE_ACCENT));
    }

    if active {
        let heart_top = Pos2::new(rect.min.x + 6.0, rect.center().y - 8.0 + y_shift);
        draw_pixel_heart(ui.painter(), heart_top, 1.0);
    }

    let text_galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), draw_font, text_color);
    let text_pos = Pos2::new(
        rect.min.x + 26.0,
        rect.center().y - text_galley.size().y * 0.5 + y_shift,
    );
    ui.painter().galley(text_pos, text_galley, text_color);

    resp
}

fn primary_button(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
    let font = font_pixel_bold(17.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), PALETTE_ACCENT);
    let desired = Vec2::new(galley.size().x + 28.0, galley.size().y + 16.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);

    let (fill, border, fg) = if !enabled {
        (PALETTE_GROUND, PALETTE_RULE_DARK, PALETTE_INK_SOFT)
    } else if resp.hovered() {
        (PALETTE_ACCENT, PALETTE_ACCENT, PALETTE_GROUND)
    } else {
        (PALETTE_GROUND, PALETTE_ACCENT, PALETTE_ACCENT)
    };

    ui.painter().rect_filled(rect, Rounding::ZERO, fill);
    ui.painter()
        .rect_stroke(rect, Rounding::ZERO, Stroke::new(2.0_f32, border));
    if resp.has_focus() {
        ui.painter()
            .rect_stroke(rect.expand(3.0), Rounding::ZERO, Stroke::new(2.0_f32, PALETTE_INK));
    }

    let y_shift = if enabled && resp.is_pointer_button_down_on() {
        2.0
    } else {
        0.0
    };
    let draw_galley = ui.painter().layout_no_wrap(label.to_owned(), font, fg);
    let text_pos = Pos2::new(
        rect.center().x - draw_galley.size().x * 0.5,
        rect.center().y - draw_galley.size().y * 0.5 + y_shift,
    );
    ui.painter().galley(text_pos, draw_galley, fg);

    resp
}

fn secondary_button(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
    let font = font_pixel(16.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), PALETTE_INK);
    let desired = Vec2::new(galley.size().x + 24.0, galley.size().y + 16.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);

    let (border, fg) = if !enabled {
        (PALETTE_RULE_DARK, PALETTE_INK_SOFT)
    } else if resp.hovered() {
        (PALETTE_ACCENT, PALETTE_ACCENT)
    } else {
        (PALETTE_INK, PALETTE_INK)
    };

    ui.painter().rect_filled(rect, Rounding::ZERO, PALETTE_GROUND);
    ui.painter()
        .rect_stroke(rect, Rounding::ZERO, Stroke::new(2.0_f32, border));
    if resp.has_focus() {
        ui.painter()
            .rect_stroke(rect.expand(3.0), Rounding::ZERO, Stroke::new(2.0_f32, PALETTE_ACCENT));
    }

    let y_shift = if enabled && resp.is_pointer_button_down_on() {
        2.0
    } else {
        0.0
    };
    let draw_galley = ui.painter().layout_no_wrap(label.to_owned(), font, fg);
    let text_pos = Pos2::new(
        rect.center().x - draw_galley.size().x * 0.5,
        rect.center().y - draw_galley.size().y * 0.5 + y_shift,
    );
    ui.painter().galley(text_pos, draw_galley, fg);

    resp
}

pub struct InstallerApp {
    detected: Vec<UndertaleInstall>,
    selected_detected_idx: usize,
    game_dir_text: String,
    mode: InstallMode,
    set_autogamestart_false: bool,
    install_sdl3_proxy: bool,
    force_reinstall: bool,
    custom_patch_path: Option<PathBuf>,
    custom_zip_path: Option<PathBuf>,
    localization_path: Option<PathBuf>,
    soundtrack_dir: Option<PathBuf>,
    soundtrack_preview: Option<String>,
    inspection: Option<InstallInspection>,
    last_error: Option<String>,
    logs: Vec<String>,
    manifest: PatchManifest,
    busy: bool,
    rx: Option<Receiver<UiEvent>>,
}

fn summarize_soundtrack_dir(dir: &PathBuf) -> Result<String, String> {
    crate::soundtrack::inspect_soundtrack_dir(dir)
        .map(|plan| {
            let mew_note = if plan.has_mewmew {
                "includes Mad Mew Mew"
            } else {
                "Mad Mew Mew not in album; using fallback"
            };
            format!(
                "Matched {} tracks from {} ({mew_note}).",
                plan.matched_game_tracks, plan.album_name
            )
        })
        .map_err(|e| format!("{e:#}"))
}

impl InstallerApp {
    pub fn new(initial_game_dir: Option<PathBuf>, initial_soundtrack_dir: Option<PathBuf>) -> Self {
        let detected = detect_undertale_installs();
        let game_dir_text = initial_game_dir
            .or_else(|| detected.first().map(|d| d.path.clone()))
            .map(|p| p.display().to_string())
            .unwrap_or_default();

        let manifest = load_default_manifest();
        let mut logs = Vec::new();
        if detected.is_empty() {
            logs.push("No Undertale Steam folder found automatically. Use Browse to pick your Undertale folder.".to_string());
        } else {
            logs.push(format!(
                "Detected {} Undertale Steam folder(s).",
                detected.len()
            ));
        }

        let mut soundtrack_preview = None;
        let mut last_error = None;
        let soundtrack_dir = if let Some(dir) = initial_soundtrack_dir {
            match summarize_soundtrack_dir(&dir) {
                Ok(summary) => {
                    logs.push(summary.clone());
                    soundtrack_preview = Some(summary);
                    Some(dir)
                }
                Err(err) => {
                    last_error = Some(err);
                    None
                }
            }
        } else {
            None
        };

        let mut app = Self {
            detected,
            selected_detected_idx: 0,
            game_dir_text,
            mode: InstallMode::DirectPatch,
            set_autogamestart_false: cfg!(not(target_os = "windows")),
            install_sdl3_proxy: sdl3_proxy_available(),
            force_reinstall: false,
            custom_patch_path: None,
            custom_zip_path: None,
            localization_path: None,
            soundtrack_dir,
            soundtrack_preview,
            inspection: None,
            last_error,
            logs,
            manifest,
            busy: false,
            rx: None,
        };

        if !app.game_dir_text.is_empty() {
            app.trigger_inspect(None);
        }
        app
    }

    fn current_game_dir(&self) -> PathBuf {
        PathBuf::from(self.game_dir_text.trim())
    }

    fn current_save_dir(&self) -> Option<PathBuf> {
        let dir = self.current_game_dir();
        if let Some(found) = self.detected.iter().find(|d| d.path == dir) {
            return found.save_dir.clone();
        }
        let steam_root = infer_steam_root(&dir);
        detect_save_dir(steam_root.as_deref(), &dir)
    }

    fn trigger_rescan(&mut self) {
        self.detected = detect_undertale_installs();
        if let Some(first) = self.detected.first() {
            self.selected_detected_idx = 0;
            self.game_dir_text = first.path.display().to_string();
            self.logs.push(format!(
                "Re-scan found {} Undertale installation(s).",
                self.detected.len()
            ));
            self.trigger_inspect(None);
        } else {
            self.inspection = None;
            self.logs
                .push("Re-scan did not find any Undertale Steam installation.".to_string());
        }
    }

    fn trigger_inspect(&mut self, ctx: Option<&egui::Context>) {
        let game_dir = self.current_game_dir();
        if game_dir.as_os_str().is_empty() {
            self.inspection = None;
            return;
        }
        let manifest = self.manifest.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        self.last_error = None;
        let ctx_clone = ctx.cloned();

        thread::spawn(move || {
            let res = inspect_install_state(&game_dir, &manifest).map_err(|e| format!("{e:#}"));
            let _ = tx.send(UiEvent::Inspection(res));
            if let Some(c) = ctx_clone {
                c.request_repaint();
            }
        });
    }

    fn trigger_install(&mut self, ctx: &egui::Context) {
        let game_dir = self.current_game_dir();
        if game_dir.as_os_str().is_empty() {
            self.last_error = Some("Select an Undertale folder first.".to_string());
            return;
        }

        let mode = self.mode;
        let force = self.force_reinstall;
        let set_autogamestart_false = self.set_autogamestart_false;
        let want_sdl3_proxy = self.install_sdl3_proxy;
        let custom_patch = self.custom_patch_path.clone();
        let custom_zip = self.custom_zip_path.clone();
        let localization = self.localization_path.clone();
        let soundtrack = self.soundtrack_dir.clone();
        let default_manifest = self.manifest.clone();

        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        self.last_error = None;
        let ctx_clone = ctx.clone();

        thread::spawn(move || {
            let mut log = |msg: &str| {
                let _ = tx.send(UiEvent::Log(msg.to_string()));
                ctx_clone.request_repaint();
            };

            let mut used_manifest = default_manifest.clone();
            let res: Result<InstallInspection> = match mode {
                InstallMode::DirectPatch => {
                    resolve_patch(custom_patch.as_deref(), None).and_then(|(payload, manifest)| {
                        used_manifest = manifest.clone();
                        log(&format!("Using {}.", payload.source_label));
                        install_direct_patch(
                            &game_dir,
                            &payload.bytes,
                            &manifest,
                            localization.as_deref(),
                            force,
                            &mut log,
                        )
                    })
                }
                InstallMode::GmloaderOverlay => {
                    resolve_gmloader_zip(custom_zip.as_deref()).and_then(|payload| {
                        log(&format!("Using {}.", payload.source_label));
                        install_gmloader_overlay(
                            &game_dir,
                            &payload.bytes,
                            &default_manifest,
                            set_autogamestart_false,
                            &mut log,
                        )
                    })
                }
            };

            let res = res.and_then(|mut insp| {
                let mut changed = false;
                if let Some(ost_dir) = &soundtrack {
                    crate::soundtrack::install_soundtrack(
                        &game_dir,
                        ost_dir,
                        crate::soundtrack::DEFAULT_VORBIS_QUALITY,
                        &mut log,
                    )?;
                    changed = true;
                }
                if want_sdl3_proxy {
                    if let Some(dll_payload) = resolve_sdl3_xinput_dll() {
                        install_sdl3_proxy(
                            &game_dir,
                            &dll_payload.bytes,
                            INPUT_FUSION_INI_BYTES,
                            INPUT_FUSION_LICENSE_BYTES,
                            &mut log,
                        )?;
                        changed = true;
                    }
                }
                if changed {
                    insp = inspect_install_state(&game_dir, &used_manifest)?;
                }
                Ok(insp)
            });

            let _ = tx.send(UiEvent::ActionDone(res.map_err(|e| format!("{e:#}"))));
            ctx_clone.request_repaint();
        });
    }

    fn trigger_uninstall(&mut self, ctx: &egui::Context) {
        let game_dir = self.current_game_dir();
        if game_dir.as_os_str().is_empty() {
            self.last_error = Some("Select an Undertale folder first.".to_string());
            return;
        }

        let manifest = self.manifest.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        self.last_error = None;
        let ctx_clone = ctx.clone();

        thread::spawn(move || {
            let mut log = |msg: &str| {
                let _ = tx.send(UiEvent::Log(msg.to_string()));
                ctx_clone.request_repaint();
            };
            let res =
                uninstall_mod(&game_dir, &manifest, &mut log).map_err(|e| format!("{e:#}"));
            let _ = tx.send(UiEvent::ActionDone(res));
            ctx_clone.request_repaint();
        });
    }

    fn trigger_pick_folder(&mut self, ctx: &egui::Context) {
        let start_dir = self.current_game_dir();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        let ctx_clone = ctx.clone();

        thread::spawn(move || {
            let mut dialog = rfd::FileDialog::new().set_title("Select Undertale Folder");
            if start_dir.is_dir() {
                dialog = dialog.set_directory(&start_dir);
            }
            let picked = dialog.pick_folder();
            let _ = tx.send(UiEvent::PickedGameFolder(picked));
            ctx_clone.request_repaint();
        });
    }

    fn trigger_pick_patch(&mut self, ctx: &egui::Context) {
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        let ctx_clone = ctx.clone();

        thread::spawn(move || {
            let picked = rfd::FileDialog::new()
                .set_title("Select bsdiff Patch")
                .add_filter("bsdiff patch", &["bsdiff", "patch"])
                .pick_file();
            let _ = tx.send(UiEvent::PickedPatchFile(picked));
            ctx_clone.request_repaint();
        });
    }

    fn trigger_pick_zip(&mut self, ctx: &egui::Context) {
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        let ctx_clone = ctx.clone();

        thread::spawn(move || {
            let picked = rfd::FileDialog::new()
                .set_title("Select GMLoader Mod Archive")
                .add_filter("ZIP archive", &["zip"])
                .pick_file();
            let _ = tx.send(UiEvent::PickedZipFile(picked));
            ctx_clone.request_repaint();
        });
    }

    fn trigger_pick_localization(&mut self, ctx: &egui::Context) {
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        let ctx_clone = ctx.clone();

        thread::spawn(move || {
            let picked = rfd::FileDialog::new()
                .set_title("Select Localization data.win")
                .add_filter("GameMaker data.win", &["win"])
                .pick_file();
            let _ = tx.send(UiEvent::PickedLocalizationFile(picked));
            ctx_clone.request_repaint();
        });
    }

    fn trigger_pick_soundtrack(&mut self, ctx: &egui::Context) {
        let start_dir = self
            .soundtrack_dir
            .clone()
            .or_else(|| {
                crate::soundtrack::detect_soundtrack_dirs(Some(&self.current_game_dir()))
                    .into_iter()
                    .next()
            })
            .or_else(dirs::audio_dir);
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        let ctx_clone = ctx.clone();

        thread::spawn(move || {
            let mut dialog = rfd::FileDialog::new().set_title("Select Soundtrack Folder (FLAC / OST)");
            if let Some(dir) = start_dir.filter(|d| d.is_dir()) {
                dialog = dialog.set_directory(&dir);
            }
            let picked = dialog.pick_folder();
            let _ = tx.send(UiEvent::PickedSoundtrackDir(picked));
            ctx_clone.request_repaint();
        });
    }

    fn trigger_soundtrack_only(&mut self, ctx: &egui::Context) {
        let game_dir = self.current_game_dir();
        if game_dir.as_os_str().is_empty() {
            self.last_error = Some("Select an Undertale folder first.".to_string());
            return;
        }
        let Some(ost_dir) = self.soundtrack_dir.clone() else {
            self.last_error = Some("Select a soundtrack album folder first.".to_string());
            return;
        };
        let manifest = self.manifest.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        self.last_error = None;
        let ctx_clone = ctx.clone();

        thread::spawn(move || {
            let mut log = |msg: &str| {
                let _ = tx.send(UiEvent::Log(msg.to_string()));
                ctx_clone.request_repaint();
            };
            let res = crate::soundtrack::install_soundtrack(
                &game_dir,
                &ost_dir,
                crate::soundtrack::DEFAULT_VORBIS_QUALITY,
                &mut log,
            )
            .and_then(|_| inspect_install_state(&game_dir, &manifest));
            let _ = tx.send(UiEvent::ActionDone(res.map_err(|e| format!("{e:#}"))));
            ctx_clone.request_repaint();
        });
    }

    fn poll_worker(&mut self, ctx: &egui::Context) {
        let mut events = Vec::new();
        if let Some(rx) = &self.rx {
            while let Ok(ev) = rx.try_recv() {
                events.push(ev);
            }
        }

        let mut finish_worker = false;
        let mut reinspect = false;
        for ev in events {
            match ev {
                UiEvent::Log(msg) => self.logs.push(msg),
                UiEvent::Inspection(res) => {
                    finish_worker = true;
                    match res {
                        Ok(insp) => {
                            self.inspection = Some(insp);
                            self.last_error = None;
                        }
                        Err(err) => {
                            self.inspection = None;
                            self.last_error = Some(err);
                        }
                    }
                }
                UiEvent::ActionDone(res) => {
                    finish_worker = true;
                    match res {
                        Ok(insp) => {
                            self.inspection = Some(insp);
                            self.last_error = None;
                        }
                        Err(err) => {
                            self.logs.push(format!("Error: {err}"));
                            self.last_error = Some(err);
                        }
                    }
                }
                UiEvent::PickedGameFolder(opt) => {
                    finish_worker = true;
                    if let Some(path) = opt {
                        self.game_dir_text = path.display().to_string();
                        self.logs
                            .push(format!("Selected folder: {}", path.display()));
                        reinspect = true;
                    }
                }
                UiEvent::PickedPatchFile(opt) => {
                    finish_worker = true;
                    if let Some(path) = opt {
                        self.logs.push(format!("Selected patch: {}", path.display()));
                        self.custom_patch_path = Some(path);
                    }
                }
                UiEvent::PickedZipFile(opt) => {
                    finish_worker = true;
                    if let Some(path) = opt {
                        self.logs
                            .push(format!("Selected GMLoader zip: {}", path.display()));
                        self.custom_zip_path = Some(path);
                    }
                }
                UiEvent::PickedLocalizationFile(opt) => {
                    finish_worker = true;
                    if let Some(path) = opt {
                        match crate::localize::validate_localization_file(&path) {
                            Ok(()) => {
                                self.logs.push(format!(
                                    "Selected localization: {}",
                                    path.display()
                                ));
                                self.localization_path = Some(path);
                                self.last_error = None;
                            }
                            Err(err) => {
                                let msg = format!("{err:#}");
                                self.logs.push(format!("Localization error: {msg}"));
                                self.last_error = Some(msg);
                            }
                        }
                    }
                }
                UiEvent::PickedSoundtrackDir(opt) => {
                    finish_worker = true;
                    if let Some(path) = opt {
                        match summarize_soundtrack_dir(&path) {
                            Ok(summary) => {
                                self.logs.push(summary.clone());
                                self.soundtrack_preview = Some(summary);
                                self.soundtrack_dir = Some(path);
                                self.last_error = None;
                            }
                            Err(err) => {
                                self.logs.push(format!("Soundtrack error: {err}"));
                                self.last_error = Some(err);
                            }
                        }
                    }
                }
            }
        }

        if finish_worker {
            self.busy = false;
            self.rx = None;
        }
        if reinspect {
            self.trigger_inspect(Some(ctx));
        }
    }
}

impl eframe::App for InstallerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_worker(ctx);

        let platform_tag = if cfg!(target_os = "linux") {
            concat!("V", env!("CARGO_PKG_VERSION"), " · PROTON READY")
        } else {
            concat!("V", env!("CARGO_PKG_VERSION"), " · DIRECT PATCH")
        };

        egui::TopBottomPanel::top("header")
            .show_separator_line(false)
            .frame(
                egui::Frame::none()
                    .fill(PALETTE_GROUND)
                    .inner_margin(egui::Margin {
                        left: 20.0,
                        right: 20.0,
                        top: 14.0,
                        bottom: 4.0,
                    }),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.horizontal_wrapped(|ui| {
                    let (heart_rect, _) =
                        ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    draw_pixel_heart(ui.painter(), heart_rect.min, 1.0);
                    ui.label(
                        egui::RichText::new("Undertale Overed Installer")
                            .font(font_pixel_bold(22.0))
                            .color(PALETTE_INK),
                    );
                    ui.label(
                        egui::RichText::new(platform_tag)
                            .font(font_micro(11.0))
                            .color(PALETTE_INK_SOFT),
                    );
                });
                draw_stone_divider(ui);
            });

        egui::TopBottomPanel::bottom("footer")
            .show_separator_line(false)
            .frame(
                egui::Frame::none()
                    .fill(PALETTE_GROUND)
                    .inner_margin(egui::Margin {
                        left: 20.0,
                        right: 20.0,
                        top: 4.0,
                        bottom: 10.0,
                    }),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                draw_dark_rule(ui);
                ui.vertical_centered(|ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(concat!(
                                "UNDERTALE OVERED V",
                                env!("CARGO_PKG_VERSION"),
                                " · PC STEAM V1.08"
                            ))
                                .font(font_micro(10.0))
                                .color(PALETTE_INK_SOFT),
                        )
                        .wrap(),
                    );
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(PALETTE_GROUND)
                    .inner_margin(egui::Margin::symmetric(20.0, 10.0)),
            )
            .show(ctx, |ui| {
                let outer_w = ui.available_width();
                let row_w = (outer_w - 14.0).max(200.0);

                egui::ScrollArea::vertical()
                    .id_salt("main_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(row_w);
                        ui.set_max_width(row_w);
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                        ui.spacing_mut().item_spacing.y = 10.0;

                        // Multi-install selector (shown when more than one Steam library/depot is detected)
                        if self.detected.len() > 1 {
                            ui.allocate_ui_with_layout(
                                Vec2::new(row_w, 30.0),
                                Layout::left_to_right(Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new("STEAM:")
                                            .font(font_micro(11.0))
                                            .color(PALETTE_INK_SOFT),
                                    );
                                    let current_label = self
                                        .detected
                                        .get(self.selected_detected_idx)
                                        .map(|d| {
                                            format!(
                                                "{} ({})",
                                                d.path.display(),
                                                d.build_kind.label()
                                            )
                                        })
                                        .unwrap_or_default();

                                    egui::ComboBox::from_id_salt("detected_installs")
                                        .selected_text(current_label)
                                        .truncate()
                                        .width((ui.available_width() - 4.0).max(120.0))
                                        .show_ui(ui, |ui| {
                                            for (idx, item) in
                                                self.detected.clone().into_iter().enumerate()
                                            {
                                                let label = format!(
                                                    "{} ({})",
                                                    item.path.display(),
                                                    item.build_kind.label()
                                                );
                                                if ui
                                                    .selectable_value(
                                                        &mut self.selected_detected_idx,
                                                        idx,
                                                        label,
                                                    )
                                                    .clicked()
                                                {
                                                    self.game_dir_text =
                                                        item.path.display().to_string();
                                                    self.trigger_inspect(Some(ctx));
                                                }
                                            }
                                        });
                                },
                            );
                        }

                        // Game folder input + fixed right-hand action buttons
                        ui.allocate_ui_with_layout(
                            Vec2::new(row_w, 34.0),
                            Layout::right_to_left(Align::Center),
                            |ui| {
                                if ui
                                    .add_enabled(!self.busy, egui::Button::new("Check"))
                                    .clicked()
                                {
                                    self.trigger_inspect(Some(ctx));
                                }
                                if ui
                                    .add_enabled(!self.busy, egui::Button::new("Scan"))
                                    .clicked()
                                {
                                    self.trigger_rescan();
                                }
                                if ui
                                    .add_enabled(!self.busy, egui::Button::new("Browse"))
                                    .clicked()
                                {
                                    self.trigger_pick_folder(ctx);
                                }
                                let edit_w = (ui.available_width() - 4.0).max(80.0);
                                let edit = ui.add_enabled(
                                    !self.busy,
                                    egui::TextEdit::singleline(&mut self.game_dir_text)
                                        .desired_width(edit_w)
                                        .clip_text(true)
                                        .font(font_pixel(15.0))
                                        .hint_text("/path/to/Steam/steamapps/common/Undertale"),
                                );
                                if edit.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                                {
                                    self.trigger_inspect(Some(ctx));
                                }
                            },
                        );

                        // 4px white Undertale dialog status frame constrained inside row_w
                        let box_inner_w = (row_w - 40.0).max(160.0);
                        ui.allocate_ui(Vec2::new(row_w, 0.0), |ui| {
                            egui::Frame::none()
                                .fill(PALETTE_GROUND)
                                .stroke(Stroke::new(4.0_f32, PALETTE_INK))
                                .rounding(Rounding::ZERO)
                                .inner_margin(egui::Margin::symmetric(16.0, 14.0))
                                .show(ui, |ui| {
                                    ui.set_width(box_inner_w);
                                    ui.set_max_width(box_inner_w);
                                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);

                                    if self.busy {
                                        ui.horizontal(|ui| {
                                            ui.spinner();
                                            ui.label(
                                                egui::RichText::new("* Working...")
                                                    .font(font_pixel(17.0))
                                                    .color(PALETTE_ACCENT),
                                            );
                                        });
                                    } else if let Some(insp) = &self.inspection {
                                        let (tag_label, tag_color, line, note) = match insp.state {
                                            InstallState::VanillaReady => (
                                                "READY",
                                                PALETTE_OK,
                                                "* Vanilla data.win v1.08 verified. Ready to patch.",
                                                "Original file will be copied to data.win.vanilla.bak before patching.",
                                            ),
                                            InstallState::ModInstalled => {
                                                if let Some(loc_name) = &insp.installed_localization {
                                                    let _ = loc_name;
                                                    (
                                                        "PATCHED + LOC",
                                                        PALETTE_ACCENT,
                                                        "* Undertale Overed + localization is active.",
                                                        "Restore Vanilla anytime using your verified backup.",
                                                    )
                                                } else {
                                                    (
                                                        "PATCHED",
                                                        PALETTE_ACCENT,
                                                        "* Undertale Overed is active and verified.",
                                                        "Patched data.win matches this installer.",
                                                    )
                                                }
                                            }
                                            InstallState::ModifiedWithVanillaBackup => (
                                                "BACKUP FOUND",
                                                PALETTE_ACCENT,
                                                "* Modified data.win detected alongside a vanilla backup.",
                                                "Choose Reinstall or Restore Vanilla below.",
                                            ),
                                            InstallState::LinuxNativeDepot => (
                                                "WRONG DEPOT",
                                                PALETTE_CURSOR,
                                                "* Native Linux game.unx depot detected.",
                                                "In Steam: Undertale -> Properties -> Compatibility -> Force Proton to install Windows data.win.",
                                            ),
                                            InstallState::UnknownDataWin => (
                                                "UNRECOGNIZED",
                                                PALETTE_CURSOR,
                                                "* data.win does not match vanilla PC Steam v1.08.",
                                                "Verify game files in Steam first, then pick any localization file below to merge it.",
                                            ),
                                            InstallState::MissingDataWin => (
                                                "MISSING",
                                                PALETTE_CURSOR,
                                                "* data.win was not found in the selected folder.",
                                                "Pick your Undertale installation directory above.",
                                            ),
                                        };

                                        ui.horizontal_wrapped(|ui| {
                                            draw_status_tag(ui, tag_label, tag_color);
                                            if let Some(loc_name) = &insp.installed_localization {
                                                ui.label(
                                                    egui::RichText::new(loc_name)
                                                        .font(font_micro(10.0))
                                                        .color(PALETTE_ACCENT),
                                                );
                                            }
                                            if let Some(hash) = &insp.data_win_sha256 {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "SHA256 {}",
                                                        &hash[..16]
                                                    ))
                                                    .font(font_micro(10.0))
                                                    .color(PALETTE_INK_SOFT),
                                                );
                                            }
                                            if let Some(bak) = &insp.backup_path {
                                                let bak_name = bak
                                                    .file_name()
                                                    .and_then(|n| n.to_str())
                                                    .unwrap_or("present");
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "· BACKUP {bak_name}"
                                                    ))
                                                    .font(font_micro(10.0))
                                                    .color(PALETTE_OK),
                                                );
                                            }
                                            if let Some(ost) = &insp.installed_soundtrack {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "· OST {} ({})",
                                                        ost.album_name, ost.replaced_count
                                                    ))
                                                    .font(font_micro(10.0))
                                                    .color(PALETTE_ACCENT),
                                                );
                                            }
                                            if insp.has_sdl3_proxy {
                                                ui.label(
                                                    egui::RichText::new("· SDL3 PAD")
                                                        .font(font_micro(10.0))
                                                        .color(PALETTE_OK),
                                                );
                                            }
                                        });

                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(line)
                                                    .font(font_pixel_bold(17.0))
                                                    .color(tag_color),
                                            )
                                            .wrap(),
                                        );
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(note)
                                                    .font(font_pixel(14.0))
                                                    .color(PALETTE_INK_SOFT),
                                            )
                                            .wrap(),
                                        );
                                    } else {
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(
                                                    "* Select an Undertale folder to begin.",
                                                )
                                                .font(font_pixel(16.0))
                                                .color(PALETTE_INK_SOFT),
                                            )
                                            .wrap(),
                                        );
                                    }

                                    if let Some(err) = &self.last_error {
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(format!("* ERROR: {err}"))
                                                    .font(font_pixel(14.0))
                                                    .color(PALETTE_CURSOR),
                                            )
                                            .wrap(),
                                        );
                                    }
                                });
                        });

                        // Mode selector (wraps cleanly on narrow windows)
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 16.0;
                            if mode_choice_button(
                                ui,
                                "Direct Patch",
                                self.mode == InstallMode::DirectPatch,
                            )
                            .clicked()
                            {
                                self.mode = InstallMode::DirectPatch;
                            }
                            if mode_choice_button(
                                ui,
                                "GMLoader Overlay",
                                self.mode == InstallMode::GmloaderOverlay,
                            )
                            .clicked()
                            {
                                self.mode = InstallMode::GmloaderOverlay;
                            }
                        });

                        let payload_hint = match self.mode {
                            InstallMode::DirectPatch => {
                                patch_available_hint(self.custom_patch_path.as_deref())
                            }
                            InstallMode::GmloaderOverlay => {
                                gmloader_zip_available_hint(self.custom_zip_path.as_deref())
                            }
                        };

                        match self.mode {
                            InstallMode::DirectPatch => {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(
                                            "* Patches data.win directly (no Wine or GMLoader needed on Linux or macOS).",
                                        )
                                        .font(font_pixel(14.0))
                                        .color(PALETTE_INK_SOFT),
                                    )
                                    .wrap(),
                                );

                                // Optional localization file row
                                let loc_display = self
                                    .localization_path
                                    .as_ref()
                                    .map(|p| {
                                        let fname = p
                                            .file_name()
                                            .and_then(|n| n.to_str())
                                            .unwrap_or("data.win");
                                        if fname.eq_ignore_ascii_case("data.win") {
                                            if let Some(parent) = p
                                                .parent()
                                                .and_then(|d| d.file_name())
                                                .and_then(|n| n.to_str())
                                            {
                                                return format!("{parent}/{fname}");
                                            }
                                        }
                                        fname.to_string()
                                    })
                                    .unwrap_or_else(|| "None (Default EN/JA)".to_string());

                                ui.allocate_ui_with_layout(
                                    Vec2::new(row_w, 30.0),
                                    Layout::right_to_left(Align::Center),
                                    |ui| {
                                        if self.localization_path.is_some()
                                            && ui.add_enabled(!self.busy, egui::Button::new("Clear")).clicked()
                                        {
                                            self.localization_path = None;
                                        }
                                        if ui
                                            .add_enabled(!self.busy, egui::Button::new("Choose..."))
                                            .clicked()
                                        {
                                            self.trigger_pick_localization(ctx);
                                        }
                                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                            ui.label(
                                                egui::RichText::new("LOC:")
                                                    .font(font_micro(10.0))
                                                    .color(PALETTE_INK_SOFT),
                                            );
                                            let loc_color = if self.localization_path.is_some() {
                                                PALETTE_ACCENT
                                            } else {
                                                PALETTE_INK_SOFT
                                            };
                                            let mut lbl = ui.add(
                                                egui::Label::new(
                                                    egui::RichText::new(&loc_display)
                                                        .font(font_pixel(14.0))
                                                        .color(loc_color),
                                                )
                                                .truncate(),
                                            );
                                            if let Some(p) = &self.localization_path {
                                                lbl = lbl.on_hover_text(p.display().to_string());
                                            }
                                            let _ = lbl;
                                        });
                                    },
                                );

                                if self.localization_path.is_some() {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(format!(
                                                "* Combines translated text, fonts, and sprites from {loc_display} with Undertale Overed."
                                            ))
                                            .font(font_pixel(13.0))
                                            .color(PALETTE_ACCENT),
                                        )
                                        .wrap(),
                                    );
                                }
                            }
                            InstallMode::GmloaderOverlay => {
                                ui.checkbox(
                                    &mut self.set_autogamestart_false,
                                    "Set AutoGameStart=false in GMLoader.ini (recommended on Linux/Steam Deck)",
                                );
                            }
                        }

                        // Optional FLAC/audio soundtrack album row (supported in both install modes)
                        let ost_display = self
                            .soundtrack_dir
                            .as_ref()
                            .and_then(|p| p.file_name().and_then(|n| n.to_str()))
                            .map(str::to_string)
                            .unwrap_or_else(|| "None (Keep Original Music)".to_string());

                        ui.allocate_ui_with_layout(
                            Vec2::new(row_w, 30.0),
                            Layout::right_to_left(Align::Center),
                            |ui| {
                                if self.soundtrack_dir.is_some()
                                    && ui.add_enabled(!self.busy, egui::Button::new("Clear")).clicked()
                                {
                                    self.soundtrack_dir = None;
                                    self.soundtrack_preview = None;
                                }
                                if ui
                                    .add_enabled(!self.busy, egui::Button::new("Choose..."))
                                    .clicked()
                                {
                                    self.trigger_pick_soundtrack(ctx);
                                }
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    ui.label(
                                        egui::RichText::new("OST:")
                                            .font(font_micro(10.0))
                                            .color(PALETTE_INK_SOFT),
                                    );
                                    let ost_color = if self.soundtrack_dir.is_some() {
                                        PALETTE_ACCENT
                                    } else {
                                        PALETTE_INK_SOFT
                                    };
                                    let mut lbl = ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&ost_display)
                                                .font(font_pixel(14.0))
                                                .color(ost_color),
                                        )
                                        .truncate(),
                                    );
                                    if let Some(p) = &self.soundtrack_dir {
                                        lbl = lbl.on_hover_text(p.display().to_string());
                                    }
                                    let _ = lbl;
                                });
                            },
                        );

                        if let Some(summary) = &self.soundtrack_preview {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!("* {summary}"))
                                        .font(font_pixel(13.0))
                                        .color(PALETTE_ACCENT),
                                )
                                .wrap(),
                            );
                        }

                        if let Some(hint) = &payload_hint {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!("* {hint}"))
                                        .font(font_pixel(14.0))
                                        .color(PALETTE_OK),
                                )
                                .wrap(),
                            );
                        } else {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(
                                        "* No bundled payload found; open Advanced options to select an external .bsdiff or .zip.",
                                    )
                                    .font(font_pixel(14.0))
                                    .color(PALETTE_ACCENT),
                                )
                                .wrap(),
                            );
                        }

                        ui.collapsing("Advanced options", |ui| {
                            if sdl3_proxy_available() {
                                ui.checkbox(
                                    &mut self.install_sdl3_proxy,
                                    "Install SDL3 controller proxy (xinput1_3.dll via InputFusion)",
                                );
                            }
                            if self.mode == InstallMode::DirectPatch {
                                ui.checkbox(
                                    &mut self.force_reinstall,
                                    "Reinstall / re-patch using verified vanilla backup",
                                );
                                ui.horizontal_wrapped(|ui| {
                                    let label = self
                                        .custom_patch_path
                                        .as_ref()
                                        .map(|p| p.display().to_string())
                                        .unwrap_or_else(|| {
                                            "(using embedded/default patch)".to_string()
                                        });
                                    if ui
                                        .add_enabled(
                                            !self.busy,
                                            egui::Button::new("Choose .bsdiff..."),
                                        )
                                        .clicked()
                                    {
                                        self.trigger_pick_patch(ctx);
                                    }
                                    if self.custom_patch_path.is_some()
                                        && ui.button("Clear").clicked()
                                    {
                                        self.custom_patch_path = None;
                                    }
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(label)
                                                .font(font_pixel(13.0))
                                                .color(PALETTE_INK_SOFT),
                                        )
                                        .wrap(),
                                    );
                                });
                            } else {
                                ui.horizontal_wrapped(|ui| {
                                    let label = self
                                        .custom_zip_path
                                        .as_ref()
                                        .map(|p| p.display().to_string())
                                        .unwrap_or_else(|| {
                                            "(using embedded/default GMLoader zip)".to_string()
                                        });
                                    if ui
                                        .add_enabled(!self.busy, egui::Button::new("Choose .zip..."))
                                        .clicked()
                                    {
                                        self.trigger_pick_zip(ctx);
                                    }
                                    if self.custom_zip_path.is_some()
                                        && ui.button("Clear").clicked()
                                    {
                                        self.custom_zip_path = None;
                                    }
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(label)
                                                .font(font_pixel(13.0))
                                                .color(PALETTE_INK_SOFT),
                                        )
                                        .wrap(),
                                    );
                                });
                            }
                        });

                        // Primary action row
                        let can_install = !self.busy
                            && payload_hint.is_some()
                            && !self.game_dir_text.trim().is_empty()
                            && self.inspection.as_ref().is_some_and(|i| match self.mode {
                                InstallMode::DirectPatch => matches!(
                                    i.state,
                                    InstallState::VanillaReady
                                        | InstallState::ModifiedWithVanillaBackup
                                        | InstallState::ModInstalled
                                ),
                                InstallMode::GmloaderOverlay => true,
                            });

                        let can_uninstall = !self.busy
                            && self
                                .inspection
                                .as_ref()
                                .is_some_and(|i| {
                                    i.backup_path.is_some()
                                        || i.installed_soundtrack.is_some()
                                        || i.has_managed_sdl3_proxy
                                });

                        let can_replace_music = !self.busy
                            && self.soundtrack_dir.is_some()
                            && !self.game_dir_text.trim().is_empty();

                        let install_label = match (
                            self.mode,
                            self.inspection.as_ref().map(|i| i.state),
                            self.localization_path.is_some(),
                        ) {
                            (InstallMode::DirectPatch, Some(InstallState::ModInstalled), true) => {
                                "Reinstall with Localization"
                            }
                            (
                                InstallMode::DirectPatch,
                                Some(InstallState::ModifiedWithVanillaBackup),
                                true,
                            ) => "Update with Localization",
                            (InstallMode::DirectPatch, _, true) => "Install with Localization",
                            (InstallMode::DirectPatch, Some(InstallState::ModInstalled), false) => {
                                "Reinstall Mod"
                            }
                            (
                                InstallMode::DirectPatch,
                                Some(InstallState::ModifiedWithVanillaBackup),
                                false,
                            ) => "Update Mod",
                            (InstallMode::DirectPatch, _, false) => "Install Mod",
                            (InstallMode::GmloaderOverlay, _, _) => "Extract Overlay",
                        };

                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 14.0;
                            if primary_button(ui, install_label, can_install).clicked() {
                                if self.inspection.as_ref().is_some_and(|i| {
                                    matches!(
                                        i.state,
                                        InstallState::ModInstalled
                                            | InstallState::ModifiedWithVanillaBackup
                                    )
                                }) {
                                    self.force_reinstall = true;
                                }
                                self.trigger_install(ctx);
                            }

                            if self.soundtrack_dir.is_some()
                                && secondary_button(ui, "Replace Music", can_replace_music).clicked()
                            {
                                self.trigger_soundtrack_only(ctx);
                            }

                            if secondary_button(ui, "Restore Vanilla", can_uninstall).clicked() {
                                self.trigger_uninstall(ctx);
                            }
                        });

                        // Save & config path row with fixed right-aligned Copy button
                        if let Some(save_dir) = self.current_save_dir() {
                            let path_str = save_dir.display().to_string();
                            ui.allocate_ui_with_layout(
                                Vec2::new(row_w, 26.0),
                                Layout::right_to_left(Align::Center),
                                |ui| {
                                    if ui.small_button("Copy").clicked() {
                                        ctx.copy_text(path_str.clone());
                                        self.logs.push(
                                            "Copied save folder path to clipboard.".to_string(),
                                        );
                                    }
                                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                        ui.label(
                                            egui::RichText::new("SAVES:")
                                                .font(font_micro(10.0))
                                                .color(PALETTE_INK_SOFT),
                                        );
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(&path_str)
                                                    .font(font_pixel(13.0))
                                                    .color(PALETTE_INK),
                                            )
                                            .truncate(),
                                        )
                                        .on_hover_text(&path_str);
                                    });
                                },
                            );
                        }

                        #[cfg(target_os = "linux")]
                        {
                            let launch_opt = crate::patch::LINUX_DLL_OVERRIDE_LAUNCH_OPT;
                            ui.allocate_ui_with_layout(
                                Vec2::new(row_w, 26.0),
                                Layout::right_to_left(Align::Center),
                                |ui| {
                                    if ui.small_button("Copy").clicked() {
                                        ctx.copy_text(launch_opt.to_string());
                                        self.logs.push(
                                            "Copied Steam Launch Options to clipboard.".to_string(),
                                        );
                                    }
                                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                        ui.label(
                                            egui::RichText::new("LAUNCH:")
                                                .font(font_micro(10.0))
                                                .color(PALETTE_INK_SOFT),
                                        );
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(launch_opt)
                                                    .font(font_pixel(13.0))
                                                    .color(PALETTE_ACCENT),
                                            )
                                            .truncate(),
                                        )
                                        .on_hover_text(launch_opt);
                                    });
                                },
                            );

                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(
                                        "* Steam Deck / Linux: paste LAUNCH into Undertale -> Properties -> Launch Options so Proton uses the SDL3 controller proxy.",
                                    )
                                    .font(font_pixel(13.0))
                                    .color(PALETTE_INK_SOFT),
                                )
                                .wrap(),
                            );
                        }

                        draw_dark_rule(ui);

                        egui::ScrollArea::vertical()
                            .id_salt("log_scroll")
                            .max_height(105.0)
                            .stick_to_bottom(true)
                            .show(ui, |ui| {
                                ui.set_width((row_w - 14.0).max(160.0));
                                for line in &self.logs {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(format!("* {line}"))
                                                .font(font_pixel(14.0))
                                                .color(PALETTE_INK_SOFT),
                                        )
                                        .wrap(),
                                    );
                                }
                            });
                    });
            });
    }
}

#[cfg(unix)]
fn ensure_file_mode_0644(path: &std::path::Path) -> std::io::Result<bool> {
    use std::os::unix::fs::PermissionsExt;
    let current = std::fs::metadata(path)?.permissions().mode() & 0o777;
    if current == 0o644 {
        return Ok(false);
    }
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o644))?;
    Ok(true)
}

#[cfg(not(unix))]
fn ensure_file_mode_0644(_path: &std::path::Path) -> std::io::Result<bool> {
    Ok(false)
}

#[cfg(any(target_os = "linux", test))]
fn ensure_linux_wayland_desktop_icon(
    data_local_dir: &std::path::Path,
    exe_path: Option<&std::path::Path>,
) -> std::io::Result<bool> {
    let icon_dir = data_local_dir
        .join("icons")
        .join("hicolor")
        .join("256x256")
        .join("apps");
    let apps_dir = data_local_dir.join("applications");
    let icon_path = icon_dir.join("undertale-overed.png");
    let desktop_path = apps_dir.join("undertale-overed-installer.desktop");

    let mut changed = false;
    std::fs::create_dir_all(&icon_dir)?;
    if std::fs::read(&icon_path).ok().as_deref() != Some(ICON_PNG_256) {
        std::fs::write(&icon_path, ICON_PNG_256)?;
        changed = true;
    }
    if ensure_file_mode_0644(&icon_path)? {
        changed = true;
    }

    let exec_cmd = exe_path
        .and_then(|p| p.to_str())
        .map(|s| {
            if s.contains(' ') || s.contains('"') || s.contains('\\') {
                format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
            } else {
                s.to_string()
            }
        })
        .unwrap_or_else(|| APP_ID.to_string());

    let desktop_body = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Undertale Overed Installer\n\
         Comment=Cross-platform installer for Undertale Overed\n\
         Exec={exec_cmd}\n\
         Icon={}\n\
         StartupWMClass={APP_ID}\n\
         Categories=Game;Utility;\n\
         Terminal=false\n\
         NoDisplay=true\n",
        icon_path.display()
    );

    std::fs::create_dir_all(&apps_dir)?;
    if std::fs::read_to_string(&desktop_path).ok().as_deref() != Some(desktop_body.as_str()) {
        std::fs::write(&desktop_path, desktop_body.as_bytes())?;
        changed = true;
    }
    if ensure_file_mode_0644(&desktop_path)? {
        changed = true;
    }

    Ok(changed)
}

#[cfg(target_os = "linux")]
fn register_linux_wayland_icon() {
    let Some(data_local_dir) = dirs::data_local_dir() else {
        return;
    };
    let exe_path = std::env::current_exe().ok();
    if let Ok(true) = ensure_linux_wayland_desktop_icon(&data_local_dir, exe_path.as_deref()) {
        let _ = std::process::Command::new("kbuildsycoca6")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

pub fn run_gui(
    initial_game_dir: Option<PathBuf>,
    initial_soundtrack_dir: Option<PathBuf>,
) -> Result<()> {
    #[cfg(target_os = "linux")]
    register_linux_wayland_icon();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id(APP_ID)
            .with_inner_size([660.0, 620.0])
            .with_min_inner_size([460.0, 420.0])
            .with_icon(Arc::new(make_heart_window_icon()))
            .with_title("Undertale Overed Installer"),
        ..Default::default()
    };

    eframe::run_native(
        "Undertale Overed Installer",
        options,
        Box::new(move |cc| {
            configure_ui_style(&cc.egui_ctx);
            Ok(Box::new(InstallerApp::new(
                initial_game_dir,
                initial_soundtrack_dir,
            )))
        }),
    )
    .map_err(|e| anyhow::anyhow!("Failed to launch GUI window: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_embedded_pixel_fonts() {
        let defs = build_pixel_fonts();
        assert!(defs.font_data.contains_key("pixel_regular"));
        assert!(defs.font_data.contains_key("pixel_bold"));
        assert!(defs.font_data.contains_key("micro"));

        let prop = defs.families.get(&FontFamily::Proportional).unwrap();
        assert_eq!(prop.first().map(String::as_str), Some("pixel_regular"));
        assert!(defs
            .families
            .contains_key(&FontFamily::Name("pixel_bold".into())));
        assert!(defs.families.contains_key(&FontFamily::Name("micro".into())));
    }

    #[test]
    fn builds_heart_window_icon() {
        let icon = make_heart_window_icon();
        assert_eq!(icon.width, 64);
        assert_eq!(icon.height, 64);
        assert_eq!(icon.rgba.len(), 64 * 64 * 4);
        let red_pixels = icon
            .rgba
            .chunks_exact(4)
            .filter(|px| px == &[0xFF, 0x00, 0x00, 0xFF])
            .count();
        let transparent_pixels = icon
            .rgba
            .chunks_exact(4)
            .filter(|px| px[3] == 0x00)
            .count();
        assert!(red_pixels > 0);
        assert_eq!(red_pixels + transparent_pixels, 64 * 64);
    }

    #[test]
    fn writes_linux_wayland_desktop_icon_files() {
        let tmp = tempfile::tempdir().unwrap();
        let fake_exe = tmp.path().join("undertale-overed-installer");
        let first = ensure_linux_wayland_desktop_icon(tmp.path(), Some(&fake_exe)).unwrap();
        assert!(first);

        let icon_path = tmp
            .path()
            .join("icons")
            .join("hicolor")
            .join("256x256")
            .join("apps")
            .join("undertale-overed.png");
        let desktop_path = tmp
            .path()
            .join("applications")
            .join("undertale-overed-installer.desktop");
        assert_eq!(std::fs::read(&icon_path).unwrap(), ICON_PNG_256);

        let desktop_txt = std::fs::read_to_string(&desktop_path).unwrap();
        assert!(desktop_txt.contains("StartupWMClass=undertale-overed-installer"));
        assert!(desktop_txt.contains(&format!("Icon={}", icon_path.display())));

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let icon_mode = std::fs::metadata(&icon_path).unwrap().permissions().mode() & 0o777;
            let desktop_mode = std::fs::metadata(&desktop_path).unwrap().permissions().mode() & 0o777;
            assert_eq!(icon_mode, 0o644);
            assert_eq!(desktop_mode, 0o644);
        }

        let second = ensure_linux_wayland_desktop_icon(tmp.path(), Some(&fake_exe)).unwrap();
        assert!(!second);
    }
}
