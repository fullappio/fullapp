# module/build/src/studio/light_editor.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use egui::epaint::{ClippedShape, ColorMode, Shape};`

```text
The builder's light look ("Light Mode" in the search bar, round13/light-editor.png). The
editor is drawn with its dark colours, then everything painted outside the app's screen is
recoloured: the neutral greys of the dark builder go to the light builder's, read off the two
captures of the same screen (round13/resize-dragged.png dark, light-editor.png light; sRGB from
the captures' display profile): window #111215 → #F2F4F7, panels #14191D → #FFFFFF, header
strips #1C2126 → #F6F8FA, lines #333C44 → #EAECEF, field edges #38454D → #E1E3E8, muted text
#9BA6AE → #59626B, text #F4F6F8 → #070E13, selected row → #ECECFD, errors → #D2302E. Coloured
accents (purple, green, the user's theme colours) and white stay as they are.
```
