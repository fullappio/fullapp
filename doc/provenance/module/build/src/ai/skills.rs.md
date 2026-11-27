# module/build/src/ai/skills.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::{studio::*, core::model::Project};`

```text
Project skills. Original 7.2.41 function reads and rules:
evidence/skills-pseudocode-deep20261112 and skills-trim-deep20261112.
Storage and workspace sync are local adapters.
```

## ligne 14 — `fn dart_whitespace(c: char) -> bool {`

```text
Exact characters in original StringBase scan functions 0x8a08 / 0x88ac,
called by String.trim 0x87d8. Includes NEXT LINE and BOM.
```

## ligne 24 — `fn agent_description(value: &str) -> String {`

```text
parseWorkspaceSkill 0x2a0064: replace RegExp(r'\s+') with a space, then trim.
The regex uses ECMAScript whitespace, which excludes NEXT LINE.
```

## ligne 60 — `pub fn changed(&self) -> bool { self.skill != self.original.clone().unwrap_or_default() }`

```text
Original changed 0x1a6f6e8 compares controller text with its raw initial
snapshot. Save trims separately (0x1a6fa58), so whitespace is still an edit.
```

## ligne 63 — `pub fn untouched_template(&self) -> bool {`

```text
Original untouchedTemplate 0x1a6f8ec applies only when existing == null.
```

## ligne 80 — `pub fn valid_name(name: &str) -> bool {`

```text
Original isValidSkillName 0x1a6f9a8 checks length <= 64, then hyphen-separated
lowercase alphanumeric runs. The same restriction protects workspace paths.
```

## ligne 165 — `ui.label(RichText::new("\u{e05f}").font(egui::FontId::new(24.0, egui::FontFamily::Name("lucide-light".into()))…`

```text
Original _EmptyState._buildModern 0x265c1fc,
PP+0x116478: Lucide300 codepoint 0xe05f.
```
