#!/usr/bin/env python3
"""Adds §18 (home, Style Explorer, apps made side by side, the AI's instructions) to
MECHANICS.md and its values to mechanics.json."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..')

md_path = os.path.join(APP, 'MECHANICS.md')
s = open(md_path).read()
if '## 18. Home, Style Explorer' not in s:
    s += '''

## 18. Home, Style Explorer and apps made side by side
Filmed on the original on 2026-11-19 with one "Explore Styles" generation the person allowed
(the design it created, "YogaBook", was deleted afterwards from the home list).
* Home (captures t0_start, x0_home): a 288 px sidebar (window buttons, the app's name, New
  Design, Search with its shortcut keys, Integrations, My Designs with how long ago each was
  changed: "1m", "28m", "8/13"; hovering a row shows its trash, then a red "Delete" to
  confirm) and, centred, a 338 x 24 switch "Explore Styles" | "Instant Generation" (white
  half on #EFEFEF), a 750 x 114 prompt box (#F5F5F5, radius 14, "What kind of app do you want
  to design today?", "+", phone / desktop, send) and suggestion chips in a monospace font.
  The rebuild uses its own name and suggestions (no brand names); Integrations opens the AI
  connections; the bottom row has settings and the light / dark interface.
* Explore Styles (the default) opens the Style Explorer at once: a sidebar ("Style Explorer",
  "Browse and refine style directions...", "N variants across M generations", six numbered
  tips, the groups "Original styles" with their count) and eight skeleton phone cards
  (300 x 655, 33 px apart; three skeleton layouts) that fill as the proposals arrive. The
  original's eight came in about 20 s; each was the app's main screen in a different style
  (three of its preset themes and five named styles such as "De Stijl" or "Munich 1972"),
  saved as frames named after the style.
* Hovering a proposal shows a frosted strip at the top with the style's name and a refresh
  icon (Regenerate), and a frosted panel at the bottom with More Like This (a new group of
  nearby variations), Remix Colors (the palette shifts at once), Prompt for Changes and a
  black "Use This Style" button.
* The rebuild: 16 style directions written for it, each on one of the 15 preset themes;
  eight per generation, four for More Like This. Use This Style makes a design with that
  theme and that screen as "Home", then plans the app and makes its other screens.
* Instant Generation and Use This Style: skeletons appear at once (4, or 3 beside the chosen
  screen); a short plan names the app, picks its preset theme (when none is chosen), its tab
  bar and 4 to 6 screens with a one-line brief; the skeletons are renamed / added / taken
  away to match, then every screen is asked for at the same time and fills its skeleton when
  it is ready (the agent pill says "N Active Agents", as the original's "1 Active Agent").
  Up to eight requests run side by side; each reply goes into its own design even if the
  person opened another one meanwhile.
* Speed, measured on this computer for one proposal-sized screen: Claude Code (Haiku 5.5)
  about 55 to 66 s, of which 47 to 60 s of thinking (11 000 to 15 000 thinking tokens even at
  low effort or with thinking settings off), Sonnet 5.5 at low effort about 50 s, Codex at
  low effort about 21 s. Quick work (proposals, plans, pages) therefore runs at low effort
  and, in Automatic mode, on Codex when it is connected; a chosen agent is kept. Live runs in
  the rebuild with Codex: eight proposals in about 33 s; Use This Style to a 6-screen app in
  about 45 s (plan about 12 s, then five screens side by side).
* Replies are read leniently: scale tokens ("md", "lg") and "full" for sizes and corners,
  "16px", whole numbers written as 2.0, [vertical, horizontal] paddings; a missing comma, a
  trailing comma or a reply cut short is mended (the complete part is kept).

### What the AI is told
The original's own generation prompts run on its servers; what its app carries are
component usage notes, layout notes and style packs. The rebuild's instructions (prompts.rs)
are its own, one per task: a screen, an app plan, a style proposal, a change to a layer. All
share the node format and these rules: a Container holds one child and several children go
in a Row / Column / Stack / Wrap; the root is a full-size Column on "background" with room for
the status bar; header, scrolling body, then the bottom navigation, identical on every tab
with only the selected item moving; charts, pictures and lists always bounded; switches at
the right end of full-width rows; touch targets of at least 44 px; theme colour tokens and
text styles only, the theme's spacing scale; one focal point and one primary action per
screen; realistic short content in the request's language, no brands; reuse the design's
shared components; 25 to 60 nodes (30 to 45 for a proposal); JSON minified on one line.
'''
open(md_path, 'w').write(s)

js_path = os.path.join(APP, 'mechanics.json')
m = json.load(open(js_path))
rows = [
    ("style proposals per generation", 8, "film of the original"),
    ("original's proposals time", "about 20 s", "film of the original"),
    ("more like this batch", 4, None),
    ("proposal card", "300 x 655, 33 px apart", "film of the original"),
    ("home sidebar width", 288, "capture t0_start"),
    ("home mode switch", "338 x 24", "capture t0_start"),
    ("home prompt box", "750 x 114, #F5F5F5, radius 14", "capture t0_start"),
    ("skeletons before the plan", "4 (3 beside a chosen screen)", None),
    ("screens per planned app", "4 to 6", None),
    ("requests side by side", 8, None),
    ("one proposal, Claude Haiku 5.5", "about 55-66 s (47-60 s thinking)", "timed on this computer"),
    ("one proposal, Codex low effort", "about 21 s", "timed on this computer"),
    ("eight proposals in the rebuild (Codex)", "about 33 s", "live run"),
    ("Use This Style to six screens (Codex)", "about 45 s", "live run"),
    ("agent pill while working", "N Active Agents", "capture t5_probe"),
]
names = {v['name'] for v in m['values']}
for name, val, src in rows:
    if name in names:
        continue
    row = {"name": name, "group": "Home and Style Explorer", "value": val}
    if src:
        row["source"] = src
    else:
        row["estimated"] = True
    m['values'].append(row)
json.dump(m, open(js_path, 'w'), ensure_ascii=False, indent=1)
print(len(m['values']))
