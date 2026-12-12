#![forbid(unsafe_code)]

mod assets;
mod gui;
mod localize;
mod patch;
mod soundtrack;
mod steam;

use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand, ValueEnum};

use crate::assets::{
    load_default_manifest, resolve_gmloader_zip, resolve_patch, resolve_sdl3_xinput_dll,
    INPUT_FUSION_INI_BYTES, INPUT_FUSION_LICENSE_BYTES,
};
use crate::patch::{
    generate_bsdiff_patch, inspect_install_state, install_direct_patch, install_gmloader_overlay,
    install_sdl3_proxy, uninstall_mod,
};
#[cfg(target_os = "linux")]
use crate::patch::LINUX_DLL_OVERRIDE_LAUNCH_OPT;
use crate::steam::{detect_save_dir, detect_undertale_installs, infer_steam_root, BuildKind};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliInstallMode {
    Direct,
    Gmloader,
}

#[derive(Debug, Parser)]
#[command(
    name = "undertale-overed-installer",
    version,
    about = "Cross-platform installer for Undertale Overed (Windows, Linux, Steam Deck, macOS)"
)]
struct Cli {
    /// Pre-fill or target an Undertale game directory (launches GUI when no subcommand is given)
    #[arg(long, global = true, value_name = "DIR")]
    game_dir: Option<PathBuf>,

    /// Path to a FLAC/audio soundtrack album folder for music replacement
    #[arg(long, global = true, visible_alias = "ost", value_name = "DIR")]
    soundtrack: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Detect Steam Undertale installations and save directories
    Detect,

    /// Inspect the current mod installation state in the game directory
    Status,

    /// Install Undertale Overed (direct bsdiff patch by default, or GMLoader overlay)
    Install {
        #[arg(long, value_enum, default_value_t = CliInstallMode::Direct)]
        mode: CliInstallMode,

        /// Explicit path to a .bsdiff patch file
        #[arg(long, value_name = "FILE")]
        patch: Option<PathBuf>,

        /// Explicit path to a patch-manifest.json file
        #[arg(long, value_name = "FILE")]
        manifest: Option<PathBuf>,

        /// Explicit path to a GMLoader mods .zip archive
        #[arg(long, value_name = "FILE")]
        gmloader_zip: Option<PathBuf>,

        /// Reinstall using a verified vanilla backup if already modded
        #[arg(long)]
        force: bool,

        /// Merge an existing Undertale v1.08 localization data.win (Direct Patch mode only)
        #[arg(long, visible_alias = "loc", value_name = "FILE")]
        localization: Option<PathBuf>,

        /// Ogg Vorbis encoding quality (0..10, default 9) when replacing soundtrack tracks
        #[arg(
            long,
            default_value_t = crate::soundtrack::DEFAULT_VORBIS_QUALITY,
            value_name = "0..10"
        )]
        audio_quality: u8,

        /// Keep AutoGameStart unchanged in GMLoader.ini instead of setting AutoGameStart=false
        #[arg(long)]
        keep_autogamestart: bool,

        /// Skip installing the bundled SDL3 controller proxy (xinput1_3.dll via InputFusion)
        #[arg(long)]
        no_sdl3_proxy: bool,
    },

    /// Replace or restore Undertale's music tracks from a FLAC/audio soundtrack folder
    ReplaceSoundtrack {
        /// Ogg Vorbis encoding quality (0..10, default 9)
        #[arg(
            long,
            default_value_t = crate::soundtrack::DEFAULT_VORBIS_QUALITY,
            value_name = "0..10"
        )]
        quality: u8,

        /// Restore original vanilla music files from soundtrack.vanilla.bak
        #[arg(long)]
        restore: bool,
    },

    /// Restore vanilla data.win and any replaced soundtrack tracks from verified backup
    Uninstall,

    /// Generate and round-trip verify a bsdiff patch from vanilla and patched data.win
    GeneratePatch {
        #[arg(long, value_name = "FILE")]
        vanilla: PathBuf,

        #[arg(long, value_name = "FILE")]
        patched: PathBuf,

        #[arg(long, value_name = "FILE")]
        output: PathBuf,

        #[arg(long, value_name = "FILE")]
        manifest: PathBuf,
    },
}

