# module/build/src/ai/tool_groups.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::ai::builder::{Line, ToolState};`

```text
FlutterFlow Studio 7.2.41 ARM64 rules. Addresses and adapter limits: MECHANICS.md.
```

## ligne 39 — `fn mcp_name(name: &str) -> Option<String> {`

```text
_mcpTool 0x16fcc74: project_ prefix, or mcp__server__tool (keep embedded __).
```

## ligne 85 — `fn subject(line: &Line, edited_paths: &HashSet<String>, current_screen: Option<&str>) -> Option<String> {`

```text
_subjectOf 0x16fc8f0, with the exact constant sets from its object-pool loads.
```

## ligne 102 — `pub(crate) fn group_burst(chat: &[Line], start: usize, end: usize) -> Vec<Group> {`

```text
_groupBurst 0x16fc180: collect edited paths, then group by first-seen subject.
Other message roles end the burst in groupTranscriptRows 0x16fbea4.
```
