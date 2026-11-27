# module/build/src/export/gen_cache.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::export::codegen::CodeFile;`

```text
Per-file generation cache (PLAN_MIGRATION.md phase 7): the code of a page or a component is generated again only
when what it depends on changed; otherwise the text generated last time is reused. Pages and components are the
expensive files (everything else in `codegen::all_files` is regenerated every time). The result is byte-identical
to a full generation (test `cached_generation_is_byte_identical_after_random_edits`).

What a page's or component's file depends on is summed up in a fingerprint:
- the **context**: the whole project except the widget trees (`Page.root`, `Component.root`): theme, app state,
  data types, settings, custom code, every page's name, route, params, state, app bar…;
- the **outline** of every widget tree of the project: each widget whole (kind, id, name, children, actions,
  animations, inspector, bindings, `spec`…) except a few appearance props (`cosmetic`) that only the widget's own
  file reads. Generators look into other trees (an action targets a widget of another page, query cache ids,
  Font Awesome, blur hash, child slots…), so every file depends on every outline;
- the file's **own tree** whole: its outline plus its appearance props.
So changing a colour, a size, a padding or (without translations) a text regenerates one file; anything else in a
tree regenerates every page and component, as before.

The appearance props left out of the outlines are only read for the widget being written: no code that walks the
project's trees (`.pages` / `.components` / `app::find_node` / `inspector_export::nodes`: icons, `spec`,
bindings, cached images, auto size and gradients, kinds, ids, names, actions, queries, children) reads them.
Texts (`text`, `hint`, `label`) are only left out when the project isn't translated: `localization::expression`
looks a text up among every text of the project.

The fingerprints cost a pass over the project (a serde serializer that hashes instead of writing text), much less
than generating it again (`cargo test gen_cache_timing -- --ignored --nocapture`). Files to make are made in
parallel.
```

## ligne 735 — `fn gen_cache_timing() {`

```text
Time of a full generation and of a cached one after an appearance change, on the biggest projects:
`cargo test gen_cache_timing -- --ignored --nocapture`.
```
