use serde_json::{json, Value};
use std::io::{BufRead, Write};

pub struct ServerInfo {
    pub name: String,
    pub version: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

impl Tool {
    pub fn to_json(&self) -> Value {
        json!({ "name": self.name, "description": self.description, "inputSchema": self.input_schema })
    }
}

pub trait Tools {
    fn list(&self) -> Vec<Tool>;
    fn call(&self, name: &str, arguments: &Value) -> Result<String, String>;
}

pub fn answer(info: &ServerInfo, tools: &dyn Tools, msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned()?;
    let method = msg.get("method").and_then(|x| x.as_str()).unwrap_or("");
    let result = match method {
        "initialize" => json!({
            "protocolVersion": msg.pointer("/params/protocolVersion").and_then(|x| x.as_str()).unwrap_or("2024-11-05"),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": info.name, "version": info.version }
        }),
        "tools/list" => json!({ "tools": tools.list().iter().map(Tool::to_json).collect::<Vec<_>>() }),
        "tools/call" => {
            let name = msg.pointer("/params/name").and_then(|x| x.as_str()).unwrap_or("");
            let args = msg.pointer("/params/arguments").cloned().unwrap_or(json!({}));
            match tools.call(name, &args) {
                Ok(t) => json!({ "content": [{ "type": "text", "text": t }] }),
                Err(e) => json!({ "content": [{ "type": "text", "text": e }], "isError": true }),
            }
        }
        "ping" => json!({}),
        _ => return Some(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": format!("unknown method {method}") } })),
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

pub fn serve(info: &ServerInfo, tools: &dyn Tools, input: impl BufRead, mut output: impl Write) {
    for l in input.lines().map_while(Result::ok) {
        let Ok(msg) = serde_json::from_str::<Value>(&l) else { continue };
        if let Some(reply) = answer(info, tools, &msg) {
            let _ = writeln!(output, "{reply}");
            let _ = output.flush();
        }
    }
}

pub fn serve_stdio(info: &ServerInfo, tools: &dyn Tools) {
    let stdin = std::io::stdin();
    serve(info, tools, stdin.lock(), std::io::stdout());
}
