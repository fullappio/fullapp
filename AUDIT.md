# Contrôle des sélecteurs et fichiers · 12 novembre 2026

Les pictogrammes visibles sont rapprochés de la capture avec les ressources
originales, le sélecteur reçoit les commandes clavier et les réglages de fichier
peuvent être masqués sans perte du brouillon. 255 tests et 14 parcours navigateur
passent ; les 432 commandes acceptées incluent 127 assertions. Les 120 références
comparatives, 376 états de revue, captures et limites sont dans le
[dossier de vérification](evidence/parity-completion20261112/README.md).
La parité intégrale à 100 % reste non démontrée.

---

# Intégration des composants et contrôle des captures · 12 novembre 2026

Les paramètres des composants alimentent désormais le canvas et les instances
imbriquées sans modifier les valeurs héritées lors d’une simple consultation.
L’export préserve les jetons en liste et importe les composants référencés.
La typographie du sélecteur a été rapprochée de la capture fournie.

Validation : 253 tests Rust et 2 tests Flutter passent ; build et rebuild_check
réussissent. La passe navigateur synchronisée couvre 354 commandes, 109 assertions,
17 destinations, 33 rubriques et neuf fichiers. Le rapport conserve 120 comparaisons,
dont 67 avec rendu récent et 53 avec rendu antérieur clairement identifié.
Les écarts et fonctions non vérifiées restent ouverts : aucune parité intégrale
à 100 % n’est affirmée. Voir [le rapport et les preuves](evidence/parity-final20261112/README.md).

---

## Volume DMG monté — 11 novembre 2026

La lecture directe du volume monté est maintenant terminée : il contient
FlutterFlow 7.2.25, différent de l’installation 7.2.41 utilisée par les passes
précédentes. [DMG_REVIEW.md](DMG_REVIEW.md) documente les inventaires complets,
empreintes, architectures, ressources et limites ; le rapport consultable et
le script reproductible sont dans `evidence/mounted-dmg/`. Les anciens échecs
de montage ci-dessous sont historiques. Les adresses 7.2.41 ne sont pas
attribuées au bundle 7.2.25.

## Object inspector Deep follow-up — 2026-11-11

Opened the installed main and Dart programs, completed 21 separately awaited
Craft pseudocode reads and twenty independent Ghidra 12.2 decompilations.
MECHANICS.md records current hashes, addresses, exact reference chains,
recovered values/formulas and the approximate Craft bridge boundary.

Applied saved-effect defaults (distinct from selector demos), units, seven
curves and their native evaluation, page-size fallback and Firestore
loaded-document listening/disposal. Old Tint/Flip units retain compatibility.
204 Rust tests pass (one pre-existing ignored); 724 headless Flutter checks
pass, including actual rerun/replay callbacks and listener cancellation.
Sixty native CPU render states were generated, with selected images viewed.

Browser validation did not succeed: Craft launch requires unavailable approval,
Chrome aborts in the restricted process environment, CUA browser host is
unavailable, and native Vivaldi access was explicitly refused. This limitation
is preserved in evidence/object-inspector-deep/browser/validation.json. No
browser screenshot or interaction is claimed for this pass. Authenticated
cloud requests and complete original parity remain unverified.

## Object inspector completion — 11 November 2026

Contextual selection tabs now expose Properties, Actions, Backend Query, Generate Dynamic Children on verified list-capable widgets, Animations on widgets, Local State on pages/component definitions, and Documentation / Semantic Labels. The generated-code viewer stays available from the header. State fields, component inputs/instance arguments, typed property inputs, testing keys and additional named Flutter arguments persist with serde defaults for older projects. Copy/paste, remove and move-to-parent query controls preserve the saved query; duplicate subtrees remap generated-item and query references.

The six query configurations cover Firestore collections/documents, API calls, Supabase, SQLite and Algolia, including project-derived sources, filters, ordering, result shape, pagination, loading/empty widgets and cache controls. Dart uses real SDK/HTTP requests and exposes errors instead of fabricated query rows. SQLite exports its uploaded database and uses bound arguments on Android/iOS/macOS; Web reports unsupported SQLite explicitly. Native canvas previews use existing/default list values and cap visual expansion at 1,000 children. Authenticated Firestore/Supabase/Algolia operations and all real-time/pagination combinations have not been exercised against service accounts; Supabase real-time currently expects an id primary key. Full original parity is not established.

