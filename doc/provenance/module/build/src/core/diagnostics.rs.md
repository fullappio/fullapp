# module/build/src/core/diagnostics.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 166 — `fn generation_failures(p: &Project) -> Vec<Diagnostic> {`

```text
The actions FlutterFlow can't generate (7.2.41, seen: shots/chasse-bugs/ff/C3-7, C6-8): with one, « Download
Code » fails ("Error generating code for the project… Failing widget: HomePage --> … Button") and Test Mode
refuses to run. A Conditional whose check is unset, a Navigate To a page that doesn't exist. They were warnings
here: the export went on with a constant for the check, a comment for the navigation.
```

## ligne 207 — `let dart = crate::export::codegen::camel(name);`

```text
FlutterFlow's messages (variableNameValidator, 7.2.41: shots/chasse-bugs/ff/C8), for the names the generated
code can't use; FlutterFlow refuses these as they are typed, they come here from a file or an import.
```

## ligne 667 — `pub const SOURCES: &[(&str, Option<&str>)] = &[`

```text
The sources the original's Issues panel names (FlutterFlow Studio 7.2.44: evidence/settings-parite-20261121, the
panels of every settings page) and the settings page that makes each. A settings check writes its message
"<source>: <message>" or "<source> — <message>" with one of these sources; the panel shows the source in bold
and opens its page on a click.
```

## ligne 778 — `use crate::core::model::project_name_error as e;`

```text
FlutterFlow's messages for the project's name, from which the pubspec's comes (7.2.41: shots/chasse-bugs/ff/C9).
```
