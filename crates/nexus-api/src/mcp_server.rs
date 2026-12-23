//! Consent-gated, loopback-only (`127.0.0.1`) read-only MCP JSON-RPC 2.0 server (`Subphase 6.3.2`).
//!
//! Security & privacy invariants:
//! - **Default-OFF**: requires explicit active consent grant `("local_mcp", "local_mcp_read")`
//!   in canonical SQLite `consent_grants`.
//! - **Loopback-only**: bind address validator strictly rejects non-loopback hosts (`0.0.0.0`, LAN).
//! - **Explicit root allowlist**: tools ONLY read files inside caller-approved `allowed_roots`.
//!   An empty allowlist exposes zero files.
//! - **Read-only**: exposes only `nexus_list_roots`, `nexus_search`, `nexus_read_preview`,
//!   and `nexus_graph_neighbors` (zero write/delete/exec tools).

use crate::engine::EngineSession;
use crate::slice2::ScopedSearchQuery;
use nexus_kernel::{CancelToken, FileId, NexusError, NexusErrorCode, NexusResult};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::net::SocketAddr;

/// Canonical `consent_grants.provider` for the local MCP server.
pub const MCP_CONSENT_PROVIDER: &str = "local_mcp";

/// Canonical `consent_grants.scope` for read-only local MCP tool access.
pub const MCP_CONSENT_SCOPE: &str = "local_mcp_read";

/// Default loopback-only MCP bind address.
pub const DEFAULT_MCP_BIND_ADDR: &str = "127.0.0.1:47470";

/// Maximum preview bytes returned by `nexus_read_preview`.
const MAX_MCP_PREVIEW_BYTES: u64 = 64 * 1024;

/// Read-only MCP tool identifiers exposed when consent is active.
pub const MCP_READ_ONLY_TOOLS: &[&str] = &[
    "nexus_list_roots",
    "nexus_search",
    "nexus_read_preview",
    "nexus_graph_neighbors",
];

/// Status DTO surfaced to Settings → Local AI & MCP.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpStatusDto {
    /// True only when explicit `local_mcp:local_mcp_read` consent grant is active.
    pub enabled: bool,
    /// Loopback-only bind address (`127.0.0.1:47470`).
    pub bind_addr: String,
    /// Explicit root ID allowlist.
    pub allowed_roots: Vec<String>,
    /// Copyable MCP client configuration JSON snippet.
    pub config_snippet_json: String,
    /// Read-only tool names exposed by this server.
    pub tools: Vec<String>,
}

/// Strictly validate that `bind_addr` resolves to a loopback IP (`127.0.0.1` or `::1`).
pub fn validate_loopback_bind_addr(bind_addr: &str) -> NexusResult<SocketAddr> {
    let addr: SocketAddr = bind_addr.trim().parse().map_err(|e| {
        NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid MCP bind address '{bind_addr}': {e}"),
            false,
        )
    })?;
    if !addr.ip().is_loopback() {
        return Err(NexusError::new(
            NexusErrorCode::PermissionDenied,
            format!("MCP server must bind to loopback only (rejected '{addr}')"),
            false,
        ));
    }
    Ok(addr)
}

/// Build a copyable MCP client configuration JSON snippet.
pub fn build_mcp_config_snippet(bind_addr: &str, allowed_roots: &[String]) -> String {
    let snippet = json!({
        "mcpServers": {
            "nexus": {
                "transport": "loopback-jsonrpc",
                "endpoint": format!("http://{bind_addr}/mcp"),
                "readOnly": true,
                "allowedRoots": allowed_roots,
            }
        }
    });
    serde_json::to_string_pretty(&snippet).unwrap_or_else(|_| "{}".to_owned())
}

impl EngineSession {
    /// Return current default-OFF MCP consent status and copyable configuration snippet.
    pub fn mcp_status(&self, allowed_roots: Vec<String>) -> NexusResult<McpStatusDto> {
        let enabled = self.is_consent_granted(MCP_CONSENT_PROVIDER, MCP_CONSENT_SCOPE)?;
        Ok(McpStatusDto {
            enabled,
            bind_addr: DEFAULT_MCP_BIND_ADDR.to_owned(),
            config_snippet_json: build_mcp_config_snippet(DEFAULT_MCP_BIND_ADDR, &allowed_roots),
            allowed_roots,
            tools: MCP_READ_ONLY_TOOLS
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
        })
    }

