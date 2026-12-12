use std::collections::HashSet;
#[cfg(target_os = "linux")]
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildKind {
    WindowsBuild,
    LinuxNativeDepot,
    MacAppBundle,
}

impl BuildKind {
    pub fn label(self) -> &'static str {
        match self {
            BuildKind::WindowsBuild => "Windows v1.08 / Proton",
            BuildKind::LinuxNativeDepot => "Linux Native Depot (game.unx)",
            BuildKind::MacAppBundle => "macOS App Bundle",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndertaleInstall {
    pub path: PathBuf,
    pub build_kind: BuildKind,
    pub steam_root: Option<PathBuf>,
    pub save_dir: Option<PathBuf>,
}

/// Parses Steam's `libraryfolders.vdf` (both legacy numeric-key and modern `"path"` syntax).
pub fn parse_libraryfolders_vdf(content: &str) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        let tokens = extract_quoted_tokens(trimmed);
        if tokens.len() >= 2 {
            let key = tokens[0].as_str();
            let val = tokens[1].as_str();
            let is_path_entry = key.eq_ignore_ascii_case("path")
                || (key.chars().all(|c| c.is_ascii_digit()) && looks_like_path(val));
            if is_path_entry {
                let unescaped = val.replace("\\\\", "\\");
                if !unescaped.is_empty() {
                    paths.push(PathBuf::from(unescaped));
                }
            }
        }
    }
    paths
}

fn looks_like_path(s: &str) -> bool {
    if s.starts_with('/') {
        return true;
    }
    let bytes = s.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
}

fn extract_quoted_tokens(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            let mut buf = String::new();
            while let Some(inner) = chars.next() {
                if inner == '\\' {
                    if let Some(next_ch) = chars.next() {
                        buf.push('\\');
                        buf.push(next_ch);
                    }
                } else if inner == '"' {
                    break;
                } else {
                    buf.push(inner);
                }
            }
            tokens.push(buf);
        }
    }
    tokens
}

pub fn detect_steam_roots() -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    #[cfg(target_os = "linux")]
    {
        if let Some(home) = dirs::home_dir() {
            candidates.push(home.join(".local/share/Steam"));
            candidates.push(home.join(".steam/steam"));
            candidates.push(home.join(".steam/debian-installation"));
            candidates.push(home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
            candidates.push(home.join(".var/app/com.valvesoftware.Steam/.steam/steam"));
        }
        if let Ok(xdg_data) = env::var("XDG_DATA_HOME") {
            candidates.push(PathBuf::from(xdg_data).join("Steam"));
        }
    }

    #[cfg(target_os = "windows")]
    {
        use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        use winreg::RegKey;

        if let Ok(hkcu) = RegKey::predef(HKEY_CURRENT_USER).open_subkey("Software\\Valve\\Steam") {
            if let Ok(steam_path) = hkcu.get_value::<String, _>("SteamPath") {
                candidates.push(PathBuf::from(steam_path));
            }
        }
        if let Ok(hklm) =
            RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey("SOFTWARE\\WOW6432Node\\Valve\\Steam")
        {
            if let Ok(install_path) = hklm.get_value::<String, _>("InstallPath") {
                candidates.push(PathBuf::from(install_path));
            }
        }
        candidates.push(PathBuf::from(r"C:\Program Files (x86)\Steam"));
        candidates.push(PathBuf::from(r"C:\Program Files\Steam"));
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(home) = dirs::home_dir() {
            candidates.push(home.join("Library/Application Support/Steam"));
        }
    }

    let mut seen = HashSet::new();
    let mut roots = Vec::new();
    for path in candidates {
        if path.is_dir() {
            let key = path.canonicalize().unwrap_or_else(|_| path.clone());
            if seen.insert(key) {
                roots.push(path);
            }
        }
    }
    roots
}

pub fn classify_undertale_dir(dir: &Path) -> Option<BuildKind> {
    if !dir.is_dir() {
        return None;
    }
    if dir.join("data.win").is_file() || dir.join("UNDERTALE.exe").is_file() {
        return Some(BuildKind::WindowsBuild);
    }
    if dir.join("assets").join("game.unx").is_file() || dir.join("runner").is_file() {
        return Some(BuildKind::LinuxNativeDepot);
    }
    if dir.join("UNDERTALE.app").is_dir() || dir.join("Contents/Resources/game.ios").is_file() {
        return Some(BuildKind::MacAppBundle);
    }
    None
}

pub fn infer_steam_root(game_dir: &Path) -> Option<PathBuf> {
    for ancestor in game_dir.ancestors() {
        if ancestor
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case("steamapps"))
        {
            return ancestor.parent().map(Path::to_path_buf);
        }
    }
    None
}

