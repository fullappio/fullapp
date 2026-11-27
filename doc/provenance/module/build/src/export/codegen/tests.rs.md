# module/build/src/export/codegen/tests.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 86 — `let mut button = Node::new(Kind::Container);`

```text
allowFocusBorderConfig 0x13f6d94, wrapWithFocusIndicator 0x1fb460, generateFocusBorderProps
0x1fb7e4, _misconfiguredFocusBorderErrors 0x13f5db4.
```

## ligne 112 — `let mut focused_button = Node::new(Kind::Button);`

```text
ButtonCodeGen 0x41f93c: a button with a focus border sits in a FullFocusIndicator without callbacks.
```

## ligne 122 — `let mut ordered = button.clone();`

```text
wrapInFocusTraversalWidget 0x1faad4 and wrapInDisabledState 0x18b50c.
```

## ligne 136 — `let mut rich = Node::new(Kind::RichText);`

```text
textSpanCodeBuild 0x46e2b4: a tappable span with a focus border becomes a WidgetSpan.
```

## ligne 553 — `fn generation_timing() {`

```text
The time of a whole generation of the 11 projects of T5, without the cache (crate::export::gen_cache), and the share of
`standard::finish` (PLAN_CODE_PROPRE.md, phase 6c): `cargo test generation_timing -- --ignored --nocapture`.
```

## ligne 568 — `let before = crate::export::gen_cache::without(|| unfinished_files(project));`

```text
`finish` alone, on the files as they were before it: the step is measured on a copy of what it read.
```
