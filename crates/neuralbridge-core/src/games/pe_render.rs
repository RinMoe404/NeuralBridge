use std::collections::BTreeSet;
use std::path::Path;

use super::pe::RenderApi;

pub(super) fn detect_render_apis(
    root: &Path,
    exe: Option<&Path>,
    warnings: &mut Vec<String>,
) -> Vec<RenderApi> {
    let mut apis = BTreeSet::new();
    let mut parse_targets = Vec::new();
    if let Some(exe) = exe {
        parse_targets.push(exe.to_path_buf());
    }
    for relative in [
        "UnityPlayer.dll",
        "GameAssembly.dll",
        "UE4Game.exe",
        "UE5Game.exe",
    ] {
        let path = root.join(relative);
        if path.exists() {
            parse_targets.push(path);
        }
    }

    for target in &parse_targets {
        match imports_of(target) {
            Ok(libraries) => {
                for library in libraries {
                    let lower = library.to_ascii_lowercase();
                    if lower.contains("d3d12") {
                        apis.insert(RenderApi::Dx12);
                    } else if lower.contains("d3d11") {
                        apis.insert(RenderApi::Dx11);
                    } else if lower.contains("d3d9") {
                        apis.insert(RenderApi::Dx9);
                    } else if lower.contains("vulkan") {
                        apis.insert(RenderApi::Vulkan);
                    } else if lower.contains("opengl32") {
                        apis.insert(RenderApi::OpenGl);
                    }
                }
            }
            Err(error) => warnings.push(format!(
                "PE import scan failed for {}: {error}",
                target.display()
            )),
        }
    }

    for (file, api) in [
        ("d3d12.dll", RenderApi::Dx12),
        ("d3d11.dll", RenderApi::Dx11),
        ("vulkan-1.dll", RenderApi::Vulkan),
        ("dxgi.dll", RenderApi::Dx12),
    ] {
        if root.join(file).exists() {
            apis.insert(api);
        }
    }

    if apis.is_empty() {
        apis.insert(RenderApi::Unknown);
    }
    apis.into_iter().collect()
}

fn imports_of(path: &Path) -> std::result::Result<Vec<String>, String> {
    const LIMIT: u64 = 400 * 1024 * 1024;
    let metadata = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if metadata.len() > LIMIT {
        return Err("executable is too large to inspect".to_string());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let pe = goblin::pe::PE::parse(&bytes).map_err(|e| e.to_string())?;
    Ok(pe.libraries.iter().copied().map(str::to_string).collect())
}
