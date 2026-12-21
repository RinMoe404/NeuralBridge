use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

use super::anticheat_scan::detect_anticheat;
use super::pe_render::detect_render_apis;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EngineKind {
    Unity,
    Unreal,
    Godot,
    Custom,
    Unknown,
}

impl EngineKind {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Unity => "games.engine.unity",
            Self::Unreal => "games.engine.unreal",
            Self::Godot => "games.engine.godot",
            Self::Custom => "games.engine.custom",
            Self::Unknown => "games.engine.unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderApi {
    Dx9,
    Dx11,
    Dx12,
    Vulkan,
    OpenGl,
    Unknown,
}

impl RenderApi {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Dx11 => "games.api.dx11",
            Self::Dx12 => "games.api.dx12",
            Self::Vulkan => "games.api.vulkan",
            Self::OpenGl => "games.api.opengl",
            Self::Dx9 | Self::Unknown => "games.api.unknown",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AntiCheatInfo {
    /// Stable identifier, for example `easy_anti_cheat`.
    pub id: String,
    pub name: String,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct RenderEnvironment {
    pub executable: Option<PathBuf>,
    pub engine: EngineKind,
    pub render_apis: Vec<RenderApi>,
    pub anticheat: Option<AntiCheatInfo>,
    pub dlss_files: Vec<String>,
    pub warnings: Vec<String>,
}

impl Default for EngineKind {
    fn default() -> Self {
        Self::Unknown
    }
}

const SKIP_NAME_PARTS: &[&str] = &[
    "unins",
    "setup",
    "crash",
    "handler",
    "launcher",
    "config",
    "dxsetup",
    "vcredist",
    "unitycrashhandler",
    "server",
    "benchmark",
    "editor",
    "installer",
    "import",
    "reporter",
    "error",
    "overlay",
    "helper",
    "update",
    "service",
];

const SKIP_DIR_PARTS: &[&str] = &[
    "redist",
    "redistributable",
    "_commonredist",
    "support",
    "dotnet",
    "installer",
    "tools",
    "crashreport",
    "easyanticheat",
    "battleye",
];

pub fn inspect(root: &Path, max_depth: usize) -> RenderEnvironment {
    let depth = max_depth.clamp(2, 6);
    let mut environment = RenderEnvironment {
        engine: detect_engine(root),
        ..Default::default()
    };

    let exes = collect_executables(root, depth);
    environment.executable = select_executable(&exes, root);
    environment.render_apis = detect_render_apis(
        root,
        environment.executable.as_deref(),
        &mut environment.warnings,
    );
    environment.dlss_files = detect_runtime_files(root, depth);
    if environment.dlss_files.iter().any(|file| {
        file.contains("/dxr") || file.contains("nvngx_dlssg") || file.contains("nvngx_dlssd")
    }) && !environment.render_apis.contains(&RenderApi::Dx12)
    {
        environment.render_apis.push(RenderApi::Dx12);
        environment.render_apis.sort();
    }
    environment.anticheat = detect_anticheat(root);

    if environment.executable.is_none() {
        environment
            .warnings
            .push("no likely game executable was found".to_string());
    }
    environment
}

fn detect_engine(root: &Path) -> EngineKind {
    if root.join("UnityPlayer.dll").exists() || root.join("GameAssembly.dll").exists() {
        return EngineKind::Unity;
    }
    let ue_binaries = find_first(root, 5, |path| {
        path.is_file()
            && path.extension().and_then(|e| e.to_str()) == Some("exe")
            && path.components().any(|c| {
                c.as_os_str()
                    .to_string_lossy()
                    .eq_ignore_ascii_case("Win64")
            })
            && path.components().any(|c| {
                c.as_os_str()
                    .to_string_lossy()
                    .eq_ignore_ascii_case("Binaries")
            })
    });
    let ue_iostore = find_first(root, 4, |path| {
        matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("utoc") | Some("ucas")
        )
    });
    if (root.join("Engine").join("Content").is_dir()
        && (root.join("Engine").join("Binaries").is_dir()
            || root.join("Engine").join("Plugins").is_dir()))
        || ue_binaries.is_some()
        || ue_iostore.is_some()
    {
        return EngineKind::Unreal;
    }
    if find_first(root, 3, |path| {
        matches!(path.extension().and_then(|e| e.to_str()), Some("pck"))
    })
    .is_some()
    {
        return EngineKind::Godot;
    }
    if find_first(root, 3, |path| {
        path.extension().and_then(|e| e.to_str()) == Some("exe")
    })
    .is_some()
    {
        EngineKind::Custom
    } else {
        EngineKind::Unknown
    }
}

fn collect_executables(root: &Path, max_depth: usize) -> Vec<PathBuf> {
    let mut result = Vec::new();
    for entry in WalkDir::new(root)
        .max_depth(max_depth)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| !skipped_dir(entry.path()))
        .flatten()
    {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("exe") {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if SKIP_NAME_PARTS.iter().any(|part| name.contains(part)) {
            continue;
        }
        result.push(path.to_path_buf());
    }
    result
}

fn skipped_dir(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    SKIP_DIR_PARTS.iter().any(|part| lower == *part)
}

fn select_executable(candidates: &[PathBuf], root: &Path) -> Option<PathBuf> {
    let game_tokens: Vec<String> = root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|token| token.len() > 2)
        .map(str::to_string)
        .collect();

    candidates
        .iter()
        .map(|path| {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            let stem = name.trim_end_matches(".exe");
            let mut score = 0i64;
            if game_tokens.iter().any(|token| stem.contains(token)) {
                score += 200;
            }
            if path.components().any(|c| {
                c.as_os_str()
                    .to_string_lossy()
                    .eq_ignore_ascii_case("Win64")
            }) {
                score += 300;
            }
            if let Ok(metadata) = path.metadata() {
                score += (metadata.len() / (1024 * 1024)).min(500) as i64;
            }
            let depth = path.components().count() as i64;
            score -= depth.saturating_sub(2) * 10;
            (path, score)
        })
        .max_by_key(|(_, score)| *score)
        .map(|(path, _)| path.clone())
}

fn detect_runtime_files(root: &Path, max_depth: usize) -> Vec<String> {
    const NEEDLES: &[&str] = &[
        "nvngx_dlss",
        "nvngx_dlssg",
        "nvngx_dlssd",
        "nvngx_dlssnr",
        "sl.dlss",
        "sl.reflex",
        "libxess",
        "ffx_fsr",
        "libffx",
        "fsl_",
        "nvngx_vsr",
    ];
    let mut files = BTreeSet::new();
    for entry in WalkDir::new(root)
        .max_depth(max_depth)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| !skipped_dir(entry.path()))
        .flatten()
    {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if NEEDLES.iter().any(|needle| name.contains(needle)) {
            let relative = path
                .strip_prefix(root)
                .unwrap_or(path)
                .to_string_lossy()
                .replace('\\', "/")
                .to_ascii_lowercase();
            files.insert(relative);
        }
    }
    files.into_iter().collect()
}

fn find_first(root: &Path, max_depth: usize, predicate: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    WalkDir::new(root)
        .max_depth(max_depth)
        .follow_links(false)
        .into_iter()
        .flatten()
        .find(|entry| predicate(entry.path()))
        .map(|entry| entry.path().to_path_buf())
}

#[cfg(test)]
#[path = "pe_tests.rs"]
mod tests;
