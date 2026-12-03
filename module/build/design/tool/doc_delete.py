#!/usr/bin/env python3
"""Adds §21 (deleting a project) to MECHANICS.md and mechanics.json."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..')

md_path = os.path.join(APP, 'MECHANICS.md')
s = open(md_path).read()
if '## 21. Deleting a project' not in s:
    s += '''

## 21. Deleting a project
As in the original (§18): hovering a row of My Designs shows its trash in place of the time;
a click turns it into a red "Delete" (76 x 24, #FBE4E1, text #D04530) and a second click
deletes the project, with the "Project Deleted" message.
* The trash stays while the pointer is anywhere on the row, the trash included (it used to
  vanish under the pointer, so the click opened the project instead: the person's report).
* A click elsewhere or Escape takes the red "Delete" back. Right-clicking a row offers Open
  and "Delete project...". The project menu in the editor has "Delete Project...", which goes
  to the start page with that project's red "Delete" waiting.
* The bundled MediConnect project is put in once only (the settings remember it): deleted,
  it no longer comes back at the next start. With every project deleted the app opens on the
  start page. Checked live on the test copy (delete, restart, Escape, editor menu).
'''
open(md_path, 'w').write(s)

js_path = os.path.join(APP, 'mechanics.json')
m = json.load(open(js_path))
rows = [
    ("delete confirm pill", "76 x 24, #FBE4E1, text #D04530 \"Delete\"", "capture x0_home (hover, trash, Delete)"),
    ("delete trash target", "22 x 22, 22 px from the row's right edge", None),
    ("delete cancel", "click outside the row or Escape", None),
    ("bundled sample project", "added once; a deleted one stays deleted", None),
]
names = {v['name'] for v in m['values']}
for name, val, src in rows:
    if name in names:
        continue
    row = {"name": name, "group": "Home projects", "value": val}
    if src:
        row["source"] = src
    else:
        row["estimated"] = True
    m['values'].append(row)
json.dump(m, open(js_path, 'w'), ensure_ascii=False, indent=1)
print(len(m['values']))
