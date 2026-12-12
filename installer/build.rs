use std::env;
use std::path::{Path, PathBuf};

fn resolve_candidate(env_keys: &[&str], default_rel: &Path) -> Option<PathBuf> {
    for env_key in env_keys {
        println!("cargo:rerun-if-env-changed={env_key}");
        if let Ok(val) = env::var(env_key) {
            let p = PathBuf::from(val);
            if p.is_file() {
                return p.canonicalize().ok().or(Some(p));
            }
        }
    }
    if default_rel.is_file() {
        return default_rel.canonicalize().ok().or_else(|| Some(default_rel.to_path_buf()));
    }
    None
}

fn main() {
    println!("cargo:rustc-check-cfg=cfg(has_embedded_patch)");
    println!("cargo:rustc-check-cfg=cfg(has_embedded_gmloader_zip)");
    println!("cargo:rustc-check-cfg=cfg(has_embedded_sdl3_proxy)");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let repo_root = manifest_dir.parent().unwrap_or(&manifest_dir);
    let dist_dir = repo_root.join("dist");

    let default_patch = dist_dir.join("undertale-overed-v1.08.bsdiff");
    let default_manifest = dist_dir.join("patch-manifest.json");
    let default_zip = dist_dir.join("undertale-overed-gmloader.zip");
    let default_sdl3_dll = dist_dir.join("inputfusion-x86-xinput1_3.dll");

    println!("cargo:rerun-if-changed={}", dist_dir.display());
    println!("cargo:rerun-if-changed={}", default_patch.display());
    println!("cargo:rerun-if-changed={}", default_manifest.display());
    println!("cargo:rerun-if-changed={}", default_zip.display());
    println!("cargo:rerun-if-changed={}", default_sdl3_dll.display());

    let patch_path = resolve_candidate(
        &["UNDERTALE_OVERED_PATCH", "UNDERTALE_QOL_PATCH"],
        &default_patch,
    );
    let patch_manifest_path = resolve_candidate(
        &["UNDERTALE_OVERED_MANIFEST", "UNDERTALE_QOL_MANIFEST"],
        &default_manifest,
    );

    if let (Some(patch), Some(manifest)) = (patch_path, patch_manifest_path) {
        println!("cargo:rerun-if-changed={}", patch.display());
        println!("cargo:rerun-if-changed={}", manifest.display());
        println!("cargo:rustc-cfg=has_embedded_patch");
        println!("cargo:rustc-env=EMBEDDED_PATCH_PATH={}", patch.display());
        println!("cargo:rustc-env=EMBEDDED_MANIFEST_PATH={}", manifest.display());
    }

    if let Some(zip_path) = resolve_candidate(
        &["UNDERTALE_OVERED_GMLOADER_ZIP", "UNDERTALE_QOL_GMLOADER_ZIP"],
        &default_zip,
    ) {
        println!("cargo:rerun-if-changed={}", zip_path.display());
        println!("cargo:rustc-cfg=has_embedded_gmloader_zip");
        println!(
            "cargo:rustc-env=EMBEDDED_GMLOADER_ZIP_PATH={}",
            zip_path.display()
        );
    }

    if let Some(dll_path) = resolve_candidate(
        &["UNDERTALE_OVERED_SDL3_XINPUT"],
        &default_sdl3_dll,
    ) {
        println!("cargo:rerun-if-changed={}", dll_path.display());
        println!("cargo:rustc-cfg=has_embedded_sdl3_proxy");
        println!(
            "cargo:rustc-env=EMBEDDED_SDL3_XINPUT_PATH={}",
            dll_path.display()
        );
    }
}
