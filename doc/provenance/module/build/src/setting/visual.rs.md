# module/build/src/setting/visual.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 8 — `pub const DEFAULT_MIN_SPLASH_DURATION: &str = "1000";`

```text
Original createNonAuthSplashWidgetConfigCode, 0x2496a8. The unboxed
default 0x3e8 is boxed at 0x249924 before interpolation, giving 1000 ms.
```

## ligne 444 — `pub(crate) fn tour_name_error(name: &str) -> Option<&'static str> {`

```text
Original Dart UI validator 0x1ebc18c. Its final regular expression is
applied after removing ASCII spaces, while the first-letter check uses
the original name. Dart String.length counts UTF-16 code units.
```

## ligne 463 — `pub(crate) fn tour_errors(p: &Project, tour: &Tour) -> Vec<String> {`

```text
Original project/step validation at 0x451254 and 0x451ba8. The page's
root node is this renderer's representation of the whole-page target.
```
