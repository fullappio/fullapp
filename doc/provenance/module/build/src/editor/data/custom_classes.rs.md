# module/build/src/editor/data/custom_classes.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::model::{Action, ActionCall, Project};`

```text
Custom classes read from the project's Dart code, and the "Custom Class Actions"
(CustomInterfaceMethodCallActionClass, hierarchyItemsInternal 0x244c680): Call Method, Set Field,
Call Static Method and Set Static Field. Code from createCustomInterfaceMethodCallCode 0x1143bb8,
the argument closure 0x1144c18 and getCustomInterfaceImportPath 0x25ad58; errors from
getCustomInterfaceMethodCallErrors 0x11b802c; editor from
CustomInterfaceMethodCallPropertyWidgetState.build 0x204f5d8.
```

## ligne 49 — `pub import: String,`

```text
`import '/custom_code/<path>';` (getCustomInterfaceImportPath 0x25ad58).
```

## ligne 362 — `pub fn returns_value(c: &ActionCall, sources: &[SourceFile]) -> bool {`

```text
Whether the call returns a value (outputParameter 0x121a080: methods that don't return void).
```

## ligne 367 — `pub fn dart_lines(c: &ActionCall, project: &Project) -> Vec<String> {`

```text
createCustomInterfaceMethodCallCode 0x1143bb8: `[await ]<source>.<method>(<a>, <name>: <b>,);`
(each argument `value,` or `name: value,`, joined with spaces) or `<source>.<field> = <value>;`.
```

## ligne 402 — `pub fn problems(c: &ActionCall, project: &Project) -> Vec<String> {`

```text
getCustomInterfaceMethodCallErrors 0x11b802c, in the original's order and words.
```

## ligne 434 — `pub fn summary(c: &ActionCall, project: &Project) -> String {`

```text
actionSummary 0x23c56a0: `<Class>.<member>`, or "Unknown method".
```

## ligne 442 — `pub fn imports(project: &Project, lists: &[&[Action]]) -> Vec<String> {`

```text
The class files a list of actions needs (requiredImports 0x112d8ec).
```

## ligne 460 — `pub fn editor_ui(ui: &mut Ui, c: &mut ActionCall, sources: &[SourceFile], vars: &[String]) {`

```text
The action's settings (CustomInterfaceMethodCallPropertyWidgetState.build 0x204f5d8): Call
Type, Source, Method Name or Field Name, then Set Arguments or Set Value.
```

## ligne 503 — `let options: Vec<&Member> = chosen`

```text
_getCustomInterfaceMethodOptions 0x205061c / _getCustomInterfaceFieldOptions 0x2050448 /
_getCustomInterfaceSetterOptions 0x2050278.
```

## ligne 572 — `let mut load = call("class_call_static_method", "load", &[("arg:key", "k"), ("arg:retries", "3"), ("arg:fresh"…`

```text
createCustomInterfaceMethodCallCode 0x1143bb8 and its argument closure 0x1144c18.
```

## ligne 583 — `assert_eq!(problems(&call("class_call_static_method", "load", &[("arg:key", "k")]), &project), vec!["Custom cl…`

```text
getCustomInterfaceMethodCallErrors 0x11b802c.
```

## ligne 593 — `assert_eq!(summary(&load, &project), "Counter.load");`

```text
actionSummary 0x23c56a0 and requiredImports 0x112d8ec.
```
