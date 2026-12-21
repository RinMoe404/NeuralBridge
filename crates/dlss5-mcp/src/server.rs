use std::sync::Arc;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, Implementation, ListToolsResult,
    PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool, ToolAnnotations,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};

use neuralbridge_core::config::{DataPaths, NeuralBridgeConfig};

use crate::tools::{self, McpContext, ToolDef};

#[derive(Clone)]
pub struct NeuralBridgeServer {
    context: McpContext,
}

impl NeuralBridgeServer {
    pub fn new(paths: DataPaths, config: NeuralBridgeConfig) -> Self {
        Self {
            context: McpContext::new(paths, config),
        }
    }

    fn tool_from(def: &ToolDef) -> Tool {
        let schema = def.schema.as_object().cloned().unwrap_or_default();
        let mut tool = Tool::new(def.name, def.description, Arc::new(schema));
        tool.annotations = Some(
            ToolAnnotations::new()
                .read_only(def.read_only)
                .destructive(def.destructive)
                .idempotent(def.read_only)
                .open_world(false),
        );
        tool
    }
}

impl ServerHandler for NeuralBridgeServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(
                Implementation::new("dlss5-mcp", env!("CARGO_PKG_VERSION"))
                    .with_title("NeuralBridge — DLSS5-MCP")
                    .with_description(
                        "Agent-native neural rendering infrastructure: hardware and game discovery, pinned resource management, version-isolated Provider adapters, transactional deployment and rollback.",
                    ),
            )
            .with_instructions(
                "Call tools to detect hardware/games, manage pinned resources and Providers, plan and apply transactional deployments, and verify or roll back changes. Mutating tools require confirm=true. Long-running tools return a job id; poll jobs_status and cancel with jobs_cancel. Error codes are stable English identifiers; data payloads use stable English field names. Deployment is permanently refused for anti-cheat protected games and Windows-owned paths.",
            )
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        // Re-evaluated on every request: installing a Provider or scanning games
        // exposes deployment tools without a server restart.
        let available = tools::available_tools(&self.context.paths);
        let tools: Vec<Tool> = available.iter().map(Self::tool_from).collect();
        Ok(ListToolsResult::with_all_items(tools))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        tools::handle(&request.name, request.arguments, &self.context).await
    }
}
