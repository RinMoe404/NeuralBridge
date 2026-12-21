//! Engine integration descriptors. These are honest capability declarations:
//! nothing is reported as available unless code exists in this repository.

use serde::{Deserialize, Serialize};

use crate::resources::LocalizedText;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EngineStatus {
    Available,
    Experimental,
    Planned,
}

impl EngineStatus {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Available => "engines.status.available",
            Self::Experimental => "engines.status.experimental",
            Self::Planned => "engines.status.planned",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineIntegration {
    pub id: String,
    pub name_key: String,
    pub status: EngineStatus,
    pub integration: String,
    pub notes: LocalizedText,
}

pub fn descriptors() -> Vec<EngineIntegration> {
    vec![
        EngineIntegration {
            id: "ue5".into(),
            name_key: "engines.ue5".into(),
            status: EngineStatus::Planned,
            integration: "NVIDIA public DLSS 4.5 Unreal Engine plugin; DLSS 5 NR plugin is partner-only".into(),
            notes: LocalizedText {
                en: "NeuralBridge does not yet wrap the UE plugin. DLSS 5 NR cannot be integrated publicly because the plugin, headers and runtime are not public.".into(),
                zh_cn: "NeuralBridge 尚未封装 UE 插件。由于 DLSS 5 NR 的插件、头文件与运行时均未公开，无法进行公开集成。".into(),
            },
        },
        EngineIntegration {
            id: "godot".into(),
            name_key: "engines.godot".into(),
            status: EngineStatus::Planned,
            integration: "Native engine integration not implemented".into(),
            notes: LocalizedText {
                en: "No official DLSS 5 integration exists for Godot. A Vulkan reimplementation could be wired in later but would still require user-supplied weights.".into(),
                zh_cn: "Godot 不存在官方 DLSS 5 集成。后续可接入 Vulkan 重实现，但仍需用户自行提供权重。".into(),
            },
        },
        EngineIntegration {
            id: "three".into(),
            name_key: "engines.three".into(),
            status: EngineStatus::Experimental,
            integration: "three-dlss-nr (MIT, WebGPU/TSL, synthetic weights only)".into(),
            notes: LocalizedText {
                en: "The MIT port is cataloged as a research path. It is same-resolution neural re-rendering, not an upscaler, and is not real-time on current hardware.".into(),
                zh_cn: "该 MIT 移植作为研究路径收录。它是同分辨率神经重渲染，不是超分器，在当前硬件上并非实时。".into(),
            },
        },
    ]
}
