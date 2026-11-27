#!/usr/bin/env python3
"""Adds §20 (pictures attached on the home page) to MECHANICS.md and mechanics.json."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..')

md_path = os.path.join(APP, 'MECHANICS.md')
s = open(md_path).read()
if '## 20. Pictures attached on the home page' not in s:
    s += '''

## 20. Pictures attached on the home page
In the original, the home prompt's "+" opens a small menu above it (180 px, white, shadow)
with "Attach image" and "Slides"; "Attach image" opens the system's file window for pictures
(captures z1_plus, z2_open; it was cancelled, nothing was sent).
* The rebuild's "+" menu: "Attach image" (the system file window, titled "Attach image",
  pictures only, several at once) and "Blank design". Pictures can also be dropped on the
  page (the box's border turns to the accent colour: "Drop pictures to attach them").
  "Slides" is not reproduced.
* Up to six PNG, JPEG, GIF or WebP pictures (what the AI services read); others are refused
  with a message. Each is copied into the data folder's attachments/ and shown as a 52 px
  thumbnail in the prompt box (which grows by 64 px), with a × to take it away.
* They go with what the prompt starts: the eight style proposals, the app's plan and every
  page. Codex gets them attached (--image=<file>); Claude Code gets copies in its scratch
  folder and only the Read tool to open them (copies removed afterwards); an API key sends
  them as base64 image blocks. The AI is told to follow their look, layout and content,
  colours still from the theme's tokens. Checked live: Codex and Claude both described a
  test picture correctly.
'''
open(md_path, 'w').write(s)

js_path = os.path.join(APP, 'mechanics.json')
m = json.load(open(js_path))
rows = [
    ("home + menu", "Attach image, Slides (original); Attach image, Blank design (rebuild)", "capture z1_plus"),
    ("attached pictures at most", 6, None),
    ("attachment thumbnail", "52 px, 8 px corners, 60 px apart", None),
    ("attachment formats", "PNG, JPEG, GIF, WebP", "AI services' image formats"),
]
names = {v['name'] for v in m['values']}
for name, val, src in rows:
    if name in names:
        continue
    row = {"name": name, "group": "Home attachments", "value": val}
    if src:
        row["source"] = src
    else:
        row["estimated"] = True
    m['values'].append(row)
json.dump(m, open(js_path, 'w'), ensure_ascii=False, indent=1)
print(len(m['values']))
