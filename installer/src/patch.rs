use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use qbsdiff::{Bsdiff, Bspatch};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zip::ZipArchive;

pub const VANILLA_V108_SHA256: &str =
    "b718f8223a5bb31979ffeed10be6140c857b882fc0d0462b89d6287ae38c81c7";
pub const VANILLA_V108_SIZE: u64 = 62_921_978;
pub const INSTALLER_BACKUP_NAME: &str = "data.win.vanilla.bak";
pub const GMLOADER_BACKUP_NAME: &str = "backup.win";
pub const INSTALL_META_NAME: &str = "undertale-overed-install.json";
const LEGACY_INSTALL_META_NAME: &str = "undertale-qol-install.json";
pub const SDL3_PROXY_DLL_NAME: &str = "xinput1_3.dll";
pub const SDL3_PROXY_INI_NAME: &str = "InputFusion.ini";
pub const SDL3_PROXY_LICENSE_NAME: &str = "InputFusion-LICENSE.txt";
pub const SDL3_PROXY_META_NAME: &str = "undertale-overed-sdl3-proxy.json";
const LEGACY_SDL3_PROXY_INI_SHA256: &str =
    "94911ec53dfaebec11a762bbddf5a26a342540130e50db0d21e1118727a1a7e0";
#[cfg(target_os = "linux")]
pub const LINUX_DLL_OVERRIDE_LAUNCH_OPT: &str = "WINEDLLOVERRIDES=\"xinput1_3=n,b\" %command%";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstalledMeta {
    pub mod_version: String,
    pub installed_sha256: String,
    pub localization_name: Option<String>,
    pub localization_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PatchManifest {
    pub mod_name: String,
    pub mod_version: String,
    pub vanilla_sha256: String,
    pub vanilla_size: u64,
    pub patched_sha256: Option<String>,
    pub patched_size: Option<u64>,
    pub patch_sha256: Option<String>,
}

impl PatchManifest {
    pub fn vanilla_default() -> Self {
        Self {
            mod_name: "Undertale Overed".to_string(),
            mod_version: env!("CARGO_PKG_VERSION").to_string(),
            vanilla_sha256: VANILLA_V108_SHA256.to_string(),
            vanilla_size: VANILLA_V108_SIZE,
            patched_sha256: None,
            patched_size: None,
            patch_sha256: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallState {
    VanillaReady,
    ModInstalled,
    ModifiedWithVanillaBackup,
    UnknownDataWin,
    LinuxNativeDepot,
    MissingDataWin,
}

impl InstallState {
    pub fn label(self) -> &'static str {
        match self {
            InstallState::VanillaReady => "Vanilla Undertale v1.08 (Ready to Install)",
            InstallState::ModInstalled => "Undertale Overed Installed",
            InstallState::ModifiedWithVanillaBackup => {
                "Modified data.win (Verified Vanilla Backup Found)"
            }
            InstallState::UnknownDataWin => "Unrecognized data.win (Not Vanilla v1.08)",
            InstallState::LinuxNativeDepot => {
                "Native Linux Depot Detected (Switch to Proton in Steam)"
            }
            InstallState::MissingDataWin => "data.win Not Found in Selected Folder",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Sdl3ProxyMeta {
    pub provider: String,
    pub dll_name: String,
    pub dll_sha256: String,
    #[serde(default)]
    pub ini_sha256: Option<String>,
}

#[derive(Debug, Clone)]
pub struct InstallInspection {
    pub game_dir: PathBuf,
    pub state: InstallState,
    pub data_win_sha256: Option<String>,
    pub data_win_size: Option<u64>,
    pub backup_path: Option<PathBuf>,
    pub installed_localization: Option<String>,
    pub installed_soundtrack: Option<crate::soundtrack::SoundtrackMeta>,
    pub has_sdl3_proxy: bool,
    pub has_managed_sdl3_proxy: bool,
    pub has_gmloader_exe: bool,
    pub has_mods_dir: bool,
    pub gmloader_ini_autogamestart: Option<String>,
}

pub fn sha256_bytes(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

pub fn sha256_file(path: &Path) -> Result<(String, u64)> {
    let mut file =
        File::open(path).with_context(|| format!("Failed to open {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = file
            .read(&mut buf)
            .with_context(|| format!("Failed reading {}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((hex::encode(hasher.finalize()), total))
}

fn find_verified_backup(game_dir: &Path, vanilla_sha256: &str) -> Option<PathBuf> {
    for name in [INSTALLER_BACKUP_NAME, GMLOADER_BACKUP_NAME] {
        let candidate = game_dir.join(name);
        if candidate.is_file() {
            if let Ok((hash, _)) = sha256_file(&candidate) {
                if hash.eq_ignore_ascii_case(vanilla_sha256) {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

fn read_autogamestart_setting(game_dir: &Path) -> Option<String> {
    let ini_path = game_dir.join("GMLoader.ini");
    let content = fs::read_to_string(ini_path).ok()?;
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some((key, val)) = trimmed.split_once('=') {
            if key.trim().eq_ignore_ascii_case("AutoGameStart") {
                return Some(val.trim().to_string());
            }
        }
    }
    None
}

fn read_install_meta(game_dir: &Path) -> Option<InstalledMeta> {
    for name in [INSTALL_META_NAME, LEGACY_INSTALL_META_NAME] {
        if let Ok(raw) = fs::read_to_string(game_dir.join(name)) {
            if let Ok(parsed) = serde_json::from_str(&raw) {
                return Some(parsed);
            }
        }
    }
    None
}

fn write_install_meta(game_dir: &Path, meta: &InstalledMeta) -> Result<()> {
    let json = serde_json::to_string_pretty(meta)?;
    let _ = fs::remove_file(game_dir.join(LEGACY_INSTALL_META_NAME));
    fs::write(game_dir.join(INSTALL_META_NAME), format!("{json}\n"))
        .with_context(|| format!("Failed to write {}", game_dir.join(INSTALL_META_NAME).display()))
}

fn remove_install_meta(game_dir: &Path) {
    let _ = fs::remove_file(game_dir.join(INSTALL_META_NAME));
    let _ = fs::remove_file(game_dir.join(LEGACY_INSTALL_META_NAME));
}

pub fn inspect_install_state(
    game_dir: &Path,
    manifest: &PatchManifest,
) -> Result<InstallInspection> {
    let data_win = game_dir.join("data.win");
    let has_gmloader_exe = game_dir.join("GMLoader.exe").is_file();
    let has_mods_dir = game_dir.join("mods").is_dir();
    let gmloader_ini_autogamestart = read_autogamestart_setting(game_dir);

    let installed_soundtrack = crate::soundtrack::read_soundtrack_meta(game_dir);
    let has_sdl3_proxy = game_dir.join(SDL3_PROXY_DLL_NAME).is_file();
    let has_managed_sdl3_proxy = game_dir.join(SDL3_PROXY_META_NAME).is_file() && has_sdl3_proxy;

    if !data_win.is_file() {
        let state = if game_dir.join("assets").join("game.unx").is_file()
            || game_dir.join("runner").is_file()
        {
            InstallState::LinuxNativeDepot
        } else {
            InstallState::MissingDataWin
        };
        return Ok(InstallInspection {
            game_dir: game_dir.to_path_buf(),
            state,
            data_win_sha256: None,
            data_win_size: None,
            backup_path: find_verified_backup(game_dir, &manifest.vanilla_sha256),
            installed_localization: None,
            installed_soundtrack,
            has_sdl3_proxy,
            has_managed_sdl3_proxy,
            has_gmloader_exe,
            has_mods_dir,
            gmloader_ini_autogamestart,
        });
    }

    let (hash, size) = sha256_file(&data_win)?;
    let backup_path = find_verified_backup(game_dir, &manifest.vanilla_sha256);
    let meta = read_install_meta(game_dir);
    let localized_meta_matches = meta.as_ref().is_some_and(|m| {
        m.localization_sha256.is_some() && m.installed_sha256.eq_ignore_ascii_case(&hash)
    });

    let state = if hash.eq_ignore_ascii_case(&manifest.vanilla_sha256) {
        InstallState::VanillaReady
    } else if manifest
        .patched_sha256
        .as_deref()
        .is_some_and(|p| hash.eq_ignore_ascii_case(p))
        || (backup_path.is_some() && localized_meta_matches)
    {
        InstallState::ModInstalled
    } else if backup_path.is_some() {
        InstallState::ModifiedWithVanillaBackup
    } else {
        InstallState::UnknownDataWin
    };

    let installed_localization = if state == InstallState::ModInstalled && localized_meta_matches {
        meta.and_then(|m| m.localization_name)
    } else {
        None
    };

    Ok(InstallInspection {
        game_dir: game_dir.to_path_buf(),
        state,
        data_win_sha256: Some(hash),
        data_win_size: Some(size),
        backup_path,
        installed_localization,
        installed_soundtrack,
        has_sdl3_proxy,
        has_managed_sdl3_proxy,
        has_gmloader_exe,
        has_mods_dir,
        gmloader_ini_autogamestart,
    })
}

fn atomic_replace_file(tmp_path: &Path, dest_path: &Path) -> Result<()> {
    #[cfg(not(target_os = "windows"))]
    {
        fs::rename(tmp_path, dest_path).with_context(|| {
            format!(
                "Failed to rename {} to {}",
                tmp_path.display(),
                dest_path.display()
            )
        })?;
        Ok(())
    }

    #[cfg(target_os = "windows")]
    {
        let old_backup = dest_path.with_extension("win.old.tmp");
        if old_backup.exists() {
            let _ = fs::remove_file(&old_backup);
        }
        if dest_path.exists() {
            fs::rename(dest_path, &old_backup).with_context(|| {
                format!(
                    "Failed to stage existing {} before replacement (is Undertale running?)",
                    dest_path.display()
                )
            })?;
        }
        if let Err(err) = fs::rename(tmp_path, dest_path) {
            if old_backup.exists() {
                let _ = fs::rename(&old_backup, dest_path);
            }
            return Err(err).with_context(|| {
                format!(
                    "Failed to move {} into {}",
                    tmp_path.display(),
                    dest_path.display()
                )
            });
        }
        if old_backup.exists() {
            let _ = fs::remove_file(&old_backup);
        }
        Ok(())
    }
}

pub fn generate_bsdiff_patch(
    vanilla_path: &Path,
    patched_path: &Path,
    out_patch: &Path,
    out_manifest: &Path,
) -> Result<PatchManifest> {
    let vanilla = fs::read(vanilla_path)
        .with_context(|| format!("Failed to read vanilla file {}", vanilla_path.display()))?;
    let patched = fs::read(patched_path)
        .with_context(|| format!("Failed to read patched file {}", patched_path.display()))?;

    let vanilla_sha256 = sha256_bytes(&vanilla);
    let patched_sha256 = sha256_bytes(&patched);

    let mut delta = Vec::new();
    Bsdiff::new(&vanilla, &patched)
        .compare(Cursor::new(&mut delta))
        .context("Failed to encode bsdiff delta")?;

    let patcher =
        Bspatch::new(&delta).context("Generated bsdiff patch failed header verification")?;
    let mut decoded = Vec::with_capacity(patcher.hint_target_size() as usize);
    patcher
        .apply(&vanilla, Cursor::new(&mut decoded))
        .context("Generated bsdiff patch failed decode verification")?;
    if decoded != patched || sha256_bytes(&decoded) != patched_sha256 {
        bail!("bsdiff round-trip verification mismatch");
    }

    if let Some(parent) = out_patch.parent() {
        fs::create_dir_all(parent)?;
    }
    if let Some(parent) = out_manifest.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(out_patch, &delta)
        .with_context(|| format!("Failed to write patch {}", out_patch.display()))?;

    let manifest = PatchManifest {
        mod_name: "Undertale Overed".to_string(),
        mod_version: env!("CARGO_PKG_VERSION").to_string(),
        vanilla_sha256,
        vanilla_size: vanilla.len() as u64,
        patched_sha256: Some(patched_sha256),
        patched_size: Some(patched.len() as u64),
        patch_sha256: Some(sha256_bytes(&delta)),
    };

    let manifest_json = serde_json::to_string_pretty(&manifest)?;
    fs::write(out_manifest, format!("{manifest_json}\n"))
        .with_context(|| format!("Failed to write manifest {}", out_manifest.display()))?;

    Ok(manifest)
}

fn format_localization_label(path: &Path) -> String {
    let fname = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("localization");
    if fname.eq_ignore_ascii_case("data.win") {
        if let Some(parent) = path.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()) {
            return format!("{parent}/{fname}");
        }
    }
    fname.to_string()
}

pub fn install_direct_patch(
    game_dir: &Path,
    patch_bytes: &[u8],
    manifest: &PatchManifest,
    localization_path: Option<&Path>,
    force_reinstall: bool,
    log: &mut dyn FnMut(&str),
) -> Result<InstallInspection> {
    if let Some(expected_patch_sha) = manifest.patch_sha256.as_deref() {
        let actual_patch_sha = sha256_bytes(patch_bytes);
        if !actual_patch_sha.eq_ignore_ascii_case(expected_patch_sha) {
            bail!(
                "Delta patch integrity check failed: expected {expected_patch_sha}, got {actual_patch_sha}"
            );
        }
    }

    if let Some(loc_path) = localization_path {
        crate::localize::validate_localization_file(loc_path)?;
    }

    let inspection = inspect_install_state(game_dir, manifest)?;
    let data_win = game_dir.join("data.win");
    let backup_dest = game_dir.join(INSTALLER_BACKUP_NAME);
    let switching_localization = inspection.installed_localization.is_some() != localization_path.is_some();

    let source_path = match inspection.state {
        InstallState::LinuxNativeDepot => {
            bail!(
                "Native Linux depot (assets/game.unx) detected in {}. Force Proton compatibility in Steam Properties -> Compatibility so Steam downloads the Windows v1.08 build first.",
                game_dir.display()
            );
        }
        InstallState::MissingDataWin => {
            bail!("data.win was not found in {}", game_dir.display());
        }
        InstallState::UnknownDataWin => {
            bail!(
                "Unrecognized data.win (SHA-256: {}). Expected vanilla Undertale PC v1.08 ({}). Verify game files in Steam and retry.",
                inspection.data_win_sha256.as_deref().unwrap_or("unknown"),
                manifest.vanilla_sha256
            );
        }
        InstallState::ModInstalled if !force_reinstall && !switching_localization => {
            log("Mod is already installed and matches the expected SHA-256.");
            return Ok(inspection);
        }
        InstallState::ModInstalled | InstallState::ModifiedWithVanillaBackup => {
            let b = inspection.backup_path.clone().context(
                "Mod or modified data.win detected, but no verified vanilla backup was found",
            )?;
            log(&format!("Using verified vanilla backup: {}", b.display()));
            b
        }
        InstallState::VanillaReady => {
            if !backup_dest.exists() {
                log(&format!("Creating vanilla backup: {}", backup_dest.display()));
                fs::copy(&data_win, &backup_dest).with_context(|| {
                    format!("Failed to create backup at {}", backup_dest.display())
                })?;
                let (bak_hash, _) = sha256_file(&backup_dest)?;
                if !bak_hash.eq_ignore_ascii_case(&manifest.vanilla_sha256) {
                    let _ = fs::remove_file(&backup_dest);
                    bail!("Created backup SHA-256 verification failed");
                }
            }
            data_win.clone()
        }
    };

    log(&format!("Reading vanilla source {}...", source_path.display()));
    let source_bytes = fs::read(&source_path)
        .with_context(|| format!("Failed to read {}", source_path.display()))?;
    let source_hash = sha256_bytes(&source_bytes);
    if !source_hash.eq_ignore_ascii_case(&manifest.vanilla_sha256) {
        bail!(
            "Vanilla source SHA-256 mismatch: expected {}, got {source_hash}",
            manifest.vanilla_sha256
        );
    }

    log("Applying bsdiff binary patch in memory...");
    let patcher = Bspatch::new(patch_bytes).context("Invalid bsdiff patch header")?;
    let mut patched_bytes = Vec::with_capacity(patcher.hint_target_size() as usize);
    patcher
        .apply(&source_bytes, Cursor::new(&mut patched_bytes))
        .context("Failed to apply bsdiff patch")?;

    let patched_hash = sha256_bytes(&patched_bytes);
    if let Some(expected_patched_sha) = manifest.patched_sha256.as_deref() {
        if !patched_hash.eq_ignore_ascii_case(expected_patched_sha) {
            bail!(
                "Patched data.win SHA-256 mismatch: expected {expected_patched_sha}, got {patched_hash}"
            );
        }
    }

    let (final_bytes, loc_meta) = if let Some(loc_path) = localization_path {
        let loc_label = format_localization_label(loc_path);
        log(&format!("Reading localization {loc_label}..."));
        let loc_bytes = fs::read(loc_path)
            .with_context(|| format!("Failed to read localization {}", loc_path.display()))?;
        let loc_hash = sha256_bytes(&loc_bytes);
        let merged =
            crate::localize::merge_localization(&source_bytes, &patched_bytes, &loc_bytes, log)?;
        let merged_hash = sha256_bytes(&merged);
        (
            merged,
            Some(InstalledMeta {
                mod_version: manifest.mod_version.clone(),
                installed_sha256: merged_hash,
                localization_name: Some(loc_label),
                localization_sha256: Some(loc_hash),
            }),
        )
    } else {
        (patched_bytes, None)
    };

    let final_hash = sha256_bytes(&final_bytes);
    let tmp_path = game_dir.join("data.win.qol.tmp");
    log(&format!("Writing patched data.win ({} bytes)...", final_bytes.len()));
    {
        let mut out = File::create(&tmp_path)
            .with_context(|| format!("Failed to create {}", tmp_path.display()))?;
        out.write_all(&final_bytes)?;
        out.sync_all()?;
    }

    atomic_replace_file(&tmp_path, &data_win)?;
    match loc_meta {
        Some(meta) => write_install_meta(game_dir, &meta)?,
        None => remove_install_meta(game_dir),
    }
    log(&format!("Installed successfully (SHA-256: {final_hash})."));

    inspect_install_state(game_dir, manifest)
}

pub fn install_sdl3_proxy(
    game_dir: &Path,
    dll_bytes: &[u8],
    ini_bytes: &[u8],
    license_bytes: &[u8],
    log: &mut dyn FnMut(&str),
) -> Result<()> {
    if !game_dir.is_dir() {
        bail!("Target folder does not exist: {}", game_dir.display());
    }

    let dll_dest = game_dir.join(SDL3_PROXY_DLL_NAME);
    let tmp_path = game_dir.join("xinput1_3.dll.tmp");
    {
        let mut out = File::create(&tmp_path)
            .with_context(|| format!("Failed to create {}", tmp_path.display()))?;
        out.write_all(dll_bytes)?;
        out.sync_all()?;
    }
    atomic_replace_file(&tmp_path, &dll_dest)?;

    let meta_path = game_dir.join(SDL3_PROXY_META_NAME);
    let prev_meta = fs::read_to_string(&meta_path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Sdl3ProxyMeta>(&raw).ok());

    let ini_dest = game_dir.join(SDL3_PROXY_INI_NAME);
    let write_ini = if !ini_dest.is_file() {
        true
    } else if let Ok((existing_ini_hash, _)) = sha256_file(&ini_dest) {
        prev_meta
            .as_ref()
            .and_then(|m| m.ini_sha256.as_deref())
            .is_some_and(|h| existing_ini_hash.eq_ignore_ascii_case(h))
            || existing_ini_hash.eq_ignore_ascii_case(LEGACY_SDL3_PROXY_INI_SHA256)
    } else {
        false
    };
    if write_ini {
        fs::write(&ini_dest, ini_bytes)
            .with_context(|| format!("Failed to write {}", ini_dest.display()))?;
    }

    let lic_dest = game_dir.join(SDL3_PROXY_LICENSE_NAME);
    fs::write(&lic_dest, license_bytes)
        .with_context(|| format!("Failed to write {}", lic_dest.display()))?;

    let meta = Sdl3ProxyMeta {
        provider: "xan105/InputFusion".to_string(),
        dll_name: SDL3_PROXY_DLL_NAME.to_string(),
        dll_sha256: sha256_bytes(dll_bytes),
        ini_sha256: Some(sha256_bytes(ini_bytes)),
    };
    let meta_json = serde_json::to_string_pretty(&meta)?;
    fs::write(&meta_path, format!("{meta_json}\n"))
        .with_context(|| format!("Failed to write {}", SDL3_PROXY_META_NAME))?;

    log(&format!(
        "Installed SDL3 XInput controller proxy ({SDL3_PROXY_DLL_NAME} + {SDL3_PROXY_INI_NAME})."
    ));
    #[cfg(target_os = "linux")]
    log(&format!(
        "Steam Launch Options for Linux / Proton: {LINUX_DLL_OVERRIDE_LAUNCH_OPT}"
    ));
    Ok(())
}

pub fn remove_sdl3_proxy(game_dir: &Path, log: &mut dyn FnMut(&str)) -> Result<bool> {
    let meta_path = game_dir.join(SDL3_PROXY_META_NAME);
    if !meta_path.is_file() {
        return Ok(false);
    }
    for name in [
        SDL3_PROXY_DLL_NAME,
        SDL3_PROXY_INI_NAME,
        SDL3_PROXY_LICENSE_NAME,
        SDL3_PROXY_META_NAME,
    ] {
        let p = game_dir.join(name);
        if p.is_file() {
            fs::remove_file(&p)
                .with_context(|| format!("Failed removing {}", p.display()))?;
        }
    }
    log(&format!(
        "Removed SDL3 XInput controller proxy ({SDL3_PROXY_DLL_NAME})."
    ));
    Ok(true)
}

pub fn uninstall_mod(
    game_dir: &Path,
    manifest: &PatchManifest,
    log: &mut dyn FnMut(&str),
) -> Result<InstallInspection> {
    let data_win = game_dir.join("data.win");
    let backup = find_verified_backup(game_dir, &manifest.vanilla_sha256);
    let has_soundtrack_bak = game_dir
        .join(crate::soundtrack::SOUNDTRACK_BACKUP_DIR)
        .is_dir();
    let has_managed_proxy = game_dir.join(SDL3_PROXY_META_NAME).is_file();

    if backup.is_none() && !has_soundtrack_bak && !has_managed_proxy {
        bail!(
            "No verified vanilla v1.08 backup ({INSTALLER_BACKUP_NAME} or {GMLOADER_BACKUP_NAME}), soundtrack backup, or managed SDL3 proxy found in {}. Use Steam's Verify integrity of game files to restore vanilla.",
            game_dir.display()
        );
    }

    if let Some(backup) = backup {
        log(&format!(
            "Restoring vanilla data.win from {}...",
            backup.display()
        ));
        let tmp_restore = game_dir.join("data.win.restore.tmp");
        fs::copy(&backup, &tmp_restore)
            .with_context(|| format!("Failed copying backup from {}", backup.display()))?;
        {
            let f = fs::OpenOptions::new().write(true).open(&tmp_restore)?;
            f.sync_all()?;
        }

        atomic_replace_file(&tmp_restore, &data_win)?;

        let (restored_hash, _) = sha256_file(&data_win)?;
        if !restored_hash.eq_ignore_ascii_case(&manifest.vanilla_sha256) {
            bail!("Restored data.win failed vanilla SHA-256 verification");
        }

        let installer_backup = game_dir.join(INSTALLER_BACKUP_NAME);
        if backup == installer_backup {
            let _ = fs::remove_file(&installer_backup);
            log("Removed installer backup data.win.vanilla.bak.");
        }
        remove_install_meta(game_dir);

        log(&format!(
            "Restored vanilla data.win cleanly (SHA-256: {restored_hash})."
        ));
    }

    if has_soundtrack_bak {
        crate::soundtrack::restore_soundtrack(game_dir, log)?;
    }

    if has_managed_proxy {
        remove_sdl3_proxy(game_dir, log)?;
    }

    inspect_install_state(game_dir, manifest)
}

pub fn update_gmloader_ini_autogamestart(content: &str) -> (String, bool) {
    let eol = if content.contains("\r\n") { "\r\n" } else { "\n" };
    let mut changed = false;
    let mut found_auto = false;
    let mut found_post = false;
    let mut lines: Vec<String> = Vec::new();

    for line in content.lines() {
        if let Some((key, val)) = line.split_once('=') {
            if key.trim().eq_ignore_ascii_case("AutoGameStart") {
                found_auto = true;
                if !val.trim().eq_ignore_ascii_case("false") {
                    lines.push(format!("{}={}", key.trim(), "false"));
                    changed = true;
                    continue;
                }
            } else if key.trim().eq_ignore_ascii_case("CompilePostCSX") {
                found_post = true;
                if !val.trim().eq_ignore_ascii_case("true") {
                    lines.push(format!("{}={}", key.trim(), "true"));
                    changed = true;
                    continue;
                }
            }
        }
        lines.push(line.to_string());
    }

    if !found_auto {
        lines.push("AutoGameStart=false".to_string());
        changed = true;
    }
    if !found_post {
        lines.push("CompilePostCSX=true".to_string());
        changed = true;
    }

    let mut out = lines.join(eol);
    if content.ends_with('\n') || !out.is_empty() {
        out.push_str(eol);
    }
    (out, changed)
}

pub fn install_gmloader_overlay(
    game_dir: &Path,
    zip_bytes: &[u8],
    manifest: &PatchManifest,
    set_autogamestart_false: bool,
    log: &mut dyn FnMut(&str),
) -> Result<InstallInspection> {
    if !game_dir.is_dir() {
        bail!("Target folder does not exist: {}", game_dir.display());
    }

    let reader = Cursor::new(zip_bytes);
    let mut archive = ZipArchive::new(reader).context("Invalid GMLoader mod zip archive")?;
    let mut extracted_files = 0usize;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let Some(rel_path) = entry.enclosed_name() else {
            bail!("Unsafe path in zip archive entry: {}", entry.name());
        };
        let out_path = game_dir.join(&rel_path);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut outfile = File::create(&out_path)
                .with_context(|| format!("Failed to extract {}", out_path.display()))?;
            std::io::copy(&mut entry, &mut outfile)?;
            extracted_files += 1;
        }
    }

    log(&format!(
        "Extracted {extracted_files} GMLoader mod files into {}.",
        game_dir.join("mods").display()
    ));

    let ini_path = game_dir.join("GMLoader.ini");
    if set_autogamestart_false && ini_path.is_file() {
        let raw = fs::read_to_string(&ini_path)?;
        let (updated, changed) = update_gmloader_ini_autogamestart(&raw);
        if changed {
            fs::write(&ini_path, updated)?;
            log("Updated GMLoader.ini: AutoGameStart=false.");
        } else {
            log("GMLoader.ini already has AutoGameStart=false.");
        }
    } else if set_autogamestart_false && !ini_path.is_file() {
        log("Note: GMLoader.ini was not found yet. After installing GMLoader, set AutoGameStart=false in GMLoader.ini before running it on Linux.");
    }

    if !game_dir.join("GMLoader.exe").is_file() {
        log("Next step: extract GMLoader (v1.0.8) into this folder, set AutoGameStart=false on Linux, run GMLoader.exe once in a terminal, then launch Undertale from Steam.");
    } else {
        log("Next step: run GMLoader.exe once (via Proton/Wine terminal on Linux) to compile mods into data.win, then launch Undertale from Steam.");
    }

    inspect_install_state(game_dir, manifest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn make_manifest(vanilla: &[u8], patched: Option<&[u8]>, patch: Option<&[u8]>) -> PatchManifest {
        PatchManifest {
            mod_name: "Test Mod".to_string(),
            mod_version: "0.1.0".to_string(),
            vanilla_sha256: sha256_bytes(vanilla),
            vanilla_size: vanilla.len() as u64,
            patched_sha256: patched.map(sha256_bytes),
            patched_size: patched.map(|b| b.len() as u64),
            patch_sha256: patch.map(sha256_bytes),
        }
    }

    #[test]
    fn direct_patch_install_reinstall_and_uninstall_lifecycle() {
        let tmp = TempDir::new().unwrap();
        let src_dir = TempDir::new().unwrap();
        let game_dir = tmp.path().join("Undertale");
        fs::create_dir_all(&game_dir).unwrap();

        let vanilla: Vec<u8> = (0..100_000u32).map(|i| (i % 251) as u8).collect();
        let mut patched = vanilla.clone();
        patched[42..58].copy_from_slice(b"UNDERTALE_QOL_OK");
        patched.extend_from_slice(b"TRAILING_MOD_DATA");

        let v_path = src_dir.path().join("vanilla.win");
        let p_path = src_dir.path().join("patched.win");
        let bsdiff_path = src_dir.path().join("mod.bsdiff");
        let manifest_path = src_dir.path().join("manifest.json");

        fs::write(&v_path, &vanilla).unwrap();
        fs::write(&p_path, &patched).unwrap();

        let manifest =
            generate_bsdiff_patch(&v_path, &p_path, &bsdiff_path, &manifest_path).unwrap();
        let patch_bytes = fs::read(&bsdiff_path).unwrap();

        fs::write(game_dir.join("data.win"), &vanilla).unwrap();
        let mut logs = Vec::new();
        let mut log_fn = |msg: &str| logs.push(msg.to_string());

        let initial = inspect_install_state(&game_dir, &manifest).unwrap();
        assert_eq!(initial.state, InstallState::VanillaReady);

        let installed = install_direct_patch(
            &game_dir,
            &patch_bytes,
            &manifest,
            None,
            false,
            &mut log_fn,
        )
        .unwrap();
        assert_eq!(installed.state, InstallState::ModInstalled);
        assert!(installed.installed_localization.is_none());
        assert_eq!(fs::read(game_dir.join("data.win")).unwrap(), patched);
        assert!(game_dir.join(INSTALLER_BACKUP_NAME).is_file());

        let reinstalled = install_direct_patch(
            &game_dir,
            &patch_bytes,
            &manifest,
            None,
            true,
            &mut log_fn,
        )
        .unwrap();
        assert_eq!(reinstalled.state, InstallState::ModInstalled);

        let restored = uninstall_mod(&game_dir, &manifest, &mut log_fn).unwrap();
        assert_eq!(restored.state, InstallState::VanillaReady);
        assert_eq!(fs::read(game_dir.join("data.win")).unwrap(), vanilla);
        assert!(!game_dir.join(INSTALLER_BACKUP_NAME).exists());
        assert!(!game_dir.join(INSTALL_META_NAME).exists());
    }

    #[test]
    fn recognizes_localized_install_from_sidecar_metadata() {
        let tmp = TempDir::new().unwrap();
        let game_dir = tmp.path();
        let vanilla = b"VANILLA_BYTES".to_vec();
        let merged = b"MERGED_LOC_BYTES".to_vec();
        fs::write(game_dir.join("data.win"), &merged).unwrap();
        fs::write(game_dir.join(INSTALLER_BACKUP_NAME), &vanilla).unwrap();

        let manifest = make_manifest(&vanilla, Some(b"ENGLISH_PATCHED"), None);
        write_install_meta(
            game_dir,
            &InstalledMeta {
                mod_version: "0.1.0".to_string(),
                installed_sha256: sha256_bytes(&merged),
                localization_name: Some("loc-example/data.win".to_string()),
                localization_sha256: Some("abc".to_string()),
            },
        )
        .unwrap();

        let insp = inspect_install_state(game_dir, &manifest).unwrap();
        assert_eq!(insp.state, InstallState::ModInstalled);
        assert_eq!(
            insp.installed_localization.as_deref(),
            Some("loc-example/data.win")
        );
    }

    #[test]
    fn refuses_unrecognized_data_win_without_modifying_files() {
        let tmp = TempDir::new().unwrap();
        let game_dir = tmp.path();
        let vanilla = b"VANILLA_BYTES".to_vec();
        let other = b"SOMETHING_ELSE".to_vec();
        fs::write(game_dir.join("data.win"), &other).unwrap();

        let manifest = make_manifest(&vanilla, None, None);
        let mut log_fn = |_: &str| {};
        let err =
            install_direct_patch(game_dir, &[], &manifest, None, false, &mut log_fn).unwrap_err();
        assert!(err.to_string().contains("Unrecognized data.win"));
        assert_eq!(fs::read(game_dir.join("data.win")).unwrap(), other);
    }

    #[test]
    fn extracts_gmloader_overlay_and_disables_autogamestart() {
        let tmp = TempDir::new().unwrap();
        let game_dir = tmp.path();
        fs::write(
            game_dir.join("GMLoader.ini"),
            "AutoGameStart=true\r\nGameData=data.win\r\n",
        )
        .unwrap();

        let mut zip_buf = Cursor::new(Vec::new());
        {
            let mut zw = ZipWriter::new(&mut zip_buf);
            zw.start_file("mods/code/test.gml", SimpleFileOptions::default())
                .unwrap();
            zw.write_all(b"show_debug_message(\"ok\");").unwrap();
            zw.finish().unwrap();
        }

        let manifest = PatchManifest::vanilla_default();
        let mut logs = Vec::new();
        let mut log_fn = |msg: &str| logs.push(msg.to_string());
        install_gmloader_overlay(game_dir, zip_buf.get_ref(), &manifest, true, &mut log_fn)
            .unwrap();

        assert!(game_dir.join("mods/code/test.gml").is_file());
        let ini = fs::read_to_string(game_dir.join("GMLoader.ini")).unwrap();
        assert!(ini.contains("AutoGameStart=false\r\n"));
        assert!(ini.contains("CompilePostCSX=true\r\n"));
        assert!(ini.contains("GameData=data.win"));
    }

    #[test]
    fn rejects_zip_slip_entries() {
        let tmp = TempDir::new().unwrap();
        let game_dir = tmp.path().join("game");
        fs::create_dir_all(&game_dir).unwrap();

        let mut zip_buf = Cursor::new(Vec::new());
        {
            let mut zw = ZipWriter::new(&mut zip_buf);
            zw.start_file("../evil.txt", SimpleFileOptions::default())
                .unwrap();
            zw.write_all(b"bad").unwrap();
            zw.finish().unwrap();
        }

        let manifest = PatchManifest::vanilla_default();
        let mut log_fn = |_: &str| {};
        let err =
            install_gmloader_overlay(&game_dir, zip_buf.get_ref(), &manifest, false, &mut log_fn)
                .unwrap_err();
        assert!(err.to_string().contains("Unsafe path"));
        assert!(!tmp.path().join("evil.txt").exists());
    }

    #[test]
    fn marks_outdated_non_localized_data_win_as_updatable() {
        let tmp = TempDir::new().unwrap();
        let game_dir = tmp.path();
        let vanilla = b"VANILLA_BYTES".to_vec();
        let old_patched = b"OLD_PATCHED_BYTES".to_vec();
        fs::write(game_dir.join("data.win"), &old_patched).unwrap();
        fs::write(game_dir.join(INSTALLER_BACKUP_NAME), &vanilla).unwrap();

        write_install_meta(
            game_dir,
            &InstalledMeta {
                mod_version: "0.1.0".to_string(),
                installed_sha256: sha256_bytes(&old_patched),
                localization_name: None,
                localization_sha256: None,
            },
        )
        .unwrap();

        let manifest = make_manifest(&vanilla, Some(b"NEW_PATCHED_BYTES"), None);
        let insp = inspect_install_state(game_dir, &manifest).unwrap();
        assert_eq!(insp.state, InstallState::ModifiedWithVanillaBackup);
    }

    #[test]
    fn installs_and_removes_managed_sdl3_proxy_safely() {
        let tmp = TempDir::new().unwrap();
        let game_dir = tmp.path().join("Undertale");
        fs::create_dir_all(&game_dir).unwrap();
        let vanilla = b"VANILLA_BYTES".to_vec();
        fs::write(game_dir.join("data.win"), &vanilla).unwrap();
        let manifest = make_manifest(&vanilla, None, None);

        let mut logs = Vec::new();
        let mut log_fn = |msg: &str| logs.push(msg.to_string());
        install_sdl3_proxy(
            &game_dir,
            b"FAKE_XINPUT_DLL",
            b"[SDL]\nHIDAPI=true\n",
            b"LGPL-3.0",
            &mut log_fn,
        )
        .unwrap();

        assert!(game_dir.join(SDL3_PROXY_DLL_NAME).is_file());
        assert!(game_dir.join(SDL3_PROXY_INI_NAME).is_file());
        assert!(game_dir.join(SDL3_PROXY_LICENSE_NAME).is_file());
        assert!(game_dir.join(SDL3_PROXY_META_NAME).is_file());

        // Unmodified managed InputFusion.ini upgrades automatically on reinstall
        install_sdl3_proxy(
            &game_dir,
            b"UPGRADED_DLL",
            b"[SDL]\nHIDAPI=true\nWGI=false\nRAWINPUT=true\n",
            b"LGPL-3.0",
            &mut log_fn,
        )
        .unwrap();
        assert_eq!(
            fs::read_to_string(game_dir.join(SDL3_PROXY_INI_NAME)).unwrap(),
            "[SDL]\nHIDAPI=true\nWGI=false\nRAWINPUT=true\n"
        );

        // Existing user-edited InputFusion.ini is preserved on reinstall
        fs::write(game_dir.join(SDL3_PROXY_INI_NAME), b"custom=1\n").unwrap();
        install_sdl3_proxy(&game_dir, b"NEW_DLL", b"default\n", b"LGPL", &mut log_fn).unwrap();
        assert_eq!(
            fs::read_to_string(game_dir.join(SDL3_PROXY_INI_NAME)).unwrap(),
            "custom=1\n"
        );

        let insp = inspect_install_state(&game_dir, &manifest).unwrap();
        assert!(insp.has_sdl3_proxy);
        assert!(insp.has_managed_sdl3_proxy);

        let restored = uninstall_mod(&game_dir, &manifest, &mut log_fn).unwrap();
        assert!(!restored.has_sdl3_proxy);
        assert!(!restored.has_managed_sdl3_proxy);
        assert!(!game_dir.join(SDL3_PROXY_DLL_NAME).exists());
        assert!(!game_dir.join(SDL3_PROXY_META_NAME).exists());

        // Unmanaged user xinput1_3.dll is left untouched by remove_sdl3_proxy
        fs::write(game_dir.join(SDL3_PROXY_DLL_NAME), b"USER_DLL").unwrap();
        assert!(!remove_sdl3_proxy(&game_dir, &mut log_fn).unwrap());
        assert!(game_dir.join(SDL3_PROXY_DLL_NAME).is_file());
    }
}
