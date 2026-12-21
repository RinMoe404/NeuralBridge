use crate::deploy::{DeploymentPlan, FileOperationKind, PlannedOperation};
use crate::games::{EngineKind, GameInfo, GameKind, GamePlatform, RenderApi};
use crate::util::sha256_file;

fn game(root: &std::path::Path) -> GameInfo {
    GameInfo {
        id: "manual:test".into(),
        platform: GamePlatform::Manual,
        app_id: "test".into(),
        name: "Fixture Game".into(),
        kind: GameKind::Game,
        install_dir: root.to_path_buf(),
        executable: None,
        library_root: None,
        size_on_disk: None,
        last_updated: None,
        engine: EngineKind::Custom,
        render_apis: vec![RenderApi::Dx12],
        anticheat: None,
        dlss_files: Vec::new(),
        state_flags: None,
        warnings: Vec::new(),
    }
}

fn plan(root: &std::path::Path) -> DeploymentPlan {
    let ini = root.join("OptiScaler.ini");
    let original = sha256_file(&ini).unwrap();
    DeploymentPlan {
        game_id: "manual:test".into(),
        game_name: "Fixture Game".into(),
        game_root: root.to_path_buf(),
        provider_id: "fixture".into(),
        provider_version: "1.0".into(),
        injection_method: "proxy-dll".into(),
        proxy_dll: Some("dxgi.dll".into()),
        operations: vec![
            PlannedOperation {
                kind: FileOperationKind::Write,
                relative_target: "dxgi.dll".into(),
                source_file: None,
                inline_content: Some("proxy bytes".into()),
                expected_existing_sha256: None,
                description: "write proxy".into(),
            },
            PlannedOperation {
                kind: FileOperationKind::Replace,
                relative_target: "OptiScaler.ini".into(),
                source_file: None,
                inline_content: Some("[Upscalers]\nDx12Upscaler=dlss\n".into()),
                expected_existing_sha256: Some(original),
                description: "replace ini".into(),
            },
        ],
        conflicts: Vec::new(),
        warnings: Vec::new(),
    }
}

#[test]
fn apply_and_rollback_restore_the_fixture() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("OptiScaler.ini"), b"original").unwrap();
    let game = game(root);
    let plan = plan(root);
    let paths = crate::config::DataPaths::resolve(Some(dir.path())).unwrap();
    paths.ensure().unwrap();
    let mut config = crate::config::NeuralBridgeConfig::default();
    config.allow_game_modification = true;
    let service = crate::deploy::DeploymentService::new(paths.clone());
    let record = service.apply(&plan, &game, &config, true).unwrap();
    assert_eq!(record.files.len(), 2);
    assert_eq!(
        std::fs::read_to_string(root.join("OptiScaler.ini")).unwrap(),
        "[Upscalers]\nDx12Upscaler=dlss\n"
    );
    assert_eq!(
        std::fs::read_to_string(root.join("dxgi.dll")).unwrap(),
        "proxy bytes"
    );

    service.rollback(&record.transaction_id).unwrap();
    assert_eq!(
        std::fs::read_to_string(root.join("OptiScaler.ini")).unwrap(),
        "original"
    );
    assert!(!root.join("dxgi.dll").exists());
}

#[test]
fn rollback_refuses_modified_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("OptiScaler.ini"), b"original").unwrap();
    let game = game(root);
    let plan = plan(root);
    let paths = crate::config::DataPaths::resolve(Some(dir.path())).unwrap();
    paths.ensure().unwrap();
    let mut config = crate::config::NeuralBridgeConfig::default();
    config.allow_game_modification = true;
    let service = crate::deploy::DeploymentService::new(paths.clone());
    let record = service.apply(&plan, &game, &config, true).unwrap();
    std::fs::write(root.join("OptiScaler.ini"), b"user changed").unwrap();
    let error = service.rollback(&record.transaction_id).unwrap_err();
    assert_eq!(
        error.code(),
        crate::error::codes::TRANSACTION_ROLLBACK_CONFLICT
    );
}

#[test]
fn rollback_prunes_directories_created_by_nested_writes() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let plan = DeploymentPlan {
        game_id: "manual:test".into(),
        game_name: "Fixture Game".into(),
        game_root: root.to_path_buf(),
        provider_id: "fixture".into(),
        provider_version: "1.0".into(),
        injection_method: "test".into(),
        proxy_dll: None,
        operations: vec![PlannedOperation {
            kind: FileOperationKind::Write,
            relative_target: "sub/dir/nested.dll".into(),
            source_file: None,
            inline_content: Some("nested".into()),
            expected_existing_sha256: None,
            description: "nested write".into(),
        }],
        conflicts: Vec::new(),
        warnings: Vec::new(),
    };
    let paths = crate::config::DataPaths::resolve(Some(root)).unwrap();
    paths.ensure().unwrap();
    let mut config = crate::config::NeuralBridgeConfig::default();
    config.allow_game_modification = true;
    let service = crate::deploy::DeploymentService::new(paths.clone());
    let record = service.apply(&plan, &game(root), &config, true).unwrap();
    assert!(root.join("sub/dir/nested.dll").is_file());
    service.rollback(&record.transaction_id).unwrap();
    assert!(!root.join("sub").exists());
}

#[test]
fn rollback_cleans_provider_runtime_logs() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("OptiScaler.log"), b"runtime log").unwrap();
    let adapter = crate::providers::adapter_for("optiscaler-dlssnr").unwrap();
    let removed = adapter.cleanup_after_rollback(root);
    assert_eq!(removed, vec!["OptiScaler.log".to_string()]);
    assert!(!root.join("OptiScaler.log").exists());
}