Animations expose the two trigger groups, six documented curves, loop/reverse/hide/shared-timing controls, typed variable inputs and effect-specific settings for all eleven pre-existing effects. Flutter export uses flutter_animate 4.5.2 and explicit two-axis perspective transforms. Native preview honors timing, curves, fades, moves and shakes; other native effect representations remain approximations. Form action triggers follow the selected widget and preserve existing saved callbacks.

Validation: cargo build succeeds with 0 errors and 18 existing warnings; 201 Rust tests pass and the existing clipboard-service test remains ignored. New tests cover actual egui tab/button clicks, query copy/paste/removal, local field creation, persistence/backward compatibility, real list expansion/limits, duplicate reference remapping and Dart export. A complete six-query/eleven-effect export passes Dart analysis with 0 errors (fixture/legacy warnings remain). The live exported Flutter Web fixture builds and Chrome 157 displays three App State children, exactly two API response children from a real local HTTP request, a semantic title and a supplied component input at 1280 and 402 px, without startup script errors or failed requests.

There are 46 native render states at 1100/1600 in shots/object-inspector-final. Twelve close-up comparisons with official screenshots were loaded and reviewed through Chrome; captures are in shots/object-inspector-comparison-browser. The live Flutter captures are in shots/object-inspector-runtime-browser. Reference provenance and screenshots are in evidence/object-inspector-reference. The installed SDK and Pub cache were read-only; initial wrapper/lock/hash writes failed, so isolated writable copies in /private/tmp were used. The first Dart animation switch-expression type error was fixed with typed switch returns. Final rebuild_check passes compilation, native startup/drawing at 1846×1346, and all 404 scalar mechanics. It reports the pre-existing full-visual-parity and exact-theme/device-default questions as unresolved.

## Random / Sample Deep follow-up · 2026-11-11

Opened the original main and App programs; 15 separately awaited Craft pseudocode
reads and 14 independent Ghidra completions. Corrected source groups, type defaults,
date range, image seed, RGB bounds and complete 2000/1000 name tables in native
preview and Flutter export. Addresses, engine limits and adapters are in the first
section of MECHANICS.md; evidence/variable-sources-deep/validation.json records the
passing build, 195 Rust tests (1 existing ignored), zero-error generated Dart
analysis, 20000 direct helper iterations, 22 native render states reviewed in
Chrome, and passing rebuild_check (394 mechanics). Browser scope is static native
render review. Exact whole-product parity and live services remain unverified.

## Set from Variable sources · 2026-11-11

Added the 16 source groups from `attachments/picture-2.png` with project-backed choices and typed argument editors, keeping contextual state/environment values and Combine Text. New parameters persist and export; native/runtime behavior and explicit original-parity limits are documented in `evidence/variable-sources/README.md`.

Final verification: 192 Rust tests pass, one existing ignored; cargo build passes with 18 existing warnings; rebuild_check passes compilation, native 1912×1346 startup drawing and 368 mechanics entries. The final Dart services fixture analyzes with zero errors (six warnings/five information notices). Twenty fresh native render states at 1100/1600 and the supplied comparison opened in Chrome 157 without page errors or failed requests; final screenshots were inspected. Browser coverage is static native rendering, not an interactive web port of the editor; real input is tested in Rust. Full FlutterFlow parity and live service accounts remain unverified. `evidence/variable-sources/validation.json` contains the final results and browser evidence ids.

## Second contrôle de parité — 9 novembre 2026

117 références revues ; styles nommés et éditeur visuel, jetons de rayon/ombre, paramètres partagés de Test Pilot et versions locales restaurables ajoutés. 73 tests actifs passent ; build et rebuild_check réussissent. La galerie se charge dans Craft sans erreur ; capture et interactions navigateur refusées par la politique d’approbation. Les services distants et la parité complète restent incomplets. Détails, inventaire et preuves : `PARITY_REVIEW.md`, `evidence/parity-reference-inventory.csv`, `shots/parity-review/comparison.html`.

# Screen review — 2026-11-08

## Craft browser preview correction — 9 November 2026

Used only Craft Anything for browser validation, without Vivaldi or CUA.
`web_site_open` exposed truncated JavaScript/CanvasKit responses with
`ERR_CONTENT_LENGTH_MISMATCH`. A new 8 MiB socket regression reproduced
the failure (327,092 bytes received). Accepted sockets inherited the macOS
listener's nonblocking flag; connection workers now explicitly use blocking
I/O so `write_all` finishes the response. The listener remains nonblocking.

All 63 active Rust tests pass; one existing pasteboard-service test is ignored.
Rust build passes with 0 errors and 17 existing warnings. A fresh Flutter web
release build passes using the writable cached SDK. The installed SDK's
cache is read-only in this sandbox and was not changed.