fn resolve_target_game_dir(explicit: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(dir) = explicit {
        return Ok(dir);
    }

    let installs = detect_undertale_installs();
    if let Some(win) = installs
        .iter()
        .find(|i| i.build_kind == BuildKind::WindowsBuild)
    {
        return Ok(win.path.clone());
    }
    if let Some(any) = installs.first() {
        return Ok(any.path.clone());
    }

    bail!("Could not find an Undertale Steam folder automatically. Pass --game-dir <PATH>.")
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        None => gui::run_gui(cli.game_dir, cli.soundtrack),
        Some(Commands::Detect) => {
            let installs = detect_undertale_installs();
            if installs.is_empty() {
                println!("No Undertale Steam installations detected.");
                return Ok(());
            }
            for (idx, inst) in installs.iter().enumerate() {
                println!(
                    "[{}] {} ({})",
                    idx + 1,
                    inst.path.display(),
                    inst.build_kind.label()
                );
                if let Some(save) = &inst.save_dir {
                    println!("    Saves/config: {}", save.display());
                }
            }
            Ok(())
        }
        Some(Commands::Status) => {
            let game_dir = resolve_target_game_dir(cli.game_dir)?;
            let manifest = load_default_manifest();
            let insp = inspect_install_state(&game_dir, &manifest)?;
            println!("Folder:   {}", insp.game_dir.display());
            println!("State:    {}", insp.state.label());
            if let Some(hash) = &insp.data_win_sha256 {
                println!(
                    "data.win: {} ({} bytes)",
                    hash,
                    insp.data_win_size.unwrap_or(0)
                );
            }
            if let Some(bak) = &insp.backup_path {
                println!("Backup:   {}", bak.display());
            }
            if let Some(loc) = &insp.installed_localization {
                println!("Loc:      {loc}");
            }
            if let Some(ost) = &insp.installed_soundtrack {
                println!(
                    "OST:      {} ({} tracks, Mad Mew Mew: {})",
                    ost.album_name,
                    ost.replaced_count,
                    if ost.has_mewmew { "yes" } else { "fallback" }
                );
            }
            println!("GMLoader: {} (mods/: {})", insp.has_gmloader_exe, insp.has_mods_dir);
            println!(
                "SDL3 Pad: {}",
                if insp.has_managed_sdl3_proxy {
                    "installed (xinput1_3.dll via InputFusion)"
                } else if insp.has_sdl3_proxy {
                    "external xinput1_3.dll present"
                } else {
                    "not installed"
                }
            );
            #[cfg(target_os = "linux")]
            println!("Launch:   {LINUX_DLL_OVERRIDE_LAUNCH_OPT}");
            if let Some(val) = &insp.gmloader_ini_autogamestart {
                println!("AutoGameStart={val}");
            }
            if let Some(save_dir) =
                detect_save_dir(infer_steam_root(&game_dir).as_deref(), &game_dir)
            {
                println!("Saves:    {}", save_dir.display());
            }
            Ok(())
        }
        Some(Commands::Install {
            mode,
            patch,
            manifest,
            gmloader_zip,
            force,
            localization,
            audio_quality,
            keep_autogamestart,
            no_sdl3_proxy,
        }) => {
            let game_dir = resolve_target_game_dir(cli.game_dir)?;
            let mut log = |msg: &str| println!("{msg}");

            let mut used_manifest = load_default_manifest();
            let mut insp = match mode {
                CliInstallMode::Direct => {
                    let (payload, resolved_manifest) =
                        resolve_patch(patch.as_deref(), manifest.as_deref())?;
                    used_manifest = resolved_manifest.clone();
                    println!("Loaded {} ({} bytes).", payload.source_label, payload.bytes.len());
                    install_direct_patch(
                        &game_dir,
                        &payload.bytes,
                        &resolved_manifest,
                        localization.as_deref(),
                        force,
                        &mut log,
                    )?
                }
                CliInstallMode::Gmloader => {
                    if localization.is_some() {
                        bail!("--localization is only supported with --mode direct.");
                    }
                    let payload = resolve_gmloader_zip(gmloader_zip.as_deref())?;
                    println!("Loaded {} ({} bytes).", payload.source_label, payload.bytes.len());
                    install_gmloader_overlay(
                        &game_dir,
                        &payload.bytes,
                        &used_manifest,
                        !keep_autogamestart,
                        &mut log,
                    )?
                }
            };
            if !no_sdl3_proxy {
                if let Some(dll_payload) = resolve_sdl3_xinput_dll() {
                    install_sdl3_proxy(
                        &game_dir,
                        &dll_payload.bytes,
                        INPUT_FUSION_INI_BYTES,
                        INPUT_FUSION_LICENSE_BYTES,
                        &mut log,
                    )?;
                    insp = inspect_install_state(&game_dir, &used_manifest)?;
                }
            }
            if let Some(ost_dir) = cli.soundtrack.as_deref() {
                let meta = soundtrack::install_soundtrack(
                    &game_dir,
                    ost_dir,
                    audio_quality.min(10),
                    &mut log,
                )?;
                insp.installed_soundtrack = Some(meta);
            }
            println!("Final state: {}", insp.state.label());
            if let Some(loc) = &insp.installed_localization {
                println!("Localization: {loc}");
            }
            if let Some(ost) = &insp.installed_soundtrack {
                println!(
                    "Soundtrack: {} ({} tracks, Mad Mew Mew: {})",
                    ost.album_name,
                    ost.replaced_count,
                    if ost.has_mewmew { "yes" } else { "fallback" }
                );
            }
            Ok(())
        }
        Some(Commands::ReplaceSoundtrack { quality, restore }) => {
            let game_dir = resolve_target_game_dir(cli.game_dir)?;
            let mut log = |msg: &str| println!("{msg}");
            if restore {
                let count = soundtrack::restore_soundtrack(&game_dir, &mut log)?;
                if count == 0 {
                    println!("No soundtrack backup found in {}.", game_dir.display());
                }
                return Ok(());
            }
            let ost_dir = match cli.soundtrack {
                Some(dir) => dir,
                None => soundtrack::detect_soundtrack_dirs(Some(&game_dir))
                    .into_iter()
                    .next()
                    .context(
                        "No Undertale soundtrack folder found automatically. Pass --soundtrack <DIR>.",
                    )?,
            };
            let meta = soundtrack::install_soundtrack(&game_dir, &ost_dir, quality.min(10), &mut log)?;
            println!(
                "Replaced {} tracks from {} (Mad Mew Mew: {}).",
                meta.replaced_count,
                meta.album_name,
                if meta.has_mewmew { "yes" } else { "fallback" }
            );
            Ok(())
        }
        Some(Commands::Uninstall) => {
            let game_dir = resolve_target_game_dir(cli.game_dir)?;
            let manifest = load_default_manifest();
            let mut log = |msg: &str| println!("{msg}");
            let insp = uninstall_mod(&game_dir, &manifest, &mut log)?;
            println!("Final state: {}", insp.state.label());
            Ok(())
        }
        Some(Commands::GeneratePatch {
            vanilla,
            patched,
            output,
            manifest,
        }) => {
            let generated = generate_bsdiff_patch(&vanilla, &patched, &output, &manifest)
                .context("Failed to generate bsdiff patch")?;
            println!("Generated patch:    {}", output.display());
            println!("Generated manifest: {}", manifest.display());
            println!("Vanilla SHA-256:    {}", generated.vanilla_sha256);
            println!(
                "Patched SHA-256:    {}",
                generated.patched_sha256.as_deref().unwrap_or("")
            );
            println!(
                "Patch SHA-256:      {}",
                generated.patch_sha256.as_deref().unwrap_or("")
            );
            Ok(())
        }
    }
}