    /// Enable or disable the local MCP server by updating canonical SQLite `consent_grants`.
    pub fn set_mcp_enabled(
        &mut self,
        enabled: bool,
        allowed_roots: Vec<String>,
    ) -> NexusResult<McpStatusDto> {
        if enabled {
            let id = format!(
                "mcp-consent-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis()
            );
            let _ = self.grant_consent(&id, MCP_CONSENT_PROVIDER, MCP_CONSENT_SCOPE)?;
        } else {
            let _ = self.revoke_consent(MCP_CONSENT_PROVIDER, MCP_CONSENT_SCOPE)?;
        }
        self.mcp_status(allowed_roots)
    }
}

/// Dispatch a single JSON-RPC 2.0 MCP request string against `engine` and `allowed_roots`.
pub fn handle_mcp_jsonrpc(
    engine: &EngineSession,
    allowed_roots: &[String],
    request_json: &str,
) -> String {
    let req: Value = match serde_json::from_str(request_json) {
        Ok(v) => v,
        Err(e) => {
            return rpc_error(Value::Null, -32700, &format!("Parse error: {e}"));
        }
    };
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    if req.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return rpc_error(id, -32600, "Invalid Request: expected jsonrpc '2.0'");
    }
    let Some(method) = req.get("method").and_then(Value::as_str) else {
        return rpc_error(id, -32600, "Invalid Request: missing method");
    };
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

    if method == "initialize" {
        return rpc_ok(
            id,
            json!({
                "protocolVersion": "2024-11-05",
                "serverInfo": {
                    "name": "nexus-local-mcp",
                    "version": env!("CARGO_PKG_VERSION"),
                },
                "capabilities": {
                    "tools": {}
                }
            }),
        );
    }

    // Strict default-OFF consent gate for all tool discovery and invocation.
    let consent_ok = engine
        .is_consent_granted(MCP_CONSENT_PROVIDER, MCP_CONSENT_SCOPE)
        .unwrap_or(false);
    if !consent_ok {
        return rpc_error(
            id,
            -32001,
            "Local MCP server is disabled (explicit consent required)",
        );
    }

    let allow_set: BTreeSet<&str> = allowed_roots.iter().map(String::as_str).collect();
    match method {
        "tools/list" => rpc_ok(
            id,
            json!({
                "tools": [
                    {
                        "name": "nexus_list_roots",
                        "description": "List explicitly allowlisted local storage roots (read-only).",
                        "inputSchema": { "type": "object", "properties": {} }
                    },
                    {
                        "name": "nexus_search",
                        "description": "Search indexed files restricted to allowlisted roots (read-only).",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "query": { "type": "string" },
                                "root_ids": { "type": "array", "items": { "type": "string" } },
                                "limit": { "type": "integer" }
                            }
                        }
                    },
                    {
                        "name": "nexus_read_preview",
                        "description": "Read a bounded safe preview for a file inside allowlisted roots.",
                        "inputSchema": {
                            "type": "object",
                            "required": ["file_id"],
                            "properties": { "file_id": { "type": "integer" } }
                        }
                    },
                    {
                        "name": "nexus_graph_neighbors",
                        "description": "Fetch knowledge graph neighbors filtered to allowlisted roots.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "center_file_id": { "type": "string" },
                                "max_nodes": { "type": "integer" }
                            }
                        }
                    }
                ]
            }),
        ),
        "tools/call" => handle_tool_call(engine, &allow_set, id, &params),
        _ => rpc_error(id, -32601, &format!("Method not found: '{method}'")),
    }
}