Opened the freshly built preview through `web_site_open` at 1280×900:
title `Custom Code Demo`, route `#HomePage`, ready `complete`, no script
errors or failed requests. A complete 5,686,880-byte CanvasKit download
also succeeds. Closed the browser with `web_site_close`.
Craft's screenshot, site-capture and passive-inspection tools still return
`MCP tool call requires approval, but approval policy is never`; visual
appearance and interactions remain unverified. Full results and evidence
IDs: `evidence/craft-browser-preview-validation.json`.

## Main-program decompilation: detached assistant — 9 November 2026

Opened the original main executable in Deep mode and traced native strings,
references and the two functions implementing saved assistant-window geometry:
`0x100008b3c` and `0x100009960`. Awaited both Craft pseudocode requests until
their 300-second client timeouts, then recovered and read the completed
590/64-line fallback records. A separate direct Ghidra pass completed both
functions successfully; named ARM64 instructions corroborate their behavior.
Full records, engine limitations, addresses and adaptations are in MECHANICS.md
and `evidence/agent-window-trace.json`.

The existing detached assistant now saves its outer frame on move/resize,
restores it when it intersects any screen's visible area, and preserves its
normal geometry during fullscreen. The reconstruction uses its own eframe
storage and coordinate/decoration adapters. Existing default/minimum window
sizes remain estimates; no complete Dart-editor equivalence is claimed.

Offline tests: 62 passed, 1 existing system pasteboard test ignored. Three
focused geometry tests pass, covering parsing, multiple/off-screen monitors,
reopening, scale/decoration conversion and fullscreen/minimized preservation.
Offline build: 0 errors, 17 existing warnings. `rebuild_check` passes build,
native startup/drawing at 1414×1012 and 206 mechanics entries (164 sourced,
42 estimated). Its main-editor screenshot was inspected. It does not test
the detached window interactively. CUA browser inventory returned
`The browser access host is unavailable`; browser and live multi-monitor
interaction remain unverified. See `evidence/agent-window-validation.json`.

## Vivaldi test resumption — 9 November 2026

The loopback restriction observed in the previous preview pass no longer
reproduces: the explicitly rerun HTTP integration test passes. Re-enabled
it in the normal test suite and extended its actual socket requests to
cover JavaScript, CanvasKit WASM and encoded font URLs with the correct
content types, no-cache responses, HEAD without a body, and rejected POST
requests. Its existing traversal, host and shutdown checks also pass.

`rtk cargo test --offline`: 59 passed, 1 ignored (the existing native
pasteboard test). `rtk cargo build --offline`: 0 errors, 17 existing warnings.

Browser validation was attempted again with the requested Vivaldi.
CUA lists `com.vivaldi.Vivaldi` as running but `getApp` returns
`Computer Use was not approved to use Vivaldi`. Its browser inventory
also reports `The browser access host is unavailable`. Craft Anything's
`web_browser_connect` returns `MCP tool call requires approval, but approval
policy is never`. No browser interactions or Vivaldi rendering have been
validated in this pass. Passing HTTP tests do not establish browser or
native WebKit behavior.

Final `rebuild_check` passes compilation, native startup/drawing at
1414×1012, and the 202-entry mechanics inventory. Inspected its
`checks/round-0/screenshot.png`: it shows the main builder startup, not
a Vivaldi or WebKit interaction. Current results are saved separately in
`evidence/vivaldi-resumption-validation.json`; previous validation records
remain historical.

## Real image workflow — 9 November 2026

Completed the previously placeholder-only media path: project-owned imports,
searchable thumbnail cards, use/replace actions, image properties, three fit
modes, rounded/circular clipping, asynchronous HTTP(S) image loading with
retry, and local-image checks. The same assets are exported for pages and
components, listed in pubspec, and synchronized by Local Run. Exported GIF
and WebP files retain their bytes; their editor preview is the first frame.
BMP and vector SVG are rasterized for Flutter. The cached SVG engine was
built without text/font or embedded-raster features; this is not full SVG
document support. These media behaviors are reconstruction choices, not
newly recovered original mechanics.

44 tests pass, with one existing private-pasteboard test ignored. New checks
cover portable imports, duplicate filenames, saved-project compatibility,
page/component exports, missing-file preflight, binary edit protection,
JPEG/WebP/BMP/GIF/SVG decoding, real rendered pixels, clipping, and an actual
egui button click that inserts a library image. The visual check caught and
fixed horizontal card content overlapping in a grid.

