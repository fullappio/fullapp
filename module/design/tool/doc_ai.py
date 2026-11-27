#!/usr/bin/env python3
"""Adds the AI generation section to MECHANICS.md and its values to mechanics.json."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..')

md_path = os.path.join(APP, 'MECHANICS.md')
s = open(md_path).read()
s = s.replace('''* Generation runs in the cloud with an account in the original. The rebuild uses offline
  templates chosen from the prompt's words, plus an optional AI key (person's choice).''', '''* Generation runs in the cloud with an account in the original. The rebuild generates with
  the person's own coding agents through their subscriptions (section 14), or an API key, or
  the offline templates chosen from the prompt's words.''')
if '## 14. AI generation' not in s:
    s += '''

## 14. AI generation with Claude Code and Codex
What the original does with its agent (design.create, frame.create_from_prompt, frame.edit,
node.edit, component.edit in its script API; the "Agent Session Idle" pill at the top left of
the canvas) is done here by the person's own agents, found and checked automatically:
* Detection (on start, every 2 minutes, and every 4 s for 3 minutes after "Connect"): the
  tools are looked for on PATH and in /opt/homebrew/bin, /usr/local/bin, ~/.local/bin,
  ~/.claude/local (an app opened from the Dock has no shell PATH). `claude auth status`
  (JSON: loggedIn, subscriptionType, shown as "Connected · Max") and `codex login status`
  ("Logged in using ChatGPT", shown as "Connected · ChatGPT"). Nothing else is read and no
  credential is kept.
* Models: Claude Code: Default, Opus 5.5, Sonnet 5.5, Haiku 5.5, Fable 5.2. Codex: the list
  `codex debug models` gives (visibility "list"). The choice is kept in the settings.
* Automatic = Claude Code if connected, else Codex, else the API key, else offline templates;
  each can also be chosen alone. "Connect" opens Terminal on `claude auth login` or
  `codex login` (sign-in in the browser); the new connection is picked up by itself.
* A request runs the agent without tools in an empty scratch folder: Claude Code in print
  mode with JSON output, no tools, no MCP servers, no saved session, no user settings and the
  design rules as system prompt (request on stdin); Codex with `exec`, read-only sandbox,
  ephemeral session, its last message written to a file. 10-minute limit; "Stop" ends it.
* What is asked: nothing selected: new screen(s); a frame: the whole screen changed; several
  frames: each in turn; a layer: only that layer; in the studio: the component or its layer;
  the home prompt: a new app with its colours and 3 screens; the frame title's refresh icon:
  the frame generated again. Every request carries the design's colour tokens, text styles and
  shared components (name, parameters, variants) so the agent reuses them; replies are JSON,
  filled with each kind's defaults; component references by name become instances.
* Measured live on this computer: Claude Code (Sonnet 5.5) made a "Profil du médecin" screen
  reusing Section Header, Date Pill and Stat Mini in about 90 s; Codex (default model) changed
  a button's icon in about 20 s. Material icon names are drawn with the matching Lucide icon
  (248 names mapped).
* Placement: the picker sits in the prompt box at the bottom ("Claude · Sonnet 5.5"), the
  same menu opens from the top-bar picker and from the two connection rows at the bottom of
  the left panel.
'''
open(md_path, 'w').write(s)

js_path = os.path.join(APP, 'mechanics.json')
m = json.load(open(js_path))
for v in m['values']:
    if v['name'] == 'prompt generation':
        v['value'] = 'Claude Code / Codex subscriptions (automatic), API key, or offline templates'
        if 'estimated' in v:
            del v['estimated']
        v['source'] = 'agents.rs: claude auth status / codex login status, live runs'
rows = [
    ("agent check interval", 120, None),
    ("agent request time limit", 600, None),
    ("claude models", "Default, Opus 5.5, Sonnet 5.5, Haiku 5.5, Fable 5.2", "claude --model aliases"),
    ("codex models", "from codex debug models (visibility list)", "codex debug models"),
    ("new screen with Claude Sonnet 5.5", "about 90 s", "live run"),
    ("layer change with Codex", "about 20 s", "live run"),
]
names = {v['name'] for v in m['values']}
for name, val, src in rows:
    if name in names:
        continue
    row = {"name": name, "group": "AI generation", "value": val}
    if src:
        row["source"] = src
    else:
        row["estimated"] = True
    m['values'].append(row)
json.dump(m, open(js_path, 'w'), ensure_ascii=False, indent=1)
print(len(m['values']))
