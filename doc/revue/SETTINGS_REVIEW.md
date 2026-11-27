# Platforms, Permissions and Project Dependencies — 10 November 2026

The three pages now follow the original labels and the official reference captures saved under `evidence/project-setup-original/`. Permissions uses one table with switches and inline custom permission fields. Project Dependencies uses the four tabs shown in the newer custom-code documentation capture. The older Libraries capture has expandable groups, so that older arrangement was superseded by the newer four-tab reference.

Platforms retains the saved platform keys, adds the original broad-media and CocoaPods-only options and applies selected targets to Local Run. Export applies Android/Kotlin/iOS minimums, iPad device-family support and the Swift Package Manager flag. Native scalar patching is a local adapter. Recorded user-edited build files are retained. Permission-driven features keep their rows enabled. Custom permission drafts need a platform key and message before export. Android photo access follows the original API32/API33 warning. Package add/edit/delete and current-code detection use the existing export dependency model.

Source pages were read on 10 November 2026.

- https://docs.flutterflow.io/resources/projects/settings/project-setup/
- https://docs.flutterflow.io/concepts/custom-code/
- https://docs.flutterflow.io/resources/projects/libraries/

The native AOT target SHA-256 is `803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`. Original text evidence includes `ev_0c734acbb2a61b1ebeaa7e75db1bcbfee61548d84c7a75e90be206e0eec23a3e`, `ev_5bdf79940760d2dc536da77bf9fea9686e0c1b785dcd822c67302257d48a6564`, `ev_98f11c05a72083ac15e0ff559b6d217e38ad13d7124d86a16b6c547dc3c13c7f` and `ev_9b27a66c17a2efbe899b196749e19a799a7d33e9980da05d74f65b653e5b389a`. These are data strings, not recovered Dart function algorithms.

Orca was unavailable with `No such file or directory`. Exact native visual parity remains unverified. Platform grouping/spacing uses the existing egui design. Older saved extra permission rows remain editable. Previous advanced dependency values remain readable by the exporter. Library IDs are local references and the library dialog states that cloud content requires an authenticated resolver. Legacy Advanced Web initialization controls are not reproduced because their original algorithm was not recovered. No OS permission prompts were tested on devices.

Validation currently has a successful Rust build and 121 passing tests with one existing ignored test. Eighteen actual egui views at1100/1600px were opened in Chrome157 and captured in `shots/setup-pages-browser/`. Final review `ev_44ed8a71398af0210599e446c7ecb16021e1194e6752346ece31f4840694ced1` has zero script errors and zero failed requests. The completed capture `ev_a468c284c2d800785e6d2e5f80a9c84883dc4c8e580449ee149811b659898f12` in `shots/setup-pages-browser-complete/` was inspected after correcting label alignment. This checks rendered layouts. Egui input regressions exercise platform switches and package modal save/duplicate validation.

# App Settings review

The generated permission fixture also compiles as Flutter Web with Flutter3.47.8. It was opened at its server root in Chrome157 with zero errors or failed requests (`ev_73dea482d18b439590ca2e470794549578e1fcdcec52ddb629b94ebef34d3d64`), and its rendered screenshot was inspected. Initial attempts exposed an obsolete SDK path, a symlinked cache outside the writable area and SDK telemetry writes. Using the existing writable SDK shadow, a fresh temporary pub cache and the SDK-supported analytics suppression flag resolved these environment errors. The initial nested-path browser URL was corrected to a server rooted at the Web build directory.

`rebuild_check` passes compilation, native startup/drawing at1459×986 and the248-entry mechanics inventory. Its screenshot was inspected. There are18 existing compiler warnings and one pre-existing ignored test.

## Project Setup completion — 2026-11-10

Collaboration now has local collaborator records/roles, shared JSON export with private editor tokens and private environment values removed, importing pages/components as copies, and persistent local branches. Branch switching saves the previous branch; three-way merges preserve independent object/page edits and stop on conflicts. Autosave timestamps are excluded from merge comparisons. This works without Firebase. It does not send invitations, enforce roles on recipients' local copies, host public links, or provide simultaneous editing. Shared JSON references local assets by path.

Languages inventories page/component text, labels, hints, choices, app-bar/navigation titles and dialog/snackbar text. The translation editor filters by page, text or missing translations and imports/exports JSON. Google Cloud Translation and configurable LibreTranslate requests run asynchronously, translate missing strings only and reject changed variable placeholders. No production provider credentials were available. Flutter exports include localization/ARB files, device-language detection, default fallback, persisted selection, a working LanguageSelector and Set App Language action; editor previews use the selected preview locale. Framework controls use English where Flutter has no locale data. Environment and state placeholders remain connected.

Permissions now has 18 presets, per-platform controls, usage messages, optional Android maximum SDK, additional custom iOS/Android entries and generated configuration previews. Export/Local Run reconcile owned platform configuration blocks, including disabled/deleted permissions, while retaining unrelated configuration. iOS Podfile macros enable the matching permission_handler code; Request Permissions actions now emit actual SDK requests. Platform-level prompts themselves were not tested on devices.

