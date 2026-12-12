use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use anyhow::Result;
use eframe::egui;

use crate::assets::{
    gmloader_zip_available_hint, load_default_manifest, patch_available_hint,
    resolve_gmloader_zip, resolve_patch,
};
use crate::patch::{
    inspect_install_state, install_direct_patch, install_gmloader_overlay, uninstall_mod,
    InstallInspection, InstallState, PatchManifest,
};
use crate::steam::{detect_save_dir, detect_undertale_installs, infer_steam_root, UndertaleInstall};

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
}

pub struct InstallerApp {
    detected: Vec<UndertaleInstall>,
    selected_detected_idx: usize,
    game_dir_text: String,
    mode: InstallMode,
    set_autogamestart_false: bool,
    force_reinstall: bool,
    custom_patch_path: Option<PathBuf>,
    custom_zip_path: Option<PathBuf>,
    inspection: Option<InstallInspection>,
    last_error: Option<String>,
    logs: Vec<String>,
    manifest: PatchManifest,
    busy: bool,
    rx: Option<Receiver<UiEvent>>,
}

impl InstallerApp {
    pub fn new(initial_game_dir: Option<PathBuf>) -> Self {
        let detected = detect_undertale_installs();
        let game_dir_text = initial_game_dir
            .or_else(|| detected.first().map(|d| d.path.clone()))
            .map(|p| p.display().to_string())
            .unwrap_or_default();

        let manifest = load_default_manifest();
        let mut logs = Vec::new();
        if detected.is_empty() {
            logs.push("No Undertale Steam folder found automatically. Use Browse... to pick your Undertale folder.".to_string());
        } else {
            logs.push(format!(
                "Detected {} Undertale Steam folder(s).",
                detected.len()
            ));
        }

        let mut app = Self {
            detected,
            selected_detected_idx: 0,
            game_dir_text,
            mode: InstallMode::DirectPatch,
            set_autogamestart_false: cfg!(not(target_os = "windows")),
            force_reinstall: false,
            custom_patch_path: None,
            custom_zip_path: None,
            inspection: None,
            last_error: None,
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
        let custom_patch = self.custom_patch_path.clone();
        let custom_zip = self.custom_zip_path.clone();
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

            let res: Result<InstallInspection> = match mode {
                InstallMode::DirectPatch => {
                    resolve_patch(custom_patch.as_deref(), None).and_then(|(payload, manifest)| {
                        log(&format!("Using {}.", payload.source_label));
                        install_direct_patch(
                            &game_dir,
                            &payload.bytes,
                            &manifest,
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

        let gold = egui::Color32::from_rgb(245, 208, 66);
        let green = egui::Color32::from_rgb(120, 220, 130);
        let amber = egui::Color32::from_rgb(245, 180, 75);
        let red = egui::Color32::from_rgb(240, 105, 105);
        let muted = egui::Color32::from_gray(165);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;

            ui.heading(egui::RichText::new("Undertale QoL Mod Installer").color(gold).strong());
            ui.label(
                egui::RichText::new(
                    "Dynamic controller prompts • In-game PS trophies & Dog Shrine • Quicksave • Sprint",
                )
                .small()
                .color(muted),
            );
            ui.separator();

            // Game folder selection
            ui.label(egui::RichText::new("Undertale Game Folder").strong());

            if !self.detected.is_empty() {
                ui.horizontal(|ui| {
                    ui.label("Detected:");
                    let current_label = self
                        .detected
                        .get(self.selected_detected_idx)
                        .map(|d| format!("{} ({})", d.path.display(), d.build_kind.label()))
                        .unwrap_or_default();

                    egui::ComboBox::from_id_salt("detected_installs")
                        .selected_text(current_label)
                        .width(ui.available_width() - 90.0)
                        .show_ui(ui, |ui| {
                            for (idx, item) in self.detected.clone().into_iter().enumerate() {
                                let label = format!(
                                    "{} ({})",
                                    item.path.display(),
                                    item.build_kind.label()
                                );
                                if ui
                                    .selectable_value(&mut self.selected_detected_idx, idx, label)
                                    .clicked()
                                {
                                    self.game_dir_text = item.path.display().to_string();
                                    self.trigger_inspect(Some(ctx));
                                }
                            }
                        });

                    if ui.add_enabled(!self.busy, egui::Button::new("Re-scan")).clicked() {
                        self.trigger_rescan();
                    }
                });
            }

            ui.horizontal(|ui| {
                let edit = ui.add_enabled(
                    !self.busy,
                    egui::TextEdit::singleline(&mut self.game_dir_text)
                        .desired_width(ui.available_width() - 150.0)
                        .hint_text("/path/to/Steam/steamapps/common/Undertale"),
                );
                if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.trigger_inspect(Some(ctx));
                }
                if ui.add_enabled(!self.busy, egui::Button::new("Browse...")).clicked() {
                    self.trigger_pick_folder(ctx);
                }
                if ui.add_enabled(!self.busy, egui::Button::new("Check")).clicked() {
                    self.trigger_inspect(Some(ctx));
                }
            });

            // Status frame
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if self.busy {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Working...");
                    });
                } else if let Some(insp) = &self.inspection {
                    let (status_color, note) = match insp.state {
                        InstallState::VanillaReady => (
                            green,
                            "Ready to install. Original data.win will be backed up to data.win.vanilla.bak.",
                        ),
                        InstallState::ModInstalled => (
                            gold,
                            "Patched data.win matches this installer release.",
                        ),
                        InstallState::ModifiedWithVanillaBackup => (
                            amber,
                            "data.win differs from vanilla, and a verified vanilla backup was found.",
                        ),
                        InstallState::LinuxNativeDepot => (
                            red,
                            "In Steam: Undertale -> Properties -> Compatibility -> Force a Proton version to download the Windows v1.08 build.",
                        ),
                        InstallState::UnknownDataWin => (
                            red,
                            "Expected vanilla PC Steam v1.08 data.win. Verify integrity of game files in Steam before installing.",
                        ),
                        InstallState::MissingDataWin => (
                            red,
                            "Select the Undertale folder containing data.win.",
                        ),
                    };

                    ui.label(egui::RichText::new(insp.state.label()).color(status_color).strong());
                    ui.label(egui::RichText::new(note).small().color(muted));
                    if let Some(hash) = &insp.data_win_sha256 {
                        ui.label(
                            egui::RichText::new(format!("data.win SHA-256: {}", &hash[..16]))
                                .monospace()
                                .small()
                                .color(muted),
                        );
                    }
                    if let Some(bak) = &insp.backup_path {
                        ui.label(
                            egui::RichText::new(format!(
                                "Vanilla backup: {}",
                                bak.file_name().and_then(|n| n.to_str()).unwrap_or("present")
                            ))
                            .small()
                            .color(green),
                        );
                    }
                } else {
                    ui.label(egui::RichText::new("No folder checked yet.").color(muted));
                }

                if let Some(err) = &self.last_error {
                    ui.label(egui::RichText::new(err).color(red).small());
                }
            });

            // Mode selector
            ui.label(egui::RichText::new("Install Method").strong());
            ui.horizontal(|ui| {
                ui.radio_value(
                    &mut self.mode,
                    InstallMode::DirectPatch,
                    "Direct Patch (Recommended)",
                );
                ui.radio_value(
                    &mut self.mode,
                    InstallMode::GmloaderOverlay,
                    "GMLoader Overlay (Mod Stacking)",
                );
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
                    ui.label(
                        egui::RichText::new(
                            "Patches data.win directly in pure Rust (no Wine or GMLoader needed on Linux/Steam Deck/macOS).",
                        )
                        .small()
                        .color(muted),
                    );
                }
                InstallMode::GmloaderOverlay => {
                    ui.checkbox(
                        &mut self.set_autogamestart_false,
                        "Set AutoGameStart=false in GMLoader.ini (recommended on Linux/Steam Deck)",
                    );
                }
            }

            if let Some(hint) = &payload_hint {
                ui.label(egui::RichText::new(hint).small().color(green));
            } else {
                ui.label(
                    egui::RichText::new(
                        "No bundled payload detected; expand Advanced below to select an external .bsdiff or .zip file.",
                    )
                    .small()
                    .color(amber),
                );
            }

            ui.collapsing("Advanced options", |ui| {
                if self.mode == InstallMode::DirectPatch {
                    ui.checkbox(
                        &mut self.force_reinstall,
                        "Reinstall / re-patch using verified vanilla backup",
                    );
                    ui.horizontal(|ui| {
                        let label = self
                            .custom_patch_path
                            .as_ref()
                            .map(|p| p.display().to_string())
                            .unwrap_or_else(|| "(using default/embedded patch)".to_string());
                        if ui.add_enabled(!self.busy, egui::Button::new("Choose .bsdiff...")).clicked() {
                            self.trigger_pick_patch(ctx);
                        }
                        if self.custom_patch_path.is_some() && ui.button("Clear").clicked() {
                            self.custom_patch_path = None;
                        }
                        ui.label(egui::RichText::new(label).small().color(muted));
                    });
                } else {
                    ui.horizontal(|ui| {
                        let label = self
                            .custom_zip_path
                            .as_ref()
                            .map(|p| p.display().to_string())
                            .unwrap_or_else(|| "(using default/embedded GMLoader zip)".to_string());
                        if ui.add_enabled(!self.busy, egui::Button::new("Choose .zip...")).clicked() {
                            self.trigger_pick_zip(ctx);
                        }
                        if self.custom_zip_path.is_some() && ui.button("Clear").clicked() {
                            self.custom_zip_path = None;
                        }
                        ui.label(egui::RichText::new(label).small().color(muted));
                    });
                }
            });

            // Action buttons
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
                    .is_some_and(|i| i.backup_path.is_some());

            let install_label = match (self.mode, self.inspection.as_ref().map(|i| i.state)) {
                (InstallMode::DirectPatch, Some(InstallState::ModInstalled)) => "Reinstall Mod",
                (InstallMode::DirectPatch, _) => "Install Mod",
                (InstallMode::GmloaderOverlay, _) => "Extract GMLoader Mods",
            };

            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        can_install,
                        egui::Button::new(egui::RichText::new(install_label).strong()),
                    )
                    .clicked()
                {
                    if self.inspection.as_ref().is_some_and(|i| i.state == InstallState::ModInstalled) {
                        self.force_reinstall = true;
                    }
                    self.trigger_install(ctx);
                }

                if ui
                    .add_enabled(can_uninstall, egui::Button::new("Uninstall / Restore Vanilla"))
                    .clicked()
                {
                    self.trigger_uninstall(ctx);
                }
            });

            // Save path & Linux Steam Input note
            if let Some(save_dir) = self.current_save_dir() {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Saves & config:").small().color(muted));
                    let path_str = save_dir.display().to_string();
                    ui.label(egui::RichText::new(&path_str).small().monospace());
                    if ui.small_button("Copy").clicked() {
                        ctx.copy_text(path_str);
                        self.logs.push("Copied save folder path to clipboard.".to_string());
                    }
                });
            }

            #[cfg(target_os = "linux")]
            ui.label(
                egui::RichText::new(
                    "Linux / Steam Deck: with Steam Input active, AUTO shows Xbox prompts; pick your controller in the in-game PROMPTS menu or disable Steam Input.",
                )
                .small()
                .color(muted),
            );

            ui.separator();
            ui.label(egui::RichText::new("Activity Log").small().strong());
            egui::ScrollArea::vertical()
                .max_height(130.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for line in &self.logs {
                        ui.label(egui::RichText::new(line).monospace().small());
                    }
                });
        });
    }
}

pub fn run_gui(initial_game_dir: Option<PathBuf>) -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([620.0, 560.0])
            .with_min_inner_size([520.0, 480.0])
            .with_title("Undertale QoL Mod Installer"),
        ..Default::default()
    };

    eframe::run_native(
        "Undertale QoL Mod Installer",
        options,
        Box::new(move |cc| {
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = egui::Color32::from_rgb(20, 20, 26);
            cc.egui_ctx.set_visuals(visuals);
            Ok(Box::new(InstallerApp::new(initial_game_dir)))
        }),
    )
    .map_err(|e| anyhow::anyhow!("Failed to launch GUI window: {e}"))
}
