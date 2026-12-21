use serde_json::json;

use neuralbridge_core::error::{NbError, codes};
use neuralbridge_core::games::{GamePlatform, GameScanner, ManualGameTarget, ScanOptions};
use neuralbridge_core::resources::{ResourceCatalog, ResourceKind, ResourceStore};
use rmcp::model::CallToolResponse;

use super::{McpContext, response};
use crate::tools::args::{
    GameIdArgs, GamesScanArgs, ResourceIdArgs, ResourceListArgs, ResourceVerifyArgs,
};

pub async fn games_scan(
    ctx: &McpContext,
    args: GamesScanArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = async {
        let mut platforms = Vec::new();
        if let Some(values) = args.platforms {
            for value in values {
                let platform = GamePlatform::parse(&value)
                    .ok_or_else(|| NbError::invalid_option("platforms", &value))?;
                platforms.push(platform);
            }
        }
        let mut manual_games = Vec::new();
        for entry in &ctx.config.manual_games {
            manual_games.push(ManualGameTarget {
                path: std::path::PathBuf::from(&entry.path),
                name: entry.name.clone(),
            });
        }
        for root in &ctx.config.extra_game_roots {
            manual_games.push(ManualGameTarget {
                path: std::path::PathBuf::from(root),
                name: None,
            });
        }
        let options = ScanOptions {
            platforms,
            manual_games,
            max_depth: 4,
        };
        let index = GameScanner::scan_and_save(&options, &ctx.paths).await?;
        let warnings = index.warnings.clone();
        let data =
            serde_json::to_value(&index).map_err(|e| NbError::json("serialize game index", e))?;
        Ok((data, warnings))
    }
    .await;
    Ok(match result {
        Ok((data, warnings)) => response("games_scan", Ok(data), warnings),
        Err(error) => response("games_scan", Err(error), Vec::new()),
    })
}

pub fn games_list(ctx: &McpContext) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let index = neuralbridge_core::games::load_index(&ctx.paths)?;
        Ok(match index {
            Some(index) => {
                let warnings = index.warnings.clone();
                let data = serde_json::to_value(&index)
                    .map_err(|e| NbError::json("serialize game index", e))?;
                return Ok((data, warnings));
            }
            None => (
                json!({"scannedAt": null, "games": []}),
                vec!["run games_scan first".to_string()],
            ),
        })
    })();
    Ok(match result {
        Ok((data, warnings)) => response("games_list", Ok(data), warnings),
        Err(error) => response("games_list", Err(error), Vec::new()),
    })
}

pub fn games_show(ctx: &McpContext, args: GameIdArgs) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let index = neuralbridge_core::games::load_index(&ctx.paths)?
            .ok_or_else(|| NbError::new(codes::GAME_NOT_FOUND, "no game index; run games_scan"))?;
        let game = index.get_or_err(&args.game_id)?;
        let data = serde_json::to_value(game).map_err(|e| NbError::json("serialize game", e))?;
        Ok(data)
    })();
    Ok(response("games_show", result, Vec::new()))
}

pub fn resources_list(
    ctx: &McpContext,
    args: ResourceListArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let catalog = ResourceCatalog::embedded()?;
        let installed = ResourceStore::new(ctx.paths.clone()).load_index()?;
        let kind_filter = args
            .kind
            .as_deref()
            .map(|value| {
                ResourceKind::parse(value).ok_or_else(|| NbError::invalid_option("kind", value))
            })
            .transpose()?;
        let mut items = Vec::new();
        for entry in &catalog.resources {
            if let Some(kind) = kind_filter
                && entry.kind != kind
            {
                continue;
            }
            if let Some(provider) = &args.provider_id
                && entry.provider_id.as_deref() != Some(provider.as_str())
            {
                continue;
            }
            let installed_record = installed
                .resources
                .iter()
                .find(|record| record.id.eq_ignore_ascii_case(&entry.id));
            items.push(json!({
                "resource": entry,
                "installedVersion": installed_record.map(|record| record.version.clone()),
            }));
        }
        serde_json::to_value(items).map_err(|e| NbError::json("serialize resources", e))
    })();
    Ok(response("resources_list", result, Vec::new()))
}

pub fn resources_show(
    ctx: &McpContext,
    args: ResourceIdArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let catalog = ResourceCatalog::embedded()?;
        let entry = catalog.get(&args.resource_id)?;
        let installed = ResourceStore::new(ctx.paths.clone()).find(&args.resource_id)?;
        Ok(serde_json::to_value(json!({
            "resource": entry,
            "installed": installed,
        }))
        .map_err(|e| NbError::json("serialize resource", e))?)
    })();
    Ok(response("resources_show", result, Vec::new()))
}

pub fn resources_verify(
    ctx: &McpContext,
    args: ResourceVerifyArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let store = ResourceStore::new(ctx.paths.clone());
        let ids: Vec<String> = match args.resource_id {
            Some(id) => vec![id],
            None => store
                .load_index()?
                .resources
                .iter()
                .map(|record| record.id.clone())
                .collect(),
        };
        let mut reports = Vec::new();
        for id in &ids {
            reports.push(store.verify(id)?);
        }
        Ok(json!({"reports": reports}))
    })();
    Ok(response("resources_verify", result, Vec::new()))
}

pub fn models_list(ctx: &McpContext) -> Result<CallToolResponse, rmcp::ErrorData> {
    let _ = ctx;
    let result = (|| {
        let catalog = ResourceCatalog::embedded()?;
        let models: Vec<_> = catalog
            .models()
            .into_iter()
            .map(|entry| {
                json!({
                    "id": entry.id,
                    "version": entry.version,
                    "kind": entry.kind,
                    "license": entry.license.spdx,
                    "redistributable": entry.license.redistributable,
                    "installPolicy": entry.install_policy,
                    "notes": entry.compatibility.notes,
                })
            })
            .collect();
        Ok(json!({
            "models": models,
            "loraAdapters": [],
            "loraNote": "No verified DLSS-NR LoRA ecosystem exists as of 2026-12-21; the project does not fabricate one."
        }))
    })();
    Ok(response("models_list", result, Vec::new()))
}
