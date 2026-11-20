#!/usr/bin/env python3
"""Adds the page-creation animation and the one-design-system rules to MECHANICS.md and
mechanics.json."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..')

md_path = os.path.join(APP, 'MECHANICS.md')
s = open(md_path).read()
s = s.replace('''* Placement: the picker sits in the prompt box at the bottom ("Claude · Sonnet 5.5"), the
  same menu opens from the top-bar picker and from the two connection rows at the bottom of
  the left panel.''', '''* Placement: the picker sits in the prompt box at the bottom ("Claude · Sonnet 5.5") and
  the same menu opens from the top-bar picker. The side panels carry no agent rows (the
  original's left panel has none either).''')
if '## 15. Making a page' not in s:
    s += '''

## 15. Making a page: the skeleton, as the original does it
Filmed on the original at 60 fps (one screen asked from the prompt box with nothing
selected; the test page and the component it made were deleted afterwards with the
original's own frame.delete / component.delete), then measured pixel by pixel:
* At once a frame named "New Screen <n>" (one past the highest n already used; the
  original's was "New Screen 2" after the person's "New Screen 1") takes the next place on
  the right (x = right edge + 30) and appears in the Frames list. The camera does not move
  when that place is on screen; when it is not, the rebuild slides it into view at the same
  zoom (fits it when it is too big).
* Its card fades in (0.36 s, linear) while growing from 90 % to 100 % around its centre
  (0.4 s, decelerating: the card edge travelled 31, 29, 26, 24 ... 1, 0 px at 1/60 s).
* Skeleton (frame units, 440 x 956 frame at 73 %): card #FCFCFC; the screen's name in grey
  at (16, 18); a header bar 42 high at y 52; a picture block 178 high at y 120; two text
  lines 16 high at y 316 and 340 (the second 49 % as long); two buttons 46 high side by side
  (12 apart) at y 380; a bar 44 high 35 above the bottom. Blocks #E3E3E3 with 8 corners.
* The blocks breathe: full grey until 0.7 s, then to 30 % and back, 1.5 s each way, eased
  (measured grey 236 -> 246 -> 236 at 8.85 s, 10.45 s, 11.9 s; dark plateau 0.25 s).
* When the reply arrives the skeleton is replaced by the screen in one frame (no fade), it
  keeps its "New Screen <n>" name, and neither the selection nor the camera changes.
* A new design (home prompt) shows three skeletons; the reply names its screens. Stopped or
  failed requests take their skeletons away. A frame or layer being changed shows a
  breathing white veil and a dark "Regenerating..." label with a spinner (queued ones
  "Waiting..."); the original has a RegeneratingOverlay but it was not filmed (estimated).
* Skeleton frames are not saved as screens: a design reopened after a crash mid-generation
  drops them.

## 16. One design system for every page
The original's generated page (46 layers) was built from the project's own pieces: 19
component instances (Stat Mini x3, Section Header x2, Date Pill x5, Schedule Slot x8 - a
component it created for the repeated slot - and the standard Button) and colour tokens
("background"). The rebuild does the same in two steps:
* What the agent is told: a style guide built from the design itself - colour tokens only,
  text styles only, the spacing scale (theme scale plus the values the screens use at least
  twice), the corner scale and the corners the screens use most, shadows only if the screens
  have them - and two of the design's own screens (those with the most shared components) as
  references to copy: same header, section titles, cards, rows, bottom navigation.
* What is done to the reply before it is shown: every colour becomes a token (hex -> nearest
  token, everyday tokens first on ties; names like "muted" -> secondary_text), every gap,
  padding and margin snaps to the spacing scale, every corner to the corner scale, shadows
  go when the design has none, every font size becomes the nearest text style, and loose
  buttons, text fields, switches and checkboxes become the design's shared Button
  (primary / secondary / outline / ghost / destructive, full width kept), TextField, Switch
  and Checkbox. The offline templates go through the same step.
* So a page changed or added later still follows the theme: changing a token or a text
  style in the Theme tab changes every page at once.
'''
open(md_path, 'w').write(s)

js_path = os.path.join(APP, 'mechanics.json')
m = json.load(open(js_path))
rows = [
    ("skeleton fade-in", "0.36 s linear", "60 fps film of the original"),
    ("skeleton grow", "90 % to 100 % in 0.4 s, ease-out", "60 fps film of the original"),
    ("skeleton pulse", "100 % to 30 %, 1.5 s each way, eased, first after 0.7 s", "pixels of the film"),
    ("skeleton colours", "card #FCFCFC, blocks #E3E3E3, name #CECECE", "pixels of the film"),
    ("skeleton blocks", "header 42 @52, picture 178 @120, lines 16 @316/@340, buttons 46 @380, bar 44 @h-79", "pixels of the film"),
    ("new screen name", "New Screen <n+1>", "original frame.list"),
    ("skeleton to screen", "instant, no fade, camera and selection unchanged", "60 fps film of the original"),
    ("regenerating overlay", "white veil 30-60 %, dark label with spinner", None),
    ("generated page pieces", "46 layers, 19 component instances, colour tokens", "original frame.get"),
    ("spacing used twice or more", "added to the theme scale for snapping", None),
]
names = {v['name'] for v in m['values']}
for name, val, src in rows:
    if name in names:
        continue
    row = {"name": name, "group": "Page creation" if not name.startswith(("generated", "spacing")) else "Design system", "value": val}
    if src:
        row["source"] = src
    else:
        row["estimated"] = True
    m['values'].append(row)
json.dump(m, open(js_path, 'w'), ensure_ascii=False, indent=1)
print(len(m['values']))
