#!/usr/bin/env python3
"""Adds §19 (free photos from Pixabay) to MECHANICS.md and its values to mechanics.json."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..')

md_path = os.path.join(APP, 'MECHANICS.md')
s = open(md_path).read()
if '## 19. Free photos' not in s:
    s += '''

## 19. Free photos (Pixabay)
The original's proposals show real photos from Pixabay, a free stock-photo library. The
rebuild does the same with the person's own free key (Settings > "Free photos (Pixabay)";
it is kept in the settings file on this computer, never in the project).
* What is searched: an Image layer's name, without words such as "image", "photo", "hero"
  (a plain "Image" stays a placeholder); the AI is asked to name each picture in 2 to 5
  English words; French words are searched as French. Only those words go to Pixabay.
* Which photo: the first hit for the layer's shape (horizontal when wider than 1.2, vertical
  when narrower than 0.83, else any), safe search on; drawn "cover" (cropped around its
  centre) inside the layer's corners.
* Pixabay's rules kept: a search is reused for 24 h (data folder images/search-*.json, with
  only the photo's id and address), photos are downloaded once and kept (images/px-<id>.jpg)
  instead of being loaded from Pixabay each time, at most 4 downloads at a time, and
  "Photos: Pixabay" is written at the bottom of the canvas and of the Style Explorer
  whenever one of its photos is shown.
* Without a key, offline, or when nothing matches, the grey picture placeholder stays. A
  refused key is said once ("Pixabay refused the key in Settings...") and no more searches
  are made until the key changes; photos already on this computer are still shown.
* Checked: the key first given was refused by Pixabay ("Invalid API key"; its second part
  has 24 characters where Pixabay's have 25), so the refusal path was checked live and the
  drawing of a stored photo with a local test picture; a search with a valid key is
  unverified until the person's key is set.
'''
open(md_path, 'w').write(s)

js_path = os.path.join(APP, 'mechanics.json')
m = json.load(open(js_path))
rows = [
    ("photo search cache", "24 h", "Pixabay API terms"),
    ("photo downloads at once", 4, None),
    ("photo orientation thresholds", "wider than 1.2 horizontal, narrower than 0.83 vertical", None),
    ("photo fit", "cover, centred", None),
    ("photo attribution", "Photos: Pixabay", "Pixabay API terms"),
    ("photo search size", "webformat (up to 640 px)", "Pixabay API"),
]
names = {v['name'] for v in m['values']}
for name, val, src in rows:
    if name in names:
        continue
    row = {"name": name, "group": "Free photos", "value": val}
    if src:
        row["source"] = src
    else:
        row["estimated"] = True
    m['values'].append(row)
json.dump(m, open(js_path, 'w'), ensure_ascii=False, indent=1)
print(len(m['values']))