Project Dependencies detects packages from widget/action usage, enabled integrations, custom Dart imports and a user-selected current Flutter lib/pubspec directory. The list shows constraints and source files. Custom constraints, dev dependencies, overrides, local package paths and class-export imports are available; generated pubspec dependencies are deduplicated. Imports without known constraints use `any`; current-code scan is explicit rather than continuously watching external folders. Library project IDs remain references until an exported/local Dart package is supplied.

Dev Environment now supports extra named environments with stable value-column deletion, public/private values, actual selected-environment exports, environment value bindings, test-mode metadata and local SDK/export/build/hot-reload setup applied to Local Run. Production and Development remain the first two columns for saved-project compatibility. Supabase credentials are separated by environment, without silently falling back to Production.

Supabase is placed immediately after Firebase in Project Setup without changing persisted section IDs. Connection, Database, Authentication and Storage tabs provide real HTTP tests, Management API OpenAPI sync (or file import), table schema types and API-call connections. Exports include an initialized supabase_flutter client plus table queries, auth and storage helpers; current-environment credentials follow table API exports. No remote project was contacted with real credentials, and no remote database was changed. Connection, schema and bucket checks report actual responses; missing credentials leave the corresponding actions disabled.

Validation: native build passes with the 17 existing warnings; full Rust suite 111 passed, 1 existing ignored. Eight project-setup regression tests cover branching/conflicts, save/reload, custom permission removal/idempotence, dependency code scanning, environment preservation/secrets, Supabase schema/export, local HTTP success/error fixtures and real egui toggle interactions. Generated Podfile passes Ruby syntax validation. Both localization and Supabase/permission-action Flutter Web fixtures compile. An exported Flutter widget test verifies language change, persistence and unsupported-language fallback. 84 actual egui renders at 1100×700 and 1600×1000 are in shots/project-setup-final; the browser gallery capture and a live exported app capture were inspected. Browser click recording/passive CDP inspection were refused by the tool because approval policy is never; no alternative browser automation bypass was used. These are reconstruction checks, not original-app visual parity or live provider/device validation.

rebuild_check passes build, native startup/drawing and the mechanics inventory; its screenshot was inspected.

## Completion — 2026-11-10

App Details now reveals per-platform names, pinned Studio version, deep-link fields, custom scheme, transition fields and font-scaling limits from their switches. Existing values are retained when hidden. App Assets has project-asset selectors, owned image uploads, thumbnails, distinct loading previews and a light/dark splash preview with sizing and fit choices. Settings images are included in media references and export files.

Nav Bar & App Bar has separate tabs, four clickable style previews, a selected-tab preview, page labels/icons/order, colors and sizes. The canvas and Flutter export use the saved navigation order/style. App bar defaults can be applied to pages. Navigation uses a separate bundled SDK icon font matched to its 39 icon choices; the original left-rail font is preserved.

Walkthroughs now stores named tours with page/widget selectors, editable and reorderable steps, tooltip content/placement, rectangular/circular highlights, overlay colors/opacity and button labels. Preview has Previous/Next/Finish/Skip/Restart. The former walk.list table is read without dropping old names/page associations/step counts. The editor preview is implemented; running these tours as Flutter actions is outside this change. AI Skills was removed from the settings navigation and from agent prompt injection; old saved values are inert.

Validation: cargo build passes (17 existing warnings); full suite 103 passed, 1 existing ignored. Real egui input tests cover tour creation/duplication/deletion/finish/restart/skip, save/reload, legacy conversion, style selection and applying app bar defaults. 52 final egui renders at 1100×700 and 1600×1000 are in shots/settings-completion-final. Eight representative views loaded in Chrome 157 without errors/failed requests, and the browser capture in shots/settings-completion-browser was inspected. A fresh Flutter Web export built successfully; its browser capture in shots/settings-export-browser shows the saved floating bar, color, height and reversed tab order. Browser checks of settings cover rendered layouts; native control interaction is covered by egui input tests. Full original-app visual parity remains unverified.

rebuild_check passed compilation, native startup/drawing (1691×950) and the mechanics inventory. Its screenshot in ../checks/round-0/screenshot.png was inspected. New preview timings and layout defaults are reconstruction choices, not newly recovered original mechanics.

## Earlier review

26 sections. Changes in settings.rs: consistent field widths/spacing, searchable navigation (section/group/field names), wrapped permission messages with working switches, empty-list hints, Supabase local connection fields, Users Collection field and corrected Supabase dependency warning. Existing section indices and saved keys preserved.

Evidence: 104 CPU-rendered egui screenshots (26 sections × 2 viewport widths × top/bottom) in shots/settings-review/. The comparison.html gallery compares the previous reconstruction captures from shots/audit/ with the new views; these are NOT original screenshots. index.html includes all widths and bottom views.

Original: CUA access to FlutterFlow Studio refused. Browser host unavailable. No workaround attempted. A full visual match and browser interaction validation remain blocked. Supabase connection/synchronization is not implemented; its new fields only persist configuration. Existing online service limitations remain.

Validation: cargo build; cargo test settings::tests; rebuild_check. See the tool result for native startup and mechanics checks.
