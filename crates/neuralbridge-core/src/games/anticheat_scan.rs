use std::path::Path;

use walkdir::WalkDir;

use super::pe::AntiCheatInfo;

pub(super) fn detect_anticheat(root: &Path) -> Option<AntiCheatInfo> {
    const SIGNATURES: &[(&str, &str, &[&str])] = &[
        (
            "easy_anti_cheat",
            "Easy Anti-Cheat",
            &[
                "easyanticheat.exe",
                "easyanticheat_eos.dll",
                "easyanticheat.sys",
                "start_protected_game.exe",
                "easyanticheat",
            ],
        ),
        (
            "battleye",
            "BattlEye",
            &[
                "beservice.exe",
                "bec_w32.dll",
                "bcclient.dll",
                "bec_w32",
                "battleye.sys",
                "battleye",
            ],
        ),
        (
            "nprotect",
            "nProtect GameGuard",
            &["npggnt64.dll", "npggnt.des", "gameguard.des", "npgg"],
        ),
        (
            "xigncode",
            "XignCode3",
            &["x3.xem", "xigncode3", "xigncode"],
        ),
        ("vanguard", "Riot Vanguard", &["vgk.sys", "vgc.exe", "vgc"]),
    ];

    let mut found: Vec<(&str, &str, Vec<String>)> = Vec::new();
    for entry in WalkDir::new(root)
        .max_depth(3)
        .follow_links(false)
        .into_iter()
        .flatten()
    {
        let path = entry.path();
        if !entry.file_type().is_file() && !entry.file_type().is_dir() {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        for (id, display, needles) in SIGNATURES {
            if needles
                .iter()
                .any(|needle| name == *needle || name.contains(needle))
            {
                let relative = path
                    .strip_prefix(root)
                    .unwrap_or(path)
                    .to_string_lossy()
                    .replace('\\', "/");
                if let Some((_, _, evidence)) =
                    found.iter_mut().find(|(existing, _, _)| *existing == *id)
                {
                    evidence.push(relative);
                } else {
                    found.push((*id, *display, vec![relative]));
                }
            }
        }
    }

    found
        .into_iter()
        .next()
        .map(|(id, name, evidence)| AntiCheatInfo {
            id: id.to_string(),
            name: name.to_string(),
            evidence,
        })
}
