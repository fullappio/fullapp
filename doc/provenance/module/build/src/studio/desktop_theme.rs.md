# module/build/src/studio/desktop_theme.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `pub const PREFERENCE_KEY: &str = "flutter.__theme_mode__";`

```text
Desktop appearance from main-program functions 0x1000047e8, 0x100005ab0
and 0x10000cdc8. Eframe storage and embedded PNG lookup are adapters.
```

## ligne 53 — `let name = unsafe { if light { NSAppearanceNameAqua } else { NSAppearanceNameDarkAqua } };`

```text
0x100005ab0 selects the named native appearance, then updates the Dock.
```
