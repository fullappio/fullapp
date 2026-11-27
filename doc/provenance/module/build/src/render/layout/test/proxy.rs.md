# module/build/src/render/layout/test/proxy.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 66 — `assert_eq!(t.size(ar), Size::new(800.0, 600.0));`

```text
Deterministic fallback (conception § 3.8): the smallest size on the infinite axes (the OverflowBox keeps
the view's minimums, 800×600).
```

## ligne 125 — `let limited = t.node(child).parent.unwrap();`

```text
From the expected dump: the LimitedBox is centered in the 800×600 parent.
```