fn handle_tool_call(
    engine: &EngineSession,
    allow_set: &BTreeSet<&str>,
    id: Value,
    params: &Value,
) -> String {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return rpc_error(id, -32602, "Invalid params: missing tool name");
    };
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));

    match name {
        "nexus_list_roots" => match engine.list_roots() {
            Ok(roots) => {
                let filtered: Vec<_> = roots
                    .into_iter()
                    .filter(|r| allow_set.contains(r.id.as_str()))
                    .collect();
                rpc_tool_ok(id, json!(filtered))
            }
            Err(e) => rpc_error(id, -32000, &e.message),
        },
        "nexus_search" => {
            if allow_set.is_empty() {
                return rpc_tool_ok(id, json!({ "hits": [], "total_hits": 0 }));
            }
            let requested_roots: Vec<String> = args
                .get("root_ids")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            let scoped_roots: Vec<String> = if requested_roots.is_empty() {
                allow_set.iter().map(|s| (*s).to_owned()).collect()
            } else {
                requested_roots
                    .into_iter()
                    .filter(|r| allow_set.contains(r.as_str()))
                    .collect()
            };
            if scoped_roots.is_empty() {
                return rpc_tool_ok(id, json!({ "hits": [], "total_hits": 0 }));
            }
            let query = args
                .get("query")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let limit = args
                .get("limit")
                .and_then(Value::as_u64)
                .map(|n| (n as usize).clamp(1, 50))
                .unwrap_or(20);
            let req = ScopedSearchQuery {
                query,
                root_ids: scoped_roots,
                limit,
                ..ScopedSearchQuery::default()
            };
            match engine.scoped_search(&req, &CancelToken::new()) {
                Ok(page) => rpc_tool_ok(id, json!(page)),
                Err(e) => rpc_error(id, -32000, &e.message),
            }
        }
        "nexus_read_preview" => {
            let Some(file_id) = args.get("file_id").and_then(Value::as_u64) else {
                return rpc_error(id, -32602, "Invalid params: missing integer file_id");
            };
            let file_opt = match engine.store.get_file(FileId(file_id)) {
                Ok(f) => f,
                Err(e) => return rpc_error(id, -32000, &e.message),
            };
            let Some(file) = file_opt else {
                return rpc_error(id, -32004, &format!("file not found: {file_id}"));
            };
            if !allow_set.contains(file.root_id.0.as_str()) {
                return rpc_error(id, -32003, "access denied: file outside MCP root allowlist");
            }
            match engine.preview_file(file_id, MAX_MCP_PREVIEW_BYTES) {
                Ok(preview) => rpc_tool_ok(id, json!(preview)),
                Err(e) => rpc_error(id, -32000, &e.message),
            }
        }
        "nexus_graph_neighbors" => {
            let center = args.get("center_file_id").and_then(Value::as_str);
            if let Some(cid) = center
                && let Ok(parsed) = cid.parse::<u64>()
                && let Ok(Some(file)) = engine.store.get_file(FileId(parsed))
                && !allow_set.contains(file.root_id.0.as_str())
            {
                return rpc_error(id, -32003, "access denied: file outside MCP root allowlist");
            }
            let max_nodes = args
                .get("max_nodes")
                .and_then(Value::as_u64)
                .map(|n| (n as usize).clamp(1, 50))
                .unwrap_or(20);
            match engine.get_knowledge_graph_subgraph(center, max_nodes) {
                Ok(mut graph) => {
                    let mut allowed_ids = BTreeSet::new();
                    graph.nodes.retain(|n| {
                        let ok = engine
                            .store
                            .get_file(FileId(n.file_id))
                            .ok()
                            .flatten()
                            .is_some_and(|f| allow_set.contains(f.root_id.0.as_str()));
                        if ok {
                            allowed_ids.insert(n.id.clone());
                        }
                        ok
                    });
                    graph.edges.retain(|e| {
                        allowed_ids.contains(&e.source) && allowed_ids.contains(&e.target)
                    });
                    rpc_tool_ok(id, json!(graph))
                }
                Err(e) => rpc_error(id, -32000, &e.message),
            }
        }
        other => rpc_error(id, -32601, &format!("Unknown MCP tool: '{other}'")),
    }
}

fn rpc_ok(id: Value, result: Value) -> String {
    serde_json::to_string(&json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    }))
    .unwrap_or_else(|_| "{}".to_owned())
}

fn rpc_tool_ok(id: Value, payload: Value) -> String {
    let text = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_owned());
    rpc_ok(
        id,
        json!({
            "content": [{ "type": "text", "text": text }],
            "isError": false
        }),
    )
}

fn rpc_error(id: Value, code: i32, message: &str) -> String {
    serde_json::to_string(&json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message
        }
    }))
    .unwrap_or_else(|_| "{}".to_owned())
}