pub fn detect_save_dir(steam_root: Option<&Path>, game_dir: &Path) -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        let root_candidates: Vec<PathBuf> = steam_root
            .map(Path::to_path_buf)
            .into_iter()
            .chain(infer_steam_root(game_dir))
            .chain(detect_steam_roots())
            .collect();

        for root in &root_candidates {
            let pfx_save = root
                .join("steamapps/compatdata/391540/pfx/drive_c/users/steamuser/AppData/Local/UNDERTALE");
            if pfx_save.is_dir() {
                return Some(pfx_save);
            }
        }
        if let Some(root) = root_candidates.first() {
            return Some(
                root.join(
                    "steamapps/compatdata/391540/pfx/drive_c/users/steamuser/AppData/Local/UNDERTALE",
                ),
            );
        }
        return dirs::config_dir().map(|d| d.join("UNDERTALE"));
    }

    #[cfg(target_os = "windows")]
    {
        let _ = (steam_root, game_dir);
        dirs::data_local_dir().map(|d| d.join("UNDERTALE"))
    }

    #[cfg(target_os = "macos")]
    {
        let _ = (steam_root, game_dir);
        dirs::data_dir().map(|d| d.join("com.tobyfox.undertale"))
    }
}

pub fn detect_undertale_installs() -> Vec<UndertaleInstall> {
    let steam_roots = detect_steam_roots();
    detect_undertale_installs_from_roots(&steam_roots)
}

pub fn detect_undertale_installs_from_roots(steam_roots: &[PathBuf]) -> Vec<UndertaleInstall> {
    let mut seen_games = HashSet::new();
    let mut installs = Vec::new();

    for root in steam_roots {
        let mut libraries = vec![root.clone()];
        for vdf_rel in ["steamapps/libraryfolders.vdf", "config/libraryfolders.vdf"] {
            let vdf_path = root.join(vdf_rel);
            if let Ok(content) = fs::read_to_string(&vdf_path) {
                for parsed in parse_libraryfolders_vdf(&content) {
                    if parsed.is_dir() {
                        libraries.push(parsed);
                    }
                }
            }
        }

        for lib in libraries {
            for folder_name in ["Undertale", "UNDERTALE"] {
                let candidate = lib.join("steamapps").join("common").join(folder_name);
                if let Some(build_kind) = classify_undertale_dir(&candidate) {
                    let canon = candidate.canonicalize().unwrap_or_else(|_| candidate.clone());
                    if seen_games.insert(canon) {
                        let save_dir = detect_save_dir(Some(root), &candidate);
                        installs.push(UndertaleInstall {
                            path: candidate,
                            build_kind,
                            steam_root: Some(root.clone()),
                            save_dir,
                        });
                    }
                }
            }
        }
    }

    installs.sort_by_key(|i| match i.build_kind {
        BuildKind::WindowsBuild => 0,
        BuildKind::MacAppBundle => 1,
        BuildKind::LinuxNativeDepot => 2,
    });

    installs
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn parses_modern_and_legacy_libraryfolders_vdf() {
        let modern = r#"
"libraryfolders"
{
	"0"
	{
		"path"		"/home/deck/.local/share/Steam"
		"label"		""
	}
	"1"
	{
		"path"		"/run/media/mmcblk0p1/SteamLibrary"
		"contentid"	"123456"
	}
	"2"
	{
		"path"		"D:\\SteamLibrary"
	}
}
"#;
        let parsed = parse_libraryfolders_vdf(modern);
        assert_eq!(
            parsed,
            vec![
                PathBuf::from("/home/deck/.local/share/Steam"),
                PathBuf::from("/run/media/mmcblk0p1/SteamLibrary"),
                PathBuf::from(r"D:\SteamLibrary"),
            ]
        );

        let legacy = r#"
"LibraryFolders"
{
	"TimeNextStatsReport"		"1700000000"
	"ContentStatsID"		"-1234567890"
	"1"		"/mnt/games/SteamLibrary"
}
"#;
        let parsed_legacy = parse_libraryfolders_vdf(legacy);
        assert_eq!(parsed_legacy, vec![PathBuf::from("/mnt/games/SteamLibrary")]);
    }

    #[test]
    fn detects_windows_and_linux_native_depots() {
        let tmp = TempDir::new().unwrap();
        let steam_root = tmp.path().join("Steam");
        let extra_lib = tmp.path().join("SDCard");

        let win_game = steam_root.join("steamapps/common/Undertale");
        let linux_game = extra_lib.join("steamapps/common/Undertale");
        fs::create_dir_all(&win_game).unwrap();
        fs::create_dir_all(linux_game.join("assets")).unwrap();
        fs::create_dir_all(steam_root.join("steamapps")).unwrap();

        fs::write(win_game.join("data.win"), b"FORM1234").unwrap();
        fs::write(linux_game.join("assets/game.unx"), b"FORM5678").unwrap();

        let vdf = format!(
            "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\" \"{}\"\n\t}}\n\t\"1\"\n\t{{\n\t\t\"path\" \"{}\"\n\t}}\n}}\n",
            steam_root.display(),
            extra_lib.display()
        );
        fs::write(steam_root.join("steamapps/libraryfolders.vdf"), vdf).unwrap();

        let found = detect_undertale_installs_from_roots(&[steam_root]);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].build_kind, BuildKind::WindowsBuild);
        assert_eq!(found[1].build_kind, BuildKind::LinuxNativeDepot);
    }
}
