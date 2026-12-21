use std::path::PathBuf;

use chrono::Utc;

use crate::games::{EngineKind, GameInfo, GameKind, GamePlatform, RenderApi};
use crate::providers::{ProviderInstallation, ProviderResourceRef, adapter_for};
use crate::resources::ResourceCatalog;

fn game(root: &std::path::Path) -> GameInfo {
    GameInfo {
        id: "manual:provider-test".into(),
        platform: GamePlatform::Manual,
        app_id: "provider-test".into(),
        name: "Provider Fixture".into(),
        kind: GameKind::Game,
        install_dir: root.to_path_buf(),
        executable: None,
        library_root: None,
        size_on_disk: None,
        last_updated: None,
        engine: EngineKind::Custom,
        render_apis: vec![RenderApi::Dx12, RenderApi::Dx11],
        anticheat: None,
        dlss_files: Vec::new(),
        state_flags: None,
        warnings: Vec::new(),
    }
}

fn installation(root: &std::path::Path) -> ProviderInstallation {
    ProviderInstallation {
        id: "optiscaler".into(),
        name: "OptiScaler".into(),
        version: "0.9.5".into(),
        install_dir: root.to_path_buf(),
        installed_at: Utc::now(),
        manifest_sha256: "0".repeat(64),
        resources: vec![ProviderResourceRef {
            id: "optiscaler".into(),
            version: "0.9.5".into(),
        }],
    }
}

fn prepare_provider(root: &std::path::Path) -> PathBuf {
    let dir = root.join("provider/resources/optiscaler");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("OptiScaler.dll"), b"fixture dll").unwrap();
    std::fs::write(dir.join("OptiScaler.ini"), b"upstream ini").unwrap();
    dir
}

#[test]
fn embedded_manifests_reference_real_resources() {
    let catalog = ResourceCatalog::embedded().unwrap();
    let manifests = crate::providers::ProviderManifest::embedded().unwrap();
    assert!(manifests.len() >= 3);
    for manifest in &manifests {
        manifest.validate(&catalog).unwrap();
        assert!(adapter_for(&manifest.id).is_some());
    }
}

#[test]
fn optiscaler_plan_selects_a_free_proxy() {
    let dir = tempfile::tempdir().unwrap();
    let provider_root = dir.path().join("provider");
    prepare_provider(&provider_root);
    let game_root = dir.path().join("game");
    std::fs::create_dir_all(&game_root).unwrap();
    std::fs::write(game_root.join("dxgi.dll"), b"existing dxgi").unwrap();
    let adapter = adapter_for("optiscaler").unwrap();
    let plan = adapter
        .plan(
            &installation(&provider_root),
            &game(&game_root),
            &crate::deploy::DeploymentRequest::default(),
        )
        .unwrap();
    assert_eq!(plan.proxy_dll.as_deref(), Some("winmm.dll"));
    assert!(plan.conflicts.is_empty());
    assert!(
        plan.operations
            .iter()
            .find(|operation| operation.relative_target == "OptiScaler.ini")
            .unwrap()
            .inline_content
            .as_deref()
            .unwrap()
            .contains("Dx12Upscaler=dlss")
    );
}

#[test]
fn optiscaler_health_reports_missing_files() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = adapter_for("optiscaler").unwrap();
    let mut installation = installation(dir.path());
    let health = adapter.health(&installation);
    assert!(!health.ok);
    prepare_provider(dir.path());
    installation.install_dir = dir.path().join("provider");
    let health = adapter.health(&installation);
    assert!(health.ok);
}

#[test]
fn tools_do_not_claim_deployment() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = adapter_for("presentmon").unwrap();
    let installation = ProviderInstallation {
        id: "presentmon".into(),
        name: "PresentMon".into(),
        version: "2.6.1".into(),
        install_dir: dir.path().to_path_buf(),
        installed_at: Utc::now(),
        manifest_sha256: "0".repeat(64),
        resources: Vec::new(),
    };
    let error = adapter
        .plan(&installation, &game(dir.path()), &Default::default())
        .unwrap_err();
    assert_eq!(error.code(), crate::error::codes::DEPLOY_NO_FILES);
}

#[test]
fn optiscaler_dlssnr_plan_requires_user_runtime_and_generates_nr_ini() {
    let dir = tempfile::tempdir().unwrap();
    let install_root = dir.path().join("install");
    let tool = install_root.join("resources/optiscaler-dlssnr");
    let runtime = install_root.join("resources/community-dlssnr-runtime-310916");
    std::fs::create_dir_all(tool.join("OptiScaler")).unwrap();
    std::fs::create_dir_all(&runtime).unwrap();
    std::fs::write(tool.join("OptiScaler.dll"), b"scaler").unwrap();
    std::fs::write(tool.join("nvngx.dll_dlssnr.dll"), b"forwarder").unwrap();
    std::fs::write(
        tool.join("OptiScaler.ini"),
        b"[DlssNr]
Enabled=auto

[Upscalers]
Dx12Upscaler=auto
",
    )
    .unwrap();
    std::fs::write(tool.join("OptiScaler/libxess.dll"), b"lib").unwrap();
    std::fs::write(runtime.join("nvngx_dlssnr.dll"), b"runtime").unwrap();

    let game_root = dir.path().join("game");
    std::fs::create_dir_all(&game_root).unwrap();
    std::fs::write(game_root.join("dxgi.dll"), b"existing").unwrap();
    let mut game_info = game(&game_root);
    game_info.dlss_files = vec!["bin/x64/nvngx_dlss.dll".into()];

    let installation = ProviderInstallation {
        id: "optiscaler-dlssnr".into(),
        name: "OptiScaler DLSS-NR".into(),
        version: "0.2.0".into(),
        install_dir: install_root,
        installed_at: Utc::now(),
        manifest_sha256: "0".repeat(64),
        resources: Vec::new(),
    };
    let adapter = adapter_for("optiscaler-dlssnr").unwrap();
    let plan = adapter
        .plan(&installation, &game_info, &Default::default())
        .unwrap();
    assert_eq!(plan.proxy_dll.as_deref(), Some("winmm.dll"));
    assert!(plan.conflicts.is_empty());
    assert!(
        plan.operations
            .iter()
            .any(|operation| operation.relative_target == "nvngx_dlssnr.dll")
    );
    assert!(
        plan.operations
            .iter()
            .any(|operation| operation.relative_target == "OptiScaler/libxess.dll")
    );
    let ini = plan
        .operations
        .iter()
        .find(|operation| operation.relative_target == "OptiScaler.ini")
        .unwrap()
        .inline_content
        .as_deref()
        .unwrap();
    assert!(ini.contains(
        "[DlssNr]
Enabled=true"
    ));
    assert!(ini.contains("Dx12Upscaler=dlss"));
    assert!(
        plan.warnings
            .iter()
            .any(|warning| warning.contains("community-patched"))
    );
    assert!(adapter.health(&installation).ok);
}
