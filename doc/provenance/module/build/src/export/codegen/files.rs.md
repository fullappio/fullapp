# module/build/src/export/codegen/files.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 6 — `pub(super) fn app_events_file(project: &Project) -> CodeFile {`

```text
Every file of the exported project, in the order the code viewer lists them.
lib/app_events/app_events.dart: one class per app event and the event service, with
the names the original generates (generateAppEventsTemplate 0xf9dfbc, _generateAppEventClass
0xf9e1ec, generateAppEventsHandlerTemplate 0xf9d01c). The service itself is the rebuild's own
code: the original imports it from its ff_commons package.
```

## ligne 29 — `if !event.description.is_empty() { t.push_str(&format!("\n/// {}", event.description.replace(['\n', '\r'], " "…`

```text
_generateAppEventClass 0xf9e1ec: optional description, typed data field
(nullable "T?" or "required this.data"), then the fixed super parameters.
```

## ligne 38 — `if scope == "GLOBAL" {`

```text
_generateSingleEventHandler 0xf9d654: case, optional description comment, the
block call with `data: event.data` when the event has data, then return.
```

## ligne 146 — `b.push_str(&format!("\nFuture {n}(BuildContext context, {{dynamic data}}) async {{\n  // TODO: the actions of …`

```text
Event handlers pass the event's data (addLocalAppEventHandlerCode 0x1134ec0,
_generateSingleEventHandler 0xf9d654: `data: event.data`).
```

## ligne 197 — `v.push(CodeFile { path: "analysis_options.yaml".into(), text: "include: package:flutter_lints/flutter.yaml\n".…`

```text
The official rules, as `flutter create` writes them (PLAN_CODE_PROPRE.md, phase 1); flutter_lints is in the
dev_dependencies. The original wrote `unused_import: ignore` instead (0x3d57ce0): the unused imports are now
reported, the list of what phase 4 cleans.
```
