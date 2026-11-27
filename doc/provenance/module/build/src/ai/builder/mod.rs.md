# module/build/src/ai/builder/mod.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::*;`

```text
AI Builder: build and edit the exported Flutter project by chatting with a coding agent the person already
uses (Claude Code, Codex, Gemini CLI or Antigravity), as the original's agent_chat does ("Build and edit this
project by chatting with a coding agent, powered by your own Claude or Codex.", 0x3dfcd50).

Each message runs the agent's own command line once, non-interactively, in the project folder; its output is
read line by line (JSON events where the agent offers them). Nothing is sent anywhere else: the agent uses its
own sign-in and plan. See MECHANICS.md, "AI Builder".
```

## ligne 148 — `pub open: bool,`

```text
The AI Agent panel is open ("Open AI Agent Panel" / "Close AI Agent Panel", 0x4183890 / 0x3e6a240).
```

## ligne 150 — `pub left: bool,`

```text
Docked on the left instead of the right (agent_chat_dock_left_aligned, 0x3c75a90).
```

## ligne 152 — `pub window: bool,`

```text
Undocked into its own window ("Dock into editor" brings it back, 0x3ec82f0).
```

## ligne 155 — `pub setup: bool,`

```text
Showing the agent set-up ("Set up your AI agent", 0x3d2ef40) instead of the chat.
```
