#!/usr/bin/env python3
"""Builds the theme data of the rebuild from what was read out of the original (2026-11-19):

* data/theme_presets.json - the original's 15 preset themes, each read with its own script
  call theme.get() after picking it in the Preset Themes list of a temporary design
  (/tmp/ffd2/mcp/preset_<i>.json, i in list order);
* data/mediconnect_design.json - its theme replaced by the person's current MediConnect theme
  in the original (/tmp/ffd2/mcp/theme_now.json);
* data/google_fonts.txt - the font families the original offers (its font_previews folder),
  with the exact names found in its own text, else Google's casing rules.

Usage: python3 tool/theme_data.py
"""
import json
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(HERE, '..', '..', 'src', 'design', 'data')
MCP = '/tmp/ffd2/mcp'
NAMES = ["Bold & Vibrant", "Soft & Organic", "Sharp & Professional", "Playful & Chunky",
         "Luxe & Editorial", "Retro & Nostalgic", "Clean & Technical", "Warm & Cozy",
         "Futuristic & Immersive", "Scandinavian & Functional", "Brutalist & Raw",
         "Pastel & Dreamy", "Industrial & Utilitarian", "Art Deco & Elegant", "Nature & Grounded"]
TOKENS = ["primary", "on_primary", "primary_container", "on_primary_container", "secondary",
          "on_secondary", "secondary_container", "on_secondary_container", "accent", "on_accent",
          "accent_container", "on_accent_container", "background", "on_background",
          "secondary_background", "surface", "on_surface", "surface_variant", "on_surface_variant",
          "primary_text", "secondary_text", "hint", "outline", "divider", "success", "on_success",
          "warning", "on_warning", "error", "on_error", "info", "on_info", "transparent",
          "full_contrast"]
STYLES = ["display_large", "display_medium", "display_small", "headline_large", "headline_medium",
          "headline_small", "title_large", "title_medium", "title_small", "body_large",
          "body_medium", "body_small", "label_large", "label_medium", "label_small"]
SCALE = ["none", "xs", "sm", "md", "lg", "xl", "xxl", "xxxl"]
RADII = ["none", "xs", "sm", "md", "lg", "xl", "xxl", "full"]
SHADOWS = ["none", "xs", "sm", "md", "lg", "xl", "xxl"]


def font(v):
    return (v or '').replace('google:', '')


def theme(name, snap):
    c = snap['colors']
    return {
        'name': name,
        'font_primary': font(snap['fonts'].get('primary')),
        'font_secondary': font(snap['fonts'].get('secondary')),
        'font_mono': font(snap['fonts'].get('mono')) or 'JetBrains Mono',
        'light': [[k, c['light'][k]] for k in TOKENS if k in c['light']],
        'dark': [[k, c['dark'][k]] for k in TOKENS if k in (c.get('dark') or {})],
        'text_styles': [[k, {'size': s['size'], 'weight': int(s['weight']), 'height': s['height'],
                             'font': s.get('font', 'primary')}]
                        for k in STYLES for s in [snap['text_styles'][k]]],
        'spacing': [[k, snap['spacing'][k]] for k in SCALE if k in snap['spacing']],
        'radii': [[k, snap['radii'][k]] for k in RADII if k in snap['radii']],
        'radius_value': snap.get('radius_scale', 0.25),
        'text_scale': 1.0,
        'shadows': [[k, {'color': v['color'], 'dx': v['dx'], 'dy': v['dy'], 'blur': v['blur'],
                         'spread': v['spread']}]
                    for k in SHADOWS for v in [snap['shadows'][k]] if k in snap['shadows']],
    }


presets = []
for i, name in enumerate(NAMES):
    snap = json.load(open(os.path.join(MCP, 'preset_%d.json' % i)))['returnValue']
    presets.append(theme(name, snap))
json.dump(presets, open(os.path.join(DATA, 'theme_presets.json'), 'w'), ensure_ascii=False, indent=0)

now = json.load(open(os.path.join(MCP, 'theme_now.json')))['returnValue']
dpath = os.path.join(DATA, 'mediconnect_design.json')
design = json.load(open(dpath))
design['theme'] = theme('MediConnect', now)
json.dump(design, open(dpath, 'w'), ensure_ascii=False)

# font families
previews = "/Applications/FlutterFlow Designer.app/Contents/Frameworks/App.framework/Versions/A/Resources/flutter_assets/assets/font_previews"
slugs = sorted({re.sub(r'-(dark|light)\.webp$', '', f) for f in os.listdir(previews) if f.endswith('.webp')})
strings = set()
if os.path.exists('/tmp/ffd2/app_strings.txt'):
    strings = set(l.rstrip('\n') for l in open('/tmp/ffd2/app_strings.txt', errors='ignore'))


def slug(s):
    return re.sub(r'[^a-z0-9]+', '-', s.lower()).strip('-')


known = {}
for s in strings:
    if 2 <= len(s) <= 40 and re.fullmatch(r"[A-Za-z0-9 +'.&-]+", s) and s[0].isupper():
        known.setdefault(slug(s), []).append(s)
UPPER = {'dm', 'ibm', 'pt', 'sc', 'sil', 'jp', 'kr', 'tc', 'hk', 'k2d', 'qld', 'tas', 'sa', 'nsw',
         'vic', 'nz', 'au', 'uk', 'us', 'eb', 'kr', 'jp', 'ui', 'ar', 'gb', 'vf'}


def guess(sl):
    return ' '.join(w.upper() if w in UPPER else w[:1].upper() + w[1:] for w in sl.split('-'))


families = []
for sl in slugs:
    c = known.get(sl)
    families.append(sorted(c, key=lambda x: (-x.count(' '), x))[0] if c else guess(sl))
open(os.path.join(DATA, 'google_fonts.txt'), 'w').write('\n'.join(families) + '\n')
print(len(presets), 'presets,', len(families), 'font families')
