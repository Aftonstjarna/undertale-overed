use std::borrow::Cow;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::patch::PatchManifest;

#[derive(Debug, Clone)]
pub struct ResolvedBytes {
    pub bytes: Cow<'static, [u8]>,
    pub source_label: String,
}

#[cfg(has_embedded_patch)]
const EMBEDDED_PATCH_BYTES: &[u8] = include_bytes!(env!("EMBEDDED_PATCH_PATH"));
#[cfg(has_embedded_patch)]
const EMBEDDED_MANIFEST_STR: &str = include_str!(env!("EMBEDDED_MANIFEST_PATH"));

#[cfg(has_embedded_gmloader_zip)]
const EMBEDDED_GMLOADER_ZIP_BYTES: &[u8] = include_bytes!(env!("EMBEDDED_GMLOADER_ZIP_PATH"));

#[cfg(has_embedded_sdl3_proxy)]
const EMBEDDED_SDL3_XINPUT_BYTES: &[u8] = include_bytes!(env!("EMBEDDED_SDL3_XINPUT_PATH"));

#[cfg(target_os = "linux")]
pub const INPUT_FUSION_INI_BYTES: &[u8] =
    include_bytes!("../assets/inputfusion/InputFusion.linux.ini");
#[cfg(not(target_os = "linux"))]
pub const INPUT_FUSION_INI_BYTES: &[u8] =
    include_bytes!("../assets/inputfusion/InputFusion.windows.ini");
pub const INPUT_FUSION_LICENSE_BYTES: &[u8] =
    include_bytes!("../assets/inputfusion/LICENSE-LGPL-3.0.txt");

fn candidate_search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.to_path_buf());
            dirs.push(parent.join("dist"));
        }
    }
    if let Ok(cwd) = env::current_dir() {
        dirs.push(cwd.clone());
        dirs.push(cwd.join("dist"));
    }
    dirs
}

fn find_external_file(filename: &str) -> Option<PathBuf> {
    candidate_search_dirs()
        .into_iter()
        .map(|d| d.join(filename))
        .find(|p| p.is_file())
}

pub fn has_embedded_patch() -> bool {
    cfg!(has_embedded_patch)
}

pub fn has_embedded_gmloader_zip() -> bool {
    cfg!(has_embedded_gmloader_zip)
}

pub fn has_embedded_sdl3_proxy() -> bool {
    cfg!(has_embedded_sdl3_proxy)
}

pub fn sdl3_proxy_available() -> bool {
    find_external_file("inputfusion-x86-xinput1_3.dll").is_some() || has_embedded_sdl3_proxy()
}

pub fn resolve_sdl3_xinput_dll() -> Option<ResolvedBytes> {
    if let Some(ext_dll) = find_external_file("inputfusion-x86-xinput1_3.dll") {
        if let Ok(bytes) = fs::read(&ext_dll) {
            return Some(ResolvedBytes {
                bytes: Cow::Owned(bytes),
                source_label: format!("external {}", ext_dll.display()),
            });
        }
    }

    #[cfg(has_embedded_sdl3_proxy)]
    {
        return Some(ResolvedBytes {
            bytes: Cow::Borrowed(EMBEDDED_SDL3_XINPUT_BYTES),
            source_label: "embedded SDL3 XInput proxy".to_string(),
        });
    }

    #[cfg(not(has_embedded_sdl3_proxy))]
    None
}

pub fn patch_available_hint(explicit_patch: Option<&Path>) -> Option<String> {
    if let Some(p) = explicit_patch.filter(|p| p.is_file()) {
        return Some(format!("Selected file: {}", p.display()));
    }
    if let Some(p) = find_external_file("undertale-overed-v1.08.bsdiff")
        .or_else(|| find_external_file("undertale-qol-v1.08.bsdiff"))
    {
        return Some(format!("External patch: {}", p.display()));
    }
    if has_embedded_patch() {
        return Some("Built-in delta patch embedded in installer".to_string());
    }
    None
}

pub fn gmloader_zip_available_hint(explicit_zip: Option<&Path>) -> Option<String> {
    if let Some(p) = explicit_zip.filter(|p| p.is_file()) {
        return Some(format!("Selected archive: {}", p.display()));
    }
    if let Some(p) = find_external_file("undertale-overed-gmloader.zip")
        .or_else(|| find_external_file("undertale-qol-gmloader.zip"))
    {
        return Some(format!("External archive: {}", p.display()));
    }
    if has_embedded_gmloader_zip() {
        return Some("Built-in GMLoader archive embedded in installer".to_string());
    }
    None
}

