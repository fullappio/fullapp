# module/build/src/editor/code/custom.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 32 — `let name = if matches!(name, "ImagePath" | "VideoPath" | "AudioPath") { "String" } else { name };`

```text
The media path types are strings (orig/08-custom-items type lists).
```

## ligne 233 — `pub const FUNCTION_IMPORTS: &str = "import 'dart:convert';\nimport 'dart:math' as math;\n\nimport 'package:flu…`

```text
The original's import block over a new custom function (orig/08-custom-items/03), said with tokens
(crate::export::codegen::Names::apply).
```

## ligne 239 — `pub fn original_template(names: &crate::export::codegen::Names, category: &str) -> String {`

```text
The comment-only start of a new custom action or widget (orig/08-custom-items/27, 46).
```

## ligne 248 — `pub fn boilerplate(names: &crate::export::codegen::Names, file: &SourceFile) -> String {`

```text
The code "View Boilerplate Code" offers for an action or widget: the template's header and the
signature its settings describe (orig/08-custom-items/33).
```

## ligne 284 — `pub fn managed_function(names: &crate::export::codegen::Names, file: &mut SourceFile) {`

```text
Rewrites a function's signature from its settings, keeping its imports and the code between the
"MODIFY CODE ONLY" lines (the original manages the signature, orig/08-custom-items/03).
```

## ligne 296 — `let params: Vec<String> = file.parameters.iter().filter(|p| !p.name.is_empty()).map(|p| format!("{} {}", ty(&p…`

```text
An argument joins the signature once it has a name (orig/08-custom-items/14).
```

## ligne 385 — `if p.name.is_empty() {`

```text
Original custom-code validation messages at 0x427f380 and 0x41e7d30.
```

## ligne 1401 — `app.prop_query = "width".into();`

```text
Padding, Alignment and Value Key come first now (live captures): search the section.
```
