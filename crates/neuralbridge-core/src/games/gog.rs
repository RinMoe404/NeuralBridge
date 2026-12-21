use std::path::PathBuf;

use super::{GamePlatform, build_game};
use crate::error::Result;

#[cfg(windows)]
pub fn scan(max_depth: usize) -> Result<(Vec<super::GameInfo>, Vec<String>)> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

    let mut games = Vec::new();
    let mut notes = Vec::new();

    let roots: [(winreg::HKEY, &str); 3] = [
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\GOG.com\Games"),
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\GOG.com\Games"),
        (HKEY_CURRENT_USER, r"Software\GOG.com\Games"),
    ];

    for (root, path) in roots {
        let Ok(key) = RegKey::predef(root).open_subkey(path) else {
            continue;
        };
        for id in key.enum_keys().flatten() {
            let Ok(game_key) = key.open_subkey(&id) else {
                continue;
            };
            let install: String = match game_key.get_value("path") {
                Ok(value) => value,
                Err(_) => continue,
            };
            let install = PathBuf::from(install);
            if !install.is_dir() {
                continue;
            }
            let name: String = game_key
                .get_value("gameName")
                .unwrap_or_else(|_| id.clone());
            let app_id = game_key
                .get_value::<String, _>("gameID")
                .unwrap_or_else(|_| id.clone());
            let exe: Option<String> = game_key.get_value("exe").ok();
            let mut game = build_game(
                GamePlatform::Gog,
                app_id,
                name,
                install.clone(),
                None,
                None,
                None,
                None,
                max_depth,
            );
            if let Some(exe) = exe {
                let candidate = install.join(exe.replace('/', r"\"));
                if candidate.is_file() {
                    game.executable = Some(candidate);
                }
            }
            games.push(game);
        }
    }
    if games.is_empty() {
        notes.push("no GOG installations were found in the registry".to_string());
    }
    Ok((games, notes))
}

#[cfg(not(windows))]
pub fn scan(_max_depth: usize) -> Result<(Vec<super::GameInfo>, Vec<String>)> {
    Ok((
        Vec::new(),
        vec!["GOG scanning is only implemented on Windows".to_string()],
    ))
}