pub fn load_default_manifest() -> PatchManifest {
    #[cfg(has_embedded_patch)]
    if let Ok(manifest) = serde_json::from_str::<PatchManifest>(EMBEDDED_MANIFEST_STR) {
        return manifest;
    }

    if let Some(path) = find_external_file("patch-manifest.json") {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(manifest) = serde_json::from_str::<PatchManifest>(&text) {
                return manifest;
            }
        }
    }

    PatchManifest::vanilla_default()
}

pub fn resolve_patch(
    explicit_patch: Option<&Path>,
    explicit_manifest: Option<&Path>,
) -> Result<(ResolvedBytes, PatchManifest)> {
    let manifest_from_path = |path: &Path| -> Result<PatchManifest> {
        let raw = fs::read_to_string(path)
            .with_context(|| format!("Failed to read manifest {}", path.display()))?;
        serde_json::from_str(&raw)
            .with_context(|| format!("Invalid patch manifest JSON in {}", path.display()))
    };

    if let Some(patch_path) = explicit_patch {
        if !patch_path.is_file() {
            bail!("Patch file not found: {}", patch_path.display());
        }
        let bytes = fs::read(patch_path)
            .with_context(|| format!("Failed to read patch file {}", patch_path.display()))?;

        let manifest = if let Some(m_path) = explicit_manifest {
            manifest_from_path(m_path)?
        } else {
            let sidecar = patch_path.with_file_name("patch-manifest.json");
            if sidecar.is_file() {
                manifest_from_path(&sidecar)?
            } else {
                load_default_manifest()
            }
        };

        return Ok((
            ResolvedBytes {
                bytes: Cow::Owned(bytes),
                source_label: format!("file {}", patch_path.display()),
            },
            manifest,
        ));
    }

    if let Some(ext_patch) = find_external_file("undertale-overed-v1.08.bsdiff")
        .or_else(|| find_external_file("undertale-qol-v1.08.bsdiff"))
    {
        let bytes = fs::read(&ext_patch)
            .with_context(|| format!("Failed to read external patch {}", ext_patch.display()))?;
        let manifest = if let Some(m_path) = explicit_manifest {
            manifest_from_path(m_path)?
        } else {
            let sidecar = ext_patch.with_file_name("patch-manifest.json");
            if sidecar.is_file() {
                manifest_from_path(&sidecar)?
            } else {
                load_default_manifest()
            }
        };
        return Ok((
            ResolvedBytes {
                bytes: Cow::Owned(bytes),
                source_label: format!("external {}", ext_patch.display()),
            },
            manifest,
        ));
    }

    #[cfg(has_embedded_patch)]
    {
        let manifest = if let Some(m_path) = explicit_manifest {
            manifest_from_path(m_path)?
        } else {
            load_default_manifest()
        };
        return Ok((
            ResolvedBytes {
                bytes: Cow::Borrowed(EMBEDDED_PATCH_BYTES),
                source_label: "embedded delta patch".to_string(),
            },
            manifest,
        ));
    }

    #[cfg(not(has_embedded_patch))]
    bail!(
        "No delta patch payload found. Pass --patch <file.bsdiff>, place undertale-overed-v1.08.bsdiff next to the installer, or build with dist/ payloads present."
    );
}

pub fn resolve_gmloader_zip(explicit_zip: Option<&Path>) -> Result<ResolvedBytes> {
    if let Some(zip_path) = explicit_zip {
        if !zip_path.is_file() {
            bail!("GMLoader archive not found: {}", zip_path.display());
        }
        let bytes = fs::read(zip_path)
            .with_context(|| format!("Failed to read archive {}", zip_path.display()))?;
        return Ok(ResolvedBytes {
            bytes: Cow::Owned(bytes),
            source_label: format!("file {}", zip_path.display()),
        });
    }

    if let Some(ext_zip) = find_external_file("undertale-overed-gmloader.zip")
        .or_else(|| find_external_file("undertale-qol-gmloader.zip"))
    {
        let bytes = fs::read(&ext_zip)
            .with_context(|| format!("Failed to read external archive {}", ext_zip.display()))?;
        return Ok(ResolvedBytes {
            bytes: Cow::Owned(bytes),
            source_label: format!("external {}", ext_zip.display()),
        });
    }

    #[cfg(has_embedded_gmloader_zip)]
    {
        return Ok(ResolvedBytes {
            bytes: Cow::Borrowed(EMBEDDED_GMLOADER_ZIP_BYTES),
            source_label: "embedded GMLoader archive".to_string(),
        });
    }

    #[cfg(not(has_embedded_gmloader_zip))]
    bail!(
        "No GMLoader archive found. Pass --gmloader-zip <file.zip>, place undertale-overed-gmloader.zip next to the installer, or build with dist/ payloads present."
    );
}
