# module/build/src/setting/app_setting/live_activity/picker.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use super::{color, hex_text, parse_hex, LiveActivity};`

```text
Live Activities › Accent Color: the field (its swatch, « Unset » or the colour's name, the hex value typed in it)
and the colour picker beside it, as FlutterFlow Studio 7.2.44 draws them
(evidence/settings-parite-20261121/flutterflow/03-app-settings/03-live-activities, captures 13 to 26): the Custom
and Theme tabs, the pipette, the eraser and ×; Custom's saturation and value square, hue and opacity bars, the
HEX / RGB / HSL values, Recent and the project's colours; Theme's search and list.

The original drops what is typed in the field (and Enter opens the picker on its default colour): FullApp keeps a
valid hex value, on leaving the field or on Enter (which then opens the picker on it).
```

## ligne 23 — `const RECENT: [u32; 16] = [0x182C4A, 0x696968, 0x121212, 0x8E8D8E, 0x8C7E8D, 0x4C4342, 0xFDF0C7, 0xFBE69E,`

```text
Recent's colours before any is picked in this session (the original's, sampled on its capture).
```