Reviewed the corrected library at 1100×700 and Contain image properties at
1600×1000. Twelve generated screens cover the empty/populated library,
Cover/Contain/Fill, circular images and Preview at both sizes, in
`shots/media-library/` and `shots/media-review/`. These are CPU renders of
the real egui layout, not browser or OS-window interaction.

An exported image project was analyzed using the cached Dart SDK: no errors
or warnings, four existing informational notices. Browser validation was
attempted: CUA reports no browser access host; Craft's browser and direct
native capture calls return `MCP tool call requires approval, but approval
policy is never`. Remote image fetching and native file-dialog interactions
remain unverified in this sandbox. Full cloud-service/editor parity is
still incomplete.

Final `rebuild_check` passes compilation, native startup/drawing at 1368×882,
and the mechanics inventory (183 entries: 146 sourced, 37 estimated). Its
startup screenshot was inspected. The direct native capture refusal above
is distinct from this successful startup capture inside `rebuild_check`.

## Coverage
47 initial states at two window sizes (1100×700 and 1600×1000): all 14 rail sections, all 25 settings sections, dashboard, enums, environment values, assistant panel, and four sample-project previews. Output: shots/audit/index.html and manifest.json.

The images use the actual egui layout, tessellation, clipping and font atlas, rendered with a CPU review renderer. They are not native-window captures. They do not test all scroll positions, dialogs, interactive actions or external integrations. Dashboard and media are captured in their empty state.

## Corrections
- Tree header no longer competes with its four controls.
- Screenshot sessions start with fresh panel/collapse state.
- Workspace and settings editors no longer widen past the available card.
- Device picker and rotation wrap below zoom controls on a narrow canvas.
- Canvas side controls stay inside the viewport.
- Assistant floats on smaller windows instead of consuming all remaining canvas space.

## Unresolved
Original-app UI access was denied by CUA; its per-page screenshots could not be acquired. Browser host was unavailable. Original comparison, live browser verification and complete end-to-end feature parity remain unverified. Existing estimated theme/device constants remain identified in mechanics.json. Cloud-dependent features still require separate implementation/validation; this pass does not establish a complete clone.

## Reference URL recheck — 2026-11-08
The requested `http://127.0.0.1:8765/index.html` could not be reached from this session (connection failed). The saved `shots/index.html` contains six reconstruction screenshots, not the 125 original screenshots described in the request. No interface changes were made from this unavailable reference.

Browser validation was attempted: Craft Anything's `web_site_open` required approval unavailable under the current policy, and CUA reported no browser host and refused access to Vivaldi. Starting a loopback gallery server was also refused by the sandbox. The folder containing the original gallery has been requested.

The existing app builds successfully with 0 errors and 17 warnings. `rebuild_check` passed compilation, native startup screenshot (1735×955), and mechanics inventory (165 values). Its screenshot was inspected; these checks do not establish a comparison with the missing original gallery or a successful browser test.

## Ghidra title-bar pass — 2026-11-08
Added a macOS "Unified title bar" checkbox to the project-name menu, with
reversible native appearance changes established by direct Ghidra
decompilation of `0x100006e38`. Preserved evidence is described in
`evidence/ghidra/README.md`. Offline compilation succeeds (17 existing
warnings), 29 existing tests pass, and rebuild_check passes compilation,
startup capture (1735×955), and 166 mechanics values. The startup image was
inspected. Live toggle interaction remains unverified: the local unified-bar
screenshot attempt produced service-connection errors and no image; browser
inventory again reported an unavailable host. This does not establish parity
with the missing original gallery.

## Repeat
cargo build
cargo test
./target/debug/flowcraft-studio --audit shots/audit
./target/debug/flowcraft-studio --screenshot shots/native.png

## Supplied visual report — 2026-11-09

Opened `/Users/appmonster/Workspace/capt/vocostar_rapport_complet/index.html` and its data locally. Reviewed all 117 reference images in contact sheets and inspected the principal editor, theme and settings captures at full size.

Changes include the Theme side panel with the canvas and inspector retained, grouped theme controls and search, App State and Constants tables, tabbed settings, eight additional settings sections, Firestore collection schemas and custom Dart/Cloud Function source editors. Sources and constants have backward-compatible saved-project defaults and are exported. Project AI Skills are supplied as context to coding-agent turns. These are local configuration and editing implementations. Remote activation, collaboration services and cloud deployment remain incomplete.

