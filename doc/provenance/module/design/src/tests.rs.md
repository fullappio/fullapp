# module/design/src/tests.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 193 — `let r = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), vec2(100.0, 100.0));`

```text
1000×800 view: padding = min(800·0.32, 96) = 96 → available 808×608
```

## ligne 245 — `for (i, f) in d.frames.iter().enumerate() {`

```text
frame.list in the original: x = 0, 470, 940… (440 wide + 30 gap); Dossier Patient is 440×1281
```

## ligne 300 — `t.set_spacing_value(0.5);`

```text
Spacing: base × 4 × value (measured: 0.5 → md 32, 0.125 → md 8); the word in fifths
```

## ligne 307 — `t.set_radius_value(0.5);`

```text
Corner Radius: base 0, 2, 4, 8, 12, 16, 24 × 4 × value; "full" stays
```

## ligne 342 — `let med = d.components.iter().find(|c| c.name == "Med Item").unwrap();`

```text
the med item's "urgent" variant turns its accent bar red (capture 16_med_item)
```

## ligne 419 — `let f956 = egui::Rect::from_min_size(egui::pos2(1880.0, 0.0), vec2(440.0, 956.0));`

```text
the original's fit, measured: 440×956 at 56 % in a 910×900 canvas, 48 % in 910×816,
440×1281 at 38 % in 910×844
```

## ligne 443 — `let d = generator::mediconnect_design();`

```text
the original's Layers header: Connexion 38, Tableau de bord 49, Dossier Patient 66,
Ordonnances 45, Calendrier 39 (captures shots/original/panels and behaviour)
```

## ligne 493 — `let b = skeleton_blocks(440.0, 956.0);`

```text
the blocks of a 440 × 956 frame: header, picture, two lines, two buttons, bottom bar
```

## ligne 642 — `let uv = cover_uv([640, 427], egui::vec2(100.0, 100.0));`

```text
"cover": a 640 × 427 photo in a square keeps its full height and its middle part
```
