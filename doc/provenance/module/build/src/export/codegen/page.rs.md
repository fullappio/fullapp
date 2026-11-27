# module/build/src/export/codegen/page.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 203 — `let mut used: Vec<Action> = page.on_load.iter().chain(&page.on_dispose).cloned().chain(block_actions(project, …`

```text
requiredImports 0x112d8ec: the files declaring the custom classes the actions use.
```

## ligne 377 — `let wrapped = page.safe_area_edges.is_some() || page.safe_area;`

```text
Original ScaffoldCodeGen.generateBodyCode 0x46facc: an independent mask
takes precedence over the uniform flag, including an all-false mask.
Without a safe area the body is the page's root itself (a Container around it was `avoid_unnecessary_containers`).
```
