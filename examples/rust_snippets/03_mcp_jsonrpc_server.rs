// Reference architecture snippet from CutFlow Studio (crates/cutflow-cli)
// Lightweight stdio JSON-RPC 2.0 MCP Server + atomic non-destructive .cutflow.json writes.

use serde_json::{json, Value};
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;

pub fn serve_stdio_mcp<F>(mut dispatch_tool: F) -> io::Result<()>
where
    F: FnMut(&str, Value) -> Result<Value, String>,
{
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();

    for line in stdin.lock().lines() {
        let raw = line?;
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err = json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":e.to_string()}});
                writeln!(stdout, "{err}")?;
                stdout.flush()?;
                continue;
            }
        };
        let id = req.get("id").cloned().unwrap_or(Value::Null);
        let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
        if req.get("id").is_none() && method.starts_with("notifications/") {
            continue;
        }
        let params = req.get("params").cloned().unwrap_or(Value::Null);
        let resp = match method {
            "initialize" => json!({
                "jsonrpc": "2.0", "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "cutflow-mcp", "version": "0.1.0" }
                }
            }),
            "tools/call" => {
                let name = params["name"].as_str().unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                match dispatch_tool(name, args) {
                    Ok(val) => json!({
                        "jsonrpc": "2.0", "id": id,
                        "result": { "content": [{ "type": "text", "text": serde_json::to_string_pretty(&val).unwrap_or_default() }], "isError": false }
                    }),
                    Err(msg) => json!({
                        "jsonrpc": "2.0", "id": id,
                        "result": { "content": [{ "type": "text", "text": msg }], "isError": true }
                    }),
                }
            }
            _ => json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":"method not found"}}),
        };
        writeln!(stdout, "{resp}")?;
        stdout.flush()?;
    }
    Ok(())
}

/// Atomic temp-write + rename keeps live desktop GUI / WebSocket watchers race-free.
pub fn save_project_atomic(path: &Path, state_json: &str) -> io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, state_json)?;
    fs::rename(&tmp, path)
}
