#!/usr/bin/env python3
"""Adds the Theme tab section (§17) to MECHANICS.md and its values to mechanics.json."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..')

md_path = os.path.join(APP, 'MECHANICS.md')
s = open(md_path).read()
if '## 17. Themes' not in s:
    s += '''

## 17. Themes: the original's presets, fonts and Theme tab
Read from the original on 2026-11-19 (captures shots/original/theme, its script API
theme.get()). The person's MediConnect in the original now has a forest-green theme
(primary #228B22 on cream #FEFEF8, Source Sans 3 / Cabin / JetBrains Mono); the rebuild's
bundled copy takes exactly that theme, and a saved MediConnect still on one of the rebuild's
old stand-in presets (Slate, Fern...) is moved to it once.
* A theme = three fonts (primary, secondary, mono), 34 colour tokens for light and for dark,
  15 text styles (font role, size, weight, line height), spacing none..xxxl, radii
  none..full, the Corner Radius slider value (radius_scale), 7 shadow tokens (colour
  #RRGGBBAA, dx, dy, blur, spread). Old saves get "Sans" -> Inter, "Serif" -> Lora,
  "Mono" -> JetBrains Mono, "Rounded" -> Quicksand.
* Preset Themes (15): Bold & Vibrant, Soft & Organic, Sharp & Professional, Playful & Chunky,
  Luxe & Editorial, Retro & Nostalgic, Clean & Technical, Warm & Cozy, Futuristic &
  Immersive, Scandinavian & Functional, Brutalist & Raw, Pastel & Dreamy, Industrial &
  Utilitarian, Art Deco & Elegant, Nature & Grounded. Each was picked in a temporary
  design in the original and read whole with theme.get() (data/theme_presets.json); the
  temporary design was deleted afterwards ("Project Deleted"). The list shows "Generated
  Theme" first (the theme the design was made with; picking it brings it back), then the
  presets with their primary and secondary colours as two dots and a check on the current
  one; the field says "Custom" once a value is edited.
* Fonts: the original downloads Google fonts at run time (google_fonts, cached in its
  Application Support folder). The rebuild does the same through Google Fonts' public CSS
  service (weights 400/500/600/700, else 400), keeps them in its data folder's fonts/, and
  draws every text with its style's font; until a font is there, and offline, Inter is used.
  The font menu: a "Search fonts..." box, Inter, Roboto, Open Sans, Lato, Poppins,
  Montserrat, Noto Sans, Source Sans 3, Merriweather, Work Sans, Sora, JetBrains Mono, Geist,
  then the 1,709 families the original offers, each written in its own font once on this
  computer (the first 13 are fetched when the menu opens).
* Sliders, measured by clicking each at 0, 1/8 ... 1 and reading theme.get():
  Spacing: every step = base (0, 4, 8, 16, 24, 32, 48, 64) x 4 x value, rounded; the
  position is md / 64. Corner Radius: base (0, 2, 4, 8, 12, 16, 24) x 4 x value, "full"
  9999 stays. Text Size: multiplier 0.5 + 1.5 x value (0.5x .. 2.0x), every size rescaled.
  Words (fifths of the track): Compact, Tight, Default, Relaxed, Spacious; Sharp, Subtle,
  Default, Rounded, Pill; the text slider shows "1.0x".
* Look (pixels of the captures): sections divided by #E1E2E2 lines; titles Geist 500 11.5
  #0B0B0E with a grey count "(15)" #9A9A9A and a #A1A1A1 chevron at x 243; the first title
  at y 150, the others 25 px under their line, a closed section 49 px tall. Fields 30 px,
  #E7E8E8 border, radius 8, 38 px apart, from x 95 (labels #464646 at x 10, cut with "...");
  colour fields: 16 px swatch (solid half + checkered half when see-through), #RRGGBB, the
  opacity % in #AEAEAE; groups Brand 12, Surfaces & Content 12, Status 8, Utility 2; a click
  opens a picker (saturation square, hue bar, opacity bar, hex row). Sliders: 6 px #E1E2E2
  track filled #464646, 15 px knob; the word in Geist Mono on a #F4F4F4 chip at the right.
  Constants open in place: Spacing / Radii as label + number rows; Typography as rows
  "> name ... 113px" opening font (primary/secondary/mono), size, weight ("400 - Regular"),
  height; Shadows as rows with a small white square wearing the shadow, opening colour,
  dx, dy, blur, spread. Colors says "(Dark)" and edits the dark set when the design is dark.
* The field borders, separators and rows fall on the same pixels as the original's at
  1440 x 900 (column scans of both captures), within 1 px for text.
'''
open(md_path, 'w').write(s)

js_path = os.path.join(APP, 'mechanics.json')
m = json.load(open(js_path))
rows = [
    ("preset themes", "15 presets of the original + Generated Theme + Custom", "theme.get() after picking each"),
    ("theme fonts", "primary, secondary, mono (Google Fonts, fetched at run time)", "theme.get() fonts"),
    ("font list", "13 first + 1709 families", "original font_previews"),
    ("spacing slider", "base 0,4,8,16,24,32,48,64 x 4 x value", "slider clicked at 9 positions"),
    ("radius slider", "base 0,2,4,8,12,16,24 x 4 x value; full 9999", "slider clicked at 9 positions"),
    ("text size slider", "0.5x + 1.5 x value", "slider clicked at 9 positions"),
    ("slider words", "Compact/Tight/Default/Relaxed/Spacious; Sharp/Subtle/Default/Rounded/Pill", "slider captures"),
    ("slider word thresholds", "fifths of the track", None),
    ("theme section title y", 150, "capture t2_theme_tab"),
    ("theme field pitch", 38, "capture t2_theme_tab"),
    ("theme separator colour", "#E1E2E2", "capture t2_theme_tab"),
    ("theme field border", "#E7E8E8", "capture t2_theme_tab"),
    ("MediConnect theme now", "#228B22 on #FEFEF8, Source Sans 3 / Cabin / JetBrains Mono", "theme.get()"),
    ("assets section content", "No assets yet.", None),
]
names = {v['name'] for v in m['values']}
for name, val, src in rows:
    if name in names:
        continue
    row = {"name": name, "group": "Theme", "value": val}
    if src:
        row["source"] = src
    else:
        row["estimated"] = True
    m['values'].append(row)
json.dump(m, open(js_path, 'w'), ensure_ascii=False, indent=1)
print(len(m['values']))
