# lib/platform/src/sound.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `pub const DEFAULT_SOUND: &str = "Glass";`

```text
Native sound rules from the original main executable's FFSounds functions.
Handler 0x10001bd5c, lookup 0x10001b35c, playback 0x10001b61c,
completion 0x10001b6d4. See MECHANICS.md and evidence/ghidra/sound-*.c.
```

## ligne 23 — `pub fn request_named_turn_chime(ctx: &egui::Context, name: Option<String>) {`

```text
0x10001bd5c forwards a supplied String unchanged, including an empty one.
Carry it across the worker/UI boundary instead of always using the default.
```

## ligne 60 — `self.playing`

```text
0x10001c0f8 removes every reference to this exact sound object.
```
