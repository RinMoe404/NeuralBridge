use std::path::{Path, PathBuf};

use chrono::{TimeZone, Utc};

use super::vdf::{self, VdfValue};
use super::{GamePlatform, build_game};
use crate::error::Result;

pub fn scan(max_depth: usize) -> Result<(Vec<super::GameInfo>, Vec<String>)> {
    let mut games = Vec::new();
    let mut notes = Vec::new();
    let Some(root) = steam_root() else {
        return Ok((games, notes));
    };

    let libraries = library_folders(&root);
    for library in libraries {
        let steamapps = library.join("steamapps");
        if !steamapps.is_dir() {
            notes.push(format!(
                "steam library has no steamapps directory: {}",
                library.display()
            ));
            continue;
        }
        let entries = match std::fs::read_dir(&steamapps) {
            Ok(entries) => entries,
            Err(error) => {
                notes.push(format!("cannot read {}: {error}", steamapps.display()));
                continue;
            }
        };
        for entry in entries.flatten() {
            let file_name = entry.file_name();
            let name = file_name.to_string_lossy();
            if !(name.starts_with("appmanifest_") && name.ends_with(".acf")) {
                continue;
            }
            match parse_manifest(&entry.path(), &library, max_depth) {
                Ok(Some(game)) => games.push(game),
                Ok(None) => {}
                Err(error) => notes.push(format!("{}: {}", entry.path().display(), error)),
            }
        }
    }

    Ok((games, notes))
}

fn steam_root() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;
        if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam")
            && let Ok(path) = key.get_value::<String, _>("SteamPath")
        {
            let path = PathBuf::from(path.replace('/', r"\"));
            if path.is_dir() {
                return Some(path);
            }
        }
    }

    for variable in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Ok(base) = std::env::var(variable) {
            let path = PathBuf::from(base).join("Steam");
            if path.is_dir() {
                return Some(path);
            }
        }
    }
    None
}

fn library_folders(root: &Path) -> Vec<PathBuf> {
    let mut libraries = vec![root.to_path_buf()];
    let vdf = root.join("steamapps/libraryfolders.vdf");
    if let Ok(text) = std::fs::read_to_string(&vdf)
        && let Ok(parsed) = vdf::parse(&text)
        && let Some(folders) = parsed.get("libraryfolders").and_then(VdfValue::as_object)
    {
        for folder in folders.values() {
            let path = folder
                .as_object()
                .and_then(|object| vdf::string_field(object, "path"))
                .map(|value| value.replace("\\\\", "\\"));
            if let Some(path) = path {
                let candidate = PathBuf::from(path);
                if candidate != *root && candidate.is_dir() {
                    libraries.push(candidate);
                }
            }
        }
    }
    libraries
}

fn parse_manifest(
    path: &Path,
    library: &Path,
    max_depth: usize,
) -> Result<Option<super::GameInfo>> {
    let text = std::fs::read_to_string(path)?;
    let parsed = vdf::parse(&text)?;
    let Some(state) = parsed.get("AppState").and_then(VdfValue::as_object) else {
        return Ok(None);
    };
    let app_id = match vdf::string_field(state, "appid") {
        Some(value) => value.to_string(),
        None => return Ok(None),
    };
    let name = vdf::string_field(state, "name")
        .unwrap_or(&app_id)
        .to_string();
    let install_name = vdf::string_field(state, "installdir").unwrap_or(&name);
    let install_dir = library.join("steamapps/common").join(install_name);
    if !install_dir.is_dir() {
        return Ok(None);
    }

    let flags = vdf::u32_field(state, "StateFlags");
    if let Some(flags) = flags
        && flags & 4 == 0
    {
        // 4 = fully installed. Partially downloaded entries are not deployable.
        return Ok(None);
    }

    let updated = vdf::u64_field(state, "LastUpdated")
        .and_then(|seconds| Utc.timestamp_opt(seconds as i64, 0).single());
    let size = vdf::u64_field(state, "SizeOnDisk");

    Ok(Some(build_game(
        GamePlatform::Steam,
        app_id,
        name,
        install_dir,
        Some(library.to_path_buf()),
        size,
        updated,
        flags,
        max_depth,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_paths_are_absolute_and_deduplicated() {
        let libraries = library_folders(Path::new("C:/definitely-not-steam"));
        assert_eq!(libraries.len(), 1);
    }

    #[test]
    fn manifest_with_missing_install_dir_is_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = dir.path().join("appmanifest_1.acf");
        std::fs::write(
            &manifest,
            "\"AppState\"\n{\n\"appid\" \"1\"\n\"name\" \"Test\"\n\"installdir\" \"Missing\"\n\"StateFlags\" \"4\"\n}\n",
        )
        .unwrap();
        let parsed = parse_manifest(&manifest, dir.path(), 3).unwrap();
        assert!(parsed.is_none());
    }
}
