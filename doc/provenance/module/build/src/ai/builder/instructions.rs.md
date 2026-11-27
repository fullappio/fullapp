# module/build/src/ai/builder/instructions.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 12 — `pub fn write_agent_files(dir: &Path, names: &crate::export::codegen::Names, project_name: &str) -> Vec<String>…`

```text
Instructions for the agents, written next to the code once: AGENTS.md for every agent and, for Claude Code,
CLAUDE.md plus a check after each edit ("Made for Claude Code; other agents get the same files and AGENTS.md,
without the automatic check after each edit.", 0x3dd9650).
```

## ligne 97 — `("GEMINI.md", format!("{block}\nSee also AGENTS.md.\n")),`

```text
the original writes GEMINI.md too (0x3fe0000): Gemini CLI reads that file, not AGENTS.md
```
