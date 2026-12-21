use serde_json::{Value, json};

pub mod args;
mod handlers;

use neuralbridge_core::config::DataPaths;
use neuralbridge_core::games;
use neuralbridge_core::providers::{ProviderCapability, ProviderManifest, ProviderState};

pub use handlers::{McpContext, handle};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    Always,
    GamesIndexed,
    DeployReady,
}

#[derive(Debug, Clone)]
pub struct ToolDef {
    pub name: &'static str,
    pub description: &'static str,
    pub schema: Value,
    pub read_only: bool,
    pub destructive: bool,
    pub availability: Availability,
}

fn schema(properties: Value, required: &[&str]) -> Value {
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false
    })
}

fn empty_schema() -> Value {
    json!({"type": "object", "properties": {}, "additionalProperties": false})
}

const GAME_ID: &str = "Game id, for example steam:1091500.";
const PROVIDER_ID: &str = "Provider id, for example optiscaler.";
const TRANSACTION_ID: &str = "Transaction id returned by deployment_apply.";
const JOB_ID: &str = "Job id returned by an asynchronous tool.";

pub fn all_tools() -> Vec<ToolDef> {
    vec![
        ToolDef {
            name: "hardware_detect",
            description: "Detect NVIDIA GPUs through nvidia-smi, persist a hardware snapshot, and return architecture, compute capability, VRAM and driver data.",
            schema: empty_schema(),
            read_only: false,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "hardware_show",
            description: "Return the last persisted hardware snapshot without running detection.",
            schema: empty_schema(),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "compatibility_list",
            description: "Evaluate all documented features (including dlss5_nr) against the persisted hardware snapshot, with reasons and evidence URLs.",
            schema: empty_schema(),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "compatibility_check",
            description: "Evaluate one feature against the persisted hardware snapshot. Returns a support status and the documented evidence behind it.",
            schema: schema(
                json!({"feature": {"type": "string", "description": "Feature id, for example dlss5_nr."}}),
                &["feature"],
            ),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "games_scan",
            description: "Scan Steam, Epic and GOG libraries plus manually configured targets, inspect render APIs and anti-cheat, and refresh the game index.",
            schema: schema(
                json!({"platforms": {"type": "array", "items": {"type": "string", "enum": ["steam", "epic", "gog", "manual"]}, "description": "Optional platform subset."}}),
                &[],
            ),
            read_only: false,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "games_list",
            description: "List indexed games with platform, engine, render APIs, anti-cheat status and detected DLSS files.",
            schema: empty_schema(),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "games_show",
            description: "Return one indexed game, including the executable, anti-cheat evidence and DLSS-related files.",
            schema: schema(
                json!({"gameId": {"type": "string", "description": GAME_ID}}),
                &["gameId"],
            ),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "resources_list",
            description: "List pinned catalog resources with license, install policy, compatibility and installed version. Proprietary NVIDIA runtimes are metadata-only.",
            schema: schema(
                json!({
                    "kind": {"type": "string", "description": "Optional resource kind filter."},
                    "providerId": {"type": "string", "description": "Optional provider id filter."}
                }),
                &[],
            ),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "resources_show",
            description: "Show one resource's license, pinned SHA-256, download policy, requirements and installed record.",
            schema: schema(
                json!({"resourceId": {"type": "string", "description": "Catalog resource id."}}),
                &["resourceId"],
            ),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "resources_install",
            description: "Start an asynchronous resource install. Downloads are pinned and SHA-256 verified; user-supplied resources require localFile and confirm=true. Returns a job id.",
            schema: schema(
                json!({
                    "resourceId": {"type": "string"},
                    "localFile": {"type": "string", "description": "Absolute path to a user-owned file for userSupplied resources."},
                    "sha256": {"type": "string", "description": "Optional expected SHA-256 for a user-supplied file."},
                    "confirm": {"type": "boolean", "description": "Must be true to start the job."}
                }),
                &["resourceId", "confirm"],
            ),
            read_only: false,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "resources_verify",
            description: "Re-hash installed resources and report missing files or digest mismatches.",
            schema: schema(
                json!({"resourceId": {"type": "string", "description": "Optional resource id; omit to verify all."}}),
                &[],
            ),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "resources_remove",
            description: "Remove an installed resource after dependency checks. Requires confirm=true.",
            schema: schema(
                json!({
                    "resourceId": {"type": "string"},
                    "confirm": {"type": "boolean"}
                }),
                &["resourceId", "confirm"],
            ),
            read_only: false,
            destructive: true,
            availability: Availability::Always,
        },
        ToolDef {
            name: "providers_list",
            description: "List built-in and external Provider manifests with declared capabilities, isolated installation state and hardware compatibility.",
            schema: empty_schema(),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "providers_install",
            description: "Start an asynchronous Provider install into a version-isolated directory. Resources are downloaded with pinned hashes. Requires confirm=true.",
            schema: schema(
                json!({
                    "providerId": {"type": "string", "description": PROVIDER_ID},
                    "reinstall": {"type": "boolean"},
                    "confirm": {"type": "boolean"}
                }),
                &["providerId", "confirm"],
            ),
            read_only: false,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "providers_health",
            description: "Run Provider health checks (required files, executable presence, manifest drift). Omit providerId to check every installed Provider.",
            schema: schema(
                json!({"providerId": {"type": "string", "description": PROVIDER_ID}}),
                &[],
            ),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "providers_remove",
            description: "Remove a Provider installation. Requires confirm=true.",
            schema: schema(
                json!({
                    "providerId": {"type": "string"},
                    "confirm": {"type": "boolean"}
                }),
                &["providerId", "confirm"],
            ),
            read_only: false,
            destructive: true,
            availability: Availability::Always,
        },
        ToolDef {
            name: "deployment_plan",
            description: "Compute exact file operations for a Provider deployment without writing. Refuses anti-cheat targets at apply time. Available after a game index and a deploy-capable Provider exist.",
            schema: schema(
                json!({
                    "gameId": {"type": "string", "description": GAME_ID},
                    "providerId": {"type": "string", "description": PROVIDER_ID},
                    "proxyDll": {"type": "string", "description": "Optional proxy DLL name override."}
                }),
                &["gameId", "providerId"],
            ),
            read_only: true,
            destructive: false,
            availability: Availability::DeployReady,
        },
        ToolDef {
            name: "deployment_apply",
            description: "Start an asynchronous deployment in a backup-backed transaction. Requires confirm=true. Anti-cheat targets and Windows-owned paths are refused.",
            schema: schema(
                json!({
                    "gameId": {"type": "string"},
                    "providerId": {"type": "string"},
                    "proxyDll": {"type": "string"},
                    "confirm": {"type": "boolean"}
                }),
                &["gameId", "providerId", "confirm"],
            ),
            read_only: false,
            destructive: true,
            availability: Availability::DeployReady,
        },
        ToolDef {
            name: "deployment_status",
            description: "Verify deployed files against their recorded hashes and report modifications or missing files.",
            schema: empty_schema(),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "deployment_rollback",
            description: "Roll back a deployment transaction, restoring backups and removing written proxies. Refuses if files changed after deployment. Requires confirm=true.",
            schema: schema(
                json!({
                    "transactionId": {"type": "string", "description": TRANSACTION_ID},
                    "confirm": {"type": "boolean"}
                }),
                &["transactionId", "confirm"],
            ),
            read_only: false,
            destructive: true,
            availability: Availability::Always,
        },
        ToolDef {
            name: "transactions_list",
            description: "List deployment transactions with state, game and Provider.",
            schema: empty_schema(),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "transactions_show",
            description: "Show a transaction manifest, operations, backup artifacts and verification result.",
            schema: schema(
                json!({"transactionId": {"type": "string"}}),
                &["transactionId"],
            ),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "transactions_recover",
            description: "Roll back interrupted transactions recorded as pending, failed or recovering. Requires confirm=true.",
            schema: schema(json!({"confirm": {"type": "boolean"}}), &["confirm"]),
            read_only: false,
            destructive: true,
            availability: Availability::Always,
        },
        ToolDef {
            name: "jobs_list",
            description: "List background jobs and their progress.",
            schema: empty_schema(),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "jobs_status",
            description: "Return one background job with progress, result or structured failure.",
            schema: schema(
                json!({"jobId": {"type": "string", "description": JOB_ID}}),
                &["jobId"],
            ),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "jobs_cancel",
            description: "Request cooperative cancellation of a background job.",
            schema: schema(
                json!({"jobId": {"type": "string", "description": JOB_ID}}),
                &["jobId"],
            ),
            read_only: false,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "i18n_check",
            description: "Audit English and Simplified Chinese catalogs for key parity and placeholder consistency.",
            schema: schema(
                json!({"locale": {"type": "string", "description": "Optional locale filter."}}),
                &[],
            ),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
        ToolDef {
            name: "models_list",
            description: "List model, weights and LoRA catalog entries, explicitly marking provenance and whether weights are redistributable.",
            schema: empty_schema(),
            read_only: true,
            destructive: false,
            availability: Availability::Always,
        },
    ]
}

/// Evaluate availability against current persistent state. `tools/list` is
/// recomputed on every request, so installing a Provider or scanning games can
/// expose deployment tools without a server restart.
pub fn available_tools(paths: &DataPaths) -> Vec<ToolDef> {
    let games_indexed = games::load_index(paths).ok().flatten().is_some();
    let deploy_ready = games_indexed && deploy_capable_provider_installed(paths);
    all_tools()
        .into_iter()
        .filter(|tool| match tool.availability {
            Availability::Always => true,
            Availability::GamesIndexed => games_indexed,
            Availability::DeployReady => deploy_ready,
        })
        .collect()
}

fn deploy_capable_provider_installed(paths: &DataPaths) -> bool {
    let Ok(state) = ProviderState::load(paths) else {
        return false;
    };
    if state.providers.is_empty() {
        return false;
    }
    let Ok(manifests) = ProviderManifest::embedded() else {
        return false;
    };
    state.providers.iter().any(|installed| {
        manifests
            .iter()
            .find(|manifest| manifest.id == installed.id)
            .map(|manifest| manifest.supports_capability(ProviderCapability::Deploy))
            .unwrap_or(false)
    })
}
