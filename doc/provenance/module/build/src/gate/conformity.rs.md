# module/build/src/gate/conformity.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::model::{Kind, Node, Project};`

```text
The conformity inventory of the local marketplace: every widget type, widget property, trigger, action and value
source the templates' archives hold, how many templates and occurrences use it, and for each whether FullApp
(a) reads it at the import, (b) draws it on the canvas and in the preview, (c) shows it in the properties panel
(or the Actions panel), and (d) exports it in the Flutter code.

The states are measured, not declared: one occurrence of each property (each trigger, action and source) is
changed in its archive — its value perturbed (a number moved, a flag flipped, a colour or a text changed), else
the value removed — and the template imported again as « Clone for Free » does. The property is read when the
project differs; drawn when the canvas (the preview) of its page draws differently; shown when the panel of its
widget does; exported when the code of its page or component does. Each comparison is first made between two
imports of the unchanged archive: what differs between them (an animation, a time) can't be told and says so.

A property is measured where its value isn't the one most templates give it (often FlutterFlow's default, which
changes nothing), changed to another value the templates give it, then perturbed, then removed; one that isn't read
there is measured again in up to two other templates. A source is measured in up to three of the places it is used
(a padding, a text, an action's value). The canvas and the preview are compared with the pictures they draw (the
texts and layers FullApp rasterizes into textures), not only their shapes.

`fullapp --conformity <marketplace-local | folder of zips> [--only <id>,…] [--jobs <n>] [--json <report.json>]
 [--markdown <file.md>] [--no-ui] [--limit <n>]`

`--no-ui` leaves out (b) and (c) (no frames drawn); `--limit <n>` measures the first n properties only.
```

## ligne 41 — `Na,`

```text
Not measured (the property isn't read, a component's widget has no preview, `--no-ui`).
```

## ligne 64 — `pub note: String,`

```text
How it was measured, or why not (the mutation, the template).
```

## ligne 72 — `size: usize,`

```text
Files in the template (the smallest template is measured).
```

## ligne 489 — `const NOT_IN_FLUTTERFLOW_CODE: &[(&str, &str)] = &[`

```text
Rows whose measured change can't show in FlutterFlow's code either, where the inventory measures them, and why
(each checked in its template: the setting is read under a switch that is off there, or isn't one FlutterFlow
writes).
```

## ligne 520 — `fn inapplicable(p: &Project, id: Option<u64>, row: &str) -> Option<&'static str> {`

```text
Why a measured change can't show in FlutterFlow's code either, for the widget `id`: an Expanded / Flexible
(`expanded.expandedType`) under a parent that isn't a Row, a Column or a Flex, where FlutterFlow doesn't offer it
and its code doesn't write it.
```

## ligne 763 — `if states[4] == State::No {`

```text
What FlutterFlow's code doesn't show either: not measured (a metadata of its editor, an Expanded it can't write,
the one value every template gives it removed: FlutterFlow's default, the same code).
```

## ligne 895 — `let mut pending: Vec<&Job> = jobs.iter().collect();`

```text
3. Measured, by template (its imports made once); what isn't read at its first site, at the next one.
```

## ligne 911 — `if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| measure(t, js, ui, &results))).is_err() {`

```text
A template that panics is that template's rows left unmeasured, not the inventory's end.
```

## ligne 921 — `if attempt == 0 || (a == State::Yes && (r.read != State::Yes || (r.export == State::No && d == State::Yes))) {`

```text
Another site's measure counts once it reads the change where the first didn't, or exports it where the
first didn't (a setting measured under a switch that is off there: a hover colour without the hover
style); the first one's stays otherwise.
```
