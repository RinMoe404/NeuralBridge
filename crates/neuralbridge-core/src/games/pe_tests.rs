use super::*;

#[test]
fn detects_unity_by_files() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("UnityPlayer.dll"), b"x").unwrap();
    assert_eq!(detect_engine(dir.path()), EngineKind::Unity);
}

#[test]
fn detects_anti_cheat_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let eac = dir.path().join("EasyAntiCheat");
    std::fs::create_dir_all(&eac).unwrap();
    std::fs::write(eac.join("EasyAntiCheat.exe"), b"x").unwrap();
    let detected = detect_anticheat(dir.path()).unwrap();
    assert_eq!(detected.id, "easy_anti_cheat");
    assert!(!detected.evidence.is_empty());
}

#[test]
fn executable_scoring_prefers_matching_name() {
    let dir = tempfile::tempdir().unwrap();
    let game = dir.path().join("Phasmophobia");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("UnityCrashHandler64.exe"), b"x").unwrap();
    std::fs::write(game.join("Phasmophobia.exe"), b"x").unwrap();
    let selected = select_executable(&collect_executables(&game, 3), &game).unwrap();
    assert_eq!(selected.file_name().unwrap(), "Phasmophobia.exe");
}

#[test]
fn pak_files_alone_do_not_imply_unreal() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("data.pak"), b"x").unwrap();
    std::fs::write(dir.path().join("game.exe"), b"x").unwrap();
    assert_eq!(detect_engine(dir.path()), EngineKind::Custom);
}

#[test]
fn ue_binaries_imply_unreal() {
    let dir = tempfile::tempdir().unwrap();
    let binaries = dir.path().join("Game/Binaries/Win64");
    std::fs::create_dir_all(&binaries).unwrap();
    std::fs::write(binaries.join("Game-Win64-Shipping.exe"), b"x").unwrap();
    assert_eq!(detect_engine(dir.path()), EngineKind::Unreal);
}