The first expanded audit produced 184 CPU-rendered screens at 1100×700 and 1600×1000. Image inspection caught incorrect grid row grouping, truncated field names and growing builder panels. Those defects were corrected and the final 184-screen audit was regenerated in `shots/report-review/`. These renders exercise egui layout and clipping. They are not browser interaction tests and do not demonstrate complete behavioral or pixel parity with the original.

Browser verification was attempted again. The CUA browser host is unavailable, native Vivaldi access was denied, the shell cannot bind a loopback server, and Craft Anything's `web_site_open` returned `MCP tool call requires approval, but approval policy is never`. Complete browser verification remains unavailable in this session.

Final Rust build succeeds with 0 errors and 17 pre-existing warnings. All 37 active tests pass, with the existing private-pasteboard test ignored. `rebuild_check` passes build, native startup capture (1320×785) and the mechanics inventory (175 entries). The native screenshot in `checks/round-0/screenshot.png` was inspected. Full original parity remains incomplete.

An exported fixture with scalar/list constants and edited custom actions/functions was also analyzed with the cached Dart SDK. This caught an existing empty-layout spacing export error (`[].divide` inferred the wrong type). Generated children are now explicitly typed as `<Widget>[]`, with a regression test.
The final exported fixture has 0 analyzer errors and 0 warnings, with 4 informational deprecation/import notices. The cached Dart executable was used with `--suppress-analytics` because the normal Flutter wrapper attempted to write an SDK stamp outside the writable workspace.
# Native mechanics pass — 9 November 2026

Reopened the original main executable in Deep mode and followed the color
sampler string/reference chain to 0x10000aeb0 and 0x10000b078. Awaited and
read both native_function_pseudocode results (approximate builtin fallback);
separate direct Ghidra decompilation succeeded. Named ARM64 instructions
corroborate sRGB conversion, 255-byte quantization with ties-away rounding,
ARGB packing, and nil on cancellation/conversion failure. Full addresses,
evidence IDs, engine limitations and adapter differences are in MECHANICS.md.

Added native macOS Pick controls to theme, widget/page properties and color
settings. Offline build passes with the same 17 warnings; 39 tests pass and
one existing pasteboard-service test is ignored. Reviewed eight theme CPU
renders plus settings colors at both sizes. rebuild_check passes build,
native startup (1320×785) and mechanics (178 entries, 146 sourced/32 estimated);
its startup image was inspected. CUA browser inventory was attempted and
reports that the browser access host is unavailable. Live native sampling,
browser interaction, and full original/editor equivalence remain unverified.


## Widget editor correction — 2026-11-11

Two native egui regressions first failed on the exact reported selection and canvas-drag symptoms. Final coverage includes selection reveal, ancestor expansion, pointer-driven canvas reordering, canvas-to-tree and tree reordering, typed variable selection/removal, rendered values, save/load and Dart expressions. The full suite has 185 passing tests and one pre-existing ignored test. Rust build retains 18 existing warnings.

Ten fresh native renders at 1100/1600 widths were loaded in Chrome 157 with no page errors or failed requests. The supplied palette screenshot and official Set from Variable image were opened alongside selected/bound/menu states in the comparison page. Browser coverage is static native rendering; editor pointer interactions are tested in egui. Full original parity remains unverified. Captures: `shots/editor-widget-browser-final/` and `shots/editor-widget-reference-browser/`.

The exported binding fixture resolved dependencies offline and Dart analysis reported zero errors, five warnings in existing generated internationalization and five informational shared-code notices. The strict fatal-infos analyzer therefore returned exit 2; no clean-lint claim is made. The binding fixture is `shots/editor-widget-fix/binding-project.json`. Rebuild checks pass compilation, native startup drawing and the 360 existing mechanics values.
# Deep editor validation · 2026-11-11

Completed 14 separately awaited Craft function reads from the installed 7.2.41
original and 13 independent whole-program Ghidra completions. Exact addresses,
formulas, bridge limitations and adapter boundaries are in MECHANICS.md and
evidence/editor-deep. Build consumes the original 10px depth step, scroll-lock
preference behavior, filtered-tree drag prohibition, Set Variable title and
260/800 selector resize bounds; current palette grid formulas were rechecked.

Build passed (18 existing warnings). All 187 Rust tests pass, one existing ignored.
Chrome 157 loaded 14 actual native egui renders at 1100/1600 without page errors
or failed requests; saved browser gallery and full-size changed states inspected.
These are static browser render checks, with pointer behavior covered in Rust.
Final rebuild_check passed build, native 1912×1346 startup and 367 mechanics.
Complete original parity remains unverified.

