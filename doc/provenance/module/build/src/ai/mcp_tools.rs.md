# module/build/src/ai/mcp_tools.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::commands::{self, find_mut, root_mut, Command};`

```text
The `fullapp` MCP server the coding agents use to edit the builder's project, as FlutterFlow does: "Chat
with a coding agent that edits this FlutterFlow Studio project through the FlutterFlow MCP tools." (0x3f75360),
"Runs locally on your computer and uses FlutterFlow MCP to interact with your project." (0x3e8f350). The original
names its server `flutterflow_ai` (0x427ef60) and pre-approves it for the workspace with `mcp(flutterflow_ai/*)`
(0x3d3ff20, 0x4118ec0); here it is `fullapp` and `mcp(fullapp/*)`. Tool names follow the original's
project operations (add_page 0x4112b70, insert_widget 0x3de1480,
replace_widget 0x423b8b0, delete_widget 0x40553d0, move_widget 0x3e9da20, delete_page 0x3ee6730,
update_app_state 0x3c56b00, create_data_type 0x3ea0640).

It runs as `fullapp --mcp-server <folder>` over stdio (JSON-RPC, one message per line) and edits
<folder>/fullapp/project.json; FullApp loads that file back into the builder after the agent's turn.
```

## ligne 332 — `pub fn claude_config(exe: &Path, dir: &Path) -> String {`

```text
How each agent is told about the server (the original registers its own per CLI: "registered flutterflow_ai MCP
for the agy CLI", 0x41c5ff0).
```

## ligne 355 — `assert!(refused("update_app_state", json!({ "name": "class", "type": "String" })).contains("Cannot use \"class…`

```text
Names the generated code can't use (`AppState().class`, `String get  => _;`, two fields `a`).
FlutterFlow's messages (variableNameValidator; its dialogs refuse these: shots/chasse-bugs/ff/C8).
```
