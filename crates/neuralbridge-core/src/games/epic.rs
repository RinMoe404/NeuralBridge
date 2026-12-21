use std::path::{Path, PathBuf};

use chrono::Utc;

use super::{GamePlatform, build_game};
use crate::error::Result;

pub fn scan(max_depth: usize) -> Result<(Vec<super::GameInfo>, Vec<String>)> {
    let mut games = Vec::new();
    let mut notes = Vec::new();
    let Some(manifests) = manifest_dir() else {
        return Ok((games, notes));
    };
    if !manifests.is_dir() {
        return Ok((games, notes));
    }

    let entries = std::fs::read_dir(&manifests)?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("item") {
            continue;
        }
        match parse_item(&path, max_depth) {
            Ok(Some(game)) => games.push(game),
            Ok(None) => {}
            Err(error) => notes.push(format!("{}: {}", path.display(), error)),
        }
    }
    Ok((games, notes))
}

fn manifest_dir() -> Option<PathBuf> {
    let program_data = std::env::var("ProgramData").ok()?;
    Some(
        PathBuf::from(program_data)
            .join("Epic Games Launcher")
            .join("Data")
            .join("Manifests"),
    )
}

fn parse_item(path: &Path, max_depth: usize) -> Result<Option<super::GameInfo>> {
    let text = std::fs::read_to_string(path)?;
    let value: serde_json::Value = serde_json::from_str(&text)?;
    let Some(object) = value.as_object() else {
        return Ok(None);
    };

    let field = |key: &str| -> Option<&str> {
        object
            .get(key)
            .and_then(|value| value.as_str())
            .filter(|value| !value.trim().is_empty())
    };

    let app_name = match field("AppName") {
        Some(value) => value.to_string(),
        None => return Ok(None),
    };
    if object
        .get("bIsIncompleteInstall")
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
    {
        return Ok(None);
    }

    let install_location = match field("InstallLocation") {
        Some(value) => PathBuf::from(value),
        None => return Ok(None),
    };
    if !install_location.is_dir() {
        return Ok(None);
    }

    let name = field("DisplayName").unwrap_or(&app_name).to_string();
    let executable = field("LaunchExecutable").map(|value| install_location.join(value));
    let executable = executable.filter(|path| path.is_file());
    let updated = std::fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .map(chrono::DateTime::<Utc>::from);

    let mut game = build_game(
        GamePlatform::Epic,
        app_name,
        name,
        install_location,
        None,
        None,
        updated,
        None,
        max_depth,
    );
    if let Some(executable) = executable {
        game.executable = Some(executable);
    }
    Ok(Some(game))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_epic_manifest_shape() {
        let dir = tempfile::tempdir().unwrap();
        let install = dir.path().join("Game");
        std::fs::create_dir_all(&install).unwrap();
        std::fs::write(install.join("Game.exe"), b"x").unwrap();
        let manifest = dir.path().join("test.item");
        let json = format!(
            r#"{{"DisplayName":"Test Game","InstallLocation":"{}","AppName":"TestApp","LaunchExecutable":"Game.exe"}}"#,
            install.display().to_string().replace('\\', "\\\\")
        );
        std::fs::write(&manifest, json).unwrap();
        let game = parse_item(&manifest, 3).unwrap().unwrap();
        assert_eq!(game.id, "epic:TestApp");
        assert_eq!(game.name, "Test Game");
        assert!(game.executable.as_ref().unwrap().ends_with("Game.exe"));
    }
}
