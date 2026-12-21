use crate::games::{AntiCheatInfo, GamePlatform};

/// Known anti-cheat protected titles whose guard files may be absent before the
/// first launch. Deployment is refused for every match.
pub(super) fn known_protection(platform: GamePlatform, app_id: &str) -> Option<AntiCheatInfo> {
    if platform != GamePlatform::Steam {
        return None;
    }
    let (id, name) = match app_id {
        "730" => ("vac", "Valve Anti-Cheat (VAC)"),
        "570" => ("vac", "Valve Anti-Cheat (VAC)"),
        "1422450" => ("vac", "Valve Anti-Cheat (VAC)"),
        "1172470" => ("easy_anti_cheat", "Easy Anti-Cheat"),
        "1938090" => ("ricochet", "Ricochet Anti-Cheat"),
        "578080" => ("battleye", "BattlEye"),
        "2507950" => ("ace", "ACE Anti-Cheat"),
        "2807960" => ("ea_anti_cheat", "EA Anti-Cheat"),
        _ => return None,
    };
    Some(AntiCheatInfo {
        id: id.to_string(),
        name: name.to_string(),
        evidence: vec!["known_protected_app_id".to_string()],
    })
}
