mod content;
mod ops;
mod system;

use serde::de::DeserializeOwned;

use crate::tools::args;
use serde_json::{Map, Value, json};

use neuralbridge_core::config::{DataPaths, NeuralBridgeConfig};
use neuralbridge_core::error::NbError;
use rmcp::ErrorData;
use rmcp::model::{CallToolResponse, CallToolResult};

#[derive(Clone)]
pub struct McpContext {
    pub paths: DataPaths,
    pub config: NeuralBridgeConfig,
}

impl McpContext {
    pub fn new(paths: DataPaths, config: NeuralBridgeConfig) -> Self {
        Self { paths, config }
    }
}

pub async fn handle(
    tool: &str,
    arguments: Option<Map<String, Value>>,
    ctx: &McpContext,
) -> Result<CallToolResponse, ErrorData> {
    match tool {
        "hardware_detect" => system::hardware_detect(ctx).await,
        "hardware_show" => system::hardware_show(ctx),
        "compatibility_list" => system::compatibility_list(ctx),
        "compatibility_check" => {
            let args: args::FeatureArgs = parse_args(tool, arguments)?;
            system::compatibility_check(ctx, args)
        }
        "i18n_check" => {
            let args: args::I18nCheckArgs = parse_args(tool, arguments)?;
            system::i18n_check(ctx, args)
        }
        "games_scan" => {
            let args: args::GamesScanArgs = parse_args(tool, arguments)?;
            content::games_scan(ctx, args).await
        }
        "games_list" => content::games_list(ctx),
        "games_show" => {
            let args: args::GameIdArgs = parse_args(tool, arguments)?;
            content::games_show(ctx, args)
        }
        "resources_list" => {
            let args: args::ResourceListArgs = parse_args(tool, arguments)?;
            content::resources_list(ctx, args)
        }
        "resources_show" => {
            let args: args::ResourceIdArgs = parse_args(tool, arguments)?;
            content::resources_show(ctx, args)
        }
        "resources_verify" => {
            let args: args::ResourceVerifyArgs = parse_args(tool, arguments)?;
            content::resources_verify(ctx, args)
        }
        "models_list" => content::models_list(ctx),
        "resources_install" => {
            let args: args::ResourceInstallArgs = parse_args(tool, arguments)?;
            ops::resources_install(ctx, args)
        }
        "resources_remove" => {
            let args: args::ResourceRemoveArgs = parse_args(tool, arguments)?;
            ops::resources_remove(ctx, args)
        }
        "providers_list" => ops::providers_list(ctx),
        "providers_install" => {
            let args: args::ProviderInstallArgs = parse_args(tool, arguments)?;
            ops::providers_install(ctx, args)
        }
        "providers_health" => {
            let args: args::ProviderHealthArgs = parse_args(tool, arguments)?;
            ops::providers_health(ctx, args)
        }
        "providers_remove" => {
            let args: args::ProviderRemoveArgs = parse_args(tool, arguments)?;
            ops::providers_remove(ctx, args)
        }
        "deployment_plan" => {
            let args: args::DeploymentArgs = parse_args(tool, arguments)?;
            ops::deployment_plan(ctx, args)
        }
        "deployment_apply" => {
            let args: args::DeploymentArgs = parse_args(tool, arguments)?;
            ops::deployment_apply(ctx, args)
        }
        "deployment_status" => ops::deployment_status(ctx),
        "deployment_rollback" => {
            let args: args::RollbackArgs = parse_args(tool, arguments)?;
            ops::deployment_rollback(ctx, args)
        }
        "transactions_list" => ops::transactions_list(ctx),
        "transactions_show" => {
            let args: args::TransactionIdArgs = parse_args(tool, arguments)?;
            ops::transactions_show(ctx, args)
        }
        "transactions_recover" => {
            let args: args::ConfirmArgs = parse_args(tool, arguments)?;
            ops::transactions_recover(ctx, args)
        }
        "jobs_list" => ops::jobs_list(ctx),
        "jobs_status" => {
            let args: args::JobIdArgs = parse_args(tool, arguments)?;
            ops::jobs_status(ctx, args)
        }
        "jobs_cancel" => {
            let args: args::JobIdArgs = parse_args(tool, arguments)?;
            ops::jobs_cancel(ctx, args)
        }
        other => Err(ErrorData::invalid_params(
            format!("unknown tool: {other}"),
            None,
        )),
    }
}

pub fn parse_args<T: DeserializeOwned>(
    tool: &str,
    arguments: Option<Map<String, Value>>,
) -> Result<T, ErrorData> {
    let value = Value::Object(arguments.unwrap_or_default());
    serde_json::from_value(value).map_err(|error| {
        ErrorData::invalid_params(
            format!("invalid arguments for {tool}: {error}"),
            Some(json!({"tool": tool})),
        )
    })
}

pub fn ok(tool: &str, data: Value, warnings: Vec<String>) -> CallToolResponse {
    let envelope = json!({
        "schemaVersion": "1",
        "ok": true,
        "tool": tool,
        "data": data,
        "warnings": warnings,
    });
    CallToolResult::structured(envelope).into()
}

pub fn fail(tool: &str, error: &NbError) -> CallToolResponse {
    let envelope = json!({
        "schemaVersion": "1",
        "ok": false,
        "tool": tool,
        "warnings": [],
        "error": {
            "code": error.code(),
            "messageKey": format!("error.{}", error.code()),
            "message": error.message(),
            "details": Value::Object(error.details().clone()),
        }
    });
    CallToolResult::structured_error(envelope).into()
}

pub fn require_confirm(tool: &str, confirmed: bool) -> Result<(), NbError> {
    if confirmed {
        return Ok(());
    }
    Err(NbError::new(
        neuralbridge_core::error::codes::USAGE_MISSING_CONFIRMATION,
        format!("{tool} requires confirm=true"),
    )
    .with_detail("tool", tool))
}

pub fn response(
    tool: &str,
    result: neuralbridge_core::Result<Value>,
    warnings: Vec<String>,
) -> CallToolResponse {
    match result {
        Ok(data) => ok(tool, data, warnings),
        Err(error) => fail(tool, &error),
    }
}
