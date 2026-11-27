# module/build/src/render/status_rules.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `pub enum SyncStatus {`

```text
Status bar rules decompiled from FlutterFlow 7.2.41 (App.framework,
SHA-256 f83aba2e…e0). Addresses and evidence: MECHANICS.md, first section,
and evidence/editor-chrome-deep20261112.
```

## ligne 16 — `pub fn label(self) -> &'static str {`

```text
`SyncIndicator::build` 0x272e6c4: label by index (PP+0xf5f48..0xf5f60).
```

## ligne 26 — `pub fn tooltip(self) -> &'static str {`

```text
Same function: tooltip by index (PP+0xf5f68..0xf5f80).
```

## ligne 36 — `pub fn icon(self) -> Option<char> {`

```text
Icon: pending draws a progress indicator (None); timedOut uses Lucide300
0xe633 (cloud-alert); synced and sent use Lucide300 0xe66e (cloud-check).
```

## ligne 61 — `pub enum AnalysisIcon {`

```text
How the status widget draws its leading icon (`toStatusWidget` 0x1cd3d20).
```

## ligne 64 — `Ready,`

```text
Lucide300 0xe06c check in the theme's success colour (Ready).
```

## ligne 68 — `Failed,`

```text
Lucide300 0xe077 circle-alert in the error colour (failures).
```

## ligne 70 — `Unsupported,`

```text
Lucide300 0xe077 in Color(0xFFFB8C00) (not supported).
```

## ligne 75 — `pub fn label(self) -> String {`

```text
`_analyzerLabel` 0x270b320: label by index (PP+0xdd968..0xdd9a8); the
three running states end with "…" (PP+0x7d928).
```

## ligne 105 — `pub const ANALYZER_NOT_INITIALIZED: &str = "Analyzer not initialized";`

```text
Text shown when the analyzer has not been initialised (`_analyzerLabel`, PP+0xdd9b0).
```

## ligne 107 — `pub const REFRESH_ANALYZER: &str = "Refresh analyzer";`

```text
Refresh button tooltips in `ProjectBottomBar::build` 0x2708a44 (PP+0xdd958 / 0xdd950).
```

## ligne 110 — `pub const WARNING_COLOR: [u8; 3] = [0xFB, 0x8C, 0x00];`

```text
Warning colour in the modern chrome (`ProjectErrorsButton::build` 0x270be84, PP+0x1fdb0).
```

## ligne 113 — `pub fn issue_label(count: usize, singular: &str, plural: &str) -> String {`

```text
Issue labels: a count of exactly one uses the singular (Smi compare with 2
in 0x270be84 and `_ProjectWarningsButtonState::build` 0x1d061f8); a zero
count shows the bare label, as the tour frames show.
```
