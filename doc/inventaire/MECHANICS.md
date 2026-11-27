# The rebuild as it stands after the migration · 18 November 2026

This file is a log, mostly newest first: each dated section records what was read in the original (FlutterFlow
7.2.41) and what the rebuild did with it *on that day*. The migration of 16–18 November (PLAN_MIGRATION.md: the
widget registry of phases 3 and 4, the exact canvas of phase 5, steps 1 to 8, the agent's Dart pages of phase 6, and
the work of 17–18 November) replaced the canvas, the exporter and the project file format underneath many of those
notes. This section describes the code as it is on `main`; where an older section disagrees with it, this section is
right (the notes it supersedes are listed at its end and marked where they stand).
Design records: docs/phase4/props_par_type.md, docs/phase5/conception_mise_en_page.md (§ 3.12–3.19),
docs/phase5/moteur_texte.md; the gates' baselines: golden/canvas/README.md.

## The widget registry

Every widget type is one module of `src/widgets/` with one `WidgetSpec` (91 in `widgets::ALL`): its props under their
Flutter names (`PropSpec`: label, type, the variable ⚙ it may take, the stored fields it reads), its spec rows, the
packages its code needs, its `description` (the agent's schema, `get_schema`), its `rules` (diagnostics), its panel
(`panel` rows and `sections`, drawn by `widgets/panel.rs`), its `code` (the export) and its `build` (the canvas).
Three kinds have no `build` of their own — RichTextSpan, Tab and SlidableActionWidget — because their parent builds
them (alone, they are a `SizedBox.shrink`). The panel, the export, the canvas, the checks and the agent's view all read
the registry; `Gen::widget`, `extra_widget`, the per-kind panels of `right.rs` (which keeps the common sections and
the spec rows' editors) and the per-kind drawing of `render.rs` (which keeps the editor's hints) are gone.

## The canvas: the exact engine only

The canvas lays pages out as Flutter does and draws them with Flutter's text engine, without running Flutter
(`src/layout/`, `src/text_engine/`). It is the only engine: the « Exact Layout (beta) » switch of Canvas Settings,
`FULLAPP_EXACT_CANVAS`, the old measuring and drawing code (`Renderer::size` / `draw` of the old renderer, the bridge
between the two engines, 17–18 November) and the old drawing of package widgets (`src/layout/legacy/`, 18 November)
were deleted.

- **Layout.** Flutter's protocol, ported from the framework's source (Flutter 3.38.9): a parent gives constraints, the
  child picks its size, the parent places it, in logical pixels (`f64`). ≈ 25 primitive render boxes (`layout/prim/`:
  flex, stack, wrap, viewport and scrolling, table, paragraph, sticky header, slidable…) and the compositions of
  Flutter's own widgets (`layout/compose.rs`). Each widget's `build` lowers it into these boxes, reading its values
  from the very Dart its `code()` writes for the form widgets (`layout/forms.rs`); the wrappers every widget gets
  (query, animation, opacity, key, semantics, visibility, Expanded / Flexible, bound size, tap, Align, Padding) are
  `layout/wrap.rs`, in the order `codegen/tree.rs` writes them. Text styles inherit Material 3's `bodyMedium`
  (height 1.43, letter spacing 0.25) as the exported app's do (`layout/style.rs`); the export is unchanged.
- **Text.** SkParagraph through skia-safe (the Skia of Flutter 3.38.9's engine), configured like the engine: line
  breaks, widths, heights and baselines identical to the bit on golden/text (81 cases). Fonts are the exported app's:
  google_fonts 6.3.3's table (1 709 families), each file downloaded on first use, length and SHA-256 checked, in the
  background (nothing waits for a font). Emoji and the Language Selector's flags are drawn in colour with the
  platform's emoji font (Apple Color Emoji on macOS; Noto Color Emoji elsewhere, downloaded once if missing).
- **Paint.** The laid-out tree becomes a display list in dp (`layout/paint.rs`), drawn by egui at the zoom; what egui
  can't draw — a transform, a rounded or oval clip, an opacity layer, a shader mask, any path — is rasterized by Skia
  into a texture (`layout/paint_skia.rs`), as Flutter's engine paints it.
- **Package widgets** (« contenu réservé »): their outer box comes from the exported code; their content is built by
  the same engine — as a composition of boxes and paragraphs (Markdown and HTML parsed and laid out as
  flutter_markdown and flutter_widget_from_html_core do, Calendar, data tables, chats, Chart legend and titles,
  Language Selector, Audio Player…), as paths (`layout/sketch.rs`: progress bars, barcodes and QR codes ported from
  the barcode package, chart lines, bars and pies), or, for what only the running app has, as the widget's own paint
  in its box (`widgets/platform_paint.rs`: a video's first frame and controls, YouTube, WebView, PDF, Google Map,
  Lottie frames, shaders run with their GLSL, and the editor's placeholders).
- **Modes.** Builder (the editor) adds the editor's aids, apart from the layout (`layout/editor.rs`: the hint of an
  empty widget, the blank of an empty Wrap, the copies of a generated list); Exact (Preview, `--screenshot`,
  `--layout-dump`, gate T6) shows the page as the running app. The overflow band is drawn in the editor only with
  Canvas Settings › Show Overflows, always in Preview. Layout errors (an unbounded Expanded, an overflow…) are
  « Layout: » warnings in the status bar and the problems list.
- **Preview.** Taps, drags and scrolls hit the boxes the engine laid out (`BuildCx::part`, `hits`): radio options,
  counter buttons, sliders, rating stars, chips, expandable headers, a slidable tile's actions, calendar days, a
  paginated table's buttons, tabs, text fields' input lines; Scroll To and Scroll To Index scroll the targeted view.
- **Measured.** Gate T6 (golden/canvas/: the same pages rendered by `flutter test` and by the canvas): boxes 100 %
  (1018 / 1018) on 318 cases (18/11). Not on the bench because `flutter test` can't draw them as the app does:
  video, YouTube, WebView, Google Map, PDF, Rive, shaders (their boxes are unit-tested; Rive has its own bench against
  the Dart runtime, below).
- **Drawn since 18/11.** The Blur, Saturate, Shimmer and Tint animation effects and the flips' and tilt's
  perspective with its depth (`layout/anim.rs`, painted by Skia: `ImageFiltered`, `ColorFiltered`, a `srcATop`
  `ShaderMask` over Shimmer's `Padding(0.5)`, a 3 × 3 matrix), at rest and while the preview plays them, whatever is
  inside: icons (the glyph as `Icon`'s `RichText`), pictures (`paintImage` in its `ClipRRect`) and what egui draws —
  a widget's own painting (checkbox, switch, rating…), the editor's hints — taken out of egui once tessellated and
  drawn by Skia (`Op::Meshes`: egui's triangles, its font atlas and the textures their makers register), so every
  effect is exact; the Blur widget's `ImageFiltered`, and its `BackdropFilter` (`Op::BackdropPush`: the layer is
  drawn over what is behind it — the page's background, then the ops before it — blurred within its `ClipRRect`).
  A picture is kept once: its file's bytes, the decoded pixels living in the texture, decoded again for Skia a few at a
  time; data_table_2's progress-indicator row (Number of Rows past the list; at rest the arc of the app after
  `pumpAndSettle`); the Swipeable Stack's dragged card in the preview (moved and turned as `FFSwipeableStack` does).
- **Rive** (`src/rive_paint.rs` and `src/rive_paint/`): a port of the Dart runtime the export uses (rive 0.13.20 and
  rive_common 0.4.15), painted by Skia into a texture over the box: nothing while the file loads or when the app
  throws (no such artboard, no animation), else the first frame, played in the preview (Auto Animate) and on the canvas
  with Preview Animations. The update runs in the order of the dependencies (`Artboard.sortDependencies`) with the
  constraints (IK, distance, transform, translation, scale, rotation, follow path); images (embedded or from the CDN,
  decoded with their colour profile and converted as Skia samples them, as the engine) and meshes (`drawVertices`,
  skinned or not); text shaped by the HarfBuzz Skia links, the way rive_common's native library calls it (scale
  2048, runs split by script and bidi level, rive's word breaks and line breaker, glyph outlines from
  `hb_font_draw_glyph`), with overflow, ellipsis, fit, vertical alignment, variable axes and modifier groups; nested
  artboards with their simple, remap animations and state machines (layers, transitions with conditions, exit time,
  mix, blend states, animation reset), played frame by frame and kept between the preview's frames; layout components
  laid out by rive_common's own Yoga (third_party/rive_yoga, compiled by build.rs), the sizes they give texts, images,
  parametric paths and nested artboards, and their animations. Quirks of the runtime kept: the artboard's own layout
  style is never resolved, its fills keep the opacity of its first update, a text in an intrinsically sized layout
  measures 0 × 0 at the app's first frame (`Text._defaultFont` isn't set yet), the first frame advances once by 0.
  Measured against `flutter test` (golden/rive/bench): 286 cases on the 84 files of the package's examples and tests,
  the 61 of rive-cpp's test assets and files made for meshes, distance constraints, layouts and text modifiers — all
  within 0.25/255 mean and no pixel off by more than 16, but the bench's own artefacts (a text without font takes the
  font of an earlier case's; files without animations throw, measured as `Rive` widgets instead). `cargo test rive_`
  compares one file per part with the Dart runtime's images (golden/rive). Not run, having nothing to show: the top
  artboard's state machines (the export plays linear animations), pointer listeners, events, audio, data binding.

## The export: the registry and `src/codegen/`

`codegen.rs` was split on 18 November into `src/codegen/`, one module per file or group of files: `tree.rs` (`Gen`:
a widget tree, each widget's own code from its `WidgetSpec::code`, inside the common wrappers), `action_code.rs`
(action flows), `page.rs` (page and component files), `theme.rs`, `app_state.rs`, `main_file.rs`, `pubspec.rs`,
`files.rs` (every file: `all_files`, app events, constants, action blocks), `support.rs` (the fixed files of
`lib/flutter_flow/`), `expr.rs`, `names.rs`, `samples.rs`, `write.rs`. What the widgets add besides their own code —
imports, files of `lib/flutter_flow/`, flutter_flow_widgets.dart, the Dart helpers a project's widgets need — is
`widgets/support.rs` and `widgets/dart_helpers.rs` (formerly `codegen_helpers.rs`); widget export tests are
`widgets/export_tests.rs`. A widget's code is built as a Dart call tree (`src/dart.rs`) and printed; three retouches of
the printed text remain, for phase 7 (`Gen::widget_callbacks` puts the On Changed actions and the focus callback in,
`inspector::apply_advanced` the Additional Properties fields, `widgets::insert_additional` the free Additional
Properties). Packages are added only when the project uses the widget or action that needs them
(`codegen/pubspec.rs`, `project_settings::detected_dependencies`).

- Pages and components are generated again only when what they depend on changed (`src/gen_cache.rs`); the result
  is byte-identical to a full generation.
- Written files that someone changed are kept, never overwritten (`.fullapp/generated.json` remembers what
  FullApp wrote); a changed generated Dart file or pubspec.yaml is reported as an error, since custom code belongs in
  `lib/custom_code/`; « Lock » gives the generated version back.
- Gates: T2 (`dart analyze` of the complete exported project: 0 errors) and T5 (the test projects' export compared
  file by file with golden/code/ and golden/widgets/).

## Project files: formats 1 to 5

`model::PROJECT_FORMAT` is 5. `model::upgrade` refuses a newer file and brings an older one up step by step:

| Format | Since | What changed |
|---|---|---|
| 1 | — | every widget written whole |
| 2 | 16/11 | each widget keeps only what differs from a new widget of its kind (`widgets::template`), plus `id`, `kind`, `children` (`src/storage.rs`) |
| 3 | 17/11 | a SlidableListTile is a ListTile in a Slidable, with the ListTile's props (`slidable_list_tile::upgrade_to_format_3`) |
| 4 | 18/11 | a new PaginatedDataTable is Expanded (flex 1) as the original adds it; an older compact one that omitted its flex keeps 0 (`data_table::upgrade_to_format_4`) |
| 5 | 18/11 | a widget keeps only the stored fields of its own kind (`widgets::own_fields`, `storage::strip_foreign_props`); fields of other kinds in older files are dropped on reading |

Because a compact file relies on the defaults, the templates are part of the format: golden/templates/ pins the 91
kinds, and changing a default needs a format step. In memory, the groups of `Props` that belong to a few kinds are
`Own<T>`, absent while they keep their defaults (docs/phase4/props_par_type.md). Every writer goes through
`model::project_to_json` (save, versions, branches, the agent's project.json).

## Actions: all 94 exported

The original has 94 action classes (INVENTORY.md); all are in the picker, the preview and the Flutter export, and a
test (`action_exports::every_catalogue_action_exports_code`) keeps every catalogue action writing code.
`golden/projects/online_actions.json` uses them all; its export passes `flutter analyze`.

- `src/actions.rs`: the catalogue, the editor's flows, the preview, and the generators of the actions done before
  17 November.
- `src/online_actions.rs`: the eight that call the project's own services (Custom Cloud Function Call, Supabase Edge
  Function Call, Supabase Rpc Call, Delete Data, the upload of Upload Signature, streaming API responses with Cancel
  Streaming Response Subscription, Generate Current Page Link, Group Chat Action). The editor's preview simulates
  them; the exported app calls the project's Firebase or Supabase with the original's code (« Actions calling online
  services » below).
- `src/action_exports.rs`, `action_exports_code.rs`, `action_exports_dart.rs`, `action_exports_files.rs`: the 51 that
  wrote only a comment until 17 November (Firestore, Supabase, SQLite, searches, authentication, form controls, media,
  analytics, notifications, payments, AdMob, Gemini, AI agents…), with the helper files and Cloud Functions they
  need (« The rest of the actions exported » below). An action the project lacks the service for gets the original's
  error. Only an unconfigured action (no page, no field selected…) still writes a `// …` line in its place.
- Output names: as the original, a new Cloud Function call, Edge Function call or API call is named `cloudFunction`,
  `edgeFunction`, `apiResult` plus 3 random characters when added, an RPC `<function>Result`
  (`actions::new_output_name`, `actions::added`, which also adds the Conditional on `succeeded` after a Cloud Function
  or API call); getActionOutputVariableName only numbers Stripe, Braintree, Razorpay and AdMob outputs over a flow
  (`actions::numbered_outputs`). See « Output names » below.
- **Code Expression** (FlutterFlow's « Code Expression » value source, `src/code_expr.rs`): a value written
  `{{= expression}}` computes from variables with a small part of Dart (numbers, strings, booleans, arithmetic,
  comparisons, `&& || !`, `?:`, `list[i]`, `.length`). The export writes it as Dart, the preview evaluates it, and
  diagnostics report one that doesn't parse. It lets a reorderable list's On Reorder move its item with Update App
  State alone.

## The agent

The coding agents (Claude Code, Codex, Gemini CLI, Antigravity) edit the builder's project through the
`flutterflow_ai` MCP server (`fullapp --mcp-server <folder>`, `src/mcp.rs`) or by editing files:
`fullapp/project.json` (format 5, compact) and one Dart file per page and component (`fullapp/dsl/pages/*.dart`,
`fullapp/dsl/components/*.dart`, `src/dsl/`), a Dart expression that reads like Flutter with the registry's prop names, read back
exactly. Tools: get_project, get_page_dart, apply_page_dart, check_page_dart, get_schema, get_formats (the formats of
actions, conditions, bindings… generated from the model), get_diagnostics, get_widget_code, delete_page,
update_app_state, create_data_type; the JSON page tools (get_page, add_page, insert_widget, replace_widget, set_props,
delete_widget, move_widget) remain, described as deprecated. On the command line: `--check-dart`, `--apply-dart`,
`--check-project`. The agent's edits go through `src/commands.rs`, and problems through `src/diagnostics.rs` (one list for the
status bar, the export, `--check-project` and get_diagnostics). « AI Builder » below has the details.

## Developer Menu

`<>` opens the original's Developer Menu (`app.rs`): View Code, Connect GitHub Repo (greyed out), Download Code, Open
in VS Code, Refactor Project BETA, Project YAMLs, Download Project YAMLs, Download APK (greyed out).

- **Download Project YAMLs** (`src/project_yaml.rs`, `--export-yamls`) writes the whole project since 18 November:
  every setting of every widget, page and component, every action (one trigger_actions file per action), the theme,
  state, constants, data types, enums, custom code, API calls and settings, in the original archive's layout and
  shapes where they are known (the fields `ff_import` reads on a real archive) and its conventions elsewhere. Marked
  `fullappFormat` in app-details.yaml, it reads back to the same project, ids included (`src/project_yaml_read.rs`);
  an archive of the original goes through `ff_import`.
- **Project YAMLs** (`src/yaml_edit.rs`) shows these files in a tree, validates an edited one and applies any change
  to the project. **Refactor Project** → « Create Commit » opens the refactor view (`src/refactor.rs`): search and
  replace across the files, « Find key references », a commit that applies every draft (or none, naming the file that
  can't be applied) and keeps a version. The lock that keeps other editors out is FlutterFlow's servers' and isn't
  rebuilt.

## Language Selector

Exported as a Container holding a DropdownButton of the app's languages (`FFLocalizations.supportedLocales`), each
named and flagged as FlutterFlow's selector does: names and flags from flutterflow_ui 0.3.1's tables
(`language_flags.dart`, `ffLanguageName`, `ffLanguageFlag`): the country's flag emoji, or a picture
(`Image.network`, size × size·20/24) for a language the table gives one; « fr » has the French flag. Hide Flags,
Flag Size and Flag & Text Gap are exported. The canvas shows the project's language by name with its flag in
colour; Preview lists the app's languages and shows the one chosen.

## Notes below that this section supersedes

- 12 November, « Function inventory and twelve added actions »: the eleven unintegrated classes and the two signature
  actions exporting a comment — all exported now.
- 12 November, « Decompiled action code generators »: Upload Signature's upload « stays a comment » — exported to
  Firebase Storage (« Actions calling online services »).
- 12 November, « Decompiled editor chrome »: the Developer Menu's three GitHub / online items « not rebuilt » —
  Open in VS Code, Refactor Project and Download Project YAMLs are (see above).
- 13 November, Text and Button: « the canvas doesn't draw weight, spacing, line height or shadows », « the canvas
  still draws a gradient text in its plain colour »; Shader Wrapper and Shader Fill: « the canvas draws a stand-in
  instead of the GLSL » — all drawn now.
- 14 November, « Fifteen steps » § 5: « the canvas still paints the standard bar » — the Custom Nav Bar Component is
  drawn (« Twenty steps » § 1).
- 14 November, « Seventeen steps » § 6–8, « Twenty steps » § 12–14, « Fifteen steps » § 10, « Five steps » § 4,
  « Ten steps » § 7: what Download Project YAMLs wrote then — it writes the whole project now.
- Earlier references to `codegen.rs`, `codegen_helpers.rs`, `render.rs` as a layout engine, `Renderer::slots`,
  `with_component` or `right::child_slot_props`: see « The export » and « The canvas » above.
- The package versions marked estimated for just_audio and local_auth (14 November): read in the original's
  dependency table on 17 November (0.10.4, 2.3.0; « Package versions of the actions »).

# Right panel on every widget: captured whole, copied and proved · 14 November 2026

The original's right panel was captured whole for 72 widgets, the page and the four other tabs
(scrolled and stitched: evidence/original-screens20261114/right/strips/, live/, tabs/), and compared label by label and side by side with
the rebuild's (states R-* in src/panel_parity.rs; evidence/original-screens20261114/right/compare/, strips/RIGHT_DIFF.md,
RAPPORT_DROITE.md). Label differences went from 1144 to 235 (part OCR noise).

1. The head (name, tabs, search) stays put; only the properties scroll.
2. No "Dimensions" section: Width | Height sit in the widget's own section with ⚙, PX | % and ∞
   (exported as a share of the screen and double.infinity).
3. Section titles show ⓘ on hover with the original's description; Expansion has a Flex box and
   fold / unfold / move icons along the parent's axis; padding and alignment tooltips as the original.
4. Sub-groups are foldable sections; RichText and Markdown rows follow Value Key without a title;
   Additional Flutter Properties wherever the original shows it.
5. ListTile, DropDown, TextField (Additional Properties order and option lists), Image, PageView,
   Carousel, SwipeableStack, Stack, Spacer, Markdown, StaggeredView, AspectRatio,
   ConditionalBuilder (Else If, Show in UI Builder), CountController, Signature, RichText, PinCode,
   DataTable and Chart laid out as the original; Active Page above Visibility.
6. Actions, Backend Query, Animations and Documentation tabs as the original's empty states.

Second pass: ⚙ on table-driven rows (read by the export), TabBar, PlacePicker, Flex, Chart axes,
the page's tabs, theme-style weights, two-line padding labels, vertical rhythm within ±3 px; label
differences now 219 (mostly OCR noise and the test project's own values). See RAPPORT_DROITE.md.

# Left and right panels on every page: explored, copied and proved · 14 November 2026

Every rail page of the running original was opened (Test Mode excepted: never clicked), each button,
icon and row hovered, clicked, right-clicked or double-clicked, and every menu and submenu opened;
pictures before and after each step are in evidence/original-screens20261114/panels/<page>/ with the texts that appeared (steps.json).
The rebuild replays the same moments with real clicks, hovers and right clicks
(`--audit <dir> --panel-parity-only --audit-size 1500x1346`, src/panel_parity.rs); 106 side-by-side
proofs are in evidence/original-screens20261114/panels/compare/ and the report is evidence/original-screens20261114/panels/RAPPORT.md. Edits made in "My App" for the tests were
taken back through Edit History.

1. Widget Palette: tab tooltips; "Detach palette" floats the palette as "Add Elements"; "+" opens the
   explorer's add menu; Add Flow / Use Template open the gallery (New Page | New Component | Flows,
   and Insert for Insert Widget); Add Folder opens "Folder Name"; a click or double click on a tile
   adds nothing (drag only); PAGE ELEMENTS sits between BASE and FORM; search shows TOP RESULTS,
   "No Results" and "+ Request Widget"; Templates shows "Use My Theme"; tiles read DataTable and
   Counter Button.
2. File Explorer: scopes with ⌥+1…⌥+4 (⌥+2 switched the original's scope); "View All Pages" outside
   All; pages and components outside folders at the root, by name; the explorer card is 49.5 % of the
   column; page / component / folder / widget right-click menus as the original's (inline Rename,
   "Delete <name>?" No / Yes, Find Usages, Move to Folder with search, Wrap / Replace / Insert
   Widget dialogs, Remove Widget keeps the children).
3. Search: "Search in" categories, results by kind with usages, the query offered as a Hardcoded
   Font, keyboard hints.
4. Storyboard (no side panels): toolbar order and tooltips, View menu, page menu, search popup.
5. Firestore, Data Schema, App Values, API Calls (Import OpenAPI), Media Assets, Cloud Functions,
   Tests, Agents, App Events, Theme, Settings: header tooltips, menus, dialogs and empty states as the
   original shows them; AI Skills and Gemini are left out of the settings list like the original's.

Not at parity yet: the right panel was not re-walked item by item in this pass; content served by
FlutterFlow (templates, marketplace, comments, designer) is out of reach; the palette's fuzzy search
and a few icons that the rebuild's fonts don't hold differ (see RAPPORT.md).

# Ten steps and the unverified values: the original's code for 51 widgets, Action Blocks, zoom, pins · 14 November 2026

Captures in evidence/original-screens20261113/round19/ and round20/ (test project "My App"). Every
edit made there was taken back through Edit History (an added Button with its hover style, a Fade
animation on an Image); the history ends on "Start of session history", Pixel 9, 40 errors as before.

1. The original's generated code for 51 widgets ("Copy Widget Code", round19/code/*.dart) next to the
   rebuild's (`cargo test dump_default_widgets` writes target/test-scratch/widget-code/;
   round19/code-compare.json). Fixed to match: Divider height only when set apart from its thickness;
   Progress Bar animateFromLastPercent; Tooltip content padding 4, waitDuration 100 and showDuration
   1500 always written; Rating Bar glowColor = rated colour; Lottie repeat only for "Once"; Card
   Clip.antiAliasWithSaveLayer; Rive inside a sized Container; List Tile in a transparent Material,
   "Title" / "Subtitle", Title Large, trailing arrow_forward_ios_rounded (Secondary Text, 24), dense,
   12 / 0 / 12 / 0, radius 8; Checkbox / Switch List Tiles in Material with dense written and
   activeThumbColor; GridView, Markdown, Google Map, PageView, Staggered View, Swipeable Stack,
   Expandable and Tab Bar start Expanded (flex 1); a new Slider is the Android one. Still different
   by design (the rebuild's own helper classes): Calendar, Google Map, Chart (FlutterFlowLineChart),
   Media Display, Static Map, Language Selector, Place Picker, Staggered View, Swipeable Stack,
   Expandable, PDF Viewer (the original's FlutterFlowPdfViewer takes networkPath), the Checkbox's
   Theme wrapper *(the Expandable is exported as the original's since phase 4, widgets/expandable.rs)*. The Badge is now the original's: the badges package (2.0.2, imported `as badges`)
   with badgeContent, showBadge, shape circle, badgeColor, elevation, padding, position,
   animationType scale and toAnimate (decided 17/11; the padding stays written as the rebuild's
   other EdgeInsets, the label's text without FFLocalizations).
2. List scroll thresholds from the original's code with "scroll to end" and offset variables
   (round19/code/ListView-scroll-*.dart): 50.0 from the end, rebuild every 120.0 of offset, in a
   NotificationListener<ScrollMetricsNotification>. The rebuild writes the same.
3. PDF Viewer default proxy: the original maps the continent to a region (Americas → americas, Asia
   and Oceania → asia, the rest → emea); the rebuild takes the continent from the computer's time
   zone (how the original learns it isn't known) *(since: the exported app picks it from the device's time-zone
   offset, `FFPdfViewer`; widgets/pdf_viewer.rs)*.
4. Home: at a window 2800 wide the project grid stays 1056 wide (round19/home-wide.png).
5. Tab Bar button styles (round19/code/TabBar-button.dart): buttonMargin 8 / 0 / 8 / 0, border 2,
   radius 8, elevation 0, Accent 1 / Alternate / Primary colours, and no isScrollable (now left out).
6. Right panel › Actions: "Actions | Action Blocks" at the top; Action Blocks shows Scope (App
   Level), "Action Blocks", the blocks, or "No Action Blocks" / "Create action blocks to easily use
   across your application." and "+ Create Action Block", which opens "New action block" (Action
   block name, Description (optional), Cancel, Create). The rebuild has the same; Create opens the
   block in the action flow editor. Other scopes weren't seen and aren't offered.
7. Google Map markers: "Set from Variable" lists the app state variables of the marker's type.
   Download Project YAMLs writes each trigger's actions (rootAction / followUpAction, navigate,
   snackBar) in the original archive's layout *(18 November: every action, and the whole project)*.
8. round20/code: a new Button is height 40, padding 16 / 0 / 16 / 0, iconPadding 0 (always written),
   Primary, Title Small white, elevation 0, radius 8; turning on "Button Hover Style" ("Button style
   when a mouse is hovered over it.") changes nothing in the code until colours are set. A new page's
   App Bar writes backgroundColor, automaticallyImplyLeading, title, `actions: []`, centerTitle and
   elevation, with no leading, iconTheme or toolbarHeight (Flutter's 56) — the rebuild now writes
   the same. A new Data Table writes 56 / 48 / 20 and no sort icon, vertical divider or checkbox
   colours (now left out too).
9. Theme page (round20/theme-*.png): Display Large 64, Display Medium 44, Display Small 36, Headline
   Large 32, Headline Medium 28, Headline Small 24, Title Large 20, Title Medium 18, Title Small 16,
   Label Large 16, Label Medium 14, Label Small 12, Body Large 16, Body Medium 14, Body Small 12;
   Accent 1 #4B39EF 30 %, Accent 2 #39D2C0 30 %, Accent 3 #EE8B60 30 %, Accent 4 #FFFFFF 80 %.
   The canvas zoom steps through 25, 33, 50, 67, 75, 80, 90, 100, 110, 125, 150, 175, 200 % and
   stops at both ends; the label isn't a button and the frame button goes back to Fit (rebuilt). The
   device menu lists iPhone 18 Pro at 1206 x 2622 px (402 x 874 at 3x); custom size starts at
   411 x 923. A new Fade animation: Ease In Out, 600 ms, delay 0, opacity 0 → 1.
10. Package versions from the original's Project Dependencies table, pinned exactly as it pins them:
    auto_size_text 3.0.0, cached_network_image 3.4.1, collection 1.19.1, firebase_core 4.15.2,
    flutter_animate 4.5.0, font_awesome_flutter 11.0.0, google_fonts 6.3.3, provider 6.1.5,
    purchases_flutter 10.2.3, shared_preferences 2.5.3, sqflite 2.3.3+1, url_launcher 6.3.1. intl
    stays `any`: the table says 0.20.3 but Flutter 3.38.9 pins 0.20.2. The App's action is named
    "Set Dark Mode" (an older project's toggle now shows under that name).

Still estimated (82 values in mechanics.json): versions not in the original's table (http override,
just_audio, local_auth, material_palette, scrollable_positioned_list, simple_gradient_text,
flutter_slidable, geolocator, share_plus, permission_handler, supabase_flutter); the alpha byte of
Accents 2 and 3; how the original learns the continent for the PDF proxy; its helper classes'
internals; values only seen in the rebuild (preview limits, window widths, timeouts, AI defaults);
option lists not opened (timer formats, calendar and pin code options). *(17 November: just_audio 0.10.4 and
local_auth 2.3.0 read in the original's dependency table, « Package versions of the actions »; 78 values remain
marked estimated in mechanics.json on 18 November.)*

The exported project passes `dart analyze` with 0 errors.

# Five steps: the original's own widget code, Download Code, YAML widgets, LatLng · 14 November 2026

Captures in evidence/original-screens20261113/round18/ (test project "My App"; the only edit the
original made by itself, "Edit Project Settings — Update Firebase Config File Infos" during Download
Code, was taken back through Edit History; 40 errors, Pixel 9 as before).

1. The widget tree's context menu (Duplicate, Wrap Widget, Replace Widget, Remove Widget, Add
   Comment, Copy Widget Style, Copy Widget Code (⌘J), Get Bug Report Code, Copy AI Selector, Convert
   to Component, Save as Template, Save as Theme Style Widget, AI Agent, Add Widget to Context) has
   "Copy Widget Code", which puts the original's generated Dart on the clipboard ("Copied widget
   code!"). For the Signature: ClipRect around Signature with its controller (pen stroke 2.0, pen
   colour primaryText, export background white), backgroundColor secondaryBackground and height
   120.0, no width — the rebuild's export and its plain-box drawing match.
2. The Tab Bar's code (round18/tabbar-code.dart): in Expanded, Column [Align(TabBar), Expanded
   (TabBarView)], no isScrollable while off, no padding (Tab Bar margin 0), indicatorColor primary,
   Title Medium label styles, and onTap with one closure per tab even when empty. The rebuild now
   writes the same, and a new Tab Bar is Expanded. The button styles' margins stay estimated.
3. Download Code with errors asks "Download code?" / "Your project has <n> errors. The download may
   fail or contain code that does not build." / Download anyway; for the test project the original
   then shows "Code Download failed" (Failing widget: ModulesTest --> (Child 1) Column), so the real
   pubspec can't be read. The rebuild asks the same before writing the code.
4. Download Project YAMLs writes TextField (inputDecoration), ListView (axis, spacing, shrinkWrap,
   physics), ChoiceChips (options) and Tab (text) properties, the expanded block, and uneven padding
   as FF_PADDING_ONLY, in the original archive's shape *(18 November: every setting of every widget)*.
5. A LatLng variable type (app state, page state, parameters, data type fields): exported as a small
   LatLng class (lib/flutter_flow/lat_lng.dart, written for the rebuild), persisted as "lat,lng"
   text. Google Map markers take typed coordinates, an app state LatLng variable, or an app state
   data type variable's first LatLng field ("Documents and data types must include a LatLng
   field"); the original picks these sources with its variable picker (typing the name is the
   stand-in).

The exported project passes `dart analyze` with 0 errors.

# Twenty steps: nav bar settings and component, packages, YAML archive · 14 November 2026

Captures in evidence/original-screens20261113/round17/ (test project "My App"). Every edit made
there was taken back through the original's Edit History (right-click on Undo, which lists the
session's edits): the nav bar edits, and four later entries (an automatic "Edit Translations" when
the Languages page opened, three "Project Change" from the device menu); the history ends on the
last marker reset, Pixel 9, 40 errors as before.

1. The canvas draws the chosen Custom Nav Bar Component as the bottom bar (selectedIndex = the
   page), its tabs switching pages in the preview.
2–4. View Code doesn't show code in the app: it hands off to the web browser. The http override and
   the two scroll thresholds can't be read that way and stay estimated.
5. Nav Bar settings as the original (round17/navbar-*.png): with Show Nav Bar on a "Pages" card
   (description, "Add at least two pages to display the Nav Bar." under two pages, "Choose a page to
   add", "+ Add Page", rows with handle, page mark, delete and a chevron); from two pages the
   "Layout" card (Nav Bar Style, Preview = the bar alone) and "Styling" (Nav Bar Color Primary
   Background, Selected Primary, Unselected Secondary Text, both Show Labels off). Custom Nav Bar
   Component: "Nav Bar Component" picker, hint and accent "+ Create Nav Bar Component"; the preview
   "No nav bar component selected. Pick one in App Settings → Nav Bar."; once chosen "Edit Component"
   and "CONTAINER STYLING" (Margin, Padding, Background Color, Border Radius; "The component floats
   over the page body at runtime." → exported as Scaffold.extendBody); the Pages text changes and
   Styling hides. The created component is named "NavBar" (the rebuild's name was right):
   Container › Row (Space Around, centred) › Column per page (padding 12 / 8, not expanded,
   centred) › Icon and "Label Small" Text.
6. Action blocks: the explorer's "+" offers Add Page, Add Component, Add Custom Code, Add Flow, Add
   Folder ("Add Flow" opens online page-flow templates); blocks are made from the Action Flow
   Editor, whose layout stays estimated.
7, 8, 17, 18. Calendar booked-date marking, Tab Bar margins, the home grid width and the Signature
   on the canvas need the widget on screen: the test page ends at the device height, and a taller
   custom device size didn't apply. Still estimated.
9. Web Deployment › "CORS Proxy for Images (Optional)": None, Deploy with Firebase, Custom Proxy URL
   (with its URL field); the rebuild's "CanvasKit CORS Proxy" was wrong.
10. The Audio Player widget exports with FlutterFlow's Git forks of assets_audio_player (ref
   243f9533…) and assets_audio_player_web (ref cae7ceb6…), as the original's dependency list and
   snapshot show; just_audio stays for Play / Stop Sound (version estimated, as local_auth's). *(17 November:
   just_audio 0.10.4 and local_auth 2.3.0 read in the original's dependency table, « Package versions of the
   actions »)*
11. The Tooltip exports with aligned_tooltip 0.0.1 (AlignedTooltip, AlignedTooltipController for
   "Show Tooltip on Focus"), the original's package.
12–14. Download Project YAMLs adds languages.yaml (languages, primary and display language from the
   translation settings), material-theme.yaml, web-publishing.yaml, environment-settings.yaml,
   download-code-settings.yaml, tests.yaml, authentication.yaml, push-notifications.yaml,
   firebase-analytics.yaml, ad-mob.yaml, revenue-cat.yaml, sqlite.yaml, and widget properties in the
   node files of Container, Button, Image, Column, Row and Icon in the original's shape *(18 November: every widget's
   settings, and the whole project)*.
15–16. Languages and Web Deployment pages compared with the original (round17/languages.png,
   web-deployment.png).
19. Google Maps markers from documents or data types: no LatLng field type exists in the rebuild's
   data types; not exported.

The exported project (every action, the nav bar component with container styling, aligned_tooltip,
assets_audio_player) passes `dart analyze` with 0 errors after `flutter pub get`.

# Fifteen steps: shader wrappers, nav bar component, markers, action blocks, packages · 14 November 2026

Captures in evidence/original-screens20261113/round16/ (test project "My App"; every change made
there was put back: Num Markers / Marker Type returned to None / Document, the Coolors import undone,
and a Scrollable change the original itself refused). Scripts in evidence/page-view-deep20261113/.

1. Shader Wrapper effects run their GLSL over the child's picture on the canvas: the child is drawn,
   the framebuffer under it copied to a texture, and the samplers read it (y flipped).
2. Shader background colour: no editor row sets it in the original (generateShaderBgColorCode); the
   default reaches the GLSL (the ripple writes it as 3 floats into a vec4, as the package does).
3. Keyboard focus in the preview: Tab / Shift+Tab move between widgets that allow a focus border
   (focus order, then top, then left), Enter or Space runs On Tap, the border is drawn as set.
4. Calendar: "Show Week Numbers" (ISO 8601 week before each row) and booked dates (struck through,
   grey, not selectable) on the canvas and in the export. How the original marks booked dates is
   estimated.
5. Custom Nav Bar Component (App strings): component parameters of type "Action" with their "Action
   Parameter N" (name, description, type, Is List, Nullable, round15 captures); Execute Callback in a
   component exports `await widget.<name>?.call(<arguments>)`; Nav Bar Style "Custom Nav Bar
   Component" with the component picker ("Choose a component", "Search components...", "No matching
   components", "No components available"), the contract and its eleven messages, "Create Nav Bar
   Component" (one tab per Nav Bar page, icon and label coloured by selectedIndex, each tab calling
   onItemTapped with its index) and "Edit Component"; main.dart puts the component in a Container
   with `selectedIndex` and a bounds-checked `onItemTapped`. Estimated: the created component's name
   ("NavBar") and tab layout; the canvas still paints the standard bar *(since « Twenty steps » § 1 it draws the
   chosen component)*.
6. Google Map markers (round16/googlemap-*.png): Num Markers lists Multiple, Single, None; Marker
   Type (Document, LatLng, Data Type) and its tooltip; "Marker Document / LatLng / Data Type" for
   Single, the plural for Multiple, "Unset" in red while empty; Marker Color's hover note. LatLng
   markers are exported (gm.Marker, the colour's hue, centring on tap). Documents and data types
   need a backend (no marker, estimated).
7. PDF proxy (App strings): on the web the file URL is encoded with Uri.encodeComponent after the
   proxy prefix ending in "?url="; without a custom proxy the prefix is FlutterFlow's regional proxy
   (americas / emea / asia). Which region the original picks isn't found: Americas (estimated).
8. "Show Tooltip on Focus" is exported: a controller shows the tooltip while its child has focus
   (wrapper estimated).
9. App action blocks (App strings): name (required), description (optional), "Action Block
   Parameter"s and actions, edited in the flow editor; the Action Block action gives each parameter
   a value, "Create Action Block" / "Open action block"; the export writes each block as a function
   with its parameters as named arguments and its actions as the body. Editor layout estimated.
10. Download Project YAMLs adds theme/color-scheme.yaml (ARGB numbers with dark mode colours; "My
   App"'s primary 4283120111 = #4B39EF matches the original's archive), theme.yaml (typography),
   nav-bar.yaml, app-bar.yaml, and names component trees component-widget-tree-outline.yaml as the
   original's archive (~/Downloads/my-app-x61d5a_yamls.zip) does.
11. Screens compared again: the Google Map panel (rows now match), the Signature (round16/signature):
   section "Signature", Pen Stroke Width 2.0 by default, help texts on hover; the canvas draws the
   export's ClipRect(Signature) as a plain box — the App has no "Sign here" text, so the dashed
   border, rounded corners, caption and baseline drawn before were invented and are gone. The
   original refuses a change that would crash the layout ("Change undone" / "That change would have
   crashed the layout, so it was undone.", round16/change-undone.png): turning on Scrollable for a
   Row or Column with a Flexible/Expanded child or a Spacer is refused the same way (which other
   changes the original catches is estimated).
12. Package versions from the original's Settings › Project Dependencies › FlutterFlow Pub
   Dependencies (round16/deps; table in deps/flutterflow-pub-dependencies.json): exact pins
   google_maps_flutter 2.12.2, pdfx 2.9.2, internet_file 1.2.0, signature 5.4.0, webview_flutter
   4.13.0, youtube_player_iframe 5.2.1, rive 0.13.20, data_table_2 2.5.10, fl_chart 1.0.0, ...;
   flutter_barcode_scanner is FlutterFlow's Git fork (snapshot _Dependency@9caaa). internet_file
   1.2.0 needs http 0.13 while the other pins need 1.x: an http override is written (its version is
   estimated; the original's override map isn't dumped). just_audio and local_auth aren't used by
   the test project: estimated. *(17 November: just_audio 0.10.4 and local_auth 2.3.0 read in the original's
   dependency table, « Package versions of the actions ».)* The original's Tooltip package is aligned_tooltip 0.0.1 (the
   export keeps just_the_tooltip).
13. Import from Coolors (round16/coolors-dialog.png, coolors-after.png): "Import Palette from
   Coolors", the Object export prefilled with an example; Import adds Custom colours named by the
   keys, in order, uppercase hex at 100 %, and changes no brand colour. The rebuild had filled
   Primary to Alternate through a preview: replaced.
14. Signature: see 11.
15. Scroll thresholds: the pool dump (snapshot/text/pp.txt) shows PP+0x67f68 and PP+0x537c8 only as
   "Double"; the decoder that read earlier pool doubles isn't available. Still estimated (0.0).

The exported project with every action, these widgets, a nav bar component and an action block
passes `dart analyze` with 0 errors after `flutter pub get` on the original's pins.

# Seventeen steps: editor drawing, exports, developer menu, measured values · 14 November 2026

Captures in evidence/original-screens20261113/round14/ (test project "My App"; every change made
there was undone, cancelled or turned back off). Colours read off captures are converted from the
capture's display profile to sRGB (capture-tools/to_srgb.py); the 13 November values measured
without that conversion were corrected: canvas selection #249689 (read #239689), resize handle
#C8E5E2 / #324E4B, screen grip #636A72, light builder window #F2F4F7, header strips #F6F8FA, lines
#EAECEF, field edges #E1E3E8, text #070E13, muted #59626B, selected row #ECECFD, errors #D2302E.

1. Shader Fill effects run their own GLSL on the canvas (shader_canvas.rs): material_palette 1.6.0
   (MIT, the export's package; assets/shaders/), uniforms written as its setShaderUniforms (width,
   height, time, then the definition's fields: src/shader_layouts.json, 26 layouts, 19 fills),
   FlutterFragCoord in logical pixels, an OpenGL 3.3 callback. Wrapper effects sample their child
   and keep the stand-in.
2. Gradient Text is drawn on the canvas: each glyph takes the gradient's colour at its place
   (linear in the chosen direction, or radial over Radius × the half diagonal).
3. A "default widget" for a Child Widget slot doesn't exist in the original: the string "default
   widget" belongs to Theme Widgets; required child slots only matter to the Nav Bar component rule
   ("required child slots not allowed", not rebuilt).
4. Scroll To moves the scrollable it targets in the preview (its own offset, clip and mouse wheel);
   the export already gave it a ScrollController.
5. Theme › Scrollbar is exported as ScrollbarThemeData (thumb colour per mode, thickness, radius,
   min thumb length, margins, thumb always visible, interactive) and drawn by the preview.
6–8. Developer Menu as the original's (round14/developer-menu.png): View Code, Connect GitHub Repo
   (disabled), Download Code, Open in VS Code (exports the code and opens it in VS Code), Refactor
   Project BETA (opens "Create Commit · main": a message and Commit, which keeps a version; what the
   original does after the commit isn't known), Download Project YAMLs (`<project>_yamls.zip` in
   Downloads, "YAMLs downloaded!"; the original's layout: folders, app details, app state, data
   structs, pages and components with their widget tree outline and one file per node; other
   properties, actions, theme and settings files aren't mapped *(18 November: the archive holds the whole project and
   reads back; see the first section)*), Download APK (disabled). The
   FlutterFlow CLI row needs the account's token and isn't shown.
9. Slidable List Tile: in this version it is the ListTile's "Slidable" switch (round14/slidable);
   on, "Open Slidable" and "Add Action" (accent buttons) and a "Delete" action (Error, delete
   outline). Open Slidable shows the tile slid open on the canvas.
10–11. Theme colours read in "Preview Theme Colors": the default theme's Accents (#4B39EF, #39D2C0,
   #EE8B60 at 30 %, #FFFFFF at 80 %; dark #262D34 at 70 % for Accent 4) and Status colours (#249689,
   #FF5963, #F9CF58, #FFFFFF, the same dark); the ten presets' dark colours from the Explore list in
   dark mode (round14/preset_dark_colors.json), now applied with a preset.
12. Device logical sizes read for all 60 devices in "Custom size (px)" after picking each
   (round14/device_logical_sizes.json); seven corrected (iPhone Duo 951 × 699, Pixel 11 Pro Fold
   and Pixel 10 Pro Fold 852 × 883, Galaxy Z Fold8 739 × 979, Fold8 Ultra 859 × 954, QHD 2560 ×
   1440, WQHD 3440 × 1440); Macbook Pro 16" (2019) and iMac 27" taken as half their menu pixels.
13. Defaults read on new widgets: PageView Width inf, Height 500, Update Page on Swipe off,
   Margin bottom 40, indicator (0, 1) with 16 below, dots 8 × 8, Expansion Factor 1, spacing 8,
   radius 8; Carousel Height 200; Signature Height 120, Pen Stroke Width 2.
14. Package versions: font_awesome_flutter 11.0.0 (App string "font_awesome_flutter: 11.0.0"; its
   icons are FaIconData, exported as `.data`; vectorSquare isn't in it); google_maps_flutter 2.18.1,
   pdfx 2.11.0, internet_file 1.3.0 as pub resolved them online (estimated as the original's).
15. Behaviour: the widget resize (both sides for a centred widget) and the device sizes are
   measured; the two scroll thresholds (pool doubles PP+0x67f68, PP+0x537c8) can't be read from the
   dumps and the original's code can't be generated on the test page, so they stay estimated.
16. Google Map exported with google_maps_flutter (FFGoogleMap): centre, zoom, map type, the
   original's five map styles (JSON read from the App), interaction, zoom, gestures, location,
   compass, toolbar, traffic. Markers (set from a variable in the original) aren't exported.
17. PDF Viewer exported with pdfx (PdfViewPinch) and internet_file: network or asset file,
   horizontal scroll, a custom proxy URL on the web. The original's default CORS proxy (three
   regional flutterflowcors functions in the App) isn't applied: its URL format isn't known.

The exported project with every action and these widgets passes `dart analyze` with 0 errors after
fetching the new packages.

# Thirteen finishing steps, checked live on the original · 14 November 2026

Captures in evidence/original-screens20261113/round13/ (test project "My App", which the person
allowed to change; every change made there was undone or discarded).

1. Tab Bar (round13/tabbar): Label Padding always shown, Selected | Unselected Color, a full
   "Label Style" block (no Styling or Text Color: the colours are above), "Custom Unselected Label
   Style" **on** for a new Tab Bar (both captures) with its own full "Unselected Label Style"
   (family, weight, size, line height, letter spacing, align, shadows, overflow; exported as
   unselectedLabelStyle overrides), Tab Bar Style dropdown, Color | Weight, Initial Tab Index, Tab
   Bar Position dropdown, Tab Bar Margin **0.0** (was 4, estimated) in all-sides mode with a slider.
2. Switch / Checkbox "… Disable Options" (round13/switch, checkbox, checkboxlisttile, swlt): a
   condition box (red "Unset", opens "Set from Variable · Type: Boolean"), "Preview in UI Builder",
   the disabled colours (Switch: Active, Active Track, Inactive Track, Inactive Thumb; Checkbox:
   Check). Tooltip text from the App: "Turn on to set the disabled condition below. When true, the
   switch / checkbox will not be clickable." Export: onChanged null while the condition holds,
   thumb / track / fill colours through WidgetStateProperty.
3. SwitchListTile (round13/swlt, the real panel this time): Switch Initial Value (ticked), Tile Color
   Secondary Background, Active Thumb Color Alternate | Track Color Primary, Inactive Thumb |
   Inactive Track Color Unset, Content Padding, Border Radius (corners), Dense, Leading, Switch
   Disable Options, then Title (Title Large, Primary Text) and Subtitle (Label Medium, Secondary
   Family, Secondary Text) each with a full text style. CheckboxListTile the same way (Content
   Padding 12 start / end, Border Radius 8, Circular Check, Checkbox Density Dense).
4. Canvas Settings (round13/canvas-settings.png, snapping-on.png): CANVAS (Enable Snapping with
   ↳ Width / ↳ Height **1.0**, Show Resize Bars, Set Canvas Color), PREVIEW (Show Overflows, Adjust
   Text Sizing, Display Language), PROPERTIES PANEL. The light look is not in this menu.
5. Resize: a selected widget with a fixed width / height shows pills on its right / bottom edge
   (#C6DFDE, edge #304342, 8 × 24; round13/image-selected.png); dragging resizes it, both sides for
   a centred widget (image-resized.png: 200 → 273.9), to multiples of the snap values with Enable
   Snapping. Show Resize Bars puts grips (#595F66, 4 × 20, 9 from the screen) right, below and in
   the corner; dragging resizes the screen about its centre and the device becomes "Custom"
   (resize-dragged.png).
6. Light builder (round13/light-editor.png; command "Light Mode" / "Dark Mode" of the search bar,
   and "Light Mode ⌘⇧D" in the project menu, home/project-menu.png): window #F0F2F6, panels
   #FFFFFF, header strips #F5F7F9, lines #E7E9EC, field edges #DDDFE4, text #0C1013, muted
   #50575F, selected row #E9E9FC, errors #BD412C. The rebuild recolours the dark editor's greys to
   these after drawing (light_editor.rs), leaving the app screen as drawn; one preference with the
   dashboard (flutter.__theme_mode__).
7. Tooltip: exported with its tail (Tail Width / Length), bubble colour, radius, elevation, offset,
   direction and timings. The original uses package:aligned_tooltip (App strings), not in the
   offline cache; just_the_tooltip 0.0.12, which it was forked from, is, with the same settings
   (it compiles against the current SDK: target/test-scratch/jtt-check). "Show Tooltip on Focus"
   isn't exported.
8. LanguageSelector flags: with Hide Flags off, each language shows its country's flag emoji
   (emoji_flag_converter's conversion, done inline), Flag Size and Flag & Text Gap. The original's
   language → country table (languageToCountryInfo, blutter 0x2854944) isn't decoded: a locale
   without a country code gets no flag. The editor draws a flag-sized mark.
9. Component parameters (round13/childwidget): cards "Parameter N" ("Child Widget N" for that
   type), Parameter Name, Description, Type, Is List (not for Child Widget), **Required (ticked by
   default)**, "+ Add Parameter", Discard / Save. Required parameters are exported
   `required this.name` (the field stays nullable).
10. Type "Custom Class" (round13/childwidget/custom-class-type.png): Is List, Required, Source and
    Class menus (classes of the project's custom code); exported as `dynamic`.
11. App Details › Package Name: com.mycompany.myapp for "My App" (round13/app-details.png; the App
    holds "com.mycompany."): com.mycompany. + the name's letters and digits in lower case; used as
    Android applicationId / namespace / activity package and shown as Android package name and iOS
    bundle ID.
12. Projects home (round13/home/dashboard.png) was already rebuilt (hero, sidebar with tags,
    pinned, recent); the projects list is now 1056 wide and centred, and the search reads
    "Search in Personal...".
13. Screen checks: canvas selection outline and tag are #3C877E, 1 px (was the purple accent);
    "Platform › Platform Type" (Adaptive / Android) of Switch, SwitchListTile and Slider
    (round13/platform; export .adaptive or Material); Button Disable Options (condition, Preview in
    UI Builder, Disabled Color | Text/Icon Color) and Button Hover Style (Fill | Border Color,
    Text/Icon Color | Elevation) read live (round13/button), no longer estimated.

The exported project with every action and these widgets passes `dart analyze` with 0 errors.

# Phase C: the specialised widgets · 13 November 2026

The settings of 29 specialised widgets are described in src/widget_specs.rs, row by row in the
captures' order with their default values and switch states (read with ocr_sections.py, which
also tells a switch's state from its blue fill), drawn by right.rs (`spec_ui`) and kept in
Props.spec. Comparison against the captures (compare_panels.py → panel_gaps.md): 933 of
1285 labels read off the original are now shown by the rebuild (603 before), the rest being
mostly reading noise or captures that caught another panel.

1. Form fields: PinCode (every row, exported to pin_code_fields with its PinTheme),
   CheckboxGroup (options, Initially Selected, Disable, Item / Label Padding, Checkbox Style,
   label text style), CreditCardForm (obscuring, line spacing, text style, input decoration),
   DropDown multi-select (MenuAnchor with checkable items) and search (DropdownMenu with
   filter), max height, menu elevation, fill; TextField Custom Label / Hint / Error Style.
2. Calendar (FFCalendar month grid: selection single or range, week view, Monday start, row
   height, header, months shown, cell radius, outside days, fixed weeks, navigation, styles;
   week numbers and booked dates are not drawn: estimated) and LanguageSelector (size, colours,
   radius, border, text style; flags not drawn).
3. Media: Audio Player (just_audio), Video Player and video Media Display (video_player + chewie),
   YouTube Player (youtube_player_iframe), WebView (webview_flutter, HTML, forced scrolling).
   PDF Viewer keeps a placeholder with a link: no PDF package is available offline.
4. Maps and places: Static Map exported as the Mapbox Static Images URL (style, location, zoom,
   rotation, tilt, marker colour or URL, size, radius, fit); Google Map's panel is complete but
   its export stays a placeholder (no Google Maps package offline); PlacePicker (button style
   and text); Barcode (1D / 2D types, value, size, colours, text).
5. Animated and interactive: Chart (fl_chart line / bar / pie with the line, chart and styling
   properties), Expandable (ExpansionTile settings), Rive (artboard, animations, fit), Lottie
   (auto animate, loop, frame rate, fit), SwipeableStack (loop, direction, count, scale, angle,
   threshold, offsets), Draggable (typed value), MouseRegion (cursor, opaque), FlippableCard
   (flip on tap, direction, duration), Transform (rotate / scale / translate, implicit animation).
6. Tooltip (background, offset, radius, elevation, wait / show durations; Flutter's Tooltip has no
   tail, so Tail Width / Length aren't exported), RadioButton (selected text style, option
   height / width / spacing, margin, axis, alignment, button position, colours), VerticalDivider
   and StickyHeader captured in the original (a Row in a Card, a ListView in a Stack) and rebuilt.
   SlidableListTile couldn't be captured: the add search doesn't list it.
The exported project with every action and all these widgets (settings changed) passes
`dart analyze` with 0 errors.

# Phase C on a test page: ~70 widgets captured and compared · 13 November 2026

The person allowed changing "My App" in FlutterFlow: a page "ModulesTest" was created there and
about seventy palette widgets added to it (drag-and-drop, then the tree's add button with its
search), each panel captured while scrolling (evidence/original-screens20261113/right/<widget>/;
tools capture-tools/add_popup.sh, add_and_shoot.sh, shoot_panel.sh, probe_popup.sh; ffwin gained
`type` and `drag`). Labels were read with macOS Vision (capture-tools/ocr.swift →
right/panel_labels.json) and compared with the texts the rebuild's panels draw (test
`dump_panel_labels`, compare_panels.py → page-view-deep20261113/panel_gaps.md): 603 of 1298
labels read (OCR noise included) are now shown by the rebuild.

Rebuilt from the captures, with export (dart analyze 0 errors on the fixture) and canvas:
- Name row: three buttons on the 33 widgets that take theme widgets (head_buttons.json), two on
  the others, none on Divider / Spacer / VerticalDivider; Widget Styling on the same 33.
- Image / CircleImage (size, Border Radius, Image Type | Cached via cached_network_image, Show
  Error Image on Failure, Path, Box Fit with the 7 BoxFit values, Image Alignment, Make Expandable,
  Use Hero Animation), IconButton (Button Default Style, Icon Properties, Show Loading Indicator,
  Disable, Button Hover Style; FlutterFlowIconButton extended), Card, Divider (no Padding /
  Alignment / Value Key, Line Style, Indent / End-Indent, Width (Optional)), ProgressBar (shape,
  diameter, thickness, start angle, animation, centre text), Checkbox (colours, radius, circular,
  density), Switch (track and thumb colours), Slider (step, inactive colour, value label, rounding,
  disable), DropDown / RadioButton (Option N, initial option, disable), RatingBar (icon, colours,
  padding, axis, interactive), CountController (limits, icons, colours, text style, padding),
  Badge, Timer (type, format, interval), ToggleIcon (off icon), list tiles, Wrap, GridView, Blur,
  Tooltip, Markdown.
- A shared text block (Theme Text Style … Text Overflow Replacement) for ProgressBar, Badge, Timer,
  CountController, DropDown, RadioButton, Tooltip and the list tiles.
- Defaults of the captures: IconButton arrow_back / radius 8 / Info icon; Divider thickness 2;
  ProgressBar circular 120 with "50%"; Checkbox on; RadioButton 3 options; Badge Title Small,
  elevation 4; CountController Title Large 600.

Still missing (panel_gaps.md): the specialised widgets' own sections (PinCode, Calendar,
CheckboxGroup, AudioPlayer, VideoPlayer, YoutubePlayer, LanguageSelector, CreditCardForm,
GoogleMap, StaticMap, PlacePicker, Chart, Expandable, Rive / Lottie, MediaDisplay, PdfViewer,
WebView, Barcode, ConditionalBuilder, SwipeableStack, Draggable, MouseRegion, FlippableCard,
Transform), TextField's custom label / hint / error styles, DropDown multi-select and search.
StickyHeader, VerticalDivider and SlidableListTile couldn't be added to a Column (not captured).

# Phase C, module by module: Row, Column, ListView, TextField, ChoiceChips, AppBar, dialogs · 13 November 2026

Captures: evidence/original-screens20261113/right/LAYOUT_FIELDS_README.md (row, column, listview,
choicechips, textfield, appbar, component) and ../dialogs. Lucide glyph names come from
lucide_icons_flutter 3.1.14's codepoints.json (the package the original ships); tooltips are App
strings read by hovering.

- Widget Styling and "Save As Theme Widget" only on Button, Text, TextField, Card, Container,
  Icon, ChoiceChips (absent on Row, Column, ListView, AppBar captures).
- Row / Column: segmented Main Axis Size, Main Axis Alignment (Start, Center, End, Space Evenly,
  Space Around, Space Between), Cross Axis Alignment, Scrollable; Items Spacing; Apply to Start
  & End; Start | End Spacing (exported with addToStart / addToEnd, drawn on the canvas); Use
  Intrinsic Height / Width. No Additional Properties section (also on ListView and Text).
- ListView: Axis, Items Spacing, Shrink Wrap, Primary, Reverse, Scroll Physics in its own
  section; "Empty List Widget" (component or image, width / height, centred) exported as a
  Builder returning it for an empty generated list. Generate Dynamic Children only in its tab.
- TextField: untitled Width / Min-Max Lines group; Text Field Properties with Initial Value and
  the Text block; Label, Hint, Input Decoration (border type, filled, focus / error / hover
  colours, width, radius, content padding, dense) and Icon Properties; Password Field first in
  Additional Properties. Exported. Not reproduced: Custom Label / Hint / Error Style, Enabled,
  Show Clear Field Icon, Autocomplete, Auto Fill Hint, Update Page On …, Mask, Filter, Hide Max
  Length Counter, per-corner radius.
- ChoiceChips: Define Options, Layout, Disable, Selected / Unselected Chip Style; exported with an
  extended ChipStyle (icon colour and size, elevation, border, radius, label padding) and
  FlutterFlowChoiceChips (row spacing, multiselect, require selection, initial option, wrap
  alignment, disabled). Not reproduced: per-option icons, the Text Style folds.
- AppBar: Background Color, Elevation, Show Default Button, Default Button Color, Layout
  Properties (AppBar Height → PreferredSize, Toolbar Height), Title Properties. Not reproduced:
  Collapsible, Add Bottom Section, Use Flexible Space, Add Background Widget.
- Right-panel controls: 32-high dropdowns with a chevron, switch rows 40 apart, unset colours read
  "Unset" without ×, empty optional number fields.
- "+" menu: Add Page / Add Component › Create Blank …, Use Template, Generate with Designer and
  Import from Figma (both disabled offline); Add Custom Code › Add Function, Add Action, Add
  Widget, Add Code File (disabled). New Page / New Component dialog with name (required),
  description (optional), Cancel and Create Page / Create Component; components keep their
  description.
- Labels against the App strings: 270 right-panel labels, 249 verbatim (labels_vs_original.md).
- The exported project with every action plus these settings passes `dart analyze` with 0 errors.

# Phase C, module by module: Icon, panel head, label check · 13 November 2026

Captures: evidence/original-screens20261113/right/icon (README.md), rebuild in ../icon-rebuild.

- Section order of every widget panel, as the Button, Text, Container and Icon captures: Widget
  Styling, Visibility, Expansion, Padding, Alignment, Value Key, then the widget's own sections,
  then Additional Properties and Additional Flutter Properties (the Button keeps an outer Padding).
- Panel head: a bordered 32-high name field (#111215, edge #262C32) and, for a widget, three
  buttons 38 apart: Convert to Component (Lucide e242), Save as Template (e207, saved to
  widget-templates.json beside the projects and listed under the palette's Templates), Save As
  Theme Widget (e59f); tooltips are the App strings. Tab bar 32 high (#1C2026, chosen #111215).
- Widget Styling on every widget. Fields in the right panel take the panel colour with a 1-point
  edge #333C43. Responsive: 32-point filled buttons (#262E35) with Lucide smartphone, tablet,
  tablet-smartphone, monitor. Opacity: white knob (radius 7), unboxed bind glyph. "+ Add Animated
  …" in the regular weight. Decimal values show one decimal ("24.0").
- Icon Properties: Icon (picker button 132 × 30, glyph + name), Icon Size (bindable) | Icon Color.
- Icon picker (src/icon_picker.rs), shared by Icon, Toggle Icon, Icon Button and Button: 400 × 440
  pop-up 19 left of the button, "Search icons", Material / Font Awesome / Custom, 8 columns of 40
  with 8 gaps. Material: the 100 common icons read off the capture, then all 8,825 Material icons in
  Material-name order with filled / sharp / rounded / outlined. Font Awesome: 1,552 Solid and
  Regular icons of font_awesome_flutter 10.7.0 (fonts SIL OFL, copied with their licence);
  brand logos left out; the original lists Font Awesome 5 names with brands (not reproduced).
  Custom: the theme's custom icons, or the empty state with "+ Add icons" (opens Theme › Custom
  icons). Export: FontAwesomeIcons.<name> with the package import and `font_awesome_flutter:
  ^10.7.0` (version estimated), custom icons as IconData(code, fontFamily). The exported project
  with every action plus these icons passes `dart analyze` with 0 errors.
- Additional Flutter Properties: the capture's code box (teal constructor, "...", numbered
  highlighted lines, ")") and its note.
- Labels checked against the App's strings (labels_vs_original.py / .md): 242 right-panel labels,
  220 found verbatim; 16 renamed to the original's (Button Size, Icon Size, Chart Type, Gradient To,
  Step Size, Hint Text, Initial Count, Initial Value, Child Aspect Ratio, Cross Axis Count, Aspect
  Ratio, Background Color, Asset Image, Path, Main Axis Alignment, Cross Axis Alignment); 22 left
  for want of a match (some, like Page Parameters, are on the captures but not stored as text).
- The original was in use by its owner during this pass (it moved to AndroidManifest.xml, then
  MainActivity.kt), so no other module and no dialog was captured; nothing there was touched.

# Phase C, module by module: Container · 13 November 2026

The original's Container panel (evidence/original-screens20261113/right/container, README.md):
Container Properties ⓘ with shape (rectangle / circle), Width / Height (PX %, ∞), Fill / Border
Color, Border Radius (slider + field), Border Width / Elevation, Border Style (Solid), Border
Sides (top, right, bottom, left), Min W / Min H, Max W / Max H, Clip Content; Box Shadow;
Gradient; Background Image ›; Child (Child Alignment X / Y + grid); Implicit Animated; Safe Area.
The rebuild's Container section follows it (Card keeps its own short section). New settings in
Props.container (ContainerExtras) are exported: BoxConstraints, clipBehavior, per-side Border,
BoxShape.circle, DecorationImage, AnimatedContainer (100 ms, easeInOut: estimated), SafeArea; a
box shadow with no elevation uses elevation 2 (estimated). Dashed and dotted border styles are
kept but not exported (Flutter's Border has no dashes). The exported project with every action
still passes `dart analyze` with 0 errors; the new options aren't in that fixture.

# Phase C, module by module: Text · 13 November 2026

The original's Text panel (evidence/original-screens20261113/right/text/t-top.png, t-0.png):
Widget Styling, Text (bind, translate), Visibility, Expansion, Padding, Alignment, then Text
Properties: Theme Text Style, Font Family ("Primary Family"), Font Weight ("600 - Semi Bold") |
Styling (italic, underline, strikethrough), Font Size | Text Color, Line Height | Letter Spacing,
Text Align (left, center, right, justify) | Max Lines, Shadows ("+ Add Shadow"), Auto Size, Text
Overflow Replacement ("Unspecified"), Selectable; Gradient (bold, switch); Animate Changes.
The rebuild's Text section follows that order with the same controls: switches on the right of
their label, numbers in outlined boxes empty when unset, Lucide glyphs italic e0fb, underline
e19a, strikethrough e177, align left e185 / center e182 / right e183 / justify e184.
TextAlignment gains Justify (TextAlign.justify); family, weight, strikethrough, line height,
letter spacing and shadows are exported in the Text's style override (shared with the Button,
Props.button). The exported project still passes `dart analyze` with 0 errors.
Not yet: the canvas doesn't draw weight, spacing, line height or shadows; the Text field sits in
Text Properties rather than above Visibility. *(18 November: the exact canvas draws them with SkParagraph.)*

# Phase C, module by module: Button · 13 November 2026

The original's Button panel was read setting by setting (evidence/original-screens20261113/right/
button, README.md there) and the rebuild's Button sections follow it:
- **Button Text** (was "Button Properties"): Text, Theme Text Style, Font Family, Font Weight
  ("400 - Normal"), Styling (italic, underline, strikethrough), Font Size, Text Color, Line
  Height, Letter Spacing, Shadows ("+ Add Shadow"), Text Overflow Replacement ("Unspecified").
- **Button Default Style**: Width (∞ = fill), Height, Fill Color, Elevation, Border Color, Border
  Width, Border Radius (slider + field), Button Padding (box editor), Show Loading Indicator (on).
- **Button Disable Options** and **Button Hover Style** switches (off); their contents weren't
  captured (turning them on would change the user's project): disabled and hover colours are
  estimated.
- **Icon Properties**: Icon ("+ Add" / ×), Icon Size (20.0 default in the capture), Icon Color,
  Icon Position (Leading / Trailing), Icon Padding.
- New settings are kept in Props.button and exported: TextStyle override(fontFamily, fontWeight,
  letterSpacing, lineHeight, shadows, decoration), FFButtonOptions(iconColor, iconPadding,
  iconAlignment, disabledColor, disabledTextColor, hoverColor, hoverTextColor), and
  FFButtonWidget(showLoadingIndicator) with a spinner while the action runs. The exported project
  with every action passes `dart analyze` with 0 errors.
- Not yet: the canvas doesn't draw the new text styling (weight, spacing, shadows) or a trailing
  icon; the Button's outer Padding section shares the inner padding as before. *(18 November: the exact canvas
  builds the Button from its exported FFButtonWidget, text style and icons included.)*

# Screen-by-screen comparison, round 6: the right panel · 13 November 2026

Captured in the original by selection and tab clicks only (31-editor-now.png with a Button,
33-scaffold.png with the page, right/page-*.png for each page tab):
- **Tabs**: NewFFIcons pencil-ruler e924 (Properties), e906 (Actions), e902 (Backend Query), Lucide
  play e13c (Animations), e938 (State Management, pages) or e961 (Documentation, widgets). The page
  has an Animations tab that says "Animations not allowed for Scaffold" and a State Management tab
  ("Local Page State Variables", "No state variables yet. Add a field to store values on this
  page.", "+ Add Field"); it has no Documentation tab.
- **Visibility** (pages and widgets) is an open section: widgets show Conditional (switch; on:
  "Show only if"), Responsive (four 32×32 outlined device buttons on the right), then Opacity
  with the bind glyph (NewFFIcons e986), an accent slider with a round knob and a 95-wide value
  field ("1.0"), and "+ Add Animated Opacity" (only for values set from variables). The page's
  older folded "Visibility 100% ⌄" row (from tour videos) was replaced.
- **Expansion** row for children of rows and columns: Flex and three modes (default, Flexible,
  Expanded); Flexible is new (Props.flexible, exported as Flexible(flex: n, child: …)).
- **Padding**: each-side / all-sides toggle, spacing-token hexagon, reset, a box with T, L, R, B
  fields (each side by default), "+ Add Animated Padding". **Alignment**: X and Y fields (empty
  when centred), reset, a 3×3 dot grid, "+ Add Animated Alignment". Animated padding and
  alignment aren't modelled: their buttons are shown disabled (estimated).
- Colour fields are 132-wide chips ("Primary B… ×"); "Additional Flutter Properties" and "Value
  Key" start folded.
- Review aids: --select-kind <Kind> and --prop-query <text> for screenshots.
- Not done yet: the name row's three widget buttons (their actions change the project, so they
  weren't clicked), "Widget Styling / Theme Style Unset", each widget's own section (e.g. "Button
  Text") control by control.

# Screen-by-screen comparison, round 5: the canvas device menu · 13 November 2026

The original's device menu ("Pixel 9 ⌄" on the canvas toolbar) was opened and scrolled without
choosing anything (theme/20-devices.png, theme/devices/d-*.png, theme/devices.json): a focused
"Search devices..." field, "Frequently used" (the user's recent devices, each with a tick when
current and × to forget it), then Phones (25), Foldables (6), Tablets (18) and Desktop (11), each
row an icon, the name and "year · width × height" in physical pixels (Desktop rows have no year),
and "Custom size (px)" with the logical width and height of the current device (Pixel 9: 411 ×
923) and Apply. The rebuild lists the same 60 devices (screen::DEVICE_MENU), keeps its first nine
devices in place for saved selections (two renamed as in the menu: "iPad Air (4th gen)",
"Macbook Pro/Air 13\"") and adds a custom size (FlowApp::custom_device). Logical sizes other than
Pixel 9's are the physical pixels over the maker's pixel ratio (estimated); Pixel 10 and Pixel 11
Pro changed to 411 × 923 and 427 × 952.

# Screen-by-screen comparison, round 4: the Theme panel · 13 November 2026

Captured in the original by navigation only (evidence/original-screens20261113/theme): the panel,
"Start from..." and its "Preview Theme Colors" dialog (Edit and Explore tabs, cancelled without
saving), Spacing, Corner radius, Shadows and every "Design system & app theme" flyout.
- **Colour profile**: screencapture tags its PNGs with the display profile (LC49G95T); raw pixels
  are display values (the accent #4b39ef reads #4136e6). capture-tools/srgb.py and to_srgb.py
  convert to sRGB (within 1 of the app's colours). The home palette and the settings colours
  sampled earlier were converted: background #111215, surface #16191d, border #262c32, text
  #f4f6f8, muted #9ba6af; switch on #4b39ef (the accent), off #333b44, card edge #262b34, field edge
  #252a30.
- **Panel** (src/theme.rs): "Theme", "Search theme" (search glyph), "Start from..." (sparkles e412,
  "Start from" 0x4296da0) with "Explore theme presets" 0x3e81b10, "Import from Coolors" 0x41b95a0
  and "Extract from image"; Fonts (Primary / Secondary, 157-wide pickers, rows 36 apart); Colors
  (sun = edit dark colours, +, Dark mode switch = dark mode supported; Brand, Text & surfaces open,
  Accents and Status folded with colour dots and counts, Custom); Typography (device and crown
  "Responsive typography." 0x417feb0; rows "Display Large … Inter Tight · 64", 32 apart, bold for
  heading styles); Custom fonts 0x3de5ba0 / Custom icons 0x3f820e0 rows; Spacing 5, Corner radius 4,
  Shadows 4, Theme widgets 0x3f8f270 with +, "Design system & app theme" 0x40dd010.
- **Defaults read on the captures**: Spacing xs 4, sm 8, md 16, lg 24, xl 32; Corner radius sm 8,
  md 16, lg 24, full 9999; Shadows sm y 1 blur 3, md y 3 blur 6, lg y 8 blur 15, xl y 16 blur 25;
  Breakpoints Mobile up to 479, Tablet up to 767, Tablet (landscape) up to 991, Desktop everything
  wider (was 600 / 900 / 1200 in the rebuild); Semantic colours Success #249689, Error #ff5963,
  Warning #f9cf58 (was #f4c649), Info #ffffff, in that order; Accents #4c4b39ef, #4d39d2c0,
  #4dee8b60, #ccffffff; Loading indicator Circular, Primary, 50.
- **Flyouts**: Design library ("Use a design system library to share one theme across projects…",
  "No design system libraries are available to this project yet."), Breakpoints, Loading
  indicator (type, colour, size, preview), Scrollbar (thumb colour, thickness, border radius, min
  thumb length, main / cross axis margins, three switches), Pull to refresh (colour, background,
  stroke width), Date & time picker ("Use legacy date/time picker"), Material theme ("Use Material
  3 theme"). Connect Figma opens the documentation (the Figma link needs an account).
- **Presets** (src/theme_presets.rs, read with capture-tools/presets_vote.py in sRGB): Purple
  Tones (Outfit / Plus Jakarta Sans), Modern Business (Readex Pro / Inter), Modern & Bold (Inter /
  Readex Pro), Sleek & Cool (Urbanist / Manrope), Techy Simple (Sora / Inter), Classic & Elegant
  (Urbanist / Plus Jakarta Sans), Professional & Refined (Readex Pro / Inter), Funky Futuristic
  (Plus Jakarta Sans / Space Grotesk), Tech Future (Outfit / Manrope), Tech AI (Readex Pro / Inter),
  each with eight light colours. Estimated: the presets' dark colours and accents (not captured),
  how Coolors and extracted colours fill the roles (Primary, Secondary, Tertiary, Alternate in
  order), "Find Common Colors" (colours used on the pages that aren't theme colours).

# Screen-by-screen comparison, round 3: the content of every settings page · 13 November 2026

The 31 other settings pages were laid side by side with the original's captures
(evidence/original-screens20261113/settings vs settings-rebuild2, measured with
capture-tools/rows.py and bbox.py) and rebuilt with shared pieces in src/settings_ui.rs:
- **Page**: no inner panel (the settings card is the panel); title cap top 81, left 409 in a
  1462-wide window; subtitle 28 below the title; 11 from the subtitle to the first block.
- **Cards**: fill 0x15181b, edge 0x23262d, radius 12, 24 inside, title cap 20 below the top,
  subtitle 24 below the title, 33 from the subtitle to a field label, 18 between cards; folded
  cards ("Title ›") 50 high. Fields: label centre 14 above a 30-high field, 71 from one label to
  the next, edge 0x22252a.
- **Switches**: 30×17, on 0x4136e6, off 0x2e333b (sampled on Platforms); left of their labels, 8
  apart with a 14 label inside cards, 12 apart with a muted 13 label for a page's "Enable …" row,
  34 below the subtitle.
- **Pages**: Platforms (Target Platforms card, MOBILE / WEB / DESKTOP, columns 327 apart, alpha
  triangles, folded Advanced Android / iOS Settings); Permissions (table card, rows 52 apart,
  message field at 256, 650 wide, "Enter a permission message", "+ Add Permission"); Project
  Dependencies ("Dependencies are up to date", underlined tabs, "+ Add Library"); Dev
  Environments (plan line, Environments with radio cards, Environment Values with the
  environment badge); Mobile Deployment (Deployment Source ›, Version, App Store / Google Play
  Store with Tutorial, Docs and Deploy buttons, App Store Connect / Google Play Console cards
  with "Not set up", Privacy Manifest "No APIs declared", Deployment History, Advanced Settings);
  Web Deployment ("Enable web support before publishing." 0x3df9820 + "Open platform settings"
  0x4375410, Site, Branding with asset pickers and colour, Options in three columns, Build with
  "CORS Proxy for Images (Optional)", "Import Emoji Library" 0x4312da0, "Bundle CanvasKit for
  Offline Use", "Use WASM (beta)" 0x42b2eb0); Publish as Library (New Version with Version *,
  refresh, Description 70 high, "Commit Changes and Publish"; Library Values empty state);
  Firebase ("Create a new project or connect an existing one" 0x3ca8c60, "Sign in with Google to
  create a Firebase project or pick one you already have." 0x3fd3de0, setup wizard, rows Advanced
  Settings / Remote Config / Crashlytics / App Check / Performance Monitoring 42 apart);
  Supabase (Connection card, "Supabase OAuth" / "Self-hosted" tabs); Dynamic Links (Setup with
  the "Add-on" mark, Links and Analytics "Dynamic Links is off" 0x3f13900 with 0x415f1d0 /
  0x3f2db60); GitHub (Repository card with Connect, Advanced Settings with Run "dart fix");
  Google Maps (API Keys card, "Google Cloud keys that load maps on each platform."); Algolia
  without Firestore collections ("No Collections Created" 0x3eb9f90, "Configure Firestore");
  the payment and integration "Enable …" rows (Razorpay "Enable Razorpay payments" 0x3eed9a0,
  RevenueCat 0x4210440, SQLite 0x3dc9110, Mux 0x3dfc8b0, AdMob 0x40d0f10); Collaboration (Plan
  Sharing Settings, Read-Only Access, Access control and activity with the users table);
  Languages (App languages chips, Add a language, Primary / Display Language, Translations with
  Translate All, Persist Selection, PAGES AND COMPONENTS with Page / Component badges); App
  Assets (Splash, Launcher Icon, Android Adaptive Icon, Error Image with "Select asset"); Nav Bar &
  App Bar (Show Nav Bar, App Bar types with previews, STYLE / ICON / TEXT); Walkthroughs.
- Lucide codes identified on rendered sheets: key e0fd, shield-check e1ff, history e1f5, rocket
  e286, bug e20c, gauge e4e1, wand e246, crown e1d6, database e0ad, variable e473, line chart e2a5,
  upload e19e, image e0f6, user-plus e1a2, settings e154, languages e0fe, check e06c, arrow-left
  e048.
- Not copied: the Google, Apple and Play logos, the Walkthroughs illustration (a plain placeholder
  of the same size). Account data shown as the original's layout but local: the plan line
  ("1 of 2 Development Environments"), the users table (this computer's user, collaborators kept
  with the project). Contents revealed after a choice that wasn't captured (splash options once an
  image is picked, a nav bar once shown, the padlock of a language chip) are estimated.

# Screen-by-screen comparison, round 2: App Settings · 13 November 2026

All 32 settings sections of the original were captured (evidence/original-screens20261113/settings,
43-settings-tall, 44-settings-nav-bottom) by clicking only their list entries.
- **Section list**: "App Settings", a bordered "Search App Settings..." with a search glyph, groups
  GENERAL, PROJECT SETUP, APP SETTINGS, DYNAMIC LINKS, IN APP PURCHASES & SUBSCRIPTIONS, INTEGRATIONS,
  each with a chevron that folds it; rows 34 apart. "Dev Environments" (was "Dev Environment");
  Supabase is the first INTEGRATIONS entry (Supabase, SQLite, GitHub, Algolia, Google Analytics,
  Google Maps, AdMob, Mux Livestream, OneSignal). The rebuild keeps Gemini and AI Skills, which the
  App defines (settingsTabData 0xfc1d3c lists AI Skills) but this account's list doesn't show.
- **Headers** (src/settings_header.rs, used by every settings module): the title (bold 20), outlined
  "Tutorial" (play) / "Docs" (book) chips as the original shows them per page (Permissions: "iOS
  Guidelines", "Play Store Guidelines"), and the subtitle as captured, e.g. App Details "Edit the
  metadata and settings for your project.", Collaboration "Manage who has access to this project.",
  Firebase "Manage your Firebase project configurations.", Project Dependencies "Projects can depend
  on Flutter & Dart packages or other FlutterFlow Studio projects.", Push Notifications "… Setup only
  takes a few steps.", Dynamic Links Setup "Links that open a page in your app, or fall back to your
  web app or app store. Replaces Firebase Dynamic Links.", Stripe "… Supports cards, Google Pay, and
  Apple Pay.", Braintree "Accept payments with Braintree and PayPal, including cards, Google Pay, and
  Apple Pay.", Razorpay "… Available to Indian businesses only.", SQLite "Store data on the device so
  your app works offline.", GitHub "Push this project's code to a GitHub repository. Requires the
  FlutterFlow GitHub App.", Google Analytics "Track user events. Turn on Analytics in Firebase
  first.", Mux "Stream live video with the MuxBroadcast widget." (settingsTabData 0xfc1d3c holds
  older wordings used by search; the pages show these). Tutorial video links aren't in the App:
  the chips show a tooltip.
- **App Details** (captures 40, 41, 43): Project Name * (327) and Project Description side by side;
  rules between sections; App Names (Package Name *, Display Name, "Use different names per
  platform"); "Pinned FlutterFlow Studio Version ⌄" + Docs, "Pin project to specific version" list
  "Latest Version (Unpinned)" and "Upgrading a pinned project can break things. Reverting discards
  edits made after the upgrade."; Initial Page; Download Settings; "Routing & Deep Linking ⌄" +
  Tutorial with Override Default Transition, Enable Route Observers, "Links that open your app on
  the right page, and fall back to the store or your web app when it is not installed.", "Set up
  Dynamic Links" (link glyph), URL Scheme scheme :// host (229 each, hints myapp / myapp.com), a
  folded "Advanced Route Settings" box; Display Settings (two scaling factors, Persist Text Scaling
  Factor, Enable Text Selection); "UI Settings" folded. Switches sit left of their labels. Rows
  within ~5 points of the original.
- Open: the original's default package name is "com.mycompany." + the name (App string at
  PP+0x65c0; "My App" → com.mycompany.myapp). The rebuild still derives "my_app", because the export
  uses the package name as the Dart package name; changing it needs the pubspec name split out.
  Contents of "Advanced Route Settings" and "UI Settings" weren't captured (estimated).

# Screen-by-screen comparison with the running original, round 1 · 13 November 2026

Captures of the original's own window (evidence/original-screens20261113, taken with
evidence/capture-tools/ffwin.swift: window-only screencapture, clicks at window points) next to the
rebuild at the same size (`--window-size 1440x868 --screenshot …`; `--dashboard-page` picks a home
page). Rows compared with capture-tools/rows.py, colours with sample.py, glyphs by rendering the
App's own fonts (NewFFIcons.ttf in the rebuild is byte-identical to the App's).
- **Projects home** (01-home; DashboardV2Shell, ProjectsSidebar 0x215b4f8, CreationHero 0x2149fac,
  composer 0x214a4b8, card 0x2152494): rebuilt in src/dashboard.rs. Sidebar 256 wide (divider
  #23282c), team row 71, nav rows 32 high 36 apart from 131 (selected #1b1e22), TAGS 304 with a
  32-point add button, Add a tag 344, PINNED 406 / "No pinned projects yet", RECENT 504 with rows 30
  apart (3 shown), local card and the person at the bottom. Main: help / appearance / bell 36 apart
  at the top right; "What should we build?" centre 130; composer 680 × 120 (radius 20, padding 20,
  "Describe the app you want to build...", "App idea examples" with "Try one of these", send circle
  "Start building from prompt"); "Start from a template" / "Start blank" at 327; "Projects" + count
  at 447, "Search projects..." 317 wide, grid / list toggle 66; rule at 475; cards 3 per row, 150
  high, 16 apart from 492 (icon 36 at 17,17; name 65,26; meta 65,45; rule 104; owner avatar and
  "Personal" at 123). Colours: background #121315, cards #16181b, borders #23272c, text #f3f5f7,
  muted #929ba5. Icons (Lucide code points from the App's IconData): grid e0ff, sliders e245,
  template e207, book e05f, plus e13d, pin e259, clock e087, sun e178 / moon e11e, bell e059,
  headphones e0f1, file e0c0, lightbulb e1c2, arrow-up e04a, search e151, list e106, user e19f.
  Example prompts: the App's "A music streaming app inspired by Spotify", "A language learning
  flashcard app", "A restaurant reservation app", "A real estate listing app like Zillow", "A local
  events discovery app". Teams, plans, the marketplace and the Changelog are online.
  Similarity (web_pixels_compare, common area): layout 81 % → 97 %, detail 62 % → 88 %.
- **Templates / Resources** (02, 03): titles at 110, subtitles 144; Resources tabs at 198 with the
  rule at 218, LEARN 251, cards from 272 and 520; Templates "Search templates..." at 193 and
  "Starter apps" at 294 with 284 × 236 cards from 316 (the rebuild's own templates). Rows within 2.
- **Editor** (10, 30, rail 11..24): the rail has the original's 14 tabs (no Custom Code tab, reached
  from the explorer), 37 apart, with its tooltips (Storyboard (Tab+4) … App Events); no "N widgets ·
  N page elements" line in the palette; Widget Tree header lock, separate / stack, collapsed /
  expanded left to right; "Add a child to this widget" on every row that can take one, glyph
  NewFFIcons e959 (closure 0x1c2eab0; e9b1 / e9b2 are other markers); Flutter / Android / iOS start
  folded; the canvas toolbar centred 22 below the canvas top; Canvas Settings a round 36 button 31
  from the canvas edge with the sliders icon; Data Types | Enums share the width; Cloud Functions,
  Agents and App Events have a documentation button left of "+".
- Not known: the coloured FlutterFlow logo button left of "<>" in the top bar (synthetic hover shows
  no tooltip). Opening the Test Mode tab starts a test session (seen: "Starting your app"; it was
  ended with "End session").

# Dashboard project cards: "Edited 5h ago by you" · 13 November 2026

The live capture of the original (evidence/capture-test-20261113/original-window.png) shows cards
reading "Edited 5h ago by you"; read with `native_function_pseudocode`:
- formatRelativeTimestamp **0x28996d4** (ev_348027fd…): diff = now − edited in microseconds;
  minutes = diff / 60 000 000 (0x3938700): < 1 → "just now", < 60 → "<m>m ago"; hours = diff /
  3 600 000 000 (0xd693a400) < 24 → "<h>h ago"; days = diff / 86 400 000 000 (PP+0xe358) < 7 →
  "<d>d ago"; days < 30 → "<days ~/ 7>w ago"; days < 365 (0x16d) → "<days ~/ 30>mo ago"; else
  "<days ~/ 365>y ago".
- projectMetaLine **0x28995a4** (ev_c5ba70cf…): scope "shared" (ProjectScope PP+0xbf688) with an
  owner name → "From <owner>"; else "Edited <time>" + " by " + ("you" when the current user edited
  it, else the editor's name), or "Edited <time>" without a name.
Rebuilt: `app::format_relative_timestamp` and `project_meta_line` on the grid and list cards (local
projects are always the person's own: "by you"). It replaces "Edited N min / h / days ago". Version
history keeps its own wording (another function). Test: `project_ages_follow_format_relative_timestamp`.

# Overflow band and Canvas Settings, read with native_function_pseudocode · 13 November 2026

The App compiles Flutter's DebugOverflowIndicatorMixin, so its values come from the App itself:
- _calculateOverflowRegions **0xfeacc0** (ev_2a7b2fa8…): the marker is the last tenth of the box
  (PP+0x4978 = 0x3fb999999999999a = 0.1, PP+0x4930 = 0.9 for its start); labels "LEFT / RIGHT / TOP /
  BOTTOM OVERFLOWED BY " + _formatPixels + " PIXELS" (PP+0x1b2a10…0x1b2a50); the bottom label at the
  marker's bottom centre minus Offset(0, 8.5) (PP+0x1b2a58), the right one at its right centre minus
  Offset(8.5, 0) (PP+0x1b2a20) turned by pi/2 (PP+0x9bdd0; left: -pi/2).
- _formatPixels **0xfe9bf0** (ev_ced4c766…): value > 10 → toStringAsFixed(0); > 1 →
  toStringAsFixed(1); else toStringAsPrecision(3).
- _indicatorPaint **0xfeb4ec** (ev_0d826a26…): linear gradient from (0, 0) to Offset(10, 10)
  (PP+0x1b2a78), colours [0xBF000000, 0xBFFFFF00, 0xBFFFFF00, 0xBF000000] (PP+0x1b2a68 / 0x1b2a70),
  repeated; the two stops are boxed doubles (0.25 / 0.75 estimated).
- paintOverflowIndicator **0xfe8c7c** (ev_e5bf97b2…): each region's rect with the indicator paint,
  then the label centred (−width / 2) over a white box (_labelBackgroundPaint 0xfeb48c: Color(1, 1,
  1, 1)); text style Obj!TextStyle@a1ce0: colour 0xFF900000, weight 800 (0x320); its size is a boxed
  double (7.5 estimated; 8.5 = size + padding in Flutter's source).
- _buildTextScalerSlider **0x1e72a00** (ev_3258be0d…): the value is a step 0…6 named 6 "Biggest", 5
  "Bigger", 4 "Big", 3 "Default", 2 "Small", 1 "Smaller", 0 "Smallest" (PP+0x15efb0…0x15efd8,
  PP+0xcc030); the slider is 116 wide (PP+0x4828), 28 high, 6 divisions, max 6. The factor of each step
  is a ConstMap (PP+0x1310c8, read by closure 0x2807d6c into DevicePreviewPrefs.textLinearScaleFactor
  0x2807c78); its doubles aren't in the dumps, so the factors stay estimated.
- _buildCanvasColorRow **0x1e7129c**: CanvasSettingsLabelWithTooltip "Set Canvas Color" / "Change the
  background color of the canvas." (was "Canvas Color", estimated).
- _buildSnapDimensionsSection 0x1e71608 / _buildDimensionRow 0x1e718a4: "Width" / "Height" number
  fields ("[0-9]"), defaults from the preferences (not constants; 8 stays estimated).
- isPasswordIconKeyboardFocusConfigAvailable **0x480ca4** (ev_3113a856…): false unless the node is a
  Text Field and its text-field flag 3 is on; then true when the node's "Allow Keyboard Traversal"
  value is unset (hasField false), else that value. The rebuild's default is now on.
- _nodeMissingSemanticLabel **0x13fa4ac** (ev_a5839c03…): false unless the project setting is on;
  false for [Button, IconButton]; false unless one of the node's actions passes the trigger test
  (closure PP+0x994e0); else !nodeHasAnnotations (0x1fa700). Matches the rebuild's rule.
Rebuilt: the band is exactly the last tenth, the stripes follow the (10, 10) gradient, the label is
8.5 from the edge on a white box (rotated for a right overflow) with _formatPixels' rule; "Set Canvas
Color" with its tooltip; the slider 116 wide. Tests: `overflow_pixels_follow_format_pixels`,
`canvas_settings_show_overflows_and_scale_text`.

# Canvas Settings, Share Project, Widget Tree icons, title bar, password icon, radio focus · 13 November 2026

- **Canvas Settings** (WorkspaceOptionsBar closure **0x1fa5de8**: tooltip "Canvas Settings", NewFFIcons
  0xe9c1; CanvasSettingsMenuWidgetState.build **0x1e6f4e8**, modern layout): "Preview" → "Adjust Text
  Sizing" ("Preview the app with different text scale settings.", 0x1e73218) and "Scale:" with
  Smallest, Smaller, Small, Default, Big, Bigger, Biggest (0x1e72a00; factors 0.8 to 1.5 estimated);
  "Canvas" → "Enable Snapping" (Width / Height) and "Show Resize Bars" (greyed out: the rebuild's
  canvas has no drag-resizing yet), a canvas colour row (label "Canvas Color" estimated), "Show
  Overflows" ("Whether to show overflow errors as they will appear in Test Mode.", 0x1e710e0: Flutter's
  black and yellow band, "BOTTOM/RIGHT OVERFLOWED BY n PIXELS"); "Properties panel" → "Keep Common
  Properties Collapsed" (Visibility, Padding, Alignment start folded, 0x1e70fac); "Platform Settings"
  → "Set Builder to Light Mode ⌘⇧D" (greyed out: the editor has only its dark look *(since 14 November the builder
  has its light look, « Light Mode » ⌘⇧D in the search bar's commands)*). The legacy
  "Device Preview Settings" rows (safe area, keyboard, bezel, system UI) are the canvas pill.
- **↗ = Share Project** (NavBarState closure **0x1cb964c**, NewFFIcons 0xe999) opening
  ShareProjectDialog (**0x1d5362c**: "Let others view and clone this project.", Make public / Make
  private, the public share URL). Public sharing is online: "Make public" stays greyed out.
- **Widget Tree** (WidgetTreeState.build **0x14aa1d4**): title icon NewFFIcons 0xe904; header icons in
  Lucide: scroll lock 0xe10b / 0xe10c (same tooltips), "Separate Pages and Widget Tree Views" 0xe3b7 /
  "Stack Pages and Widget Tree Views" 0xe439, "Collapsed View" 0xe694 / "Expanded View" 0xe696 (which
  state shows which is inferred). Rows (WidgetTreeItemWidgetState **0x1c28bc4**): "Add a child to this
  widget" (NewFFIcons 0xe9b1, 0xe9b2 hovered) opening a widget list, or "Cannot add child to widget
  that is not visible". The rebuild's own move-up/down header buttons and "‹ File Explorer" are gone.
- **Set from variable** icon (BuilderV2SetFromVariableIcon **0x2540858**, _glyph **0x2540948**):
  NewFFIcons 0xe986, tooltip "Set from variable".
- **macOS title bar**: the window buttons are centred in the 48-point band (0x100009f10), the editor
  top bar's own height, so the editor no longer adds a band above it: the top bar starts after the
  buttons, its background drags the window and a double click follows AppleActionOnDoubleClick
  (0x100006f64). The dashboard keeps the separate band.
- **Password field eye icon** (decorationFromProp **0x47f494**): "Toggle Hide Password Icon" gives
  `obscureText: !<visible>` and `suffixIcon: InkWell(onTap: … safeSetState(() => v = !v) …, focusNode:
  …skipTraversal = !(<Allow Keyboard Traversal>), child: Icon(v ? Icons.visibility_outlined :
  Icons.visibility_off_outlined, …))`; with the icon's focus border (0x480c24, 0x480ca4)
  `FFFocusIndicator(onTap: …, <border>, child: Icon(…))` (0x4805f8). Panel: "Show Border on Focus
  (Password Visibility Icon)" with its own help. The rebuild names the focus node inline
  (`FocusNode(skipTraversal: …)`).
- **Radio Button focus border** (RadioButtonCodeGen **0x46ca64** → generateFocusBorderProps
  **0x1fb7e4** with borderPropName "focusBorder", radiusPropName "focusBorderRadius",
  paddingPropName "focusBorderPadding"; `showBorderAroundRadioButtonAndText: false,` when "Add border
  to text" is off — "If true, the focus border will wrap both the radio button and its text label.").
  Our FlutterFlowRadioButton takes those parameters.
- **Add Warnings for Semantic Widgets** ("Project Settings" in the annotations panel, 0x2782b98, an
  app setting): with it on, a widget other than Button / IconButton with an On Tap or On Long Press
  action and no semantic label (_nodeMissingSemanticLabel **0x13fa4ac**) gets the warning "<name> has
  an action set but does not have a semantic label, which means accessibility settings will not
  properly work with this widget." (**0x13fa3c8**).
- Not done: the Tooltip focus border (TooltipCodeGen **0x48baf0** wraps AlignedTooltip in
  `FFFocusableActionDetector(onShowFocusHighlight: … showTooltip / hideTooltip …)`; the rebuild still
  exports a plain Flutter Tooltip, which must change first). Live captures of the original: macOS
  refused Screen Recording and Accessibility (unk_08b6d16fd0f3fd03).
Tests: `canvas_settings_show_overflows_and_scale_text`, `password_icon_follows_the_original`,
`radio_focus_border_follows_the_original`, `semantic_widget_warnings_follow_the_original`; T2 0 errors.

# User space: avatar menu, Account, Billing · 26 November 2026

- Menu (captures `espace-utilisateur/00-menu` and `01-theme-clair`): 262 px, opened above the avatar of the
  builder's rail (x 48, bottom 830) and from the dashboard's user row. Header (32 avatar, name, email),
  Account settings, FlutterFlow Studio Docs, Help & support, Theme (System / Light / Dark, the original's
  three-icon control) and Sign out. Account settings opens the dashboard's Account page; Docs and Help open
  docs.flutterflow.io; Sign out asks "Do you want to sign out?".
- Account page (`02-account`, `03-account-bas`): a dashboard page reached from the menu. Billing button;
  Profile (CR avatar, Name, read-only Email + Change email, Change photo, Save changes); Sign in (Google row,
  "This is how you sign in. Add another method before removing it.", Add a password, Sign out); Appearance
  (System / Light / Dark); Interface size (75, 80, 90, 100, 110, 125, 150, 175, 200 %, applied with egui's
  zoom factor); New UI (On / Off). The local profile is editable; the real account, Google authentication and
  billing stay online (out of scope).
- Dialogs (`04-sign-out`, `05-change-email`, `06-add-password`): Sign out; Update Email (Current Email,
  New Email, the Google note, Confirm with Google & Log Out); Add a password (New password, 8+ characters,
  Confirm new password, Confirm with Google and add).
- Billing page (`07-billing`): workspace header, Invite members, tabs Members / Libraries / Assets / Best
  practices / Billing / Activity / Settings, PLAN Growth, PAYMENT Managed in Stripe, Seats and Add-ons
  (Custom Domain, Dynamic Links, Test Pilot Credits Pass, Collaborator Pass). Plans, payments, seats and
  invitations are online; the local buttons say so.
- Dashboard sidebar: the workspace is "{name}'s Team", the bottom card is Growth plan / 1 of 1 seats /
  Manage plan, and the user row is the profile name with the sign-out icon (the row opens the menu).
- Light builder: the headless state renderer recolours the already-drawn shapes with
  `light_editor::apply_to_shapes`, keeping the device screen and already-light surfaces (the white user menu)
  untouched, so `01-theme-clair` can be compared without a window.

# Editor buttons: run menu, canvas pill, home mark · 13 November 2026

- Run menu (RunModeMenuState.build **0x1d0d3a8**; captures 26/11, `barre-haut/03-menu-run`,
  `04-menu-run-test-off`, `05-menu-run-more`, `07-menu-run-info`): a 430-px panel under the chevron,
  its borders at x 999/1428 and y 44/565 in the 1440 × 868 window, square corners, 1-px #23262c
  edge and separators at y 108, 163, 420 and 471. Title "Test, Run & Publish" in Product Sans
  Medium (the original's `Product-Sans-Medium.ttf`, copied to `assets/`), an outlined play button
  and the violet "Test" button (_LargeRunModeMenuButtonState **0x1d11920**) on the right, caption
  "Use test mode for faster iteration.". Section "Use new test mode" with a 30 × 17 switch and
  "Faster sandbox-based test runs." (off: "Currently using the legacy test mode."). Section "Local
  run" with a green "Ready"
  and play / bolt (hot reload) / restart / stop / logs / separator / ⋯. "Devices": macOS ("macOS
  26.6.2 25G83 darwin-arm64"), Chrome ("Google Chrome 157.0.8103.80"), App Monster's iPhone with a
  warning (each with a checkbox, the version right), then "Start iOS Simulator" and "Start Android
  Emulator" (chevron). The web notice "Turn on the web platform in settings to publish to the web."
  with "Open settings" (closure **0x1d100b4**: App Settings › Platforms). "Project Run Versions"
  with its ⓘ tooltip "Note: Due to security concerns, run mode links can only be viewed by users
  with access to the project (for now). In order to share publicly, please use web publishing
  instead.", "Below are the versions of your past builds or “run modes”. You can copy and share
  links." and "No builds yet. Use Run to create one." The ⋯ menu: Project (Open project folder,
  Open in VS Code, Open in Xcode), Devices (Start iOS Simulator, Start Android Emulator), Setup
  (Local run settings); it is a 232-px submenu whose panel sits at x 1193–1412, y 205–523. The ⓘ
  tooltip is 300 wide, left 1008, top 504. Rebuilt: the violet bolt starts Test Mode (workspace and
  local session), the chevron opens the menu, Test starts a session, the play button builds Run
  Mode, the ⋯ menu keeps the panel open, "Open settings" opens Platforms and the versions list
  follows a local build (date, loopback link and copy button). Dart Preview and "Stop all local
  runs" stay below as rebuild additions.
- Test Mode session (`dart_preview::test_mode_page`): the "Pauses in ∞" pill and floating-window
  button, the device pill (`canvas::device_menu`), hot restart, hot reload, light/dark, zoom
  − Fit +, and the red "End session" with the "End this test session?" confirmation. The device
  is the builder's live renderer; the compiled Flutter web app opens in a browser or in its
  floating window. The bottom quick toggles are shared with the canvas.
- Test Mode secondary toolbar: **Widget Tree** (search, hover/click highlight, right-click
  "Open in UI Builder" / "Add to Agent Chat" / "Ask Agent"), **Inspect Mode** (a click in the app
  selects the widget and jumps to the UI Builder), **Debug Info** (App State / Page State / widget
  values, search), **Errors & Logs** (project issues, runtime activity, "Fix with AI"), **Session
  Info** (state, sync, local-network link, open compiled app), **Session Settings** (auto sync,
  overflows, frame, system UI, safe area, keyboard, dark) and **Test Mode on Mobile** (real QR
  code for the local-network URL, copy link). The compiled web server binds the LAN interface and
  still accepts only loopback/LAN Host headers; the editor keeps its loopback URL.
- Test Mode sync: "Sync changes automatically" rebuilds the compiled web app 1.5 s after a project
  edit (the in-app device keeps its current page and state); Hot Reload refreshes the compiled
  build, Hot Restart resets the device too. A running session shows "Resume session" after
  Inspect Mode jumps to the builder.
- Preview App (eye, `_PreviewProjectButtonState` 0x14a0784): "Preview App" header, device pill,
  Light/Dark, Restart, Exit Preview and the same bottom quick toggles; the same device frame as
  Test Mode.
- Top-right toolbar: the coloured mark (the original's FlutterFlow logo button, drawn as FullApp's
  own mark; it opens the Designer menu), the purple split button (bolt = Test Mode, chevron = Test,
  Run & Publish), Developer Menu, Share, and Preview App. The Run Mode triangle builds the local web
  app and opens it in the default browser; Project Run Versions lists its date, local/LAN link and a
  copy button.
- Canvas pill (PreviewQuickToggles.build **0x2808cc0**): "bezel" Hide/Show device frame (Lucide
  0xe163), "system_ui" Hide/Show system UI (0xe435), "safe_area" Disable/Enable safe area (0xe1cb),
  a divider, "keyboard" Hide/Show keyboard (0xe284), a divider, "app_brightness" Switch to light
  mode (sun 0xe178, while dark) / Switch to dark mode (moon 0xe11e). Rebuilt with those icons and
  tooltips; turning the safe area off draws the page without it. Download screenshot stays at the
  end (older bar, 0x3fa6c00).
- Home mark (FlutterFlowHomeButton **0x1cd1ad8**): a tap leaves the project (closure **0x1cd20e8**
  → exitProject **0x18bb3d4**); hovering shows the filled mark (closure 0x16a05b4). The original's
  logo pictures are brand art and are not copied: the rebuild keeps its icon-font mark.

# Preview: slidable tiles and reorderable lists by dragging · 13 November 2026

What the exported app does decides the preview (ListTileCodeGen **0x45ab84**: `Slidable(endActionPane:
ActionPane(motion: const ScrollMotion(), extentRatio: <actions × 0.25>, children: [SlidableAction(
…, onPressed: …)]))`; the reorderable list's `onReorder: (int reorderableOldIndex, int
reorderableNewIndex)` (**0x45c05c**) with `proxyDecorator` a transparent Material).
- Slidable List Tile: dragging left opens the action pane, right closes it; ScrollMotion moves the
  actions in with the tile. It settles open past half the pane (estimated, flutter_slidable's
  default). A tapped action runs its On Tap actions and closes the tile (SlidableAction
  autoClose); the tile's own On Tap does not run then. A tap elsewhere still opens or closes it.
- Reorderable ListView: an item is picked up at its drag zone (the default handle at the end, the
  whole item, or the custom handle's end area, 48 points wide, estimated), drawn with its own values
  under the pointer with a line where it would land. Dropped elsewhere, On Reorder runs with
  Flutter's indices: `reorderableOldIndex` = where it was, `reorderableNewIndex` = the new place,
  one more when it moves down. The list itself changes only through those actions, as in the app.
Test: `preview_slides_tiles_and_reorders_lists`.

# Custom Class Actions (Call Method, Set Field, Call Static Method, Set Static Field) · 13 November 2026

Listings cut from the original (extract.py): hierarchyItemsInternal **0x244c680** (the four items,
in that order), getBaseActionHierarchy **0x2313478** (their own group "Custom Class Actions"),
createCustomInterfaceMethodCallCode **0x1143bb8**, its argument closure **0x1144c18**,
getCallFromCustomInterface **0x11442dc**, requiredImports **0x112d8ec** with
getCustomInterfaceImportPath **0x25ad58**, getCustomInterfaceMethodCallErrors **0x11b802c**,
actionSummary **0x23c56a0** and the editor CustomInterfaceMethodCallPropertyWidgetState.build
**0x204f5d8**.
- Source: an instance (variable code, `?` when nullable) or the class name for static calls.
- Method: `[await ]<source>.<method>(<args>);`, "await " when the return type is a Future; each
  argument `value,` or `name: value,`, joined with a space; with an output variable
  `<out> = ` in front (the rebuild writes `final <out> = `, as for custom actions).
- Field: `<source>.<field> = <value>;` (`.toList()` for lists).
- Import of the declaring file: `import '/custom_code/<path>';` (or `package:<dependency>/...`).
- Errors, in order: "Action refers to custom class/enum instance that does not exist.", "Action
  refers to unknown custom <class|enum> method.", "Custom <class|enum> method argument "x" is not
  specified.", "Optional positional argument "x" cannot be omitted before a supplied positional
  argument.", "Custom <class|enum> method argument "x" is not set properly."
- Summary: "<Class>.<member>" or "Unknown method". Editor: "Call Type", "Source" ("Unset"),
  "Method Name" / "Field Name", "Set Arguments" ("Pass in the value(s), either from a specific
  value or variable.") or "Set Value".
Rebuilt (src/custom_classes.rs): classes and enums are read from the project's Dart custom code
(public static and instance methods, settable fields and setters, positional, optional and named
parameters). The instance is typed as a value or a variable, since the rebuild has no custom-class
variable type (estimated). Tests: `classes_are_read_from_custom_code`,
`class_actions_export_like_the_original`; T2 0 errors with the four actions on a `Counter` class.

# Custom shaders (Shader Asset) · 13 November 2026

`native_function_pseudocode` on generateCustomUniformsCode **0x47034c** (ev_6d9575b5…) and
buildCustomUniformEditors **0xca03e0** (ev_c60e1491…); listings of _generateCustomCode **0x473f74**
(wrapper) and **0x46ffd8** (fill) and of the uniform closures 0x4704ec / 0x470468.
- Wrapper: `ShaderWrap(shaderPath: <assetPath("shaders", file)>, uniformsCallback: (uniforms, size,
  time) { uniforms ..setSize(size) ..setFloat(time) ..setFloat(<u>)…; }, <bg, mode, config, time,
  cache> child: <child>, )`.
- Fill: `LayoutBuilder(builder: (context, constraints) { return ShaderFill(width, height, shaderPath,
  uniformsCallback: (shader, size, time) { var idx = 0; shader.setFloat(idx++, size.width);
  …size.height…; …time…; shader.setFloat(idx++, <u>); … }, <props>); },)`.
- No uniforms → nothing; each uniform a float. Editor: "Uniform <n>" sliders 0-10.
Rebuilt: "Shader Mode" = Preset / Shader Asset; a .frag file picker; Uniform sliders with add and
remove; the export above; the file copied to assets/shaders/ and declared under `flutter: shaders:`.
Test: `custom_shaders_export_like_the_original`; T2 0 errors (with a .frag file we wrote).

# Focus border on Buttons · 13 November 2026

`native_function_pseudocode` on the end of ButtonCodeGen.internalGenerateCode (cut 0x41f860-0x41f960,
ev_5292a6e9…), found with find_callers.py on wrapWithFocusIndicator 0x1fb460 (its callers: the
InkWell/GestureDetector wrapper 0x1faf2c, ButtonCodeGen 0x41e824, RichText spans 0x46e2b4 and the
Text Field decoration 0x47f494; no Icon Button generator calls it).
- The button code is passed to wrapWithFocusIndicator with no named arguments: `FFFocusIndicator(`
  + the border props + `child: <button>, )`, no onTap (the button keeps its onPressed).
Rebuilt: Buttons may take a focus border (Icon Buttons still may not); our FFFocusIndicator, given
no callbacks, follows the child's own focus (a non-focusable Focus listener). T2 0 errors.

# Shader tap animation and slider ranges · 13 November 2026

Strings found with `native_strings_find` (ev_63dd9db4…); generateShaderTapConfigProp read with
`native_function_pseudocode` (**0x471d68**, ev_721e60f0…); the tap editors **0xc9da9c**
(ShaderPropertyEditorsMixin.buildTapAnimationEditors, called by both shader editors after "Persist
Taps") and the slider options of 0xcb36a4 from their listings.
- 0x471d68: only for tap presets and only when a tap field is set; `tapConfig:
  ShaderAnimationConfig(` + `duration: Duration(milliseconds: (<ms>).round())`, `curve: …`, `delay: …`,
  `reverse: …`, `invert: …`, `rangeStart: …`, `rangeEnd: …` (each only when set, joined with ", ") +
  `),`. Unlike the time animation, no duration fallback.
- 0xc9da9c: "Tap Animation" ("Configure the animation played for each tap on interactive shaders."),
  Curve (Unset), Duration (ms) slider 0-10000, Delay (ms) 0-5000, Reverse, Invert, Range Start / End 0-1.
- 0xcb36a4 SliderOptions: Time 0-10, Duration (ms) 0-10000, Delay (ms) 0-5000, Range Start / End 0-1.
Rebuilt: the "Tap Animation" rows for tap presets, `tapConfig` in the export, and these slider ranges
(the time animation rows were plain number fields before). Test in `presets_follow_the_original_table`;
T2 0 errors.

# Focus order, traversal group and Exclude Focus · 13 November 2026

Strings found with `native_strings_find` (ev_83e35daf…); read with `native_function_pseudocode`:
wrapInFocusTraversalWidget **0x1faad4** (ev_9deb7c83…) and wrapInDisabledState **0x18b50c**
(ev_b49c31e0…).
- 0x1faad4: when the node's focus config has an order (`$_has(0)`) and it is a variable or above 0,
  `FocusTraversalOrder(order: NumericFocusOrder(<order>), child: <code>, )`; then, when "Wrap in Focus
  Traversal Group" is on, `FocusTraversalGroup(policy: OrderedTraversalPolicy(), child: <code>, )`.
- 0x18b50c: the "Exclude Focus" condition (FFNode.widgetDisabledCondition, set by the panel closure
  0x2783474) gives `ExcludeFocus(excluding: <cond>, child: Semantics(enabled: !(<cond>), child: <code>,
  ), )`.
Rebuilt in "Focus Configuration" (Documentation tab) with the original's help texts, for the widgets
that may take a focus border; Exclude Focus is a constant switch or the `exclude_focus` binding.
Test: `focus_border_follows_the_original`; T2 0 errors.

# Focus Border built · 13 November 2026

Built from the rules read earlier ("Focus Border and the Annotations panel") plus
`native_function_pseudocode` on wrapWithFocusIndicator **0x1fb460** (ev_aff3c4e6…) and
generateFocusBorderProps **0x1fb7e4** (ev_07efffe7…), the styled border listing **0x1fbf70** and the
panel closures (0x2782f84-0x27834b8: plain field setters; the style switch 0x2783118 also writes a
dash length and gap from boxed pool doubles).
- wrapWithFocusIndicator: no focus border, or "Show Border on Focus" off → the code unchanged; else
  `FFFocusIndicator(` + onTap / onDoubleTap / onLongPress + the border props + `child: <code>,` (or
  `builder: (focusNode) => <code>` when the child needs the node).
- generateFocusBorderProps for FFFocusIndicator: `border: Border.all(color, width)`, or for a dotted,
  dashed or dash-dotted style `border: FlutterFlowStyledBorder(side: BorderSide(…), style:
  FlutterFlowDashStyle.<x>, dashLength, dashGap)`; `borderRadius: …`; `padding: …`.
- Errors: "Focus border width is not set", "Focus border color is not set" (0x13f5db4).
Rebuild: "Focus Configuration" in the Documentation tab (Show Border on Focus, Border Width, Border
Color, Border Radius, Border Style, Dash Length / Dot Spacing, Dash Gap, Padding, with the original's
help texts), only for widgets with actions and never a DropDown (0x13f6d94); the tap wrapper becomes
FFFocusIndicator; a Rich Text span with a focus border becomes a WidgetSpan (0x46e2b4). Our own
`flutter_flow_focusable_action_detector.dart` (FFFocusIndicator) and `flutter_flow_styled_border.dart`
(FlutterFlowStyledBorder, FlutterFlowDashStyle) are exported. Not rebuilt: Buttons and Icon Buttons
(the original passes the focus node to them), Tooltip and password-icon cases, Wrap in Focus
Traversal Group, Focus Traversal Order, Exclude Focus, "Add border to text", Project Settings.
Dash length and gap defaults are estimated (4.0 / 4.0). Tests: `focus_border_follows_the_original`;
T2 0 errors.

# Focus Border and the Annotations panel (read for the next step) · 13 November 2026

Strings found with `native_strings_find` (ev_199df529…); allowFocusBorderConfig read with
`native_function_pseudocode` (**0x13f6d94**, ev_ff39b63a…); the panel and code generator from their
listings (AnnotationsPanelWidget.build **0x2781498**, generateFocusBorderProps **0x1fb7e4**,
wrapWithFocusIndicator **0x1fb460**).
- Which widgets may have a focus border (0x13f6d94): a Tooltip when its props flag 23 is on; a Text
  Field whose password-visibility icon can take keyboard focus (0x480ca4); never a DropDown (it has
  its own "Focus Border Color"); any other widget only when it has actions (hasActions 0x4e1458).
- The panel's "Focus Configuration" section: "Wrap in Focus Traversal Group", "Focus Traversal Order",
  "Exclude Focus" (a condition: "When this condition is true, the widget will be excluded from keyboard
  focus traversal and the focus border will not appear…"), "Show Border on Focus" (or "… (Password
  Visibility Icon)"), "Add border to text" (Radio Button), then "Border Width", "Border Color",
  "Border Radius", "Border Style" (Unset, solid, dotted, dashed, dash-dotted), "Dash Length", "Dot
  Spacing", "Dash Gap", "Padding"; then "Project Settings" with "Add Warnings for Semantic Widgets".
- Code (0x1fb7e4): `focusBorderSide: BorderSide(color: …, width: …),`, a styled border when the
  style isn't solid (generateStyledBorderProp 0x1fbf70, dash length / gap), `focusBorderRadius`, the
  padding; wrapWithFocusIndicator writes `FFFocusIndicator(…, builder: (focusNode) => …, child: …)`.
- Errors (_misconfiguredFocusBorderErrors 0x13f5db4): "Focus border width is not set", "Focus border
  color is not set", and the invalid-variable variants.
The rebuild has none of this yet; the defaults set when "Show Border on Focus" is switched on (the
panel's closures 0x2782f84…) still need reading. Rich Text WidgetSpan follows from it.

# Rich Text WidgetSpan comes from Focus Border · 13 November 2026

`native_function_pseudocode` on RichTextCodeGen.textSpanCodeBuild **0x46e2b4** (ev_cbef8d84…), the
WidgetSpan template found as pool slot PP+0x66bd0 with `find_pool_users.py slot:0x66bd0`, and the
listing of wrapWithFocusIndicator **0x1fb460**:
- A span is `TextSpan(text: …, <style>, <mouseCursor>, <recognizer>)` unless the span node's field
  31 (the node's Focus Border settings, FFNode.focusBorder) has its first flag on.
- Then it is `WidgetSpan(alignment: PlaceholderAlignment.baseline, baseline: TextBaseline.alphabetic,
  child: <Text(<key> <text>, <style>) wrapped by wrapWithFocusIndicator with onTap>, )`, and
  wrapWithFocusIndicator writes `FFFocusIndicator(… builder: (focusNode) => …, child: …)` with the
  border, borderRadius and padding of generateFocusBorderProps (0x1fb7e4).
So the WidgetSpan belongs to the keyboard Focus Border feature, which the rebuild doesn't have for
any widget yet; it is planned as its own step.

# Selectable Rich Text · 13 November 2026

RichTextCodeGen.internalGenerateCode, its end cut out at **0x46df44** and read with
`native_function_pseudocode` (ev_50d573a3…). The Rich Text has no "Selectable" row of its own
(none in FFRichTextClass editors 0xd7dd00); it follows App Details "Enable Text Selection"
(projectHasAppWideTextSelection 0x41d0a4): off → the RichText as before; on → `Builder(builder:
(context) { final selectionRegistrar = SelectionContainer.maybeOf(context); final richText =
RichText(…, selectionRegistrar: selectionRegistrar, selectionColor:
DefaultSelectionStyle.of(context).selectionColor ?? DefaultSelectionStyle.defaultColor, …); if
(selectionRegistrar == null) { return richText; } return MouseRegion(cursor:
DefaultSelectionStyle.of(context).mouseCursor ?? SystemMouseCursors.text, child: richText, ); })`
(pool PP+0x66b50-0x66b60). Rebuilt the same way. Test: `selectable_rich_text_follows_the_original`;
T2 0 errors with the setting on.

# Text Overflow Replacement · 13 November 2026

Strings found with `native_strings_find` (ev_59e94ca8…); _maybeOverflowReplacementCode read with
`native_function_pseudocode` (0x41d310, ev_3a6fe9ea…); the editor row from the listing of
TextProperties.build (0x24bb58c).

| Function | Address | What it shows | Rebuild |
|---|---|---|---|
| `TextProperties.build` | 0x24bc0d8 | "Text Overflow Replacement" (Unset = OVERFLOW_REPLACEMENT_UNDEFINED) with the help "How overflowing text should be handled. - Clip … - Ellipsis … - Fade … - Visible …". The legacy rows "(Legacy) Max characters allowed" and "(Legacy) Text Overflow Replacement" come after it for old projects. | Same row and help; the legacy rows aren't rebuilt. |
| `_maybeOverflowReplacementCode` | **0x41d310** | CLIP → `TextOverflow.clip`, ELLIPSIS → `.ellipsis`, FADE → `.fade`, VISIBLE → `.visible`, anything else → nothing; a value gives `overflow: <value>,`. | Same, for Text, AutoSizeText and GradientText. |

Test: `text_overflow_follows_the_original`; T2 0 errors with an ellipsis on the auto-size text.

# Text gradient and auto size · 13 November 2026

Pseudocode with `native_function_pseudocode` after opening the App (strings ev_771e5ef0…):
- textCodeBuild gradient part **0x41c568** (ev_ead6854d…): name GradientText when the gradient is set,
  else AutoSizeText when text field 9 (Auto Size) is on, else Text; `colors: [` + the colours joined
  with "," + `],`; `gradientDirection: …,` unless the type is RADIAL; `gradientType:` LINEAR →
  `GradientType.linear`, RADIAL → `.radial`, anything else → `.linear`; `radius: <double>,` only for
  RADIAL, the double printed as Dart does (1.25 stays 1.25).
- textGradientDirectionProp **0x41d1e8** (ev_d2885b88…): RTL / LTR / TTB / BTT to `.rtl` / `.ltr` /
  `.ttb` / `.btt`; an unset direction falls back to `GradientDirection.rtl` (PP+0x66c98).
- gradient switch **0xe2a0f0** (ev_ca7cedcb…): on → Auto Size (`$_setBool(9, false)`) off, gradient
  = deepCopy of kTextLinearGradientTemplates["Primary to Secondary"], then its radius = 1.0
  (`fmov d0, #1.0`), event "toggle-text-gradient-on"; off → the gradient is replaced by an empty
  one, event "toggle-text-gradient-off".
- kTextLinearGradientTemplates **0xe2a4e0** (ev_4d9d1ccc…): "Primary to Secondary" [Primary,
  Secondary], LTR, linear; "Primary Gradient" [Primary, Primary with an opacity (0xcbf0a8)];
  "Three Color Gradient" [Primary, Secondary, Tertiary]; all LTR and linear.

- TextProperties.build Auto Size part **0x24bbdb0** (cut 0x24bbdb0-0x24bc0ac, ev_4690e63f…): only
  when the editor allows auto size (a TextProperties flag), the "Auto Size" switch bound to text
  field 9; "Min Font Size" (DoubleValueProperty on minFontSizeValue, text field 29, with its help)
  only while Auto Size is on. Strings: ev_45b0a39f….
- Auto Size switch **0x24bca04** (ev_2addbd32…): `$_setBool(9, value)` and nothing else; Min Font
  Size keeps its value and starts unset (no default number).

The rebuild now turns Auto Size off and starts the radius at 1.0 when the gradient is switched on
(`set_text_gradient`), prints the radius like Dart, and leaves Min Font Size empty until a number is typed (it used to start at an invented 12).

Strings found in the App with `native_strings_find` (ev_aa599a8d…); functions read from their listings
(`functions/txt-build.asm`, `txt-imports.asm`, `txt-pkgs.asm`, `txt-gdir.asm`, `tgrad-templates.asm`,
`tprops-build.asm`, `txt-editors.asm`).

| Function | Address | What it shows | Rebuild |
|---|---|---|---|
| `TextCodeGen.textCodeBuild` | **0x41c35c** (0x41c570-0x41c930) | Widget `GradientText` when the text has a gradient, else `AutoSizeText` when auto size is on, else `Text`. Gradient: `colors: [<c>,<c>],`, `gradientDirection: <dir>,` unless radial, `gradientType: GradientType.linear` / `.radial`, `radius: <r>,` when radial. Then `maxLines` and `minFontSize`. | Same; a gradient drops Max Lines (the editor's note). |
| `FFTextGradientDirectionExt.textGradientDirectionProp` | 0x41d1e8 | DIRECTION_RTL / LTR / TTB / BTT → `GradientDirection.rtl` / `.ltr` / `.ttb` / `.btt`. | Same four. |
| `kTextLinearGradientTemplates` / gradient switch | 0xe2a4e0 / 0xe2a0f0 | Switching the gradient on uses "Primary to Secondary": Primary, Secondary, LTR, linear (other templates: "Primary Gradient", "Three Color Gradient" …). | Same default; the switch also turns Auto Size off and sets the radius to 1.0 (0xe2a0f0). |
| `FFTextClass.internalPropertyEditors` | 0xe28730 | "Gradient" ("Text gradient color properties.  Note: This disables text Auto Size and doesn't allow using Max Lines."), "Type" ("Choose the type of text gradient"), "Direction" ("From where to start the text color gradient"), "Radius", "Add Color"; with a gradient or auto size, "Animate Changes" gives way to "Turn off gradient to enable animation." / "Turn off auto size to enable animation.". | Same rows and texts. |
| `TextProperties.build` | 0x24bb58c | "Max Lines", then "Auto Size" and "Min Font Size" ("The minimum font size this text will shrink to when there is insufficient space.  Note: The "maximum" font size is the font size set above."), then "Text Overflow Replacement". | Auto Size and Min Font Size; the overflow replacement isn't rebuilt. |
| `requiredImportsInternal` / `requiredPackagesInternal` | 0x40a73c / 0x40c4a0 | `package:auto_size_text/auto_size_text.dart`, `package:simple_gradient_text/simple_gradient_text.dart`; packages auto_size_text and simple_gradient_text. | Same; versions ^3.0.0 / ^1.3.0 estimated. |

Test: `gradient_and_auto_size_text_follow_the_original`; T2 0 errors (auto_size_text 3.0.0,
simple_gradient_text 1.4.0). The canvas still draws a gradient text in its plain colour *(drawn since 14 November,
« Seventeen steps » § 2; GradientText in the exact canvas)*.

# Text "Animate Changes" · 13 November 2026

Read with `native_function_pseudocode`: the AnimatedDefaultTextStyle part of TextCodeGen.textCodeBuild
(0x41ccc4-0x41cea4 cut out, ev_a42356b5…) and the toggle callback 0xe29fb8 (ev_ce95b768…); the
int-to-value helper 0xcfebc0 was disassembled (ev_626edd4d…: `adds x0, x2, x2` tags the raw int,
so the 0x258 passed by 0xe29fb8 is 600, not 300).

| Function | Address | What it shows | Rebuild |
|---|---|---|---|
| `FFTextClass.internalPropertyEditors` | 0xe28730 (0xe29948-0xe29bf4) | "Animate Changes" ("Whether to animate changes to the text. Any changes to the text, like the font color, size, style, and weight, will be automatically animated"), then "Animation Duration (ms)" (slider, SliderOptions 0-3000) and "Animation Curve" (Unset; "Curves dictate how the animation behaves over the specified duration. FlutterFlow Studio only displays the most common animation curves, and defaults to the most common Ease-In-Out animation curve. …"). With a gradient or auto size on: "Turn off gradient to enable animation." / "Turn off auto size to enable animation.". | Same rows; the rebuild's Text has neither gradient nor auto size yet. |
| toggle callback | **0xe29fb8** | On: `animation = FFTextStyleAnimation(duration: 600)`; off: the animation is cleared. | `TextAnimation::default()` = 600 ms, no curve. |
| `textCodeBuild` | **0x41c35c** (0x41ccc4) | `AnimatedDefaultTextStyle(` + the style + ` duration: Duration(milliseconds: <duration>), ` + (`curve: <curveCode>,` only when the curve is set) + ` child: <text>, )`. | Same: the text's style moves to the AnimatedDefaultTextStyle and the inner Text has none. |
| `projectErrorsInternal` | 0x4e4800 | 'Text widget "Animate Changes - Duration" value is invalid.' when the duration value is invalid. | The rebuild's duration is always a number, so it can't be invalid. |

Test: `animated_text_follows_the_original`; T2 0 errors with an animated text (Ease In Out).

# Selectable text · 13 November 2026

Pseudocode with `native_function_pseudocode` after opening the App (strings again with
`native_strings_find`, ev_6af02d6b…):
- TextCodeGen.projectErrorsInternal **0x4e4800** (ev_bf9ea1c7…): when the node has actions
  (FFNodeExtensions.hasActions 0x4e1458) and props.text field 20 (`$_getBF`, the Selectable flag)
  is set, it adds "Text widget cannot have actions when selectable."; it then checks "Animate
  Changes" (text field 9) and adds 'Text widget "Animate Changes - Duration" value is invalid.' when
  the duration value isn't valid (isFFValueValid 0x1f9038).
- projectHasAppWideTextSelection **0x41d0a4** (ev_177a208e…): reads project field 9 → field 15 →
  a bool (the App Details setting).
- _wrapPageInSelectionAreaCode **0xf81834** (ev_365d62e6…): setting off → the page code unchanged;
  on → `SelectionArea(child: ` + code + `)`.
- generateWrapPageCode **0xf81704** (ev_cc833375…): the wrapped value is `page`, or
  `PushNotificationsHandler(child: page)` when push notifications are on, behind
  `appStateNotifier.loading ? … : ` when authentication is on. The rebuild's router wraps the page
  widget of each route the same way (it has neither wrapper).

Text "Animate Changes" (editor 0xe28730: "Animate Changes", "Animation Duration (ms)", "Animation
Curve", "Turn off gradient to enable animation.", "Turn off auto size to enable animation.";
code `AnimatedDefaultTextStyle( … duration: Duration(milliseconds: …), curve: …, child: …, )` in
0x41c35c), text gradients (GradientText) and AutoSizeText aren't rebuilt yet.

Strings found in the App with `native_strings_find` ("SelectableText", "Text widget cannot have
actions when selectable." ev_41035edf…; "Enable Text Selection" ev_355013f3…). The functions behind
them were read from their listings; the SelectionArea branch of textCodeBuild was cut out and
disassembled (0x41cea4-0x41cf14, ev_ada33c93…).

| Function | Address | What it shows | Rebuild |
|---|---|---|---|
| `FFTextClass.internalPropertyEditors` | 0xe28730 | Row "Selectable", help "Whether to make the text selectable". | Same toggle on Text. |
| `TextCodeGen.textCodeBuild` | **0x41c35c** (0x41ceb4-0x41cef8) | When the text is selectable (getter 0xe0bb8) and the app isn't selectable as a whole (projectHasAppWideTextSelection 0x41d0a4), the text becomes `SelectionArea(child: <text>)`. | Same. |
| `TextSelectionSettingsWidget.build` | 0x2621f24 | App Details "Enable Text Selection" with the help "Whether to make all text in the app selectable by wrapping the app in a SelectionArea. … When enabled, the "Selectable" option on individual Text widgets has no additional effect. …". Two help variants exist (one with dashes); the plain one is used. | Same setting in App Details, before Routing & Deep Linking. |
| `_wrapPageInSelectionAreaCode` | 0xf81834 | With the setting on, every page is wrapped in `SelectionArea(child: …)` (generateWrapPageCode 0xf81704). | Each route's page in `SelectionArea(child: …)`. |
| `TextCodeGen.projectErrorsInternal` | 0x4e4800 | "Text widget cannot have actions when selectable." when the text has actions and is selectable. | Same error. |

Not rebuilt: the selectable RichText (0x46dd64 builds a SelectionContainer-aware Builder). Streaming
API calls were also searched: the exported ApiManager supports `isStreamingApi`, and the action has
"Streaming Response Actions" and "Stream Subscription Key", but the API editor's switch for a
streaming call has no label in the App's strings (ev_38f7ffa1…), so it isn't rebuilt yet.

# Shader Animation action · 13 November 2026

Pseudocode with `native_function_pseudocode`: createShaderAnimationActionCode 0x113b7dc
(ev_0a642940…: compares the type with the pool's START (PP+0x6c010), STOP (PP+0x6c020) and RESET
(PP+0x6c028) values; any other value writes `= true);` like START; a missing target node throws),
generateShaderAnimStateInfo 0x49ecb0 (ev_051beecb…: only when getAssociatedShaderAnimActions finds
actions, `bool ` + name + ` = false;`), shaderAnimRunningVariableName 0x4710a8 (ev_0946a878…:
stateVariableName(node, "ShaderAnimRunning")). The strings were found in the App with
`native_strings_find` (ev_08ea537e…). Also read from the listings of createShaderAnimationActionCode (0x113b7dc), shaderAnimationProperties
(0xbf8df0), generateShaderAnimStateInfo (0x49ecb0), getAssociatedShaderAnimActions (0x4710e4),
shaderAnimRunningVariableName (0x4710a8) and the pseudocode of generateShaderAnimModeProp
(0x470f4c, ev_bba4506e…).

| Function | Address | What it shows | Rebuild |
|---|---|---|---|
| action hierarchy / editor | 0x2313478 / **0xbf8df0** | "Shader Animation" entry; "Choose Shader Widget" (Unset, help "If you have given your Shader widgets names, those names will show up in this dropdown, otherwise they will be named 'ShaderFill#' or 'ShaderWrapper#'") and "Shader Animation Action Type": FFShaderAnimationAction_ActionType START / STOP / RESET_SHADER_ANIMATION. | Action "Shader Animation" (Widgets) with these two settings; the type labels are the enum names in words. |
| `createShaderAnimationActionCode` | **0x113b7dc** | Start `safeSetState(() => <flag> = true);`, Stop `… = false);`, Reset `… = false);` then `SchedulerBinding.instance.addPostFrameCallback((_) { safeSetState(() => <flag> = true); });`. | Same, with the flag `_ffShaderAnimRunning['<id>']`. |
| `generateShaderAnimStateInfo` / `shaderAnimRunningVariableName` | 0x49ecb0 / 0x4710a8 | `bool <stateVariableName(node, "ShaderAnimRunning")> = false;` for each shader a Shader Animation action targets. | One map `_ffShaderAnimRunning` per page or component, keyed by widget id (the rebuild's convention for widget state). |
| `generateShaderAnimModeProp` | **0x470f4c** | With such an action: `animationMode: <flag> ? <mode> : ShaderAnimationMode.implicit,`. | Same. |

Test: `shader_widgets_export_like_the_original`; T2 0 errors with a Reset Shader Animation action
on the fixture's Ripple wrapper.

# Shader parameters per preset · 13 November 2026

Read with `native_function_pseudocode` (generateShaderParamsCode 0x472a30 ev_a2678644…, background
colour 0x4713a4 ev_61dedc6a…) and the listing of buildDefaultShaderParams (0xca3b2c,
`functions/sh-buildparams.asm`).

| Function | Address | What it shows | Rebuild |
|---|---|---|---|
| `buildDefaultShaderParams` | **0xca3b2c** | Looks the preset up in a static map of material_palette definitions, then adds one FFShaderParam per default number (FFDoubleValue) and then one per default colour (FFColorValue), in the definition's order. Both defaults (0xedfdfc, 0xedfbdc) call it. | `shaders::default_params`; choosing another preset starts from its defaults (inferred from the defaults code). |
| `generateShaderParamsCode` | **0x472a30** | No params → nothing. Otherwise `'<name>': <value>` for each number and each colour, joined with ", ", as `values: {…}` and `colors: {…}` (", " between them when both) inside `params: ShaderParams(…),`. It comes first in generateAllShaderPropertyCode (0x471ae0). | `shaders::params_line`; doubles written as Dart prints them, colours as `Color(0x…)` or theme colours. |
| `generateShaderBgColorCode` | 0x4713a4 | `backgroundColor: <colour>,` only when the properties' background colour is set; no editor row sets it. | Not offered. |

The data are the definitions of material_palette 1.6.0, dumped with Flutter into
`src/shader_params.json` (38 presets, 594 numbers, 214 colours, slider ranges and descriptions).
Check against the original: every SliderRange object in its pool and object dump (93 label / min /
max triples, e.g. Ripple "Frequency" 0.5-5.0, "Num Waves" 1-15, "Amplitude" 0.1-3.0, "Origin X"
-2-2) is in the dump; a default colour in the pool (0.451, 0.549, 0.749 = 115, 140, 191) is Gritty
Gradient's second colour. The editor shows each number with its slider (label, range) and
description, and each colour by its name, since the original's row layout for them wasn't read.

# Shader Wrapper and Shader Fill · 13 November 2026

Read with `native_function_pseudocode` (wrapper preset code 0x47421c ev_75f0073b…, fill defaults
0xedfbdc ev_766c9f5e…, animation mode 0x470f4c ev_bba4506e…, cache 0x47056c ev_0da8edc5…) and the
listings of the generators, helpers, editors, icons, search terms and defaults
(`evidence/editor-chrome-deep20261112/functions/sh-*.asm`). The preset table is the pool's
FFShaderPresetType values with their labels and the ShaderPresetCodegenInfo records in the object
dump (class, shader file, category, two flags).

| Function | Address | What it shows | Rebuild |
|---|---|---|---|
| palette `kBaseElementClasses` | — | ShaderWrapper and ShaderFill sit in Base Elements after AspectRatio. | Same place; catalog reference updated. |
| `get_icon` | 0xc3e5c4 / 0xc3e5b8 | MaterialIcons 0xe2e0 (wrapper) and 0xe653 (fill). | Same glyphs. |
| `get_otherSearchTerms` | 0xb9b9c8 / 0xb9b90c | shader, fragment, effect, frag, ripple / shader, fill, gradient, noise, material, procedural. | Found by "Shader" in the palette. |
| `defaultProtoInternal` | **0xedfdfc** / **0xedfbdc** | Wrapper: preset mode, FF_SHADER_PRESET_RIPPLE, FF_SHADER_ANIMATION_MODE_CONTINUOUS, asset source, the preset's default params. Fill: GRITTY_GRADIENT, Continuous, asset source, cache true, 200 x 200 (pool double 0x4069000000000000). | Same defaults. |
| `defaultChildrenInternal` | 0x104222c | Empty wrapper shows a centred "Add child here for shader". | Same text in the canvas. |
| `internalPropertyEditors` | **0xcb36a4** / **0xc9bec0** | Fill: Width, Height; both: "Shader Mode" (Unset / Shader Asset / Preset), the preset, "Interactive" ("Enable touch interaction"), "Time Animation Behavior" with its help text, "Time", "Animation Curve", "Duration (ms)", "Delay (ms)", "Loop", "Reverse", "Invert", "Range Start", "Range End", "Persist Taps" ("Keep tap effects visible after touch ends"), "Cache" ("Cache the shader output to improve performance"). | Same rows and texts; "Shader Asset" (custom shaders) and the per-preset parameters aren't rebuilt yet. |
| preset table | pool 0xf2aa8… / ShaderPresetCodegenInfo | 38 presets: 19 wraps (Ripple, Clickable Ripple, Burn, Smoke, Pixel Dissolve and their radial / tappable forms, Tappable Slurp, Fur Mask, Iridescent Liquid, Kuwahara, Crepuscular Rays, Dither, Peel, Turbulence) and 19 fills (7 gradients, 7 radial gradients, Marble Smear, Fur, Iridescent Liquid, Liquid Patina, Metal Smoke), each with its material_palette class and `.frag` file; flag off_20 = 3 marks tap presets, off_30 = 3 the ones taking a background colour. | `shaders::PRESETS`. |
| `ShaderWrapperCodeGen._generatePresetCode` | **0x47421c** | Preset missing → `Container(child: <child>)`; otherwise `<Class>(` + the properties + `child: <child>,` + `)`, child `Container()` when empty (0x473dfc). | Same. |
| `ShaderFillCodeGen._generatePresetCode` / `_shaderDimensionsCode` | **0x47175c** / **0x471434** | `LayoutBuilder(builder: (context, constraints) { return <Class>(width: …, height: …, …); },)`; an unset size is `constraints.maxWidth.isFinite ? constraints.maxWidth : 200.0` (and height). | Same. |
| `generateShaderAnimModeProp` | **0x470f4c** | Always `animationMode: ShaderAnimationMode.implicit / explicit / continuous,` (with a shader animation action: `<running> ? <mode> : ShaderAnimationMode.implicit,`). | Without the action form. |
| `generateShaderAnimConfigProp` | 0x47073c | `animationConfig: ShaderAnimationConfig(duration: Duration(milliseconds: (<ms>).round()), curve: …, delay: Duration(milliseconds: (<ms>).round()), loop: …, reverse: …, invert: …, rangeStart: …, rangeEnd: …),` duration and delay falling back to 2000.0 and 0.0. | Duration and delay always, the rest when set. |
| `generateShaderTimeProp` / `generateShaderCacheProp` | 0x4705fc / **0x47056c** | `time: <t>,` (Implicit); `cache: <b>,` only when set. | Same. |
| `generateShaderInteractiveProp` / `generateShaderPersistTapsProp` | 0x4729a0 / 0x472910 | `interactive: <b>,` / `persistTaps: <b>,`. | For the tap presets, when set. |
| `requiredImportsInternal` / `requiredPackagesInternal` | 0x40a0dc / 0x40c124 | `import 'package:material_palette/material_palette.dart';`, package material_palette. | Same; version ^1.5.0 estimated (first release with all the presets). |

Test: `shader_widgets_export_like_the_original`, `presets_follow_the_original_table`; T2 0 errors
(material_palette 1.6.0 resolved). Not rebuilt yet: "Shader Asset" custom shaders (0x473f74,
0x46ffd8), the per-preset parameters and background colour (0x472a30, 0x4713a4), tap animation
config (0x471d68), Shader Animation actions; the canvas draws a stand-in instead of the GLSL. *(All rebuilt since:
see « Custom shaders », « Shader tap animation », « Shader Animation action »; the canvas runs the GLSL.)*

# Paginated Data Table columns from a variable · 13 November 2026

Read with `native_function_pseudocode` on pieces cut from the original bytes (the whole generator is
too large for one answer): the column part of the generator 0x464c64-0x4651c8 (ev_3196fdc7…), the
editors 0xd6ebd0-0xd6f1d0 (ev_bc121c10…) and their condition at 0xd6f048 (ev_9c67366b…, ev_699e5513…),
the rule 0x3f7c00 (ev_9ed886c1…), `FFIntegerValue.hasVariable` 0x185434 (ev_7c0d9ff8…, ev_accaaed0…),
`canAccessStateVariable` 0x3feb34 (ev_34d73edf…) and the start of the builder closure 0xb6b608
(ev_0c7849e7…). Callers found with `find_callers.py`.

| Function | Address | What it shows | Rebuild |
|---|---|---|---|
| `areDataTableColumnsDynamic` | **0x3f7c00** | `props.paginatedDataTable.numColumnsValue` → `$_has(0)`; field 0 of an integer value is its variable (`FFIntegerValue.hasVariable` 0x185434 is the same `$_has(0)`). The columns are generated when "Number of Columns" is set from a variable. | `data_table_columns_dynamic`: "Number of Columns" bound (key `num_columns`). |
| `internalPropertyEditors` | **0xd6eb40** | "Number of Columns" (IntegerValueProperty, so it can be set from a variable) with "If the number of Columns is set from a variable, this Data Table will generate its columns dynamically. Simply edit the first column in this Data Table to set how each column will look.\n\nTip: Use the "Dynamic Column Index" variable to show the right information for the given column."; then "Number of Rows (Optional)", "UI Builder Number of Rows (Optional)" and, only when the columns are generated (`tbnz` on the rule's result at **0xd6f048**), "UI Builder Number of Columns (Optional)" with "In order to visualize, you can edit the number of columns to display in the builder (defaults to 4). This setting does not affect the actual application." | Same rows, texts and condition; the column count gets the orange "Set from Variable" control. |
| builder closure | **0xb6b608** | Columns drawn: `displayNumColumns` when set, else the builder value of `numColumnsValue` (below 0 → 0). | The first header and cell drawn once per column: "UI Builder Number of Columns", else the variable's value in the canvas, else 4 (the help text). The rebuild stops at 1000. |
| `stateVariables` / `canAccessStateVariable` | 0x490ffc / **0x3feb34** | "Dynamic Column Index" (`_DynamicColumnIndex_`, Integer) is listed only when the columns are generated, and a widget may read it only when `firstAncestorWhereOrNull` finds a matching ancestor (closure PP+0x77740, not read: taken to be the table itself). | Offered to the widgets inside a table with generated columns. |
| `stateVarCode` | 0x3ebac0 | `_DynamicColumnIndex_` → `columnIndex`. | Same. |
| `internalGenerateCode` | **0x464bc0** (0x464c64-0x4651c8) | Generated when the column count's code isn't empty and the table has "headers" and "columns" children: headers `List.generate(<count>, (columnIndex) => <first header>)` (getPropertyChild "headers"), cells `List.generate(<count>, (columnIndex) => DataCell(<first cell>,),)` (generatePropertyChildCode "columns"). Otherwise `[<headers>]` and `[<cells>].map((c) => DataCell(c)).toList()`. | Same; the count is the variable's code with `.toInt()`. |

Test: `data_table_columns_can_follow_a_variable_like_the_original`; T2 0 errors with a table whose
columns follow an App State integer.

# ListView shrink-wrap optimisation hint · 13 November 2026

Source: `ListViewCodeGen.projectErrorsInternal` (**0x4df278**, pseudocode ev_be473c81…, block
0x4dfc24-0x4dfd8c). A list with generated children whose Shrink Wrap value is unset, or set to
true, gets an entry of type `listViewShrinkWrap` (PP+0xd8530) in the warning class `optimization`
(PP+0x98ff0). The message is built as "Go to " + the list's display name + "."; a bound value
reads as false. `native_strings_find` "shrink" (ev_1a8365a0…) finds no other text for it.

Checked again instruction by instruction in the cut function (raw arm64 at 0x4df278, read with
`native_function_pseudocode`, ev_be473c81…), after opening the main program with `core_target_open`.
`native_strings_find` "ptimiz" (ev_b34b591f…) shows the issues panel's "Optimizations" section and
"Nothing to optimize right now.".
- 0x4dfc24: `$_has` on the Shrink Wrap value; when it isn't set, jump to the hint.
- 0x4dfc54 / 0x4dfc58: `getBF(0)` then `tbnz w0, #4`; a false value (a bound value also reads false) skips the hint.
- 0x4dfc64-0x4dfcbc: interpolation of "Go to " (PP+0x99220), `displayName` (0x181600) and "." (PP+0x160); the result is kept at [x29-0x18].
- 0x4dfd0c-0x4dfd28: a warning object with class `optimization` (PP+0x98ff0) and a true flag.
- 0x4dfd34-0x4dfd60: the project entry gets type `listViewShrinkWrap` at +0x17, the message from [x29-0x18] at +0x1f, the warning object at +0x3f and the node at +7.

Rebuild: a suggestion (level 0, the rebuild's equivalent of the optimisation class) "Go to <name>." on a
generated ListView unless its Additional Properties set Shrink Wrap to a literal false; a bound value
counts as false, as in the original. Test: `generated_lists_that_shrink_wrap_get_the_optimisation_hint`.

# ListView values in Widget State, read with the decompiler · 13 November 2026

I opened the main program with `core_target_open`. `native_strings_find` found the value names
("_FirstVisibleIndex_" at 0x3f9ed40 and others, ev_6ea1a224…). I followed their pool users and read
each function with `native_function_pseudocode` on its raw arm64 bytes at its own address.

| Function | Address | Pseudocode | What it shows | Rebuild |
|---|---|---|---|---|
| `ListViewCodeGen.stateVariables` | 0x4907fc | (listing) | "<list> Scroll Offset", "Max Scroll Extent", "Scroll Direction", "First Visible Index", "Last Visible Index", "Visible Indexes". | Same six choices in Widget State. The visible items are offered only on a list that can scroll by item. |
| `ListViewCodeGen.stateVarCode` | **0x3ead5c** | ev_114240fa… | Each value reads its field: offset, max extent, direction, first, last, visible indexes. | `variable_sources::list_value_dart` reads per-list maps, with the original's starting values as fallbacks. Scroll Direction is given as its name, as text. |
| `ListViewCodeGen.internalGenerateStateInfo` | **0x49bad4** | ev_704e39ff… | Fields are added only for the values a binding reads (nodeReadsPixelScrollState 0x3f0fcc, nodeReadsScrollDirectionState 0x304084, nodeReadsItemPositionsState 0x3f0e60): `double` offset / max extent / last-rebuilt = 0.0; `FFScrollDirection` = FFScrollDirection.idle; `int` first / last = 0, `List<int>` visible = [], `bool` listener attached = false; `ScrollDirection` last direction = ScrollDirection.idle for the trigger. | Maps `_ffScrollOffsets`, `_ffScrollMaxExtents`, `_ffScrollOffsetsRebuilt`, `_ffScrollDirections`, `_ffFirstVisibleIndexes`, `_ffLastVisibleIndexes`, `_ffVisibleIndexes`, `_ffItemPositionsAttached`, declared only when read. |
| `_wrapInItemPositionsListener` | **0x45c818** | ev_abd5463e… | Around a positioned list: a `Builder` that attaches once to `<listener>.itemPositions`. An empty list resets the values to 0 / 0 / []. Otherwise it keeps the sorted indexes and rebuilds only when the first, last or count changes. | Same, around the ScrollablePositionedList. |
| `scrollBranch` | 0x4089dc | ev_d5875ee9… | A list that supports the item branch and whose visible items are read becomes positioned, unless pixel scrolling is needed. | **Changed**: `actions::uses_positioned_list` / `needs_pixel_scrolling` now count these bindings. |
| `_wrapInScrollNotificationListener` | 0x45d174 | ev_48daf5bd… | When the offset is read (and the list isn't positioned), on ScrollUpdate it stores pixels / maxScrollExtent and rebuilds once the offset has moved `>= T` since the last rebuild. ScrollEnd stores them and rebuilds. When the direction is read, it does `safeSetState(() => <field> = notification.direction.ffScrollDirection)` on a new non-idle user direction. | Same. **T is a pool double (PP+0x67f68) the dump doesn't show: 0.0 is an estimate.** |
| `_wrapInScrollMetricsListener` | **0x45cfc0** | ev_b2591ea9… | Outermost: a `NotificationListener<ScrollMetricsNotification>` that stores the new pixels / maxScrollExtent, resets last-rebuilt, and rebuilds when either changes. | Same. |

Tests: `list_values_are_widget_state_like_the_original`. T2: 0 errors, with texts bound to the
visible items of a generated list and to the offset, max extent and direction of a Start at End list.

# Built-in enums file and ListView imports, read with the decompiler · 13 November 2026

The main program was opened with `core_target_open`. `native_strings_find` found
"/flutter_flow/ff_builtin_enums.dart" (0x444bd90) and "import '/flutter_flow/ff_builtin_enums.dart';\n"
(0x3ea0390) (ev_6c4e7685…). Their pool users were followed, and each function was read with
`native_function_pseudocode` on its raw arm64 bytes at its own address.

| Function | Address | Pseudocode | What it shows | Rebuild |
|---|---|---|---|---|
| `ListViewCodeGen.requiredImportsInternal` | **0x408650** | ev_0607a1b8… | A positioned list imports `package:scrollable_positioned_list/scrollable_positioned_list.dart`; a paginated one `package:infinite_scroll_pagination/infinite_scroll_pagination.dart`; a list with an On Scroll Direction Changed action (or reading its scroll direction state) imports `package:flutter/rendering.dart` and `/flutter_flow/ff_builtin_enums.dart`. | Same imports for the direction trigger; the positioned list's package comes through the export file. |
| `_hasScrollDirectionChangedAction` | **0x40892c** | ev_1ff5ae82… | True when the list has the ON_SCROLL_DIRECTION_CHANGED trigger, whether or not it has actions. | **Changed**: `codegen::uses_scroll_direction_trigger` no longer requires actions. |
| `contributeBuiltInEnumsFile` / `projectReferencesBuiltInEnums` | **0xfac028** / 0x30330c | ev_4b4b6b3e…, ev_22d94196… | The file `lib/flutter_flow/ff_builtin_enums.dart` (template PP+0x3d878) is written when the project index's fact "projectReferencesBuiltInEnums" is set: a class references the built-in enums. | Written when a page or component has the direction trigger, the rebuild's only use of them. Flex (0x4449f8) and TextField (0x47c4b0) generators also import the file in the original, for FFMainAxisSize / TextInputType; the rebuild writes Flutter's types there. |

# Scroll Direction action input · 13 November 2026

`native_strings_find` on the original's App (ev_0f3dcd57…) gives "final scrollDirection =
notification.direction.ffScrollDirection;" (0x43757e0), and the template file
lib/flutter_flow/ff_builtin_enums.dart is in the object pool (PP+0x3d878). It declares
`enum FFScrollDirection { idle, towardStart, towardEnd }` and maps Flutter's ScrollDirection:
idle → idle, forward → towardStart, reverse → towardEnd. `_wrapInScrollNotificationListener`
(0x45d174, ev_48daf5bd…) writes that local inside On Scroll Direction Changed when the actions use it
(0x45d6b0). `ActionInputsModule.generateBaseVariableCode` (0x110a230) names the input
`scrollDirection`, `displayName` (0x111d8dc) labels it "Scroll Direction", and
`baseVariableErrorMessage` (0x23f1868, ev_c5f02d89…) gives "Scroll direction is only available for the
On Scroll Direction Changed trigger".

Rebuild:
- "Scroll Direction" is offered under "List View" in On Scroll Direction Changed.
- The local is written when the actions use it.
- `lib/flutter_flow/ff_builtin_enums.dart` is written by the rebuild, with the same names and mapping, and imported.
- The error is listed.

Test: `list_action_inputs_follow_the_original`. T2 has 0 errors, with `{{scrollDirection}}` in an On Scroll
Direction Changed action.

# Paginated Data Table errors and controller, read with the decompiler · 13 November 2026

The main program was opened with `core_target_open` (App, sha256 f83aba2e…), and `native_strings_find`
found the generator's texts ("FlutterFlowDataTable<" at 0x4320600, ev_96820806…). The pool users of
the texts below were followed; each function was cut and opened as raw arm64 at its own address,
then read with `native_function_pseudocode`.

| Function | Address | Pseudocode | What it shows | Rebuild |
|---|---|---|---|---|
| `paginatedDataTableErrors` | **0x4e058c** | ev_366d8f1d… | "Data Table must have at least 1 header." when the column count is set and below 1; "Data Table rows must be generated dynamically." when the table has no generated children (nodeHasDynamicChildren 0x1886fc); "Column headers and data are not properly set in Data Table." when the "headers" or "columns" children don't number the column count. Error type `dataTableConfig`. | **New**: the three errors (the column count is the number of headers). A table without generated rows is now flagged, as in the original. |
| `PaginatedDataTableCodeGen.internalGenerateStateInfo` | **0x49d818** | ev_ea060de5… | State: `final <controller> = FlutterFlowDataTableController<<row type>>();` (row type from `_getPaginatedDataTableReturnParameter` 0x466a30, as a single item), and `<controller>.dispose();`. | **New**: the controllers are disposed with the page. The row type stays `dynamic`. |
| `PaginatedDataTableCodeGen.internalGenerateCode` | 0x464bc0 | ev_3ce01af1… | `data: ` + the generated list's name, and `dataRowBuilder: (<item>, <index>, selected, onSelectChanged)`. | Unchanged (already so). |

# Paginated Data Table rows generated from a list · 13 November 2026

Read in `PaginatedDataTableCodeGen.internalGenerateCode` (**0x464bc0**, pseudocode ev_3ce01af1…,
listing 0x466024-0x46630c): `data: ` + the generated list (dynamicVariableName 0x18788c), and
`dataRowBuilder: (<item>, <index>, selected, onSelectChanged) =>` with the generator's item and
index names. `canChildBeDynamic` (0x3eea28) also lets the headers be generated (dynamic columns,
`areDataTableColumnsDynamic` 0x3f7c00); done, see "Paginated Data Table columns from a variable".

| Rule | Rebuild |
|---|---|
| The table itself takes Generate Dynamic Children; its rows come from the list. | `inspector::dynamic_supported` includes PaginatedDataTable; the export writes `data: <list>,` and `dataRowBuilder: (<item>, <item>Index, selected, onSelectChanged)`; the row colours alternate on `<item>Index`. |
| Without a list, the builder's rows. | `data: List.generate(<rows>, (index) => index),` (the static form is inferred). |
| The table keeps its headers and cells. | It isn't expanded like a list (`expand_dynamic`); the canvas draws one row per item with the item's values in the cells (`inspector::bind_item`). |

The element type is written as `dynamic` (the original writes the list's item type).
Test: `data_table_rows_can_be_generated_from_a_list`. T2 has 0 errors, with the table's rows coming from a
list.

# Paginated data table values as Widget State · 13 November 2026

Read with `native_function_pseudocode` (stateVarCode 0x3ebac0 → ev_9aa809d0…, display name
0x4912e8 → ev_b7d2ac77…) and the listings of stateVariables 0x490ffc / stateVariablesList 0x3f7828.

| Function | Address | What it shows | Rebuild |
|---|---|---|---|
| `PaginatedDataTableCodeGen.stateVariables` | 0x490ffc | The table's values: "Selected Rows" (`_SelectedIndexes_`, list of Integer), "Sort Column Index" (`_SortColumnIndex_`, Integer), "Sorted Ascending" (`_SortedAscending_`, Boolean), "Rows Per Page" (`_RowsPerPage_`, Integer), and "Dynamic Column Index" for generated columns. | The first four in Widget State, named "<table> <value>". Generated columns aren't in the rebuild. |
| `stateVarCode` | **0x3ebac0** | `<controller>.selectedRows.toList()`, `.sortColumnIndex`, `.sortAscending`, `.rowsPerPage`; `columnIndex` for the dynamic column. | `_ffDataTableControllers['<id>']?.…` with a fallback ([] / 0 / false / 0) when the table hasn't been built yet. |

Test: `data_table_values_are_widget_state_like_the_original`. T2 has 0 errors, with texts bound to
Rows Per Page and the first Selected Row.

# Data Table action · 13 November 2026

Read with `native_function_pseudocode` (code ev_2eb22444…, type switch ev_e8bdd075…) and the
listings of the editors and errors. The rebuild's action only paged the preview (Next / Previous
/ First) and wrote no code.

| Function | Address | What it shows | Rebuild |
|---|---|---|---|
| `dataTableActionProperties` / `actionSummary` | 0xc0dc54 / 0x23c5908 | "Action Type": Control Page, Update Sorting, Update Rows Per Page; summary "Data Table". | `type` parameter with these labels. |
| `_controlPageProperties` | 0xc0e334 | "Page Update Type" (FFDataTableAction_ControlPageType PREVIOUS, NEXT, FIRST, LAST, PAGE_WITH_ROW) and, for the last, "Row Index" ("Specify a given row index. The table will jump to the page containing this row."). | Same; labels Previous / Next / First / Last Page and Page With Row (from the enum names). |
| `_updateSortProperties` / `_updateRowsPerPageProperties` | 0xc0e0d0 / 0xc0df3c | "Column Index", "Is Ascending"; "Rows Per Page" ("NOTE: Currently the only valid options are: [5, 10, 25, 50, 100] This action will select the closest option to one of these numbers"). | Same settings, shown only for their type. |
| `initializeAction` / type switch | 0x11df9d8 / **0xc0e7f8** | A new action is Control Page / NEXT; switching type sets Control Page FIRST, Update Sorting column "0" ascending "true", Update Rows Per Page with an empty value. | Defaults Control Page / Next Page, column 0, ascending, rows per page empty. |
| `createDataTableActionCode` | **0x1146208** | No table → nothing. `<controller>.paginatorController.goToFirstPage();` / `goToLastPage();` / `goToNextPage();` / `goToPreviousPage();` / `goToPageWithRow(<row>);`; `<controller>.updateSort(columnIndex: <i>, ascending: <b>,);`; `<controller>.paginatorController.setRowsPerPage(<n>);` | Same on `_ffDataTableControllers['<id>']?`; the rebuild's FlutterFlowDataTableController has `updateSort`. |
| `dataTableActionErrors` | **0x11b99a0** | "Data Table action for <name> is trying to update a data table that doesn't exist or is dynamic. Simply tap on this issue to fix."; "Row index to jump to in Control Data Table action improperly set."; "Column index in update Data Table sort action improperly set."; "Rows per page in update Data Table action improperly set."; "Data Table action improperly set.". | The first four, in that order. |

Test: `data_table_action_follows_the_original_generator`; T2 0 errors with the action on a
paginated data table.

# Paginated Data Table exported as FlutterFlowDataTable · 13 November 2026

The generator was opened as raw arm64 at 0x464bc0 and read with `native_function_pseudocode`
(ev_3ce01af1…, 1 672 lines, kept as evidence). The parts below were then read from its listing,
with the pool strings resolved. The rebuild used Flutter's PaginatedDataTable before this.

| Function | Address | What it shows | Rebuild |
|---|---|---|---|
| `PaginatedDataTableCodeGen.internalGenerateCode` | **0x464bc0** | `FlutterFlowDataTable<T>(` key, `controller: <controller>,`, `data: <list>,`, ` columnsBuilder: (onSortChanged) => [ … ]`, `, dataRowBuilder: (<item>, <index>, selected, onSelectChanged) => DataRow( color: MaterialStateProperty.all(<index> % 2 == 0 ? <row> : <alternate>,), selected: selected, onSelectChanged: …, cells: [ … ].map((c) => DataCell(c)).toList(), )`, then `emptyBuilder`, `onPageChanged`, `onSortChanged`, `onRowsPerPageChanged`, `paginated`, `selectable`, `hidePaginator`, `showFirstLastButtons`, `minWidth`, `headingRowHeight`, `dataRowHeight`, `columnSpacing`, `headingRowColor`, `sortIconColor`, divider settings (`addHorizontalDivider`, `addTopAndBottomDivider`, `hideDefaultHorizontalDivider`, `horizontalDividerColor`, `horizontalDividerThickness`, `addVerticalDivider`, `verticalDividerColor`, `verticalDividerThickness`) and checkbox colours. "Rebuild on select" wraps it: `onSelectChanged != null ? (val) { onSelectChanged(val); safeSetState(() {}); } : null`. | Same shape and argument names. Rows are `List.generate(<rows>, (index) => index)`: the rebuild has no generated rows for this table yet. |
| column closure | **0x4672c4** | `DataColumn2( label: DefaultTextStyle.merge( softWrap: true, child: <header child>, ), <fixedWidth> <onSort: onSortChanged,> ),`; a bound sortable value gives `onSort: <value> ? onSortChanged : null,`. | Same. |
| `requiredPackagesInternal` / `requiredImportsInternal` | 0x40bec8 / 0x409aa8 | Package `data_table_2`; import `/flutter_flow/flutter_flow_data_table.dart`. | Same package (version `^2.5.15` estimated; resolves to 2.7.2) and import. `flutter_flow_data_table.dart` is the rebuild's own implementation on PaginatedDataTable2, with the parameters the generator writes. |
| `stateVarCode` | 0x3ebac0 | The table's controller in the state, read by the table's values `_SelectedIndexes_` (`.selectedRows.toList()`), `_SortColumnIndex_` (`.sortColumnIndex`), `_SortedAscending_` (`.sortAscending`), `_RowsPerPage_` (`.rowsPerPage`). | `_ffDataTableControllers['<id>'] ??= FlutterFlowDataTableController<int>()`; the controller has those fields. The values aren't offered as widget state yet. |

Test: `data_table_exports_its_headers_and_cells`. T2 shows 0 errors with the table compiled against
data_table_2 2.7.2; the only new remark is the `MaterialStateProperty` deprecation, which the
original also writes.

# ListView action inputs (Old Index, New Index, Scroll Offset, Max Scroll Extent) · 13 November 2026

The original offers "action inputs" (FFVariableSource ACTION_INPUTS) inside some triggers. The
rebuild had none. Functions cut with `extract.py`; the error rules read with
`native_function_pseudocode` (ev_c5f02d89…) and their listing; the others from their listings
with the pool strings resolved.

| Function | Address | What it shows | Rebuild |
|---|---|---|---|
| `ActionInputsModule.generateBaseVariableCode` | 0x110a230 | Dart names: ON_REORDER_OLD_INDEX → `reorderableOldIndex`, ON_REORDER_NEW_INDEX → `reorderableNewIndex` (Integer), ON_SCROLL_PIXELS → `scrollPixels`, ON_SCROLL_MAX_EXTENT → `scrollMaxExtent` (Double), ON_SCROLL_DIRECTION → `scrollDirection`; also the data table (`currentRowIndex`, `columnIndex`, `ascending`, `rowsPerPage`), drag target (`details.data`, `data`) and gesture inputs (`details.delta.dx`…). | The four list inputs; their names are what the On Reorder callback (`int reorderableOldIndex, int reorderableNewIndex`) and outputLocals (0x45d7ec) provide. |
| `ActionInputsModule.displayName` | 0x111d8dc | "Old Index", "New Index", "Scroll Offset", "Max Scroll Extent", "Scroll Direction", "Current Row Index", "Sorted Column Index", "Is Ascending", "Rows Per Page", "Dragged Data", gesture positions… | Same labels. |
| `ActionInputsFrontendModule.hierarchyItems` | 0x11ef2a0 | Grouped under the widget: "Reorderable ListView" (Old Index, New Index) in ON_REORDER; "List View" (Scroll Offset, Max Scroll Extent; Scroll Direction in ON_SCROLL_DIRECTION_CHANGED); "Data Table"; "Drag Target"; "Gesture Detector". | `actions::action_inputs`: the action editor's value menus show them under these group names. |
| `ActionInputsModule.baseVariableErrorMessage` | **0x23f1868** | Scroll Offset / Max Scroll Extent outside a ListView's On Scrolled To End / Start → "Scroll properties are only available for the On Scrolled To End and On Scrolled To Start triggers"; Scroll Direction outside On Scroll Direction Changed → "Scroll direction is only available for the On Scroll Direction Changed trigger"; on a ListView that isn't reorderable → "ListView must be reorderable to use this action input"; then the trigger must be ON_REORDER ("Action input not valid for the current trigger type") and the input Old / New Index ("Action input not supported for this widget type"). | `actions::action_input_errors` for the four list inputs, listed as errors. |
| `ActionInputsFrontendModule.variableSummary` | 0x121fc00 | Summaries "Action Input · Reorderable/Old Index", "Reorderable/New Index", "Scroll Offset"… | Not reproduced (the rebuild shows the name in the field). |

Not reproduced yet: Scroll Direction (it needs FlutterFlow's `ffScrollDirection` extension and
`FFScrollDirection` type), the data table, drag target and gesture inputs.
Test: `list_action_inputs_follow_the_original`; T2 0 errors with Old / New Index in On Reorder
and Scroll Offset / Max Scroll Extent in On Scrolled To End / Start.

# ListView scroll triggers · 13 November 2026

Read with `native_function_pseudocode` on the functions cut at their addresses (raw arm64). The
rebuild's ListView had no scroll triggers.

| Function | Address | Pseudocode | What it shows | Rebuild |
|---|---|---|---|---|
| `ListViewCodeGen.internalGenerateCode` | 0x45b400 (0x45b4c4-0x45b538) | ev_a4e8f3fe… | The ListView reads the actions of ON_SCROLLED_TO_END, ON_SCROLLED_TO_START and ON_SCROLL_DIRECTION_CHANGED ("On Scrolled To End", "On Scrolled To Start", "On Scroll Direction Changed") and wraps the list: wrapInStartAtEnd, then the scroll notification listener, then the metrics listener. | The three triggers on every ListView; the listener goes around the Start at End wrapper. |
| `_wrapInScrollNotificationListener` | **0x45d174** | ev_48daf5bd… | Nothing to do → the list unchanged. Otherwise `NotificationListener<ScrollNotification>(onNotification: (notification) { … return false; }, child: <list>,)` with: end → `if (notification is ScrollEndNotification && notification.depth == 0 && notification.metrics.maxScrollExtent > 0 && notification.metrics.extentAfter <= <T> && notification.metrics.extentAfter <= notification.metrics.extentBefore) { <locals> (() async { <actions> })(); }`; start → the same with `extentBefore <= <T> && extentBefore < extentAfter`; direction → `if (notification is UserScrollNotification && notification.depth == 0 && notification.direction != ScrollDirection.idle && notification.direction != <last>) { <last> = notification.direction; … (() async { <actions> })(); }`. Scroll-offset and visible-item bindings add their own blocks. | Same, with `_ffScrollLastDirections['<id>']`. `<T>` is a pool double (PP+0x537c8) that the snapshot dump doesn't show: **0.0 is an estimate**. `package:flutter/rendering.dart` is imported for ScrollDirection. |
| `outputLocals` | **0x45d7ec** | ev_fa89bc97… | When the actions mention `scrollPixels` / `scrollMaxExtent`: `final scrollPixels = notification.metrics.pixels;` / `final scrollMaxExtent = notification.metrics.maxScrollExtent;` (`0.0` on a positioned list). | Same. The `final scrollDirection = notification.direction.ffScrollDirection;` local and the FFScrollDirection extension are not reproduced. |

The preview doesn't fire these triggers: its lists don't scroll on their own.
Test: `list_scroll_triggers_export_like_the_original_generator`; T2 0 errors with the three
triggers on a Start at End list.

# ListView separator component and start / end spacing · 13 November 2026

Read with `native_function_pseudocode` on the functions cut at their addresses (raw arm64,
as in the section below). The rebuild had only a fixed spacing between items.

| Function | Address | Pseudocode | What it shows | Rebuild |
|---|---|---|---|---|
| `_getSpacingProp` | 0x45f8b4 | ev_981a817a… | The spacing is the list spacing message's value (a double value). | `Props.spacing`. |
| `ListViewCodeGen.internalGenerateCode` (padding) | **0x45b400** (0x45bb94-0x45bd2c) | ev_a4e8f3fe… | With "Apply to Start & End" (list spacing bool 1) and no component separator: `EdgeInsets.symmetric(horizontal:` or `(vertical:` + spacing + `)`, `EdgeInsets.zero` without spacing. Otherwise `EdgeInsets.fromLTRB(` start or 0, …, end or 0 `)` on the list's axis when Start / End Spacing is set (`$_has(5)` 0xdf634, `$_has(6)` 0xd54f0, ev_874d157f…, ev_97818a3e…), else `EdgeInsets.zero`. Separator between items: `SizedBox(` + `width:` (horizontal) or `height:` + spacing + `)`, or the component. | `Gen::list_padding_code`, `Gen::list_separator_code` on ListView, ReorderableListView and ScrollablePositionedList. |
| `_isSeparated` | 0x45e0f0 | ev_93f294d3… | A generated list is separated when it has a spacing separator or a component one. | `.separated` / `separatorBuilder` follow the separator code. |
| `_isSeparatorComponentSetAndValid` | 0x45e4e8 | ev_b1f05ec7… | A component separator counts when its component is set, exists and gets valid parameters. | `model::list_separator_component` (set and existing; never on a reorderable list). |
| `_generateSeparatorComponentCode` | **0x45e210** | ev_0ebbefe9… | `SizedBox(width: <Width or null>, height: <Height or null>, child: <component instance>)`. | Same; the component's parameters take their defaults. |
| `generateDivideSpacingCode` | 0x44717c | ev_abb19fb9… | Static children: `.divide(<separator>)`. | Unchanged (already so). |
| `FFListViewClass.internalPropertyEditors` | 0xd62f48 (`tbz w0, #4` at 0xd63ba8) | (listing) | "List Separator Type" (help "Whether to separate items with fixed spacing or with a custom component.", "Not supported for reorderable lists."), "Component Name" ("The component that will render as a separator between list items."), "Width", "Height"; "Apply to Start & End" ("Applies the same spacing to the start and end of the ListView."); "Start Spacing" ("Applies spacing at the start.") and "End Spacing" ("Applies spacing at the end.") only while it is off. | Same rows; the type labels "Spacing" / "Component" come from the help text. |
| `ListViewCodeGen.projectErrorsInternal` | 0x4df278 | ev_be473c81… | When not reorderable and set to a component: "List View separator requires a component to be selected." / "ListView's separator is set to a non-existent component.". | Same. |

Canvas and preview: a component separator takes its Height (or its own height) between the
items, and the start / end padding is added before the first and after the last item.
Test: `list_separators_and_padding_follow_the_original_generator`; T2 0 errors with a
component-separated list (start 16, end 24) and a list with Apply to Start & End.

# Lists and scroll actions, read with the decompiler · 13 November 2026

Each function below was cut from the original's arm64 slice (`App.framework`, sha256
f83aba2e…) at its own address with `extract.py`, opened with `core_target_open` as raw arm64
code at that address (the whole program is too large for Ghidra, stopped after 4 s, and the
built-in analysis doesn't find Dart functions reached through tables) and read with
`native_function_pseudocode`. Messages were found with `native_strings_find` (for example
"Reorderable List View must have dynamic children." at 0x445e900, ev_d5122f10…) and followed to
their users through the object pool. Values marked "changed" were wrong or estimated before.

| Function | Address | Pseudocode | What it shows | Rebuild |
|---|---|---|---|---|
| `FFScrollToIndex` factory (from `initializeAction` 0x11e125c) | **0x11e12c0** | ev_394d6cce…, ev_fe302835… | A new Scroll To Index action: index = a new FFIntegerValue (0), `alignment = FF_SCROLL_ALIGN_START`, `$_setBool(3, true)` (Animate on), `$_setSignedInt32(4, 250)` (250 ms; raw immediates `mov x2, #4` / `mov x3, #0xfa`). | **Changed**: defaults Start, Animate on, 250 ms (were Unset, off, 100 estimated). |
| `scrollToIndexProperties` | **0xc24770** | ev_570f1e1e… | Duration (int field 4) and Curve (field 5) are built only when `getBF(3)` (Animate) is true. | **Changed**: Duration and Curve are hidden while Animate is off. |
| `FFScrollToPercentage` factory (from `_defaultScrollToPercentage` 0x11e13e0) | **0x11e142c** | ev_c9749d50…, ev_55693f47… | A new Scroll To: `$_setSignedInt32(1, 100)` (100 ms), mode `FF_SCROLL_TO_MODE_PERCENTAGE`, value a boxed double (not readable from the pool). | 100 ms is now sourced (was estimated); the default fraction stays estimated. |
| `scrollToIndexActionCode` | 0x1159960 | ev_3a90adf4… | No target node → ""; CENTER → "0.5" else "0.0"; Animate (bool getter) true → `scrollTo(index, alignment, duration, curve)`, else `jumpTo(index, alignment)`; CURVE_UNDEFINED → "ease", else the enum name in camelCase. | Unchanged (matched). |
| `scrollToIndexActionErrors` | 0x11cc2bc | ev_d5d217cd… | Each check returns at once with a one-error list: improperly set → not a ListView → no generated children → paginated → reorderable (`getBF(5)`) → starts at end → a Scroll To on the same list in the same page or component. | Unchanged (first error only, same order). |
| `scrollTargetSupportsItemBranch` | **0x4094d0** | ev_e5c7186f… | A ListView with generated children, not paginated, and `!reorderable`. | **Changed**: only such lists become ScrollablePositionedList (`actions::supports_item_branch`, `uses_positioned_list`). |
| `scrollBranch` | **0x4089dc** | ev_d5875ee9… | Not a ListView → "unlocked". A list that supports the item branch and is targeted by Scroll To Index → "item" (before anything else); else "pixel" when a Scroll To targets it, it starts at end, or a binding reads its scroll offset; else "item" when a binding reads its visible items; else "unlocked". | Item and pixel cases used by the rules below (the bindings on scroll values aren't in the rebuild). |
| `_supportsScrollToIndex` | **0xbfd8e4** | ev_be353b49… | The Scroll To Index target picker keeps lists that support the item branch and whose branch isn't "pixel". | **Changed**: the picker lists only those (`actions::can_scroll_to_index`). |
| `_startsAtEndAsPlainList` / `nodeStartsAtEnd` | **0x445d70** / 0x408b08 | ev_88366042…, ev_05236baf… | Start at End applies to a ListView whose Start at End value is set, that isn't paginated and isn't a positioned list. | **Changed**: the jump and its state field follow that rule (`codegen::starts_at_end_as_plain_list`). |
| `wrapInStartAtEnd` | 0x45c628 | ev_240eca20… | The `Builder` / `addPostFrameCallback` / `jumpTo(maxScrollExtent)` wrapper, applied once through a per-list flag. | Unchanged (matched). |
| `ListViewCodeGen.internalGenerateCode` | **0x45b400** | ev_a4e8f3fe… | `"primary: false,"` when the ListView's Primary is off; ReorderableListView when reorderable (never `.separated`); `scrollController` instead of `controller`; `proxyDecorator`; `buildDefaultDragHandles: false,` unless DEFAULT_HANDLE; onReorder is the final argument; then wrapInStartAtEnd and the scroll listeners. | **Changed**: `primary: false,` on ListView and ReorderableListView exports; onReorder moved after itemBuilder. |
| `internalGeneratedChildCode` | 0x423b5c | ev_03ddc3bd… | Key `ValueKey("<key>" + '_' + <index>.toString())`; Stack with the handle at centerEnd for a custom handle, MouseRegion + ReorderableDragStartListener for the whole item, else Container. | Unchanged (matched). |
| `_generatePositionedListViewCode` | 0x45cb04 | ev_70faf8ff… | `.builder` when the separator code is empty, else `.separated`; item scroll controller and positions listener after the key. | Unchanged (matched). |
| `ListViewCodeGen.projectErrorsInternal` | 0x4df278 | ev_be473c81… | Reorder + pagination, Start at End + pagination, reorder without generated children, custom handle unset / missing; the separator-component checks run only when the list isn't reorderable; a dynamic list with Shrink Wrap on (or unset) gets an "optimization" hint (listViewShrinkWrap, "Go to <name>."); primary scroll warning. | Errors unchanged; the shrink-wrap hint is not reproduced yet. |
| `_startAtEndLockedTooltip` | 0xd64e7c | ev_9a671013… | Host of the Scroll To Index action (`scrollActionHostTargeting`) or "a binding that reads which of its items are on screen", inside the "Unavailable: … Remove that to turn this on." text, then the help text. | Unchanged (matched). |

Tests: `scroll_to_index_exports_like_the_original_generator` (factory defaults),
`reorderable_lists_export_like_the_original_generator` (`primary: false,`, onReorder last, item
branch and picker rules); T1 300 passed, T2 0 errors.

# ListView: Reorderable, Drag Handle, Start at End · 13 November 2026

Functions cut with `extract.py` (lv-editors, lv-code, gen-child, lv-errors, start-at-end,
starts-at-end, lock-tip in `evidence/editor-chrome-deep20261112/functions/`) and read from their
instruction listings with the pool strings resolved. The rebuild's ListView had none of this.

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `FFListViewClass.internalPropertyEditors` | **0xd62f48** | Section "ListView Properties" ("Layout properties for this ListView."): Axis; List Separator Type (spacing or component, "Not supported for reorderable lists."); Spacing with "Apply to Start & End", Start / End Spacing; Shrink Wrap; Primary; Reverse; "Start at End" (help text recovered); Scroll Physics; "Reorderable" (help text recovered; "Cannot enable reordering when infinite scrolling is enabled."); "Drag Handle" (FFListViewDragMode DEFAULT_HANDLE, WHOLE_ITEM, CUSTOM_WIDGET; help "Default … Entire Item … Custom …"); "Component Name" ("The component to use as the drag handle for reordering.") with its parameters. | Rows "Start at End", "Reorderable", "Drag Handle" (labels Default / Entire Item / Custom taken from the help text) and "Component Name" with the original help texts; the handle component's parameters take their defaults. |
| `_startAtEndLockedTooltip` | 0xd64e7c | When the list is scrolled by index: "Unavailable: <list> is scrolled by index, because of a Scroll To Index action on <host> (or "a binding that reads which of its items are on screen"). Aligning the last item exactly with the bottom of the screen needs the other kind of scrolling, and a list can only use one. Remove that to turn this on." then the help text. | Same tooltip; the switch is disabled (`actions::index_scroll_host`). |
| `ListViewCodeGen.internalGenerateCode` | **0x45b400** | Reorderable: `ReorderableListView` + `.builder`, `scrollController:` instead of `controller:`, `proxyDecorator: (Widget child, int index, Animation<double> animation) => Material(color: Colors.transparent, child: child),`, `buildDefaultDragHandles: false,` unless DEFAULT_HANDLE, `onReorder: (int reorderableOldIndex, int reorderableNewIndex) async { <On Reorder actions> },`. | `Gen::reorderable_list`, inside a `Builder` that holds the generated items. |
| `internalGeneratedChildCode` | **0x423b5c** | Each item keyed `ValueKey("<item key>" + '_' + <index>.toString())`: custom handle → `Stack(key:, children: [<item>, Positioned.fill(child: Align(alignment: AlignmentDirectional.centerEnd, child: MouseRegion(cursor: SystemMouseCursors.grab, child: ReorderableDragStartListener(index:, child: <handle>,),),),),],)`; whole item → `MouseRegion(key:, cursor: SystemMouseCursors.grab, child: ReorderableDragStartListener(index:, child: <item>,),)`; else `Container(key:, child: <item>,)`. | Same; the item key is the template widget's id. |
| `wrapInStartAtEnd` / `nodeStartsAtEnd` | **0x45c628** / 0x408b08 | `Builder(builder: (context) { WidgetsBinding.instance.addPostFrameCallback((_) { if (<start at end> && !<applied> && (<controller>?.hasClients ?? false)) { <applied> = true; <controller>!.jumpTo(<controller>!.position.maxScrollExtent); } }); return <list>; },)`; not for a list scrolled by index. | Same, with `_ffStartAtEndApplied['<id>']` and `_ffScrollControllers['<id>']`; the list gets a scroll controller. |
| `ListViewCodeGen.projectErrorsInternal` | **0x4df278** | In order: "Reorderable List View cannot use Infinite Scrolling."; "Start at End isn't supported on infinite-scrolling lists."; "Reorderable List View must have dynamic children."; custom handle: "Custom drag handle requires a component to be selected." / "ListView's drag handle is set to a non-existent component."; separator component: "List View separator requires a component to be selected." / "ListView's separator is set to a non-existent component."; nested dynamic children warning; shrink-wrap optimisation hint; primary scroll warning. | The reorder, Start at End and drag-handle errors; Scroll To Index now also reports "… isn't supported on reorderable lists." and "A list can't use both Start at End and Scroll To Index.". |
| Triggers | 0x45b400 | ON_REORDER ("On Reorder"); also ON_SCROLLED_TO_END, ON_SCROLLED_TO_START, ON_SCROLL_DIRECTION_CHANGED ("On Scrolled To End", "On Scrolled To Start", "On Scroll Direction Changed", wrapped by _wrapInScrollNotificationListener 0x45d174 / _wrapInScrollMetricsListener 0x45cfc0). | "On Reorder" on a reorderable ListView; the scroll triggers are not reproduced yet. |

Canvas and preview: Flutter's ReorderableListView on desktop and web adds a `drag_handle` icon
(24) at the end of each item, 8 from the edge, when the default handles are kept; the canvas
draws it (colour Primary Text is an estimate). Dragging items in the preview is not reproduced.
Not reproduced yet: the separator component, start / end spacing, the scroll triggers, the
visible-item values, and the old / new index as action inputs (`reorderableOldIndex`,
`reorderableNewIndex`, ActionInputsModule.generateBaseVariableCode 0x110a230).
Tests: `reorderable_lists_export_like_the_original_generator`,
`list_view_settings_report_the_original_errors`; T2 0 errors with three reorderable lists and two
Start at End lists.

# Scroll To Index action and positioned lists · 13 November 2026

Functions cut with `extract.py` (sti-props, sti-code, sti-errors, lv-positioned, lv-code in
`evidence/editor-chrome-deep20261112/functions/`) and read from their instruction listings with
the pool strings resolved. The rebuild had no Scroll To Index action.

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `ScrollToIndexClass` properties | 0xc24770 | "Index" (an integer value), "Alignment" (Unset, FF_SCROLL_ALIGN_START, FF_SCROLL_ALIGN_CENTER), "Animate", "Duration (ms)", "Curve" (FFCurve, Unset); without a target list: "No dynamic ListView present to control. Scroll To Index requires a generated list that is not paginated or reorderable." | `scroll_to_index` parameters; defaults now read from the factory 0x11e12c0 (Start, Animate on, 250 ms; see the section above). |
| `scrollToIndexActionCode` | **0x1159960** | No target: nothing. Alignment `0.5` for CENTER, else `0.0`. Not animated: `if (<c>.isAttached) { <c>.jumpTo(index: <i>, alignment: <a>); }`; animated: `if (<c>.isAttached) { await <c>.scrollTo(index: <i>, alignment: <a>, duration: Duration(milliseconds: <ms>), curve: Curves.<curve>,); }`, Unset curve = `ease`. `<c>` is the list's ItemScrollController (itemScrollControllerName 0x45cf40). | Same, with `_ffItemScrollControllers['<id>']` (the rebuild keeps controllers in maps keyed by widget id). |
| `_generatePositionedListViewCode` | **0x45cb04** | `ScrollablePositionedList.builder(` (`.separated` when the list has a separator) with the key, `itemScrollController: <c>,` `itemPositionsListener: <l>,` then the list's arguments (padding, direction, physics, separatorBuilder `(_, __) => `, item builder). | `Builder` holding the generated items, then `ScrollablePositionedList.builder` / `.separated` with both controllers, padding, shrinkWrap, direction, itemCount, separator and the item; Additional Properties go into it, except `primary`, which the package has no argument for. |
| `scrollableStateCode` | 0x496b58 | `final ItemScrollController <c> = ItemScrollController();` and `final ItemPositionsListener <l> = ItemPositionsListener.create();` in the state. | `_ffItemScrollControllers` / `_ffItemPositionsListeners` maps, declared only where such a list is. |
| `nodeUsesPositionedList` | 0x408994 | A list uses the positioned list when its scroll branch is `item` (targeted by Scroll To Index); package `scrollable_positioned_list`. | `actions::index_scroll_targets`; the package is added with the action (version ^0.3.8 estimated). |
| `ScrollToIndexActionCodeGen.projectErrorsInternal` | **0x11cc2bc** | In order: list missing or in another page / component → "Scroll To Index action improperly set."; not a ListView → "Scroll To Index is only supported on ListView."; no generated children (nodeHasDynamicChildren 0x1886fc) → "Scroll To Index requires a dynamic (generated) list."; pagination on (isPaginationEnabled 0x188474) → "Scroll To Index isn't supported on infinite-scroll lists."; reorderable → "… isn't supported on reorderable lists."; Start at End (nodeStartsAtEnd 0x408b08) → "A list can't use both Start at End and Scroll To Index."; also a Scroll To target → "A list can't use both Scroll To and Scroll To Index." | All, as errors; the reorderable and Start at End cases can't arise yet since the rebuild's ListView has neither option. |

Seen on the way and not reproduced yet: the ListView's reorderable mode (`ReorderableListView`,
`onReorder: (int reorderableOldIndex, int reorderableNewIndex) async {`, drag handles,
`proxyDecorator`, lv-code 0x45ba58…), "Start at End", and the list's visible-item values
(`_FirstVisibleIndex_`, `_LastVisibleIndex_`, `_VisibleIndexes_`, `_ScrollOffset_`,
`_ScrollMaxExtent_`).

Preview: the rebuild's lists don't scroll on their own, so the page moves until the item's top
is at the start (or the middle, for Center) of the screen. Tests:
`scroll_to_index_exports_like_the_original_generator`, `scroll_to_index_reports_the_original_errors`;
T2 0 errors with a Scroll To Index on a generated ListView.

# Scroll To action and scroll controllers · 13 November 2026

Functions cut with `extract.py`; the generator read with `native_function_pseudocode`
(ev_2b056ce5…). The rebuild's "Scroll To" (Top / Bottom, exported as a comment) was not the
original's action. The action inventory also missed four classes not named *ActionClass:
the original has 94 action classes.

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `scrollToPercentageProperties` | 0xc26128 | Target scrollable ("No scrollable widgets present to control."), "Offset Type" (FFScrollToMode PERCENTAGE or PIXELS), "Scroll To (0-1)" / "Scroll To (px)", "Pixel offset", "Duration (ms)", "Curve" (FFCurve, Unset). | `scroll_to` parameters (duration 100 ms is an estimate); old Top / Bottom calls read as 0 / 1. |
| `scrollToPercentageActionCode` | **0x1159d5c** | No target: nothing. Pixels: `(<px>).clamp(0.0, <c>!.position.maxScrollExtent)`; fraction: `0` when 0, the maximum when 1, else `<max> * (<f>)`, then `(<that>) + (<offset>)` when a pixel offset is set; written as `await <c>?.animateTo(<offset>, duration: Duration(milliseconds: <ms>), curve: Curves.<curve>);`, Unset curve = `ease`. | Same, in `dart_lines`. |
| `scrollableControllerCode` / `scrollableInitStateCode` / `scrollableDisposeCode` | 0x445b04 / 0x496a74 / 0x496990 | A targeted scrollable gets `controller: <c> ??= PrimaryScrollController.maybeOf(context) ?? ScrollController()`, the state creates `ScrollController()` and disposes it, unless an app bar needs the primary controller. | `_ffScrollControllers['<id>'] ??= ScrollController()` on ListView, GridView and scrollable Column / Row / Flex targets, disposed with the page. |
| `ScrollToIndexClass` | 0xc24720, code 0x1159960, errors 0x11cc2bc | Index, Alignment (start / center), Animate, Duration, Curve; needs a generated ListView built as a ScrollablePositionedList; errors "Scroll To Index is only supported on ListView.", "… requires a dynamic (generated) list.", "… isn't supported on infinite-scroll lists.", "… on reorderable lists.", "A list can't use both Start at End and Scroll To Index.", "A list can't use both Scroll To and Scroll To Index.". | Not yet. |

The preview applies the fraction to the page's furthest offset once the page is measured.
Test: `scroll_to_exports_like_the_original_generator`; T2 0 errors with a Scroll To on a
scrollable Column.

# Scrollable Column, Row and Flex · 13 November 2026

Functions cut with `extract.py`; read with `native_function_pseudocode` (Column defaults
ev_52286cfb…, hasPrimaryScroll ev_9bb1424c…); the flex generator's scroll branch read from
its instruction listing. The rebuild had no scrolling for these widgets.

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `ScrollableProperty` | 0x24bfb7c | "Scrollable": "Whether the contents of this widget are scrollable." | `ScrollSettings.scrollable` on Column, Row and Flex. |
| `FFColumnClass` / `FFRowClass` / `FFFlexClass` editors | 0xcebf74 / 0xe12c10 / 0xd39f5c | Column: Primary (help), Scroll Physics ("Controls how the column responds to user drag input."), Use Intrinsic Width (help); Row: Scroll Physics, Use Intrinsic Height; Flex: Scroll Physics. | Panel rows with their help texts. |
| `FFColumn` factory / `FFColumnClass.defaultProto` | 0xd1e364 / 0xee3340 | Fields crossAxisAlignment, mainAxisAlignment, minSizeValue, primary, scrollable; a new Column sets one switch on. | Primary on, not scrollable (which switch the default sets is inferred). |
| `generateInternalCodeFlex` | **0x4449f8** | The flex, in `IntrinsicWidth(child:)` / `IntrinsicHeight(child:)` when asked, inside `SingleChildScrollView(` with `scrollDirection: Axis.horizontal,` for a row, `primary: false,`, `physics: const Bouncing / Clamping / NeverScrollable / AlwaysScrollable ScrollPhysics(),` (FFScrollPhysics BOUNCING, CLAMPING, NEVER, ALWAYS), a controller when scroll actions need one, and Scrollbar / ScrollConfiguration wrappers per theme. | Export of the wrapper, primary, physics and intrinsic size; the controller, the always-scrollable case for pull-to-refresh and the scrollbar wrappers are not reproduced. |
| `hasPrimaryScroll` / `hasPrimaryScrollDescendant` / `FlexCodeGen.projectErrorsInternal` | **0x4ad9fc** / 0x4ad5e0 / 0x4b2a10 | A Column is a primary scroll view when scrollable (field 3) and primary (field 4); a ListView when its primary field is on. A primary scroll view holding another: "Multiple primary scrollable widgets nested within each other. Typically only one should be set as primary." | `model::is_primary_scroll` and an issue (warning). |

Test: `scrollable_flex_widgets_export_like_the_original`; T2 0 errors with a scrollable
Column, Row and Flex.

# Carousel settings · 13 November 2026

Functions cut with `extract.py`, read with `native_function_pseudocode` (defaults
ev_cb3a5786…, CarouselCodeGen ev_9e9b90b6…). The rebuild's Carousel panel ("Item width",
"Spacing" and a sentence about slides) was invented and is replaced.

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `FFCarouselClass.defaultProto` | **0xee1010** | Initial page index 1 (Smi 2), viewport fraction and shrink factor (boxed Doubles), loop on, width and height (boxed), items not wrapped in Center, auto play off with transition 800 ms (Smi 0x640) and delay 4000 ms (Smi 0x1f40), replay off, axis horizontal, three pages. | `CarouselSettings::default()`; fraction 0.5 and shrink 0.25 are estimates. |
| `FFCarouselClass.internalPropertyEditors` | 0xccb064 | "Carousel Properties" ("Appearance and behavior properties for this carousel."): Width, Height, Axis, Initial index, Loop carousel contents, Wrap items in Center widget, Viewport fraction, Shrink factor; "Auto Play Properties" ("Auto Play Options."): Enable auto play, Animation Settings (Duration, Delay), Replay after last item; with their help texts. | Carousel section of the panel. |
| `CarouselCodeGen.internalGenerateCode` | **0x422410** | `Container(width, height, child: CarouselSlider(items, carouselController: <c> ??= CarouselSliderController(), options: CarouselOptions(initialPage: max(0, min(<i>, <n> - 1)), viewportFraction, disableCenter: !center, enlargeCenterPage: shrink != 0, enlargeFactor: shrink, enableInfiniteScroll: loop, scrollDirection, autoPlay, and when auto play is on autoPlayAnimationDuration: Duration(milliseconds: d), autoPlayInterval: Duration(milliseconds: (d + delay)), autoPlayCurve: Curves.linear, pauseAutoPlayInFiniteScroll: !replay)))` (duration and delay default to 800 and 4000 via withDefaultValue). | Export; controllers kept in the page state only where a carousel is. |

Canvas: the item in focus takes the viewport fraction, the others are scaled down by the
shrink factor; loop, centring, axis and initial index are honoured. Test:
`carousel_exports_like_the_original_generator`; T2 0 errors.

# PageView settings · 13 November 2026

Functions cut with `extract.py`; PageViewCodeGen read with `native_function_pseudocode`
(ev_28a692d7…). The rebuild's PageView panel showed an invented sentence; it now has the
original's settings.

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `FFPageViewClass.defaultProto` | **0xee8484** | Initial page index, width and height, margin, indicator alignment and padding, dot sizes, spacing and radius (boxed pool Doubles), indicator colours ACCENT_1 (inactive) and PRIMARY (active), axis FF_AXIS_HORIZONTAL, three pages. | `PageViewSettings::default()`: colours and axis decoded; sizes, alignment (-1, 1), paddings, margin and "Update on Swipe" on are estimates. |
| `FFPageViewClass.internalPropertyEditors` | 0xd6c26c | "Page View Properties" ("Appearance and behavior properties for this PageView."): Width, Height, Axis, Allow swipe scrolling, Keep Page State Alive, Update <name> on Swipe, Margin, Initial Page Index; "Indicator Properties": Show Indicator, Indicator Alignment, Padding, Active Color, Inactive Color, Dot Width, Dot Height, Expansion Factor, Spacing, Border Radius, Outline; with their help texts. | PageView section of the panel. |
| `PageViewCodeGen.internalGenerateCode` | **0x463644** | `Container(width, height, child: Stack(children: [ [Padding(margin)] PageView(controller: <c> ??= PageController(initialPage: max(0, min(<i>, <n> - 1))), onPageChanged, scrollDirection, physics: const NeverScrollableScrollPhysics() when swiping is off, children), Align(alignment, child: Padding(child: smooth_page_indicator.SmoothPageIndicator(controller, count, axisDirection, onDotClicked: animateToPage(i, 500 ms, Curves.ease), effect: ExpandingDotsEffect(expansionFactor …) when the factor is above 1.0 else SlideEffect(…), spacing, radius, dotWidth, dotHeight, dotColor, activeDotColor, paintStyle: fill or stroke for Outline))) ]))`. Package smooth_page_indicator, imported with that prefix. | Export; the controller is kept in the page state (`_ffPageControllers`, disposed) and the initial page is clamped when written. |
| `shouldWrapInKeepAliveWidget` | 0x18d9e8 | PageView children with keep-alive on are wrapped in `KeepAliveWidgetWrapper`. | Same. |

Test: `page_view_exports_like_the_original_generator`; T2 0 errors (smooth_page_indicator
1.2.1 resolved). Capture: `evidence/page-view-deep20261113/captures/`.

# EasterEgg, PageView and Carousel pages · 12 November 2026

Functions cut with `extract.py`, read with `native_function_pseudocode` (createDefaultPage
ev_4a13eb2c…, PageView deleteChild ev_848dae94…); callers found with
`evidence/child-slot-deep20261112/find_callers.py`.

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `FFEasterEggClass` | 0xee4a10, name 0x11701d8, icon 0xc3e72c | A widget named "FrostyFun" (FontAwesome regular 0xf2dc), with an empty default proto and no build, generator or palette entry of its own. | Not added: it does nothing. |
| `showFFDC2024EasterEggDialog` | 0x1e00320, called from `ColorWidgetState._submitHex` 0x1e022d0 and two colour closures | Typing "#ffdc", "ffdc" or "#00ffdc" as a hex colour logs `show_ffdc_2024_easter_egg_dialog` and opens a "Nice find" dialog promoting tickets to the FlutterFlow Developers Conference 2024, with a ticket picture and an online promo code ("Generating promo code", "Register here"). | Not reproduced: a past promotion of the brand that depends on an online promo-code service. |
| `FFPageViewClass.createDefaultPage` / `FFCarouselClass.createDefaultChild` | **0xee8804** / 0xee12b8 | A Column wrapped by `createPlaceholder` (0xd06574) in a PlaceholderWidget page; three in each default proto (0xee8484 / 0xee1010). | `extra::default_children` for PageView and Carousel (the Carousel's three sample pictures were not the original's). |
| `FFPageViewClass.deleteChild` / `FFCarouselClass.deleteChild` | **0xba0bd8** / 0xba0770 | One page left: "Cannot delete the only page"; otherwise the page is removed. | `delete_selected`. |

Test: `page_view_and_carousel_pages_follow_the_original`; T2 0 errors with both widgets.

# Component Child Widget parameters and ChildSlot · 12 November 2026

Opened with `core_target_open` (App `f83aba2e…e0`); functions cut with `extract.py`, the
generator read with `native_function_pseudocode` (ChildSlotCodeGen ev_4c5cf315…).

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `parameterTypeTitle` / `allowedWidgetClassParametersMap` | 0x111e990 / 0xbcc298 | Parameter type ChildSlotParam is titled "Child Widget" and offered with `includeChildWidget` (component parameters). | `VarType::ChildWidget` ("Child Widget", Dart `Widget`), offered only in Component Parameters (`variables_ui_with`); not bindable, not in instance argument fields. |
| `PaletteElementWidgetFromChildSlot` / `buildChildSlotNode` | 0x27db888 / 0x27dbbc0 | Inside a component the palette offers each Child Widget parameter (Material 0xe1a9) and builds a ChildSlot node with the default preview size. | "CHILD WIDGETS" section in the component palette; `Kind::ChildSlot` (`label` = parameter). |
| `FFChildSlotClass.defaultProto` / `defaultChildSlotPlaceholderDimensions` | 0xee2a90 / 0x5560dc | Preview width and height from boxed pool Doubles. | 100 × 100, estimated. |
| `FFChildSlotClass.internalPropertyEditors` | 0xce0940 | "Preview Dimensions": Width, Height ("Dimensions of the placeholder shown in the component editor"). | `child_slot::panel` (formerly `right::child_slot_props`). |
| `FFChildSlotClass.internalBuild` | 0xb64fb0 | Dotted box (radius 4) reading "Child Widget" at the preview size; in an instance the slot's content. | Canvas: the slot's `build` (`widgets/child_slot.rs`), the instance's content built by `component_ref::build` (formerly `Renderer::slots` / `with_component`, deleted). |
| `addChildSlotPlaceholders` | 0x54fb74 | A placed component gets one PlaceholderWidget child per child slot. | `FlowApp::add_component`, `extra::sync_child_slots` (on opening and when parameters change). |
| `ChildSlotCodeGen.internalGenerateCode` / `childSlotNullability` | **0x430ae4** / 0x41a404 | Non-nullable: `widget.<name>`; nullable without default child: `widget.<name> ?? const SizedBox.shrink()`; with a default child: `widget.<name> ?? <child>`. | Nullable form (the rebuild's component parameters are all nullable); default children not modelled. |
| `childSlotFieldsCode` | 0xb81a3c | `required this.<name>` + `final Widget <name>;` or `this.<name>` + `final Widget? <name>;`. | Nullable form. |
| `_generateChildSlotParamsCode` | 0x188e10 | The instance passes `<name>: <slot content>` or `<name>: const SizedBox.shrink()`. | Same. |
| `childSlotDeleteMessage` | 0xba1710 | "Can only delete child widgets by navigating inside the component". | `delete_selected`. |
| `_orphanedChildSlotErrors` | 0x13f546c | 'Child Widget "<name>" references a parameter that no longer exists. Delete this node or re-add the parameter.'; 'Component "<name>" on <page> references child widget slot "<slot>" that no longer exists.'. | Issues list (errors). |

Test: `child_widget_parameters_follow_the_original`; T2 0 errors with a filled slot.

# Slidable List Tile and its actions · 12 November 2026

Opened with `core_target_open` (App `f83aba2e…e0`); functions cut with `extract.py`, the
ListTile generator read with `native_function_pseudocode` (ev_f58d0bdf…). In the original
a Slidable List Tile is a ListTile with "Slidable" on and SlidableActionWidget children;
the rebuild's single built-in action was not that model and is replaced (old projects
keep their action as a child, `extra::upgrade_slidable_tiles`).

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `FFSlidableListTileClass.defaultProto` | **0xee7280** | ListTile on SECONDARY_BACKGROUND, title "Title" in TITLE_LARGE, subtitle "Subtitle" in LABEL_MEDIUM, a border radius and padding from boxed pool Doubles, one default action. Name "SlidableListTile" (0x11701fc), icon NewFFIcons 0xe932. | Defaults (new `Props.subtitle_style`); radius and padding left as they were (unreadable Doubles). |
| `FFSlidableActionWidgetClass.defaultProto` / `createDefaultSlidableActionWidget` | **0xeeaea8** / 0xd62af0 | Text "Delete", colour ERROR, icon Material 0xf696 (delete_outline_rounded). Icon of the widget: Material 0xe385. | `Kind::SlidableActionWidget`. |
| `FFListTileClass.internalPropertyEditors` | 0xd60b04 | "Slidable Properties" ("Toggle whether this ListTile is slidable and add slidable actions."): Slidable switch, "Add Action". | `right::slidable_properties` on ListTile and Slidable List Tile (switching turns one into the other). |
| `FFSlidableActionWidgetClass.internalPropertyEditors` | 0xe18a8c | "Slidable Action Widget Properties" ("Appearance properties for this Slidable Action Widget."): Text, Color, Icon. | `right::slidable_action_props`. |
| `ListTileCodeGen.internalGenerateCode` | **0x45ab84** | `Material(color: Colors.transparent, child: ListTile(leading, title, subtitle, trailing, tileColor, shape, dense, contentPadding))`; when slidable `Slidable(endActionPane: ActionPane(motion: const ScrollMotion(), extentRatio: <actions × 0.25>, children: [...]), child: …)`. | Export and canvas (pane width = actions × 0.25 of the tile). |
| `SlidableActionWidgetCodeGen.internalGenerateCode` | 0x474864 | `SlidableAction(label, backgroundColor, icon, onPressed: <On Tap actions>)`, or `onPressed: (_) { print('<name> pressed ...'); }` without actions; allowed triggers On Tap, On Double Tap, On Long Press (0x413f6c); package flutter_slidable (0x40c1bc). | Same. |
| `shouldAddChildInternal` / `deleteChild` / `projectErrorsInternal` / `allowedParents` | 0xb9e424 / 0xba0ac8 / 0x4df14c / 0x121c820 | "Add a SlidableActionWidget in the ListTile "Slidable Properties""; "Cannot delete the only SlidableActionWidget. If you do not want this ListTile to be slidable, uncheck the slidable box in the ListTile "Slidable Properties""; "ListTile is slidable but has no Slidable Actions"; actions only in a ListTile. | `Node::refusal`, `delete_selected`, issues list. |

Tests: `slidable_list_tile_follows_the_original`, `slidable_list_tile_rules_follow_the_original`;
T2 0 errors with a two-action tile. Captures: `evidence/slidable-deep20261112/captures/`.
Not reproduced: running an action's flow by tapping it in the preview.

# Paginated Data Table headers and cells, Tab Bar rules · 12 November 2026

Opened with `core_target_open` (App `f83aba2e…e0`); functions cut with `extract.py` and
read with `native_function_pseudocode` (Tab deleteChild ev_b0e24536…, keep-alive
ev_78ab3a8e…, table children ev_2ad3f0b2…, default header ev_66bfd3b8…, table defaults
ev_13956f92…). Proto field names come from the getters' field indexes
(`evidence/tab-bar-deep20261112/getter_fields.py`) and the factory's named parameters.

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `FFTabBarClass.deleteChild` | **0xba12fc** | Two children or fewer: "Cannot delete the only tab"; an odd position: "Cannot delete a tab view, only tabs."; otherwise the tab and the page after it go. | `FlowApp::delete_selected`. |
| `TabBarCodeGen.projectErrorsInternal` | **0x4e4544** | No children: "TabBar has no tabs"; a tab position that isn't a Tab or a page position that isn't a PlaceholderWidget: "TabBar is improperly configured. You may need to delete and rebuild it.". | Issues list (errors). |
| `shouldWrapInKeepAliveWidget` / `wrapInKeepAliveWidget` | **0x18d9e8** / 0x18d980 | A child of a TabBar with keepAlive that isn't a Tab is exported as `KeepAliveWidgetWrapper(builder: (context) => …, )`. | Pages wrapped; the rebuild's own `KeepAliveWidgetWrapper` (AutomaticKeepAliveClientMixin) is in flutter_flow_util.dart. |
| `FFPaginatedDataTableClass.createDefaultChildren` | **0xee8d70** | Three headers ("headers") and three data row cells ("columns"). | `extra::default_children`; headers first, then cells (`model::data_table_parts`). |
| `_createDefaultHeader` / `_createDefaultDataRowCell` | **0xd06f70** / 0xd06dbc | A DataTableHeader holding `Text("Edit Header <i + 1>")` in LABEL_LARGE; a `Text("Edit Column <i + 1>")` in BODY_MEDIUM. | `extra::default_table_header`, `extra::default_table_cell`. |
| `FFPaginatedDataTableClass.defaultProto` | **0xee8874** | numColumns 3; heading row PRIMARY, row SECONDARY_BACKGROUND, alternate row PRIMARY_BACKGROUND, sort icon PRIMARY; divider switches true / false / true; divider colours SECONDARY_BACKGROUND; checkbox colours 0, 0 and three Color(0x8A000000); heights, spacing, radius and thicknesses from boxed pool Doubles (PP+0xaf118, +0x1fbc0, +0x59f78, +0x24c20, +0x1d808). | `DataTableSettings::default()`; 56 / 48 / 20, radius 8 and thickness 1 are estimates; which switch is which and the checkbox colour order are inferred from the editor order. |
| Proto field indexes | getters 0x3f7c70… | numColumnsValue 32, borderRadius 15, minWidth 7, headingRowColor 39, alternateRowColor 41, addHorizontalDivider 43, addTopAndBottomDivider 44, hideDefaultHorizontalDivider 45, horizontalDividerColor 46, horizontalDividerThickness 47, addVerticalDivider 48, checkbox colours 51-55. | Settings names follow them. |
| `FFPaginatedDataTableClass.internalPropertyEditors` | 0xd6eb40 | Paginated Data Table Properties (Number of Columns, Number of Rows (Optional), UI Builder Number of Rows (Optional), Paginated, Selectable, Rebuild Page on Select, Hide Paginator, Show First And Last Buttons), Layout Properties (Table Width, Table Height, Min Width, Header Row Height, Data Row Height, Column Spacing), Style Properties (Header Row Color, Row Color, Alternate Row Color, Sort Icon Color, Border Radius, horizontal and vertical dividers), Selectable Checkbox Properties; help texts. | `right::table_sections`. |
| `FFDataTableHeaderClass.internalPropertyEditors` | 0xd07194 | "Data Table Header Properties": Width, Sortable (help on "On Sort Changed"). | `right::table_header_props`. |
| `shouldAddChildInternal` / `deleteChild` / `allowedParents` | 0xb9e4d4 / 0xba0ce4 / 0x121c59c | "Cannot add a widget directly to the Paginated Data Table widget."; "Cannot delete header or cell data widgets. You are free, however, to modify their contents."; headers live in DataTable or PaginatedDataTable. | `Node::can_take`, `Node::refusal`, `delete_selected`. |
| `PaginatedDataTableCodeGen` | 0x464bc0, imports 0x409aa8, package 0x40bec8 | Exports FlutterFlowDataTable (`/flutter_flow/flutter_flow_data_table.dart`, package data_table_2) fed by a list. | Not reproduced: the export uses Flutter's PaginatedDataTable with each header's widget as a column label, the cell widgets for every row and the colours, heights, spacing, checkbox and divider settings. |

Old projects' column names (`options`) become header labels (`extra::upgrade_data_tables`).
Tests: `tab_bar_rules_follow_the_original`, `data_table_is_made_of_headers_and_cells_like_the_original`,
`data_table_exports_its_headers_and_cells`, `saved_data_tables_become_headers_and_cells`;
T2 0 errors. Captures: `evidence/data-table-deep20261112/captures/`.

# Tab Bar made of tabs and pages · 12 November 2026

Opened with `core_target_open` (App `f83aba2e…e0`); `FFTabBarClass`, `FFTabClass`,
`FFPlaceholderWidgetClass`, `TabBarCodeGen` and `TabCodeGen` found by name, cut with
`extract.py`, read with `native_function_pseudocode` (defaults ev_dc2457e2…, default tab
ev_80c45eec…, default page ev_276ef879…, tab split ev_931e63fb…, Tab code ev_3ed61696…,
TabBar code ev_bbfe117f…). The rebuild's earlier Tab Bar (labels in a list, one child per
page) was not the original's model and is replaced; old projects are converted on opening
(`extra::upgrade_tab_bars`).

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `FFTabBarClass.defaultProto` | **0xeee874** | Label colour PRIMARY_TEXT, unselected label colour SECONDARY_TEXT, label and unselected styles TITLE_MEDIUM, indicator PRIMARY, fill ACCENT_1, idle fill ALTERNATE, border PRIMARY, idle border ALTERNATE, border width **2.0**, radius **8.0** (fmov), style INDICATOR, a button margin and an all-sides padding from boxed pool Doubles PP+0x24c20 / PP+0x4558, then three tab + page pairs. | `TabBarSettings::default()`; margin 8/0/8/0 and padding 4 are estimates (the boxed Doubles aren't readable statically). |
| `createDefaultTab` / `createDefaultTabView` | **0xeeed80** / **0xeeec98** | A Tab labelled `"Tab " + (index + 1)`; a PlaceholderWidget holding a Column. | `extra::default_tab`, `extra::default_tab_page`. |
| `FFTabClass.defaultProto` | 0xeee7bc | "Example Tab". | Same. |
| `tabChildren` / `tabViewChildren` | **0x47c144** / 0x47c040 (closure 0x47c1dc) | Children alternate: tabs at even positions (`index % 2 == 0`), pages at odd ones. | `model::tab_bar_parts`. |
| `FFPlaceholderWidgetClass` | 0xb86440, 0xbf969c, 0x121c6ec; code 0x46b140 | A page slot of a TabBar, PageView or Carousel; draws its child or a dotted box; tree label "TabBar Page" / "PageView Page" / "Carousel Page" / "SwipeableStack Page" + " · " + child; exports the child or `Container()`. | PlaceholderWidget is now that slot (it was a Flutter `Placeholder` box, not in the palette). |
| `TabBarCodeGen.internalGenerateCode` | **0x47ab14** | `Column(children: [ bar, Expanded(child: TabBarView(controller, physics, children: [pages])), ])`, bar above or below ("Tab Bar Position"); bar = `Align(alignment: Alignment(x, 0), child: TabBar(…))` for INDICATOR, else `FlutterFlowButtonTabBar(useToggleButtonStyle: style == TOGGLE_BUTTON, …)`; isScrollable, tabAlignment (scrollable: start or center), labelColor, unselectedLabelColor, labelPadding, labelStyle, unselectedLabelStyle, indicatorColor, indicatorWeight, background/border colours, borderWidth, borderRadius, elevation, buttonMargin, padding, tabs, `onTap: (i) async { [ … ][i](); }`; "Prevent Swiping" gives `physics: const NeverScrollableScrollPhysics()`. | Reproduced; the controller lives in a `DefaultTabController` instead of the page model. |
| `TabCodeGen.internalGenerateCode` | **0x47a544** | `Tab(text, icon, iconMargin)`; with "Align Horizontally" `Row(mainAxisAlignment: MainAxisAlignment.center, children: [icon or Padding(padding: margin, child: icon), Tab(text)])`. | `Gen::tab_code`. |
| `TabBarCodeGen.requiredImportsInternal` | 0x40a5cc | Button styles import `/flutter_flow/flutter_flow_button_tabbar.dart`. | Import and the rebuild's own `flutter_flow_button_tabbar.dart` (same arguments as the original's template, written for this export). |
| `FFTabBarClass.internalPropertyEditors` | 0xe24c48 | Label Properties (Label Padding, Selected/Unselected Color, Label Style, Custom Unselected Label Style); Tab Properties (Tab Bar Style; Color, Weight; Fill/Idle Fill/Border/Idle Border (Div Border for toggle) Color, Border Width, Border Radius, Elevation, Button Margin); General Properties (Initial Tab Index, Tab Bar Position, Tab Bar Scrollable, Tab Bar Horizontal Alignment, Tab Bar Margin, Prevent Swiping To Switch Tabs, Keep Tab State Alive) with their help texts. | `right::tab_bar_sections`. |
| `ActiveTabProperty` | 0x1fe9394 (+ 0x1fe9b3c) | "Active Tab" ("Choose which tab is currently active in the editor."), "+ Add Tab" adds a default tab and page. | `right::active_tab`; the canvas shows that tab. |
| `FFTabClass.internalPropertyEditors` | 0xe23714 | Label: Text, "Edit Label Style" ("You can edit the label style from the TabBar properties. Click here to do so."); Icon ("Tab icon type, size, and color."): Icon, Icon Size, Icon Color, Align Horizontally, Icon Margin. | `right::tab_props`. |
| `shouldAddChildInternal` / `shouldBeAdded` / `deleteChild` | 0xb9eb1c / 0xc8d5b0 / 0xba12fc | "Add a tab in the "Active Tab" selector"; "Cannot place a Tab Bar inside another Tab Bar"; "Cannot delete the only tab", "Cannot delete a tab view, only tabs.". | The first two are enforced; deleting rules not yet. |
| `TabBarCodeGen.projectErrorsInternal` | 0x4e4544 | "TabBar has no tabs"; "TabBar is improperly configured. You may need to delete and rebuild it.". | Not yet in the issues list. |
| `FFTabClass` icon | 0xc3e990 (base class) | Material 0xe047. | Same. |

Canvas: Flutter's tab heights (46, 72 with an icon above the label) and the default
10 below a tab icon. Tests: `tab_bar_is_made_of_tabs_and_pages_like_the_original`,
`tab_bar_exports_like_the_original_generator`, `saved_tab_bars_become_tabs_and_pages`;
T2 (0 errors) exports an indicator Tab Bar with icons and a tappable tab and a
toggle-button Tab Bar under its pages. Captures: `evidence/tab-bar-deep20261112/captures/`.
The same pass fixed a horizontal Flex being measured like a column (in the old `render.rs` engine, since replaced by
the exact canvas).

# Rich Text made of spans · 12 November 2026

Opened with `core_target_open` (App `f83aba2e…e0`); `FFRichTextClass`,
`FFRichTextSpanClass`, `RichTextCodeGen` and `RichTextSpanCodeGen` found by
name, cut with `extract.py`, read with `native_function_pseudocode`
(textSpanCodeBuild ev_cbef8d84…, textWidgetCode ev_1fcb4c8e…, _createFFText
ev_a59e5196…). The rebuild's earlier "every second option is highlighted"
Rich Text was not in the original and is replaced.

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `FFRichTextClass.defaultProto` | **0xee9eb4** | Text style BODY_MEDIUM; seven `RichTextSpan` child nodes: "RichText allows for various styles and features to be customized within one set of text, such as ", "bold" (FontWeight w700), ", ", "italics" (italic), ", and ", "underline" (underline), ", unlike plain text.". | `extra::RICH_TEXT_DEFAULT_SPANS`; spans are child nodes of kind `RichTextSpan`. |
| `_createFFText` | **0xeea46c** | Builds an FFText with BODY_MEDIUM and the optional `fontWeight`, `italic`, `underline` values. | `Props.italic`, `Props.underline` (new); `bold` exports w700 on spans. |
| `FFRichTextSpanClass.defaultProto` | **0xeea608** | A new span reads "Hello World ". | Same. |
| `FFRichTextSpanClass.icon` | 0xc3e8c4 | Material 0xe59d (short_text). | Same glyph in the tree. |
| `FFRichTextClass.priorityPropertyEditors` | **0xe43f54** (+ closure 0xe446ec) | Section "Rich Text Content", help "Define the text spans of the rich text. Each text span can have its own styling and actions."; per span a drag handle (Material 0xe904, grab cursor), a text field titled "TextSpan <n>", a style button (Material 0xe64a) that selects the span (0xe44ea4), a red delete button (Lucide trash 0xe18e, colour #FF5963, 0xe44dc4); button "Add TextSpan" (0xe44414 adds a default span). | `right::rich_text_content`. |
| `FFRichTextClass.internalPropertyEditors` | 0xd7dd00 | "Text Align", "Max Lines". | RichText Properties section. |
| `FFRichTextSpanClass.priorityPropertyEditors` | **0xe45090** | "Back to RichText" (Material 0xe092 arrow_back) selects the parent; text editor titled "TextSpan", placeholder "Type something...". | `right::rich_text_span_props`. |
| `FFRichTextSpanClass.internalPropertyEditors` | 0xd7e40c | "Text Style" ("Change the text style for this text span."), Testing "Value Key". | Same sections. |
| `shouldAddChildInternal` / `shouldBeAdded` / `allowedParents` | 0xb9e500 / 0xc8d4ac / 0x121c778 | RichText takes only spans: "<Name> does not accept children."; a span only goes in a RichText: "Text span can not be added to other widgets.". | `Node::can_take`, `Node::refusal` (insert, move, duplicate). |
| `RichTextSpanCodeGen.projectErrorsInternal` | **0x4e1204** | "RichTextSpan can only be used as a child of RichText." (widgetConfiguration); "Text widget cannot have actions when selectable.". | The first is in the issues list; the second too since « Selectable text » (`widgets/text.rs`). |
| `RichTextCodeGen.textWidgetCode` | **0x46e078** | `RichText(textScaler: MediaQuery.of(context).textScaler, <key> <selection> text: TextSpan(children:[<spans joined by ,>], <style>), <textAlign> <maxLines>)`. | RichText export (`widgets/rich_text.rs`; formerly `codegen.rs`). |
| `RichTextCodeGen.textSpanCodeBuild` | **0x46e2b4** | `TextSpan(text: …, <style>, <mouseCursor>, <recognizer>)`; with On Tap actions `mouseCursor: SystemMouseCursors.click,` and `recognizer: TapGestureRecognizer()..onTap = <actions>`; a span with field 31 set becomes `WidgetSpan(alignment: PlaceholderAlignment.baseline, baseline: TextBaseline.alphabetic, child: Text(…))` wrapped with a focus indicator. | TextSpan path reproduced; the WidgetSpan path too since (« Rich Text WidgetSpan comes from Focus Border »). |
| `RichTextCodeGen.requiredImportsInternal` | 0x409edc | `package:flutter/gestures.dart`. | Added to page and component files holding a RichText. |
| `FFRichTextSpanClass.generateOverlay` | 0xc9a8d8 | A span's selection overlay is drawn on its parent RichText. | The canvas outlines the parent RichText. |

Projects saved with the old model are converted on opening
(`extra::upgrade_rich_text_spans`). Tests: `rich_text_is_made_of_spans_like_the_original`,
`rich_text_exports_like_the_original_generator`, `saved_rich_text_spans_become_span_widgets`;
T2 (0 errors) now exports a RichText with a tappable span. Captures:
`evidence/rich-text-spans20261112/`.

# Nested dynamic children warning, Text Editor and shaders · 12 November 2026

Opened with `core_target_open` (App `f83aba2e…e0`); functions cut with
`extract.py` and read with `native_function_pseudocode`.

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `multi_child_util.hasOverlyNestedDynamicChildren` | **0x4adb58** (ev_00400e08…) | `_numLevelsNestedDynamicChildren(node) > 3` (`cmp x0, #3`, `csel … gt`). | `inspector::NESTED_DYNAMIC_LIMIT = 3`. |
| `_numLevelsNestedDynamicChildren` | **0x4adb9c** (ev_34a580cc…) | Counts 1 for a node that generates dynamic children, then recurses into its children and adds their count. | `nested_dynamic_levels`: own level plus the deepest child count. |
| Generators' project warnings (Flex 0x4b2a10 and the pool strings for the others) | — | "<Name> has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues." for Column, Row, Flex, Stack, Wrap, List View and Grid View. | Listed as a warning on those seven widgets. The "Multiple primary scrollable widgets…" error is not reproduced (no primary-scroll setting here). |
| `TextEditorCodeGen.internalGenerateCode` | **0x47c4a4** | 12 bytes: returns a red `Container` with "TextEditor deprecated"; the class is in no palette list. | Not added: deprecated in the original. |
| `ShaderWrapperCodeGen` / `ShaderFillCodeGen` | **0x473dfc** / **0x46fee4** | Preset (`FF_SHADER_MODE_PRESET`) or custom shader code; 38 presets (`FF_SHADER_PRESET_RIPPLE`, `…GRITTY_GRADIENT`, …); package `material_palette` (0x40c124); defaults Ripple (wrapper) and Gritty Gradient (fill), continuous animation, asset source. | Not built yet: listed in PLAN_PARITE.md as its own step. |

# Decompiled Flex widget · 12 November 2026

Opened with `core_target_open` (App `f83aba2e…e0`); `FFFlexClass` and
`FlexCodeGen` found by name, cut with `extract.py`, generator read with
`native_function_pseudocode`.

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `kLayoutElementClasses` | 0x1e12900 | Flex is the last Layout Element. | Added last in Layout Elements (palette now 77 widgets). |
| `FFFlexClass.defaultProto` | **0xee5540** | `FFFlex()` with no fields: Is Horizontal false, so a new Flex is vertical. | Default vertical, cross axis Start like Column. |
| `FFFlexClass.internalPropertyEditors` | **0xd39f5c** | Section "Flex Properties" ("Layout properties for this flex widget."): **Is Horizontal** (bindable, `flex.isHorizontalValue`; help "Indicates whether the flex widget is horizontal (true) or vertical (false). …"), Main/Cross Axis Alignment, Scroll Physics (Unset), list spacing. | "Is Horizontal" switch (bindable, help text); same alignment and spacing rows as Row/Column. Scroll Physics not added. |
| `FFFlexClass.icon` | **0xc3e744** | NewFFIcons 0xe9f2. | Same glyph. |
| `FlexCodeGen.internalGenerateCode` | **0x44485c** (ev_1fe26269…) | A constant Is Horizontal gives `Axis.horizontal` / `Axis.vertical`; a bound one `<value> ? Axis.horizontal : Axis.vertical`; then `generateInternalCodeFlex` (0x4449f8), shared with Row/Column. | Exports `Flex(direction: …, mainAxisSize, mainAxisAlignment, crossAxisAlignment, children)` with the spacer oriented by the direction. |
| `FlexCodeGen.projectErrorsInternal` | **0x4b2a10** | "Flex has a lot of nested widgets with dynamic children. …"; "Multiple primary scrollable widgets nested within each other. …". | Not reproduced yet. |

Preview and canvas lay a Flex out as a Row or a Column from Is Horizontal, the
drop position follows that direction, and children get the Expanded option as
in rows and columns. T2 (export with a horizontal and a vertical Flex): 0 errors.

# Decompiled app event classes and global handler · 12 November 2026

Opened with `core_target_open` (App `f83aba2e…e0`); read with
`native_function_pseudocode` after cutting with `extract.py`.

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `_generateAppEventClass` | **0xf9e1ec** (ev_cd22a3de…) | Optional `/// <description>`; `class <Event> extends FFAppEvent {`; with a data type: `/// Structured data associated with <Event>` and `final <Type>[?] data;` (`?` when nullable); constructor `({[required ]this.data, super.debugId, super.waitForCompletion = true, required super.timestamp}) : super(scope: FFAppEventScope.<SCOPE>)` — `required` only for non-nullable data; no data field without a type. Type = the data struct's prefixed name (0x166278). | Same shape; data typed as `<Name>Struct` (the rebuild's struct names), struct files imported and re-exported by `app_events.dart`. |
| `_generateSingleEventHandler` | **0xf9d654** (ev_360916d8…) | `case <Event>():`, optional `// <description>`, then `await <blocks>.<block>(context, data: event.data,);` when the block exists (data only when the event has data), then `return;`; without a block only `return;`. | Same, including the description comment and the bare `return;`. |
| `getActionComponentFunctionSignature` | **0x3ad65c** | Action block functions are `<name>(<argument string>) async` (arguments from `generateActionComponentArgumentString` 0x3ad6f4). | Exported blocks take `(BuildContext context, {dynamic data})`; their own parameters are not modelled (*estimated*). |
| `triggerAppEventCode` | **0x11629a8** | With a data type the trigger always passes `data:`. | Data field is a Dart expression; empty gives `null` (nullable) or an empty struct (required). |

T2 rerun (typed data, both nullabilities): it first caught a struct import placed
after declarations and a page that could not see the struct type; both fixed,
last run **0 errors** (`evidence/editor-chrome-deep20261112/t2-dart-analyze.txt`).

# Export test T2 and event data · 12 November 2026

PLAN_PARITE.md now drives the work. Its test **T2** exports a project whose page
runs every catalogue action (except custom actions/functions, which need a
definition), with app events carrying data, a Signature and a cached query, then
runs `flutter pub get` and `dart analyze` with the local Flutter SDK
(`target/file-explorer-flutter-sdk`). The first run found real export errors:
an older `lib/app_events/app_events.dart` generator (schema.rs) overwrote the
one that follows the original, and state updates with no field produced
`FFAppState(). = …`. The older generator is removed (codegen::app_events_file is
the only one), empty-field updates export a comment, and the last run reports
**0 errors** (`evidence/editor-chrome-deep20261112/t2-dart-analyze.txt`).

Exported action blocks now accept `{dynamic data}`, and event handlers pass
`data: event.data` when the event has a data type — the call shape of
`addLocalAppEventHandlerCode` (0x1134ec0) and `_generateSingleEventHandler`
(0xf9d654). The data stays `dynamic` (*estimated*: the original types it).

# Decompiled Clear Query Cache · 12 November 2026

Opened with `core_target_open` (App `f83aba2e…e0`), generator found by name,
cut with `extract.py`, read with `native_function_pseudocode`.

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `_createClearQueryCacheActionCode` | **0x1141860** (ev_a75d84de…) | Finds the query cache manager by name (`getExistingQueryCacheManagers` 0x1141b08); none → no code. Prefix `FFAppState().` for an App-scope manager, `_model.` otherwise; with a valid unique key `clear<Name>CacheKey(<key>);` (0xf767a0), else `clear<Name>Cache();` (0xf7685c). | New "Clear Query Cache" action (Query Name, Unique Key). The rebuild exports one cache map, so it calls `ffClearQueryCacheNamed('<query id>'[, uniqueKey: <key>])`, which removes that query's entries (and only that key's when given). |
| `_clearQueryCacheErrors` | **0x11b59d4** | "Clear query cache action called on a non-existent or inaccessible query."; "Clear query cache action has an invalid unique query key set." | First error listed when no cached query has that name; the key error is not reproduced (the key is plain text here). |
| `ClearQueryCacheActionCodeGen.actionSummary` | **0x23c54b0** | Summary "Clear Query Cache". | Same label. |

# Decompiled app events: trigger and local handlers · 12 November 2026

Opened with `core_target_open` (App `f83aba2e…e0`); generators found by name in
`flutterflow_codegen/actions/actions/*app_event*` and
`components/app_events/templates`, cut with `extract.py` and read with
`native_function_pseudocode`.

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `triggerAppEventCode` | **0x11629a8** (ev_9d67ef7a…) | Nothing when the event does not exist. Otherwise `FFAppEventService.instance.triggerAppEvent(<Event>(data: <value> if the event has a data type, timestamp: DateTime.now(), waitForCompletion: <bool> if set, debugId: … if set));` | Same call (plus `context:` so the rebuild's own service can run global handlers); new Data and Wait For Completion fields. |
| `addLocalAppEventHandlerCode` | **0x1134ec0** (ev_11351c56…) | `_model.<sub> = FFAppEventService.instance.localEventsStream.where((event) => event is <Event>).cast<<Event>>().listen((<Event> event) async { await action_blocks.<block>(context[, data: event.data]); });` | New action; the subscription is kept in `_ffEventSubscriptions['<Event>']`. Exported action blocks take no data parameter. |
| `addLocalAppEventHandlerModelStateCode` / `…ModelDisposeCode` | **0x12145d4** / **0x1214418** | `StreamSubscription<<Event>>? <sub>;` and `<sub>?.cancel();` on dispose. | Map of subscriptions, all cancelled on dispose. |
| `cancelLocalAppEventHandlerCode` | **0x1140a74** | `_model.<sub>?.cancel();` | New action, same call. |
| `generateAppEventsTemplate` / `_generateAppEventClass` | **0xf9dfbc** / **0xf9e1ec** | `enum FFAppEventScope { GLOBAL, LOCAL }`; per event `class <Event> extends FFAppEvent { final <T>? data; const <Event>({required this.data, super.debugId, super.waitForCompletion = true, required super.timestamp}) : super(scope: FFAppEventScope.<scope>); }`; base classes come from the `ff_commons` package. | `lib/app_events/app_events.dart` with the same class names and scopes; `data` is `dynamic`, and the service/base classes are the rebuild's own code (no ff_commons). |
| `generateAppEventsHandlerTemplate` / `_generateSingleEventHandler` | **0xf9d01c** / **0xf9d654** | `handleGlobalEvent(FFAppEvent event)` switches on `case <Event>():` and awaits the event's action block, then `return;`; `default: return;`. | Same switch (with the trigger's context); global handler blocks are added to the exported action blocks. |

# Decompiled Signature widget and its actions · 12 November 2026

Opened with `core_target_open` (App SHA-256 `f83aba2e…e0`); functions found by
name and by the strings "Pen Stroke Width", "Export Background Color" and
"Pen Color" (`find_pool_users.py`), cut with `extract.py` and read one by one
with `native_function_pseudocode`.

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `SignatureCodeGen.internalGenerateCode` | **0x4744ec** (ev_63f4eea6…) | `ClipRect(child: Signature(<key>, controller: <ctl> ??= SignatureController(penStrokeWidth: <w>, penColor: <c>, exportBackgroundColor: <e>), backgroundColor: <bg>, <dimensions>))`. No rounded clip. Package `signature` (0x40c170), import `package:signature/signature.dart` (0x40a134). | Export now uses `ClipRect`, `??=`, the widget's stroke width, pen colour and export background. |
| `SignatureCodeGen.internalGenerateStateInfo` | **0x49ef68** (ev_3c6ce6ce…) | State field `SignatureController? <name>;`, disposed with `<name>?.dispose();`. | `_ffSignatures` map in the page/component state, each disposed. |
| `FFSignatureClass.internalPropertyEditors` | **0xe17f88** | Section "Signature" ("Properties for the signature widget."): Width, Height, **Pen Color** (help "Colors in the signature widget are static. This means they will not change once the widget has initialized."), **Pen Stroke Width**, **Background Color**, **Export Background Color** (help "Change the color of the signature PNG that is saved. …"). | Panel rows renamed/added with these labels and help texts. |
| `FFSignatureClass.defaultProto` | **0xeead3c** (ev_fbb3b24b…) | Background `SECONDARY_BACKGROUND`, pen `PRIMARY_TEXT`, export background `Color(1, 1, 1, 1)` (white), a default stroke width and height stored as pool doubles whose values this metadata does not print. | Export background defaults to white; height 180 stays *estimated*. |
| `FFSignatureClass` canvas closure | **0xb8ca74** (ev_2df6ed51…) | Pen width = the property, or **2.0** when it is ≤ 0; pen colour falls back to black, backgrounds to white. | `model::signature_pen_width` (preview strokes and export). |
| `createClearSignatureCode` | **0x1141cc0** (ev_4c6c768c…) | For each selected signature: `<name>Controller?.clear();`, all inside one `safeSetState(() { … });`. | One signature per action: `safeSetState(() { _ffSignatures['<id>']?.clear(); });`. |
| `ClearSignatureActionCodeGen.projectErrorsInternal` | **0x11b5ccc** | "<name> has a Clear Signatures action but no signature fields have been selected."; "Clear Signatures action for <name> is trying to clear a signature field that doesn't exist. Simply tap on this issue to fix." | Both errors listed in the status bar's Errors, with the page or component name. |

# Decompiled action code generators · 12 November 2026

`core_target_open` opened the installed App (SHA-256 `f83aba2e…e0`). The
generators behind the twelve added actions were located by name in the
same-build metadata (`flutterflow_codegen/actions/actions/*`,
`components/start_periodic|barcode_qrcode_scanner|biometric_verification`), cut
from the original bytes with `evidence/editor-chrome-deep20261112/extract.py`
(now decoding pool loads and calls itself) and read one by one with
`native_function_pseudocode` (built-in lifter; Ghidra's bridge stops for spans).

| Generator | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `createCallNumberCode` | **0x1140844** (ev_2a6e1f48…) | Mobile build or no build mode → `await launchUrl(Uri(scheme: 'tel', path: <number>,));`; Run Mode (1) → snack bar "Call Number doesn't work in Run Mode."; Test Mode (2) → "…in Test Mode."; otherwise nothing. Imports `package:url_launcher/url_launcher.dart` (0x112d570). | Same export line; the preview shows the Run Mode snack bar. |
| `createSendEmailCode` | **0x115a850** | `launchUrl(Uri(scheme: 'mailto', path: <to>, query: {'subject': …, 'body': …}.entries.map((MapEntry<String, String> e) => '${Uri.encodeComponent(e.key)}=${Uri.encodeComponent(e.value)}').join('&')))`; same Run/Test Mode messages. | Same. |
| `createSendSMSCode` | **0x115ac88** | `if (isiOS) { launchUrl(Uri.parse("sms:${n}&body=${Uri.encodeComponent(m)}")) } else { launchUrl(Uri(scheme: 'sms', path: n, queryParameters: <String, String>{'body': m})) }`; imports url_launcher + flutter_flow_util (0x112f05c). | Same; util gains `isiOS` and exports `launchUrl`. |
| `createBarcodeScanActionCode` | **0x113e08c** (ev_6f790033…) | `<out> = await FlutterBarcodeScanner.scanBarcode('#C62828', <cancel text>, true, ScanMode.BARCODE | ScanMode.QR)` — only two modes; package `flutter_barcode_scanner` (module deps 0x1045674). | "Default" mode removed; same call. |
| `createBiometricVerificationActionCode` | **0x113e26c** (ev_443b770f…) | `LocalAuthentication()`, `isDeviceSupported()`, `canCheckBiometrics`; when both, `authenticate(localizedReason: …[, options: const AuthenticationOptions(biometricOnly: true)])`, `on PlatformException` → false, then `safeSetState`. Package `local_auth` (0x10456c0). | Same block; new "Biometric Only" switch (App string). |
| `createPlaySoundActionCode` | **0x115587c** (ev_4c7741ac…) | Player state field "soundPlayer" (+ index, 0xc34b04): `soundPlayer ??= AudioPlayer(); if (soundPlayer!.playing) { await soundPlayer!.stop(); }`, optional `setVolume(v)`, then `setUrl(url)` or `setAsset('assets/audios/<file>')` `.then((_) => soundPlayer!.play())`. Package **just_audio** (`StopSoundActionCodeGen.requiredPackages` 0x290c4f4). | audioplayers replaced by just_audio; Volume field added; one shared `soundPlayer`. |
| `StopSoundActionCodeGen.generateCode` | **0x115e2cc** | `<player>?.stop();` for the Play Sound node it names. | `soundPlayer?.stop();` |
| `createPeriodicActionCode` | **0x115d9e4** (ev_9444e1dc…) | `<timer> = InstantTimer.periodic(duration: Duration(milliseconds: <ms>), callback: (timer) async { <child actions> }, startImmediately: <bool>)`; `InstantTimer` fires once immediately when asked and counts that tick (`contributeInstantTimerFile` 0x10638ec). | Own `InstantTimer` in the exported util with the same behaviour; "Start immediately" switch (default true, the class default). Child actions are an action block. |
| `createStopPeriodicActionCode` | **0x115e0e0** | `<timer>?.cancel();` | Same via the named timer. |
| `createClearSignatureCode` | **0x1141cc0** | `safeSetState(() { <signature>Controller?.clear(); });` | Exported Signatures now keep their controller in the page/component state (`_ffSignatures[<widget id>]`), and Clear Signatures exports `safeSetState(() { _ffSignatures['<id>']?.clear(); });`. |
| `createUploadSignatureActionCode` | **0x1166948** | `toPngBytes(...)`, "Signature is empty." / "Uploading signature..." / "Success!" / "Failed to upload signature.", `uploadData(getSignatureStoragePath(), …)` — Firebase Storage. | Exports `toPngBytes()` and the "Signature is empty." stop; the upload itself needs the online storage and stays a comment *(17 November: exported, `uploadData` to Firebase Storage; « Actions calling online services »)*. |
| `_createDatePickerCodeMaterial` | **0x114ada4** | `showDatePicker(context, initialDate, firstDate, lastDate, builder)` then optional `showTimePicker(initialTime: TimeOfDay.fromDateTime(...))`, combined into `DateTime(...)`. | Same structure; first/last dates (1900/2050) are *estimated*. |

# The rest of the actions exported, package versions of the actions · 17 November 2026

Fifty-one actions of the catalogue exported only a comment ("needs its online service set up"). Each now writes the
code of the original's generator (`src/action_exports.rs`), read in its object pool, where the generators sit together
(pp+0x69990…0x6f2a8, one ActionSummary per action, its pieces in the order it loads them). A test
(`every_catalogue_action_exports_code`) keeps every action writing code; `golden/projects/online_actions.json` uses them
all and its export passes `flutter analyze` with no error.

| Actions | Pool | Exported |
|---|---|---|
| Create / Update / Delete Document | 0x6b3d8…0x6b5e8 | `var <x>Reference = XRecord.collection.doc(); await <x>Reference.set(createXRecordData(…)); <x> = XRecord.getDocumentFromData(…)`; `<ref>.update(createXRecordData(…))`; `<ref>.delete()`. The records (lib/backend/backend.dart) are written here for the project's collections (the original's come from its schema generator). Errors: "Non-existent Collection specified in …", "… action data for … contains a non-existent field.", the Firebase setup message. |
| Insert / Update / Delete Row, Query Rows | 0x6b4a0…0x6b4d0 | `XTable().insert({…})`, `update(data:, matchingRows: (rows) => rows.eqOrNull(…))`, `delete(matchingRows:)`, `queryRows(queryFn:, limit:)` on the original's SupabaseTable and null-safe filters, added to supabase.dart for the tables an action uses. |
| SQLite Query, Refresh Database Request, Algolia Search, Simple Search | 0x6eac8…0x6eb48, 0x6c128…0x6c158, 0x6a710…0x6a7a8 | `ffSqliteRead(…)`; the widget's request key gains its refresh count (`ffRefreshBackendRequest`); `ffAlgoliaSearch(index:, term:, maxResults:)`; `TextSearch(…).search(term).map((r) => r.object)` (text_search). Algolia's errors are the original's ("… cannot be used if Algolia integration is not enabled."). |
| Authentication (9 actions) | 0x6f178…0x6f3d8 | `final user = await authManager.signInWithEmail(context, …); if (user == null) { return; }`, createAccountWithEmail with "Passwords don't match!", resetPassword, beginPhoneAuth / verifySmsCode with "Phone Number is required and has to start with +." and "Enter SMS verification code.", updateEmail, updatePassword, deleteUser, signOut; each in a block of its own. lib/auth/auth_util.dart is written for Firebase Auth or Supabase Auth. "… cannot be used because authentication is not enabled." |
| Expand Image, Launch Map, Tab Bar, Google Map | 0x6b1a0…0x6b1e0, 0x6ad20…0x6ad78, 0x6ac60…0x6acc8, 0x6e778 | FlutterFlowExpandedImageView in a fading route; `launchMap(location:, title:)`; the TabBar's controller (found by its Column's key) animates 300 ms, ease; the map's controller (kept by `mapId`) `animateCamera`. |
| Clear Text Fields, Set Form Field, Reset Form Fields, Clear All/Select All | 0x6ba40…0x6baf0, 0x6ef58…0x6f0c0 | The value the page keeps (`_ffValues`) and, for a text field or pin code, a key following it, so that the field shows it. |
| Color Picker, Walkthrough, Update Text Scaling, Update App Badge Count | 0x6b948…0x6b9b8, 0x69ce8…0x69d18, 0x6a370, 0x6a390 | showFFColorPicker (FlutterFlow's Git package); `createXWalkthrough(context)` then `show` (tutorial_coach_mark, the steps' widgets keyed); `setTextScaleFactorSetting` (main.dart applies it); `if (isiOS) { FlutterAppBadger.updateBadgeCount(n); }`. |
| Download File, Google Analytics Event, Upload/Save Media, Clear Uploaded Data, Start / Stop Audio Recording | 0x6af20…0x6af58, 0x6b170, 0x6a0b0…0x6a360, 0x6a5c0…0x6a6c8 | The original's downloadFile, logFirebaseEvent, selectMedia / selectMediaWithSourceBottomSheet with "Uploading file...", "Success!", "Failed to upload data", startAudioRecording / stopAudioRecording (templates pool 0xb0bc8, 0xb0c90). "Firebase Auth or Supabase must be properly configured in order to upload data." |
| Trigger Push Notification, OneSignal | 0x6a3b0…0x6a3e0, 0x69990…0x69a10 | `triggerPushNotification(…)` (a document of ff_push_notifications) with the sendPushNotificationsTrigger Cloud Function and the devices' tokens kept for the signed-in user; OneSignal is the original's Add User / Delete User (`makeCloudCall('addUser' / 'deleteUser')`) with its Cloud Functions: the rebuild's "OneSignal Notification" (title, message) was an invention and is replaced. |
| Stripe, Braintree, Razorpay, RevenueCat, AdMob | 0x6a480…0x6a528, 0x6bc60…0x6be38, 0x6ab50…0x6abf0, 0x6aa48…0x6ab28, 0x6c680…0x6c6d8 | processStripePayment with the original's initStripePayment Cloud Functions (pool 0xb1ab8); the Braintree drop-in and the original's processBraintreePayment Cloud Functions (0xb1ae8); processRazorpayPayment; `revenue_cat.purchasePackage / restorePurchases / loadOfferings`; `admob.loadInterstitialAd` then `showInterstitialAd`. Settings gain Braintree's keys and Razorpay's key id. |
| Gemini, AI Agent, Generate Image / Video, Text to Speech, Speech to Text | 0x6b0f0…0x6b150, 0x6c270…0x6c678 | The original's gemini.dart (google_generative_ai); callAiAgent, callImageGenAgent, callVideoGenAgent, callTtsAgent, callSttAgent through the project's Cloud Functions (functions/ai_agents.js, on the providers' APIs, keys as Firebase secrets). |

Helpers written here on the original's signatures, its template being incomplete in the pool or relying on FlutterFlow's
own services: backend.dart's records, auth_util, SupabaseTable, launchMap (url_launcher rather than map_launcher),
downloadFile (no mime package), the expanded image view (InteractiveViewer), the payment managers, Razorpay's checkout
(no server order), revenue_cat_util, admob_util, the AI agents' Cloud Functions.

Also fixed while exporting them: an empty ConditionalBuilder condition wrote `[…][true ? 0 : 1]` (dead code), the
language settings wrote constant conditions (`if (false && …)`), ffBackendStream declared `q` for queries that don't
read it, SupaFlow's fileUrl a constant condition, and pages declared `_ffValues` / `_ffShaderAnimRunning` they didn't
use: none of them now. "Navigate to Chat Page" (Group Chat Action) opens the project's page holding a ChatPage with
the new chat (`FFChatManager.instance.currentChat`). "Crop Exported Image" starts off: FFUploadSignature has no factory
with defaults and its initializeAction (0x11e2fc8, 0x50 bytes) only creates the empty message, as 52 others do.

**Package versions of the actions.** The original's dependency table is 254 `_Dependency` objects
(`objs.txt`, `@9ca01…@9cafe`) without their names; their order is the table's, by package name from the last
(youtube_player_iframe 5.2.1 @9ca01) to the first (assets_audio_player's Git forks @9caf6, @9caf7). Known versions
anchor it (webview_flutter 4.13.0 @9ca09, video_player 2.10.0 @9ca0e, url_launcher 6.3.1 @9ca16, sqflite 2.3.3+1
@9ca25, signature 5.4.0 @9ca27, provider 6.1.5 @9ca3c, pdfx 2.9.2 @9ca4d, intl 0.20.3 @9ca63, google_fonts 6.3.3 @9ca80,
font_awesome_flutter 11.0.0 @9ca8d, flutter_animate 4.5.0 @9caab, firebase_core 4.15.2 @9cac6, expandable 5.0.1 @9cad5,
data_table_2 2.5.10 @9cade, collection 1.19.1 @9cae5, chewie 1.11.3 @9caed, cached_network_image 3.4.1 @9caf1), and
families confirm a slot (a package then its _android, _ios, _platform_interface, _web packages). Read so:
cloud_firestore 6.10.2 (also the pool string "6.10.2" beside "cloud_firestore:"), cloud_functions 6.5.1,
firebase_auth 6.7.1, firebase_storage 13.6.1, firebase_messaging 16.7.1, firebase_analytics 12.6.1, fetch_client 1.1.2,
file_saver 0.2.14, image_picker 1.1.2, path_provider 2.1.4, record 6.0.0, razorpay_flutter 1.4.0, purchases_flutter
10.2.3, flutter_stripe 11.5.0, google_generative_ai 0.4.7, text_search 1.0.1, tutorial_coach_mark 1.2.11, local_auth
2.3.0, just_audio 0.10.4, flutterflow_colorpicker (Git v0.0.1+1), flutter_braintree (Git fork e7a5434…). Every one
resolves with `flutter pub get`. flutter_app_badger 1.5.0 isn't in a slot that anchors it (pub's version).
google_mobile_ads is slot @9ca78, « 8.0.0 », between the google_maps_flutter family (…_web 0.5.12 @9ca79) and
google_nav_bar 5.0.5 (@9ca77): the AdMob action and the AdBanner both pin it (18/11; it was 6.0.0 for the action).

**Output names (read in the original's binary, 18 November 2026).** getActionOutputVariableName (0x11dd390) only
names the outputs of Braintree, Razorpay, Stripe and AdMob: an action alone of its class in the flow keeps its name,
otherwise each is `"$base${rank + 1}"`, trimmed (`paymentId1`, `paymentId2`). The export numbers them over the flow it
writes (`crate::actions::numbered_outputs`; AdMob's base is `interstitialAdSuccess`). The default names of the other
calls are set when the action is added, by the Add Action closure, only when the output name is empty
(`crate::actions::added`):
- Custom Cloud Function Call: `"cloudFunction"` plus 3 random characters;
- Supabase Edge Function Call: `"edgeFunction"` plus 3 random characters (the chosen function isn't part of it);
- API Call: `"apiResult"` plus 3 random characters;
- Supabase Rpc Call: the Postgres function's name in camelCase plus `"Result"`, with no suffix (`get_user_stats` →
  `getUserStatsResult`); without a function, `"rpcResult"` plus 3 random characters.

The suffix is `generateRandomAlphaNumericString(length: 3)` over `"abcdefghijklmnopqrstuvwxyz1234567890"` (pool 0x79b8).
After a Cloud Function or API call, the closure also adds a Conditional on a field of the response; the rebuild
checks `succeeded` with both branches empty (the field and the branches are inferred: the closure's code isn't in the
build machine's evidence). The Edge Function generator (0x115f100) names its response `_<output name>`, falling back to the function's
name in camelCase, then to `edgeFunction`. A call written without an output (the agent's DSL) is exported under the
catalogue's base (`cloudFunction`, `edgeFunction`, `apiResult`, `rpcResult`).

# Actions calling online services, streaming API responses, Refactor Project · 17 November 2026

The eight actions classed "impossible offline" call the project's own services from the exported app; only the editor
can't reach them (its preview simulates them). Their Dart comes from the original's generators, read in its object pool
(`evidence/page-overview-deep20261111/snapshot/text/pp.txt`), where a generator's pieces follow one another in the order
it loads them (a piece already used earlier isn't repeated). Rebuilt in `src/online_actions.rs`.

| Action (class) | Pool | Original's code and checks | Rebuild |
|---|---|---|---|
| Custom Cloud Function Call (`CustomCloudFunctionCallActionClass` 0x244c9a4) | 0x6b820…0x6b900, class 0x3d9e0…0x3da18 | `try { final result = await FirebaseFunctions.instance` (or `instanceFor(region: '…')`) `.httpsCallable('<name>').call({args}); <out> = <Name>CloudFunctionCallResponse(data: …, succeeded: true, resultAsString: result.data.toString(), jsonBody: result.data,); } on FirebaseFunctionsException catch (error) { <out> = <Name>CloudFunctionCallResponse(errorCode: error.code, succeeded: false,); }`; the class in `lib/backend/custom_cloud_functions/custom_cloud_function_response_manager.dart`; list data `(result.data as List).map((i) => i as T).toList()`. Panel "Cloud Function Name", "Set Cloud Function Parameters". Errors "Action refers to cloud function that does not exist", "Cloud Function argument "…" is not specified.", "Cloud Function call … output variable name is not specified." | Same (package cloud_functions). The picker's "Firebase Cloud Function" lists the project's functions (it made a Custom Function call before: wrong). Without Firebase: the original's Firebase setup message. Output name: `cloudFunction` + 3 random characters when added (see « Output names » above). |
| Supabase Edge Function Call (0x2454ddc) | 0x6b770…0x6b7c8 | `<out> = await Supabase.instance.client.functions.invoke('<name>', body: {…});`, then `.data` (as T, a list mapped). Panel "Edge Function", "Set Edge Function Parameters". Errors "Edge Function not selected.", "Edge Function "…" not found.", "Edge Function argument "…" is not specified." | Same. The project's Edge Functions are declared in the Cloud Functions tab ("Supabase Edge Function", with "Verify JWT", parameters, return type; Supabase's template) and exported to `supabase/functions/<name>/index.ts` with `supabase/config.toml`. Output name: `edgeFunction` + 3 random characters when added; the response is the local `_<output>`. |
| Supabase Rpc Call (0x24551c4) | 0x6b628…0x6b698 | `<out> = await SupaFlow.client.rpc('<fn>', params: {…});` (summary "Supabase RPC", output "rpcResult"). Panel "Postgres Function", "Set Function Arguments"; "No functions found", "Connect Supabase and run "Get Schema" in Settings -> Supabase to import the Postgres functions of your project.". Errors "Postgres function not selected.", "Postgres function "…" is not in the synced schema…", "Postgres function argument "…" is not specified." | Same; the functions are read from the schema "Get Schema" imports (PostgREST lists each as `/rpc/<name>`, its arguments as the POST body's properties, the required ones without a default). The Supabase V1 error doesn't apply (this app only exports V2). |
| Delete Data (0x244e614) | 0x6b270…0x6b290 | Firebase: `await FirebaseStorage.instance.refFromURL(<url>).delete();`; Supabase: `await deleteSupabaseFileFromPublicUrl(<url>);` (the original's storage helper, verbatim). Error "The destination in Delete Data Action by … is set to Firebase, but Firebase Auth is not enabled in the project." | Same, with "Destination" and "File URL"; the Supabase destination without Supabase gets the same message for Supabase. |
| Upload Signature (0x2456614) | createUploadSignatureActionCode 0x1166948; errors 0xd95c0…0xd95e0 | PNG, "Signature is empty.", "Uploading signature...", `uploadData(getSignatureStoragePath(), …)` to Firebase Storage under the user's folder ("(Signatures are uploaded to Firebase Storage under user ID folders.)"), "Success!" / "Failed to upload signature.". Errors: no signature selected, a signature that doesn't exist, "requires Firebase authentication to be enabled". "Crop Exported Image". | Same (storage.dart's uploadData, upload_data.dart's getSignatureStoragePath and showUploadMessage). Crop off exports at the widget's size; its default (on) is estimated. |
| Streaming API responses and Cancel Streaming Response Subscription (0x244ad50) | 0x6b528…0x6b5a8, 0x6bbf0; ApiManager 0xb0908; api_streaming.dart 0xb0898 | The API call's switch is "Process Streaming Response" (strings 0x1f698, help 0x4add: the label exists, contrary to the earlier search); the API Call action's "Streaming Response Actions" (On Message, On Error, On Close) and "Stream Subscription Key"; `<out>.streamedResponse?.stream.transform(utf8.decoder).transform(const LineSplitter()).transform(ServerSentEventLineTransformer()).map((m) => ResponseStreamMessage(message: m)).listen(…, onError: …, onDone: …)` then `ApiManager.instance.addActiveStreamingResponseSubscription(<key>, streamSubscription)`; cancel: `await ApiManager.instance.cancelActiveStreamingResponseSubscription(<key>)`. Errors "A streaming API call can only be used as an API call action.", "Stream Subscription Key Variable specified in Cancel Streaming Response Subscription Action by … is not set properly." | Same. The API Call action now also calls a call of the API Calls tab ("Group or Call Name", its variables), as the original's. Its three callbacks are action blocks, run with the message (or error) as their data ({{data.serverSentEvent.data}}): the original runs action lists of its own there, which this app's actions can't nest. getStreamedResponse uses fetch_client on the web, as the original. |
| Generate Current Page Link (0x244fc5c) | 0x6b060…0x6b0d8; errors 0xd9e48…0xd9e78 | Firebase Dynamic Links is retired (the original's own messages); "Generate Short Link" off: `(() { final uri = Uri.parse(GoRouter.of(context).getCurrentLocation()); return '<base>' + uri.path + query + fragment; })()`, the app's ordinary deep link; on: `generateCurrentPageLink(context, …)` of FlutterFlow Dynamic Links (Link Preview Properties, iOS Settings, Campaign). | Off: same link, from App Details › Routing & Deep Linking (scheme and host; the route of the page shown). On: the original's error. FlutterFlow Dynamic Links is a paid service of FlutterFlow accounts: the link domain is assigned by FlutterFlow's servers and the short link is made there, so it has no offline counterpart. |
| Group Chat Action (`ChatActionActionClass` 0x244b020) | 0x6bb38…0x6bb90; FFChatManager template; errors 0xda4b0…0xda4c8 | `await FFChatManager.instance.createChat(<users>)` / `addGroupMembers(<chat>, <users>)` / `removeGroupMembers(<chat>, <users>)`; "Chat Action Type", "Chat Document Variable", "Select User" (Single or Multiple Users), "Navigate to Chat Page". Errors "Cannot have a chat action if the project does not have chat…", "Document variable in update group chat action is not properly set.", "Create group chat action must have an output variable name.", the "chats" / "chat_messages" collection checks. | Same calls and checks; the chat manager's group methods are the original's, on a ChatsRecord reading the fields they use (the original's comes from its Firestore schema code, not exported here). "Navigate to Chat Page" opens the project's page holding a ChatPage, with the new chat (see "The rest of the actions exported"). |

Refactor Project after "Create Commit" (Developer Menu): the original then starts a refactor session ("Starting refactor
session...", acquireRefactorLock) and opens its refactor view (pool 0x150c30…0x150e80, 0xdd508…0xdd580, 0x195d30…): an
editor of the project's YAML files, "Search across files..." with Match Case, Match Whole Word and Use Regular
Expression, "Toggle replace", "Replace with...", "Replace All", "No results", "Nothing matches "…"", "Type at least 3
characters to search every file.", "Create Commit (N)" and "No changes to commit.", "Cancel refactor" with "Cancel the
project refactor?", "All refactor progress will be lost." and "Keep refactor". Rebuilt in `src/refactor.rs`: the changed
files are drafts until the commit, which applies them all (a file is accepted when the changed project writes it exactly
so) and keeps a version with its message. "Find key references" ("Pick a page, component, data type or enum to see every file that uses its key.") searches a
page's, component's or data type's key, and "Replace with key..." ("Only show keys of the same type") puts another in its
place; the YAML archive has no enum files, so enums have no key to find. Not rebuilt: the lock that keeps other editors
out while one refactors (it is FlutterFlow's servers', with "… is refactoring this project"; a project here is edited on
one computer). The page's layout isn't captured and is this app's.

# Function inventory and twelve added actions · 12 November 2026

The original's function list (43 879 FlutterFlow-app functions in the
same-build metadata) and its **90 action classes**
(`flutter_webapp/src/actions/actions/*ActionClass::hierarchyItemsInternal`,
read from the original bytes by `evidence/editor-chrome-deep20261112/action_catalog.py`)
were compared with the rebuild; the full table is [INVENTORY.md](INVENTORY.md).
Twelve action classes were missing and are now in the picker, preview and
Flutter export, with the original labels: Call Number (0x244aaf0), Send Email
(0x24533b8), Send SMS (0x24534c4), Date/Time Picker (0x244e398), Start Periodic
Action (0x2454578), Stop Periodic Action (0x2454918), Scan Barcode/QR Code
(0x244a548; its "Cancel" string is the scanner's cancel button text), Biometric
Verification (0x244a62c), Play Sound (0x24513f8), Stop Sound (0x2454a4c), Clear
Signatures (0x244b28c) and Upload Signature (0x2456614). Their exported Dart now
follows the original generators decompiled in the section above (packages
flutter_barcode_scanner, local_auth and just_audio from the original's module
dependency lists; package versions remain *estimated*). The two signature
actions export a comment because the generated Signature has no stored
controller. Eleven classes remain unintegrated (local app event
handlers, streaming cancel, group chat, query cache, custom class methods,
Cloud Function / Supabase Edge Function / RPC calls, Delete Data, current page
link) *(all integrated and exported by 17 November, the signature actions included; see the first section)*, as do twelve online-service modules (account sign-in, community,
marketplace, content manager, comments, sharing, AI page/component
generation, plan limits).

# Decompiled editor chrome: status bar, top bar and device status bar · 12 November 2026

`core_target_open` opened the installed App (`App.framework/Versions/A/App`,
SHA-256 `f83aba2e…e0`). Its Dart strings sit in the object pool, so plain
xrefs are empty: `evidence/editor-chrome-deep20261112/find_pool_users.py`
scans the arm64 code for `add xN, x27, #hi, lsl #12; ldr xM, [xN, #lo]`
loads of each pool slot and names the enclosing function from the same-build
metadata (`page-overview-deep20261111/snapshot`). `extract.py` cuts each
function out of the original bytes (`functions/*.bin`, annotated `.asm`,
`manifest.json` with hashes); each was opened as raw ARM64 at its real address
and read with `native_function_pseudocode` (Ghidra's bridge stops for these
spans, so the built-in lifter answered; the annotated assembly corroborates).

| Function | Address | Recovered rule | Rebuild |
|---|---|---|---|
| `_analyzerLabel` | **0x270b320** (ev_145383a6…) | `CustomCodeAnalysisStatus` index → label: 0 "Code Analyzer Not Supported", 1 "Project code generating", 2 "Project code generation failed", 3 "Running pub get", 4 "Pub get failed", 5 "Dependencies outdated", 6 "Initializing analyzer", 7 "Analyzer initialization failed", 8 "Analyzer ready" (PP+0xdd968…0xdd9a8); states 1, 3, 6 get "…" appended (PP+0x7d928); not initialised → "Analyzer not initialized" (PP+0xdd9b0). | `status_rules::AnalysisStatus::label`. The rebuild analyses locally: Ready, or "Project code generating…" while its code export runs. |
| `CustomCodeAnalysisStatusExtension.toStatusWidget` | **0x1cd3d20** (ev_c040f8e1…) | Ready → Lucide300 0xe06c check in the theme success colour inside a centred square container (the tour frames show it ringed); 1/3/6 → progress indicator; 2/4/5/7 → Lucide 0xe077 circle-alert; 0 → 0xe077 in Color(0xFFFB8C00). | `AnalysisStatus::icon`, drawn in the status bar. |
| `ProjectBottomBar::build` | **0x2708a44** | Items: branch "main", wrench 0xe1b1 "Production" (tooltip "Switch environment", key "bottom-bar-environment"), analyzer label, refresh 0xe149 "Refresh analyzer" (0xe13c "Initialize analyzer" when not initialised), `_IntercomBottomBarButton` (Help). | Same icons/tooltips (0xe1b1, 0xe149 confirm the earlier visual picks). |
| `SyncIndicator::build` | **0x272e6c4** (ev_07539947…) | `SyncStatus` synced 0 / pending 1 / sent 2 / timedOut 3 → "Synced" / "Syncing..." / "Saved" / "Not synced"; tooltips "Project is in sync with the server" / "Changes are being saved, please don't close this page or app" / "Changes have saved to the server" / "Timed out while syncing with server, project may not be up-to-date"; icons: pending = progress indicator, timedOut = Lucide 0xe633 (cloud-alert), others 0xe66e (cloud-check). | `status_rules::SyncStatus`: Synced on opening, Syncing... while unsaved, Saved after a successful write, Not synced when writing fails. The earlier cloud glyph 0xe088 is replaced by 0xe66e. |
| `ProjectErrorsButton::build` | **0x270be84** (ev_02151568…) | Bottom-bar variant: 0 warnings and 0 errors → one item "No issues" + Lucide 0xe226 (modern chrome); otherwise Warnings (0xe193) and Errors (0xe077). A count of exactly one (Smi 2) uses "Warning"/"Error". Warnings > 0 use Color(0xFFFB8C00) (PP+0x1fdb0); errors > 0 use the theme error colour. Tooltips/menu titles "Project Issues", "Project Warnings", "Project Errors". | `status_rules::issue_label` (zero → bare label as the tour frames show), `WARNING_COLOR`. |
| `_ProjectWarningsButtonState::build` | **0x1d061f8** | Count 1 → "Suggestion", else "Suggestions"; Lucide 0xe1c2; tooltip "Optimizations & Enhancements". | Same. |
| `_PreviewProjectButtonState::build` | **0x14a0784** (ev_aa981b78…) | Lucide 0xe0ba eye, size **19**; enabled tooltip "Preview App"; without a valid project (callback null; blocking errors from `getProjectErrorsInfo.blockingErrors` in `_NavBarState::_buildV2` 0x18e4690) → "Make sure your project is valid before previewing.". | Eye at 19 px, disabled with that tooltip while the project has errors. |
| `DeveloperMenuButton::build` → `_buildDeveloperOptionsMenu` | **0x2702f84** → **0x22f4208** | The `<>` button opens "Developer Menu": View Code, Download Code, Open in VS Code, Refactor Project, Download Project YAMLs; the button checks the GitHub plan feature and streams the project's GitHub repos. | `<>` opens "Developer Menu" with View Code and Download Code. The three GitHub/online items are **not rebuilt** *(18 November: Open in VS Code, Refactor Project and Download Project YAMLs are; Connect GitHub Repo and Download APK stay greyed out)*. The earlier guess that ↗ meant Download Code is withdrawn and that button removed. |
| `_CommandPaletteBar::build` | **0x27042c8** | Placeholder "Search or run a command…" (Unicode ellipsis, PP+0x11d280), compact "Search…", shortcut "⌘K". | Text corrected everywhere. |
| `SystemUiPainter._paintBar` | **0xff5d60** (ev_3977c6a1…) | Fills the bar colour if its alpha > 0, then paints leading and trailing artwork through `_paintArtwork` 0xff62d8 → `SvgDrawing.paintInto`, swapped for right-to-left, skipping cutouts. No clock or battery text exists in the pool or strings: "5:13" and "76" are fixed vector artwork. | Confirms the constant "5:13" / 76 status bar of the next section. |

# Editor chrome matched to the original's own tour videos · 12 November 2026

Live screenshots of the running original were not possible: macOS refused
Screen Recording and Accessibility to the Craft Anything process
(`screencapture`: "could not create image from display"; `native_window_capture`
saw no window even for this rebuild; `runtime_ui_read`: accessibility not granted).
Instead, the installed 7.2.41 bundle ships **ten 1600×1000 recordings of its own
editor** (`flutter_assets/web/images/builder_v2_tour_*_dark.mp4`,
`ff_studio_showcase_*_dark.mp4`) and **461 changelog notes**
(`flutter_assets/changelog.d/*.md`). One frame per second was extracted with
ffmpeg into `evidence/original-capture20261112/frames/` (hashes of the sources in
`source-sha256.txt`, contact sheets in `sheets/`, crops in `crops/`). These are
pictures of the original itself, of the same "My App" / iPhone 18 Pro project the
rebuild opens with, so they were used as the visual reference for this pass.

Icons are drawn from the original's own **Lucide300.ttf**; codepoints were
identified on rendered glyph sheets (`tools/lucide-*.png`, parser `tools/ttf_names.py`).

| Area | Original (tour frames) | Change in the rebuild |
|---|---|---|
| Status bar, left | git-branch "main" (tooltip *Version control*), wrench "Production" (*Switch environment*), terminal "Logs", cloud "Saved" / "Syncing..." / "Synced", green circle-check "Analyzer ready", rotate icon | Same items, icons and tooltips (App strings). The invented "⚡ Local Run" status item is removed (Local Run stays in the run menu). |
| Status bar, right | "Comments", "6 Suggestions" (tooltip *Optimizations & Enhancements*), "Warnings" (no number at 0), red "2 Errors", headphones "Help"; with no warnings and no errors a green check "No issues" (agent showcase) | Zero counts show the bare label; 0 warnings + 0 errors → "No issues". |
| Top bar | "My App" + chevrons-up-down; brain button **beside the command palette** opens the AI Agent Panel (changelog `20260711-061410-ai-agent-panel.md`); right: [FF logo] `<>` ↗ 👁 and a purple split button (bolt │ chevron) | Brain button moved beside the centred 312 px palette; right group `<>` (Developer Menu, decompiled above), eye (Preview App), split run button. ↗ is not rebuilt (function unknown). Local Run's top-bar controls only while its panel is open or running (`_localRunTopBarControls` 0x414e490 — visibility rule *inferred*). The coloured FF-logo button is **not rebuilt**: its function is unknown. |
| Right panel head | One card: Page Parameters ✎ / Route Settings /route ✎ / Page Imports ✎, no count | Merged card, count removed. Tabs row: the invented "Properties … </>" line removed. |
| Visibility (page) | Collapsed row "Visibility [100% ⌄] ›" | Same; › or the field opens the existing opacity controls. |
| Page (Scaffold) Properties | Bold title, chevron at right; "Background Color" field "◻ Primary Background ×"; "Safe Area [⛶][□] ●"; four switches | Section headers restyled; full-width colour chip with clear (× restores Primary Background); Safe Area mode icons (tooltips *Safe Area* / *Independent Safe Area*, App string) replace the separate "Independent Safe Area" switch. |
| Sections after it | "Nav Bar Item Properties" (Show on Nav Bar), "Additional Flutter Properties" | Kept. The invented **App Bar**, **Drawer** and **Floating Action Button** sections are removed from the Scaffold panel. |
| Widget tree | HomePage › Column, **AppBar › Text** | Page elements (AppBar › Text, Drawer, End Drawer, FloatingActionButton) are listed after the body; selecting one shows its own panel. Labels there are App strings (Title, Background Color, Text Color, Center Title, Back Button, Elevation, Icon). |
| Left panel | Two cards: explorer (≈34 % of height, 306 px at 1000) and Widget Tree | Split into two cards (34 %, min 300 px); "View All Pages" moved from the explorer to the command palette (`viewAllPages` 0x13e7204 / string 0x3f10170 — palette placement *inferred*). |
| Canvas toolbar | "− Fit + ⛶" pill; "📱 iPhone 18 Pro ⌄ │ rotate" pill | Lucide phone/chevron/scan glyphs, Material screen_rotation, divider. The round "sliders" button at the canvas's top right is **not rebuilt** (function unknown). |
| Device status bar | "5:13", signal, wifi, battery reading **76** — identical in the tour videos and capture 250 (different project) | Clock "5:13" and a 76 % battery with its number, instead of the invented "9:41". |
| Side buttons by the device | window-with-top-bar and window-with-bottom-bar icons | Glyphs changed to match; their actions (page settings / preview) remain the rebuild's *inference*. |

Still different or unknown: the macOS unified title bar with traffic lights in the
top bar row; the FF-logo and canvas "sliders" buttons; the "add child" icon on each
widget-tree row and the tree header's three icons; the Background Color variable
icon; default folder open states (the tour opens *pages* and closes the platform
folders, the person's capture 3 shows the reverse).

# Fresh completed decompilation: AI Skills whitespace · 12 November 2026

The installed original main executable and its App framework were opened with
`core_target_open`. Feature/settings/message searches used `native_strings_find`;
native xrefs were checked before following the same-build Dart pool metadata
and actual outgoing calls. This pass individually awaited the launcher's
`native_function_pseudocode` result and **nine App function results** listed
below. Standalone Ghidra independently finished all nine App decompilations.
Complete receipts, original-byte spans, hashes, instructions and C are in
[evidence/skills-trim-deep20261112/](evidence/skills-trim-deep20261112/README.md).

The resulting production fix in `src/skills.rs` removes boundary **U+FEFF BOM**
characters exactly as the original does. Previously Rust `trim()` retained
them, rejecting copied names and accepting BOM-only descriptions/instructions
or BOM-wrapped starter templates. The same original normalization now governs
validation, template detection, saved content, notices, exports and agent text.
Raw draft change detection remains the original raw-text comparison.

## Completed function reads and addresses

| Original entry | Function / evidence from the completed read |
| --- | --- |
| **0x1000047e8** | MainFlutterWindow.awakeFromNib; native registration and theme/window channels. This is launcher code; Skills business rules are in App. |
| **0x265a0ec** | SkillsSettingsPane.build; settings context and Skills UI construction. |
| **0x1a6f600** | canSave; trims name, description and body through **0x87d8** at **0x1a6f64c**, **0x1a6f66c**, **0x1a6f694**, then checks validation, untouched template and changes. Existing scope/loading gates remain distinct. |
| **0x1a6f8ec** | untouchedTemplate; existing-skill branch skips the guard. New-skill body and starter are both trimmed at **0x1a6f938** and **0x1a6f948** before equality. |
| **0x1a6fa58** | Editor save; calls **0x87d8** for name, description and body at **0x1a6fbc4**, **0x1a6fbe0**, **0x1a6fc08**. |
| **0x1a6f9a8** | isValidSkillName; rejects UTF-16 length greater than **64** before testing its lazily initialized regular expression. The exact lazy regex field is still unresolved by this pass; existing lowercase-run validation retains its prior evidence. |
| **0x87d8** | StringBase.trim; calls first-non-whitespace at **0x8804 → 0x8a08**, then last-non-whitespace at **0x8838 → 0x88ac**. All whitespace returns the empty pool string; otherwise returns the bounded substring, or the original string when unchanged. |
| **0x8a08** | StringBase._firstNonWhitespace; scans one- or two-byte string storage forwards. Explicit comparisons include **0x85** and **0xFEFF**, with the exact set below. |
| **0x88ac** | StringBase._lastNonWhitespace; scans backwards with the same set. |
| **0x2a0064** | parseWorkspaceSkill; matches frontmatter, loads YAML and validates a string name. A string description is normalized by **replaceAll(RegExp(r'\s+'), ' ').trim()**; non-string description becomes empty. Regex text is loaded at **0x2a0228**, replacement space at **0x2a0258**, trim call at **0x2a0264**. This pass reuses that description rule for the local agent-context adapter; it does not add the complete original workspace scanner. |

## Exact sets, formulas and behavior

The forward scan **0x8a08..0x8b48** and reverse scan
**0x88ac..0x89ec** establish this set of **26** whitespace characters:

~~~text
Wtrim = U+0009..U+000D, U+0020, U+0085, U+00A0, U+1680,
        U+2000..U+200A, U+2028, U+2029, U+202F, U+205F, U+3000, U+FEFF

trim(s) = remove the maximal prefix and suffix consisting of Wtrim
savedSkill = (trim(name), trim(description), trim(instructions))
untouchedTemplate = isNew && trim(instructions) == trim(starter)
descriptionForAgent = trim(replaceAll(description, RegExp(r'\s+'), ' '))
~~~

Dart regex whitespace uses the same set **excluding U+0085**, so internal
NEXT LINE is preserved in the agent description while internal BOM is replaced
by a space. These operations are separate. `reference.dart` independently
executes the local Dart **3.10.8** SDK over every BMP code point and eight text
vectors; its trim set agrees with the original machine-code comparisons.
That SDK is a separate oracle, not an original-runtime capture or decompiled
source. Rust tests compare the complete sets and resulting text, then exercise
real save, duplicate detection, template/empty gates and workspace export.

## Reference trail and limits

Original launcher SHA256:
`edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
Original App SHA256:
`f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
Fresh `native_strings_find` receipt
**ev_fbc34c1a92a7e2ba0bbe13f8068cf63172b73e8fab0affe70afefed798fa01b7**
finds SkillsSettings **0x3d90900**, SkillsSettingsPane **0x3e83560**,
isValidSkillName **0x40f2ce0**, Published. **0x4190a50**,
Discard your changes to this skill? **0x43083b0**, Who gets it **0x4446f10**.
These are **string addresses**, never described as function entries.

Whole-App xrefs return none for the name/discard strings, and the whole-App
pseudocode request cannot discover **0x1a6f9a8**. The failure is retained in
`initial-reads.json`. Same-build retained symbol/pool metadata bridges those
Dart objects to the functions; `extract.py` freshly verifies the installed
original hash and every complete span. Each span was opened as ARM64 at its
original address, then its outgoing references and pseudocode were awaited.

Craft's Ghidra bridge stops before startup for these spans. Its completed
results explicitly identify the approximate register-level lifter; loop shape
and Dart calling conventions must not be treated as exact recovered source.
Standalone Ghidra's nine completed results, annotated original instructions
and the independent Dart vectors corroborate the rules actually implemented.
No account API, Personal/Team publishing or full-product parity is claimed.
Local project storage, egui rendering and managed sync paths remain adapters.

Validation results for the rebuilt app are recorded in
`evidence/skills-trim-deep20261112/validation.json` and its browser/check receipts.

---

# Correction de navigation AI Skills · 12 novembre 2026

AI Skills appartient à **App Settings → Project Setup**, après Dev Environments,
dans le build original 7.2.41 étudié. Le rangement GENERAL des passes précédentes
était un choix local incorrect et est remplacé. `groupData` à **0x18a1688** charge
le tab skills dans Project Setup, après devEnvironment (**0x18a167c**).
`settingsTabData` fournit le pictogramme NewFFIcons **U+E9DB** (**0xfc3f70**)
et les termes skills, agent, ai, procedures, conventions, SKILL.md
(**0xfc3ef0..0xfc3f2c**). `src/settings.rs` utilise désormais ces valeurs.
La visibilité sur tous les comptes/versions et les services authentifiés ne
sont pas démontrés. Preuves, méthode et contrôles :
[evidence/skills-navigation20261112/README.md](evidence/skills-navigation20261112/README.md).

---

# Fresh Deep reads: AI Skills draft rules · 12 November 2026

This pass opened the installed original's main executable with
`core_target_open`, searched feature names, settings and messages with
`native_strings_find`, followed native references, and awaited **26 separate
`native_function_pseudocode` results**: the native window setup and **25 App
feature functions**. All 25 App spans also have independently completed
standalone Ghidra output. These are completed function reads, not string-only
observations. Receipts, original bytes, annotated instructions and C output are
in [evidence/skills-pseudocode-deep20261112/](evidence/skills-pseudocode-deep20261112/README.md).

The production change is in `src/skills.rs`: **draft changes compare raw text**,
while saving trims the text; **the untouched starter restriction applies only
to a new skill**. Existing skills can save that nonempty content, reopen, export
and supply their description/pointer to the agent. The helper text follows the
same new-skill predicate. The previous implementation trimmed before checking
changes and rejected starter content for existing skills and workspace exports.

## Original files and reference trail

- Main executable: `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`,
  SHA256 `edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
  `MainFlutterWindow.awakeFromNib` **0x1000047e8** is called by its Objective-C
  wrapper at **0x100009f3c**. Its completed pseudocode contains the native
  theme/window channels and plugin registration; the Skills rules live in App.
  Receipts **ev_c6b0b7c65284c9c65cb5dc2a3d1b8a6462a1e4385c0449b932efa8d2ce5a3b8c**
  and **ev_a20ee2bf7ffb65d28bc7accdcc5f5f9be8396197a5db77468a392e65cce15f20**.
- App: `Contents/Frameworks/App.framework/Versions/A/App`, SHA256
  `f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
  Fresh searches find `isValidSkillName` **0x40f2ce0**, `SkillEditorForm`
  **0x3e3b2e0**, `SkillsManager` **0x438d760**, `No skills yet` **0x43850d0**
  and `Discard your changes to this skill?` **0x43083b0**. These are string
  addresses, not function entries. Search receipts:
  **ev_5a0319b489c2ed8004abd9172490cb2630646fa36c2bf12efefc283c9bdc98f1**,
  **ev_9986e7e224b186262fde63eb0e4af0b758778bc8d22a99612252b2abbf5c6a3c**.
- The whole-App engine reports no static xrefs for the selected Dart strings
  and cannot discover the function at **0x1a6f9a8**. Both results are retained;
  they do not establish absence. This build uses an object pool. Retained
  boundary/name/pool metadata from the identical build supplies the bridge;
  `extract.py` freshly verifies the original hash and each complete ARM64 span.
  Each span is opened as raw ARM64 at its original address before its awaited
  pseudocode call. No raw snippet is described as an independently installed app.
- Actual outgoing references from **canSave 0x1a6f600** call name validation at
  **0x1a6f654 → 0x1a6f9a8**, the template predicate at
  **0x1a6f6a4 → 0x1a6f8ec**, and change detection at
  **0x1a6f6b0 → 0x1a6f6e8**. **Save 0x1a6fa58** calls canSave at
  **0x1a6fad8**, then trims name/description/body at **0x1a6fbc4**,
  **0x1a6fbe0**, **0x1a6fc08**. Workspace reading calls its parser at
  **0x29fe6c → 0x2a0064**. Reference receipts:
  **ev_a5cfb5ef95b60a28cc2ca8bcafc773e4d398926822819d3f6f625aebb38012a5**,
  **ev_fe38e79a28620408c3f5dc20341a057eb642dfe164ea284c4c5442d31c95b5e3**.

## Recovered formulas and complete read inventory

| Original function(s) | Observed rule and production scope |
| --- | --- |
| **0x1a6f6e8**, `changed` | When an edit callback exists, `rawName != initialName OR rawDescription != initialDescription OR rawBody != initialBody OR scope != initialScope`. The controller values and snapshots are compared directly; there is no trim call in this function. Initial snapshot fields are at object offsets **0x70**, **0x78**, **0x80**, and **0x50**. Production now compares the raw `Skill`; its scope is fixed to Project. |
| **0x1a6f8bc**, `isNew`; **0x1a6f8ec**, `untouchedTemplate` | `isNew = existing == null`; `untouchedTemplate = isNew AND trim(body) == trim(starter)`. The existing-skill branch at **0x1a6f918** returns false before either trim. Production now shares this predicate between the save gate, publish guard and helper text. |
| **0x1a6f600**, `canSave` | `!saving AND scope != null AND isValidSkillName(trim(name)) AND trim(description).isNotEmpty AND trim(body).isNotEmpty AND !untouchedTemplate AND changed`. The local editor is synchronous and supports writable Project scope; cloud permission/saving states are not reproduced. |
| **0x1a6f9a8**, `isValidSkillName` | String length **≤64**, then a regular-expression match; the length compare is at **0x1a6f9d0**. Form help at **0x1a6e140 / PP+0x149220** specifies lowercase letters/digits in hyphen-separated runs. The same build contains literal `^[a-z0-9]+(-[a-z0-9]+)*$` at **PP+0x7f348** for workspace names. The backend's separate lazy regex field at **PP+0x149360** is not resolved by these reads; equality of those two field objects is not claimed. The local ASCII validator retains the proven 64-character limit and the form's stated syntax. |
| **0x234cbe8**, editor initialization; **0x1a6fa58**, editor save | Initialize from an existing skill or empty name/description plus starter (**0x234ccb8 / PP+0x149358**); capture initial raw text and scope. Save gates through canSave, trims all three text fields, retains existing metadata and closes on successful callback. The local adapter stores JSON in Project.settings and preserves its local conflict checks. |
| **0x1a6de70**, editor build; **0x1a7398c**, dialog | Name, scope, description, instructions; new/existing and read-only state choose labels and enabled actions. The starter hint at **0x1a6e948 / PP+0x149280** uses `untouchedTemplate`. Original instructions use a code editor with a **42**-wide line-number gutter (**PP+0x1492a0**); egui's multiline input and modal geometry are local adaptations. |
| **0x1a7039c**, scope setter; **0x1a70520**, scope description | Set the selected scope then refresh; describe Project, Personal or Team. Only the local Project branch is supported. |
| **0x1a7011c**, discard confirmation | An unchanged draft can close directly; a changed draft requests confirmation. The production Cancel/Escape path now observes whitespace edits through raw change detection. |
| **0x1a6ff10**, anonymous error-relabel callback | Regex-based error text replacement, not the discard dialog body. The retained extraction label `discard-text` was only a working label and is corrected here; no discard behavior is inferred from this function. |
| **0x1a7055c**, manager build; **0x1a7154c**, modern manager; **0x265a0ec**, settings pane | Render the manager and description, Refresh and New skill, with publishing governed by permissions. The description states Project > Personal > Team precedence. The local list has Project scope only; no remote permission result is simulated. |
| **0x1a713f0**, count label; **0x265b038**, row; **0x265c140**, empty state | For `n` rows and `s` shadowed rows, show `(n-s)` skill(s) in effect and, if `s>0`, `s` not in effect. Empty Project text is `No skills yet`. Empty icon is **Lucide300 U+E05F**, loaded at **0x265c1fc / PP+0x116478**. All local Project skills are in effect, so the existing counter is the `s=0` case. |
| **0x1a73670**, open; **0x1a74d20**, create; **0x1a74014**, manager save | Open existing data or a new editor, supply an allowed scope/save callback, reject duplicate names in the same scope on creation, and refresh after success. Existing local immutable-name and duplicate behavior is retained. Remote API/analytics branches remain outside this adapter. |
| **0x1a71ee0**, delete | Confirm deletion, distinguish cancelled/success/already-gone results and refresh. The Project confirmation says agents stop receiving the skill at their next workspace sync. Local deletion and managed-file sync follow that timing; account API and analytics are not implemented. |
| **0x29fac8**, workspace reader; **0x2a0064**, parser | Read child `SKILL.md` files from supplied workspace roots, parse YAML frontmatter, require a string name matching the workspace pattern, collapse description whitespace (`\\s+` → one space, then trim), keep first occurrence by name and sort results. Frontmatter regex is **PP+0x7f338**. This parser does not apply the editor's untouched-template restriction. Production retains its managed Project export, validation and description/pointer context; arbitrary original workspace-root loading is not claimed. |

## Validation and remaining limits

The Craft Ghidra bridge times out or stops before starting for these targets;
the successful Craft receipts explicitly report the approximate built-in
register-level lifter. Standalone Ghidra independently completes all **25**
bounded App reads. Its C still contains unresolved Dart runtime calls and type
warnings; the formulas above are checked against the original branches,
direct calls and retained same-build field/pool annotations.

**261 active Rust tests pass**, with one pre-existing ignored system test.
The build succeeds with **17 existing warnings**. Three accepted Chrome runs
cover **150 native commands, 51 state assertions and 456 browser steps**, with
zero command failures, browser error events or pending commands. They exercise
raw whitespace/discard, the new-only template gate, saving existing template
content, unchanged-save blocking, nonempty validation, export/reload and the
existing duplicate/create/edit/delete flow at **1600×1000** and **1100×700**.
The browser dispatches actual egui input and displays rasterized production
meshes; it is a test adapter, not a separate HTML product implementation.

The first desktop receipt captured **16 pending commands**. It is retained as
`excluded-desktop-pending.*` and its 47 native commands are excluded from the
accepted totals. A screenshot-save JavaScript request exceeded the tool's
64,000-byte review limit; receipt-to-PNG decoding subsequently saved the same
evidence successfully. No rejected save is counted as a browser validation.

The original account API, Personal/Team publishing, permissions, full workspace
scanner and whole-product/pixel parity remain unverified. Existing project
storage, sync paths, ownership manifest and export transport remain explicitly
local adapters. Earlier sections below describe historical passes; this
section corrects their broader starter-template and trimmed-draft statements.

---


# AI Skills du projet · captures et instructions originales · 12 novembre 2026

L’écran manquant de la référence 367 est raccordé à App Settings. La capture
établit le titre, la description, Refresh, New skill et l’état vide. Les octets
originaux du build f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0
corroborent les autres libellés et règles :

- `isValidSkillName` **0x1a6f9a8**, comparaison à 64 **0x1a6f9d0**, regex
  `^[a-z0-9]+(-[a-z0-9]+)*$` du pool **PP+0x7f348**.
- `canSave` **0x1a6f600** : nom valide, description et instructions non vides
  après trim, modèle initial remplacé et modifications présentes ; `changed`
  **0x1a6f6e8**, `untouchedTemplate` **0x1a6f8ec**.
- Formulaire **0x1a6de70**, initialisation/modèle **0x234cbe8**, titre
  **0x1a7398c**, enregistrement **0x1a6fa58**, doublon **0x1a74014**.
- Abandon **0x1a7011c**, suppression et effet à la prochaine synchronisation
  **0x1a71ee0**. Liste moderne **0x1a7154c**, compteur **0x1a713f0**,
  description **0x265a0ec**, état vide **0x265c140** : glyphe Lucide300 U+E05F
  chargé à **0x265c1fc**, **PP+0x116478**.
- Lecture des fichiers `SKILL.md` **0x29fac8** et frontmatter nom/description
  **0x2a0064**. 25 portées complètes d’instructions conservées, sans revendication
  de nouvelles lectures en pseudocode.

`src/skills.rs` implémente les opérations locales du projet et la synchronisation,
`codegen::export_report` les écrit, `ai_builder::send_turn` transmet leurs pointeurs
aux quatre agents. Les scopes personnels/d’équipe, l’API FlutterFlow, les droits
et le rangement exact du formulaire ne sont pas reconstruits ni déclarés prouvés.
Le stockage, les chemins et le manifeste sont des adaptateurs locaux décrits dans
[evidence/skills-completion20261112/README.md](evidence/skills-completion20261112/README.md).

---

# Fresh decompilation: picker cursor and file settings · 12 November 2026

This pass opens the original main program with `core_target_open`, searches
names/settings/messages with `native_strings_find`, follows the references,
and completes **21 individually awaited `native_function_pseudocode` reads**:
the actual native main and 20 App functions. Full receipts, fresh original
bytes, annotated instructions and completed standalone Ghidra C are in
[`evidence/controls-decompiled20261112/`](evidence/controls-decompiled20261112/README.md).
The production picker now uses the recovered cursor resolution and scrolling
rules. These focused reads do not establish whole-product parity.

## Programs and reference trail

- `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
  `edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
  Name search and `native_name_xrefs_list` locate `_main` **0x100021e18**.
  Its pseudocode calls AppKit's application entry point and exit; it contains
  no variable-picker rules. Receipt
  `ev_0f6188626388e9802c21aed616e48c7402f8ab37bda73f3493bf22cf08a368f8`.
- The editor logic is in
  `Contents/Frameworks/App.framework/Versions/A/App`, SHA-256
  `f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
  Fresh string searches find **Hide Settings 0x3c86910**, **Show Settings
  0x41b5010**, **get:showSettingsPanel 0x3f058e0**, **_onV2KeyEvent
  0x41f5940**, and **_resolveCursor@485164525 0x420acd0**.
  Receipts `ev_f3005e5091bc76887ed826a158db4e8c559dfb17abdaf38db860d4e390da56d4`
  and `ev_a6681569423dcc4f712f6c8f2e702b180108024e22a4d49bf4925d9d278ee39d`.
- `native_xrefs_list` finds **zero static references** to the searched Dart
  strings. This is not evidence that they are unused: this AOT build reads
  strings through its object pool. Retained metadata from this identical
  build supplies function boundaries and pool decoding; the extractor rereads
  and hashes every selected ARM64 byte range in the currently installed App.
  The whole-App pseudocode request at 0x1615784 is honestly retained as
  `function_not_found`. Each exact byte range is then opened as ARM64 raw code
  at its original virtual address and read separately, awaiting its result.
- The string-to-code bridge is explicit: **0x25b6c90 / PP+0x17ab38** loads
  `Hide Settings`; **0x25b6c9c / PP+0x17ab40** loads `Show Settings`, inside
  **CodeEditorButtonsWidget.build 0x25b58ac**. Its freshly followed outgoing
  references call **showSettingsPanel 0x25b4e54** at **0x25b6c3c** and
  **0x25b6c60**. The key handler directly calls **_resolveCursor 0x1646928**,
  **_moveCursor 0x1615784**, **_revealCursor 0x16158b8**, and the repeat helper
  **0x16496ac**. Original direct-call/pool edges are retained in `manifest.json`.

## Recovered values, formulas and rules

| Original function address | Recovered rule | Production use |
| --- | --- | --- |
| **0x1646928**, `_resolveCursor` | Empty rows return **-1**. Retain an existing row identity; if absent, repeatedly remove the last hierarchy segment and try its ancestors. If none remains, use **clamp(previousIndex, 0, n−1)** and retain that row's identity. | `resolve_cursor` retains the local row, its source parent, or the clamped previous position. The local tree has two levels. |
| **0x1646ca4**, `_firstMatchIndex` | Empty query or inactive picker mode returns **-1**. Otherwise prefer the first matching actionable leaf (**0x1646de8**: callback present and leaf flag), then the first matching row, then **0**. | Search Enter can activate a matching value without a preceding arrow/click. Vertical movement resolves this starting position before moving. The existing unavailable-choice guard remains a local constraint. |
| **0x1646f78**, `matches`; **0x1646efc**, alias predicate | Case-insensitive literal containment of the query in the display name or a supplied alias. This cursor predicate is distinct from the fuzzy hierarchy filter. | Current local display labels supply this predicate; complete original alias lists remain unverified. A fuzzy-only result falls back to the first visible row. |
| **0x1648f78**, `_onV2KeyEvent` | Tab key ID **0x100000009** is handled. Down (**0x100000301**) uses **0** without a resolved cursor, otherwise **(i+1) mod n**. Up (**0x100000304**) uses **n−1** when **i≤0**, otherwise **i−1**. Enter (**0x10000000d**) and numpad Enter (**0x20000020d**) invoke the row's action; horizontal arrows expand, collapse or move to the parent/first child. | Existing wrapping/Tab handling retained; the new resolver supplies the correct starting row. egui maps Enter through its single Enter key; original physical numpad distinction is not claimed. |
| **0x16496ac**, `isVerticalArrowRepeat` | Only vertical arrow repeats qualify, subject to the original runtime repeat flag. | Repeated Up/Down move; repeated Enter/horizontal actions remain suppressed. The standalone adapter has no original runtime flag setting. |
| **0x1615784**, `_moveCursor`; **0x1615ef0**, state callback; **0x1615688**, `_hoverRow` | Reject out-of-range indices; update identity, index and keyboard-origin state. `fromKeyboard` defaults to **true**; hover passes **false** and skips cursor reveal. | Previous position is retained. Pointer hover does not scroll the list. The local query/caret capture policy remains documented as an adapter. |
| **0x16158b8**, `_revealCursor`; callback **0x1615a14** | `withChildren` defaults to **false**. Reveal is scheduled after the frame. Descendants share **parentKey + U+001F**. Reveal the final descendant using **keepVisibleAtEnd**, then keep the parent/cursor visible using **keepVisibleAtStart**; no centering policy is requested. Pool slots **0x10bd78**, **0x10bd80**, separator **0x19bc88**. | Visible rows now keep their scroll position (`scroll_to_me(None)`). Expanded local subtrees reveal their union, anchoring the parent at the top when the subtree exceeds the viewport. egui scheduling, padding and animation remain local adapters. |
| **0x25b58ac**, toolbar build; **0x25b4e54**, `showSettingsPanel` | Toolbar selects `Hide Settings` / `Show Settings` through the visibility getter. The getter also checks selected entity/configuration, so it is not an unconditional global default. | Existing per-file labels and visibility control retained. The file workspace's supported entities and draft-preservation behavior remain its local model. |
| **0x25b7478**, toggle wrapper; **0x25b74ac**, toggle body | Negate the current properties flag and notify. ARM64 **0x25b74c4** uses Dart Boolean **XOR 0x10**, rather than modifying a project field. | Existing `settings_hidden = !settings_hidden` remains a view-only preference. Saving, locking and draft edits are separate operations. |

The four ancillary toolbar callbacks **0x25b86e8**, **0x25e30c0**,
**0x25b8b6c** and **0x25b8bc8** were also individually read while following
the header. Their calls open/help with other actions; they are **not** described
as the settings toggle and no new behavior is inferred from them. The manifest
uses neutral `toolbar-*` labels for these reads.

## Engine limits and validation

Craft's Ghidra bridge times out/stops; its 21 successful pseudocode receipts
explicitly use the approximate built-in register-level lifter. Independently,
standalone Ghidra completes all **20 App functions**, with saved C and completion
records. Rules above are checked against original ARM64 branches and pool loads;
generic Dart calling-convention guesses are not treated as recovered source.
Its nonfatal blocked cache-maintenance write remains in the log.

`src/variable_sources.rs` consumes the resolver/scroll rules. Production-egui
tests cover identity loss, parent recovery, clamping, literal versus fuzzy
starting rows, search Enter, unchanged scroll for seven visible rows, real
binding assignment, save/reload and export. `src/audit_browser.rs` exposes the
actual scroll offset and accepts JSON numeric equality (`0` / `0.0`) in
observations. Browser results and the final build/check are recorded in the
linked dossier; no full-product or authenticated-service parity is asserted.

---

# Screenshot completion and keyboard integration · 12 November 2026

`evidence/parity-completion20261112/` retains the supplied-reference comparison,
42 freshly read original ARM64 function spans, the retained same-build symbol/
object-pool boundary, and hashes for the original Lucide300 font and Firebase
Remote Config SVG. This is an instruction-level inspection, not a new claim of
42 successful pseudocode decompilations. Source roots alone can retain legacy
icons; the modern shapes in supplied picture 2 take precedence where they differ.

The variable picker now draws icons with explicit original font families and
the original tinted Firebase asset. Original 0x161508c uses 16-point Lucide300
and 14-point legacy glyphs. 0x16152f8/0x14a6f44 supply modern substitutions;
the sliders, simple hexagon, globe, diff, eye and braces shapes are visually
matched to picture 2 rather than misreported as that legacy-root mapping.

Original _onV2KeyEvent at 0x1648f78 establishes consumed Tab, wrapping Up/Down,
Enter activation and horizontal expansion/parent navigation. _moveCursor at
0x1615784 and _revealCursor at 0x16158b8 establish cursor reveal. These now drive
the production source list. The two-level local hierarchy, filtered-query caret
handling and disabled-choice guards remain explicit local adapters. Choosing a
leaf uses the existing typed binding/validation/export path, not a test setter.

Supplied picture 4 shows the visibility control beside the file lock. Original
0x25b6c38–0x25b6cb8 supplies showSettingsPanel and Hide Settings / Show Settings;
0x25b7478/0x25b74ac toggle properties. The local view flag hides the file settings
and gives its space to the source without discarding the draft. The pictured
eye glyph is used; the older header's panelRightClose icon is not attributed to
the supplied screenshot. This view preference is not serialized into the project.

Validation and limits are recorded in the new dossier. All captures show actual
production egui meshes rasterized on CPU, with browser-dispatched native input;
the native-window rebuild screenshot is a separate check. Opening a section,
loading a reference, or matching an icon does not prove every function or service.

---

# Fresh original-function pass: component string presence · 12 November 2026

This pass opened the installed main executable, searched names, settings and
messages in both native programs, followed references and completed **13 new
Craft pseudocode reads**: one native main handler and 12 App functions. The
rebuild now displays typed component-parameter titles, distinguishes a missing
string from an explicitly empty string, and provides the recovered clear-value
operation. Full application parity is not established by this focused pass.

## Programs, searches and references

`core_target_open` opened the actual main program
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
The old filename ending in `/FlutterFlow` does not exist. Fresh
`native_strings_find("setInterfaceScale")` finds **0x10099fb20**;
`native_xrefs_list` follows **0x1000064f4** to handler **0x100005cb8**.
Its separately awaited `native_function_pseudocode` receipt is
`ev_12e807f8bbe530adb24f063cdccbbd1bd193a7f33509a32a32ea100fab6fc329`.
The failed/missing Double argument falls back to **1.0** at **0x1000065d0**;
the rebuild already consumes that default. This handler is native window
integration, not the component editor.

`core_target_open` also opened the installed
`Contents/Frameworks/App.framework/Versions/A/App`, SHA-256
`f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
Fresh `native_strings_find` calls find **Component Parameters 0x3dd4c00**,
**ComponentPropertyEditor 0x3d6dd10**, **componentPropertyEditors 0x3eb45e0**,
**Allow Translations 0x3da40e0**, and **Unset 0x3e43a90**. The broad Required
search is explicitly partial (24 of 248); Default Parameter Value returns zero
hits. These strings are data addresses, not function entries. The scanner
misses `[Empty String]`; a fresh `native_bytes_find` finds its original bytes
at **0x455e5f0**, and `List < ` at **0x3e30e20**.

Ordinary Dart string xrefs are empty. The whole-App pseudocode lookup for
**0x24b7520** returns `function_not_found` after the four-second Ghidra bridge
timeout. Both results are retained. Same-build snapshot metadata supplies
function boundaries/names and object-pool descriptions; `extract.py` verifies
the installed original hash, freshly reads every selected ARM64 instruction
span and scans direct branch references. Each span was opened as raw ARM64 at
its **original virtual address**, and its Craft pseudocode result was awaited
before proceeding to the next one. These are fresh original bytes annotated
using retained metadata, not a claimed fresh whole-snapshot decode.

Examples of followed original instruction references:

- **0x1f9e710 → 0x1fa027c**: widget property dispatch enters component editors.
- **0x24b5638 → 0x24b7520**: the editor obtains the parameter pass.
- **0x24b74cc → 0x111e990**: the parameter heading obtains its type title.
- **0x24b82c8 → 0x24b7520**, **0x24b82e8 → 0x15e48c**: clear obtains the
  pass and removes string-field presence.
- **0x24b832c → 0x24b7520**: the setter obtains the same pass before writing
  its string, including an empty string.

## Completed App function reads and recovered rules

| Original entry | Recovered role / rule |
| --- | --- |
| **0x1fa027c** | Creates the component property-editor group. |
| **0x238c9a4** | Initializes the component-parameter editor state. |
| **0x24b5588** | Dispatches editors by parameter type; the String branch also has Allow Translations. Translations and widget-builder parameters are not implemented by this change. |
| **0x24b743c** | Heading is `name + "  [" + parameterTypeTitle + "]"`. |
| **0x111e990** | Type-title construction; DateTime stays DateTime, ordinary names use title case (ImagePath → Image Path); lists wrap the title in **`List < `** and **` >`**. Other schema-specific branches remain outside the local scalar mapping. |
| **0x24b7520** | Looks up the node's passed-parameter map by parameter identifier and lazily creates a pass when absent. A pass object does not establish that its string value is present. |
| **0x24b8010** | String-editor construction checks presence independently of string length; missing value → **Unset**, present zero-length value → **[Empty String]**, nonempty value → no empty-value hint. `parameter-default` is a working filename, not a recovered function name. |
| **0x97340** | Shared protobuf presence helper used by the string-editor checks; calls `_has`. Its retained symbol name belongs to another message sharing the same implementation. |
| **0x24b82a0** | String-clear callback obtains the input and calls the shared field-clear helper. |
| **0x15e48c** | Shared protobuf clear helper calls `_clearField`; its retained `clearLegacyActionParameter` name is a deduplicated alias, not evidence that this component is an action parameter. |
| **0x24b8304** | String-set callback ensures the input and writes the supplied String with `_setString`; no trimming or empty-to-null conversion occurs in this callback. |
| **0x24b78e4** | A separate widget-builder selection callback compares the previous selection and initializes parameter passes when it changes. The earlier working filename `parameter-change` does not imply a scalar-string setter. No widget-builder behavior is transplanted here. |

The relevant rules consumed by the current build are:

```text
typeTitle = scalarTitle, or "List < " + scalarTitle + " >"
heading = parameterName + "  [" + typeTitle + "]"
stringHint = !hasValue ? "Unset" : value.length == 0 ? "[Empty String]" : none
setString("") retains hasValue = true
clearString() removes hasValue
```

`src/inspector.rs::component_parameter_ui` applies these rules, and the real
ComponentRef branch in `src/right.rs` calls it. The Input map distinguishes
`Some(Input { value: "", ... })` from an absent entry. Typing an empty string
keeps the explicit override in canvas evaluation, saved JSON and generated
Dart; Clear value removes it. Merely viewing a parameter does not create an
override. Spaces are preserved. The existing local definition-default fallback
then applies after clearing; this pass does **not** claim that fallback was
recovered from the original callbacks. The Rust map omits empty pass objects;
the button caption/placement and Data Type/Enum titles remain local adapters.

## Evidence and verification scope

Receipts, original span hashes, annotated assembly, direct references and
completed C output are under
[`evidence/component-parameters-deep20261112`](evidence/component-parameters-deep20261112/README.md).
Craft's reads explicitly identify its approximate register-level fallback;
standalone Ghidra separately completed **all 12 App functions**, with one
nonfatal cache-maintenance warning retained. Dart calling-convention artifacts
remain visible; original instructions and pool literals corroborate the applied
rules. The rebuilt binary passes **253 tests** (one existing ignored test) and
**three Chrome runs: 138 steps, 43 commands, 15 state assertions**, including
empty/cleared/space-only values, real save/reopen/export and the narrow layout.
`rebuild_check` passes build, startup/drawing and all 491 mechanics entries;
`verify.py` confirms original spans, receipts, captures, exports and the exact
source/binary hashes still match the browser-tested build.
Authenticated services, translations, full parameter schemas and complete
product parity remain unverified.

---

# Local component wiring and screenshot typography · 12 November 2026

This pass fixes reconstruction defects; it does not claim fresh original-function recovery.
`render::Renderer::with_component` evaluates instance arguments in the caller scope,
then uses an isolated Runtime for both layout and painting, including nested components.
Component-parameter fallback reads the matching component definition, independently of
same-named page parameters. Inspector browsing preserves inherited defaults without
writing overrides. Design-token lists use `codegen::list_literal`; component exports
import the component definitions referenced in their widget trees.

Picture 2 establishes the semibold title and SOURCE label; both now use the existing
Inter SemiBold face. Complete glyph/pixel equivalence remains unproven. A saved export
is compiled and exercised in Flutter widget tests, and 12 synchronized Chrome runs
validate the actual egui controls and captured states. See
[evidence and scope limits](evidence/parity-final20261112/README.md).

---

# Fresh original-function pass: variable search · 12 November 2026

The variable picker now uses the original **strict fuzzy score < 1.0**, with
prefix forcing disabled, together with the original case-insensitive literal
fallback. The old substring-only filter missed typos such as `scren widht`.
Matching a source retains its children; otherwise matching children retain their
source heading. Results keep the existing hierarchy order. The empty-result
message is now **No matching variables**, as in the original.

## Opened programs and trace provenance

`core_target_open` opened the installed main program at
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
The initial filename without ` Studio` does not exist. Fresh
`native_strings_find("flutterflow/window")` finds appearance data at
**0x10099f960** and state data at **0x10099f980**. `native_xrefs_list` follows
appearance reference **0x1000079f0** to registration closure **0x100007520**.
Its separately awaited `native_function_pseudocode` result is
`ev_bac1f0f0fe4667a7712f5e1c49438091d1e17f361ad8ddbfd06720a4fe3d2a98`.
It registers native plugins/channels; it is not variable-search business logic.

The editor logic is in the same installed bundle's
`Contents/Frameworks/App.framework/Versions/A/App`, SHA-256
`f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
Fresh name/settings/message searches find **Set from Variable 0x3cac430**,
**Global Properties 0x4294e50**, **_filterHierarchy 0x3db3b70**,
**alwaysMatchPrefix 0x431ef30**, **No variables available 0x41758a0** and the
several private `_onSearchChanged`/`_getSearchItems` names. These are **data
addresses**, not function entries. Some known pool strings, including Search
variables, matchThreshold and No matching variables, are not returned by the
ordinary string scanner. Zero hits are retained and are not called absence.

Ordinary Dart string xrefs are empty. The whole-App pseudocode lookup at
**0x164c078** returns `function_not_found` after Craft's Ghidra bridge timeout.
The retained same-build snapshot supplies function boundaries, names and pool
descriptions. `extract.py` freshly reads the installed instruction bytes,
checks the original hash, annotates pool loads and scans actual direct branch
references. It does not pretend the retained metadata is a fresh full decode.
Every selected span was then opened at its original virtual address and its
Craft pseudocode result awaited before continuing. All 23 App receipts are in
`functions/*-craft.json`; native/search/failure receipts are in
`original-trace.json` and `settings-messages-trace.json`.

Examples of freshly followed instruction references:

- **0x161266c** calls **0x14971d4** (`fastSearch`) from **0x16125dc**.
- **0x230da44** calls **0x1498680** (`fromTerms`) from **0x230d9a0**.
- **0x14976ec** calls **0x1497740** (term scoring) from **0x14976ac**.
- **0x1497c7c** and **0x1498344** recursively call that scorer.
- **0x1647310** calls **0x1647748** (initial expansion) from **0x1647060**.

## Completed App function reads

| Original entry | Recovered role / rule |
| --- | --- |
| **0x164c078** | Search-change callback stores the typed term and schedules state updates. An administrator-only slash branch and analytics call also exist; neither is transplanted into this local editor. |
| **0x164c1bc** | Slash/admin callback stores the term and resets search/cursor-related state fields. |
| **0x164c208** | Normal callback stores the term and resets search/cursor-related state fields, with a different Boolean mode from the slash branch. |
| **0x230ca3c** | Initialization constructs the searchable hierarchy and a TextSearch index. |
| **0x230d9a0** | Indexes each node's display name plus its alias list, recursively including descendants. |
| **0x1498680** | `TextSearchItem.fromTerms` wraps supplied strings as terms; it does not create the five name variants used by the separate Components search. |
| **0x1498754** | Each supplied string term has **zero score penalty**. |
| **0x16125dc** | Empty term returns the complete hierarchy. Otherwise it calls fastSearch with **matchThreshold = 1.0**, then filters the original tree. |
| **0x14971d4** | Fast search scores candidates, sorts by score, and stops at **score >= threshold**. Its generic omitted-option default is **1.5**, but the picker explicitly overrides that. |
| **0x14975b0** | Produces a candidate's minimum term score. |
| **0x1497540** | Compares candidate scores for sorting. The working filename fast-filter is only an investigation label. |
| **0x14976ac** | Calls the scorer with **alwaysMatchPrefix = false**. |
| **0x1497740** | Case folding, Jaro-Winkler distance and word/packed-string scores; formulas below. |
| **0x1497d1c** | Jaro-Winkler similarity, prefix cap **4** and scale **0.1**; preserves Dart UTF-16 string indexing. |
| **0x14982b0** | Recursive word-score branch, weighted by **sqrt(numberOfWords + 1)**. |
| **0x161279c** | Keeps a fuzzy hit, literal display-name hit or alias hit with its full descendants; otherwise recursively filters descendants and removes empty branches. Surviving branches retain tree order. |
| **0x1612a30** | Case-insensitive literal alias matching used by the hierarchy filter. |
| **0x1646f78** | Tests a row's display name and aliases for literal query matches in cursor handling. |
| **0x1647748** | Initial expansion considers original node flags, current selection/source and query UTF-16 length **>= 3**. Complete original selection/node-flag semantics are not reproduced by the flat local catalogue. |
| **0x1647060** | Builds V2 source rows and applies initial expansion plus stored row overrides. |
| **0x1647a8c** | Anonymous row tap closure locates row context and delegates to the first-level tap handler; working filename source-row-match is not a recovered name. |
| **0x1647fc0** | Anonymous expanded-row closure updates the expanded-key set. |
| **0x1612e94** | V2 body: Search variables, SOURCE, No variables available for an empty query, No matching variables otherwise; separate options mode also has No options available. |

## Real constants and formulas consumed by the build

The threshold is freshly decoded from original pool slot **PP+0x1d808**, loaded
at **0x161265c** before the call at **0x161266c**. Its signed-varint bytes in
the installed fat file at **0x81c77c9** encode IEEE-754
**0x3ff0000000000000 = 1.0**. `pool-threshold.txt` preserves the exact bytes.
The focused decoder was rebuilt with all features from the complete pinned DAE
repository, plus the retained numeric-description patch. Both tool-source
commits are in `source-provenance.json`. No number was inferred from a border
width, the generic 1.5 default, or the Components search's different 2.0 limit.

For a zero-penalty term, with `q` and `t` case-folded after the one-character
special case, the scorer uses:

```text
single UTF-16-unit term: originalQuery.startsWith(originalTerm) ? 0 : 4
exact case-folded match: 0
initial = (1 - JaroWinkler(q, t)) * utf16Length(q)
no space in t: initial
t starts with q: max(0.05, 0.5 - utf16Length(q) / utf16Length(t))
t contains q: max(0.05, 0.7 - utf16Length(q) / utf16Length(t))
wordScore = min(sqrt(words.length + 1) * (0.1 + score(q, word)))
            over words with UTF-16 length > 1
packedScore = score(q without spaces, t without spaces)
otherwise: min(initial, wordScore, packedScore)
candidateScore = min(score(query, term)) across display name and aliases
fuzzyHit = candidateScore < 1.0
keepEntireBranch = fuzzyHit || literalNameMatch || literalAliasMatch
```

No eligible words returns the zero penalty. Jaro-Winkler's match window is
`ceil(utf16Length(q) / 2) - 1`, using its first string's length. Similarity is
`J + prefixLength * 0.1 * (1 - J)`, with prefixLength capped at 4.
Literal fallback uses lower-case containment. The original search callback
stores the term **without trimming outer whitespace**.

`src/palette_search.rs` shares the verified scorer while giving the variable
picker its own **1.0 / prefix=false / raw supplied term** configuration.
`src/variable_sources.rs` applies that matcher to source names and choices,
preserves catalogue order, and consumes the original empty-result messages at
**0x1613938 / PP+0x1aec60** and **0x1613944 / PP+0x1aec68**.

## Scope, engine limits and validation

Craft's 24 new reads (one main, 23 App) explicitly report the approximate
built-in register-level lifter because its Ghidra bridge stops or times out.
Separately, standalone Ghidra completes all **23 App functions**; its C files,
log, completion markers and nonfatal cache-maintenance warning are preserved.
Dart dispatch/calling-convention artifacts remain visible. Exact instructions,
pool constants and independently executed upstream scoring corroborate the
rules applied here. `reference_vectors.dart` runs the pinned upstream library
with the recovered picker options; all **190** score/inclusion vectors agree
with Rust, including a score exactly 1.0 that must be rejected.

The local catalogue has a source/choice hierarchy and its own project-defined
choices. It does not rebuild every original alias, deep variable tree, keyboard
cursor, administrator mode, analytics, hierarchy flag or initial-expansion
branch. Existing per-query expansion/normal expansion and popup key-priority
fixes remain local adapters, not newly claimed original behavior. Search does
not modify a saved property until a value is selected. Full-product parity
and authenticated services remain unverified.

Final validation: **252 tests pass**, one existing test remains ignored;
**190 independent Dart vectors** agree with Rust. Build succeeds with zero
errors and 17 existing warnings. Two accepted Chrome 157 runs complete **141
browser steps, 47 native commands (26 pointer/key inputs) and 16 assertions**
at 1600×1000 and 1100×700, with zero browser/native failures. Real save/export
preserves the selected Screen Width binding and its MediaQuery expression;
the final fixture is unchanged. `rebuild_check` passes compilation, native
startup/drawing at 1610×1338 and all 485 mechanics entries. `verify.py` confirms
the final source/binary hashes still match the browser-tested build. Two earlier
runs with incorrect script expectations are retained separately and excluded from these
accepted totals; see this evidence directory's README and validation.json.

---

# Fresh original-function pass: picker resize axis corrected · 12 November 2026

The earlier identification of **260–800 as horizontal width limits was wrong**.
The original reads the pointer's second coordinate and uses `resizeRow`.
These are **vertical height limits**. The current build now fixes the outer
width at **310 points**, exposes a vertical bottom grip, and computes height
from the pointer Y delta captured at the start of the drag. Historical notes
and the machine-readable mechanics entries are corrected below.

## Opened programs and completed reads

The original main executable was freshly opened with `core_target_open`:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
`native_strings_find("setInterfaceScale")` finds data **0x10099fb20**;
`native_xrefs_list` follows its instruction reference **0x1000064f4** to
handler **0x100005cb8**. Its separately awaited `native_function_pseudocode`
read is **ev_37dd3a4dc7fb79fe89c23a5ad06984690c6c025432b6579c4db003f55e4e2cee**.
The failed/missing Double cast falls back to **1.0**; the build's existing
native scale adapter already uses that value.

The editor code is in the original App framework, SHA-256
`f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
Fresh name/settings/message searches find **Set from Variable 0x3cac430**,
**Set Variable 0x428f8a0**, **BottomVariableDialogResizeBar 0x4213280**,
**TopVariableDialogResizeBar 0x4297990** and the resize-state name
**0x3f02dd0**. These are data addresses, not function entries. Ordinary
Dart string xrefs are empty. The attempted whole-App pseudocode read failed
with `function_not_found` after the Ghidra bridge timed out; that failure is
retained in `original-trace.json`.

Retained same-hash snapshot names, boundaries and object-pool descriptions
locate the relevant App functions. `extract.py` freshly reads their exact
installed instruction bytes and records hashes, pool loads and direct calls
in `functions/manifest.json`; it does not claim a fresh full snapshot decode.
Each byte span was opened at its original ARM64 address. All **12 App reads**
and the **one main read** below returned before continuing. Independent
standalone Ghidra completed all 12 App functions. Craft's fallback pseudocode
has register/type/floating-point limitations; assembly and standalone Ghidra
confirm the formulas. The bridge failures and a nonfatal global cache-write
warning remain in the evidence.

| Function entry | Completed Craft pseudocode evidence | Observed rule or role |
| --- | --- | --- |
| **0x1c5c2d4** | `ev_4546682f87e7c3b703edb2a31e0424d66323367a54e217944722169e778c2f17` | Dialog entry, optional title defaults to **Set Variable** at PP+0x124fd8; calls **0x1c5caa0** in its non-modern branch. The property picker explicitly retains the supplied capture's **Set from Variable** title. |
| **0x1c5caa0** | `ev_3b683b1bd779dbbe32476955b010ab6633f7e1b5a2f246a697721e5e11285499` | Locate a surrounding panel edge. This horizontal placement helper does not establish the resize axis. |
| **0x1c5ce20** | `ev_9001dd8afb2f0b4b259ecf9e5e5bcd737e6433a846231aec6b26edf078652c0c` | Dialog builder closure. The initial investigation filename `width-commit` was a provisional label, not a recovered function name or established width setter. |
| **0x20e3bb8** | `ev_ddd98ddfbc63ce24b1283f33bbbb9ce9b8b4beb8da1963f495aff941c989c1d2` | Dialog content loads the **310.0 width** of Size at PP+0x164988, instruction **0x20e3c08**, and uses it in the outer container. |
| **0x20e4b4c** | `ev_9e244214996e59d8c79b759ac9d16c5b4c726acd44166ed53a27136bfac2b0e2` | Source wrapper builds the variable hierarchy and property controls. No new claim of complete source-filter parity is made. |
| **0x20e71b0** | `ev_ebdd597b82afe71b0e1e9ed022bef230136ba4433d6eeb23b619c5c8fc541534` | Decoration/viewport layout, including resize overlays and available-space calculations. The full original positioning state machine is not ported here. |
| **0x20e7f68** | `ev_f5959db1505f8bf65266a4bf87bc7260f848e0f0205361ab2425cb6e5bd3df48` | Resize bar: width **310**, height **20** for modern chrome (**28** in the other branch); cursor **resizeRow** at PP+0x10da90, instruction **0x20e82e0**. The stored Size is **310 × 480**. |
| **0x20e8450** | `ev_d4b4d4c9e7e7c15291d02d3b0b8ca826134778f6c510c827aa3d42565cd70afa` | Clear the captured pointer; snapshot the current extent and optional offset for the next gesture. Its earlier `drag-start` label describes this snapshot role, not a recovered callback name. |
| **0x20e8564** | `ev_9e1b558f75d6b04a2f2aa511c3c4901dde8f4d4b53b00faabd87bc3b518f0aa9` | Read the pointer position's second coordinate at **0x20e85ac**, then call **0x20e85d0** at **0x20e85b4**. |
| **0x20e878c** | `ev_359316e22d6f021fb375622ecdfccafe7f571ce72f8f9ade606cb57f298afd3a` | Schedule the pointer-state callback through `State.setState`. |
| **0x20e880c** | `ev_3f816e7c3e28f9aa6be56af3af5ca8bbc1ffd6881350ce3f7d3027b7a915c85a` | Capture pointer Y (second coordinate at **0x20e8864**) in the resize state's field 0x37. |
| **0x20e85d0** | `ev_775081ac5db727e310a175c25bb95a44d84d06cbb1335020b2effb0c627ae1c0` | Apply the vertical formula below; skip missing start pointer and unchanged result. |

## Formula consumed by production code

```text
direction = +1 when the optional anchor is absent, otherwise -1
height = min(max(startHeight + direction * (pointerY - startY), 260), suppliedMax ?? 800)
offset = max(0, startOffset + startY - pointerY)
skip if startY is absent, or height equals currentHeight
skip an anchored update if offset <= 0
```

The minimum load is **0x20e861c**, PP+0xee900, IEEE754
**0x4070400000000000 = 260.0**. The default maximum load is **0x20e865c**,
PP+0x81298, **0x4089000000000000 = 800.0**. The sign branch is
**0x20e8600–0x20e8614**; clamp operations are **0x20e8648 / 0x20e8670**;
unchanged/anchor guards are **0x20e8694–0x20e86ac**. Standalone Ghidra
correctly retains the negative sign that Craft's register-level fallback loses.

`src/bindings.rs` now consumes the **bottom-bar (+1) branch** using a captured
start height and pointer Y. X movement leaves width unchanged. It subtracts the
actual egui frame margins from the **310-point outer width**, instead of applying
260–800 to width. The initial height uses the stored Size's **480**; the modern
bottom grip uses **20**. `src/variable_sources.rs` sizes its scrolling region to
the actual remaining body space so sources and Confirm/Cancel remain reachable.

Final verification: **250 Rust tests pass**, one existing test remains ignored;
build has zero errors and 17 existing warnings. Three accepted Chrome runs pass
**144 browser steps, 31 native input commands and nine state assertions** at
1600×1000 and 1100×700. They verify the axis, both clamps, minimum-height source
and parameter scrolling, Confirm/Cancel, and real save/reopen/export of
240/480/800/1200. `evidence/picker-resize-deep20261112/verify.py` independently
checks original bytes, receipts, geometry, exports and build hashes. Craft's
final rebuild check passes native startup and all 479 mechanics entries; the
resulting binary still matches the browser-tested hash. Initial unsuccessful
checks are retained and excluded from accepted totals; see the evidence README.

The egui popup's placement, per-property session size, viewport cap
`min(800, max(260, viewportHeight - 114))`, and frame inset are local adapters.
The original negative-direction/top-bar offset branch is documented, but this
pass ports the bottom grip only. Opening every original picker, original user
preference persistence, full original viewport placement, full product parity
and remote services remain unverified.

---

# Screenshot-backed explorer and variable picker corrections · 12 November 2026

The supplied picture 2 drives the variable picker's 310 px exterior width,
12 px inset, 32 px source pitch, 13 px labels and focused search treatment.
Pictures 3–4 drive the five illustrated add-menu commands/icons and dotted
explorer connectors. These are screenshot observations and egui adaptations,
not newly recovered original function constants. Existing type, generator,
validation, lock and action rules remain in use. Explorer search now reveals
matching children without replacing saved folder-collapse state; this is an
explicit local correction of the existing search, not an invented original rule.

`evidence/capture-parity20261112/README.md` and its comparison report document
the exact coverage and prior failed attempts. The final 12 accepted Chrome runs
complete 957 browser steps, 204 native pointer/keyboard commands and 96 assertions,
including 17 main destinations, 33 settings sections, all 16 source families,
nine platform files, and real save/reload/export at three sizes. All accepted
runs settle without browser/native failures. 248 Rust tests pass (one existing
ignored), and the build has zero errors/17 existing warnings. Independent export
and source/binary hash checks are retained. Navigation coverage does not establish
every function or remote service; whole-product visual parity remains unproven.

---

# Fresh main-program pass: persistent locks and custom main · 12 November 2026

This pass opens the installed original main program with `core_target_open`,
searches feature names, settings and messages with `native_strings_find`, follows
references, and receives **18 separately awaited `native_function_pseudocode`
results**: one main-native handler and 17 App functions. All requests completed.
A whole-App lookup failed before bounded original spans were opened; that failure
is retained. This is a focused File Explorer/main settings investigation.

## Programs and reference provenance

- Main: `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
  `edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
  An initial guessed basename `FlutterFlow` did not exist; the installed name
  was then located and opened. The main string `setInterfaceScale`, data
  **0x10099fb20**, references instruction **0x1000064f4**, inside **0x100005cb8**.
- Editor: `Contents/Frameworks/App.framework/Versions/A/App`, SHA-256
  `f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
  Searches find `generateMainFunctionCalls` **0x4189d10**, `set:isUnlocked`
  **0x447a300**, `File settings` **0x3fb13a0**, `Final Actions` **0x3dac1d0**,
  and validation messages **0x3f1d380 / 0x3e77cb0**. These are data addresses.
- Ordinary string xrefs are empty for the Dart code. Names/boundaries and pool
  descriptions come from the retained snapshot of this exact App hash. All 17
  instruction spans were freshly extracted from the installed original and
  byte matched. This is not a new full-snapshot decode. The extraction retains
  pool loads and direct calls, including **0x2d35a0 → 0x2f9154**,
  **0x2f91b8 → 0x2f9248**, **0x192fb34 → 0x1644ec**, and
  **0x192fc5c → 0xbb8cf0**.
- The original unlock/lock handler **0x25b7ec4** loads confirmation fragments at
  **0x25b7fd0 / 0x25b801c / 0x25b83c4 / 0x25b8410** from
  **PP+0x179fb8 / 0x179fc0 / 0x179ff0 / 0x179ff8**. The string scanner omits
  two fragments; direct fresh byte searches verify them at data **0x48eb910**,
  **0x4283bc0**, **0x42a0710** and **0x45ea130**. See
  `evidence/main-file-deep20261112/original-message-bytes.json`.

## Completed reads and recovered rules

| Function entry | Rule or observed role | Completed Craft evidence |
| --- | --- | --- |
| **0x100005cb8** | Main native method handler: missing/failed scale Double cast defaults to 1.0; this is window code, not editor logic. | `ev_12e807f8bbe530adb24f063cdccbbd1bd193a7f33509a32a32ea100fab6fc329` |
| **0x25b72d8** | Selected files read FFCustomFile Boolean field 3; other custom-code types return true. | `ev_5217bae19353875dc8975121579fedf1e125189ffdfb9b4d14678cb28450f80a` |
| **0x25b7ec4** | Unlock/Lock confirmations; state update, editor refresh and save are awaited in order. Original account/feature gates are separate. | `ev_9f4c309f17cbf3f55d55bb702e7ffa4eefe32cf893c557a29002ee86f0d875dc` |
| **0x25b8608** | Set Boolean field 3 true, then capture generated file code into String field 4 (setter index 8). | `ev_c49462be13c6fe0bc1452d36ba415399cd8773194294dbb3f08fee93ed97e420` |
| **0x25b7e40** | Set Boolean field 3 false, then clear custom code. Named from its observed operations, not a recovered source-level closure name. | `ev_8069ddefc4aa64a65d735902fd60f0600131c89c2aef2ec2c69a815ad909721d` |
| **0x2d325c** | 0x2d34d8–0x2d35a4 selects nonblank custom main code when unlocked and generator/feature gates permit; blank or locked selects 0x2f9154. Imports and generated app code remain. | `ev_b27aca007348619ba9f46302244528f7b3375a3c08e88230a5954aee959f3f4e` |
| **0x2f9154** | Async main section uses startup-call generator 0x2f9248 before runApp. | `ev_8fda0cd15376c49b83fac3d8618fbf298428d8d91f49ee5ff02eccf8114da544` |
| **0x2f9248** | Initial actions follow Firebase initialization; final actions follow app-state initialization; both retain list order. Full cloud initializer parity is not ported. | `ev_88b02860de9e59073ebfa0d74f4ac6b9d80c3581484d43b20f8501206dedf60e` |
| **0x25dc188** | Modern UI displays startup action groups only while main is locked (Boolean field 3); unlocked branch omits them. | `ev_32cffb4d8097946af3c1e56083e49db9c465db78e2267fc9e74b4c6576e79cd6` |
| **0x25d7784** | Original MainActivity/Podfile notices and required Flutter hooks; these are platform-specific notices, not a generic warning for main. | `ev_51ee559252b1d81c0f89ff9a30bbbb24c69d0a5050a8f44306bff65a70b2ac6a` |
| **0x25d7184** | Locked/unlocked descriptions distinguish main actions from variable-only configuration and native file kinds. | `ev_a70cc3933f03280ff3926debd2b10b1af1e3fde7e5a3103ca1c4f529fc38006a` |
| **0x192fb00** | Name must equal ReCase.camelCase first, then pass shared name validator 0xbb8cf0. | `ev_599e7c6d8ae892914d2882cf2c74ef5e2b01f6f366ee07d4aa6116cbb0720709` |
| **0x1930738** | Nonempty body must parse inside <xml>…</xml>; error prefixes XML body cannot be empty / Invalid XML body: . | `ev_cddc623375c91f9dc4af6f6fe99e9b2dd1bf0ac0e588135a89bc6a7c45a7805f` |
| **0x1931010** | Placeholder regex is \{\{([^}]+)\}\}; allMatches, String filtering and materialization. | `ev_2a6b4699802fd64eb402c76b1c187be906f67bb08c0773321cd4079d3ab6f020` |
| **0xbb8cf0** | Default minimum 2; empty, numeric-first, forbidden characters, underscores, reserved-word and collision checks. Optional arguments alter checks. | `ev_9355c752be842423e715e4ec5cd33324ea871a878d786b02b4affa60122fd04c` |
| **0x1644ec** | Delegates through cached ReCase callback; this wrapper is not itself the split/join algorithm. | `ev_6d1aaa56d8a3573c9efe3e4bb186d14352a4ccc4eafedd698d428898d0421741` |
| **0x2b0f54** | Dispatches by code kind; native files use their own generator/custom content branch. This is not whole-file main export replacement. | `ev_f63fc3495f88ee43b3887381ed07953fae90e2e2f99e903adc0af9e8f5e60311` |
| **0x15ea8b0** | Validates initial/final action references and no-argument eligibility; contains the original server Test-mode/Supabase restriction, not applied to local Preview. | `ev_30ad6d88b82d0a34bcc9ebd4399b55a6e115cb100599bd813d2a1d1ef84c84ee` |

## Production rules now used

```text
useCustomMain = unlocked && source != null && trim(source).length > 0
startupSection = useCustomMain ? savedMainSection : generateMainFunction()
mainFile = generatedImports + startupSection + generatedAppClasses
unlock: unlocked = true; source = currentGeneratedEditableSection
lock: unlocked = false; source = null; regenerate
```

`src/file_editor.rs` now persists the lock in the file configuration, reopens
saved unlocked editors, and allows the existing main lock control to operate.
Unlock snapshots the current main section, including configured startup actions;
custom code then replaces that section without automatic action reinjection.
Blank custom code falls back to generation. The generated imports, `MyApp`,
routes and theme code continue to reflect the project. Relocking clears the
custom section and restores startup action generation. Initial/Final action
controls are omitted while main is unlocked. A Save/reload/export uses the same
selection rule as the displayed preview. Confirmation dialogs use the recovered
original texts and Cancel preserves the state. The toggle saves immediately when
the existing file validation passes; invalid drafts still require correction.

This supersedes the earlier pass's missing unlock-persistence/custom-main support.
It does not add cloud feature/account gates. The local source editor exposes the
main section while unlocked; generated imports/app classes are separate, following
the original generator's split. The section boundary is found only in the local
known generated template, never parsed out of arbitrary custom Dart. Existing
local typed constants remain an adapter; file variables and XML validation keep
the earlier, freshly rechecked rules. Platform structured additions still use the
local raw-template adapter and are applied once on export; this is not a port of
all original native hooks. Older local projects with a source override but no
lock field migrate to unlocked, preserving their saved edits. This migration is
a local compatibility rule, not an original FlutterFlow storage format.

## Engine limits and validation

Craft's Ghidra bridge fails at startup (the main request reports a four-second
headless timeout); its delivered results are approximate register-level lifter
output. Every selected function also has independently completed standalone
Ghidra pseudocode, checked against bounded original ARM64 instructions and pool
loads. `ghidra-app-result.json` records **17/17 completions**, and
`ghidra-main-result.json` records **1/1**. PIC/fallthrough and a blocked global
cache-maintenance write remain in the logs. They are not reported as exact Dart
source or full-product decompilation.

Two new behavioral tests cover custom/blank/relocked main selection, generated
class retention, lock serialization and compatibility of older platform edits.
The browser uses the existing loopback adapter to dispatch actual egui pointer
and keyboard events and rasterize production meshes. It is not a web edition
of this desktop program. Final verification of this source passes **247 Rust tests**, with **one existing
ignored test**; the build has **zero errors and 17 existing warnings**. The clean
final Chrome 157 run completes **134 steps, 50 actual egui actions and 13 explicit
state assertions**, at native viewports **1600×1000 and 1100×700**, with zero
console/page errors and zero native action failures. It verifies confirmation
Cancel, persisted unlock, custom main edits, generated-class retention, invalid
and valid variable names, blank-main fallback, relock, reload and actual exports.
The final isolated fixture is reset. Both desktop custom-main and final narrow
locked frames were visually inspected.

`verify.py` independently matches all 17 App spans to the installed original,
checks all 18 delivered Craft receipts and standalone Ghidra completions, and
inspects both exported main files for exact custom content, retained app classes,
one main entry and ordered startup calls. `validation.json` records the result.
`rebuild-check.json` passes build, native startup at **1486×1296**, and the
**476-value** mechanics sheet; the older estimated entries in that sheet are not
promoted to verified constants by this pass.

Earlier browser attempts remain in `browser-relock-narrow.json`,
`browser-narrow-recovery.json` and `browser-narrow-reveal.json`. Those navigation
attempts failed to reach an offscreen explorer row after a narrow reload, and
must not be counted as successful validation. The final self-contained run uses
the visible explorer at the larger size for selection, then verifies the reopened
editor at the narrow size. Its clean receipt is `browser-verified.json`, with
native receipts/frames in `browser-verified/`. Full original visual/product parity,
original live UI, native GPU equivalence and Android/iOS compilation remain
unverified; no such completion is claimed.

# File Explorer: completed original-function pass · 11–12 November 2026

This pass completes **23 separately awaited `native_function_pseudocode`
requests with delivered results**: the installed original main's method handler
and 22 selected application functions. An additional whole-App lookup failed
before the exact function spans were opened. No function request remains pending.
This is a focused trace of the recently built File Explorer and file settings,
not decompilation of the whole FlutterFlow product.

## Original programs, names and references

`core_target_open` opened the actual main program:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
The names/settings search finds `setInterfaceScale` at **data 0x10099fb20**
and `setUnifiedTitleBar` at **data 0x10099fb00**. The scale reference at
**instruction 0x1000064f4** belongs to **function 0x100005cb8**. Its completed
pseudocode shows the missing/failed Double cast falling back to **1.0** at
**0x1000065d0**. Evidence: `ev_73a4f7b9c2c8076e18e811c878bae7d055e1262fee665fe00b7477ca92ddc47f`,
`ev_edd0b640b62e4a97a5f23b03a5d9d828123743dbd4f3967428756475ccff86a9`,
`ev_0e67a2077026ec21f2b4c3275923d375632710b4ac462db8b212cbfa6c5ad41c`,
`ev_12e807f8bbe530adb24f063cdccbbd1bd193a7f33509a32a32ea100fab6fc329`.
This native wrapper is not presented as Dart editor logic.

The editor logic is in the same bundle's
`Contents/Frameworks/App.framework/Versions/A/App`, also opened through
`core_target_open`, SHA-256
`f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
Fresh `native_strings_find` searches locate these **data addresses**:

| Name, setting or message | String address |
| --- | --- |
| `_filterCustomActions@4110362919` | 0x40f4fa0 |
| `generateMainFunctionCalls` | 0x4189d10 |
| `Final Actions` | 0x3dac1d0 |
| `File settings` | 0x3fb13a0 |
| `Variable name must be camelCase` | 0x3f1d380 |
| `XML body cannot be empty` | 0x3e77cb0 |
| Main's no-arguments / no-BuildContext notice | 0x3fc9540 |

Search receipts: `ev_24a361e7b66f430e94405304816e4fcb227ea0b185638238ceecf3ccbb274156`
and `ev_c536335176bf3ad2e795b3d96624da8c140177837a9f649423a5c17b515bc38e`.
The ordinary string-xref query returns zero Dart references
(`ev_637a767c1b0d9fc96b700b9d5d4eff5f864f4345919a58526a81815dcfe833e4`,
`ev_d783cd232548df248bd79e479daa3d17f8feb95eeab493ac1d91d6f9b3d74c2b`).
Dart accesses strings through its object pool. The same-build retained snapshot
supplies names/boundaries/pool descriptions; every chosen instruction span is
freshly extracted and byte-matched against the installed original. This pass
does not claim a fresh full snapshot decode.

References followed in fresh ARM64 code include:

- **0x192fb34 → 0x1644ec**: file-variable validator calls ReCase.camelCase;
  **0x192fc5c → 0xbb8cf0**: it then calls the shared name validator. Craft's
  outgoing reference result independently contains both direct calls
  (`ev_a9f5f0c0f53659910fdbf79cd808dbe82d92f86afd5b017b9ab99fbd3f38da36`).
  **0x192fb60** loads the camelCase error from **PP+0x1a38b8**.
- **0x2f91b8 → 0x2f9248**: main-function generation calls startup-call
  generation (`ev_2f13167045ef87599d547d94b115b3f54748132b0f58b7858f4e48386c77976d`).
- **0x1931030** loads the placeholder regex from **PP+0x17a600**;
  **0x1931064** calls Dart `allMatches`.
- **0x1930780 / 0x19307a0 / 0x19307b4** load the empty-body error and the
  `<xml>` / `</xml>` wrapper; **0x19307c8 → 0x2d1dcc** calls the XML parser.

## Functions read and recovered rules

| Original function entry | Observed role or rule |
| --- | --- |
| **0x100005cb8** | Native method handler; failed/missing interface-scale Double defaults to **1.0**. |
| **0x192fb00** | File-variable names must equal ReCase.camelCase, then pass the shared validator. |
| **0x1644ec** | ReCase.camelCase wrapper, through the package's cache. |
| **0x1645a4** | Capitalize each split word, lowercase the first word, concatenate without separators. |
| **0xecfb0** | Split at `space . / _ \\ -` and ASCII uppercase boundaries; disable uppercase boundaries when the whole input is uppercase. Preserve other characters, including tabs. |
| **0xbb8cf0** | Default checks include nonempty, minimum **2** characters, no numeric first character, allowed identifier characters, reserved words, no double/edge underscores, and normalized collisions. Optional arguments can change rules. |
| **0x1931010** | Placeholder recognition uses **`\{\{([^}]+)\}\}`**, `allMatches`, mapping, String filtering and list materialization. Empty/incomplete delimiters do not match. |
| **0x19310c8** | Related closure constructs a custom-file variable definition with **String** type (enum **3**, PP+0x71c0) and an empty value object. The artifact label `snippet-variable-capture` is not a recovered original name or a claim that this closure extracts regex groups. |
| **0x1930738** | Empty XML body fails; otherwise parse **`<xml>` + body + `</xml>`**. Errors start `Invalid XML body: `. Multiple sibling elements are allowed. |
| **0x192f1b0** | Variable-editor builder uses the saved identifier, or `New Variable` when empty. |
| **0x192f5e4** | Variable fields use parameter/type information and a separate value editor labeled `Value`. |
| **0x25d7184** | Per-file descriptions distinguish actions, tags, properties, entitlements, rules, dependencies, hooks and variables; a Boolean variant offers variables-only descriptions. |
| **0x1939838** | Empty action query returns the prepared list; nonempty query calls `fastSearch`, with threshold **2.0**, PP+0x23bb0. The complete picker search is not ported in this pass. |
| **0x19398e8** | Picker layout closure installs left padding **12**. It is not an eligibility predicate. |
| **0x23400b4** | Picker initialization obtains all custom actions, filters/maps them and prepares its search data. Dependencies are included by the called project helper; complete library resolution is not ported. |
| **0x25dd738** | Add action awaits the picker, makes an action record and updates main settings. |
| **0x25dee78** | Remove action updates the draft/editor and generated code. |
| **0x25dc188** | Main settings separate Initial Actions and Final Actions; unlocked main takes a different UI branch. |
| **0x25b72d8** | Custom-file selection reads the saved unlocked Boolean; other source types return unlocked. |
| **0x2f9154** | Generates async main, its startup calls, then runApp. |
| **0x2f9248** | Initial actions follow Firebase initialization and precede Supabase/localization/app state. Final actions follow app state and precede app-event service/debug-debouncer setup. Both groups retain their list order. |
| **0x2d325c** | Main-file generator can select nonempty unlocked custom main code instead of generated main. That full override remains outside this change. |
| **0x15ea8b0** | Main validation includes a server Test-mode restriction for Supabase plus startup actions. This is not transplanted onto the rebuild's local Preview. |

## Production changes and formulas

`src/file_editor.rs` now applies:

```text
fileVariableValid = name == ReCase(name).camelCase
                    && sharedDefaultNameChecks(name)
                    && localUniquenessAndGeneratedNameChecks(name)
placeholderNames = RegExp(r'\{\{([^}]+)\}\}').allMatches(source).groups(1)
xmlFragmentValid = body.length > 0 && parses('<xml>' + body + '</xml>')
```

The variable rule replaces the guessed any-identifier rule: `launch_label` and
`LaunchLabel` now show the original camelCase error; `a` fails the original
two-character minimum; `launchLabel` is valid. The shared Rust validator retains
its existing ASCII/export restrictions and reserved-word collection. Complete
original project/library collision discovery is not claimed. Saved projects
are not silently renamed; invalid saved names must be corrected before Save/export.

Placeholder scanning now follows the recovered regex instead of rejecting every
literal `{{`. XML snippets can be added through the existing entry-kind selector.
Their bodies use the recovered empty/parse checks, support sibling elements,
and are emitted without escaping the XML structure. Existing variable values
remain escaped in XML. The parser wrapper declares Android's namespace because
roxmltree requires it; that declaration is an adapter. Whole-manifest/plist root,
duplicate-key and Flutter-declaration checks remain local export safeguards.
XML snippets are currently inserted at the existing root hook; the entire
original arbitrary-hook system is not reproduced. Managed export blocks remain
idempotent, and a snippet's display name cannot erase a same-named plist key.

The main no-argument notice and per-file explanations now use the original texts.
The existing action-argument guard and initial/final ordering remain active.
The rebuild combines several service initializers, so the original's complete
Firebase/environment/service initialization order remains an integration gap.
Unlock persistence, full custom main overrides, dependency pickers and server
Test mode remain distinct original capabilities, not claimed as newly rebuilt.

## Evidence and engine limits

Artifacts are under `evidence/file-explorer-deep20261111/`. `craft-trace.json`
contains the original openings, searches, main read and whole-App failure;
`craft-functions-complete.json` contains all **22 delivered** application reads.
`functions/manifest.json` records original/snapshot hashes, actual ARM64 bytes,
file offsets, pool loads, named boundaries and direct reference edges.

Craft's Ghidra bridge fails to start within its configured startup window.
The delivered Craft pseudocode is therefore the approximate register-level
built-in lifter, with its calling-convention/control-flow limitations retained.
Standalone Ghidra independently completes **22 App reads plus the main handler**,
with C files, logs and completion receipts. Generic Dart ABI handling produces
PIC/fallthrough warnings and can include spurious adjacent code; exact values
and branches above are checked against the bounded original ARM64 instructions
and pool loads. A blocked global cache-maintenance write remains in the logs;
it does not prevent the recorded decompilation completions. No original app
execution, whole-product parity or Android/iOS compilation is claimed.

Independent compatibility checks execute Dart ReCase 4.1.0 and Dart RegExp for
**27 names and 14 placeholder inputs**, stored in `reference-vectors.json`.
They exercise the recovered package operations, not FlutterFlow itself. The
first Rust run caught a tab-handling error in the port; it was corrected before
the final validation. Final build/browser/check results are recorded below.

Final validation: **243 Rust tests pass; one existing test remains ignored**.
The final native build has **zero errors and 17 existing warnings**. Two clean
Chrome runs complete **270 browser steps, 90 actual egui actions and 28 explicit
state checks**, at native viewports **1600×1000** and **1100×700**, without console
or page errors. The isolated fixtures are reset. `verify.py` checks every
completed function receipt, all 22 original spans, DOM/native agreement and the
actual exported plist values, including XML escaping and literal `{{}}` / `{{`.
Both browser frames were visually inspected. `rebuild_check` passes compilation,
native startup at **1667×968**, and the **471-value** mechanics sheet. Its broader
visual-parity/theme/device/notarization questions remain open; no exhaustive
original parity or native Android/iOS toolchain build is claimed.


# Completed Deep function trace: named-item search · 11 November 2026

This pass opens the original main program, searches names/settings/messages,
follows references, and completes **24 individually awaited Craft pseudocode
reads** plus **24 independent Ghidra decompilations**. It changes the actual
Components palette search for reusable components and custom widgets. It is
a bounded function investigation, not decompilation of the entire product.

## Original programs and the reference chain

`core_target_open` opened the installed original main executable in Deep mode:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
`native_strings_find` found `flutterflow/window_state` at data **0x10099f980**,
`setInterfaceScale` at **0x10099fb20**, `setUnifiedTitleBar` at
**0x10099fb00**, and `AppleActionOnDoubleClick` at **0x10099fae0**
(`ev_65ed441802a47e89efff7ab955875c987ab0799e43a0c07fc61761e18afeef8f`).
`native_xrefs_list` follows the scale string to instruction **0x1000064f4**;
`native_function_find` identifies method handler **0x100005cb8**
(`ev_edd0b640b62e4a97a5f23b03a5d9d828123743dbd4f3967428756475ccff86a9`,
`ev_0e67a2077026ec21f2b4c3275923d375632710b4ac462db8b212cbfa6c5ad41c`).
Its awaited pseudocode is
`ev_12e807f8bbe530adb24f063cdccbbd1bd193a7f33509a32a32ea100fab6fc329`.
The complete independent Ghidra output is `main-handler.c`: a missing/failed
Double cast falls back to **1.0**, bits **0x3ff0000000000000**, at
**0x1000065d0**. This corroborates the existing native-window default.

The editor logic is in the same bundle's
`Contents/Frameworks/App.framework/Versions/A/App`, also opened through
`core_target_open`, SHA-256
`f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
`native_strings_find` locates `widgetMatches` at data **0x3ebad50**,
`_widgetsTextSearch@313063403` at **0x4148970**,
`_searchNamedItems@313063403` at **0x4446f50**, the view preference loader/saver
at **0x3db00c0 / 0x3fc81e0**, and `Search for widgets...` at **0x3c88ab0**
(`ev_7a24307e298f3514448f4f5aa19a51e1ed3c1479ad95661302a68659057636ac`).
The direct string-reference query is empty
(`ev_37b0a354e652a9a2c05269d25c576ae24ff5926435b7b487f624c206cdc1bb13`):
Dart uses its object pool. These data addresses are not function addresses.

The retained, same-build Dart name/boundary table identifies the relevant
function entries. `extract.py` checks the installed App hash, freshly reads
every selected byte span and direct ARM64 call, and records their hashes,
file offsets, pool loads and symbol provenance in `functions/manifest.json`.
For example, original instruction **0x1f58c20** in **0x1f58ab4** directly
calls the search engine **0x14ab538**; Craft independently returns that edge
in `native_function_references_list`
(`ev_b942ac594ccecd3d894d81abd815c228880134ca68bc701738b990d70998b094`).
Instruction **0x1f58e24** calls term construction **0x1498680**.

Whole-App lookup initially returned `function_not_found`. The 23 selected App
spans were therefore opened as exact, byte-matched ARM64 raw targets at their
original addresses; each was requested and awaited separately with
`native_function_pseudocode`. Craft's bridge did not start, so its delivered
results are approximate register-level pseudocode. Independent Ghidra runs
on the intact matching ARM64 original successfully completed all 23 plus the
main handler. C files, logs and completion records are preserved. Ghidra's
PIC/fallthrough warnings in short closures are retained; their bounded ARM64
instructions and the public source establish the operations, not a literal
interpretation of its inferred ABI. No original application was executed for
this analysis. Craft receipts: `craft-main.json`, `craft-search.json`,
`craft-engine.json`.

## Values and formulas now used by the build

| Original function entry | Verified rule | Production use |
|---|---|---|
| **0x1f58ab4** `_searchNamedItems` | Empty query returns input order. Otherwise call TextSearch with **alwaysMatchPrefix=true**, **matchThreshold=2.0**; accept only **score < 2.0**, sort ascending. | `palette_search::named_items`, called by the actual component/custom-widget palette. |
| **0x1f58c7c** named-item term closure | Exactly five terms: **name**, **sentenceCase(name)**, **lower(name)**, **name.replaceAll(" ", "")**, **lower(name.replaceAll(" ", ""))**. | `terms`; spaces in saved names and camel-case names both remain searchable. |
| **0xece64** ReCase constructor | Uppercase pattern **[A-Z]**; separator set **space . / _ \\ -**. | `sentence_case`. |
| **0xecfb0** word grouping | Trim individual characters; flush before a separator, the end, or the next ASCII capital when the entire input is not uppercase. | `sentence_case`, including the original separate-capital treatment of `HTTPServer`. |
| **0x15b6404** sentence case | Lowercase the words, uppercase the first word's first character, join with **one space**. | Second name variant. |
| **0x1498680**, **0x1498754** term factory/mapper | Wrap every String term with penalty **0.0**. | All five named-item terms have zero penalty. |
| **0x14ab538** `TextSearch.search` | Library defaults are **1.5 / false**; the palette overrides them to **2.0 / true**. Compute minimum term score for each item. | The palette uses the observed caller overrides. |
| **0x14ab93c** score closure | Reduce term scores with **min**. | `named_score`. |
| **0x14ab8d8** filter closure | Compare the score strictly below the configured threshold. | `named_items`; a score of exactly 2 is excluded. |
| **0x14ab868** result closure | Carry the original object and its numeric score into the result. | Rust pairs preserve item identity. |
| **0x14ab79c** comparison closure | Compare numeric scores in ascending order. | Result order within components or custom widgets. |
| **0x1497740** `_scoreTerm` | Before case folding: a one-UTF16-unit term scores **0** if the query starts with it, otherwise **4**. With prefix matching enabled, a term starting with the query scores **0**. Then case-fold; exact equality scores **0**. | `score_term`; the order of these checks is preserved. |
| **0x1497740**, **0x1497ce4** | Base score **(1 − JaroWinkler(lower(query), lower(term))) × query.length**. Length/index use Dart UTF-16 units. A term without spaces returns this score. | `score_term`, `len`, `jaro_winkler`. |
| **0x1497740** sentence branches | If the space-containing term starts with the query: **max(0.05, 0.5 − query.length/term.length)**. If it contains it: **max(0.05, 0.7 − query.length/term.length)**. | Same branches and constants. |
| **0x14982b0**, **0x1497740** word branches | For words longer than one UTF-16 unit, take **min(sqrt(wordCount+1) × (0.1 + scoreTerm(query, word, prefix=false)))**. No qualifying words returns 0. Otherwise return the minimum of this, the base score, and the recursive score with ASCII spaces removed. | Same recursive score for named items. |
| **0x1497d1c** Jaro-Winkler | Empty input similarity **0**, identical nonempty strings **1**. Matching window **ceil(first.length/2) − 1**, using the first string rather than the longer one. **J=(m/a.length + m/b.length + (m−transpositions/2)/m)/3**; similarity **J + prefixLength×0.1×(1−J)**, common prefix capped at **4**. | Same UTF-16 matcher and formula; no-match similarity 0. |

The boxed **2.0** at **PP+0x23bb0** is freshly decoded from the installed
snapshot, not inferred from the library's 1.5 default. `pool-0x23bb0.txt`
records **0x4000000000000000**, original-file offset **0x81c63e3**, and its ten
serialized bytes. `pool-0x16b4b8.txt` resolves the caller's named-argument
descriptor; ARM64 at **0x1f58c0c / 0x1f58c10 / 0x1f58c14** loads the Double
and passes it with true.
Other unboxed constants are **0.05 = 0x3fa999999999999a** at PP+0x4660,
**0.1 = 0x3fb999999999999a** at PP+0x4978 and
**0.7 = 0x3fe6666666666666** at PP+0xc1450.

The score formulas are independently cross-checked against FlutterFlow's
[complete text_search source checkout](https://github.com/FlutterFlow/text_search/tree/681f2abb5d80f69d689ee7e34cafbbbd2b02324c).
`reference_vectors.dart` executes that unmodified engine with separately
specified name terms. All **171** resulting Rust/Dart score comparisons pass
within **1e-12**, including spelling errors, prefix behavior, one-character
terms, acronyms and supplementary Unicode. This executes the public Dart
reference source; it does not execute the original AOT application.

## Additional functions read, and explicit limits

Seven more selected palette functions were read and completed with Ghidra:
**0x1f5af98** (widget search index), **0x1f5b0c8** (index term filtering/mapping),
**0x1f5b198** (widget search terms), **0x1f5b384** (equality of two indirect getter results),
**0x1f5b420** (stored callback), **0x1f59b54** (`widgetMatches`),
**0x1f5a030** (widget-score comparator). Their files retain their full bodies.
The last comparator combines **0.7 × normalized text score + 0.3 × normalized
rank**, ascending; nonpositive score range yields 0, rank range below 1 yields 0.
An absent/zero rank uses the maximum-rank numerator; a present rank subtracts
the minimum. These ordinary-widget ranking rules and the complete original
alias/popularity data are **not implemented by this pass**. The existing
ordinary-widget palette search is unchanged. The component/custom-widget
path does not use that comparator, so it is not given invented popularity data.

The egui UI still trims outer search whitespace as a local adapter choice.
Equal scores keep source order locally; Dart List.sort does not promise stable
ties. Existing component/custom-widget grouping and category filters remain.
Full Unicode casing equivalence, original GPU/UI parity, unsupported widget
classes and complete-product decompilation are not established.

The complete dae 0.1.17 checkout supplies a fresh focused pool query. The saved
`dae-description.patch` adds numeric/collection descriptions and exact pool-slot
selection. Its Dart 3.13 Double cluster is read as the SDK profile specifies:
one signed varint per Double. The initial debug build hit the tool's existing
overflow assertion; the completed build uses its release-style unchecked
integer behavior. Both complete source repositories were fetched without a
shallow clone. An initial Flutter wrapper/telemetry write was refused by the
sandbox; reference vectors were successfully produced with the installed Dart
VM and `--disable-dart-dev`, which avoids that wrapper and telemetry path.

## Validation

The completed Chrome run is `browser-final.json`
(`ev_806a3a541418130470890b0ffc4d3754740aabd8a28fc95fca7370d9ff4c73d1`):
**107 scripted steps**, **45 completed native actions**, **19 assertions** of
actually visible names and their order, at **1600×1000** and **1100×700**;
no console/page errors. Expected scores are supplied by the independent Dart
reference JSON. The actual palette tabs, text field and category filters are
driven through pointer/key events. Inserting `ProfileHeader` changes the test
project; the real toolbar Undo restores it. All search/filter checks leave
project contents unchanged. Final DOM/native state equality is independently
checked; browser and native images are visually reviewed.

The loopback browser adapter displays CPU-rendered production egui meshes.
It is a verification harness, not a web port of the product or a live-original
comparison. Fixture data is isolated from user projects.

The final build succeeds with **0 errors / 17 existing warnings**; **232 tests
pass**, with **1 existing ignored test**. Craft `rebuild_check` passes compilation,
native startup/drawing at **1468×1050**, and the **463-value mechanics inventory**.
Its startup screenshot is retained as `native-startup.png`.
Full test/build/rebuild results and original-byte verification are recorded in
`validation.json`, `tests-final.log`, `build-final.log` and `rebuild-check.json`.


# Original widget icon mapping · 11 November 2026

All widget icon surfaces now share the exhaustive glyph/font mapping in
`src/widget_icons.rs`, replacing the partial palette map and the separate
Unicode/emoji maps. Source: installed 7.2.41 App SHA-256
`f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
`evidence/widget-icons20261111/reference.json` records each freshly read ARM64
getter, its constant pool slot and IconData. The matching retained object-pool
decode is reused. ListTile and legacy DataTable use the original base getter;
custom/component icons follow the original widget-tree special cases.

83 serialized kinds and four page controls have explicit font families. The
three previously absent original fonts (TextFieldIcon, FontAwesomeBrands and
Lucide) are bundled intact; all seven font files match their qualified original
FontManifest entries byte-for-byte. This prevents collisions between private-use
code points from NewFFIcons, FFIcons, MaterialIcons and the dedicated fonts.
The widget catalogue and widget behavior are unchanged by this icon correction.
Browser validation drives real egui controls via the loopback audit adapter;
it does not establish live original/GPU parity. Reproduction and outcomes:
`evidence/widget-icons20261111/README.md`.

# Fresh Deep palette function trace · 11 November 2026

This pass reads the installed original's functions again and changes the build
to retain the palette's **grid/list preference per project**. It covers the
palette constructor lists and view preference, plus the native window-state
method handler. It does not establish complete application parity.

Opened `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio` with
`core_target_open` in Deep mode. SHA-256:
`edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
`native_strings_find` found names/settings/messages including
`flutterflow/window_state` at data **0x10099f980**,
`flutter.__theme_mode__` at **0x10099f8b0** and
`AppleActionOnDoubleClick` at **0x10099fae0**.
`native_xrefs_list` followed the window-state string to startup
**0x100004d54** and engine registration **0x1000078a4**
(`ev_9aa9cf5beddf4a79c7835152a904d708065f88c3b806fe06908a7042ddd91891`).
The containing method handler **0x100005cb8** was read through
`native_function_pseudocode` (`ev_f04aea25bef0c200e5ff3498851929b996f565032dfe308892fd90aefa816660`).
It defaults a missing or failed Swift Double cast for `setInterfaceScale` to
**1.0**, bits **0x3ff0000000000000**, at **0x1000065d0**. This corroborates
`native_window::DEFAULT_INTERFACE_SCALE`; its use in `main.rs` now cites the
current binary's address. The native handler was also independently completed
with Ghidra; its entire C output is `evidence/palette-view-deep20261111/main-handler.c`.

The palette logic is Dart AOT in the same bundle's
`Contents/Frameworks/App.framework/Versions/A/App`, separately opened with
`core_target_open`, SHA-256
`f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
Its ARM64 slice SHA-256 is
`1ca2c727b13338b1439eddc446d878846147910e62e80abfbdeddfc8fa801e20`.
Fresh `native_strings_find` searches found `loadBuilderV2PaletteView`
at data **0x3db00c0**, `saveBuilderV2PaletteView` at **0x3fc81e0**,
`Search for widgets...` at **0x3c88ab0**, `list` at **0x3fa4ca0** and
`grid` at **0x40f1950**. The direct data xrefs are empty: these Dart strings
are loaded through the object pool. The key text was not returned by that
scanner; it is decoded at **PP+0x11d780** in the matching saved pool snapshot.
No string address is presented as a function address.

`functions/manifest.json` records each original byte span, SHA-256, file offset,
resolved pool load and direct call. `extract.py` checks the original binary's
hash before copying anything, and verifies all function bytes against that
same binary. Function names and pool decoding come from the retained matching
7.2.41 snapshot, rather than a newly run Dart snapshot decoder.
For example, `native_function_references_list` follows instruction
**0x1f5c09c** in **0x1f5c054** to **0x1f5c0b8**
(`ev_730a2217a86a4a9c57223ce7e848c950c064aa9a45845fbeae390996f8ce4554`).
The save callback calls **0x1f5bf7c** at **0x1f5bf34**; both save and load
call the key builder **0x1f5bfe4** at **0x1f5bfb4 / 0x1f5c0ec**.

| Function entry | Recovered value, formula or rule | Build use |
|---|---|---|
| **0x1f5bfe4**, `_paletteViewKey` | **key = "__builder_v2_palette_view__" + "_" + (projectId ?? "")**. The no-ID key ends in three underscores. | `palette_view::preference_key`; local saved-file paths supply the ID in this offline adapter. |
| **0x1f5c0b8**, `loadBuilderV2PaletteView` | Read String through `SharedPreferences.getString` **0x2827e0**. Return list only for exact equality to **"list"**; missing, unknown, differently cased or padded strings return **grid**. Enum list ordinal **1**, grid ordinal **0** are resolved at **PP+0x11d760 / +0x11d778**. | `Preferences::restore`, including project switches and application startup. |
| **0x1f5bf7c**, `saveBuilderV2PaletteView` | If preferences exist, call `SharedPreferences.setString` **0x27d2f8** with the project key and selected enum's **"grid" / "list"** name. | Actual palette buttons call `FlowApp::select_palette_view`; preferences flush through eframe storage outside the project document. |
| **0x1f5c054**, `_paletteView` | Obtain the current project's `projectId` through **0x2ab050**, then call the loader. | `open_project` resets to the selected project's cached view; desktop update loads an uncached preference before drawing. |
| **0x1f5be78**, view-selection callback | Obtain project ID, save the selected view, then update state. Also emits `builder-v2-palette-view` analytics with a `view` field. | Save/update behavior is implemented. The local app does not send the original's analytics. |
| **0x1e12900**, `kLayoutElementClasses` | Ordered list of **21** class allocations; tagged length **0x2a / 2**. | Existing supported layout catalogue and order corroborated by fresh bytes. |
| **0x1e11d6c**, `kBaseElementClasses` | Ordered list of **43** class allocations, final tagged length **0x56 / 2**; the initial 21-entry backing array is expanded. | Existing supported base catalogue and order corroborated. |
| **0x1e119f0**, `kFormElementClasses` | Ordered list of **17** class allocations; tagged length **0x22 / 2**. | Existing form catalogue and order corroborated. |
| **0x1f5d4c4**, `kPageElementClasses` | Exactly **4** class allocations: AppBar, FloatingActionButton, Drawer, EndDrawer; tagged length **8 / 2**. | Four page controls remain separately counted. |
| **0x1f5d5e0**, `kMostFrequentlyUsedElementClasses` | **6** initial shortcuts: Text, Column, Row, Container, Image, Button; tagged length **0xc / 2**. | Existing shortcut order corroborated; shortcuts do not increase the widget count. |

The ordinary lists contain **21 + 43 + 17 − 2 = 79 distinct classes**.
Form and PaginatedDataTable occur twice. The build supports **79 − 3 = 76**;
Flex, ShaderWrapper and ShaderFill remain unavailable. This pass verifies all
**91 constructor-call sites** in the five lists against their actual ARM64
branch instructions and the prior catalogue fixture; it adds no guessed widget.

Every one of the ten bounded App functions above was separately opened from
byte-matched original code and read with `native_function_pseudocode`, waiting
for each result before requesting the next. Together with the main handler,
there are **11 completed Craft reads**. Complete records are in `craft-trace.json`.
Craft's Ghidra bridge failed (the main request timed out after four seconds;
bounded raw targets stopped before the bridge started). Those Craft results
are explicitly **approximate built-in pseudocode**, not successful bridge
decompilations. A separate Ghidra 12.2 run successfully completed all **11**
functions, with C files, logs and completion records preserved alongside them.
Its register-level Dart C still needs the named ARM64/pool evidence; in
`get-view.c` Ghidra reports a PIC/call-to-branch interpretation and includes the
loader body, so the original direct-call instruction is the authoritative edge.
The cache-maintenance permission warning is retained in both logs; all
decompilations completed and both processes exited zero.

The rebuild's storage is eframe rather than Flutter SharedPreferences. A saved
file's canonical path stands in for the original cloud project ID; moving that
file to another path gives it a new preference identity. Unsaved files use the
original no-ID key. The first save carries the current choice to the new file
identity. Preference changes do not alter project content or undo history.
Search ranking, usage-derived shortcut ordering, unsupported widgets and
complete original UI/GPU parity remain outside this completed trace.

Validation for this pass: **227 Rust tests pass**, with one existing ignored
test; `cargo build` succeeds with 17 existing warnings. The final Chrome 157
run completes **105 scripted steps / 31 native actions / 32 captured egui
states**, with **four fresh-editor preference reloads**, at **1600×1000** and
**1100×700**. All native action results are checked, the final DOM state matches
the final native trace, both projects retain independent choices, and project
content stays unchanged in every state. Search and the final **76 + 4** totals
are also checked. Browser screenshot and native frames were visually reviewed.
See `browser-verified.json`, `browser-verified/action-results.json` and
`validation.json`; the adapter and rendering limits above still apply.

The initial expanded browser run hit a GridView tile because the verification
adapter located the Grid button by its reused icon glyph. That failed run
(`browser-final.json`) is retained. Actual toggle response rectangles now supply
the pointer coordinates. A second run ended before the final queued search
actions completed (`browser-incomplete.json`); the final run waits for completion,
and the independent checker requires all 31 expected native results and matching
final native/DOM states. Neither earlier run is counted as a successful final
verification, and the mutated test fixture from the first run was discarded.

Final `rebuild_check` also passes: compilation, native startup/drawing at
**1489×1050**, and all **455 mechanics**. Its startup screenshot was inspected.
This validates the current rebuild and the traced rules, not complete original
feature/visual parity. Full result: `evidence/palette-view-deep20261111/rebuild-check.json`.

## Widget catalogue correction · 2026-11-11

The earlier **81 widgets** claim was incorrect: finding a widget name or module in
an original binary does not establish that it belongs to its palette. The saved
7.2.41 constructor lists `kLayoutElementClasses` (0x1e12900),
`kBaseElementClasses` (0x1e11d6c), `kFormElementClasses` (0x1e119f0),
`kPageElementClasses` (0x1f5d4c4) and `kMostFrequentlyUsedElementClasses`
(0x1f5d5e0) provide the actual membership and order. Their source hash and all
allocation call addresses are saved in
`evidence/widget-catalog-alignment/catalog-reference.json`.

There are **79 distinct ordinary classes in those original lists**, with two
classes repeated between sections (Form and PaginatedDataTable). This rebuild
implements **76 of them**. Flex, ShaderWrapper and ShaderFill are not implemented
and are not counted or offered. No replacement widget is added to reach a number.
The four page elements (AppBar, FloatingActionButton, Drawer, End Drawer) are
counted separately; the frequent section contains shortcuts, not extra kinds.

Removed from the add-widget palette: **HtmlView, DataTable, Placeholder,
ChatPage and ChatPreview**. Their serialized kinds, rendering and export remain
readable for previously saved projects. Original section order is restored:
Timer, Tooltip and LanguageSelector belong to Base Elements; Form Validation
and PaginatedDataTable retain the original cross-section placement. The invented
Utility section is removed. Nav Bar Item remains configurable in its existing
page properties/settings, and is not represented as a fifth page element.

The visible total is computed from distinct available kinds rather than a
constant. Search trims whitespace, uses the same available catalogue, counts
page elements separately, and shows an empty state when nothing matches. Tests
compare exact ordered sections against the saved original constructor fixture,
check unique/search counts and draw the real egui palette in grid and list modes.
The original constructor comparison was run red before the catalogue correction.
Browser verification uses the production egui pointer/keyboard adapter with CPU
framebuffers; this is not a live original FlutterFlow session or full parity.

# Minimum-window Deep function trace · 11 November 2026

This pass replaces the reconstruction's estimated **1100 × 700** minimum
window constraint with the installed original's **1000 × 666.6666666666666**.
The native rule applies to the **NSWindow frame in points**, without an
interface-scale multiplier. Evidence is in `evidence/window-minimum-deep20261111/`.
This is a completed window-size trace, not complete product decompilation or parity.

The original main program was opened with `core_target_open` in Deep mode:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
`native_strings_find` searched names, settings and messages. The sound,
appearance and window-state channels are at `0x10099f8d0`, `0x10099f960`
and `0x10099f980`; AppleActionOnDoubleClick is at `0x10099fae0`.
These were discovery results, not new behavioral evidence. The color sampler
channel at `0x10099f8f0` points to startup instruction `0x100004b30`.
The sampler handler **0x10000aef0** and callback **0x10000b0b8** were read
with `native_function_pseudocode`, individually awaiting each result
(`ev_10bc173dc927ce4be48b0d2f9c2b5346e3185053910a43254ff2d5bc5adc89c7`,
`ev_7987a85ae1f81ec98aa03ac393bee1472dac66092b8250af9894086193e55df0`).
They corroborate the already implemented clamp/round/ARGB behavior; this
pass does not claim a new color-sampling change. Main discovery evidence:
`ev_9d56d02ad1a62e7c583924bee21c30eac87934a2a2b16c447185ffa4a86ba13a`,
`ev_6cd72d9b14f56f65ee43915b7568949f9e720e7df5bcd60b4c1a419a5070cc97`.

The size rule is Dart AOT in the same installed bundle's
`Contents/Frameworks/App.framework/Versions/A/App`, separately opened with
`core_target_open`; universal SHA-256
`f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`,
ARM64 SHA-256 `1ca2c727b13338b1439eddc446d878846147910e62e80abfbdeddfc8fa801e20`.
`native_strings_find` finds `setWindowMinimumSize` at **data 0x4155cc0**
(`ev_c92328c5b613fc77a1c01cb6150ab458a915a47f8f209a29554abc789195812f`).
Direct native xrefs are empty because Dart loads the method from its object
pool; absence of those xrefs does not mean the function is absent.
Version-matched AOT function metadata and actual ARM64 direct-call instructions
resolve the chain below. `functions/manifest.json` preserves byte-span hashes,
file offsets, resolved pool loads and the complete direct references to the two
wrappers. `extract.py` verifies the original hashes before extracting anything.

| Function entry | Recovered behavior / completed Craft pseudocode evidence |
|---|---|
| **0x2d87e20**, `_initMacDesktop` | Calls the minimum-size wrapper at instruction **0x2d87eb8**, after awaited desktop setup. `ev_f094fc537696b92c9997a0ad14d3bde261c5aae7b6e2a4fba1313407ed657a58` |
| **0x2d87ecc**, `setWindowMinSize` | Gets the window-size channel and calls **0x2d87f2c** at **0x2d87f18**. `ev_e8f0deecacca1ddb5cfb763ae0f8e5a426c35d6e71affe2800166618b341e9d6` |
| **0x2d87f2c**, `WindowSizeChannel.setWindowMinSize` | Loads the constant Size at **PP+0x34d10** at **0x2d87f58**, reads its two Double fields at **0x2d87f5c / 0x2d87f60**, serializes `[width, height]`, invokes the method from **PP+0x34d20** on channel **PP+0x34d18**. `ev_bb5486c058d7164d620bd2c7ccb4cf18d1a53f92b6caf2ba76c3fdf649074f5d` |
| **0x1758**, `-[FLEWindowSizePlugin handleMethodCall:result:]` | Compares the method using the CFString at **0x82b0** (xref instruction **0x1aa4**); takes array indices 0 and 1 as Doubles; invokes **NSWindow.setMinSize:** at **0x1b38**, passing those two values unchanged. `ev_f8973818792311bccc30bdd53353c8517370502d4b22ee48c7657b2c2f51cac8` |

The plugin is the separately opened original
`Contents/Frameworks/window_size.framework/Versions/A/window_size`, SHA-256
`e5ccc7c9fd951ceeb68ba163f6b305f710e38248cb517a0963c929ba44530336`.
Its `native_strings_find` result puts the method text at **0x506a** and the
`setMinSize:` selector at **0x5bcf**
(`ev_07d0cbd120f21bb7c5e20b417560bbdccd48a07e080eafa50becde266e889d71`).
The CFString's chained pointer `0x2000000000506a` resolves to the method text;
the code xref to its object was explicitly followed with `native_xrefs_list`
(`ev_778c10d0e07ab1038ba826a261e2b4843e5c94b9b19e6f65ecc182bc8933b9db`).
`plugin.asm` preserves the named selector call and argument order.

All four relevant `native_function_pseudocode` requests completed and were
read one at a time. The first direct App request was refused as function_not_found;
its three bounded original byte spans were therefore opened as raw ARM64 at
their real virtual addresses before the individual reads. Craft's Ghidra bridge
failed to start or hit its four-second startup limit and returned its approximate
register lifter. That output is not called successful Ghidra. Separately,
standalone Ghidra completed all three functions against the intact matching App
slice and the plugin handler against its matching intact slice (four completions,
exit 0). The C outputs, logs and completion reports are saved. Each run logged
one denied cache-maintenance write; no function failed. Register-level C does
not reconstruct every Dart type: the assembly, named native selector and fresh
pool query corroborate the rule used here.

`pool-fresh.txt` is a fresh DAE query against this exact installed App, not an
assumption from the old exports. PP+0x34d10 is `Size@a14fa` with Double values:

```text
minimumFrameWidth  = 1000.0             // bits 0x408f400000000000
minimumFrameHeight = 666.6666666666666  // bits 0x4084d55555555555
nativeWindow.setMinSize([minimumFrameWidth, minimumFrameHeight])
```

`src/native_window.rs::MIN_WINDOW_SIZE` now supplies these exact f64 values
to the live macOS `NSWindow.setMinSize` path. The former estimated inner-size
constraint was removed on macOS: an inner-height limit would add native title
bar height when unified chrome is disabled. The constraint is maintained across
chrome changes and does not multiply by egui zoom. On other platforms, the same
numbers are an explicit inner-size adapter; this macOS function does not establish
the original's Windows/Linux policy. The recovered 1440 × 900 startup size remains.

Validation: Cargo build succeeds with the 18 existing warnings; the six native
window tests pass. A separate native host compiles the production window module
and reads the actual NSWindow constraint in four states: unified at zoom 1.0,
ordinary chrome at 1.0, ordinary chrome at 1.5, and unified at 1.5 after replacing
a stale external constraint. All four retain the exact frame minimum
(`native-check-craft.json`). Ordinary chrome gives content height 634.6666666666666
on this host while the frame minimum remains 666.6666666666666; that measured
32-point difference is not hardcoded. The direct sandbox host could not initialize
the desktop and timed out; the Craft-launched host did complete its assertions.
Its picture tool still reported no capturable window, so no native-host screenshot
is claimed. This checks actual native properties, not a simulated user edge drag.

The final Chrome 157 run completes 50 scripted steps (25 actions including
navigation and 25 settling waits) with no console/page errors. It drives real
egui pointer/keyboard events through the existing loopback adapter at 1000 × 667
and 1600 × 1000. The fractional minimum is rounded up only for that integer CPU
framebuffer. Search, empty results, page selection, modal return, command search,
code-view return and the 4-column minimum-size grid with frames on/off are
verified, along with 6/7 columns at 1600. All recorded states preserve project
data and keep preview actions stopped. The earlier incomplete browser queue and
the script that attempted to click behind the code modal are retained as failed
verification attempts; the final script closes that modal with Escape.
Evidence: `ev_b8cbe45a6b4b552e943a91f9f676fdf5e848276868b331991f252efa8dd3c537`.
This adapter renders production meshes on the CPU; it is not a native GPU or
original live-UI parity test. Existing broader parity gaps remain open.

The first Craft rebuild check passed compilation and native startup but its
number matcher rejected the height even with the exact decimal present in
the production constant. That failed report is retained as `rebuild-check.json`.
The final production constant and mechanical inventory express the original
height as its exact IEEE 754 Double bits **0x4084d55555555555**; this is the
same f64 value, not a rounded replacement. The inventory records those bits
as a string because its numeric matcher missed the decimal. Consequently the
height's numeric correctness is established by the pool, byte/bit verification
and actual NSWindow observations above, not by that textual checker.
The final `rebuild_check` passes compilation, native startup (1753 × 1347)
and the 451-entry mechanical inventory; `rebuild-verified.json` retains the
report. The final native startup and Chrome captures were visually reviewed.

# Completed Deep browser-function trace · 11 November 2026

This pass supersedes the previous page-overview grid estimates below. It does
not supersede the recorded failures or establish complete product parity.
All files are under `evidence/page-overview-deep20261111/`.

The original main program was opened with `core_target_open` in Deep mode:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, universal
SHA-256 `edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
`native_strings_find` found `setInterfaceScale` at data `0x10099fb20`;
`native_xrefs_list` followed instruction `0x1000064f4` to handler entry
`0x100005cb8`. Its awaited `native_function_pseudocode` returned 473 lines,
evidence `ev_12e807f8bbe530adb24f063cdccbbd1bd193a7f33509a32a32ea100fab6fc329`.
The failed/missing Double cast still defaults to `1.0` (instruction
`0x1000065d0`), already used by `native_window::DEFAULT_INTERFACE_SCALE`.

The `flutterflow/sound` string at `0x10099f8d0` refers to startup
`0x1000047e8`; instruction `0x100004a50` installs handler `0x10001bc10`.
Its call at `0x10001bdf8` reaches lookup `0x10001b210`. Both pseudocode
results were separately awaited and read: `ev_2b8366b60cdf0309a7d9d00fd75208667fe6046fbf0c4c905426e91ec677c9a0`
and `ev_0a5db7bb18dc35f6c812291a1a028acfd93dcede408c10cbd5710e1267b496d7`.
They corroborate the existing Glass default and Ping lookup fallback; no new
sound behavior is claimed. The main-function bridge hit its five-second
startup limit and returned the approximate built-in lifter, not Ghidra C.

The page browser itself is Dart AOT in the same original application's
`Contents/Frameworks/App.framework/Versions/A/App`, separately opened with
`core_target_open`. Its universal SHA-256 is
`f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`;
the verified ARM64 slice SHA-256 is
`1ca2c727b13338b1439eddc446d878846147910e62e80abfbdeddfc8fa801e20`.
This distinction matters: native main addresses and Dart addresses are not
interchangeable. The mounted 7.2.25 version was not used.

`native_strings_find` found View All Pages `0x3f10170`, Search pages...
`0x3f0e160`, viewAllPages `0x41263b0`, the bezel preference `0x3d479c0`,
Device frames `0x4162430`, and the message fragment ` match your search`
`0x3d9a8e0` (evidence `ev_a7e350b048d186f5240b63748484d926a41a927f05e06ab572ef33ba9e9d8cac`,
`ev_ad508d95fb61e186f9e279261ea97c8d1c029c28d5ae1361f049ef6938274dc3`).
Native xrefs on the Dart name return zero: these are object-pool data, not
function entries. The version-matched snapshot metadata resolves
`viewAllPages` to `0x13e7204`. Its direct call `0x13e72a8` reaches
`showBuilderV2WidgetClassBrowser` at `0x13e7348`. The browser's state build,
grid closures, preference loads, and empty-state pool loads are preserved
with their real instruction addresses in `functions/manifest.json` and `.asm`.
The old suggested address `0x1375434` was rejected by the current snapshot
index; it was not silently reused. The earlier failed trace remains on disk.

Every following bounded original function was opened as raw ARM64 at its
verified virtual entry, then read with `native_function_pseudocode`, waiting
for completion before the next request. Complete results are in
`craft-pseudocode.json`. All ten returned approximate lifter output after
the bridge failed to start. Independently, Ghidra completed all ten against
the intact matching App slice (`functions/*.c`, `ghidra.log`,
`ghidra-result.json`); no failed bridge output is called successful Ghidra.
The standalone run reported one denied cache-maintenance write but completed
all functions with exit 0 and no other errors. Dart register conventions and
floating conversions need assembly corroboration: Ghidra prints a cast where
ARM64 `FCVTPS` at `0x2541434` explicitly means ceiling.

| Function entry | Function / completed Craft evidence |
|---|---|
| `0x13e7204` | viewAllPages · `ev_388068c21ebacd16ed94ad4f3504c234271040c7b6ffe265b729969101097832` |
| `0x13e7348` | showBuilderV2WidgetClassBrowser · `ev_18ee424031b7f39c2955592f23fc14a5fe5946337ec3453317cc3f81370cc375` |
| `0x174723c` | browser state build / query normalization · `ev_6e4f21917afe83b4e50bfd2a52cde475a5a3dbf172ccfce485e7a71ebcccaab5` |
| `0x1748f10` | name filter · `ev_3d5a9eab8300b52a107711cd36a807e5846c38c5481bb9ca2938c3d43f2eb695` |
| `0x2541210` | grid aspect · `ev_0aa0057b5a1814f7f8033c57a2724a1cf9bea55a9e67f96966aa87b2b7572ff8` |
| `0x2541380` | grid layout · `ev_f3894c0cefd3c73ba762cc31154a66e00d79901b9b7fb5dfa789521d0ee835b4` |
| `0x246cd00` | saved bezel default · `ev_09a16348be3f67fc28c66c4c57f25f0dcb37053fcb1e46e4b30ffff789154a80` |
| `0x1748b24` | toggle and save bezel preference · `ev_c0e7286308744cb07c625f1bb4303fd1ec032bd9b3e47f0f85d48ff94232d2bc` |
| `0x1748bfc` | Boolean toggle · `ev_0ddf8fe6a89d89b5761aa9459873ce3f73e36ea147b7cb973e4f6c0f6c8c167c` |
| `0x2541c18` | empty messages · `ev_3e52a5c7a0442d227cbecae81cae3de4ee0867d6b3d57f8a41339d8f626d3343` |

Recovered rules now consumed by `src/page_overview.rs`:

```text
W = available grid width; B = show device bezels; D = docked browser
P = G = D ? 12 : 24
T = D ? (B ? 170 : 200) : (B ? 220 : 260)
N = clamp(ceil((W - 2*P + G) / (T + G)), 1, 12)
tileWidth  = (W - 2*P - G*(N - 1)) / N
aspect     = B ? selectedDeviceWidth / selectedDeviceHeight : 1
tileHeight = tileWidth / aspect + 40
rowStride  = tileHeight + G
```

The targets are Double pool entries +`0x12a518` (170), +`0x4b30` (200),
+`0x4ab0` (220), +`0xee900` (260); title height +`0x48f0` is 40.
The build uses the modal (D=false) branch. The component aspect branch is
also observed (Double bits `0x3fe091b51f5e1a4f`, about 0.5177865613), but
this page-only reconstruction does not implement that branch or docking.
The modal shell's 64-point outer allowance/16-point inner border, bitmap
fit/caching, selected-device adapter, typography and corner radii remain
reconstruction choices, not recovered original rules.

`0x246cd00` reads Boolean `__builder_v2_page_browser_bezels__` at
PP+`0x117230`, defaulting missing preferences to false. `0x1748bfc` flips
that Boolean; `0x1748b24` saves it. The build now exposes Device frames,
stores that desktop preference outside project data, and preserves it on
project switches. Eframe storage adapts the original SharedPreferences API.
Turning frames off produces square tile bodies instead of the previous
always-tall estimated cards. Turning them on uses the renderer's device ratio.

`0x174723c` trims/lowercases the query and preserves source-list order;
the filter at `0x1748f10` lowercases the item's name and tests containment.
The existing search matches these recovered rules. `0x2541c18` combines
`No ` + `pages` with either ` match your search` or ` yet`, now rendered as
`No pages match your search` / `No pages yet` instead of a blank grid.

Final validation: Cargo build succeeds with 18 existing warnings; all 221
active Rust tests pass, with one pre-existing ignored clipboard-service test.
The page-browser tests measure the actual painted card geometry at 1100/1600,
exercise its checkbox, verify desktop preference persistence across project
switches, and check both original empty messages. The first empty-state test
read a modal before its initial measuring/centering frames; the final test
settles those frames before checking painted text. An unrelated AI-generation
timeout occurred in the first broad test run; its isolated recheck and both
subsequent full runs passed. The failed logs remain alongside final logs.

Chrome 157 completed 35 scripted steps over the loopback verification adapter,
with no console/page errors. Real pointer/keyboard input reaches
`FlowApp::draw_ui`; the adapter measures actual egui response rectangles,
not an HTML imitation. It verified 6/7 columns at 1600 and 4/5 at 1100
(bezels off/on), 24-point gaps, square body plus 40-point title, mixed-case
trimmed search, selection, no-results and clearing. All 18 captured states
kept project data unchanged and did not start page preview actions.
Browser screenshots and framed/unframed native CPU renders were visually
reviewed. This verifies the rebuilt controls; original live UI, GPU/native
window interaction, original screenshot cropping/caching and full product
parity remain unverified. Evidence:
`ev_63ba98d7227a50ee9cf9bcc08aea5bed37abf9f7e26bb3c2a73d8404bf68a903`,
`ev_a6b6fef9c068dcd68cbd79861b4d5335d169ddd9dde636b5059c3d8958a48f35`.

The first `rebuild_check` missed the existing synthetic-paste `0.3` literal
in its source scan. A further awaited main-program read at `0x100003fd0`
returned 59 approximate lines (`ev_5036680ab60b72fac81d6c2e1c3b1bc9c0b6c771d5a746ef44b410d11a834fb3`).
Original instructions `0x10000409c`–`0x1000040a8` construct Double bits
`0x3fd3333333333333` = `0.3`; `b.le` at `0x1000040ac` rejects elapsed <= 0.3.
Accepted requests alone replace the timestamp and invoke `systemPaste`.
The unchanged interval now lives in `main::verified::SYNTHETIC_PASTE_INTERVAL`
and the actual composer gate consumes it. This makes 14 separately awaited
Craft pseudocode reads in this pass (4 main, 10 Dart). No new Ghidra claim is
made for the approximate main reads. The second `rebuild_check` passes build,
native startup at 1846×1346 and all 448 mechanics entries; first and final
reports are retained separately.

# Parité contrôlée : pages, glyphes et barre de canvas · 11 novembre 2026

Original courant : App.framework 7.2.41, SHA-256
`f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
Les captures conservées incluent 7.2.34 ; le volume monté 7.2.25 est distinct.
Le rapport et les sources de cette passe sont dans `evidence/parity-20261111/`.

- La vue de toutes les pages est observée dans la capture 002. Les données
  originales donnent `View All Pages` à `0x3f10170`, `Search pages...` à
  `0x3f0e160` et `viewAllPages` à `0x41263b0` : preuve
  `ev_250131921277cc81654915702f93655ebfb182a052d5077d884ff352a079d759`.
  Le clone ajoute la grille d’aperçus depuis File Explorer. Les aperçus ne
  déclenchent pas les actions et la sélection ne modifie pas le projet.
  Taille/adaptation des cartes, recherche normalisée, fermeture egui et état
  temporaire sont des adaptateurs ; aucun algorithme original exact n’a été
  récupéré. L’essai de désassemblage optionnel a échoué avant lecture, faute
  de cache/outillage temporaire. Les adresses de chaînes ne sont pas des
  adresses de fonctions. Ne pas transformer cet essai en décompilation réussie.
- Les anciens emojis/symboles des widgets sont remplacés par les glyphes de la
  police Material originale. Le SHA-256 complet est
  `d9865b671a09d683d13a863089d8825e0f61a37696ce5d7d448bc8023aa62453`,
  identique au SDK et aux assets locaux. Preuve du fichier original :
  `ev_daca22410495edd0b5af8044804b733ec2b6ee9e1d1ab925e9d08d50128f8063`.
  Les 8 825 noms/suffixes proviennent des IconData du SDK correspondant ; ce
  dictionnaire sert à dessiner les icônes déjà nommées dans les projets.
- La barre de canvas est décrite par le texte original à `0x4449bf0` :
  `The bar under the canvas toggles the device frame, status bar, keyboard and dark mode for the preview.`
  Preuve `ev_c435522368463f2418075b1046fa044514c41e9ca20144109c1377b6fae971fb`.
  Les boutons Phone/Tablet/Desktop erronés sont remplacés par ces commandes.
  Les tailles d’appareils restent dans le sélecteur supérieur. Les options
  sont des préférences de vue indépendantes des données exportées ; leur
  initialisation locale conserve le cadre existant et le réglage de barre
  d’état du projet. Le comportement exact de persistance original est inconnu.
- Les sept images de clavier sont copiées à l’identique depuis les ressources
  originales. La sélection iOS/Android/iPad, l’ajustement au rectangle et le
  redimensionnement du seul tampon en mémoire aux capacités du renderer sont
  des adaptateurs. Il s’agit d’un aperçu bitmap, pas d’un IME ni d’un test de
  redimensionnement clavier sur un appareil mobile.
- `Download screenshot` est à `0x3fa6c00`, `Screenshot downloaded` à
  `0x3ecd360`. Le bouton caméra enregistre maintenant un PNG de la zone visible
  du canvas, au lieu de copier le code de la page. Boîte de sauvegarde,
  conversion en pixels physiques et découpage sont des adaptateurs ; la méthode
  de capture originale n’a pas été récupérée.

La matrice de 117 références distingue les surfaces voisines, les données de
contrôle synthétiques, les états non reconstruits et les services non validés.
L’inventaire complet du bundle ne prouve pas la compréhension intégrale de
son code. Les builds/tests/captures ne prouvent pas la parité à 100 %.
L’accès UI à l’original reste refusé par la politique d’approbation. Les
résultats finaux de cette passe sont enregistrés dans `validation-summary.json`
et `rebuild-check.json` du dossier de preuves, avec les essais non réussis.

---

# Main program: verified native preview mechanics · 11 November 2026

The configured original main program was opened with `core_target_open`:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, installed
version **7.2.41**, SHA-256
`edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
All addresses in this section belong to its ARM64 slice. The mounted DMG is
**7.2.25** and has a different hash; none of these addresses is attributed to it.
The original was read without executing or modifying it.

`native_strings_find` found `CustomWidgetWebViewFactory` at data **0x10082be30**,
`CustomWidgetWebView` at **0x10082be50**, the message
`CustomWidgetWebView does not support NSCoder init` at **0x10099f870**, and
`flutterflow/custom_widget_webview` at **0x10099f930**. The last string's
reference **0x100004c2c** lies in startup **0x1000047e8**. The factory wrapper's
call **0x10000a794** reaches **0x10000d154**; its call **0x10000d2a4** reaches
initializer **0x10000a854**. These are code references, not guesses that string
addresses are function entries. Separately, the setting `setInterfaceScale`
at **0x10099fb20** references **0x1000064f4**, inside **0x100005cb8**.

Every following `native_function_pseudocode` call was made separately, awaited
to completion and read. Full results and reference edges are preserved in
`evidence/main-preview-deep20261111/craft-trace.json` and `followup-trace.json`.

| Function entry | Completed Craft pseudocode evidence |
| --- | --- |
| **0x1000047e8**, main startup | `ev_c6b0b7c65284c9c65cb5dc2a3d1b8a6462a1e4385c0449b932efa8d2ce5a3b8c` |
| **0x100005cb8**, window method handler | `ev_12e807f8bbe530adb24f063cdccbbd1bd193a7f33509a32a32ea100fab6fc329` |
| **0x10000a740**, preview factory wrapper | `ev_7b89f853757b8549df46e9f3caeb345b54391eeae47d69d96e6cafcf48d3347c` |
| **0x10000d154**, preview argument factory | `ev_8d9fb0dc3819c5125d531797c56cd1a36fbcee1aaf2aba708e192c696f2b416c` |
| **0x10000a854**, native preview initializer | `ev_becca0065a8ae485407082d3739b9d8fa36d7f27fc53ef3e8ccd7e31dc5dfebb` |

Craft reports `deep_engine_unavailable` for these results: its Ghidra bridge
stopped during startup and returned the approximate register-level lifter.
That fallback is not represented as successful Ghidra decompilation.
**Standalone Ghidra 12.2 / Java 25 additionally completed all five entries**;
the five `.c` files, completion log, ARM64 extraction hash and reproducible
`decompile.py` are in the same evidence directory. A cache-maintenance write
denial appears in the Ghidra log; it did not stop any function decompilation.

| Original function | Recovered values and rules | Use in the build |
| --- | --- | --- |
| **0x10000d154** | Read dictionary keys `url`, `userScript`, `pageZoom`; failed String casts become absent. Missing/failed Double cast gives **1.0**, bits **0x3ff0000000000000**, at **0x10000d280**. A successful numeric zoom passes to the initializer without a range clamp. | `dart_preview::DEFAULT_PAGE_ZOOM` uses the recovered bits. Removed the reconstruction's **0.5–1.5** slider bounds; 0.25 and 2.0 are available. The editable factor and 100% reset are local UI choices, not recovered FlutterFlow UI. |
| **0x10000a854** | Compare `pageZoom != 1.0`; only then call `setPageZoom:`. This is distinct from native `setInterfaceScale`. | The native constructor retains the default comparison; its setter and the control share `renderer_page_zoom`. Finite/positive checks are a renderer safeguard added by this reconstruction, not an original factory rule. |
| **0x10000a854** | Add a user script only when present and nonempty; injection time **0**, main-frame-only **true**. | Native host uses the shared verified constants for its existing nonempty preview bridge script. Arbitrary original user-script configuration is not claimed. |
| **0x10000a854** | Host and web view use layers, `opaque=false`, clear backgrounds, and `drawsBackground=false` on the web view. Set **web.frame = host.bounds**, autoresizing mask **0x12**, then add it to the host. | Existing transparency and sizing remain; the native host consumes the shared verified mask. Its separate window size is a local adapter. |
| **0x10000a854** | Only load a present, successfully constructed URL. Request cache policy **0**, timeout **60.0 s**, bits **0x404e000000000000**. | The native host consumes shared request constants rather than duplicate literals. Invalid preview URLs still report the reconstruction's error message. |
| **0x100005cb8** | The unrelated native interface-scale message defaults a failed Double cast to **1.0**. | Existing global interface scaling remains separate from preview page zoom; this pass makes no new claim about Dart editor zoom bounds. |

Validation is recorded in `evidence/main-preview-deep20261111/validation.json`.
The native build and **217 active Rust tests** pass (one existing ignored test).
Six CPU renders exercise the actual preview control at 0.25 / 1.0 / 2.0 and
1100 / 1600 px. Browser validation of their gallery checks delivery and layout;
it does not prove live WebKit zoom, native window interaction, or complete
original/rebuild parity. The final Chrome157 run completes **10 steps** without
console errors or failed requests; both image-link destinations and both
filters are checked. All **13 evidence assertions** pass. `rebuild-check.json`
passes build, native startup and the **434-value** mechanics sheet. Final
browser captures are saved at 1100 / 1600 px; the build's startup image is
preserved in the same evidence directory.

# Scaffold: recovered independent Safe Area mechanics · 11 November 2026

This pass opened the original main executable and bundled Dart App with
`core_target_open`, searched names/settings/messages using `native_strings_find`,
followed native and object-pool references, and completed **13 separately awaited
`native_function_pseudocode` reads**. All returned code has been read. Original
hashes, exact extracted bytes, reference trails, full tool results and independent
whole-App Ghidra completions are in `evidence/scaffold-deep/`. This section
supersedes the earlier statement that independent Safe Area edges were missing.

| Function | Original ARM64 entry | Completed Craft evidence |
| --- | --- | --- |
| Main method handler | `0x100005cb8` | `ev_12e807f8bbe530adb24f063cdccbbd1bd193a7f33509a32a32ea100fab6fc329` |
| Scaffold body generator | `0x46facc` | `ev_558af9214ec77f92191380ca632e0a5738f21e735e76dc2e30b227908b510806` |
| Safe Area property editor | `0x2062778` | `ev_3915405a92ea20a33d1694b9360ea8974561a7f202c4320eb7ace6ba1de74470` |
| Select uniform/independent mode | `0x2063be4` | `ev_0eb12d2f18985c0285214229e4295b6d6e4032d22f351f81d96cc0eaaf261ca8` |
| Copy/update edge mask | `0x2063a34` | `ev_6fa89aa7166104fd290e5d2d58dcc5784ecaa73ac1610edda0b14af91753b032` |
| Set all four edges | `0x2063adc` | `ev_8358118b9162e7635ac330eb72016b30617a7eed58291b03b4065ab1c116cb76` |
| Toggle left (field 0) | `0x20638dc` | `ev_7bc9a9e50da23ad18c7d9915bbc646e19a3ab855c114057b9f4afcb36e3b5272` |
| Toggle top (field 1) | `0x2063988` | `ev_6301fb20cf37e4910611d7b64951e8b35fd72d73a9c65673b92f3aaa9b72170f` |
| Toggle right (field 2) | `0x2063830` | `ev_bac82e4a7f77fcfe89bdb8d9e1ebcbf00aa229586f7d397a52ca3a655a4b75ed` |
| Toggle bottom (field 3) | `0x2063784` | `ev_228b37330ab4618c2afe1cb262bdb5818b356697d4f67816de234ca0e6f699b2` |
| Construct four edge fields | `0x2063b5c` | `ev_1e6202b42e83562c3947421a3ba50be07d20b45825cc76d04e482efa82cc6fa0` |
| Flutter SafeArea layout | `0x24f03bc` | `ev_21fcca464459b1cb28e426388e8fb9778da79ce403a789c623fe0d9e0f9232a9` |
| Scaffold defaults | `0xeea914` | `ev_a71ada621b49164e8f41bbe9ace5639e163758860c0ca647b42dffbf4e667bf3` |

Recovered rules now consumed by `model.rs`, `right.rs`, `codegen.rs` (since split into `src/codegen/`) and
`screen.rs`:

- An independent mask takes precedence over the uniform Safe Area flag. A mask
  with all four edges off remains an independent mask; the export still emits
  `SafeArea(left:false, top:false, right:false, bottom:false, child:...)`.
- Entering independent mode preserves any existing mask with at least one edge
  on. A missing mask or an all-off mask initializes all four edges to **true**.
  Returning to uniform mode clears the mask and enables uniform Safe Area.
- The main Safe Area switch reads `left || top || right || bottom` in independent
  mode and assigns its new boolean to all four fields. Individual edge clicks
  invert only their own field. The original deep-copies before its update;
  the reconstruction stores its own copied Rust value in the page.
- For each edge `e`, Flutter computes
  `inset[e] = max(minimum[e], enabled[e] ? MediaQuery.padding[e] : 0)` and removes
  the corresponding padding from the child's MediaQuery. No fixed notch size is
  recovered from this function. Browser probe insets are explicit test inputs.
- The generator emits four explicit parameters only when an independent mask
  exists. Uniform mode emits SafeArea only when enabled. For the original's
  Sliver AppBar, generated `top = requestedTop && !isSliver`; this is visible at
  `0x46fcfc..0x46fd18`, with isSliver getter `0x2ee5b8` reading field index 16.
  This build exports standard AppBar only, so its requested top flag is passed
  through and Flutter consumes the AppBar's system inset normally.

Persisted `safe_area_edges: null` preserves older clone files. The checkbox grid
is a native UI adapter; its spacing is not claimed as a recovered original value.
The portrait native canvas uses its existing device inset estimates and now
consults the independent top/bottom flags. Left/right masks reach the actual
Flutter export, whose MediaQuery supplies real platform padding. Native device
frame geometry and landscape/notch fidelity remain estimated.

Craft's completed reads are approximate built-in pseudocode after its Ghidra
bridge fails. The independent Ghidra run completed all twelve Dart functions,
but its unrecognized throw stubs can introduce extraneous flow; interpretations
stay within the hash-verified snapshot boundaries and ARM64 instructions. This
pass establishes the rules above, not exhaustive parity of the whole editor.

Validation: native build succeeds; **213 Rust tests pass** (one existing ignored).
**20 Flutter tests pass**, including all 16 edge masks against actual generated
pages and the four earlier Scaffold regressions. Those 16 page files are
byte-identical in the export and the verification fixture. Chrome 157 executes
all 16 masks at both 1280 and 402 px: **32 layout/padding checks pass across 64
scripted steps**, with no page errors. Fourteen fresh native renders load in the
browser and are captured at 1100/1600 px. The gallery verifies static native
rendering; actual pointer behavior is covered by the Rust tests. Test insets
11/54/17/20 are deliberate inputs, not recovered physical-device constants.
Exact browser evidence and hashes are in evidence/scaffold-deep/browser/.
Final rebuild_check passes build, native startup and the 433-value mechanics
inventory, including eight newly sourced Safe Area entries.

# Scaffold properties and completion audit · 11 November 2026

The installed original remains FlutterFlow Studio 7.2.41 (`io.flutterflow.prod.mac`,
macOS 12.0+, universal x86_64/arm64). Fresh Info.plist, main/App Mach-O,
signature and MainMenu.nib records, full resource inventory, preference key
types and two read-only cache database schemas are in
`evidence/completion-20261111/`. The bundle ships Flutter/Dart AOT with a native
Swift/AppKit adapter, WebKit, Sparkle and Firebase SDKs. This establishes shipped
architecture; live backend traffic is not inferred from framework names alone.
The DMG cannot be mounted (`Device not configured`), CUA refuses the running
original UI, and notarization cannot be established in this environment.

References `250_editeur_page.jpg` / `001_projet_identite.jpg` show three missing
Scaffold switches. Current App strings
`ev_45da24c16c7db4f930d7cd76ea437be7add7223fb5cbe4597b1cd6b2865b657a`
and `ev_62aa0d6869095b0cfe25cb4397bac6c43023cb258951452f14e905d5fdc80357`
corroborate their labels, the actual generated `excludeFromSemantics: true,`,
`resizeToAvoidBottomInset: false,` and the NavBarPage template. The original
locally generated VocoStar page has `PopScope(canPop: false)` and both keyboard
unfocus calls. File hashes/line excerpts are preserved, with clear data-string
and decompilation limits in the audit README.

`Page` now persists Exclude Background Dismiss from Accessibility, Disable
Android Back Button and Disable Resize To Avoid Bottom Inset. False fallbacks
preserve previous clone files; no exact original default is asserted. The export
emits these Flutter properties and passes resize handling to the outer NavBarPage.
Disabling keyboard dismissal removes its tap handler. The native canvas now
honors Safe Area for pages without AppBar while preserving the AppBar's own inset.
Switch labels wrap and align; long color names truncate so the picker stays in
the inspector. These layout dimensions remain renderer choices.

Validation: 210 active Rust tests pass (one existing ignored), including actual
editor clicks at 1100×700/1600×1000 and the color/switch bounds. Four Flutter
widget tests exercise the actual exported pages: semantics exclusion, keyboard
focus, safe-area padding, simulated 300px keyboard insets, system pop blocking
and explicit navigation. The first harness attempts exposed telemetry writes,
file-URI imports and singleton disposal in the harness; those were corrected,
and the final four tests pass. No test-only changes are made to the generated
page implementations. Verification fonts/dependencies belong to the fixture.

Ten new egui renders and two supplied original references load in Chrome 157
without page errors or failed requests, with browser screenshots at 1100/1600.
The actual Flutter Web export also loads and navigates in Chrome. Browser
evidence and exact per-step limits are retained separately; neither a gallery
nor system-inset simulation establishes full device/cloud/editor parity.
Existing unresolved animation, screen, remote-service and rendering limits below
remain open. A passing rebuild_check is not an exhaustive parity certificate.

# Object inspector: verified Deep corrections · 11 November 2026

This pass opened the installed original main program and App framework with
`core_target_open`, searched names, settings and messages with
`native_strings_find`, followed references and completed **21 individually
awaited `native_function_pseudocode` reads** (one native handler and twenty
Dart application/helper functions). All returned results have been read and
saved. This section supersedes the estimated animation defaults in the older
inspector entry below; it does not establish full FlutterFlow parity.

## Program identity and reference trail

- Main program: `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`,
  SHA256 `edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
  `setUnifiedTitleBar` at `0x10099fb00` references `0x100006070`, inside
  handler **0x100005cb8**. Completed pseudocode:
  `ev_12e807f8bbe530adb24f063cdccbbd1bd193a7f33509a32a32ea100fab6fc329`.
  This is the desktop adapter, not the inspector implementation.
- App: `/Applications/FlutterFlow.app/Contents/Frameworks/App.framework/Versions/A/App`,
  SHA256 `f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
  Fresh string search `ev_e68c84ddd461bca78c2a8533329192cc4ac61c166f9ba29a81771835446344ab`
  finds `Hide Before Animating` **0x3e20c00**, `Query Cache Settings`
  **0x3da2770**, `Max Items` **0x40b35a0**, `kCurveNameToCurveMap`
  **0x3d210d0**, and the missing-duration message **0x40c4680**.
- Native xrefs for Dart pool strings are empty, and the full-App function index
  does not discover **0x1610460**. These negative results are retained in
  `evidence/object-inspector-deep/original-trace.json`; they are not treated as
  evidence that the functions do not exist. The matching Dart 3.13 snapshot
  supplies function names/boundaries, object-pool references and direct calls.
  Each exact byte slice was SHA256-verified, opened at its original address,
  and read separately. See `functions/manifest.json`, annotated `.asm`, `.bin`
  and `*-craft.json` in `evidence/object-inspector-deep/`.
- Concrete reference chains: **0x1f73fcc → PP+0x1b98b8** loads the pagination
  listening rule; **0x1f74668 → PP+0x1b9700** loads Enable Infinite Scroll;
  **0x16104cc → PP+0x1ab900** loads the effect catalogue;
  **0x161050c / 0x1610518 → PP+0x100720 / PP+0xd56f8** load 1200/600 ms;
  **0x4ecd84 → PP+0x102500** loads the Quint cubic control points.

Craft's Ghidra bridge could not start for these reads, so its returned
register-level pseudocode is approximate (including incorrect lost registers
and signed immediates). Separately, **Ghidra 12.2 / Java 25 successfully
completed all twenty Dart functions** in whole-App imports. Completion markers
are in `ghidra.log` and `ghidra-palette.log`, with output in `functions/*.c`.
Interpretation stays within snapshot boundaries and checks the original ARM64
instructions and resolved pool objects. This distinction is material: the
Craft fallback is not being represented as a successful Ghidra bridge run.
The static snapshot helper is dae 0.1.17; the complete repository was fetched,
and a local description-only patch expands pool collections. It does not
change the original program. Its patch and relevant expanded collections are
saved alongside the evidence.

## Completed function reads

| Role | Original ARM64 entry | Completed Craft evidence |
| --- | --- | --- |
| effect-defaults | `0x1610460` | `ev_58a5eeeaa1f72862e47f3bc2b51a8e0b043ab0b89e0615e5ef2d4728e429e3b4` |
| curve-map | `0x4ecca8` | `ev_a6d804f0c795917e07e72a4b379316518ae8cdcd27ffa93ca162bc6a417b4afa` |
| percent-conversion | `0x1e3554` | `ev_00dab236a48374899b5cb74bf362f7c93903e415219851185be869666296b6a8` |
| degrees-conversion | `0x1e369c` | `ev_15731786fd4d7ef4184843bc71bd466240e27204f47810e483a2a5a368bd946c` |
| hide-before-duration | `0x1f23a8` | `ev_73e50e0b3d0936d785cb1bdd87b6770172f935e869cedd7030f81e068bfec589` |
| duration-checks | `0x1404f58` | `ev_33b2ed056363e92a588db6c4cebbef0c8d98ec85ad298c3fc562c1adf3c63d3e` |
| delay-checks | `0x1404e14` | `ev_fd744d41211c775e92a3a1014e54eaadd94c788415b44730b62e659ae833f8b9` |
| pagination-properties | `0x1f73e84` | `ev_d6095bea3dd5aba5694f048c74ea5dd3591891b8651ad57a8531d72f1c8065d5` |
| pagination-options | `0x1f745b0` | `ev_13080877b80eb43c080bafeed49998d2e3f3cc406b5a42f8034cb27ebf0b567a` |
| generator-validator | `0x1f94d14` | `ev_fab1d207cdfea968f71c592ccb0ed1cf013fd3af050ffa101c410a28e15d1550` |
| generator-valid | `0x1f947cc` | `ev_bebf1b2450b1dec8099082ee9cb25d2faf559b9122268f33244a2eaca7dc7d9c` |
| variable-name-rules | `0xbb8cf0` | `ev_9355c752be842423e715e4ec5cd33324ea871a878d786b02b4affa60122fd04c` |
| generator-binding-rules | `0xed9c34` | `ev_62363709b0954abc8c2d88df670148b24a44e1b6f66c30efdab030fded41b786` |
| fade-fields | `0xdd8708` | `ev_387904a5a3c0066562a364793b548a36680687a20d851999454874c9beeb0b67` |
| slide-fields | `0xdd7e5c` | `ev_82e49062d454f0c1ab47a971c3ea9c46bc2716ca33d739c508b38b8b5ac12bff` |
| scale-fields | `0xdd7ba0` | `ev_3ee4fbd39201c54e00e74d9f64deba2906d6d3d979e87c9fa46aa6ade3913b63` |
| shake-fields | `0x1610eec` | `ev_b3cf474966bf0bf697ea5426612d4c50fe4dd0cee43d09ae5ea093e7ca955108` |
| tint-fields | `0x1610d70` | `ev_516821b03fadfd80dfdb993feea46fdaca8becb50b1ff8177fd61002d5956b0d` |
| tilt-fields | `0x1610c6c` | `ev_e46fd92d8599edb73b0229522b338e64513be629f0b487b24e3a5e2606e583ae` |
| flip-fields | `0x1610c04` | `ev_92a65351d69106dc23ca2fe9179eb37e52ffc444801e84133fcd91249892b69e` |

## Recovered values now used by the build

`getAnimationEffectDefaults` **0x1610460** has an `isInSelector` argument,
default false. Saved effects and selector demonstrations use different values.
All effects use Ease In Out and zero delay. Saved duration is **600 ms**,
selector demonstration duration **1200 ms**; Shake uses **1000 ms** in either.
The double words `0x4082c00000000000` and `0x4092c00000000000` were interpreted
as IEEE754 doubles, not as integer timing values.

| Effect | Saved effect default | Selector demonstration difference |
| --- | --- | --- |
| Fade | opacity 0 → 1 | 1 → 0 |
| Move / original Slide | position (0,0) → (0,0) | (0,-20) → (0,0) |
| Scale | (1,1) → (1,1) | (1,1) → (2,2) |
| Rotate | 0 → 1 turns | same |
| Shake | 10 Hz; dx=0, dy=0; rotation=5° | 5 Hz; dx=3, dy=0; rotation=5° |
| Blur | radius (0,0) → (4,4) | same |
| Saturate | 0% → 100% | 100% → 0% |
| Tint | black, strength 0% → 100% | 0% → 50% |
| Tilt | (0°,0°) → (0°,20°) | (0°,0°) → (10°,30°) |
| Flip | 1 → 2 flips; one flip is 180° | same |
| Shimmer | angle 30° | same |

Fade/Slide/Scale constructor descriptor arrays and the corresponding completed
factory reads establish argument order. Shake/Tint/Tilt/Flip factories establish
protobuf field assignments. The full effect catalogue and descriptor arrays
are in `pool-collections.json`. Shimmer's alpha value is still not decoded;
its existing white color is retained as a reconstruction choice, not asserted
as the exact original alpha. Slider ranges and layout spacing are also adapter
choices, not recovered limits.

The build consumes these through `new_animation`, `animation_fields`,
`animation_fields_for`, `animation_color` and `animation_groups` in
`src/inspector.rs` / `src/inspector_export.rs`. Effect changes reset to the
selected effect's actual defaults. New Tint controls store percentages and
export `value / 100`; new Flip controls store flip counts and export Flutter
Animate's FlipEffect. Prior saved Tint fractions and two-axis Flip degree
settings retain their old units via `AnimationSettings.original_units=false`.
The model defaults new configurations to true, and old saved settings with the
field absent deserialize to false. Explicit saved values are preserved.

**Conversions:** **0x1e3554** emits/evaluates `value / 100`, with
PP+0x4820 = 100.0; **0x1e369c** emits/evaluates `value * (pi / 180)`,
PP+0x3ff10 = `0x3f91df46a2529d39` = pi/180. These drive Tint/Saturate and
Shake/Tilt/Shimmer angle conversion in the exported runtime.

**Curves:** **0x4ecca8** maps undefined to Ease In Out, plus seven named curves:
Ease In = Cubic(0.42,0,1,1); Ease In Out = Cubic(0.42,0,0.58,1);
Ease Out = Cubic(0,0,0.58,1); Bounce Out; Elastic Out with period **0.4**;
Linear; Ease In Out Quint = Cubic(**0.86,0,0.07,1**).
The native evaluator solves cubic x before computing y, replacing smoothstep
and the guessed cubic/Bounce approximations. The solver uses Flutter's x-error stopping threshold **0.001**; a 24-iteration
safety cap is an implementation choice. The first cross-runtime probe found
that solving Quint more precisely disagreed with Flutter around t=0.43;
matching the framework stopping rule fixes that difference. Bounce uses Flutter's piecewise 7.5625 / 2.75
formula; Elastic uses `2^(-10t) * sin((t-0.4/4)*2*pi/0.4)+1` with exact
endpoints. Those framework evaluation formulas were checked against the local
Flutter SDK's primary source (`packages/flutter/lib/src/animation/curves.dart`),
while the original pool establishes which curves and parameters are selected.
The export calls the corresponding actual Flutter curves, including Quint.

**Pagination:** **0x1f73e84** falls back to page size **25** whenever the saved
size is non-positive. The unsigned rebuild model uses this fallback for zero
in UI and export. Its PP+0x1b98b8 tooltip specifies that Listen For Changes
updates already loaded documents and must neither insert nor remove items.
The build no longer forces the switch on when drawing the panel. Paginated
Firestore exports first fetch the page, optionally subscribe to each loaded
document, update those rows in place, ignore deletions for membership purposes,
and cancel each listener on disposal. Non-paginated queries still use their
Single Time Query setting. End-to-end service-account access remains untested.

## Inspected rules with partial application or unresolved interpretation

- **0x1404f58 / 0x1404e14** validate duration/delay FFValue types. Recovered
  messages include “Animation should not have a Duration of 0.”, “Duration
  property must be valid and type Double.” and “Delay property must be valid
  and type Double.” The existing native controls reject zero duration; exact
  original variable-validation and upper-limit semantics are not claimed.
- **0x1f23a8** generates hide-before timing expressions with a lower bound of
  1.0 ms and minimum reductions over effect values. Its nested closure inputs
  were not exhaustively resolved, so this pass does not substitute a guessed
  full timing algorithm into the existing hide-before implementation.
- **0x1f94d14 → 0xbb8cf0** delegates generated-item names to the shared variable
  validator; **0x1f947cc → 0xed9c34** validates a generator binding and checks
  that its error collection is empty. The validator exposes empty-name,
  minimum-length, numeric-first-character, reserved-word, double-underscore,
  hyphen and uniqueness errors, with optional flags. Its complete character
  set, project-library collision rules and optional-flag combinations are not
  reconstructed here. The existing stricter identifier adapter remains;
  do not describe it as exact original validation.
- Cache, arbitrary widget properties, local/component state and every original
  inspector interaction were not all decompiled by this focused pass. Native
  Tilt/Flip/Rotate/Blur/Tint/Shimmer painting and Shake rotation still have
  approximation limits. *(18/11: the canvas draws them as flutter_animate applies them, perspective included; see
  the first section.)*

Validation for this pass: **204 Rust tests pass, one existing test remains
ignored**, and the actual exported runtime passes **724 headless Flutter
checks** (707 curve points, eleven effect-constructor checks and six
loaded-document lifecycle checks), plus actual button callbacks for rerun and
replay. The first Quint comparison exposed Flutter's 0.001 stopping rule; the
first cancellation test mixed fake and real clocks and had to run the complete
async check inside tester.runAsync. The final test disposes the animated tree
and drains scheduled animation startup timers. These are headless Flutter
checks, **not browser verification**.

Final `rebuild_check` passes compilation, native startup/drawing at **1846×1346**
and all **425** mechanics values. A real Flutter Web build compiles successfully.
The complete six-query export
has zero Dart analyzer errors with existing fixture/legacy warnings. Sixty CPU
renders cover 1100/1600 widths; Shake/Tint/Flip and pagination images were
inspected directly as local images. Exact original visual parity is unverified.

Browser verification is **blocked in this pass**: Craft browser launch requires
approval while policy is never; private Chrome aborts under process
restrictions; CUA reports the browser access host unavailable; native Vivaldi
access was explicitly refused. No page or browser interaction is claimed.
See `evidence/object-inspector-deep/validation.json`, `flutter-test.log` and
`browser/validation.json`.

## Object inspector completion — 11 November 2026

Contextual selection tabs now expose Properties, Actions, Backend Query, Generate Dynamic Children on verified list-capable widgets, Animations on widgets, Local State on pages/component definitions, and Documentation / Semantic Labels. The generated-code viewer stays available from the header. State fields, component inputs/instance arguments, typed property inputs, testing keys and additional named Flutter arguments persist with serde defaults for older projects. Copy/paste, remove and move-to-parent query controls preserve the saved query; duplicate subtrees remap generated-item and query references.

The six query configurations cover Firestore collections/documents, API calls, Supabase, SQLite and Algolia, including project-derived sources, filters, ordering, result shape, pagination, loading/empty widgets and cache controls. Dart uses real SDK/HTTP requests and exposes errors instead of fabricated query rows. SQLite exports its uploaded database and uses bound arguments on Android/iOS/macOS; Web reports unsupported SQLite explicitly. Native canvas previews use existing/default list values and cap visual expansion at 1,000 children. Authenticated Firestore/Supabase/Algolia operations and all real-time/pagination combinations have not been exercised against service accounts; Supabase real-time currently expects an id primary key. Full original parity is not established.

Animations expose the two trigger groups, six documented curves, loop/reverse/hide/shared-timing controls, typed variable inputs and effect-specific settings for all eleven pre-existing effects. Flutter export uses flutter_animate 4.5.2 and explicit two-axis perspective transforms. Native preview honors timing, curves, fades, moves and shakes; other native effect representations remain approximations. Form action triggers follow the selected widget and preserve existing saved callbacks.

Validation: cargo build succeeds with 0 errors and 18 existing warnings; 201 Rust tests pass and the existing clipboard-service test remains ignored. New tests cover actual egui tab/button clicks, query copy/paste/removal, local field creation, persistence/backward compatibility, real list expansion/limits, duplicate reference remapping and Dart export. A complete six-query/eleven-effect export passes Dart analysis with 0 errors (fixture/legacy warnings remain). The live exported Flutter Web fixture builds and Chrome 157 displays three App State children, exactly two API response children from a real local HTTP request, a semantic title and a supplied component input at 1280 and 402 px, without startup script errors or failed requests.

There are 46 native render states at 1100/1600 in shots/object-inspector-final. Twelve close-up comparisons with official screenshots were loaded and reviewed through Chrome; captures are in shots/object-inspector-comparison-browser. The live Flutter captures are in shots/object-inspector-runtime-browser. Reference provenance and screenshots are in evidence/object-inspector-reference. The installed SDK and Pub cache were read-only; initial wrapper/lock/hash writes failed, so isolated writable copies in /private/tmp were used. The first Dart animation switch-expression type error was fixed with typed switch returns. Final rebuild_check passes compilation, native startup/drawing at 1846×1346, and all 404 scalar mechanics. It reports the pre-existing full-visual-parity and exact-theme/device-default questions as unresolved.

# Set from Variable: original Random / Sample rules recovered · 2026-11-11

This follow-up completes **15 separately awaited `native_function_pseudocode`
results**: one main-executable channel handler and 14 Dart application/helper
functions. No pseudocode request remains pending. It corrects the Random Data and
Sample Data portions of the preceding source-catalogue addition. Other source
families retain their earlier provenance; this is not a claim that every source,
operation or FlutterFlow function has been decompiled.

## Original program, names and references

`core_target_open` opened the installed main program
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA256
`edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
`native_strings_find` found `setUnifiedTitleBar` at **0x10099fb00**;
`native_xrefs_list` and `native_function_find` followed **0x100006070** into
**0x100005cb8**, whose completed read is
`ev_12e807f8bbe530adb24f063cdccbbd1bd193a7f33509a32a32ea100fab6fc329`.
This handler is the desktop adapter, not the Dart source selector.

The App framework opened at
`/Applications/FlutterFlow.app/Contents/Frameworks/App.framework/Versions/A/App`
has SHA256 `f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
Fresh `native_strings_find` searches found names/settings/messages including
**Random Integer 0x3d7c7f0**, **Min Length 0x3e780f0**, **Max Length 0x410fa50**,
**Sample Data 0x411cbc0**, **Lowercase Characters 0x3dcd9e0**, **Uppercase
Characters 0x4323cd0**, **A sample image is not text 0x41778c0**, and
**Random data type not set 0x410b4c0**. Search evidence:
`ev_e2d27d02ea8bc3fc4caaf112b794f9dc2b1cfb937ffbf37c8c49781c1fd1515d`,
`ev_0d2d0c3172d37191d15a5991b54c4305faba05e9af8fe36bc382d5fd5988f7c6`.

Craft's native index returns **zero** code references for Dart object-pool strings
(e.g. `ev_8b49a579f9061b9bcac82b3cf49b7b0a39a8ae8e165a98b8b57c2815795526db`).
The matching current Dart 3.13 snapshot resolves the actual PP loads and direct
calls instead. Examples: Random Integer is loaded from **PP+0x3a908** at
**0x1204b20**; the two length settings are loaded at **0x205a9c0 / 0x205ab14**
from **PP+0x1b8bf0 / PP+0x18b438**. The generator calls `randomDate()` through
**PP+0x65790**, loaded at **0x11167b8**. `contribute` loads the complete helper
source at **0x10581d0** from **PP+0x3a968**, then optionally appends the name
source at **PP+0x3a970** before writing `lib/flutter_flow/random_data_util.dart`.
The helper source string itself begins at **0x3e9e510**.

The whole App read at **0x111615c** returned `function_not_found`; it is recorded,
not counted as a successful read. Each exact original ARM64 function was then
extracted with its snapshot boundary, byte hash and PP references, opened as a
raw target at its original entry address, and individually read through
`native_function_pseudocode`. `functions/manifest.json` and `*-craft.json` retain
the chain. The byte extraction is reproducible with `extract.py`.

| Function / role | Original ARM64 entry | Completed Craft evidence |
| --- | --- | --- |
| random-options | 0x1204a4c | ev_eba50fb1a12dcb3eb98f1b5e35745b36b6dd0968916c345994057a9cb2446340 |
| random-selectable | 0x205b4d8 | ev_4f7f512b58aab50047a7d9d9f04b52fde4ff99dd511406a595bec046cb5078c1 |
| random-generate | 0x111615c | ev_9fa48f4351af6236e10ebf87476d72a78b1a5b0ddb2668a897b64003266376d0 |
| random-error | 0x23f6b80 | ev_001edc19a5765e21de91bc0d5eb7fc89592518da0d13b3e3b9ca50af4dedec9a |
| random-defaults | 0x205d728 | ev_29401c4a6813a6526fe611dbdf603bfd73e26d61613fe2e320cf7d9657f557ff |
| random-init | 0x238f1f4 | ev_9cfdeaa0ffc3258c98222a6bf374b5754e054c6156d00abcb7e3a7393c5ce524 |
| random-return | 0x1133bd8 | ev_318f544a0ad635d7879ffdeb1af03168a09f68261df1f9c7d86c0a8ba1c99d30 |
| random-contribute | 0x1058014 | ev_68ef867f8920c51ed50272df28397f3d34ee6f138ac7c3d35b86d60f0e072923 |
| random-property | 0x2059188 | ev_1c3bb9d0789a1549d643cc4a2c9aac18bd8e6fe84d9857fa8b27fc97a286a8bf |
| random-charsets | 0x205c854 | ev_1ab7253a3506f2e03b51014092e2196172fc7c74558595f02ade1bfef8b284c3 |
| string-factory | 0x1205094 | ev_8d5590701aace1018ec690eb2ee2ef81ab1db375d860203b1ad5b53bdab8cc8d |
| image-factory | 0x1204dd8 | ev_fd59d0d24a214887c6052c986f1900c321133e6cafb55f88181ff961c1029fba |
| cross-media | 0x205ba30 | ev_46e958e6fc008da358f466d25a4748a3f9e26cecb3faa0cf5fefda3194bd27ea |
| integer-constant | 0xcfebc0 | ev_821b6896aaa5682c63f5203babd9c7b94f512a3051d30446bf017277a45a9dff |

## Rules used by the build

- **Source catalogue, 0x1204a4c:** RANDOM_DATA offers **Random Integer, Random
  Double, Random String, Random Date, Random Color**, in that order. SAMPLE_DATA
  offers **Name, Image**. The build now places the latter two in Sample Data and
  removes the previous invented generic typed-value form from new selections.
- **Return types, 0x1133bd8:** integer → Integer, string/name → String,
  double → Double, date → DateTime, image → ImagePath, colour → Color. The
  original also propagates a list flag. This pass uses the recovered scalar types;
  random list creation remains outside the current property's scalar interface.
- **Type selection defaults, 0x205d728:** Integer **0–1000**, Double **0–1000**,
  String **1–10** characters with **lowercase on, uppercase off, digits off**,
  Name **FIRST_AND_LAST**, Image **200×200**, and Date/Color **no parameters**.
  The integer helper **0xcfebc0** accepts an unboxed number, then tags it, so its
  `0x3e8` input is **1000**, not 500. The image factory **0x1204dd8** untags the
  callback's `0x190` arguments to **200**. Double's PP+0x1d800 bits
  `0x408f400000000000` encode **1000.0**. The string factory **0x1205094** always
  enables lowercase; omitted uppercase/digits retain false. These defaults are
  now consumed when a person chooses a concrete type in the local picker.
  The original hierarchy prototypes in **0x1204a4c** differ (Integer 0–10,
  Double 0–1, empty string/image protobuf values); they are not confused with
  the later type-change defaults. The local two-level choice acts as type selection.
- **Runtime formulas, 0x1058014 helper template / 0x111615c generator:**
  `integer = nextInt(max - min + 1) + min` (both endpoints inclusive);
  `double = nextDouble() * (max - min) + min`;
  string length is the inclusive integer formula and each character is a uniform
  index into the concatenated enabled lowercase/uppercase/digit alphabets.
  The exported Dart now uses `nextInt` directly for integers. Native preview
  uses the same bounds with its existing stable local PRNG, whose sequence is
  **not** claimed identical to Dart Random.
- **Random Date:** `DateTime.fromMillisecondsSinceEpoch(randomInteger(0,
  1735689600) * 1000)`. This is a whole-second epoch value from 1970 through
  **2025-01-01T00:00:00Z inclusive**; it is not a moving range relative to today.
  The original generator emits **`random_data.randomDate()`**, with no range
  arguments. New selectors and both preview/export now use this recovered range.
- **Image:** `https://picsum.photos/seed/{nextInt(1000)}/{width}/{height}`.
  The seed is **0–999**, replacing the reconstruction's unrestricted seed.
- **Color:** opaque alpha **255**, with three independent `nextInt(255)` RGB
  channels, each **0–254**, replacing the previous full 24-bit draw.
- **Name:** each enabled first/last part is selected from its complete original
  table and the selected parts are joined with one space. All **2000 first
  names** and **1000 surnames** were recovered from the matching original
  one-byte string (Latin-1 decoding). Content begins at file offsets
  **0x3cb0a4f / 0x3cb562a**, with the helper body at **0x3cb7db0**; these are
  **data offsets, not function addresses**. `recover_data.py` verifies counts
  and hashes in `data-manifest.json`. Native preview and Flutter export consume
  these tables, replacing the four-name synthetic lists.
- **String/media boundary, 0x205ba30 / 0x23f6b80 / 0x205b4d8:** the original
  rejects a sample image as text (`A sample image is not text`) and random/sample
  text as a media path (`Random or sample text is not a media path`). The local
  picker now disables Image for a String property and Name/String for ImagePath.
  Other possible transformation/permission checks are not claimed reproduced.

The code changes are in `src/variable_sources.rs`, `src/variable_helpers.dart`,
and `src/sample_{first,last}_names.json`. Previously saved generic Sample Data,
Random Name/Image, and explicit date-range bindings still load, evaluate, export
and can be edited where their old parameters apply. Those are compatibility
adapters, not recovered original options. Local defensive validation and the
10000-character resource limit are also adapters, not original constants.

## Decompilation and validation limits

All 15 Craft reads completed. Craft's Ghidra bridge reports
**deep_engine_unavailable** and returns approximate register-level pseudocode;
it can lose register moves and floating-point operations. Independent whole-App
Ghidra 12.2 imports decompile all 14 Dart entries; `ghidra.log` and the `.c`
files retain the completion markers and results. Exact rules above are checked
against ARM64, PP values and the generated-source text. No VM trampoline is
presented as source-selector business logic.

Validation results for the rebuilt code are recorded in
`evidence/variable-sources-deep/validation.json`. Browser coverage reviews actual
native egui render artifacts, while pointer behavior and native values are
checked separately in Rust. Complete FlutterFlow parity, unimplemented random
lists/advanced transformations, and live authenticated services remain unverified.


### Completed validation of this follow-up

Final `cargo build` succeeds (18 existing warnings); **195 Rust tests pass**,
with one existing clipboard test ignored. A real pointer test opens the Image
property menu, selects Sample Data → Image and confirms a saved 200×200 binding.
The image inspector's duplicate binding widget ID was found during visual review,
removed, and regression-tested. Small-window audit captures scroll the real menu
before selecting Sample Data.

The generated services fixture analyzes with **0 errors**, 6 warnings and 5 infos.
The exact exported random helpers, with a small Color value adapter outside the
Flutter dependency project, execute **20000 Dart VM iterations** successfully.
This checks the recovered bounds, alphabets and table membership; it is not a
live Firebase/RevenueCat/Flutter-engine test. Initial direct-launcher and project
native-hook telemetry restrictions are recorded in validation.json; the isolated
runtime check and complete generated-file analyzer both passed.

Chrome **157.0.8103.39** opened **22 fresh native egui renders** at 1100×700 and
1600×1000, with zero page errors or failed requests. The full gallery and a
readable Random String / Name / Image detail page were captured and visually
inspected. Evidence: `ev_091682a52aa4ec120dc0575c4929859c1e86830dbb07e525987e6fab4da78588`,
`ev_4e21906373a222674092bfa9d15b16c3acfbd8a862a5e4b3519b488bd66ef4fe`,
`ev_0b0c54a4f804d24a700240ca0b6d2028145c90079a7de802a5435eab2ffa59fe`,
`ev_4ac245ad1d26232d267962e777ab70780be462ae7d08c1199ca4454f86d7c5a9`.
Browser validation covers static native renders, with native interactions tested
separately. Final `rebuild_check` passes **compilation**, **1912×1346 native
startup drawing**, and **394 mechanics entries**. The initial mechanics-schema
failure was corrected by storing each recovered setting as a scalar entry.


## Set from Variable source catalogue · 2026-11-11

Implemented the 16 source groups visible in `attachments/picture-2.png`, preserving their order with contextual state/environment groups and String-only Combine Text. Detailed evidence, parameter model, native/Dart behavior and unverified scope: `evidence/variable-sources/README.md`. The visible title now follows the supplied screenshot, **Set from Variable**; the earlier recovered **Set Variable** string remains historical original-program evidence, not the current visible title. The earlier horizontal 260–800px interpretation is superseded by the fresh vertical-resize correction at the top of this document. A viewport-bounded explicit height fixes unreachable source rows; parameter input widths reserve space for variable menus to prevent expansion feedback.

# Widget editor: completed Deep reads (2026-11-11)

This pass supersedes the screenshot-only provenance of the editor correction below.
It completed **14 separately awaited `native_function_pseudocode` reads**: the
original main executable's channel handler and 13 Dart application functions.
All requests returned before the next read. Full results, original byte slices,
hashes, reference traces, annotated assembly and independent Ghidra C are retained
in [evidence/editor-deep](evidence/editor-deep).

## Original and reference trail

`core_target_open` opened `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`,
SHA256 `edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
`native_strings_find` found `setUnifiedTitleBar` at **0x10099fb00**;
`native_xrefs_list` followed **0x100006070** into **0x100005cb8**. Its completed
pseudocode handles `setUnifiedTitleBar`, `titleBarDoubleClick` and `setInterfaceScale`.
This is the native adapter, not widget editor logic.

The Dart app is `/Applications/FlutterFlow.app/Contents/Frameworks/App.framework/Versions/A/App`,
SHA256 `f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
Fresh `native_strings_find` results include **Set from Variable 0x3cac430**,
**Widget Tree 0x41e9810**, **setLockWidgetTreeScroll 0x42327e0**, **Set Variable
0x428f8a0**, and the allow/prevent-scroll messages at **0x41726d0 / 0x42f66f0**.
Craft's native string/code reference index returns zero for these Dart pool objects.
The matching current Dart 3.13 snapshot name table and resolved PP loads provide
the links: the scroll messages are loaded at **0x14aac70 / 0x14aac7c** from
**PP+0x13e298 / PP+0x13e2a0** inside tree build; `Set Variable` is loaded at
**0x1c5c670** from **PP+0x124fd8** inside `showSetVariableDialog`.
`functions/manifest.json` records these loads and the original function boundaries.
Each exact byte slice was opened at its original ARM64 entry before the Craft read.

| Original function | ARM64 entry | Completed Craft evidence |
| --- | --- | --- |
| Main window method-channel handler | 0x100005cb8 | ev_12e807f8bbe530adb24f063cdccbbd1bd193a7f33509a32a32ea100fab6fc329 |
| _WidgetTreeState.build | 0x14aa1d4 | ev_e9324c1594dec75c2caa1c283a27c9f456e3ae601ce0881af76a4960f169d7bb |
| Stacked-view toggle callback | 0x14ad788 | ev_e2aedb241c8863d9e5a92a5f23f5280b9ed412ca8b90a239194b1778ca11e220 |
| Scroll-lock toggle callback | 0x14ad87c | ev_10633640dfef1479097eefc2dc79e95044b78c1abdf143332fb97692ea16e2a2 |
| WidgetTreeItemWidgetState.get_indent | 0x1c2cac4 | ev_220e64281f0ab819bf6a6ac5f37772964891e05b05ce563f6a08b5e9f99ecb58 |
| _WidgetTreeItemContentWidgetState.get_indent | 0x1c304b8 | ev_912d5f316b24677e9808d1a60b8be4098f4c98a7d6084269c47b84b5c5bb19dc |
| canAddChildFromTree | 0x1c2c988 | ev_fb7e9e1c76f4b38ffcfede967c9f8a3a5633245cde3e92243bbd4cd317c7fc26 |
| WidgetTreeItemWidgetState.wrapInDraggable | 0x1c2c110 | ev_4882c10840456150613f77e0b92b703b8a6769e2d2a04d405e3310510e687e55 |
| isValidVariableOption | 0x492e60 | ev_53f42fbc05a963ec5fc6b9f765da0b732e80833725b1f88e820b13d4528e6e39 |
| showSetVariableDialog | 0x1c5c2d4 | ev_4546682f87e7c3b703edb2a31e0424d66323367a54e217944722169e778c2f17 |
| _panelLeftEdge | 0x1c5caa0 | ev_3b683b1bd779dbbe32476955b010ab6633f7e1b5a2f246a697721e5e11285499 |
| _VariableDialogResizeBarState._resize | 0x20e85d0 | ev_775081ac5db727e310a175c25bb95a44d84d06cbb1335020b2effb0c627ae1c0 |
| _ElementsPanelSectionState grid callback | 0x14b8fc0 | ev_64ca4f35d4c04a20ed51459a2ab374a93fac7e8d9b939a94076bc90c1353bddb |
| _ElementsPanelSectionState grid layout | 0x14b9900 | ev_47ebcb7bc438a8c89f81acd624b7fe8428d245d48550e4a0f9401ed5a829efa6 |

## Recovered rules consumed by the build

- **Tree indentation:** `indent = depth * 10.0`, directly encoded by both
  `get_indent` functions. `left.rs` uses this for rows and guide lines, replacing
  its estimated 16-pixel depth step. The local base offset of 8 pixels is an adapter.
- **Scroll lock:** callback **0x14ad87c** negates the current Boolean, writes it to
  the process preference, calls `updateUserInfo`, notifies the project and rebuilds.
  The analytics prefix is `lock_widget_tree_scroll_position_`. The build exposes
  the original allow/prevent-scroll tips, persists the Boolean in egui memory,
  cancels a pending reveal when enabled and does not request tree scrolling on a
  canvas selection while locked. Selection and ancestor expansion still work.
  Local persistence replaces the original signed-in user preference service.
- **Filtered tree:** tree build's PP+0x13e290 text explicitly states `Drag and drop
  is disabled when searching for widgets.` The build now disables both starting
  a tree drag and accepting any drop while its search is nonempty. Clicking
  matching rows remains available. The same original text specifies orange child
  insertion and purple sibling insertion; the local indicators now follow that
  distinction. Their precise hex colors and geometric before/inside/after zones
  remain reconstruction choices. Original hold-to-switch timing is not recovered.
- **Variable dialog:** `showSetVariableDialog` defaults its title to **Set Variable**.
  The property control keeps the original **Set from Variable** tooltip; its
  opened selector uses the recovered dialog title. `_resize` computes
  `height = min(max(startHeight + direction * (pointerY - startY), 260), maxHeight ?? 800)`. The original earlier width/axis interpretation was corrected on 12 November 2026.
  PP+0xee900 is IEEE754 `0x4070400000000000` (**260.0**), and PP+0x81298 is
  `0x4089000000000000` (**800.0**). It skips unchanged width and skips an anchored
  update if `max(0, startOffset + startY - pointerY) <= 0`. The build now permits
  vertical selector resizing with those **260 / 800** limits; the earlier horizontal implementation was corrected on 12 November 2026. The initial
  270-pixel width, egui corner handle and viewport positioning are adapter choices;
  the original left-anchor positioning is documented rather than claimed reproduced.
- **Palette grid:** current **0x14b9900** computes at least **3** columns from
  integer division of available width by **90 or 100**, selected by its sizing flag
  (tagged constants 0xb4 and 0xc8). It uses **6 or 8** pixels for both gaps.
  In the 6-pixel mode, a configured aspect of **1.0** is replaced by **1.15**
  (PP+0x20510, `0x3ff2666666666666`); otherwise it retains the configured aspect.
  The docked reconstruction continues to consume the verified **90 / 6 / 1.15**
  branch through `palette_columns`, `PALETTE_GRID_GAP` and `PALETTE_TILE_ASPECT`.
  Mapping the original sizing flag to every original workspace mode remains unknown.

## Additional observations and limits

`isValidVariableOption` accepts an option when `isVariableValid(...)` is true **or**
`hasOperationOptions(...)` is true; the latter checks whether the allowed-operation
list is nonempty. Thus the complete original picker supports transforming options,
beyond this build's direct scalar type filter. That filter is not described as a
recovered full validation algorithm. Queries, lists and transformations remain
outside this change. `canAddChildFromTree` requires a resolved widget class, an
accepted status, a child capacity other than `none`, and node editability checks;
the local model implements its available child-capacity and hierarchy checks.
The original's project permissions/status adapters remain unimplemented.

The Craft bridge reports `deep_engine_unavailable` and supplies approximate
register-level pseudocode. Independent Ghidra **12.2** imports completed all **13**
Dart functions; `ghidra.log` and `ghidra-palette.log` contain completion markers.
Ghidra sometimes follows non-returning Dart error stubs past a function boundary
or misidentifies floating returns; exact numeric claims above are cross-checked
against the recorded ARM64 instructions and PP values. Complete original parity
is not claimed.

## Validation of this Deep pass

`cargo build` succeeds with 18 existing warnings. The full Rust/egui suite passes
**187 tests**, with **one existing clipboard test ignored**. Pointer tests cover
selecting and moving the same node across canvas/tree, search-blocked drag and
drop, scroll-lock toggling, cancellation of stale scroll requests and serialized
preference restoration. Existing property-menu tests still bind, render, save,
export and remove variables successfully.

Generated **14 fresh native egui CPU renders** at **1100 / 1600** pixels, including
locked and filtered trees, selected/bound properties, the variable selector and
palette states. Chrome **157.0.8103.39** opened the new gallery with **zero script
errors and failed requests**. Browser screenshots at both widths were saved in
`evidence/editor-deep/browser`; the final browser gallery and full-size selector
and search images were visually inspected. Evidence:
`ev_0b287f0a561385558e4fc11afd3fcb95eb2fa0cc84b3b9b8d427ce28757d35a8`,
`ev_8b28217359352cf50d6ba5238f1f6fe37398cdd0d7ee72f0838ae2a4b7afdd3b`.
This is browser review of native render artifacts; live browser execution of
the native editor and complete original visual parity are not claimed.

Final `rebuild_check` passes **compilation**, **native startup drawing at 1912×1346**,
and the mechanics sheet's **367 entries**. Existing unknowns about exhaustive
visual parity and all theme/device constants remain open.

## Widget editor correction (2026-11-11)

Canvas input now hit-tests the deepest visible widget from one click-and-drag surface. A canvas selection reveals Widget Tree, expands its ancestors, clears its filter and scrolls to the selected row. Existing widgets can be reordered on the canvas, moved between canvas and tree, and inserted before/inside/after a tree row; their own descendants remain invalid destinations. This change follows the supplied editor images and layout semantics, without claiming newly decompiled original functions.

Historical label-only check (superseded by the constructor-list catalogue correction above): 81 labels were checked against the original 7.2.41 string table; their indices remain in `evidence/editor-widget-fix/catalog-reference.json`. That check did not establish palette membership. `ConditionalBuilder` replaces the inserted-space label. Reconstruction-only category headings `Media & Maps` and `Chat & AI` were removed, keeping their widgets under Base Elements.

Property labels expose the orange Set from Variable control from the official reference image. Typed scalar sources are Page Parameters, Page State, App State, Constants and public Environment Values. Bindings preserve literal fallbacks, persist with the project, resolve in native editor/Preview, and generate typed Dart expressions, including common size wrappers for layout widgets. The selector does not claim all original query/transform features. See `evidence/editor-widget-fix/README.md` for sources and validation limits.

# AI chat Deep verification — 11 November 2026

The installed original is now **FlutterFlow Studio 7.2.41**. The previous screenshot-only chat section is superseded by this pass. The build uses the recovered sets and constants in `src/ai_chat_rules.json` and the rules in `src/ai_tool_groups.rs`.

## Original and completed reads

Opened the main program with `core_target_open`: `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256 `edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`. `native_strings_find` finds `flutter.ff_agent_window_frame` at **0x10099fa80**; `native_xrefs_list` follows **0x100008cec** to callback **0x100008b7c**, read with `native_function_pseudocode` (evidence `ev_b3416ba32ecb2d8b73957367c481794dbe0018ad8e5f242e52691dd83dd45115`). This is the detached-window adapter, not the transcript grouping logic.

Opened the bundled Dart program `/Applications/FlutterFlow.app/Contents/Frameworks/App.framework/Versions/A/App`, SHA-256 `f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`. Its ARM64 slice SHA-256 is `1ca2c727b13338b1439eddc446d878846147910e62e80abfbdeddfc8fa801e20`. Fresh native string searches find `AgentToolGroupTile` **0x3d835d0**, `agent_tool_groups.dart` **0x431b540**, `groupTranscriptRows` **0x3e173a0**, `_groupBurst` **0x4424f20**, and `Ran ` **0x3de91c0**. Native string xrefs return zero for these Dart objects; that absence is recorded, not treated as a missing function. The fresh Dart 3.13 snapshot name table and resolved object-pool loads supply the next links. `native_xrefs_list` on the exact group-rows slice confirms calls at **0x16fc058 / 0x16fc13c** to **0x16fc180** (evidence `ev_4bb1f723d639ddf171725183f5200b53f350da1a36019a480a467178149705e1`).

Every function below was opened as its byte-identical ARM64 slice at its original address and read with **a separately awaited `native_function_pseudocode` call**. Craft whole-snapshot function discovery omits these app functions. Its Ghidra bridge failed to start and returned approximate register-level pseudocode. A separate **Ghidra 12.2 / Java 25** whole-program import successfully decompiled all **29** functions; `ghidra.log` has their completion markers. Raw bytes, hashes, annotated ARM64, Ghidra C, complete Craft results and the extraction scripts are retained in [evidence/ai-chat-deep](evidence/ai-chat-deep).

An initial attempt used the prior 7.2.34 address table against the updated binary. The mismatch was detected before any mechanics were implemented. Those outputs are explicitly discarded under `discarded-stale-addresses/`; none of their interpretations is used here.

| Function | 7.2.41 ARM64 entry | Completed Craft read |
| --- | --- | --- |
| groupTranscriptRows | **0x16fbea4** | `ev_05f88dee9c4bc9b8c0a9d9fd467ab38d8fab632357845bdf2ff2e5388ba1a418` |
| _groupBurst | **0x16fc180** | `ev_b2e162209619da39ccbd7c185ec7f074ea1e082cde3c7c1bd8f085bae7c2b50c` |
| _canFold | **0x16fc834** | `ev_586aa954bd90658639b493bb3ca0a82465829c1f4c7caf3935b736cf5076d919` |
| _subjectOf | **0x16fc8f0** | `ev_b13049146d07bb8cff66922d6540b3efa8b033bbe76365a4e588299f854937ff` |
| _isProjectMutation | **0x16fcac8** | `ev_44f89f9fd48ff607a78a1e9a0ded731c89262e6dec9bc4c86f886af903256961` |
| _isInspectionTool | **0x16fcb38** | `ev_a108d5111adf7ca9770501df667c864af92787e5f4d6cfe2744c484a1512f695` |
| _isLifecycleTool | **0x16fcbb4** | `ev_3a53a2733daa5420de5c7dd2b49e151d3b740849be809d7a2cfa64bec31d5cef` |
| _mcpTool | **0x16fcc74** | `ev_fa68a0293541b04a40b2506148c9e5f664300c7f7d0a5f6f9218d668052fff9f` |
| _isMcpInspection | **0x16fcd70** | `ev_20cec38eae4c1b48cbd3bd6df4c299498068bce7de9e380f98ae6c410c79e371` |
| _isHarnessLifecycle | **0x16fcdb4** | `ev_e499d1b245e1abd0c801a67f901f1c662261fe0d53868110bf956828e9e48214` |
| _screenOf | **0x16fcdf8** | `ev_afc17fff1aa5533364ec829cf29b3a369f7e4b1618106810fe02db8cb19241d4` |
| get_summary | **0x25000e8** | `ev_036c6957cf1482bdc8a5aa27c596332d216ab30ee00f68fd4ed632aad035d233` |
| get_failures | **0x25003f4** | `ev_e665f836e7a6221cbedba74582e04489c53544f33e5424fcb5d4e5b0fefe1b97` |
| _filePhrase | **0x250049c** | `ev_2ed7164efb62f034f09de671a15f67f141aa799ff590cf21f75261cd35b84f32` |
| _shortPath | **0x2500824** | `ev_70d5503452704633bee9da2f9efee07df8c64c69798c20a572573616221c13d4` |
| _screenPhrase | **0x2500948** | `ev_2b74c499b996ba8cca73436ac91abcd12e90cbc7f416762f82ac78dedea81eed` |
| _lifecyclePhrase | **0x25010f0** | `ev_859ebca268178315b383ae7d3748fd70fc28dbbc811636223efaa816c5d945b8` |
| _commonLeadingWords | **0x2501828** | `ev_5447d8dd31578fbc027785b1b4c36049f1bfe8294de7e7f0dd9088bf689e830f` |
| _commandPhrase | **0x2501b48** | `ev_9cb1ee8fc7635ab8b4f978ea7d1c049ac1cc4f4a7e6aff5fcc87cce5887bf379` |
| _explorationPhrase | **0x2501c70** | `ev_f25fcbd8b169592dab04e40a2fb52a25df63ae38e779e8dde61f6686a46d1a13` |
| AgentToolGroupTile::group-tile | **0x24ffe08** | `ev_0cb787ad533c16caf4c4584219def5a211b83fc695d4e27bb609210b9266ecfb` |
| AgentToolGroupTile::group-details | **0x25026fc** | `ev_398e333f23ba46baeb3b6b6835d45fd8d6c360d01d9695e8a39db949e03102a6` |
| get_key | **0x16fa4cc** | `ev_8641b7d42a357e282347e7c85247d09c2fce663919de2bc2ee7a6ce019b947fb` |
| _pathOf | **0x16fd720** | `ev_8de81aefbbe5a7b72fe8b6d4bb0bfb5d6497e2cbb052b530cde34ac2381a386f` |
| _trimmed | **0x16fd598** | `ev_07a55efaa51069dc44351319ca213058cc61a28eec69b361ba3757a1b4bd1a47` |
| _anon_closure | **0x2501ac0** | `ev_7880cea532c8718ee9799c34f2425730ed88786c98ef833e62edbecee9fc730d` |
| _anon_closure | **0x3fa128** | `ev_a51d529b47b35411c3341576d8b06256939cff03c9c8725d086f82ee873d044a` |
| _isCanvasScreenshot | **0x16fd8a8** | `ev_08bda91e8a61b1a2488b862e7a792ad96732078596f5ea9782394d31e2152eb2` |
| screenshotScreenName | **0x16fd314** | `ev_5b8903714dbfd7272f1eb80d5b17ab9c40d57040f85eb477f5708f33f7432e6f` |

## Recovered formulas and implemented rules

- **Tool bursts:** `groupTranscriptRows` ends a burst at every non-tool message. `_groupBurst` first gathers edited paths, then classifies each tool by subject and collects all matching subjects in first-occurrence order. Matching tools need not be adjacent within a burst. A group requires **at least 2 calls**; singletons keep their individual tool presentation. Assistant narration and user turns remain boundaries.
- **Subjects:** priority is lifecycle, MCP inspection, screen mutation/screenshot, shell command, general exploration, then file path. A read of a path edited anywhere in the same burst joins that file’s edits; other reads join exploration. Unknown subjects remain singletons. Mutations use the latest uniquely identified screen in the burst.
- **Names:** `_mcpTool` strips `project_`, or splits `mcp__server__tool` and rejoins remaining tool components with `__`. `_isLifecycleTool` accepts prefixes `local_run_`, `lease_`, and suffixes `_list_devices`, `_status`. `_isInspectionTool` accepts prefixes `get_`, `list_`, or `query_nodes`, `search`, `describe`, `open_screen`, `open_tab`. Project mutation means an MCP tool that is neither lifecycle nor inspection.
- **Exact constant sets:** commands = `Bash`, `Run command`; reads = `Read`, `Read file`; edits = `Edit`, `Write`, `Edit file`, `Delete file`, `Move file`; exploration = `Grep`, `Glob`, `LS`, `ToolSearch`, `WebFetch`, `WebSearch`, `Search`, `Fetch`, `TodoWrite`, `Todowrite`, `todowrite`. The collection contents are decoded from PP **0x133978 / 0x1339b0 / 0x1339c0 / 0x1339c8 / 0x1339e0**, preserved in `pool-collections.tsv`. The unmodified analyzer described these sets only as `List`; `expand-pool.patch` exposes their already-parsed backing arrays without changing the target.
- **Arguments:** screen keys are tried in order `screen`, `name`, `target`; path keys are `filePath`, `file_path`, `path`, `file`. Only nonempty trimmed strings qualify. `open_screen` uses those arguments; `screenshot_canvas` reads a trimmed `screen` from its JSON result. Other mutations use the unique nonempty `target` among their edits. Multiple distinct targets do not establish a screen.
- **Command summary:** `Ran N shell command(s)`. The group summary stays past tense. Failed calls add exactly **` (F failed)`**, where **F = count(tool error flag)**; the predicate reads message field **0x67**.
- **Exploration summary:** count searches (`Grep`, `Glob`, `Search`), file reads, directory listings (`LS`), web requests, todo updates, MCP inspections and remaining tools independently. In that order, join nonzero phrases with `, ` and capitalize the first character: e.g. `Searched for 1 pattern, read 2 files`. Todo updates use `updated its todos`.
- **File summary:** split on `/` or `\`, discard empty segments and display the last **2** segments (or the unchanged original if none): `<short path> — N edits, M reads`, omitting zero counts and using singular for one.
- **Screen summary:** `<screen> — <counts>`. The exact mutation map is `edit_widgets→widget`, `edit_actions→action`, `edit_pages→page`, `edit_schema→schema`, `edit_state→state`, `edit_theme→theme`, `edit_custom_code→code`. Each call contributes the nonempty edits-list length, with fallback **1**; screenshots are counted separately. Unknown MCP names are split on underscores.
- **Lifecycle summary:** split tool names on underscores and remove empty words. Find the common leading words while leaving the first tool’s final word. Count identical remaining phrases in insertion order; repeated phrases append **` ×N`**. Capitalize the common prefix and join it to the details with ` — `, e.g. `Local run — start, status ×2`.
- **Group presentation:** original group keys are `toolgroup-<first message id>` and the collapsible tile prefixes that with `run-`. The tile starts **collapsed**, limits the summary to **one line with ellipsis**, and applies left/top padding **14 / 6**. Those padding and grouping constants are consumed by the rebuilt UI. Opening a group displays each retained tool entry.

## Adapter boundaries

Provider shell names such as `command_execution`, `exec_command` and `run_shell_command` are normalized to original `Bash`; this is the rebuild’s protocol adapter. `ToolState::Failed` supplies the original error flag. The local model has no attachment list, so `_canFold` media exceptions are not represented; unfinished calls with empty output remain singletons. The original excludes `Agent` delegation tools from folding, which is preserved.

The local UI retains its screenshot-derived **33-pixel row height**, colors, icon mapping and **320-pixel detail scroll cap**. Those are adapter values, not recovered original constants. Expansion is retained by the first transcript index, rather than the original ID string. Group ordering, minimum size, categories, summaries, counters, path shortening and padding use the original rules. Complete provider transport, attachments and exact FlutterFlow visual parity remain unverified. Ghidra occasionally follows non-returning Dart error stubs into adjacent code; interpretation stays within the snapshot’s recorded function boundaries.

## Validation

The final `cargo build` succeeds with 18 existing warnings. `cargo test` passes **178 tests**, with **one existing clipboard test ignored**. Tests replay protocol lifecycles, verify first-occurrence grouping, edited-path lookahead, singleton handling, screen and lifecycle summaries, failure counts, and actual egui expand/collapse clicks.

Generated **18 fresh native renders** across **433 / 1100 / 1600** pixels, including collapsed, expanded, running, failed, docked and subject-grouped states. Chrome **157** loaded the supplied-reference comparison and the full-size detail review with **zero page errors or failed requests**. The first desktop browser review exposed an expanded header scrolled out of view at1100×700. Auto-follow now pauses while a group is open, and a real120-frame egui regression checks that the collapse control remains visible. Final browser screenshot captures were visually inspected; evidence `ev_897e4b73bac038573d148c1d3ab582b5ab2a069766308ed3cc40beb45483996e`, `ev_4785051283a153906143670375ff7606b5eb251e756e6b99da561347511c64d5` and final desktop capture `ev_d445bba4c3416804d20f279c790936e208e8184c73c24ef3d63fd9ae5ae70600`. Final `rebuild_check` passes compilation, native startup drawing at1532×1346 and all360mechanics. Its first mechanics-format failure (an unsupported array value for padding) was corrected to two scalar entries and rechecked successfully. This is browser review of native render artifacts; live interactive browser execution and authenticated agent services are not claimed.

---

# Builder panel rules from completed function reads — 11 November 2026

Opened the installed original main program with `core_target_open`, searched
names, settings and messages with `native_strings_find`, followed references,
and completed **11 individually awaited `native_function_pseudocode` reads**.
Ten reads cover the current Widget Palette, File Explorer and Search panels.
One covers the main executable's window restoration callback.

## Original programs and reference trail

The main executable is `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`,
SHA-256 `3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
Its string `flutter.ff_agent_window_frame` at **0x1009991f0** references
**0x100008cac** inside the callback **0x100008b3c**. Its completed pseudocode
reads the saved frame, parses four values, checks intersection with available
screens, and restores a usable frame. This confirms the existing native window
adapter. String/reference/read evidence is `ev_facc84950def20d2f8d70ef631370f4c3389f6fa8c04ee56eaa9051b659a177c`,
`ev_66a8a7a0304f800df27a80e44986b5eb35221be3f8d050078f8ceba2389acfe2`,
and `ev_851a71f88022ec53d07af0594ae550e66713b82144820f4cd1b798652e813bf6`.

Editor logic is in `/Applications/FlutterFlow.app/Contents/Frameworks/App.framework/Versions/A/App`,
SHA-256 `803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`.
Fresh string searches locate `WidgetPalette` at **0x3db0030**, `File Explorer`
at **0x4356d70**, `Find anything in your project` at **0x3dbf580**, and the
settings names `legacyInitiallyExpanded` and `leafInitiallyExpanded` at
**0x3e75240 / 0x3f4e7f0**. These are data addresses. The ordinary string
reference query returns zero for the Dart snapshot. Evidence is
`ev_2399e5291ef4b0762e1226d86c394291a77738a91be2b95335ccd7f14f576d05`,
`ev_a74fad63ef3f6266051949effe395fcc114317ac184732ee35e314f43898321f`,
and `ev_f3f663c064020ea4b8dc9ef07ed036fdea84e447ebf4f0beba01e01809853ea6`.

The matching Dart 3.13 snapshot name table resolves the application function
entries. Object-pool loads connect `_restingState` **0x1d4535c** to the message
at PP **0x124040**, `_noMatches` to PP **0x124028 / 0x124030 / 0x124038**, and
the section constructor to `initiallyExpanded` / `templateView` at PP
**0x16fe60 / 0x16fe68**. The grid layout calls the truncating division helper
**0x2d30964** at **0x1445198 / 0x1445324**, also confirmed by
`native_xrefs_list`, evidence `ev_7c7092238b27ef2d4fb68575aba4cc15c3e33beff4a80e10f8803e49ac769cb2`.

Exact installed ARM64 bytes, original addresses, hashes, named assembly,
resolved pool loads and all complete tool responses are retained in
[evidence/builder-panels-deep](evidence/builder-panels-deep).
`functions/manifest.json` records function boundaries. Craft reads these
byte-identical slices at their original virtual addresses because its whole
snapshot discovery omits the application functions. One initial slice-open
request failed because the extraction path was incorrect. The path was
corrected and that read was repeated successfully.

## Recovered values and build rules

| Function entry | Recovered rule | Applied behavior |
| --- | --- | --- |
| `_ElementsPanelSectionState` layout closure **0x1445118** | Ordinary tiles use `max(3, trunc(W / (flag ? 100 : 90)))` columns. Tagged constants **0xb4 / 0xc8** represent 90 / 100. Modern spacing is **6** in both axes, classic spacing is **8**. Modern default aspect ratio **1.0** becomes **1.15**, raw PP **0x204f8 = 0x3ff2666666666666**. Explicit ratios pass through. | The docked ordinary palette uses the false sizing-flag branch, adaptive columns, 6-pixel spacing, and height `tile_width / 1.15`. The choice of false for the docked adapter remains an inference about the caller. |
| `_Double::op_div` **0x2d30964** | Divide, then **FCVTZS** truncates towards zero before Smi tagging. | Positive finite panel widths use floor division. |
| `ElementsPanelSection::ctor` **0x1ee3c40** | `initiallyExpanded` defaults to **true**. `templateView` defaults to **false**. | Existing ordinary palette sections open initially. |
| `_ElementsPanelSectionState` section closure **0x14447d8** | Chooses template / ordinary section content and the layout closure. Template layout uses `max(1, trunc(W / 250))` and **8** spacing. | Ordinary widget layout is updated. Template presentation retains its existing local list adapter. |
| `_ModernPaletteTile::build` **0x27c60f4** | Corner radius **8**, ordinary/emphasized border widths **1.0 / 1.5**, centered grid labels with ellipsis and one line. List labels use ellipsis. | Reuses the original radius and emphasized width, with local hover driving emphasis. Icon size and exact theme colors retain their visual adapter values. |
| `_SearchPageState::_restingState` **0x1d4535c** | Description `Search by name to see everywhere it is used.`, centered text, maximum description width **220**, outer **24** padding. | The description wraps dynamically in a centered 220-pixel maximum box. |
| `_SearchPageState::_noMatches` **0x1d451d0** | Full selection gives `No matches for “<query>”.`, partial selection gives `No matches for “<query>” in the selected categories.` Centered with **24** padding. The original full selection contains **5** categories. | Empty results now display the original messages, retaining the entered query's case. Full selection is adapted to the rebuild's existing four categories. |
| `_PageSelectorState::setCollapsed` **0x1e4a468**, `collapsed` **0x1e4a84c** | Ordinary rows derive collapse from expanded-folder membership. Pinned rows use separate pin-expansion storage and invert expanded state. | Existing ordinary folder toggling is retained. The pinned-row storage path remains outside this panel adapter. |
| `_PageSelectorState::_buildTreeRow` **0x1e4bc3c** | Distinguishes folder/widget/custom-code leaves, recursively builds children, uses stable row keys, and opens navigation targets through `_openToken`. | Confirms the explorer's separate page, component and code targets. Exact original folder-token persistence remains unverified. |

Completed Craft read evidence, in table order where applicable, is
`ev_ff5a9cd8eb8e0bcc2f7552a2ef9f5427c02bade5b72d86c6a422f7a71899250f`,
`ev_a2c352ba8a30a5468fd366463711787e2c52a49f04336717433a6ec3d8097f2a`,
`ev_5e4d0f05e091c915afe45e3292b2f6843c041023a39976bf7e0a6fcea4444273`,
`ev_6fc11f665e5389c0b5bd2bcf50ad5a5ea5aae751a3d27b4684f84360d0455aca`,
`ev_7322f90e325ce9c777e71d0939be610cb19dc6b59ec831fca66801783834b022`,
`ev_9b9b1f2e7774d8a153e741427af6a36954532fa9eac6f9f8b815ef322ffc7470`,
`ev_7b7fa1ed02cfdfd9e3ee28de7e3445ba527000f7d27ed18b6721e3122a334de5`,
`ev_5c3eadf36bb553bd5ce1113cb4686505482af7389b0cf58da26c31a754f06527`,
`ev_c8caf9e87b19f4f81a2687617e8f47ea54d7fb846eb2c21b789d7b628b7a8588`,
and `ev_19d9c381169d9c8afe00bc71d7deb5531581eb121ac6cb6bcc970eac4c35e66e`.

## Decompiler coverage and remaining limits

Craft's main read reached its existing four-second Ghidra timeout. Its slice
bridge failed to start. The returned Craft pseudo-C uses the approximate
register lifter and loses some floating-point conditions and register moves.
Independent **Ghidra 12.2 / Java 25** whole-program imports successfully
decompiled all **11 functions**, with completion markers in `ghidra.log` and
`main-ghidra.log`. Their C output corroborates the original ARM64 instructions
and resolved pool values. Ghidra sometimes follows error paths into adjacent
code. Interpretation above stays inside the recorded snapshot boundaries.

The current reconstruction continues to use its four search categories,
substring matching, local template list, folder persistence and visual theme
adapter. Full original search indexing, pinned folders, template grids, exact
typography and complete visual parity remain unverified. The false sizing-flag
choice and hover-to-emphasis mapping are explicit adapter decisions.

## Validation of the updated panel build

Final `cargo build` succeeds with **18 existing warnings**. `cargo test`
passes **172 tests**, with **one existing clipboard test ignored**. The new
regression check covers grid breakpoints, both no-match messages through the
editor entry point and their on-screen bounds. The first browser close-up
exposed double-applied horizontal text alignment. That clipping was fixed,
the bounds assertion added, and compilation, tests and all renders repeated.

Chrome **157** opened **24 fresh egui renders** at **1100 / 1600** widths with
zero page errors or failed requests. Final gallery and full-size panel detail
captures were visually reviewed. Evidence is
`ev_a082065a422f3d890b06b36c1e21a64abe84b34c8bdfe06b32daa47a4aab8730`
and `ev_2c184a8aeb2b33a21ca55838e35eb2956b533c7cd87949e43b37e947d0e2e27d`.
Browser coverage is static native rendering. Interactive behavior is covered
by the Rust/egui tests. Exact original visual parity remains unverified.
Final `rebuild_check` passes compilation, native startup drawing at
**1387 × 972**, and the mechanics sheet with **350 values**.

# Storyboard painter rules from completed function reads — 11 November 2026

This pass opened the original main program with `core_target_open`, searched
names, settings and messages with `native_strings_find`, followed references,
and completed **nine separately awaited `native_function_pseudocode` reads**.
The initial main-program read timed out after 300 seconds; its retry completed.
The exact responses, including the timeout, are retained in
[evidence/storyboard-painter-deep/craft-trace.json](evidence/storyboard-painter-deep/craft-trace.json).
Nine independent whole-program Ghidra 12.2 decompilations also completed.

The main program is `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`,
SHA-256 `3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
Its strings include MainFlutterWindow at **0x100826c90**, window appearance/state
channels at **0x1009990d0 / 0x1009990f0**, AppleActionOnDoubleClick at
**0x100999250** and setInterfaceScale at **0x100999290**.
`native_xrefs_list` follows the latter to **0x1000064b4** inside the completed
handler read **0x100005c78**. It confirms the already implemented **1.0** fallback
when the scale argument is absent or cannot be cast to a Swift Double, followed
by main-queue dispatch. String/reference evidence:
`ev_cc4d33f226771f6b677a47abf118287893d63cea9588d277183c44a8bc23c27b`,
`ev_40d669950c5e1b8f6bcc761091ddd4f64e952ac8034d4ab2800856547f372d69`.

Storyboard logic lives in the separately opened original
`/Applications/FlutterFlow.app/Contents/Frameworks/App.framework/Versions/A/App`,
SHA-256 `803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`.
Fresh searches find `_StoryboardMiniMap` at **0x3c86760**, `_dashPath` at
**0x3e02ee0**, `dashLength` at **0x4045730**, Show Navigation at **0x3f84d10**
and No pages yet at **0x41ca2f0**. Evidence:
`ev_51da6f228f944b274db6e70f9911b7dc6abb57be0ac3bfdbc88fa6e645d94a53`.
Direct string references are empty for this Dart AOT snapshot; this is a tool
limitation, not evidence of absent logic. The snapshot function-name/boundary
table and resolved object-pool loads provide the remaining trail. Extraction
checks that the ARM64 programs exactly match the installed originals, then
retains each function's original virtual address, bytes, hash and instructions
in [functions/manifest.json](evidence/storyboard-painter-deep/functions/manifest.json).
Craft reads those byte-identical function slices because its built-in whole
snapshot function discovery does not identify these application functions.

The direct calls are independently visible in fresh `native_xrefs_list`:
paint **0x1113eb4 / 0x1114110** → `_paintPolyline` **0x1115548**;
`_paintPolyline` **0x11155f8** → `_orthogonalPath` **0x1115ad4**;
its **0x1115618** call → `_dashPath` **0x1114e7c** has no named dash override.
Reference evidence: `ev_ace0360433d354d389eb943370e77215aecda39f12d38fca8cfcab2e951b0219`,
`ev_0ba67e1dcb0a9199a490d406b9858e7ec9884068ff31de693a7b4d2f3ef919a7`.

| Original function entry | Recovered rule | Build behavior |
| --- | --- | --- |
| `_StoryboardEdgePainter::paint` **0x1113a9c** | Width is **3.0** for the highlighted tier and **2.5** for other tiers, selected at **0x1113e28..0x1113e40**. World route points are transformed to view coordinates before drawing. | Normal/faded connections use 2.5 view pixels; page or arrow highlighting uses 3.0 view pixels. This replaces zoom-dependent width and the estimated 3.5 active-arrow width. |
| `_paintPolyline` **0x1115548** | Rounded stroke joins/caps; calls the path builder and optionally its dash conversion. | Rounded egui polylines retain the same view-space parameter units. |
| `_orthogonalPath` **0x1115ad4** | **r = min(12, min(length(incoming), length(outgoing)) / 2)**. At **0x1115c58..0x1115c5c**, **r >= 1** uses a quadratic corner, otherwise line directly to the corner. Controls are the corner itself, with endpoints displaced by r along normalized segment directions. | Radius is capped at 12 view pixels independently of zoom. Small/duplicate segments preserve their straight vertices. The egui adapter samples each quadratic in eight steps. |
| `_dashPath` **0x1114e7c** | Default `dashLength` is **9.0** at **0x1114ec4**. Per path contour, begin at distance 0, alternate drawing/skipping equal intervals, and clip the last interval to the path length. | Existing dashed connection kinds use **9 px on / 9 px off** in screen distance, replacing 8/6. |
| `_LegendLinePainter::paint` **0x1127dd4** | Dashed legend segments use **9 px on / 9 px off**, clipped to the line width. | The second legend dash now starts at 18 px, replacing the estimated 17 px. |
| `_paintArrowHead` **0x1115204** | Normalize the last segment; zero-length direction falls back to **(1,0)**. The perpendicular half-width is **5.4**, raw IEEE-754 **0x4015999999999999**, loaded through PP **0x16d7e8** at **0x1115394**. A separate boxed Double at PP **0x11cd90** controls the longitudinal displacement. | The perpendicular half-width now uses 5.4 view pixels and zero-length direction uses (1,0). The boxed longitudinal displacement is unresolved; its existing local approximation is retained. Full arrowhead geometry is not registered as recovered. |
| `_StoryboardMiniMap::build` **0x27bdecc**, layout closure **0x27bdfe4** | The layout loads `Size(190.0, 132.0)` at **0x27be4e8**, PP **0x121dd0**. | The existing 190 × 132 footprint is now backed by a shared verified constant. Position, projection and colors remain the current visual adapter. |

Completed read evidence, in addition to main handler
`ev_d9b70b8366fabfc8f41c8a0324c811ceebc67983334e1d387337fc6ef1eca772`:

- paint: `ev_e85a5673f792ef197412228599344f33fde099c036a62a4bee26d2514d4328aa`;
- polyline: `ev_4df1c9ecf55789f6e182b2cbe25e5440638ce4f904b39d2cdb084936a68b9d3a`;
- orthogonal path: `ev_87e12186602945bf3febe33b1b47a087b3640b26e7b7d5e3bb08fcb77df93175`;
- dashes: `ev_c7a50e3f7e59f1a933a973770bc3b5c0750e5bb1de9ea2e56b14da779ae4515f`;
- legend: `ev_64cddc957553dc62e5fc2852d3df675a8b5ff1088d6314ed5a78e4e6ddb95ef6`;
- arrowhead: `ev_e6b6793c9241ebcdfd5b67478551b9893a2e01118f5f44bdd3b4736d05547e69`;
- miniature build/layout: `ev_1078e6e5b0fc3cbc05757b6c5ff036ffca492aa6f1881dee8090dcffb51548dc`, `ev_286b51966de41bb7f595775321a38a6fe9dda16358f1b11ceff18bcfebf1034f`.

Craft's Ghidra bridge timed out on the main program and failed to start for
the function slices. Its completed responses therefore use the approximate
register lifter; floating-point conditions and register moves are incomplete.
The successful independent Ghidra outputs and original instructions establish
the values above. The temporary bridge-start timeout was restored to its
original unset value after all reads. Ghidra follows some exception paths past
the function boundary; claims above use only instructions inside the recorded
original boundaries. No claim of exact recovered source code is made.

The build uses these rules in `src/storyboard.rs`. All **19 Storyboard tests** and the full suite of **165 tests pass**, with
**one existing ignored test**. The final compilation succeeds with
**18 existing warnings**. Native UI assertions cover
highlighted/faded stroke widths; geometry checks cover the one-pixel threshold,
12-pixel cap, repeated vertices and finite endpoints. Chrome 157 opened **38 fresh final egui renders** at **1100 / 1600 px**
with zero page errors or failed requests. Both browser gallery captures and
a detailed connection/component/maximum-zoom capture were visually inspected.
This browser coverage is static rendering; native tests exercise the controls.
Final `rebuild_check` passes compilation, native **1691 × 786** startup drawing
and **342 mechanics entries**. Exact results, evidence IDs and final binary,
source and capture-manifest hashes are in
[evidence/storyboard-painter-deep/validation.json](evidence/storyboard-painter-deep/validation.json).

Remaining unknowns include complete router/lane allocation, boxed arrowhead
displacement, shimmer, source marker styling and snapshot scheduling. Card
width, lane spacing, neutral RGB and miniature projection remain approximations.
This pass does not establish complete visual or cloud-service parity.

# Storyboard visual comparison — 11 November 2026

The original reference is `shots/storyboard-reference-comparison/flutterflow-original.jpg`, copied from `/Users/appmonster/Workspace/capt/vocostar_rapport_complet/captures/200_storyboard.jpg`. Its dimensions are 1743 × 901. The current build uses the existing My App sample project. The reference uses VocoStar. Project content, page count and fitted zoom differ.

The comparison identified and corrected these visible differences in `src/storyboard.rs`.

- The Storyboard title and inline solid/dashed connection legend occupy the upper left.
- Search, View, zoom, Fit and Auto-arrange occupy rounded groups at the upper right. Search opens its field. Page and component creation remain available in View. Undo and Redo use the editor's existing history. Their UI regression check exercises arrangement, undo and redo. History replay now clears the current edit snapshot so replay preserves redo.
- The canvas background uses the reference JPEG's dominant RGB value 19, 20, 22. The overview grid retains its visible spacing.
- Connections use neutral grey paths with rounded orthogonal bends. Dialog and bottom-sheet paths use distance-based dashes. Lane spacing and grey RGB remain visual approximations from the capture. Bend radius now follows the decompiled rule above. Recovered selection, fade and overview rules are retained.
- The miniature uses the observed 190 × 132 footprint, violet surface and violet viewport outline. Its viewport is inset before clipping so the border remains visible.
- The Storyboard loads Inter Regular and SemiBold from the original's bundled FontManifest assets. Their use for this panel follows the reference appearance. Material glyph codepoints come from the installed Flutter SDK's icons.dart and match the bundled font hash.

Final validation succeeds with 163 tests passing and one existing ignored test. A parallel run overlapping CPU captures hit two existing AI timing assertions, followed by the isolated full-suite pass. Cargo build succeeds with 18 existing warnings. `rebuild_check` passes compilation, native startup drawing and 334 mechanics entries. Chrome 157 comparison and responsive captures open with zero page errors or failed requests. Full validation records and measurements are in `evidence/storyboard-reference-validation.json`.

`--audit-size 1743x901` renders the actual egui layout at the reference dimensions. The comparison page is `shots/storyboard-reference-comparison/compare.html`, with full-screen, toolbar and miniature views. Native input tests exercise the real controls. Browser coverage reviews static egui renders.

Live original access was refused by CUA with “Computer Use was not approved to use FlutterFlow Studio”. Craft's native UI capture returned “MCP tool call requires approval, but approval policy is never”. The computer-use skill's Orca executable was absent. Current-native visual parity and the original project's complete graph remain unverified.

# Storyboard arrow rules from fresh function reads — 11 November 2026

This pass opened the installed original main program with core_target_open,
searched names, settings and messages with native_strings_find, followed the
references, and awaited **11 completed native_function_pseudocode reads**.
The first main-program request timed out after 300 seconds; the retry completed.
Every returned response, including that failure, is retained in
[evidence/storyboard-edges-deep/craft-trace.json](evidence/storyboard-edges-deep/craft-trace.json).

Craft's Ghidra bridge failed or timed out and its completed reads used the
approximate built-in register lifter. Its output loses register moves, types
and floating-point conditions; it is not treated as exact source code.
**11 independent Ghidra 12.2 decompilations completed successfully**, with
Java 25, against the full original ARM64 programs. Those C outputs, exact
function-sized bytes, original instructions, snapshot names and resolved
object-pool loads establish the rules implemented here. Full logs and
reproducible extraction/decompilation scripts are in the same evidence folder.
The bridge startup timeout was temporarily 3 seconds for the completed reads
and restored to its original unset value afterward.

## Originals and reference trail

The main program is
/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio, SHA-256
3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d.
Fresh searches found MainFlutterWindow at **0x100826c90**, the window appearance
and state channels at **0x1009990d0 / 0x1009990f0**, AppleActionOnDoubleClick
at **0x100999250** and setInterfaceScale at **0x100999290**.
The last string is referenced by instruction **0x1000064b4**, inside the
awaited handler **0x100005c78**. Its fresh independent main-handler.c again
confirms a **1.0** default when the Swift Double argument is absent or its
cast fails, followed by main-queue dispatch. The rebuild already uses this.
Search evidence: ev_a5b2ec326cbd8bca4de895374e7581f9a19fe430a9888c29e948393f5860d726.
Reference evidence: ev_90c1bb9988bddd57723b313dd3aed2048bcbcb4e217bc935e00eb38c12a05651.
Completed handler read: ev_d9b70b8366fabfc8f41c8a0324c811ceebc67983334e1d387337fc6ef1eca772.

Editor logic resides in the bundled App.framework/Versions/A/App, SHA-256
803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4.
Fresh native_strings_find matches include get:routableEdges at **0x3d89510**,
get:visibleEdges at **0x40c9920**, computeStoryboardEdgeScene at **0x4101590**,
storyboardEdgeTierColor at **0x410d300**, focusNeighborhood at **0x429e290**,
Show Navigation at **0x3f84d10** and No pages yet at **0x41ca2f0**.
Evidence: ev_24b2d93e16bbf209abbb74599c8b6b145b6f950f59e5251f0f85e4ca713c1dcc.

Direct string references return zero for the snapshot. This is recorded,
not presented as a recovered code reference. The snapshot function-name and
boundary table resolves the named functions below. Fresh extraction verifies
that the ARM64 slices exactly equal the installed originals (original.json).
The manifest records each function's address, size, bytes hash, PP loads and
direct calls. Controller scene **0x1116028** calls routableEdges at
**0x11162e4**, focusNeighborhood at **0x11164c8**, and the edge-scene builder
at **0x1116510**. The fresh native_xrefs_list result for the extracted original
controller confirms the focus call:
ev_0d6044387b97a720e79c1567b06b85b57079585d03a85941a7e88de7c19e81b2.
The extraction keeps original virtual addresses, without relocation.

## Recovered mechanics now used by the build

| Original function entry | Observed rule | Implementation |
| --- | --- | --- |
| focusNeighborhood **0x1118150**, neighborsOf **0x1118428** | With focus disabled or selection empty, return an empty set. Otherwise F is the union of selected keys and each selected key's immediate incoming sources and outgoing targets. This is one hop, without recursive traversal. | StoryUi.focus_neighborhood builds F from the reconstructed project graph. |
| computeStoryboardEdgeScene **0x11166a8** | At **0x1116950..0x1116984**, an empty F keeps all routes; otherwise a route passes when its source **or** target belongs to F. | Board and side panel use the same neighborhood predicate. A selected A with A→B→C keeps both arrows; an unrelated D→E is filtered out. This supersedes the previous direct-selection-only filter. |
| tierFor **0x111807c** | Enum indices are normal=0, highlighted=1, faded=2 (PP **0x10d470 / 0x10d3d0 / 0x10d478**). With an active edge identity, only that identity is highlighted and every other edge fades. Otherwise no effective selection means normal, and either selected endpoint means highlighted. | An explicitly selected arrow takes precedence over page selection; incoming and outgoing arrows share page selection highlighting when no arrow is active. |
| storyboardEdgeTierColor **0x1115e78** | Normal returns the supplied base color. Highlighted returns the supplied highlight color. Faded uses **alpha = base.alpha × 0.25**, at **0x1115eb4..0x1115efc**. | Replaces the previous estimated 0.2 multiplier. The renderer rounds 8-bit alpha, so opaque base alpha 255 becomes 64. |
| storyboardEdgeHiddenAtOverview **0x1117800** | Highlighted edges always pass. Other tiers can be hidden only when **zoom < 0.25** and **max(maxX−minX, maxY−minY) > 3200** over the path points. The span constant is IEEE-754 **0x40a9000000000000**, PP **0x10d490**. Both comparisons are strict. | At overview zoom, long non-highlighted routes are omitted from drawing and hit testing. Screen path bounds are divided by zoom to obtain world units. Highlighted routes remain visible. |

All ten editor functions were individually opened at exact snapshot boundaries
and read with native_function_pseudocode. In addition to the six mechanics
functions above, the reads cover controller scene **0x1116028**, routableEdges
**0x1118b88**, visibleEdges **0x1118d38** and isPageVisible **0x1118fa8**.
The latter getters filter graph edges against endpoint visibility; routableEdges
also removes destinations represented by hub keys. The rebuild's existing
page/component and navigation-bar representation remains its adapter.

Completed read evidence includes:
- focus: ev_111511cfa4694e09daca4ee2e0606633d1595c05107cbf94f4cfc84745c82180;
- neighbors: ev_73a8fade06d5bf960a008c60d862219a06f3599aa8f205737cba17b6bacd7eda;
- scene: ev_b452170a78a28846975a0f78cdf45183abbed81b50666bf7aa91773cfead9cf1;
- tier: ev_49729de7c5d2b2856c4081214343488a09ab451a8bed5d491287822d6434cdd8;
- color: ev_357b384279faed041fc2fe936c9a2ebeba3d63a4a17c4e66db401cc014886707;
- overview: ev_58534771bc37708d9b387e65460d514771f4361e8f769b13ec4664061c37fdd8.

## Limits and validation

The original scene also considers hovered page/edge identities. The rebuild's
explicit selection is implemented here; matching the original hover behavior,
hub grouping and complete path geometry remains unverified. Base and highlight
RGB values, card dim overlays and Bézier routing remain local rendering choices.
The 3200-unit rule is applied to those local path points, not a claim of exact
original route geometry. The existing Show Navigation behavior is retained;
this pass does not establish its full original controller mapping.

The full build succeeds with 18 existing warnings. **162 tests pass**, with
one existing ignored clipboard test. Native UI tests operate the actual View
and Focus flow controls at 1100×700 and 1600×1000; they verify neighbor routes,
separate-flow removal, 25% fade alpha, active-edge priority and empty selection.
Boundary fixtures cover zoom=0.25, span=3200, longer paths and highlight bypass.
Fourteen fresh native egui renders cover overview, selected, focused, hidden,
active-arrow and long-path states at both sizes. Chrome 157 opened the gallery
with zero errors and zero failed requests; both gallery captures and a direct
focus capture were visually inspected. Browser evidence includes
 ev_920501751dd38206bf6c95f903c551929fa3b4c4618e886fc9c02f236986dbc4
and ev_d04c5ef9e918224088fdc5ff5c3b78957cce2d7d171ed6f78cf230c6ba7266a8.
Browser coverage is static visual output; native interaction is covered by the
UI tests. Full original visual parity remains unverified.

The final rebuild_check passes compilation, native 1667×722 startup drawing
and the mechanics sheet with 329 entries. Its exact result and browser evidence
are in [validation.json](evidence/storyboard-edges-deep/validation.json).

# Storyboard row ordering from fresh function reads — 11 November 2026

This pass opened the installed original main program with `core_target_open`,
searched names, settings and messages with `native_strings_find`, followed
references, and awaited eight separate `native_function_pseudocode` results.
Eight independent whole-program Ghidra 12.2 decompilations also completed.
The complete Craft responses, original byte hashes, resolved object-pool loads,
ARM64 instructions and Ghidra C output are retained in
[evidence/storyboard-layout-deep](evidence/storyboard-layout-deep/).

## Original files and function trace

The original main program is
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
The fresh string search located `MainFlutterWindow` at `0x100826c90`,
`flutterflow/window_appearance` at `0x1009990d0`, `flutterflow/window_state`
at `0x1009990f0`, `AppleActionOnDoubleClick` at `0x100999250` and
`setInterfaceScale` at `0x100999290`.
String evidence is `ev_0cf863be500bf8e88ca672b63d1eb8acab9441ca56a2165e24daa276060f7fd0`.
`native_xrefs_list` followed `setInterfaceScale` to instruction `0x1000064b4`,
inside handler entry `0x100005c78`.
Reference evidence is `ev_40d669950c5e1b8f6bcc761091ddd4f64e952ac8034d4ab2800856547f372d69`.
Its awaited pseudocode result is
`ev_d9b70b8366fabfc8f41c8a0324c811ceebc67983334e1d387337fc6ef1eca772`.
The independent `main-handler.c` confirms that a missing or failed Double
argument cast uses **1.0**, then dispatches the scale update on the main queue.
The existing scale path already uses this default.

The editor is the original bundled
`Contents/Frameworks/App.framework/Versions/A/App`, SHA-256
`803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`.
Fresh string searches found `computeStoryboardLayout` at `0x3d3a7d0`,
`_reduceCrossings@4946413441` at `0x3cfed40`, `depthFirstWalk` at `0x437bb10`,
`Show Navigation` at `0x3f84d10` and `No pages yet` at `0x41ca2f0`.
Evidence is `ev_ecf3c28fb0c713a37003f8f9e0f3610ebe95dbb5a1dec4d3018174d9dbd1b22e`.
The direct string xref query returned zero. Snapshot function boundaries,
object-pool references and the ARM64 call at `0x1ed790c` resolve the actual path
from `computeStoryboardLayout` to `_reduceCrossings`, then its sweep, neighbour,
row-index and comparison closures.

`original.json` records fresh byte-for-byte comparisons of both ARM64 slices
against the installed files. The seven editor functions were extracted with
their exact snapshot bounds and opened at their original ARM64 addresses.
The Craft bridge failed to start Ghidra and returned its approximate register
lifter for each read. It loses some register and floating-point operations.
The independently completed Ghidra C output and original instructions establish
the rules below. Ghidra can extend a function through a Dart error stub, so
interpretation is bounded by the exact snapshot ranges in `functions/manifest.json`.
The bridge startup setting was temporarily three seconds for these calls and
restored to its original unset value after all eight results arrived.

## Recovered mechanics used by Auto-arrange

| Original function entry | Recovered rule | Build use |
| --- | --- | --- |
| `computeStoryboardLayout` **0x1ed6eb8** | Calls crossing reduction at **0x1ed790c** before computing positions. Horizontal gap **160**, vertical gap **120** and column start **−totalHeight / 2** are corroborated again. | Row ordering now runs before the existing recovered spacing and centering formulas. |
| `_reduceCrossings` **0x1ed84e4** | Return for fewer than **2 columns**. Build initial row indices. Sweep ascending columns using earlier neighbours, descending columns using later neighbours, then ascending again. Calls occur at **0x1ed86f0**, **0x1ed8718**, **0x1ed8740**. | Exactly **3 passes**, with directions **forward / backward / forward**. |
| `sweep` **0x1ed875c** | Skip columns with fewer than **2 cards**. Include neighbours in every earlier column on a forward pass and every later column on a backward pass. **score = sum(neighbourRowIndex) / neighbourCount**. With zero eligible neighbours, **score = currentRowIndex**. | Uses f64 means, current row fallback and strict column comparisons. |
| `neighborsOf` **0x1ed9148** | Yield each outgoing edge target, then each incoming edge source. | Both incoming and outgoing navigation contribute. Repeated graph edges contribute once per edge. Same-column and unplaced neighbours are excluded by the sweep filter. |
| score comparator **0x1ed9064** | Compare scores with Double.compareTo, then compare node-key strings when scores tie, at **0x1ed90fc..0x1ed9114**. | Equal scores compare the reconstruction's persistent IDs as decimal strings. Mapping its numeric IDs to string keys is a local representation choice. |
| `reindex` **0x1ed9304** and sweep **0x1ed875c** | Store each card's zero-based row. After sorting, the entry key is moved to row **0** in its column at **0x1ed8e40..0x1ed8eb4**, then that column is reindexed. | Later columns and later passes use updated indices. Entry-page ordering is enforced in each processed column. |

The additional awaited `depthFirstWalk` read at **0x1ed9638** establishes an
explicit stack with node/next-edge-index frames, active/completed node states
and back-edge recording. Its full relationship to column ranking still needs
tracing. Current column assignment uses the reconstruction's breadth-first
traversal. Component placement, card width and camera animation remain local
adaptations. Complete original graph-layout and visual parity remain unverified.

Selected new evidence IDs are
`ev_15a7a328b142f7885684811ef227a24b2a2e32607b9c4fc1e3af913a27186021`
for the pass sequence,
`ev_d68bdc5cbc917c65388a357b2b317a65b598d804ac59715a6ef52e089331dc3e`
for sweep,
`ev_cda4bd11f44a20279ffc3f11ef82618e8b80f9eea0123caea747edfc3b964f62`
for comparison,
`ev_d79df71a0390a4e2d26fa97dc1ebb6066dd37b21f80e09dcfdd87c3851d36c79`
for neighbours,
`ev_51dcfded4e4c2476930ee105cf770649d10edf526a34a4ec402e44536dfe6a6b`
for row indices and
`ev_e918668ce688346aa998d51c6878c20a17049104b4c0b0e5401cb37d8c4e861f`
for traversal. Full responses are in `craft-trace.json`.

## Validation

A regression through the real Auto-arrange control failed before the change
because connected rows retained the crossing project order. It now passes at
1100×700 and 1600×1000. Numeric fixtures cover the required third pass,
updated indices, string tie-break, entry pinning, same-column edges, unplaced
neighbours and empty/single-column input.

The final build succeeds with **18 existing warnings**. **159 tests pass** and
one existing clipboard test remains ignored. The updated binary generated
**24 fresh egui CPU renders** at 1100×700 and 1600×1000, including the connected
five-page ordering fixture. Chrome 157 loaded the gallery with zero page errors
and zero failed requests. Both full-page browser captures were inspected.
The separate direct-image review reported one missing `favicon.ico` request
and zero page errors. Its browser screenshot was also inspected.
Browser checks cover visual output. Actual native Auto-arrange input is exercised
by the regression test.

`rebuild_check` passes compilation, native **1667×722** startup drawing and the
mechanics sheet with **324 values**. Complete results are in
`evidence/storyboard-layout-deep/validation.json`. Browser evidence includes
`ev_18b801ec8348b98e059cab22c49d02fc494554a219b2336ae62340d2e9137343`,
`ev_147d5190f50b4470c7d3faa220e80a605cc80d7d0cbe6c41008cd0e82224ae3b`
and `ev_aa86388758cc34434765a43d0bc171255e2ff7ee630189230b300e9fe89a2270`.

# Storyboard functional corrections — 11 November 2026

The current implementation renders actual project screens at every zoom through
the shared screen renderer. This replaces the earlier estimated 110px threshold
which produced blank non-entry cards and lost widget arrow anchors. Original
snapshot scheduling and full visual parity remain unverified.

Navigation edges exclude disabled actions and validate page and component target
types against project data. Each edge retains its trigger and nested action
path. Its jump control opens the existing Action Flow Editor at that action,
including On Page Load actions. Selection stores the source edge and clears
when that edge disappears.

Unconnected cards are hidden by default with a count and Show all control.
The initial page and enabled authentication's logged-in page remain visible.
Search reveals matching pages and the View menu exposes all unconnected cards.
These behaviors follow the official September 2026 release description.
[FlutterFlow release reference](https://www.flutterflow.io/studio/changelog/storyboard-revenuecat-find-and-replace)

Regression tests exercise real egui controls, small-card content, disabled and
mistyped navigation, nested triggers, page-load jumps, hidden pages and
authentication roots. Earlier descriptions of blank-card LOD and always-visible
unconnected pages are superseded by this section.

# Storyboard camera and menu Deep verification — 11 November 2026

This follow-up reads the functions behind the most recent menu/Storyboard work.
**13 individually awaited `native_function_pseudocode` results** and **13 fresh,
successful whole-program Ghidra 12.2 / Java 25 decompilations** are retained in
[evidence/storyboard-camera-deep](evidence/storyboard-camera-deep/).
The values below replace the earlier estimated camera limits and fit margins.

## Original program and trace

Opened the original main program with `core_target_open`:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
`native_strings_find` found `MainFlutterWindow` (data `0x100826c90`),
`flutterflow/window_state` (`0x1009990f0`) and `setInterfaceScale`
(`0x100999290`), evidence
`ev_e55336187fd0006f31d43a34094f6a4fe926a22c305f7914c2f11251093ebd4c`.
`native_xrefs_list` followed the window channel to `0x100004d18` and
`0x100007864`, evidence
`ev_82ced7eafd4651761400672388d06e9f3f5d2a4504a8cbdd514853d682918a06`.
The awaited pseudocode call for `0x100007864` **timed out after 300 seconds**;
no recovered rule in this pass is attributed to that failed call.

The editor lives in the original bundled
`Contents/Frameworks/App.framework/Versions/A/App`, also opened with
`core_target_open`, SHA-256
`803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`.
The ARM64 slice was freshly compared byte for byte to the installed original:
`cf052178308fc914efd0f078c4608e67553ee1b228bb6dda42588246d5ca5025`.
See `original.json` for the slice offset, size and equality result.

`native_strings_find` found names `zoomToFit` (`0x3e3a0b0`), `_fitPose`
(`0x3da7d60`), `focusPage` (`0x3c72ec0`), `fitToRect` (`0x3f70700`),
`WorkspaceTabExtensions|get#isBuilderTab` (`0x3d19c10`), and messages
`Show Navigation` (`0x3f84d10`), `Every component is already on the storyboard.`
(`0x3d414e0`), `Zoom to fit all pages and components` (`0x3cfda80`) and
`No pages yet` (`0x41ca2f0`). Evidence:
`ev_dd79a68b6eb2b8198ee56207a3f62f29beccdb8637924ed29b1401479494542a`,
`ev_4fbe04cc267b14196a828da2c8e52a62018b030924b3a9f2caf2f56d79797e9e`.
Direct xrefs to `_fitPose` were zero, evidence
`ev_5635781db37e9275596aef0d8ab358388ec28893cb7bc512059e19fa31b4d776`.
Dart uses its object pool; zero direct string xrefs do not mean zero app code.

The recovered snapshot names/ranges and original ARM64 calls resolve the path
`zoomToFit 0x1edb6e8 -> fitToRect 0x1edb860 -> _fitPose 0x1edb8d4 -> clampZoom
0x159ac10`. `fit-callees.txt` and `functions/manifest.json` retain call edges,
exact original file offsets, byte hashes and resolved object-pool loads.
`trace.py` extracts only the verified original bytes; each slice was opened
at its original ARM64 address and individually read with Craft, awaiting the
result before opening the next. All 13 complete responses are in `craft-trace.json`.

The Craft Ghidra bridge failed to start for these raw targets and returned its
approximate register lifter (`deep_engine_unavailable`). It loses floating-point
operations and some register moves; expressions such as `if (0 >= 0)` are
**not** used as app rules. A separate fresh import of the **whole ARM64 Mach-O**
successfully decompiled all 13 entries with Ghidra; the `.c`, named `.asm`,
`decompile.py` and `ghidra.log` preserve this independent result. Ghidra can
follow a non-returning Dart error stub into adjacent code, so the snapshot's
exact ranges and ARM64 instructions bound the interpretation. The bridge startup
limit was temporarily 3 seconds for slice reads and restored to its original
unset value afterward; Deep mode remained on.

## Recovered rules and build changes

| Original function entry | Original values/formula/rule | Build use or limit |
| --- | --- | --- |
| `StoryboardController::ctor` **0x22dc658** | Physics object: field 7 **0.05**, field 15 **2.0**, field 23 **1.5**. Minimum uses PP `0x4660`, bits `0x3fa999999999999a`; maximum is `fmov #2` at `0x22dca28`. | Storyboard zoom now spans **5–200%**. The 1.5 field's precise behavior was not traced and is not assigned a speculative meaning. |
| `InfiniteCanvasController::ctor` **0x22dcb0c** | Initialize zoom from `clampZoom(1.0)`, pan to Offset zero and viewport to Size zero. | Initial local camera zoom is now **1.0** before first fit. |
| `zoomIn` **0x1edb604** | At `0x1edb64c`, multiply by **1.25**, then call `zoomBy`. | `+` now uses **×1.25**, replacing ×1.2. |
| `zoomOut` **0x1edb51c** | Load **0.8** from PP `0x59208`, bits `0x3fe999999999999a`, then call `zoomBy`. | `−` now uses **×0.8**, replacing division by 1.2. |
| `zoomBy` **0x159aef0** | Multiply current zoom by factor; clamp; return when unchanged; preserve world point under supplied focal point, defaulting to viewport center. In local coordinates: **world=(anchor-pan)/zoom; nextPan=anchor-world×nextZoom**. | Buttons preserve viewport center; pinch preserves pointer position. The algebra was already implemented and is retained with recovered factors and limits. |
| `CanvasPhysicsConfig::clampZoom` **0x159ac10** | Box zoom and configured maximum and call Dart Double.clamp; the minimum is a specialized pooled Double. Storyboard's constructor establishes its 0.05/2.0 limits above. | Shared camera clamp uses the Storyboard instance limits; no universal editor/map zoom bounds are inferred. |
| `StoryboardController::zoomToFit` **0x1edb6e8** | Return if content bounds are absent. Default `animate=true`; animate-to-fit uses **EdgeInsets.all(48)**, PP `0xdbe00`. Nonanimated path calls `fitToRect`. | Fit uses **48 viewport pixels per side**. The local camera still applies the resulting pose immediately; original camera animation timing remains unrecovered. |
| `fitToRect` **0x1edb860** | Cancel current camera motion, compute `_fitPose` with **48px** insets; apply only a nonnull pose. | Local fit ignores empty/invalid geometry and undersized viewports instead of producing an invalid camera. |
| `_fitPose` **0x1edb8d4** | Require positive rect width/height, positive viewport width/height and positive viewport space after subtracting insets. **z=clamp(min((viewW-left-right)/rectW,(viewH-top-bottom)/rectH))**. Original pose is relative to viewport center: **offset=−rect.center×z+((left-right)/2,(top-bottom)/2)**. | For uniform padding, local absolute pan is **viewport.center−bounds.center×z**. Replaces expansion of world bounds by 80 and the separate maximum-fit zoom of 1.0. Nonfinite-value checks are local robustness guards. |
| `focusPage` **0x1edee48** | Return when `rectOf(page)` is absent; otherwise animate-to-fit that rect with **EdgeInsets.all(96)**, PP `0x174b90`. | `focus_on` now fits its page using **96 viewport pixels per side** and selects it. Search editing still fits all name matches with the standard Fit margin; that matching policy is a local adaptation. |
| `centerOn` **0x16bd8ac** | Retain current zoom unless supplied; clamp, and set center-relative offset to **−worldPoint×zoom**. | Confirms the existing local center conversion; no separate timing/animation is introduced. |
| `WorkspaceTabExtensions.isBuilderTab` **0x2fc0f8** | Membership test against a constant List at PP `0x5ad0`. | Complete list elements were not recovered in this pass. Current visual-report-based rail composition and Theme placement remain; this wrapper alone does not establish them. |
| `StoryboardCardLodBody::build` **0x27bd438** | Stack optional snapshot/placeholder layers, with `StackFit.expand` and `Clip.hardEdge`; branches depend on fields passed into the widget. | The local **110px** live-thumbnail threshold remains explicitly estimated. This function does not establish that number or exact snapshot availability rules. |

Selected Craft evidence: fit formula
`ev_d0231485be57dee7c0ebe4475b397912a583b119e57475c884df3223bd029bd6`;
zoom in/out
`ev_fcc3dcdf3449801b04dc1114a9802391afae7757d3c6cdb199ccddfeb5060734`,
`ev_a0287e31e07c80ac2327ff5b0c2230bba373142d8c0aec77b9499b86ae07fabe`;
constructor
`ev_2b737796e4928fb39c988ba5c17d86b9a0af4ec6e182e6f1a82333970bc8653c`;
page focus
`ev_5710d80907234e9df6f7a3dc4004c70a219c1699cd7b7d71b272600c6d4047ca`.
All 13 evidence ids and complete responses are in the retained Craft trace.

## Validation

The final build succeeds with **18 existing warnings**. **152 tests pass, one
existing clipboard test is ignored**. New numeric fixtures check viewport-space
padding, maximum/minimum zoom, invalid dimensions and page-focus margins.
Real egui input frames at **1100×700 and 1600×1000** exercise card drag,
**+ / −** factors, Fit and new-page search.

Chrome 157 opens the gallery containing **14 fresh egui renders**, including
normal Fit, new pages, matching-page search, connected-only view, **5% and 200%**
zoom and **96px** page focus at both widths. Browser gallery screenshots at
1100 and 1600 were inspected; neither capture was cut. Opening reported zero
page errors and zero failed requests. Evidence:
`ev_2a238e4402fb7e2bb14d9578bbc9c45955097bb9a88f22a6173b08785b198795`,
`ev_82284ab594ff3fb30965431300752ee41872f3232724cd41101302e523f1c572`.
Renders and actual camera values are retained in
[shots/storyboard-camera-deep](shots/storyboard-camera-deep/); browser captures
are in `evidence/storyboard-camera-deep/browser`. Browser coverage is visual
output; native editor interactions are covered by the egui input tests.

`rebuild_check` passes **build**, **native 1673×986 drawing**, and the mechanics
sheet (**317 values**). Full results are in
`evidence/storyboard-camera-deep/validation.json`.

Original pixel parity,
full layout/crossing reduction, original camera easing, authenticated cloud
services and unresolved thumbnail/sidebar constants remain outside the evidence
established by these function reads.

# Deep verification of the ten left-menu pages — 11 November 2026

This pass completes **21 separately awaited `native_function_pseudocode` reads**
for the current editor pages and **21 targeted full-program Ghidra 12.2 / Java 25
decompilations**. It supersedes the earlier Firebase v2 adapter rules below.
It establishes the rules listed here, not complete FlutterFlow parity.

## Original files, references and engine limits

Opened the original main executable with `core_target_open`:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
`native_strings_find` located `MainFlutterWindow` at data `0x100826c90` and
`flutterflow/window_state` at data `0x1009990f0`; `native_xrefs_list` followed
the latter to `0x100004d18` and `0x100007864`.
Evidence: `ev_19c010605d9f56b80421ac1f4839a24e8d11cf5bdecafff387c9de6fdb76a9e3`,
`ev_475ce4f309eb31900bd4532d23dd8eb04be563fb847d207438ea3cfb4f53cbb3`.
The new pseudocode attempt at `0x100007864` failed to deliver a usable JSON
response. No editor rule is attributed to that failed read.

The editor runs in the original bundled
`Contents/Frameworks/App.framework/Versions/A/App`, also opened with
`core_target_open`, SHA-256
`803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`.
Its ARM64 slice was compared byte for byte against the installed original;
SHA-256 `cf052178308fc914efd0f078c4608e67553ee1b228bb6dda42588246d5ca5025`.

`native_strings_find` found `computeStoryboardLayout` at data `0x3d3a7d0`,
`Add Variable` at `0x3e6d5d0`, `Restart before test` at `0x3ee7440`,
`Copy to editor` at `0x3f5ca00`, `_getConfigCode` at `0x42193e0`, and
the two-character event-name message at `0x4316170`
(`ev_6ebea9438a6722f3fd0f37938225d34d274ac7141a5ff656bac82fa40fd9ad84`).
Direct xrefs to the Storyboard and Copy-to-editor strings are zero
(`ev_33dc6d6d4957a4e083eca8988763149642d05565b008728d77efc6d366442a6f`,
`ev_57367b6e9343dfe469250ddca66fb44706afb5abb7eefbe6b990bd4f420c2a6d`).
These zeroes do not establish absence of app code: Dart accesses its object pool.

Resolved the Dart snapshot's function names, exact address ranges, direct calls
and ARM64 ADD/LDR object-pool loads. For example, `0x1791cf0` loads PP
`0x12e650`, the minimum-two-character error; `0x229403c` calls auth helper
`0x22940d8`, whose `0x22940f8` loads the actual auth template at PP
`0x1496a8`; `0x1ed7970` loads the IEEE-754 value 160 from PP `0x10d5a0`.
`evidence/left-pages-deep/functions/manifest.json` preserves all 21 function
entries, original file offsets, byte SHA-256 values and resolved pool loads.
`trace.py` records the extraction procedure, using the previously recovered
snapshot name/pool tables in `evidence/eleven-integrations-deep/`.

Craft's full-file discovery does not expose these Dart function boundaries.
Opened each exact original-byte function slice at its original ARM64 address and
awaited its individual `native_function_pseudocode` result before the next.
All 21 returned pseudocode, retained in `evidence/left-pages-deep/craft-trace.json`.
Every result reports `deep_engine_unavailable` and uses the approximate built-in
register lifter. That lifter misrepresents some register moves, floating-point
operations and Dart Boolean branches; it is not the sole basis for these rules.

Independent Ghidra imports of the **whole ARM64 Mach-O** completed all 21
targeted reads. `decompile.py`, `ghidra.log` and the `.c`/`.asm` files preserve
those results. Some Ghidra outputs follow non-returning Dart error stubs into
adjacent code, and `api-validate.c` reports a PIC warning. The snapshot's exact
ranges and the original instructions/pool values bound the conclusions below.

## Values, formulas and rules

| Area and original function entry | Verified mechanics | Build use or remaining limit |
| --- | --- | --- |
| Storyboard `computeStoryboardLayout` `0x1ed6eb8` | Horizontal gap **160**, vertical gap **120**. The vertical accumulator starts at -120, adds each card height +120, then starts a column at **-totalHeight / 2**. Subsequent y positions add card height +120. Calls crossing reduction at `0x1ed790c`. Pool bits `0x4064000000000000` =160 and `0x405e000000000000` =120; `0x1ed7b4c` loads -120. | `storyboard::auto_layout` now uses those gaps and centered columns, counting its local 30px header as part of card height. Existing BFS column assignment and component placement remain adaptations; full original DFS/crossing-reduction parity is incomplete. |
| Test Mode `_scheduleBuildErrorRestart` `0x2048b74` | Cancel an existing timer before installing a new one. PP `0x2dcc0` is a Duration with **2,000,000 microseconds =2 seconds**. | Recorded as original behavior. The local compiled Test Mode has no corresponding hosted build-error subscription or automatic retry, so it remains manual. No fake successful restart is added. |
| App State `persistedKey` `0xe69ba8` | Concatenate **`ff_` + the field identifier name** (PP `0xb0cd0`). | Confirms the generated state's existing prefix. Local Dart identifier normalization remains in place. |
| App State `persistedIsSecure` `0x1834f4`, `_setSecurePersisted` `0x1421094` | The analysis-mode argument short-circuits secure persistence. Normal mode checks fields with `any` before reading the project flag. Toggling logs `secure-local-state-on`/`secure-local-state-off` and updates the project. | Existing saved secure option retained. The `any` predicate's body and all original storage migrations are not recovered here; do not infer a migration policy from the flag setter. |
| API Calls `validateApiCall` `0x17bc9cc` | Check form validation first; endpoint error before group error; return false and show `Current API endpoint is misconfigured.\n…` or `Current API group is misconfigured.\n…`; return true when neither supplies an error. | Existing local request validation retained. Full original backend error-index parity remains incomplete; no new URL regex is invented. |
| Media `_fileExtension` `0x19c4a98`, `_displayAssetType` `0x2216394` | `i=lastIndexOf('.')`; return the suffix only when **0<i<length-1**, otherwise null. Display classification lowercases that suffix. Missing extension and **mpeg** preserve the stored asset type; other suffixes may override it through a recognized-type map. | Existing local file-type adapter retained. Complete original map and remote stored-type metadata are not recovered, so the rebuild's extension lists remain local choices. |
| Cloud `createCustomCloudFunctionBoilerplateCode` `0x2293f8c` | Compose **`exports.<name> = functions.<region><config>https.onCall((data, context) => { … });`**. Insert parameter declarations, auth guard, user-code markers, then the return stub. | New files and Copy Boilerplate / Copy to Editor use the recovered callable form. The module-local `require('firebase-functions/v1')` is this build's standalone-file wrapper. Existing user source is preserved until explicitly regenerated. |
| Cloud `_getConfigCode` `0x2294884` | Add `timeoutSeconds` only when the proto field is present; add `memory` only when nonempty. Join with commas. Omit `runWith` entirely when both are absent. | New local settings start unset; zero represents an absent timeout in this Rust model, so explicitly-present zero is not represented. The Custom timeout checkbox's initial 60 is a local UI choice. Previous saved MiB/GiB spellings migrate to MB/GB for this v1 wrapper. These choices are not original UI defaults. |
| Cloud `_getRegionCode` `0x2294b40` | Use nonempty function region first, then project region; omit the region call if both are empty. This helper does not trim its input. | `cloud_boilerplate_with_region` uses `firebase.region` as the project fallback, preserves nonempty input, and safely quotes generated literals. |
| Cloud `_getAuthCode` `0x22940d8` | When enabled, emit **`if (!context.auth.uid) { return; }`**; otherwise empty text. | Replaces the earlier v2 request/HttpsError adapter. The literal original guard returns for an empty uid and throws if auth itself is null; the browser checks both. No authenticated service behavior is claimed. |
| Cloud `_getParameterCode` `0x2294118`, parameter closure `0x2294220` | Emit **`const <name> = data.<name>;`** for each parameter, separated by indentation/newlines. | Generated code reads the named request fields. Existing local identifier validation still applies. |
| Cloud `_getReturnTypeCode` `0x2294324` | List/scalar pairs: String **`['']` / `''`**, Boolean **`[false]` / `false`**, Integer **`[0]` / `0`**, Double **`[0.0]` / `0.0`**, JSON **`[{}]` / `{}`**. The list branch seeds one element. Other unsupported types yield indentation alone. DataStruct has a separate field-skeleton helper. | Implements all five primitive/JSON pairs; JSON is available in the Cloud return menu. DataStruct skeleton generation remains incomplete; no null return is substituted. |
| Test Pilot `_newTest` `0x1e77f4c` | Gate on workspace/group availability, construct QaTest, call server `upsertTest`, then update selection/cache after the awaited response. Failure message **`Could not create test: …`**. | The rebuild's local saved test definitions remain local; it cannot claim the original server transaction or cloud execution. The positional Boolean in the QaTest call does not establish its field name here. |
| AI Agents `_setDefaultModelSettings` `0x179da34`, `_sliders` `0x253fdc4` | Defaults branch on agent kind and update the project through a closure. Sliders read **model metadata** for availability, min, max and step; Max Tokens falls back to the metadata default converted to an integer. | Current offline model catalogue and numeric defaults remain adapters. This read does not establish universal temperature/top-P/token bounds or the complete model-default closure. |
| App Events `appEventNameValidator` `0x1791c74`, `validAppEventCharacters` `0x1791e50` | Ordered checks: null; trimmed empty; trimmed UTF-16 length **<2**; length **>50**; input differs from trimmed input; **two consecutive ASCII spaces**; characters outside **`[a-zA-Z0-9_ ]`**; finally generic name validation. Consecutive-space message is distinct from invalid-character message. | `schema::event_name_error` now enforces that order, minimum 2, UTF-16 length, all trim whitespace and the separate consecutive-space message. Null is excluded by the Rust String type. Existing case-insensitive duplicate protection is a local rule; generic validator internals are not established here. |
| Theme `ColorOpacityExt.applyAlpha` `0x2ae288` | Box the supplied alpha and dispatch a named-argument color operation; no explicit percentage arithmetic occurs inside this wrapper. | Existing 8-bit local percentage editor retained. Do not attribute its `round(percent*255/100)` quantization to this original function. |

Craft evidence for the changed rules: Storyboard
`ev_450b1f6eb7cf27139350fb861758cc1f504f7772f43aa73e921a813f4611f290`;
event validator `ev_3be693f8f24fdabbc60153e704520cfb8b59ac701208f381d548c404e4524559`;
Cloud composition/config/region/auth
`ev_1f41339e4d01e99ef44cb2e200585f8ee0a02f1fb66521dd538ece6f5839d445`,
`ev_fad134a7719e63196fce49971818193af959fb1ada7c230d686d5be8debaa610`,
`ev_9cc2c9cbd879364b2fe2fa6f075c2472e32de2ebc062c5093b240595cfa643bd`,
`ev_7aadbe19634dc52071600e363a3c9101181b68dc92a3ef3dc611418f111c9d93`;
parameters/returns
`ev_f52e92292bede4e527b08bae44dad638827de8345f20119800cf2c97d9fd3be5`,
`ev_e154c5b4d883efb602003e29ce4806a96304c05ef595c3bf1e0ce1ac11a1113a`.
The full trace includes the remaining individually completed reads.

## Validation of this pass

Rust build succeeds with 18 existing warnings. **146 tests pass, one existing
clipboard test is ignored**. The normal egui Cloud controls exercise Copy to
Editor; event-name tests include whitespace, length, diagnostic ordering and
consecutive spaces. Export fixtures are produced by the actual Rust generator
and pass through `sources::export_files`.

Chrome 157 executes **13 exported Cloud Function modules / 51 passing checks**
in `shots/left-pages-deep/runtime.html`: scalar/list return values, data reads,
callable registration, optional settings, inherited/overridden regions, migration
of saved memory units, and both branches of the literal auth guard. Firebase
registration is a local adapter; these checks do not deploy or invoke Firebase.
Evidence `ev_0f3d029b02452cb2582885adb2ff7e8a1b1ec9e459c53db7083b2045affda7da`,
`ev_5ba53d8d493b2346a2e324b1188d3fd6445352caa88760163c2e2acdc16b2b53`.
An initial harness comparison incorrectly depended on object key order; the
comparison was corrected and the full run repeated successfully.

Chrome loads **58 fresh egui renders** and captures the gallery at 1100/1600
with zero page errors or failed requests. Inspected the gallery and full-size
Storyboard, configured Cloud Function and one-character event diagnostics.
The 1100 gallery capture is height-capped; all 58 images loaded and the 1600
capture contains the full gallery. Evidence
`ev_3fa40761c093ab60430262cb0d680e25057dfb79733ea397759fa8ea13319523`,
`ev_c85daaced2b3bf806c370c2981f7126c45cb67a7cfc22116e01de7c4e46416c9`.
This validates static editor rendering, not browser interaction with the native
editor. Craft's passive `web_page_show` was refused by approval policy never;
the permitted capture tools supplied the visible browser evidence.

The final `rebuild_check` result is recorded in
`evidence/left-pages-deep/validation.json`. Full original visual identity,
hosted Test Mode, cloud deployments, model metadata service and all unresolved
mechanics above remain unverified or incomplete.

# Earlier ten left-menu page implementation — 11 November 2026

## References used for this change

Reviewed original report captures 200, 203, 207–213, 300, 350 and 353 from `/Users/appmonster/Workspace/capt/vocostar_rapport_complet/captures`. The original app bundle was opened through Craft Anything in Deep mode. Native UI access through Computer Use was refused for FlutterFlow Studio, so this change uses those existing captures and the official pages below. No new decompilation result is claimed.

- The editor menu and Test Mode entry follow the published builder navigation. [App Builder](https://docs.flutterflow.io/flutterflow-ui/builder/)
- Storyboard uses Auto-arrange, an explicit Focus flow option and a View option for unconnected pages. The entry page and selected cards retain a live thumbnail at the fitted zoom. Search can reveal an unconnected page. Existing saved positions and component membership remain supported. [Storyboard release](https://www.flutterflow.io/studio/changelog/storyboard-revenuecat-find-and-replace)
- Test Mode now has its own left-menu workspace with start, build progress/output, retry, end-session, browser and floating-window controls. It reuses the existing exported Flutter web compiler and loopback server. Live hot reload, automatic sync, inspect mode and the hosted FlutterFlow test service remain incomplete. [Run your App](https://docs.flutterflow.io/testing/run-your-app/)
- App State uses Add Variable, filters enum and custom data-type choices correctly, and exposes Secure persisted fields. Flutter export now preserves list defaults and persisted lists, Color and DateTime values. Secure storage uses `flutter_secure_storage` and serialized writes. Turning secure storage on selects a separate storage backend. Existing SharedPreferences records are retained. [State Management](https://docs.flutterflow.io/generated-code/state-management/)
- API Calls has a separate Advanced Settings tab. New calls and groups start with empty addresses. Existing request testing and exports continue to use the local HTTP adapter. Private API deployment and proxy/interceptor parity remain incomplete. [API Calls](https://docs.flutterflow.io/resources/backend-logic/rest-api/)
- Media Assets has Project/Team navigation, All/Images/Videos/Audio/Other filters and Upload Media. Local imports and Flutter exports preserve video, audio and other file bytes and extensions. The editor renders image thumbnails and file-type placeholders for other media. Team storage and inline audio/video playback remain incomplete. [File Handling](https://docs.flutterflow.io/concepts/file-handling/)
- Cloud Functions exposes Firebase Cloud Functions and the Supabase Edge Functions section, plus memory, timeout, region and authentication boilerplate controls. Copy to Editor explicitly regenerates source. The new Firebase v2 boilerplate uses 256MiB, 60 seconds and us-central1 as local adapter defaults. Those are Firebase defaults chosen for this adapter, with exact FlutterFlow defaults unverified. Deployment and Supabase editing remain incomplete. [FlutterFlow Cloud Functions](https://docs.flutterflow.io/concepts/custom-code/cloud-functions), [Firebase runtime settings](https://firebase.google.com/docs/functions/manage-functions)
- Test Pilot saves Entry page, Expected outcome and Restart before test, with backward-compatible defaults and export metadata. The remote AI test runner remains unconnected and exported unfinished test templates remain skipped. [Test Pilot](https://docs.flutterflow.io/testing/test-pilot)
- AI Agents restricts audio/video to Google and PDF to Anthropic/Google, resets incompatible inputs when switching providers, and disables sampling controls for the existing GPT-5 entries. Provider execution and credentials deployment remain incomplete. [AI Agents](https://docs.flutterflow.io/integrations/ai-agents/)
- App Events exposes Include Event Data and Nullable, defaults new global events to Wait for Completion, exports nullable/required payloads, dispatches local events immediately and isolates global-handler errors. Full binding of all event actions into generated app flows remains incomplete. [App Events](https://docs.flutterflow.io/concepts/app-events/)
- Theme retains the canvas and inspector from the report reference and adds editable color opacity. Full typography, custom font/icon and shared design-system parity remain incomplete. [Design System](https://docs.flutterflow.io/concepts/design-system/)

Validation for this change is recorded in `shots/left-menu-pages/manifest.json` and the final Craft `rebuild_check` result. Browser inspection of the editor is an image-gallery review of actual egui layouts. It does not exercise native editor interactions. Separate egui event tests exercise normal page controls at both window sizes.

## Completed validation

The final Rust build has zero errors and 18 existing warnings. The full suite passes 145 tests with one existing ignored clipboard test. Native egui event tests exercise creation, configuration and provider changes at 1100×700 and 1600×1000.

The exported Flutter project compiles through its normal main entry. An additional analyzer run exposed and fixed the empty-data-type constructor. The final analyzer has zero errors, five existing warnings and five existing informational diagnostics. Its exit status is successful with nonfatal warnings and infos enabled explicitly.

Managed Chrome 157 loads the 52 fresh editor render states and captures the gallery at 1100 and 1600 widths, with no page errors or failed requests. A separate compiled browser harness writes and rereads 18 secure persisted scalar/list fields through a fresh FFAppState instance, then verifies immediate local event delivery while a global handler is waiting and sequential completion of global events. The visible result is PASS for every check in `shots/left-pages-runtime-roundtrip/`. A test-only factory appended to the generated fixture exposes a fresh instance and awaits its pending writes. Production app sources contain no such factory.

`web_walkthrough_record` and `web_page_watch` were refused with “MCP tool call requires approval, but approval policy is never”. Editor browser coverage therefore consists of rendered images. The scripted browser reload was not run. The storage roundtrip uses a fresh Dart state instance within the browser process.

Craft `rebuild_check` passes compilation, native drawing at 1673×986 and 298 mechanics entries. Full visual identity, authenticated services and the unimplemented capabilities listed above remain open.

# Decompiled mechanics for the eleven integration pages — 11 November 2026

## Original program and completed reads

Opened `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio` with
`core_target_open` in Deep mode. Its SHA-256 is
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
The native channel strings resolve to `MainFlutterWindow`. These integration
pages execute in the bundled `Contents/Frameworks/App.framework/Versions/A/App`,
also opened with `core_target_open`, SHA-256
`803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`.
The ARM64 slice SHA-256 is
`cf052178308fc914efd0f078c4608e67553ee1b228bb6dda42588246d5ca5025`.

`native_strings_find` found `Full Repository URL` at data `0x3d89610`,
`Enable SQLite` at data `0x3d94360`, `On Page Load` at data `0x3dc9700`,
`Show Test Ads` at data `0x42a39a0`, and the Android/iOS Gemini fallback
messages at data `0x402cc40` / `0x3e48480`. Direct xrefs at `0x3d89610`
returned zero. Followed the Dart 3.13 snapshot's named function records and
the ARM64 ADD/LDR object-pool references instead. For example, instruction
`0x19b580c` loads PP `0x12c560`, the literal `https://github.com/`, in
`canSubmit`; `0x185829c` loads PP `0x113290`, `On Page Load`; and
`0x41af34` loads PP `0xf0b18`, `Missing API Key for Gemini`.
`evidence/eleven-integrations-deep/functions/manifest.json` retains all
selected addresses, original file offsets, byte hashes and resolved pool loads.

Awaited **22 separate `native_function_pseudocode` results**, one at a time,
and retained every response in `evidence/eleven-integrations-deep/craft-trace.json`.
The universal-file attempt could not create the selected Dart function. Exact
original ARM64 function-byte slices, opened at their original addresses,
provided the 22 completed reads. Craft's Ghidra bridge failed to start for
those inputs and returned its approximate register-level lifter.

A separate **Ghidra 12.2 / Java 25** import of the full ARM64 Mach-O completed
all **22** requested decompilations. The `.c` files and named ARM64 `.asm`
listings are in the same `functions` directory. `ghidra.log` records every
completion and the selected Apple Silicon language. Ghidra's AdMob output
reports an allocation-stub/PIC recovery problem and omits later UI blocks.
Its complete original instruction listing and Craft lifter response supply
the remaining field/message references. Some Ghidra outputs follow
non-returning error branches into adjacent functions. The snapshot's exact
function ranges bound the rules below.

## Recovered rules used by the build

| Original function entries | Recovered rule | Application use |
| --- | --- | --- |
| `0x19b57dc` GitHub `canSubmit`, `0x19b5960` `splitPath`, `0x19b587c` `repoName`, `0x19b58e8` `owner` | Require the original input to start with `https://github.com/`. Remove occurrences of that prefix and split on `/`, requiring exactly two parts. Require non-empty owner and repository after trimming. Remove all `.git` occurrences from the repository before its empty check. A trailing slash adds a third part and fails. There is no character allowlist in this gate. | `provider_pages::valid_repository` supplies the form readiness and invalid-input hint. GitHub account association remains unavailable. |
| `0x1a0bd74` `_kAllowedSQLiteParameterTypes` | Ordered set of **nine** types, `Integer`, `Double`, `String`, `ImagePath`, `VideoPath`, `AudioPath`, `Boolean`, `DateTime`, `JSON`. Pool slots `0x71a8`, `0x71b0`, `0x71c0`, `0x71c8`, `0x71d0`, `0x71d8`, `0x71b8`, `0xe118`, `0x7188`. | Both SQLite variable and output-column type menus use the shared `SQLITE_TYPES` constant. Saved values survive editing. |
| `0x25778a4` `getBraintreeDeploymentHash` | Trim and concatenate **six** strings with an empty separator, in order test merchant ID, test public key, test private key, production merchant ID, production public key, production private key. Apply `getStringHash`. Tokenization and optional merchant keys are absent from this hash. Production selection is absent too. | `deployment_hash` maps test credentials to the existing sandbox settings and feeds the Braintree deployment-status comparison. |
| `0x263be2c` `getRazorpayDeploymentHash` | Trim and concatenate **four** strings, test key ID, test key secret, production key ID, production key secret. Apply `getStringHash`. | The Razorpay status comparison uses both saved credential sets. |
| `0x2634304` `getMuxDeploymentHash` | Trim token ID and token secret, concatenate with an empty separator, apply `getStringHash`. | Mux status comparison uses the recovered formula. |
| `0x2635c0c` `getOneSignalDeploymentHash`, `0x307074` list `toString` | Concatenate trimmed App ID, API key, Organization API key and the trimmed full string of the ordered tag list. The empty list contributes `[]`. String tags render as `[first, second]`. Apply `getStringHash`. | OneSignal status comparison consumes these fields and an optional saved `onesignal.tags` JSON string array, defaulting to `[]`. |
| `0x24bb3c` `getStringHash`, `0xd6d34` `sha1HashBytes` | UTF-8 encode the input using PP `0x438`, hash with the SHA-1 object at PP `0xaeb0`, then render the digest as hexadecimal. | All four deployment hashes use `sha1::Sha1` and lowercase hex. These are configuration-change signatures. |
| `0x1858014` Analytics `_buildModern`, `0xb35fc` protobuf `_getBF` | The four automatic-event flags read bool slots **0–3** with missing values returning **false**. The event descriptions are `screen_view`, `{WIDGET_NAME}_{TRIGGER_TYPE}`, `{WIDGET_NAME}_{ACTION_NAME}`, and `{ACTION_TYPE}` respectively. | Absent `ga.page_view` now defaults to false in the dedicated panel and settings metadata. All four help texts use the original strings. Explicit saved values remain effective. This corrects the earlier screenshot-derived default-on entry. |
| `0x262dfec` Maps `_keyFields` | Independent Android/iOS/Web strings at slots **0/1/2**. Each checks its own trimmed non-emptiness for field state. | The existing three independent settings are retained. Cross-platform key fallback remains unverified. |
| `0x2568390` AdMob `_buildModern` | The original constructs Show Test Ads, consent-at-launch, child-directed, under-age and content-filtering fields, plus separate iOS/Android app keys. Its help strings are resolved in the manifest. | Existing switches and saved fields correspond to the recovered references. Current test-ad defaults include the existing reconstruction's initialization choice. The legacy migration and complete original initialization path require further tracing. |
| `0x256c21c` `clearNonExistentCollections`, `0x256c34c` predicate | Build the set of current base-collection identifiers and remove index configurations whose collection identifier is absent. | Opening enabled Algolia prunes removed collections while retaining valid custom index mappings. The reconstruction's collection names represent its identifiers. |
| `0x26018c8` `updateGeminiWebApiKey`, `0x2601834` `clearGeminiWebApiKey` | Trim edited web-key text. If it equals the stored key, return. Otherwise store it and reset restriction acknowledgement to **false**. Clearing the web key also resets acknowledgement. | `normalize_gemini_web_key` runs on actual field edits before the acknowledgement control. Surrounding-space edits that preserve the normalized key retain acknowledgement. |
| `0x41add4` `geminiConfigErrors`, `0x419194` trimmed-key predicate | When enabled, report `Missing API Key for Gemini` if all three trimmed platform keys are empty. Otherwise, a non-empty web key requires restriction acknowledgement. Android/iOS-only keys pass these checks. | `settings::warnings` consumes `gemini_errors`. The form uses the original acknowledgement label and exact diagnostics. |

The Rust storage adapter compares each recomputed configuration hash with an
optional `<provider>.deployed_hash` record. Its `Deployed`,
`Configuration changed` and `Not deployed` display mapping is a reconstruction
choice. Deployment-success records require an authenticated service adapter. Account
association and deployment services remain unavailable. SQLite execution and
generated analytics/AI runtime parity remain outside the verified coverage.
The dedicated pages retain the existing adapted egui layout.

## Validation of the updated eleven pages

The rebuilt application compiles with **18 existing Rust warnings**. The full
test suite passes **140 tests**, with **1 existing ignored**. Regression
coverage includes actual SQLite type-menu selection and persistence, the
Gemini diagnostic through the normal settings entry, key mutation/clearing,
GitHub URL boundaries, hash input order and Algolia cleanup/persistence.

Generated **68 fresh egui layout renders** at **1100 × 700** and
**1600 × 1000**. Managed Chrome **157.0.8103.39** loaded all 68 gallery images
with **zero page errors and zero failed requests**. Inspected the final
browser gallery and full-size Gemini confirmed/unconfirmed, GitHub invalid,
SQLite editor and Analytics default states. Final browser captures are in
`shots/eleven-integrations-deep-browser-final`. Browser evidence includes
`ev_3c8cff9a2f772341c14a043476f60e6672a9d87f380eee442d3d00d1d9ba2179`
and `ev_76054a1c90a9e5bf13c2ed40170ae43ade818f266634e69f0a5b569873bb1293`.
This browser review covers static renders. Native egui event tests cover
interaction. Exact visual equivalence and authenticated services remain
unverified. `rebuild_check` passes compilation, native startup/drawing at
**1673 × 986**, and the **287-record** mechanics sheet.

## Evidence

String/reference evidence includes
`ev_43910104ceecf766a4d8e33deb04257b9472d45f0062a6865bbec119b74015ce`,
`ev_3e60f406199cb301ff8392bcdbe6aeb9bec742ab2750864cb471d62f8d179119`,
`ev_56e7353bc71a6dbfe5b2241773571c17ba0404085f4652b9fc61089218109413`,
`ev_55dc6e8852df12e2c56032e456f22eb79efde232b433e2145cd3bc287c7d1608`.
Completed function evidence includes
`ev_db9dde3ee8ed1ae78c3dc04ba1e3f5883d034434161a60553b957d336b6b843e`,
`ev_9d59cfa23db1b28e4cef74204b0a3e138bdf321565b1f404692c486bf04bc0a9`,
`ev_65b12788bbbaa34d82629846f1fc569d8d3f3494d62f2fa631b3b986aed39377`,
`ev_69151e9ab0b3457a8958626f607f5bb51a5763ac13bcce62122207726ca8836a`,
`ev_2dea74d1fb5047aea58e5ba062ddf822d104a1eb9edd4345a415fc9c1943d9a3`,
`ev_50f5d2ea1361b2b1bbf77500d1eb79a05ee0df274a124fea9eb82a1a8b03adbe`,
`ev_742f5ecb16a62982c73a2111c8b4cea3a8d66fbc798b8ef5526998bc5d1aac56`,
`ev_7957066d261e05c0bea8b661e6a8dd516d2f3c016b4cd03498291be8b203b573`,
`ev_5fb69a797ddba483c69d064f6bf1bd395cae816391d3c259b229b872c7e57124`,
`ev_a21a39958359179f7c3c6dffe8c18500f0b89a359a7afdb3c85a2eb73b848f44`.
All remaining per-function IDs and complete results are in `craft-trace.json`.

## Eleven additional integration pages (2026-11-11)

Braintree, Razorpay, SQLite, GitHub, Google Analytics, Google Maps, AdMob, Algolia, Mux Livestream, OneSignal and Gemini now have dedicated pages in `src/provider_pages.rs`. Official source captures and original binary labels are retained under `evidence/eleven-integrations`; see `INTEGRATIONS_REVIEW.md` for the source mapping and limits. SQLite local query CRUD and payment-mode migration use project persistence. No remote association, deployment, payment, notification, search or AI request is reported as successful.

# Recovered integration mechanics — 11 November 2026

Opened the original main program with `core_target_open` in Deep mode:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
Its `MainFlutterWindow` name is data at `0x100826c90`; the source-file string
at `0x100998fb0` references `0x10000adf4`. That native reference belongs to a
web-view initializer, not these integration settings. The seven panels live
in the bundled Dart AOT program `Contents/Frameworks/App.framework/Versions/A/App`,
SHA-256 `803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`.
ARM64 slice SHA-256: `cf052178308fc914efd0f078c4608e67553ee1b228bb6dda42588246d5ca5025`.

`native_strings_find` located names, settings and messages, including
`_fingerprintError` at **data 0x3fdb120**, the SHA-1 diagnostic at
**data 0x4026930**, the invalid-pair-count diagnostic at **data 0x3e770c0**,
`Is Production` at **data 0x3d32e00**, `Enable Debug Logging` at
**data 0x3e13dd0**, and the Supabase confirmation body at **data 0x433ab90**.
Direct `native_xrefs_list` results for the validator name and SHA-1 message
were zero. These data addresses must not be presented as function entries.

Followed the Dart 3.13.0 snapshot's function records and object-pool loads
using dae v0.1.17, then the original ARM64 instructions. For example,
PP **0x1619b0** loads at **0x192815c** inside the fingerprint validator;
PP **0xf0050** loads at **0x419c2c** in its regex initializer; and
PP **0x162a80** loads at **0x1a1c7d8** in the clear-schema confirmation.
Exact pool values and instruction references are in
`evidence/dart-integrations/resolved-references.json`.

Read and awaited **nine separate `native_function_pseudocode` results**.
They returned **56 / 18 / 18 / 46 / 120 / 13 / 25 / 49 / 34 lines** for
fingerprint, regex, Firebase, link submission, Stripe, RevenueCat, Supabase,
rate formatting and Dart rounding respectively. Each input is an exact
original-byte function slice with its original load address and a recorded
hash in `evidence/dart-integrations/functions/manifest.json`. Craft's Ghidra
bridge could not start for these raw slices and returned its approximate
register-level lifter; those responses are fully retained in `craft-trace.json`.
Floating-point lifter output is incomplete and is not used alone to infer formulas.

An independent **Ghidra 12.2 / Java 25** run on the complete ARM64 Mach-O
successfully decompiled the eight application entries below. Its eight
`GHIDRA_DECOMPILE_COMPLETE` markers are in `evidence/dart-integrations/ghidra.log`;
the C outputs and named assembly are beside the byte slices. The ninth read,
`_Double.round`, corroborates the runtime rounding call used by `formatRate`.

| Function entry | Recovered rule | Application use |
| --- | --- | --- |
| **0x419c10**, `_sha256Pattern` | Exact regex `^([A-Fa-f0-9]{2}:){31}[A-Fa-f0-9]{2}$`. | `integration_pages::fingerprint_error` requires 32 colon-separated two-digit ASCII hex pairs; compact hex is no longer accepted. |
| **0x19280c0**, `_fingerprintError` | Trim. Empty or regex-matching input returns null. Otherwise split on `:`. Exactly **20 segments** returns the SHA-1 diagnostic, even if the segments themselves are invalid. Other input returns `Expected 32 colon-separated hex pairs, got N.` | The Dynamic Links Android fingerprint editor displays the original diagnostic. Empty editing rows remain transient as before; this check does not claim backend registration. |
| **0x1952d78**, `FirebaseProjectIdWidgetState.canSubmit` | Trim the ID, untag its Dart string length, then require **length > 5**, i.e. at least **6 UTF-16 code units**. | Firebase Connect uses this gate and shows a short-ID hint. The hint wording is an adaptation. The gate is not a complete Firebase ID format validator. Cloud Connect remains unavailable without the original cloud session. |
| **0x1916530**, `_CreateDynamicLinkDialogState._canSubmit` | Require false submission flag at field `0x87`, a non-null selected destination at `0x2f`, and non-empty trimmed name-controller text at `0x3f`. | The link form evaluates the recovered gate. A selected existing routed page represents the original destination object. Cloud submission remains disabled; no link is fabricated. |
| **0x1a1c794**, `confirmSupabaseClearSchemaV2` | Await `showFFConfirmDialog`; title `Clear the schema?`, body `Removes the imported tables from this project. Your Supabase project is unchanged.`, action `Clear schema`. Null/dismissal becomes **false**. | Clear Schema now opens this confirmation. Cancel, Escape or outside dismissal retain the local schema. Confirm removes imported Supabase types/schema JSON; unrelated project types and connection keys survive. |
| **0x25e8634**, `formatRate` | Null -> **em dash**. Otherwise multiply by IEEE-754 **100.0**, bits **0x4059000000000000** from PP `0x4820`, round to integer, then append `%` from PP `0x380`. | `format_rate` feeds the fallback-rate card. Current unconnected analytics supply `None`, preserving unavailable data. Finite-value tests check e.g. **0.125 -> 13%**. Non-finite values map to the unavailable marker as a reconstruction guard. |
| **0x2648d64**, `StripeSettings._setEnabled` | Asynchronous feature/plan check and project update, with events `enable-stripe-payments` / `disable-stripe-payments` at PP `0x113428` / `0x113420`. Rejected feature confirmation exits before update. | Existing local enable flag remains the standalone adapter. This function does not establish credential validation, payment execution or deployment rules; no such behavior is invented from it. |
| **0x263f094**, `RevenueCatSettings._ensureRevenueCat` | Ensure the project's app settings, then payment settings, then RevenueCat config (`0x21c128 -> 0xebb52c -> 0x263f0d8`). | Existing saved RevenueCat settings remain local. This function has no recovered API-key prefix validator or load-on-launch default; existing values are not relabeled as decompiled defaults. |

The ninth entry **0x2d4b210**, Dart `_Double.round`, calls the same
thread leaf at **x26 + 0x778** used at `formatRate` instruction **0x25e8688**,
then converts/boxes the rounded integer. Both named instruction listings are
retained, avoiding a guess that the percentage used truncation.

Craft evidence: string searches `ev_359a9a43fa3dddeb554534c1da64a8f859caecb382a6a91a00cac345b0ab43a1`,
`ev_701ed4e62eb20aad02b7093ed590ef05e09eb532c260734b96bf4ead2190f10d`,
`ev_e27b6dfa8ee26111956a42e8ed1056c98f16e7b29de138b9d3f4f19087da8f20`;
completed pseudocode `ev_80e57fe4a8fdea6763c373b62df20532569bbd65868284fc1ed8d2dbd63698b5`,
`ev_4dfdafafba31fded4207e8af9d840d3a0fcc9dfbb2fea749651811dff5f1c884`,
`ev_3e43c063d7105b55186a67f269b7943e18324c1f8ee4b6317910729c8fbdf043`,
`ev_e15c6c38f9fc85a6f91ad1d108b9a371cb4b9ed2adc658ea2fabfef3ce1000a4`,
`ev_d535b14d0af2bdf0d2d89645f9fd2b11a05d8db82fefbe629883aac03668ba6c`,
`ev_0875518dfdb0a271ef8b188b6a95982826df4eea464bba7efd5601600a422cd1`,
`ev_ac177b580ab841fc8be88169887c076e2deadbce3f2d5e1474444e5a79db4ab5`,
`ev_b2f0ee9803e35bc48d82f6b1bce17a066256bbd14cde61a4df1dc6fa1d80446a`,
`ev_acaec24e3354e514cfc53c6b412f5e9d7cc8c0f46f544219547ec79bd923f4fb`.

This pass establishes the selected local rules above. It does not establish
all original cloud algorithms, full payment runtime, or exact visual parity.

Validation: the new build succeeds with **18 existing warnings**; **131 tests
pass, 1 existing ignored**. The HTTP-fixture Supabase test now verifies opening
the confirmation preserves imported tables, Cancel preserves tables/schema JSON,
and Confirm removes only the imported Supabase schema. Generated **42 fresh egui
layouts** at 1100/1600, including short Firebase ID, malformed fingerprint and
Supabase confirmation states. Managed Chrome **157.0.8103.39** loaded their gallery
with **zero errors and zero failed requests** and captured both widths. Inspected
the browser capture and full-size confirmation, fingerprint, Firebase and link
form images. This is static browser validation; native event tests cover controls.
The initial shell-launched Playwright browser was denied macOS bootstrap access;
the managed Craft browser supplied the successful check.

`rebuild_check` passes build, native startup/drawing at **1673 × 986**, and the
**270-record mechanics sheet**. Results are retained in
`evidence/dart-integrations/validation.json`; browser captures are in
`shots/integrations-deep-browser-final/`. Browser evidence:
`ev_f2805dd940c245273bfa74e0a3d1559176f1a05be68212440db0bdabaaa29fc0`,
`ev_f902ff9ce20ea16a5412a0dccfd6c7809642822c932dd13d807e051307df1d1b`.

# Recovered Dart settings mechanics — 10 November 2026

## Original inputs and function mapping

Opened the original main program with `core_target_open` in Deep mode at
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
Its settings channel names resolve to the native window handler. The four
general settings pages execute in the bundled Dart AOT program at
`/Applications/FlutterFlow.app/Contents/Frameworks/App.framework/Versions/A/App`,
SHA-256 `803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`.

Extracted the ARM64 slice with `lipo -thin arm64`. Its SHA-256 is
`cf052178308fc914efd0f078c4608e67553ee1b228bb6dda42588246d5ca5025`.
The snapshot parser dae v0.1.17 matched the Dart 3.13.0 version hash and
recovered the library, class and function records. This pass resolves selected
Dart functions described as unresolved in earlier entries below. The parser
and its executable hash are recorded in
`evidence/dart-general-settings/resolved-references.json`.

`native_strings_find` located Min Text Scaling Factor at data **0x411b630**,
Max Text Scaling Factor at **0x3fbcb20**, the single-walkthrough-per-page
message at **0x3c55ab0**, the whole-page target error at **0x4066720**, and
the first-letter error at **0x4287760**. Native direct xrefs returned zero.
Followed the snapshot's object-pool entries into the actual ARM64 instructions.
For example, PP slot **0x14b598** loads at **0x260a570**, inside the minimum
scale field function **0x260a3f0**. PP slot **0x191588** loads at
**0x1ebc1d8**, inside the walkthrough name validator **0x1ebc18c**.
The resolved references and exact pool strings are retained beside the trace.

## Completed reads and recovered rules

Awaited and read seven `native_function_pseudocode` results separately, using
exact original function-byte slices with their original load addresses.
The seven slice hashes and sizes are in
`evidence/dart-general-settings/functions/manifest.json`. Their completed
register-level results contain **66 / 90 / 91 / 222 / 275 / 87 / 262 lines**.
The Craft Ghidra bridge failed for these raw inputs and returned its built-in
lifter. Complete responses are in `evidence/dart-general-settings/craft-trace.json`.

A separate Ghidra **12.2 / Java 25** run successfully decompiled all seven
entries from the complete ARM64 Mach-O. Full C output is retained in
`evidence/ghidra/dart-*.c`, with seven completion markers across
`dart-general-settings.log` and `dart-walkthrough-rules.log`. The logs identify
`AARCH64:LE:64:AppleSilicon:default`. Dae's named assembly and exact object-pool
strings resolve Ghidra's register-based calls and data accesses.

| Original function | Recovered values, formulas and rules | Build integration |
| --- | --- | --- |
| **0x1ebc18c**, `_ProjectWalkthroughContentPanelState` name validator | Reject an empty string. Require Dart UTF-16 length **>= 4**. Require the original string to start with **[a-zA-Z]**. Remove ASCII spaces before checking **^[a-zA-Z0-9\\-]+$**. | `settings_visual::tour_name_error` implements this order and the original error texts. The walkthrough Save/Add control consumes it through `tour_errors`. |
| **0x451254**, `detectProjectWalkthroughErrors` | Count walkthroughs referencing the same page. Emit the original error when the count exceeds **1**. Enumerate step errors. | `tour_errors` checks the draft against saved walkthroughs, excluding the draft's saved ID. Saving a second walkthrough on the same page is disabled with the original message. |
| **0x451ba8**, `_getTargetByNodeKeyErrors` | Reject a missing focus widget, the entire page and an AppBar target. Require an existing content component and a selected content alignment. Resolve the focus widget to a page. | The reconstruction maps the whole-page target to `page.root.id`. The target picker and Confirm exclude it. Save validates target membership, component membership and supported alignment. AppBar uses a separate page property in this model and has no selectable widget node. |
| **0x260a3f0**, `TextScaleSettingsWidget.minScaleField` | Construct a NumberProperty from the optional minimum Double field, including reset and assignment callbacks. Label PP **0x14b598**, help PP **0x14b5a0**. | Existing minimum-scale configuration stores its optional value. Callback bodies are retained in the named assembly for follow-up runtime work. |
| **0x260a144**, `TextScaleSettingsWidget.maxScaleField` | Construct a NumberProperty from the optional maximum Double field, including reset and assignment callbacks. Label PP **0x14b578**, help PP **0x14b580**. | Existing maximum-scale configuration stores its optional value. Exported text-scaling runtime coverage remains partial. |
| **0x187a838**, `_NavBarPagesEditorState._reorderPages` | Convert old/new indices to integers. If **new > old**, decrement new. Remove the old item, then insert at the adjusted destination. | Existing drag/drop stores the resulting page-ID order. Its destination is a final row index, corresponding to the original pre-removal slot after adjustment. |
| **0x2496a8**, `createNonAuthSplashWidgetConfigCode` | When minimum duration is absent, use unboxed **0x3e8 = 1000 ms**. At **0x249924**, double the unboxed integer to create a tagged Smi for interpolation into `Duration(milliseconds: ...)`. | Both App Assets field definitions now use the shared `DEFAULT_MIN_SPLASH_DURATION` value **1000**. |

The splash value was initially misread as 500 ms during investigation. Reading
the complete boxing path established **1000 ms**. The shared build constant
and regression assertion use the corrected value.

The original name validator accepts ordinary spaces after an initial letter
because it removes those spaces before its final regular expression. It
rejects underscores, punctuation, tabs and non-ASCII letters. The build tests
these boundaries, the four-character boundary, duplicate pages, whole-page
targets, missing content and missing alignment. Existing saved tour data loads
through the existing migration, and editing requires valid component content.

## Engine handling and coverage

The initial main-handler pseudocode request expired after 300 seconds. An
on-demand read against the universal App selected x86-64, so that result was
discarded for ARM64 function mapping. An explicit ARM64 full-program bridge
request hit its startup deadline. Original-byte slices then supplied all seven
completed tool reads. The full ARM64 Ghidra runs above independently completed.
The temporary bridge timeout was restored to its original null/default value.

String and reference evidence includes
`ev_856f5ec79f925be64a505c82d775eb1c6a107096f1ef781fcfc4b9250fe55dbe`,
`ev_183be7360fef58f972656a0e7219aa73b7c35f2a44ec16f89cc4aa86548cfacb`,
`ev_c86726deb40e7216e5f0118d390a8966d4eb0cfe18e337877af7bd763360bd4c`
and `ev_3c33af9c7979666a22079cb7342e91ac4ef9f9c85360db8fe07fff013641201e`.
Completed function-read evidence is
`ev_7e3c4359e7c772d960b6435632e67c0e3be262930534c89a380bddf06d2e9705`,
`ev_79c2b871ce0740aa232fe69a2ca29cc857d078ca93f6e4fe6bb191b7aae3df89`,
`ev_ad2026a72e22c74a8dfd3fb716023ff412d0aec15944dc777f7098339aa30b32`,
`ev_851b963e98f0cc9b4da331f4ee80f3f6bf02f4a3ffe5e844b3009656cb76415b`,
`ev_145d08480fad1eff5b6039171838e3260d5d922244f5b8f4f683128d9930a877`,
`ev_f00cd2559233513b3fd66d1793242ad0fef1691cfbda4920d2635c9725c35f81`
and `ev_f6ca21447d8fdb308bfd1183efd52e700276a51001a55b91d5a0ae1b0f16ef1f`.

Compilation succeeds with 18 existing warnings. All **126 local tests pass**,
with **1 existing ignored** test. The interactive egui test attempts an invalid
save, corrects the name, then exercises target selection, Confirm, preview,
save, edit and delete. Generated **32 fresh layouts** at 1100 and 1600 pixels,
including invalid-name, duplicate-page and whole-page-target states.
Chrome **157.0.8103.39** loaded the 32-image gallery with **zero page errors
and zero failed requests**. Captured and inspected the 1100/1600-pixel browser
reviews and full-size invalid-name, duplicate-page and whole-page-target
states. Browser review covers static native layouts. The egui event tests
exercise the application controls. Browser evidence is
`ev_6795fe33284193a3bbe4aeff5ec02b4b40c98088b80234135fa58cc1ae735d8e`
and `ev_0d0a96a49a3ac7c31a9e79a99e3e08e9a0e0f02c844bd3b4aab67b138be42d4c`.

Final `rebuild_check` passes compilation, native startup/drawing at
**1673 × 986**, and the **265-record mechanics sheet**. Full results are in
`evidence/dart-general-settings/validation.json`, with screenshots in
`shots/dart-mechanics-browser-capture/` and `checks/round-0/screenshot.png`.
Original visual parity and exported text-scaling/walkthrough runtime coverage
remain partial.

# Completed native decompilation and deployment-rule follow-up — 10 November 2026

Opened the original main executable in Deep mode using `core_target_open`.
The input is `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`,
SHA-256 `3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
A freshly extracted ARM64 slice has SHA-256
`63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.

## Names, references and completed function reads

`native_strings_find` located `setUnifiedTitleBar` at data **0x100999270**
and `setInterfaceScale` at data **0x100999290**. Their references at
**0x100006030** and **0x1000064b4** enter handler **0x100005c78**.
The scale closure is stored by **0x1000065d8** and jumps through
**0x10000dad4** to **0x100007194**. The unified closure jumps through
**0x10000db34** to **0x100006e38**. Calls at **0x100006ec4** and
**0x1000071f4** reach **0x100009f10**, `positionTrafficLights`.

Awaited and read each `native_function_pseudocode` result individually for
**0x100005c78**, **0x100007194**, **0x100006e38** and **0x100009f10**.
The initial cold handler request expired after 300 seconds. The completed
retry and remaining reads returned cached register-level approximations with
`deep_engine_unavailable`. A temporary 30-second bridge startup limit was
restored to its original null/default setting after the reads.

A separate fresh Ghidra **12.2 / Java 25** run completed decompilation of
all four functions from the extracted ARM64 original. Read the complete C
outputs in `evidence/ghidra/deployment-{handler,scale,unified,buttons}.c`.
`deployment-script.log` records four `GHIDRA_DECOMPILE_COMPLETE` markers.
Used `InspectWindow.java`, `-noanalysis`, a writable temporary Java home and
`-deleteProject`. The formulas below are corroborated by these completed C
outputs. Complete Craft responses are retained in
`evidence/deployment-deep-trace.json`.

| Function | Recovered values, formulas and rules | Build integration |
| --- | --- | --- |
| **0x100005c78**, fallback **0x100006590** | Failed or missing Swift Double cast supplies **1.0**, bits **0x3ff0000000000000**. Scale and title-bar mutations dispatch to the main queue. | Shared `DEFAULT_INTERFACE_SCALE` supplies startup and live native defaults. Eframe's UI thread supplies native mutation dispatch. |
| **0x100007194** | Apply **requested > 0 && requested != current**, retaining the previous value after rejection. Scale retention happens in every window state. | Corrected `native_window::update` to retain accepted scale before its unified/fullscreen layout guard. |
| **0x100006e38** | Apply only a Boolean transition. Set title visibility and transparency from the Boolean. Enable **0x8000**, or clear only **0x8000**, preserving other style flags. | Existing native transition path consumes these rules. |
| **0x100009f10** | Position only when unified and outside fullscreen bit **0x4000**. **H = 48 × min(scale, 1)**. **dx = (H − firstHeight)/2 − firstX**. **x′ = x + dx**. Flipped **y′ = (H − height)/2**, otherwise **y′ = parentHeight − H + (H − height)/2**. | `title_band_height`, `header_button_origin` and native button positioning use the recovered formulas. Scales **0.75 / 1 / 1.25** produce **36 / 48 / 48** native points. |

The startup frame from the previously completed **0x1000047e8** read uses
Double bits **0x4096800000000000 / 0x408c200000000000**, giving
**1440 × 900**. `DEFAULT_WINDOW_SIZE` now consumes those bit patterns
directly. Renderer finite/f32 conversion checks and the draggable egui band
are reconstruction adapters.

Native pseudocode evidence IDs are
`ev_9eeea99c51f74c9007d7f01fa472b813271bedb3284410647d57dbabe5c5a8e5`,
`ev_0ea0aa1880bda7cdef9da340745d58ed363f074782adecbb2000622342c193ac`,
`ev_3b205d3b1e27fb92fe8e255af3dd516cd038f1e0eb08a2112c34ecbf47cac635`
and `ev_5dc2415cf42e4683759f46dcc5299b5d1c4f9ba18cfb184a69ca542e04601d05`.
Fresh implementation-reference evidence IDs are
`ev_5dbbd35773d0d2396bb26f74aaad98d22796d76cdfc380073414405fa8775d3f`,
`ev_f69bf2b3054c260155d8b13c5e437f85ddc4ccca7016b88760ebf7be54d7e9ce`
and `ev_ec0738542bd133e4b2affcc2b598c9e0a761ba9cc2cd72d6784b1b3fe830c098`.

## Original deployment messages and remaining Dart coverage

Opened `/Applications/FlutterFlow.app/Contents/Frameworks/App.framework/Versions/A/App`,
SHA-256 `803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`.
Fresh `native_strings_find` results recover these settings rules and messages.

| Data address | Observation | Build integration |
| --- | --- | --- |
| **0x3d7af40** | Custom-domain publishing requires the **main** branch **and Production** environment. | `settings::warnings` evaluates both requirements. The Web Publishing page displays the original message for other combinations. |
| **0x4039a40** | Environment value names and types are shared across environments. Each environment supplies its own value. | Original explanatory text appears above the existing active-environment table. |
| **0x3fd75a0** | Empty environment table displays `No environment values yet.` | Empty-state text now appears on Dev Environments. |
| **0x4104460**, **0x426feb0** | Persist Auth Sessions concerns restoring the auth token, refresh token and other previous-session values. | Existing local configuration field retained. Generated custom-auth session handling remains incomplete. |
| **0x4128f40** | Push notifications require Firebase Auth and a configured Users Collection. | Existing warning checks both conditions. |

These are data addresses. Queries for all seven searched settings/message
addresses returned zero static references. Function-name search for
`DevEnvironments|PushNotificationSettings|WebPublishSettings|libraryVersion|Authentication`
returned zero functions/imports. The implementation-function addresses for
the six Dart configuration pages remain unresolved. Their complete algorithmic
decompilation remains pending. Configuration editing, cloud deployment and
generated authentication runtime have separate coverage.

String evidence IDs are
`ev_c528d38f9c3cd28be76b2627ff1b5d647c3fbb1a55310d3eced89ae134596456`,
`ev_25d97ba9c016bd836ff19908952f3934d9d4de643a62bfeacc2146d90ad97afe`
and `ev_5b4340f9940940ea505e043800a1ae81ed5b6371dd44a8e4c5e30ddccfd25eb9`.
The trace file retains each zero-reference result and the zero-function search.

## Current validation

`cargo build --offline --manifest-path app/Cargo.toml` succeeds with 18
existing warnings. All **125 tests pass**, with **1 existing ignored** test.
The deployment regression test exercises Production/main, Production/feature,
Staging/main and Staging/feature custom-domain checks alongside environment
storage isolation. Generated **36 actual egui layouts** at 1100×700 and
1600×1000 in `shots/deployment-deep/`. Inspected the environment empty state
and the restricted Web Publishing layouts.

Browser validation is blocked. This turn's `web_browser_connect` launch was
rejected with `MCP tool call requires approval, but approval policy is never`.
CUA inventory reported an unavailable browser-access host and direct Vivaldi
access was denied. A read-only attempt to list existing CDP pages at
`http://127.0.0.1:9222` received the same approval-policy rejection.
Browser validation remains pending.

Final `rebuild_check` passes compilation, native startup/drawing at
**1673×986** and the **257-record mechanics sheet**. Inspected
`checks/round-0/screenshot.png`. Successful startup and offline layout review
cover the rebuilt native application. Original-app visual comparison and
the Dart function mapping described above remain pending.

# Dev Environment, Authentication and publishing pages — 10 November 2026

The six requested sections now use `src/deployment_pages.rs` instead of generic
forms. Structure is transcribed from official FlutterFlow screenshots and linked
Arcade demos; fresh original AOT string searches confirm their labels. Source files,
exact references, saved-data compatibility and limitations are in
`DEPLOYMENT_REVIEW.md`. No Dart function decompilation or exact pixel parity is
claimed for this change. Cloud operations remain disabled; fields persist local
configuration only where the corresponding runtime/backend is not implemented.

Build and 125 tests pass (1 existing ignored). 34 real egui layouts at 1100/1600
were generated and representative images inspected. Browser validation was attempted
but refused/unavailable; it was not completed. `rebuild_check` passes native build,
startup/drawing and mechanics. These checks do not establish authenticated provider
operation or full original-app equivalence.

# Deep verification of settings and native rules — 10 November 2026

Opened the original main program with `core_target_open` in Deep mode.
Input `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`
has SHA-256 `3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
A fresh ARM64 extraction hashes to `63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.

## Completed native trace

`native_strings_find` located `setUnifiedTitleBar` at data **0x100999270**
and `setInterfaceScale` at data **0x100999290**.
The first references instruction **0x100006030** inside handler **0x100005c78**.
Handler instruction **0x1000061dc** stores closure **0x10000db2c**,
whose jump **0x10000db34** enters **0x100006e38**.
The scale closure is **0x100007194**. Both paths reach button layout **0x100009f10**.

Awaited and read all four `native_function_pseudocode` results individually,
with **473 / 32 / 26 / 258 lines**, respectively.
They return cached built-in approximations with **deep_engine_unavailable**,
after the bridge's 29-second limit. Their output alone cannot establish
floating-point rules. A separate fresh Ghidra **12.2 / Java 25** run completed
all four decompilations. Complete outputs are
`evidence/ghidra/rules-{handler,unified,scale,buttons}.c`.
`rules-script.log` has four `GHIDRA_DECOMPILE_COMPLETE` markers.
The temporary analysis project was deleted. The bridge startup limit was
restored to its previous default after these reads.

| Function | Verified value, formula or rule | Build usage |
| --- | --- | --- |
| **0x100005c78**, fallback **0x100006590** | Failed/missing Double cast gives **1.0**, bits **0x3ff0000000000000**. Application is dispatched to the main queue. | `DEFAULT_INTERFACE_SCALE` now uses the recovered bit pattern directly. Startup parsing and retained native scale share it. |
| **0x100006e38**, **0x100006e84–0x100006ed4** | Act only on a Boolean transition. Hide title and make title bar transparent when enabled. Set **0x8000** on enable and clear only **0x8000** on disable. | Existing native update uses these exact transitions and preserves unrelated window flags. |
| **0x100007194** | Accept only **requested > 0 && requested != current**. Rejection preserves current. | Existing shared `interface_scale_update` is used by startup and live native updates. Finite/f32 checks remain renderer adaptations. |
| **0x100009f10** | Return unless unified and outside fullscreen bit **0x4000**. **H = 48 × min(scale, 1)**. **dx = (H − firstHeight)/2 − firstX**. **x′ = x + dx**. Flipped **y′ = (H − height)/2**, otherwise **y′ = parentHeight − H + (H − height)/2**. | Existing native layout uses the recovered formula. Examples at scales **0.75 / 1 / 1.25** give **36 / 48 / 48** native points. |

String/reference evidence includes
`ev_fe0a827e2484fdf47292924956a009f5125ab48556d2a5cee1124618184a15c0`,
`ev_a943503f84f3cf8fc7c09820e3cb4fbdf6797de01db5ce623a7a430d73aed21f`,
`ev_fbcc42c1c8e56dfa3cab6dfe8fa81ad4e6468485c8b75865453428685b4f148f`,
`ev_2875800c46b39c4ebc19000aef686ba7a2f3ed91ffabb87af1491506b466936b`
and `ev_77740c0951d0d9987469aa55bd931251f23a804dfae5d908941928ce6cbccbec`.
Native pseudocode evidence is
`ev_9eeea99c51f74c9007d7f01fa472b813271bedb3284410647d57dbabe5c5a8e5`,
`ev_3b205d3b1e27fb92fe8e255af3dd516cd038f1e0eb08a2112c34ecbf47cac635`,
`ev_0ea0aa1880bda7cdef9da340745d58ed363f074782adecbb2000622342c193ac`
and `ev_5dc2415cf42e4683759f46dcc5299b5d1c4f9ba18cfb184a69ca542e04601d05`.
Assembly `ev_d92b689c8557baf20af92d04e9320b714bf356828f364e0fa407feecc82d73f8`
corroborates the unified transition.

## Settings coverage and build changes

Opened the original Dart App framework separately, SHA-256
`803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`.
`native_strings_find` finds **getPermissionsMessage data 0x3ee5d70**,
**PermissionsSettings data 0x3fcec30**, and the photo-access warning at
**data 0x41859f0**. Fresh reference queries for all three return zero edges.
Function-name search for `getPermissionsMessage|PermissionsSettings|requestPermission`
returns zero functions and imports. The addresses of the Dart settings
functions remain unresolved. This pass therefore does not establish decompiled
Platforms, Permissions or Project Dependencies algorithms.

The warning explicitly gives legacy Android access through **API 32** and
broad-photo opt-in from **API 33**. These are now shared named constants in
`platform_settings.rs`. The legacy manifest maximum and the Platforms
explanation consume them. Generated actions retain their existing Android calls to `Permission.storage`
and, when broad access is enabled, `Permission.photos`. This consolidates
previously implemented thresholds.
Native defaults and formulas otherwise already matched the recovered code.

Settings evidence is `ev_f959ac77cdb771f4d96fa312f9bcc0ae5f02dbe6f2bc616e37e491c6153640e8`,
`ev_862c293986610036e575ed1928474133190abcb3d614d53aafb8b09685c66fd7`,
`ev_d71cdb0a2b4713affc6b5e82e027907e7efc759f619a8e36b8451b9e5965ce36`,
`ev_4735dce3f4f463659bcfe8a0c6e469ac9d00687d46049fc1b4ef4c0a2246a689`
and `ev_76302804486d48af8957b678b7c29d3191f99929623887410989c02c8a045883`.
The original warning text is retained in `evidence/project-setup-original/strings.json`.
New trace responses are retained in `evidence/settings-deep-verification.json`.

## Validation for this pass

`cargo build --offline --manifest-path app/Cargo.toml` succeeds with 18 existing
warnings. `cargo test --offline --manifest-path app/Cargo.toml` reports
**121 passed, 1 existing ignored**. The rebuilt binary produced 18 new actual
egui renders at 1100×700 and 1600×1000 in `shots/deep-settings-verified/`.
Chrome **157.0.8103.39** loaded the complete gallery with **zero script errors
and zero failed requests**, evidence
`ev_c5b97b6a0e675d47cba8271706e943fe779f3a3d938164d939d66be3da282ae6`.
The full browser capture was inspected at
`shots/deep-settings-verified-browser/screenshot-1600.png`, evidence
`ev_3fc578dce7548ce07fcd7e84a14b4362e6c4b8aec49146cb23ede710544f7229`.
An initial gallery favicon 404 was corrected before the final load.
This validates static rendered screens. Native title-bar interaction,
Android device prompts and original-settings visual parity remain unverified.

`rebuild_check` passes compilation, native startup/drawing at **1459×986**
and all **248 mechanics records**. Its native screenshot was inspected.
The remaining Deep analysis gap is the unresolved Dart settings function
mapping described above. Full decompilation of those three editor sections
remains incomplete.

---

# Project Setup reconstruction — 10 November 2026

Platforms, Permissions and Project Dependencies were revised using original AOT text and official captures. The four added sourced mechanics cover table/tab structure, platform minimums and the Android photo-access gate. Implementation, validation and remaining coverage are recorded in [SETTINGS_REVIEW.md](SETTINGS_REVIEW.md). Raw text evidence is in `evidence/project-setup-original/strings.json`.

# Native runtime scale verification — 10 November 2026

This follow-up opened the original main executable with `core_target_open`:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`.
Universal SHA-256: `3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`;
fresh ARM64 slice: `63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.

`native_strings_find` found the native channel/settings names
(`ev_842c46dde89e7212b26e903b14971d0fbad5004afb72fe5079969d023bbb0ebd`).
The exact trace is **setInterfaceScale data 0x100999290 → reference
0x1000064b4 → handler 0x100005c78 → closure pointer 0x1000065d8 →
thunk 0x10000dacc → jump 0x10000dad4 → apply 0x100007194 →
positionTrafficLights 0x100009f10**.
Reference evidence:
`ev_1c310af78a4fc003ae1018baae0f4cafc706f77c8f5cbf153655861cd306bab7`,
`ev_a981e36801c2a5088e3122cad92a0036fabcfd237e421239679beee86e757e18`,
`ev_e1880903c92a73f2824be010d9f596a503d0c349892489d7f826e88ec4f844fa`.

All three `native_function_pseudocode` results were awaited and read completely:
**0x100005c78 (473 lines), 0x100007194 (26), 0x100009f10 (258)**.
The initial cold scale request produced no usable pseudo-C; the response
parser encountered non-JSON tool-error text. Its exact error body was not
retained. The retry and following reads returned previously cached approximate
built-in lifter output with **deep_engine_unavailable**, including visibly
unreliable floating-point expressions. They are not successful Ghidra results.

A separate fresh **Ghidra 12.2 / Java 25** run successfully decompiled all
three functions from the newly extracted ARM64 original. Complete C was read
and is retained in `evidence/ghidra/runtime-scale-{handler,apply,buttons}.c`.
`runtime-scale-script.log` contains all three
`GHIDRA_DECOMPILE_COMPLETE` markers. No target program was executed for
this decompilation. The temporary Ghidra project was deleted.
The Craft bridge startup timeout was temporarily 30 seconds and was restored
to its original null/default value afterward.

| Function / instructions | Recovered rule | Current build |
| --- | --- | --- |
| **0x100005c78**, fallback **0x100006590** | Missing/failed Swift Double cast supplies **1.0** (`0x3ff0000000000000`); dispatch application to the main queue. | Startup parsing defaults missing/unparseable input to the shared 1.0 value. The native adapter runs on eframe's UI thread. |
| **0x100007194** | Accept only **requested > 0 && requested != current**. Rejecting a request preserves the previous scale. The native comparison has no extra finite-value check. | New shared `native_window::interface_scale_update` is used by both startup parsing and the live native update. The latter now retains the last accepted scale per native view. |
| **0x100009f10** | Position only in unified mode and outside fullscreen (**0x4000**). For accepted scale, **H = 48 × min(scale, 1)**; **dx = (H − firstHeight)/2 − firstX**; **x′ = x + dx**. Flipped **y′ = (H − h)/2**, otherwise **y′ = parentHeight − H + (H − h)/2**. | Existing shared band/button calculations use the retained accepted scale. Values 0.75 / 1 / 1.25 produce bands **36 / 48 / 48 native points**. |

The renderer's separate finite/f32 conversion guard remains an explicitly
documented adapter. For example, the native comparison accepts positive
infinity, whereas egui startup rejects it. Global egui zoom, the draggable
reserved header band and polling for native layout changes remain adapter
choices, not recovered original editor algorithms.

Completed Craft pseudo-code evidence:
`ev_9eeea99c51f74c9007d7f01fa472b813271bedb3284410647d57dbabe5c5a8e5`,
`ev_0ea0aa1880bda7cdef9da340745d58ed363f074782adecbb2000622342c193ac`,
`ev_5dc2415cf42e4683759f46dcc5299b5d1c4f9ba18cfb184a69ca542e04601d05`.
Complete responses and the fresh Dart trace are in
`evidence/runtime-scale-trace.json`.

**Unresolved language-editor functions.** The main program has none of the
exact searched localization labels. The separately opened Dart App framework
(SHA-256 `803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`)
contains **Translate All data 0x3c48ab0**, **ensurePrimaryLanguage data
0x3d50060**, **buildTranslateAllGroups data 0x3edfc80**, and the warning at
**data 0x3dbf8b0** that changing the primary language clears other translations.
All four fresh reference queries return zero edges. Function-name search for
localization/translation/display-language helpers returns zero entries
(`ev_1c629545e821ce3cc444c55ae5d866a82f2871c57aa29b8cd77f42a423674f1d`).
These are **data addresses, not function entries**. The original translation
algorithm and its function addresses remain unknown. No speculative
translation-clearing change was made to saved projects in this pass.

**Validation.** Offline build succeeds (18 existing warnings). All **118 tests
pass, one existing test is ignored**; six native-window tests include a
sequence proving rejected requests retain the preceding scale and its band.
Twelve new CPU-rendered egui views at 75 / 100 / 125% and 1100 / 1600 widths
loaded in **Chrome 157**, with zero errors and zero failed requests
(`ev_5bfdf7c768dcdaf4385090f26647965c5d1117e480a8b9d1d6f3993f57fe2c2a`).
The browser screenshot was inspected
(`ev_aec4d6ce51aedffcc0af99e48ebed7d6578360b1dffb6b99379239c761a7ac0c`;
`shots/deep-scale-native-20261110/browser/screenshot-1600.png`).
This is static render validation, not native AppKit interaction.
A direct native screenshot attempt did not produce an image and was stopped;
the integrated CUA browser host was unavailable, so Chrome was opened with
Craft's web tools.

`rebuild_check` subsequently passed compilation, native startup/drawing
(1463 × 954) and mechanics. Its native screenshot at
`../checks/round-0/screenshot.png` was inspected. The check read 243 mechanics
records before the new sourced runtime-scale record was appended; the current
244-record JSON and full trace JSON were then parsed successfully. Full
validation result: `evidence/runtime-scale-validation.json`.

---

# Fresh main-program decompilation and startup corrections — 10 November 2026

Opened `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio` with
`core_target_open` in Deep mode. Universal SHA-256 is
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
A freshly extracted ARM64 slice hashes to
`63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.

`native_strings_find` located `setInterfaceScale` at **0x100999290** and
`setUnifiedTitleBar` at **0x100999270**. Their references at **0x1000064b4**
and **0x100006030** enter the method handler **0x100005c78**. Its closure
reference at **0x1000065d8** reaches thunk **0x10000dacc**, whose jump at
**0x10000dad4** reaches **0x100007194** and then **0x100009f10**.
The theme key **0x100999020** and authentication-page key **0x100999110**
both reference startup **0x1000047e8**.

Requested and awaited `native_function_pseudocode` sequentially for
**0x100005c78**, **0x100007194**, **0x100009f10** and **0x1000047e8**,
reading all **473 / 26 / 258 / 528** code lines. The initial handler call
expired after **300 seconds**. A temporary **30-second** bridge startup
limit allowed the retry to return approximate built-in pseudocode, including
cached evidence for previously inspected functions. Restored the original
null/default timeout afterward. All four completed records explicitly report
`deep_engine_unavailable`.

A fresh direct **Ghidra 12.2 / Java 25** pass successfully decompiled all
four functions from the newly extracted original slice. Complete outputs are
`evidence/ghidra/deep-startup{,-handler,-scale,-buttons}.c`. The two
`deep-startup*.log` files record four `GHIDRA_DECOMPILE_COMPLETE` markers.
The temporary Ghidra project was deleted by `-deleteProject`. Existing named
ARM64 selector output in `theme-dock.asm` corroborates `setFrame:display:`,
`boolForKey:`, `setTitleVisibility:`, `setTitlebarAppearsTransparent:` and
`setStyleMask:` against the same input hash.

| Function and instructions | Recovered value, formula or rule | Build application |
| --- | --- | --- |
| **0x1000047e8**, **0x100004900–0x100004928** | Initial outer frame **(0, 0, 1440, 900)** with display **true**. Width bits **0x4096800000000000**, height bits **0x408c200000000000**. | `native_window::DEFAULT_WINDOW_SIZE` now supplies **1440 × 900** to the normal startup viewport, replacing the estimated **1600 × 1000** default. |
| **0x1000047e8**, **0x100005528–0x1000055b4** | If `flutter.ff_auth_pages_v1` is false and unified mode is false, enable unified mode, hide the title, make the title bar transparent, OR style mask with **0x8000**, and reposition the buttons. | `native_window::viewport` configures hidden/transparent/full-size macOS chrome at creation. The session preference now defaults to enabled. The reconstruction starts directly in a workspace, which is mapped to this recovered branch. |
| **0x100005c78**, **0x100006590** | Missing or failed Swift Double argument defaults to **1.0**. | Shared `DEFAULT_INTERFACE_SCALE` supplies startup parsing and header calculations. |
| **0x100007194** | Apply the requested scale only if **requested > 0** and **requested != current**. | Positive startup validation and the existing scale calculation follow this rule. Finite/f32 validation adapts it to the renderer. |
| **0x100009f10** | Unified mode and fullscreen bit **14 / 0x4000** guard positioning. **H = 48 × min(scale, 1)**. **dx = (H − firstHeight)/2 − firstX**, **x′ = x + dx**. Flipped **y′ = (H − h)/2**. Otherwise **y′ = parentHeight − H + (H − h)/2**. | Existing shared title-band and button-origin calculations match the recovered expressions and now run in the default macOS workspace chrome. |

The native source measures an outer frame. The eframe adapter expresses the
recovered dimensions through `inner_size`, uses OS placement and saved-window
geometry, and reserves a draggable top band. The **1100 × 700** minimum and
that reserved-band layout are reconstruction choices. Regression coverage
checks the normal startup builder, macOS chrome flags, session override,
scaling and both button coordinate systems.

The original Dart framework was also opened afresh. `native_strings_find`
found `FFLocalizations` generator text at **0x3ef5000 / 0x3f7a4a0**,
the permission message prefix at **0x4336b30**, and missing-variable messages
at **0x4339bf0 / 0x438c480**. Fresh reference queries for the first three
addresses returned zero edges. Function-name search for localization,
translation and permission returned zero entries. These are data/template
addresses. **The translation-editor Dart function addresses and original
placeholder-diagnostic algorithm remain unknown.** The existing translation
workspace and its variable checks are reconstruction implementations.

Craft evidence includes string results
`ev_23901e5470ca7634ab7412d75b01008ae3a96091b466652cc329cac645994691`,
`ev_6574b0d386304d4eb07c088a070997e4298d49f05d260efd8c63a18b484daa93`,
`ev_901113537b382f34a8d5dc6d37e4f8d49dbb86be4df5f86175623946c91935bc`,
references
`ev_320a4c83f5d3655bbaf3ee36fb9aa826a608ce1cd29ffbe685210902373527f5`,
`ev_2875800c46b39c4ebc19000aef686ba7a2f3ed91ffabb87af1491506b466936b`,
`ev_e1880903c92a73f2824be010d9f596a503d0c349892489d7f826e88ec4f844fa`,
completed pseudocode
`ev_9eeea99c51f74c9007d7f01fa472b813271bedb3284410647d57dbabe5c5a8e5`,
`ev_0ea0aa1880bda7cdef9da340745d58ed363f074782adecbb2000622342c193ac`,
`ev_5dc2415cf42e4683759f46dcc5299b5d1c4f9ba18cfb184a69ca542e04601d05`,
`ev_5c051853f1f709309ccba86364b6fea9519e46840372b3d85b89ac757333cfb2`,
and fresh startup assembly
`ev_62c900fdc646443abdb9963b25b7b6bb7716ee47a24768764caf8274ae3d494a`.
Full responses and the initial timeout are in
`evidence/deep-startup-trace.json`. Fresh Dart trace results are in
`evidence/deep-startup-dart-trace.json`.

**Validation.** The final `cargo build --offline` succeeds with **17 existing
warnings**. `cargo test --offline` passes **117 tests**, with **one existing
ignored test**. The focused native-window suite passes **five tests**,
including the new normal-startup viewport and session-override regression.
The audit command generated **14 translation renders** at **1100 / 1600**.

`rebuild_check` passes build, application startup/drawing at **1463 × 954**,
and **242 mechanics entries**. Its native drawing capture was inspected at
`../checks/round-0/screenshot.png`. That capture size belongs to the check
environment; the startup-builder regression separately checks **1440 × 900**.
The extra shell-launched screenshot attempt emitted macOS service-connection
errors and produced no image before cancellation. Its owned process stopped
with exit **130**. The successful Craft startup check supplies the native
drawing evidence.

Chrome **157.0.8103.39** loaded all **14** generated images. A final review
page combines the Craft native drawing capture with overview, translation
editor and variable-issue renders. The final load reports **zero script
errors and zero failed requests**, and its screenshot was inspected.
The initial audit gallery had a favicon **404**. Browser validation covers
static render delivery and appearance. Live native title-bar interaction,
original visual parity and the unresolved Dart algorithms need further
evidence.

Final browser evidence is
`ev_1217d5a965ebb32ae3ce43b11e3cbd92eccc3430305737a70473aa13447618e3`
with capture
`ev_0689ae17d9037025abb7df2857c9b0ecd4c90b7f2f500e54a6a73a6b6f04c9f0`.
The review page is `target/deep-startup-translations/review.html`.
The private browser and this pass's temporary HTTP server were closed.
Validation metadata is in `evidence/deep-startup-validation.json`.

# Translation workspace completion — 10 November 2026

`src/translation_editor.rs` provides a visible Translation overview in Languages and a dedicated editor with page/component/message filtering, search, per-language completion, missing/variable/complete status filters, side-by-side source and target text (stacked when narrow), Fixed protection, JSON import/export, source navigation and placeholder repair. Translate All / Translate Page open the existing explicit provider setup with the correct locale and scope. Existing and fixed translations are retained, including edits made while a provider request is running.

Presentation is informed by the official [FlutterFlow localization documentation](https://docs.flutterflow.io/concepts/localization), read on 10 November 2026: page-based management, language columns, fixed texts and predefined permission messages. This pass does not claim an exact original layout or recover additional original Dart functions. Completion counters, repair placement and diagnostic UI are reconstruction choices.

`src/localization.rs` compares unique, case-sensitive `{{name}}` placeholders with optional surrounding whitespace. It detects missing and unexpected placeholders, malformed double-brace syntax, and undeclared source variables against app state/constants/public environment values plus each usage's page state/parameters and declared action outputs. It checks names in these supported scopes, not arbitrary Dart expression semantics or action control-flow dominance. Repeated placeholders generate one map entry. The Dart runtime replaces both spaced and unspaced markers. Invalid translated text is retained for editing and JSON export; preview and Flutter catalogs use the source text until repaired. Unknown variables in the source still need to be reconnected and can still prevent Flutter compilation.

Enabled iOS permission messages now join the inventory and generate per-locale `ios/Runner/<locale>.lproj/InfoPlist.strings`. This export is covered by Rust assertions; Xcode resource registration and live native permission prompts were not tested. Existing action snackbar/dialog texts remain in their owning page/component inventory. The provider response check rejects empty text and changed placeholders; no external translation provider was contacted for this pass.

Validation: `cargo build` succeeds (17 existing warnings); 116 Rust tests pass, one pre-existing test remains ignored. These include real egui clicks for opening translations, filters, Fixed, placeholder insertion and source navigation; late-provider tests preserve current edits and locks. The final generated Flutter fixture builds for Web and its two permanent tests (`evidence/translation_workspace_test.dart`) pass: fallback, whitespace/repeated interpolation and live language switching. Flutter tooling uses the writable `/private/tmp/fullapp-settings-sdk`, project-local XDG/Pub caches and documented `DASH__SUPPRESS_ANALYTICS=true` to avoid writes to the read-only telemetry directory.

Fourteen egui renders at 1100/1600 were opened and visually inspected in Chrome 157 (`shots/translations-workspace-browser`). The compiled Flutter fixture was loaded with zero script errors/failed requests and screenshots at 1440/390 were inspected (`shots/translations-flutter-browser`): source fallback “Welcome Camille”, translated booking value and “Bonjour Camille” render as expected. The gallery's favicon 404 is unrelated to the application. These browser checks establish rendering; editor interactions are validated by the egui regression and Flutter switching by the widget test, not by live browser clicking. Full original parity and live cloud/iOS service behavior remain unverified.

# Deep verification: native settings and localization export — 10 November 2026

Opened the original main program with `core_target_open` in Deep mode:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`.
Universal SHA-256:
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
The retained ARM64 slice was rehashed:
`63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.

**Native trace and completed decompilation.** `native_strings_find` searched
names, settings and permission messages
(`ev_cdb765fa5ec947e5da2312f17aa727a051eaf02af22b71458b18e5e5433c00b3`).
`setInterfaceScale` at **0x100999290** references **0x1000064b4**, inside
the main method handler **0x100005c78**
(`ev_4636d852a02eb38a254b6bd2d6c94384e4c525ccaf5024ff19acadf8b6fdda01`).
The handler schedules a closure through thunk **0x10000dacc**; its jump at
**0x10000dad4** reaches **0x100007194**
(`ev_c6f69a093095b8d7a4baaff380815380bcf90b72b1cf525f12ab1b02b1b4a113`).
That closure calls **0x100009f10**, `positionTrafficLights`.

Requested and awaited `native_function_pseudocode` sequentially for all
three function entries. The first handler request completed with a **300 s
client timeout**. A temporary **30 s** bridge startup limit allowed the
retry to return; it was restored to the original null/default. The completed
reads contain **473 / 26 / 258 lines**, respectively:

- **0x100005c78**:
  `ev_9eeea99c51f74c9007d7f01fa472b813271bedb3284410647d57dbabe5c5a8e5`.
- **0x100007194**:
  `ev_0ea0aa1880bda7cdef9da340745d58ed363f074782adecbb2000622342c193ac`.
- **0x100009f10**:
  `ev_5dc2415cf42e4683759f46dcc5299b5d1c4f9ba18cfb184a69ca542e04601d05`.

These three tool results explicitly report `deep_engine_unavailable` and
approximate built-in lifting. The closure even prints `if (0 > 0)`; those
outputs alone cannot establish floating-point formulas. A **fresh direct
Ghidra 12.2 / Java 25 run successfully decompiled all three functions**.
Their complete C outputs were read:
`evidence/ghidra/settings-main-{handler,scale,buttons}.c`.
`settings-native-pass.log` and `settings-buttons-pass.log` contain three
`GHIDRA_DECOMPILE_COMPLETE` markers; both temporary projects were deleted.
External AppKit/Swift frameworks were not imported.

| Native function | Verified rule | Build use |
| --- | --- | --- |
| **0x100005c78**, fallback **0x100006590** | A missing/failed Swift Double cast defaults to **1.0**, bits **0x3ff0000000000000**. | Existing shared `DEFAULT_INTERFACE_SCALE` and startup parsing retained after verification. |
| **0x100007194** | Apply only when **requested > 0** and **requested != current**. | Positive startup guard retained; finite/f32 validation is a renderer adaptation. |
| **0x100009f10** | Skip unless unified and outside fullscreen (**styleMask bit 14 / 0x4000**). Button band **H = 48 × min(scale, 1)**. **dx = (H − firstHeight)/2 − firstX**; each **x′ = x + dx**. Flipped **y′ = (H − h)/2**; otherwise **y′ = parentHeight − H + (H − h)/2**. | Existing `native_window::title_band_height` and `header_button_origin` retained; this pass does not invent different native values. |

**Project settings trace.** Also opened the original Dart framework:
`/Applications/FlutterFlow.app/Contents/Frameworks/App.framework/Versions/A/App`,
SHA-256
`803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`.
The following are **ARM64 data/template addresses, not function entries**.

`native_strings_find` returned the localization helper templates at
**0x4147950** and **0x3f7a4a0**, plus the existing microphone message at
**0x4057760**
(`ev_a8674ad6e8fd62725fa09f0fab87cc412dad5573e2c55b838a42636296650624`).
It did not return the storage-key prefix. A subsequent `native_bytes_find`
confirmed the literal **__locale_key__** at **0x45bbeb5**, inside the
template beginning **0x45bbde0**:
ARM64 universal-file offset **0x9883eb5**; x86_64 copy **0x48048f5**
(`ev_32c1f95505689adc4590e175314db74f8abb0828fd6cfa0b1b567fe475056778`).
Raw file offsets are not presented as virtual addresses.

Fresh reference queries for both helper templates and the prefix return
**zero**; function-name search for localization/storeLocale/createLocale/
Supabase also returns zero:
`ev_2c48750b8890aa025875a3b27e4da5e1fb633d730747207ce182fbcceb290a20`,
`ev_4d4c85b0d231f050ea7880c7f8ae5a9ea45f57ce5f3a2ff761571924ca38544f`,
`ev_26c84af654975816c06f2a38c294ab96f5f186f61f95e8544de1cc2e7fd23609`,
`ev_1af8f5f8fba39af2e894537a474472bb2dfc4d2739b21dbe378d635eb2823c0d`.
**Dart generator/validation function entries remain unknown**; no template
address is passed off as a decompiled function. The recovered source text
does directly establish these export rules:

| Original data location | Exact value / formula / rule | Applied change in `src/localization.rs` |
| --- | --- | --- |
| **0x45bbeb5** | SharedPreferences key **__locale_key__**. | Replaces the invented `ff_language` write key. Reads and migrates the previous rebuild key when no nonempty original value exists. The migration is a reconstruction compatibility adapter. |
| **0x4147950** | `storeLocale` saves the supplied string; `getStoredLocale` returns null for missing/empty strings, otherwise `createLocale(value)`. | Exports both public methods; language actions write through `storeLocale`. Existing persistence/detection switches remain supported. |
| **0x4147950** | `languageCode = locale.toString()`; `languageIndex = languages().indexOf(languageCode)` when present, otherwise **0**. | Exports those getters and `languages()`, preserves selected order rather than alphabetical map order. |
| **0x4147950**, **0x3f7a4a0** | `getText(key)` uses the **exact locale key**, missing text **''**. `getVariableText` indexes its per-language argument list using `languageIndex`, then **?? ''**. | Exports generated nullable named-text parameters, uses selected language order, and restores exact-locale text lookup. Existing explicit fallback/interpolation arguments and source-text-filled catalogs are reconstruction extensions. |
| **0x3f7a4a0** | Short code is `locale + '_short'` only for the exact set **ar az ca cs da de dv en es et fi fr gr he hi hu it km ku mn ms no pt ro ru rw sv th uk vi**; otherwise null. | Exports `languageShortCode` with all **30** recovered entries, retaining original **gr**. |
| **0x3f7a4a0** | `createLocale`: if underscore exists, use first segment as language and last segment as script; otherwise `Locale(language)`. Delegate support compares exact language strings after removing one trailing underscore. | Exports `createLocale`, `FFLocalizationsDelegate` and both original `Fallback*LocalizationDelegate` classes with their synchronous default loaders. The existing richer `parseLocale` and framework wrapper delegates are adapters. |

Saved hyphenated locale aliases are normalized to underscores during export,
without discarding saved translations or changing the selected language order.
That compatibility behavior is an implementation addition. Runtime device
fallback, text hashes, ARB generation, translation-provider calls, local
collaboration/merge rules, environment management, dependency detection and
Supabase service adapters remain reconstruction implementations. This pass
does **not** establish their complete original Dart algorithms.

Fresh settings-message search also confirms **Permission Message**
(**0x409b600**), **Permission message is missing for ** (**0x4336b30**),
**Add the API URL and anon key first.** (**0x433c7a0**), and
**Project uses Supabase but Anon Key is not specified** (**0x4351a00**)
(`ev_87d471f704f40c52227175143bc36db7421addf623c1295960d1453f97008553`).
They corroborate the existing validation inputs, not remote service parity.

Full Craft responses, timeout and browser records:
`evidence/settings-deep-trace.json`.
Extracted template text, file offsets and ARM64 mapping:
`evidence/settings-localization-template-fragments.json`.
Executable Flutter regression:
`evidence/settings_localization_test.dart`.

**Validation.** Final offline Cargo build succeeds with **zero errors and 17
existing warnings**. The Rust suite passes **112 tests, one existing ignored**;
the added regression preserves language order and saved translations across
hyphen/underscore aliases. The regenerated Flutter fixture passes **five
tests**, covering original helper/delegate contracts, exact lookup, unknown
language index, persisted-key precedence, legacy migration, empty values,
language switching and rendered translations. Final `flutter build web` succeeds
(the fixture still emits its existing Cupertino icon-font warning).

Chrome 157 opened the **final compiled export** with **zero reported errors
and zero failed requests**
(`ev_00bfccdb542d9084a3610abdb2c0822b268b63b2ac38737b3d26a86f27b5ae65`).
Its **1440×900** and **390×900** captures are in
`shots/settings-deep-localization-final/`
(`ev_2a4a94f51ac4f6fbcbb7a812b1bf1f99f0651c3813844df8453e254a31786af7`).
They match the inspected earlier captures byte for byte. Browser interaction
was refused with “MCP tool call requires approval, but approval policy is
never”; no alternate automation path was used to bypass that decision.
Chrome loading/rendering and Flutter widget interaction tests are distinct
checks; live browser language switching is not claimed.

Final `rebuild_check` passes **build, native startup/drawing at 1463×954,
and 240 mechanics entries (195 sourced, 47 estimated; categories overlap)**.
`../checks/round-0/screenshot.png` was inspected. Complete original Dart
function coverage, cloud service behavior and visual parity remain unknown.
Validation metadata is in `evidence/settings-deep-validation.json`.

# Fresh Deep pass: shared native window rules — 10 November 2026

Opened the original main program with `core_target_open` in Deep mode:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`.
Universal SHA-256: `3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
A fresh ARM64 extraction hashes to
`63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.
All native addresses below belong to that ARM64 main executable.

**Names, settings and references.** `native_strings_find` found
`flutter.ff_agent_window_frame` at **0x1009991f0** and
`setInterfaceScale` at **0x100999290**
(`ev_d6fb86590643ea014a3b812302ca80afa26f8e8e0b3da6f0fc1b38c8c03eb1fd`).
`native_xrefs_list` follows the frame key to **0x100008cac**, inside
**0x100008b3c**
(`ev_f0298209d3e72ab85e974056bc05d7ed1f56bedcd20784743853e49be9dfe810`),
and scale to **0x1000064b4**, inside **0x100005c78**
(`ev_4636d852a02eb38a254b6bd2d6c94384e4c525ccaf5024ff19acadf8b6fdda01`).
The setup calls the button helper **0x100009ae8** at **0x100009240**
(`ev_f1abe60e5d53b3eb6e91e6f70f63365698bff1a8f6688a2b341b05ed0062f147`).
The save callback **0x100009960** is reached through thunk **0x10000d7d8**
(`ev_f50fd88a6f6b3f0ee41b4cca6ab0973ca9f65ab836f88f172fd97accfa6d5778`).

**Completed reads.** Requested and awaited `native_function_pseudocode`
sequentially for **0x100008b3c**, **0x100009960**, **0x100009ae8**,
**0x100005c78**, **0x100007194** and **0x100009f10**.
Read their complete outputs: **590 / 64 / 244 / 473 / 26 / 258 lines**.
Evidence IDs, in that order:

- `ev_e336769f63710636e485ed27ce3c5722d295415d9fe92bb337ad84676be35987`
- `ev_f56f1e0394b2f9861b9e6ed72b9da98c87ca2db711f6539c9f773cf8ae0f8843`
- `ev_1510d7850b6bfb1b9c9ecac2c0c07f1d83ba748ac9f8af865bdfaf97e84d338d`
- `ev_87e4170acf4f4f3e0da739dacf0274ebd25675ea7e6ff1f081e4ca5467d2d614`
- `ev_1213b7abdb8b56bb3257a4556ad725f7c490025ecbac73c94662efbfc6c34159`
- `ev_2cb0a13a2a967c9ab0083aaa31b97f3f2fee3c4845750d068a0283a9376d17fa`

The initial cold call timed out after 300 seconds. A temporary 60-second
bridge startup limit allowed the retry to return; it was restored to its
original null/default. These tool outputs explicitly report
`deep_engine_unavailable` and approximate built-in lifting. Floating-point
conditions are lost (for example `if (0 > 0)`), so they alone do not
establish the formulas.

Fresh **direct Ghidra 12.2 / Java 25** targeted runs successfully decompiled
all six functions; every complete C file was read. The files are
`evidence/ghidra/fresh-agent-{open,save,buttons}.c` and
`fresh-main-{handler,scale,buttons}.c`.
The two `fresh-*-pass.log` and `fresh-*-script.log` files contain six
`GHIDRA_DECOMPILE_COMPLETE` markers. Both temporary projects were deleted.
External AppKit/Swift frameworks were not imported; named selectors and
addresses are cross-checked against the earlier retained ARM64 listings.
Full tool responses, including the timeout, are in
`evidence/window-rules-deep-trace.json`.

| Function | Confirmed value or rule | Runtime use |
| --- | --- | --- |
| **0x100008b3c**, fallback **0x100008c68** | Missing/failed header Double cast defaults to **48.0**, bits **0x4048000000000000**. A supplied header is used directly. | Shared `native_window::DEFAULT_HEADER_HEIGHT`; detached `agent_window::HEADER_HEIGHT`. |
| **0x100005c78**, fallback **0x100006590** | Missing/failed interface-scale Double cast defaults to **1.0**, bits **0x3ff0000000000000**. | Shared `native_window::DEFAULT_INTERFACE_SCALE`, used by startup parsing and the native band formula. |
| **0x100007194** | Update scale and reposition buttons only for **requested > 0** and **requested != current**. | Startup scale parsing retains its positive-value check; finite/f32 guards are renderer adaptations. |
| **0x100009f10** | Main-window button band **H = 48 × min(interfaceScale, 1)**; position only when unified and outside fullscreen. | `native_window::title_band_height`, now using both shared verified constants. |
| **0x100009ae8** | For first button height h0 and x0, **dx=(H−h0)/2−x0**; each **x'=x+dx**. Flipped parent: **y'=(H−h)/2**; unflipped: **y'=parentHeight−H+(H−h)/2**. Skip fullscreen. | Existing shared `header_button_origin` / `center_buttons` retained after verification. |
| **0x100008b3c** | Comma split, omit empty fields, compactMap Double, require **four successful numbers**. Restore if outer frame intersects any screen's visibleFrame; partial visibility is accepted. | Existing `agent_window::Geometry` parser/restoration retained. |
| **0x100009960** | Save outer x,y,width,height as comma-separated Double descriptions on move/resize, except fullscreen, style-mask bit **14 / 0x4000**. | Existing geometry observation/save retained; eframe coordinates/storage and minimized-window guard remain adapters. |

**Implementation scope.** This pass removes separate literals for the two
headers and startup scale so these runtime paths consume the same recovered
constants. The existing positioning and restoration already matched the
verified rules; this is a consolidation, not a newly discovered editor
feature. Default detached dimensions **520×820**, minimum **380×420** and
global egui UI scaling remain reconstruction choices.

**Dart settings boundary.** Also opened the original `App.framework/App`
and searched font-scaling settings/messages. It contains template fragments
`TextScaler.linear(_textScaleFactor).clamp(` at **0x3f86570** and
system `textScaler.clamp(` at **0x40a5df0**
(`ev_920af02237407bb044add894f59ecf16b08a6c0676cdf060303c56b92248ab39`).
Both fresh xref queries return zero
(`ev_c9eda150f11c67db71528ac5db72c64dc27cb7f8289f5a1ed109146b493b2a53`,
`ev_9ce97a6f2b7c5c40ace2c89528030e795c6aaa9d9dc844c56c6d07421472c7bd`).
These are data addresses, not recovered function entries. They do not
establish the maximum font-scale default or the App Details/Nav/Walkthrough
algorithms. Those settings are not relabelled as decompiled or exact.

**Validation for this pass.** Offline Cargo build succeeds with zero errors
and 17 existing warnings; the existing suite passes **103 tests**, with
**one pre-existing ignored** pasteboard-service test. The rebuilt binary
produced ten actual egui dashboard layouts at 1100×700 and 1600×1000.
Chrome 157 loaded the gallery with zero JavaScript errors; its only failed
request was the optional favicon (404)
(`ev_fdc192437b977b9c9e1408d35a01c105dd83c8e929a476d9c6228e9b70f41251`).
The browser capture was inspected at
`shots/window-rules-browser/screenshot-1440.png`
(`ev_b8b93dc5958fb464299eede5beeed7975e82ffca00183f7acf28b34f0d4bcf06`).
This checks rendered layout, not live native button motion or frame restore.
`rebuild_check` passes compilation, native startup/drawing at **1691×950**
and the mechanics inventory (**235 entries; 190 sourced, 47 estimated;
categories overlap**). Its startup image was inspected. Full original parity
and the Dart settings algorithms above remain unresolved. Metadata is in
`evidence/window-rules-validation.json`.

# Fresh Deep trace: synthetic versus delivered paste — 10 November 2026

Opened the original main program with `core_target_open` in **Deep mode**:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`.
Fresh SHA-256 checks give universal input
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`
and the newly extracted ARM64 slice
`63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.
Every address in this section is an ARM64 virtual address in that main program.

`native_strings_find` searched names, settings and messages. Relevant results:
`FFComposerPasteBridge` (**0x100826c50**), `flutterflow/window_state`
(**0x1009990f0**), `setUnifiedTitleBar` (**0x100999270**),
`setInterfaceScale` (**0x100999290**), `composerFocused`
(**0x100965453**, **0x1009954a7**), `keyCode` (**0x100965cba**) and
`modifierFlags` (**0x100972ca2**).
Evidence: `ev_61762ae6ca9b1d031bde0c7eecd4b4963cadcff146a1189c27acef886075c0ad`
and `ev_0936cc871693af3348ba04f4186763808003aa248c1169ad91b537907609d096`.
These are data addresses. The message `systemPaste` is a Swift small string
encoded in instructions **0x1000040e4–0x1000040fc**, not an ordinary searchable
string in a data section.

Followed `flutterflow/window_state` to **0x100004d18** and
**0x100007864**, and the two settings to **0x100006030** and
**0x1000064b4**. The composer trail reaches the main-window event monitor
**0x100007214**; `native_function_find` places call site **0x1000072c4**
inside it. Its outgoing references call **0x100003fd0**,
`FFComposerPasteBridge.handleSyntheticPaste`, at that site.
`native_xrefs_list` finds exactly that one incoming call to the helper.
Reference evidence:
`ev_f517202f86e3effdab48a63569a822071aaa2ddccb8b015bba1ca0d8fb26d55f`,
`ev_af7887aed6ca37e47c57b5a77a28b1b4310db76728e10bfc3eefe627e8f2f056`,
`ev_eb01334bb92398bc03d974f1284b7d61be098a7819389798063537622f509df3`,
`ev_ec6f93b11825859ff9c5d9c82e2896a56b7ab4521206f7187846461fcb1ed7d4`,
`ev_c3696eebaa53b8bea96d5ed97994f1c73a0f8fffb25e15351fc3ac6cac1dca87`,
`ev_e39c7f4e07ae89e6f0ef1d5ebef122ac8a9907fd0cb0a1ee6370c154c03117dc`.

**Completed tool reads.** Requested `native_function_pseudocode` for
**0x100007214**, waited for the result, and read all **71 lines** before
requesting **0x100003fd0** and reading all **59 lines**. Their evidence IDs are
`ev_9158b1c06e05e0c06667aa9fb3df2ad59bbfcabe8b39c5ffcf522b4ffa6ae06c`
and `ev_8954175562005b8d8390c7613d92169005387fcaa64d7fbe279ae7072ce2c396`.
The first cold request had returned a **300-second client timeout** and was
retried. Both completed results report `deep_engine_unavailable`: the Ghidra
bridge exceeded **59 seconds**, so they use approximate built-in pseudocode.
For example, the event result loses the original event register, and the
interval result prints `if (0 > 0)`. Neither is a successful Ghidra bridge
decompilation. The temporary startup limit was restored from 60 seconds to
its original null/default value. Complete tool records, including the initial
error, are retained in `evidence/composer-native-trace.json`.

A **fresh direct Ghidra 12.2 / Java 25 run successfully decompiled both
functions**, sequentially, using the verified ARM64 slice and the retained
`evidence/ghidra/InspectWindow.java` script with `-noanalysis`.
Complete C was read and is retained in `evidence/ghidra/composer-key-event.c`
and `composer-key-debounce.c`; `composer-key-pass.log` and
`composer-key-script.log` contain both `GHIDRA_DECOMPILE_COMPLETE` markers.
The temporary Ghidra project was deleted by `-deleteProject`.
The named ARM64 listing `composer-key-event.asm` corroborates the Objective-C
selectors; fresh Craft assembly has evidence
`ev_0de32cf54681a545103c07e8ab94915c6c4769fb9c62369885fca532bda64c24`.
Fresh helper assembly is
`ev_94a5a715dee9d99fe456f17f1eebda3fa5885fc9d2ab8aba26e0612e955a534a`;
its 95 instructions retain the precise Double constant and branch lost by
the fallback pseudocode. Exact-name reference evidence is
`ev_6b985897c045fc9a4126c48a1621302c2288574608ecbb211ea9c9390d553ce2`.
External AppKit/Swift libraries were not imported into this targeted project;
the named listing resolves selectors that the C output leaves as stub calls.

| Original function / instructions | Recovered rule |
| --- | --- |
| **0x100007214**, **0x100007228–0x10000723c** | Continue only for `keyCode == 9` and Command modifier bit **20** (`0x100000`) set. This test does not exclude other modifier bits. |
| **0x100007244–0x100007260** | Require a non-nil CGEvent and `CGEventGetIntegerValueField(event, 0x29) != 0`. Local macOS SDK `CGEventTypes.h` identifies field **41 / 0x29** as **kCGEventSourceUnixProcessID**. |
| **0x100007274–0x1000072c4** | Resolve `NSApp.keyWindow` and its bridge from `byWindow` at **0x100bcfd88**; only when both exist call `handleSyntheticPaste`. |
| **0x1000072d8–0x1000072f0** | After dispatch to the helper return nil, consuming the native event even if the helper's interval check rejects it. Other paths return the original event. |
| **0x100003fd0**, **0x10000409c–0x1000040dc** | Dispatch only if **now − lastAccepted > 0.3 seconds** (Double bits **0x3fd3333333333333**); equality is rejected. Update `lastAccepted` only on acceptance. |
| **0x1000040e0–0x100004114** | Accepted synthetic dispatch invokes **systemPaste** with nil arguments on the bridge's channel. |

**Build correction.** Both home and editor composers previously applied that
interval to every paste, including normal delivered `egui::Event::Paste`.
They now share `AiBuilder::composer_paste_requested`: delivered paste events
are accepted without reading or advancing the synthetic timer. The existing
strict **> 0.3 s** gate is used only by the key-only Command-V fallback.
The caller still requires composer focus and still removes textual paste
events only when an image was read successfully.

**Adapter boundary.** Egui does not expose the native source PID in these
events. Treating its delivered Paste event as the normal path and its key-only
Command-V as the fallback is an explicit reconstruction mapping, not proof of
native event provenance. The original key-window map, event suppression and
method channel are not implemented by this mapping. `Instant` remains the
monotonic-clock adapter for Foundation `Date`; no original Dart generation
timeout or animation formula was recovered by this pass. The generation
polling/deadline values described below remain reconstruction choices.

**Validation.** `rtk cargo test --offline` passes **99 tests**, with **one
pre-existing ignored pasteboard-service test**. The new regression uses the
real egui input path: delivered pastes 50 ms apart are both accepted, do not
advance the fallback timer, and remain accepted while that timer rejects
duplicate key-only requests. It also checks the strict 300/301 ms boundary
and unrelated input. `rtk cargo build --offline` succeeds with **0 errors and
17 existing warnings**.

The rebuilt binary rendered **four actual egui layouts**, both composers at
1100×700 and 1600×1000, into `shots/composer-native-trace`.
**Chrome 157** loaded all four with **zero errors and zero failed requests**
(`ev_79193f8a817d68784aced67a830f3254b4df91500e016bab713d8d7b03fb3b25`).
The browser screenshot was inspected at
`shots/composer-native-browser/screenshot-1440.png`
(`ev_acadc2ab561f322ceaddcae4d6e547d3220bfc4fe56dfab54890a07a60c34863`).
This checks static rendered layouts and delivery, not live AppKit paste or
native event-source routing. The private browser and temporary HTTP server
were closed after review.

Final `rebuild_check` passes compilation, native startup/drawing
(**1691×950**) and the mechanics inventory (**235 entries: 190 sourced,
47 estimated**, categories overlap). Its startup screenshot at
`../checks/round-0/screenshot.png` was inspected. Full original-app parity,
exact Dart numeric defaults and generation animation/timings remain
unresolved; this pass does not relabel estimates as recovered values.
Validation metadata is in `evidence/composer-native-validation.json`.

# AI generation responsiveness fix — 10 November 2026

The agent worker now checks `fullapp/project.json` every 300 ms independently
of stdout and imports complete, valid updates while the agent is still running.
The builder and Flutter export follow those updates; the creation window lets
the person open the builder immediately after the first imported change.
Partially written JSON is ignored until complete; invalid final edits still
produce an error. Generation that exits without editing the builder is reported
as needing attention rather than a successful creation.

Each CLI turn owns a process group. Stop terminates that group, including MCP
and command children, and output-reader joins are bounded so inherited pipes
cannot strand the generation screen. The UI reports silence after 45 seconds;
the worker stops after 180 seconds without output/project updates or 15 minutes
overall, preserving imported changes and the original description for retry.
These durations and the 300 ms polling interval are reconstruction choices.

Agent instructions now apply changes to the editable builder first, validate
with `--check-project`, and leave preview/running to the person's Preview and
Local Run controls. Builder-only edits skip Flutter dependency installs,
analysis and builds. Earlier generated instruction files have only their
obsolete execution paragraphs migrated, retaining added project instructions.
Planning mode remains read-only. These are workflow corrections, not rules
recovered from the original executable. Local CLI fixtures cover live imports,
Flutter export refresh, cancellation with inherited pipes, inactivity timeout,
no-op generation errors and invalid intermediate JSON. Remote-provider latency
has not been measured or claimed to improve.

# Fresh Deep pass: AI composer images and completion sound — 10 November 2026

Opened the original main program with `core_target_open` in **Deep mode**:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`.
Its freshly checked SHA-256 is
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`;
the freshly extracted ARM64 slice hashes to
`63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.
All function and data addresses in this section belong to that executable.

## Names, settings, messages and reference paths

`native_strings_find` searched channel names, window preferences and method
names, then sound/composer names, selectors and image extensions. Relevant
matches include `flutterflow/sound` (**0x100999040**),
`flutterflow/window_state` (**0x1009990f0**), `FFSounds`
(**0x1008272c3**), `FFComposerPasteBridge` (**0x100826c50**),
`soundNamed:` (**0x100978588**) and `sound:didFinishPlaying:`
(**0x100978570**). The settings search also returned
`flutter.__theme_mode__` (**0x100999020**), `setUnifiedTitleBar`
(**0x100999270**) and `setInterfaceScale` (**0x100999290**).
String evidence is retained in `evidence/feedback-deep-trace.json`, notably
`ev_b3f3c8eaab09009307a3b100ebf153be1787b02e0a0824ad5d861b0e52d3de34`,
`ev_c3ec634c55df31124b57783b84541664f575fc68449bccc3ce9c2946bffb933a`
and `ev_c94bbfe5b0e16dac3cbb3d4996b013b6725ad5da83791ab258ac6df7cd06c94d`.
These string addresses are data, not function entries. Some short Swift
strings, including `chime`, `name`, `Glass` and `Ping`, are encoded in
instructions and were decoded from the decompiled functions instead.

Followed the sound channel's references to **0x100004a04** in `awakeFromNib`
(**0x1000047e8**), whose registration at **0x100004a50** installs handler
**0x10001bd5c**. The handler calls **0x10001b35c** at **0x10001bf44**.
Its captured main-queue closure at **0x10001b4f0** references thunk
**0x10001c598**, which jumps at **0x10001c59c** to **0x10001b61c**.
Completion **0x10001b6d4** calls cleanup **0x10001c0f8** at **0x10001b73c**.
Reference evidence:
`ev_60a06406cca9d138620f9552a94665f049f91643affb39ac50fe46b445c2e3ba`,
`ev_f735d430c070c4332baec767be5e86860aba5ac503cd417c975141b2d875ca5b`,
`ev_17b805f00abbf5a3bf4f1981c54c0d191609361bd552a501feb3d92e268fcfbd`,
`ev_7c4c2b0ac3bad027b3ddb203cf0d946543f5c175104222c95b815fbe5d246a79`,
`ev_dd8e3527024fe1d4522df625f5eaca871a0952dc1b6a412ac31fd61ffe449f1c`,
`ev_db9f8e62bce8ec752abcde90bad6f89437fadb2b0e2358b19325f9e43ded56b4`.

The main and detached window-state handlers call clipboard reader
**0x100006644** at **0x100005ecc** and **0x100007d54** respectively.
The key-event handler calls synthetic-paste function **0x100003fd0** at
**0x1000072c4**. Incoming reference evidence:
`ev_b836e5dfc7d1af6ef529cd7b58f5482b83e676aa93db3ce100698b78dad70969`,
`ev_6bf12bfab1df1e1fda69b028454b89265c83f6529d89e7f3714e18881d1ded8e`.

## Completed pseudocode reads

Requested `native_function_pseudocode` sequentially, waited for each terminal
result, and read each complete returned body before requesting the next one.

| Function | Lines read | Evidence |
| --- | ---: | --- |
| **0x10001bd5c**, sound method handler | 132 | `ev_0b154cc3fe7bd910bd4f1f5484f95c81febe54f8bdc893737c859cea33ebb692` |
| **0x10001b35c**, named sound lookup | 113 | `ev_8c30f04dbd96958d5a2c1c492f62ce08d66eaed6fcfb9dcd9e72334a90a7815a` |
| **0x100003fd0**, synthetic paste | 59 | `ev_8fad9e0ed57c41f43b54f25deb21ae62eb434cf3cccdb8acbe9932753ccc1980` |
| **0x100006644**, clipboard image reader | 358 | `ev_6f9a725f4761c6b143c135c948949f1db728705fb870288909459e41ce085459` |
| **0x10001b61c**, retained playback | 33 | `ev_aa5597ea5753ba455fdb8bb1a7dfa3754324c889af21aa4644782c558d48c1c8` |
| **0x10001b6d4**, completion callback | 58 | `ev_913ac82ff5d1f65170a8d883492720f19b63c1c2fd48ee9e6c9fe2dd026182ea` |
| **0x10001c0f8**, identity cleanup | 208 | `ev_d7bd2af105ae15802efe8c0e24e0edfb97f8f4bdf810ceff71689535c75a5e45` |

The initial cold handler request expired at the **300-second client timeout**.
Its retry and the six subsequent results completed, but report
`deep_engine_unavailable`: the bridge exceeded **57 seconds**, then returned
approximate built-in pseudocode. For example, its paste comparison incorrectly
prints `if (0 > 0)`. These results are not successful Ghidra bridge output.
The temporary startup timeout was restored to its original null/default value.

A separate **fresh direct Ghidra 12.2 / Java 25 pass successfully decompiled
all seven functions**, using `InspectWindow.java`, the verified ARM64 slice,
`-noanalysis` and a writable temporary Java home. Full C was read and saved as
`evidence/ghidra/feedback-{sound-handler,sound-lookup,synthetic-paste,clipboard,
sound-queue,sound-completion,sound-cleanup}.c`.
`feedback-pass.log`, `feedback-script.log`, `feedback-lifecycle-pass.log` and
`feedback-lifecycle-script.log` contain the seven completion markers.
The temporary Ghidra projects were deleted after completion. Calling-convention
and unresolved-selector limitations remain; the existing named ARM64 listings
in `sound.asm` and `composer-synthetic-paste.asm` corroborate the AppKit calls.

## Actual rules and use in the build

| Original function | Recovered rule | Build usage |
| --- | --- | --- |
| **0x10001bd5c** | Exact method `chime`; read dictionary key `name` as a String. Missing/invalid dictionary or String defaults to **Glass**. A valid empty String is preserved. Unknown methods return `FlutterMethodNotImplemented`. | `src/ai_builder.rs` captures the optional completion-sound name when starting a request. `src/sound.rs` now transports that optional String to playback. |
| **0x10001b35c** | `sound = soundNamed(name)`; if absent, `soundNamed("Ping")`; if still absent, return. Set delegate and schedule on the main queue. No custom duration or volume is assigned here. | Named requests now reach the existing real `NSSound` resolver, instead of being replaced with the default at the UI boundary. |
| **0x10001b61c** | Append/retain the resolved sound **before** `play`. | Existing UI-thread sound player retains the object before playback. |
| **0x10001b6d4**, **0x10001c0f8** | Remove **every** retained reference with the completed sound's object identity. The completion Boolean does not control cleanup. | Existing delegate cleanup is retained and tested. |
| **0x100003fd0** | Accept only **elapsed > 0.3 seconds**; update the timestamp only for an accepted event, then send `systemPaste` with nil arguments. Equality is rejected. | Shared synthetic-paste gate in `src/ai_builder.rs`, used by editor and home composers. Existing behavior was corroborated, not changed. |
| **0x100006644** | First supported file URL wins; lowercase extensions are **png, jpg, jpeg, gif, webp, heic, bmp, tiff**. Otherwise use PNG bytes unchanged; otherwise decode TIFF and encode PNG with format enum **4** and empty properties. Failure/no image returns nil. | Existing `src/clipboard.rs` serves both composers. It keeps PNG bytes and uses AppKit TIFF conversion. Existing behavior was corroborated, not changed. |

The native sound rule is therefore:

```text
requested = supplied String, otherwise "Glass"
resolved = soundNamed(requested), otherwise soundNamed("Ping")
if resolved exists: retain -> play on main thread -> release by identity on completion
```

**Concrete code change:** the old worker/UI queue stored only a request count,
and `mac::play` always called `resolve(None, ...)`. It now stores an ordered
list of optional names and passes each through unchanged, including empty
names. The macOS setup panel exposes “Completion sound”; existing projects
without the preference still use Glass. The queue, `ai.chime.name` project
preference and UI placement are reconstruction adapters, not recovered Dart
preference names. `ai.chime` default-off and the rejected-idle-play cleanup
safeguard remain explicitly estimated adapters. Rust `Instant` adapts the
original Foundation `Date` interval to a monotonic clock.

This native pass does **not** recover the Dart home-generation animation.
Its 16 ms frame request, illustration, orbit/pulse/scan formulas and progress
labels remain reconstruction choices. No estimated animation value has been
reclassified as an observed original value.

Validation: `cargo test --offline` passes **94 tests**, with **1 pre-existing
ignored pasteboard-service test**. The sound transport regression now verifies
default, explicit Ping and empty-name requests from a worker, in order and
consumed once; the existing lookup test covers unknown/empty fallback behavior.
The home setup regression retains the sound preference without altering the
last open project. `cargo build --offline` succeeds with the **17 existing
warnings**. The final binary generated **22 actual egui layouts** in
`shots/feedback-deep-review` at 1100×700 and 1600×1000.

**Chrome 157** loaded the focused review with no script errors or failed
requests (`ev_9aa8d288eb35419083c6b55aab18bd168f5eea19480b0c1b1db8120e53b057e3`).
The final browser screenshot was inspected: completion-sound controls are
visible at both app widths, alongside creating/imported-result states
(`ev_e637eda7357d4f556ad968a4dcbcc7aad72af1ff3290b7338d8d9c0566e6137d`,
`shots/feedback-deep-browser-final/screenshot-1440.png`). This browser check
covers static egui renders and delivery, not live native sound playback or
clipboard interaction. No remote AI provider was used. The private browser and
temporary HTTP server were closed after review. Final `rebuild_check` passes
compilation, native startup/drawing (**1575×954**) and the mechanics inventory
(**233 entries: 188 with a source, 46 estimated**, categories can overlap).
Its startup screenshot at `../checks/round-0/screenshot.png` was inspected.
Full Dart-feature parity and exact original animation remain unresolved.

# Home AI creation animation — 10 November 2026

Home generation now opens a dedicated creation overlay after the real agent
request starts. Its floating app preview, orbiting particles, pulsing glow and
scanning highlight use egui frame time with a 16 ms repaint request. The visual
is a waiting illustration, not a percentage or a preview of generated content.
The screen shows the request, project name, elapsed time and actual latest
agent activity. It remains active while the agent runs, including silent waits.
Completion comes from the process state; “ready” also requires an imported
builder change. Errors, permission requests, no imported changes and stopping
have separate messages. The conversation remains accessible. Failed/stopped
requests can restore their description and reference images. Stopping before
the worker has published its child process is also remembered and applied.

This animation is a reconstruction design, not recovered original Dart logic.
The local transport regression gates an agent while exercising the real home
start/import path; UI tests sample moving geometry at different times, verify
continued animation at 90 seconds, and exercise result, retry and conversation
controls at 1100×700. Review scenes include creation at two times, success and
failure at 1100×700 and 1600×1000. No remote AI account is used by these tests.

# Fresh main-program trace: title-bar double-click boundary — 10 November 2026

Opened `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio` with
`core_target_open` in Deep mode. Rehashed the universal input:
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
The ARM64 slice used by direct Ghidra hashes to
`63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.
All addresses in this section belong to that main executable.

`native_strings_find` searched names, settings and messages, including
`flutterflow/window_appearance` (**0x1009990d0**),
`flutterflow/window_state` (**0x1009990f0**),
`titleBarDoubleClick` (**0x100999230**) and
`AppleActionOnDoubleClick` (**0x100999250**).
String evidence: `ev_e0ec79b673fe650d39a18971cbe32eea46e6168fad0d354e869ca78353c260ac`.
`native_xrefs_list` followed the preference to instruction **0x100007040**;
`native_function_find` placed it inside **0x100006f64**
(`ev_abfacdeeb9412d0a52471d79b2c6f6d03cc7a2364cd47088343a655925f72b5f`,
`ev_83ddea8aaa0285ebe2726c10996813b6652e057831014826b6762495b6d3f230`).
Incoming call references **0x100006f44** and **0x1000081e8** lead to the main
and detached-window callers **0x100006ef4** and **0x100008198**
(`ev_efff11c90800c6934f712be5fab123e3054b65e7b4e9bceaac36939ddb7b8892`).

### Completed reads and their limits

All three `native_function_pseudocode` requests were awaited and their full
results read before requesting the next function:

| Function | Returned pseudocode | Evidence |
|---|---|---|
| **0x100006f64**, native double-click rule | 125 lines; 5 gotos, 5 unsupported instructions | `ev_53ab79768edd26ea3760e88772a86df0ad63969f96fe3a640127c96ce7181cc3` |
| **0x100006ef4**, main-window caller | 20 lines | `ev_66cfe579622c398734c2805e2ce8babb6cbb634956bec4525e8571abef05e6e9` |
| **0x100008198**, detached-window caller | 25 lines | `ev_4a0a3eff3ebb4ae08fc35ac68327782745e6b57b177ff857e84d453deee265ef` |

The first cold tool request timed out after 300 seconds without delivering
pseudocode. The completed requests above report `deep_engine_unavailable`:
the bridge timed out at 58 seconds and returned approximate built-in
register-level pseudocode. In particular, that fallback does **not** recover
the floating-point comparison correctly. It is not successful Ghidra output.
Temporary bridge engine/Java/timeout settings were restored after these reads.

A separate **fresh direct Ghidra 12.1.4 pass successfully decompiled all three
functions**. Full C was read and is retained in
`evidence/ghidra/title-click-guard.c`, `title-click-main-caller.c` and
`title-click-agent-caller.c`. The corresponding `title-click-guard` and
`title-click-callers` logs contain all three completion markers. Temporary
Ghidra projects were deleted on completion. This used the existing verified
ARM64 slice, Java 21, `InspectWindow.java` and `-noanalysis`.

Fresh tool assembly corroborates the branches and call forwarding:
`ev_225ffd3d35ca5814b9bf74de7963a2ff84eb4ff4fe35405a525e7fda175a065b`,
`ev_c65cc263b715d8581f1e28b18a35e230fca6e1831c984caac5cae49e5e940bc0`,
`ev_b529175dc1d49b5c0861fc42666a17c1ea8500536fd9837a4b17ee8aafccc043`.
The named Objective-C selector listing remains in `evidence/ghidra/double-click.asm`.
Complete tool records are saved in `evidence/title-click-deep-trace.json`.

### Recovered rules used by the build

| Original function / instructions | Actual rule |
|---|---|
| **0x100006f64**, **0x100006f8c–0x100006fe4** | `contentHeight = contentView.bounds.height`, or **0** without a content view; `layoutHeight = contentLayoutRect.height`. |
| **0x100006fe8–0x10000701c** | With a supplied `y`, return when **y < contentHeight − layoutHeight**. Equality is accepted. A missing `y` bypasses this test. The threshold is measured from the native window; there is no fixed 28- or 48-point cutoff here. |
| **0x100007040–0x100007190** | Read the exact preference **AppleActionOnDoubleClick**. Exact **Minimize** calls `performMiniaturize(nil)`; exact **None** returns; an absent or any other value calls `performZoom(nil)`. |
| **0x100006ef4**, call **0x100006f44** | Load the main window weakly, skip if absent, otherwise forward the optional coordinate to **0x100006f64**. |
| **0x100008198**, call **0x1000081e8** | Resolve the detached controller's window, skip if absent, otherwise use the same rule and optional coordinate. |

`src/native_window.rs::drag_band` previously applied the preference to every
double-click in its reserved band. It now rejects clicks using the recovered
dynamic native inset before reading/applying that preference. Both the main
unified title bar and detached assistant use this shared path. Egui coordinates
are multiplied by UI zoom to match AppKit logical points; this conversion and
the reserved egui drag panel are adapters. No original Dart editor geometry is
inferred from this native helper.

Validation: offline Cargo build succeeds with the 17 existing warnings. Four
native-window tests pass, including the new dynamic-inset boundary regression,
the existing preference branches and button geometry. Fresh editor renders at
1100×700 and 1600×1000 were loaded in **Chrome 157** with zero errors or failed
requests (`ev_909359eaddb50d8959166f9eb8bdc896d5d4885956ec8d8fe407c8dc2dc7d829`).
The browser screenshot was inspected in `shots/title-click-deep-browser`
(`ev_dcd4b9a3795dbc215e85667f15f3dd2f873e185668b5f24aee50e04cb5a63768`).
These are static egui render checks; live macOS minimize/zoom interaction and
complete Dart-feature parity remain unverified.

Final `rebuild_check` passes compilation, native startup/drawing (**1753×1009**)
and mechanics inventory (**232 entries: 187 sourced, 45 estimated**). The native
startup screenshot was inspected at `../checks/round-0/screenshot.png`.
This pass resolves the double-click hit boundary only; the existing open
questions about full visual/functional parity and exact Dart numeric defaults
remain open. No estimated value was relabeled as recovered by these checks.

# Deep trace and responsive export compatibility — 10 November 2026

Opened the original main program with `core_target_open` in Deep mode:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
Then inspected its Dart framework `Contents/Frameworks/App.framework/Versions/A/App`,
SHA-256 `803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`.
The two address spaces below are explicitly separate.

**Native trace and completed reads.** `native_strings_find` found the window
channel at **0x1009990f0** and `setInterfaceScale` at **0x100999290**
(`ev_d24df541207f0fc945d238a2e530b726bd291f8ffc6bf897dcf212275c0fb879`).
References place the method comparison at **0x1000064b4** in handler
**0x100005c78**. Its closure reference **0x1000065d8** points to thunk
**0x10000dacc**, which jumps at **0x10000dad4** to **0x100007194**;
that function calls **0x100009f10** at **0x1000071f4**.
Reference evidence: `ev_2875800c46b39c4ebc19000aef686ba7a2f3ed91ffabb87af1491506b466936b`,
`ev_e1880903c92a73f2824be010d9f596a503d0c349892489d7f826e88ec4f844fa`.

Requested `native_function_pseudocode` sequentially for **0x100007194**,
**0x100005c78**, and **0x100009f10**, awaiting each terminal result and reading
all **26 / 473 / 258 lines**, respectively. Evidence:
`ev_1213b7abdb8b56bb3257a4556ad725f7c490025ecbac73c94662efbfc6c34159`,
`ev_87e4170acf4f4f3e0da739dacf0274ebd25675ea7e6ff1f081e4ca5467d2d614`,
`ev_2cb0a13a2a967c9ab0083aaa31b97f3f2fee3c4845750d068a0283a9376d17fa`.
The bridge returned approximate built-in fallbacks after its 59-second timeout;
the two longer results were cached. A **fresh direct Ghidra 12.1.4 run succeeded
for all three** using the verified ARM64 slice, Java21 and `InspectWindow.java`.
Full generated C was read and is retained in `evidence/ghidra/scale-review-{handler,apply,traffic}.c`;
all three completion markers are in `scale-review.log` / `scale-review-script.log`.
Temporary engine settings were restored. The temporary Ghidra project was deleted.

| Native function | Recovered rule used by the existing build |
| --- | --- |
| **0x100005c78**, label **0x100006590** | Failed/missing Swift Double cast defaults to **1.0**, bits **0x3ff0000000000000**; dispatch scale application to the main queue. |
| **0x100007194**, **0x1000071d4–0x1000071f4** | For ordinary finite values, skip a nonpositive or unchanged scale; otherwise store the Double and reposition buttons. Named ARM64 evidence: `ev_070c8602b3a4bade8316f2e2586d6f68c8da38ed0d7a37f81b3fa155c84265dd`. |
| **0x100009f10** | Skip without a unified title bar or when fullscreen bit **14 / 0x4000** is set. **band = 48 × min(scale, 1)** for finite positive scale. **dx = (band − firstButtonHeight)/2 − firstButtonX**; each **x = oldX + dx**. Flipped **y = (band − buttonHeight)/2**; otherwise **y = parentHeight − band + (band − buttonHeight)/2**. |

These native rules were already present in `src/main.rs` and `src/native_window.rs`;
this pass corroborates them rather than inventing a new native setting.
The eframe f32 conversion and finite-value guards remain local adapters.
Native functions do not establish responsive viewport breakpoints.

**Responsive names, settings and messages from the original App.**
`native_strings_find` recovered the complete generated helper at data address
**0x3d498c0** (`ev_bd634dbac417a3d438c00d76223d848e7adac9ee0ff525d251a3b3a855b1cc0d`).
Constant declaration fragments occur at **0x4167bc0** (Small), **0x4349080**
(Medium), and **0x3fee860** (Large). The name `getDefaultBreakpoints` is at
**0x40a5390**, `Responsive Visibility` at **0x3e8d440**, and the ordering message
at **0x432d760**: “The previous breakpoint should be smaller then the next one.”
Search evidence: `ev_2355193fcfc5b085741d4b3b695c1861cc23a3ec6c0574bd6f83eb2c20579e19`,
`ev_040ec3249fe4e7fef963dcd962a27d05101de91d3516d6e95e317885e9081738`.
These are **data addresses, not function entries**.

Following the helper/name/message references returned no static edges
(`ev_cc5df8066d26305a91748e77d5a393f5b1f679a3c27ccfc10f42d90105d28bbf`,
`ev_fb860d779385f33868d14de5bc37d90dde4f8056aaad8e9228ea5071622b2838`,
`ev_6038a3c3971cc74655bb505dfa15ede450cf2862364420121f38fe319e2c192c`).
Function search returned no matches, and the awaited pseudocode request for
`getDefaultBreakpoints` returned **function_not_found**. The Dart generator
function address and installed-app default numeric thresholds remain unresolved;
no VM stub or string address is presented as that function.

**Rules now applied to exports.** The helper uses named **`context: context`**,
four optional visibility flags each defaulting to **true**, and
**`MediaQuery.sizeOf(context).width`**. It selects phone / tablet /
tabletLandscape / desktop by strict **`< kBreakpointSmall`**, then
**`< kBreakpointMedium`**, then **`< kBreakpointLarge`**, else desktop.
**`isMobileWidth(context)`** uses the same strict Small comparison.
`src/responsive.rs` now includes the recovered helper intact from
`evidence/responsive-original-helper.dart`; `src/codegen.rs` (now `src/codegen/`) emits the three
normalized project constants once and uses the recovered named call syntax.
This fixes imported custom code that calls the original API with omitted flags,
uses `isMobileWidth`, or reads `kBreakpointSmall/Medium/Large`.
The **600/900/1200** defaults still come from the earlier documented source;
they were not recovered as numeric constants from Dart functions in this pass.
All raw records are in `evidence/responsive-deep-review.json`.

**Fresh validation.** `rtk cargo build --offline` passes with 0 errors and
17 existing warnings; `rtk cargo test --offline` passes **89 tests**, with
1 existing native clipboard test ignored. The new fixture exports an actual
custom widget using omitted flags, named `context:`, `isMobileWidth` and all
three constants. The rebuilt binary compiled it successfully with the real
Flutter Web release pipeline into `target/responsive-deep-web/build/web`.
Flutter analysis has 0 errors, 0 warnings and 3 existing deprecation infos
(`analyze --no-fatal-infos` exits successfully). The retained Flutter widget
test in `evidence/responsive-compatibility-test.dart` also passes all eight
width cases, including exact equality at all three thresholds, original
default flags and the imported custom widget.

Chrome **157.0.8103.39** loaded the real compiled app with **zero script errors
and zero failed requests** (`ev_2af239d1e103bc7c543c168543f1dfd273cc5839fe722df99aa0fc45e96e6ef1`).
Captured and inspected all four screenshots at **402/820/1000/1280 px** in
`shots/responsive-deep-browser/`
(`ev_f84a3d33aa8318b24b46c549af4f47e2a7b5be8be7f3b5d820df6ea5eba9333c`).
The standard visibility content and original-API custom widget agree on all
four categories; default flags stay true, phone-only disabling is false only
on Mobile, and `isMobileWidth` is true only on Mobile. No click interactions
or live macOS scale changes are claimed by these browser width checks.
`rebuild_check` passes build, native startup/drawing at **1802×953**, and the
**231-entry mechanics inventory (186 sourced, 45 estimated)**. Its startup
screenshot was inspected. Full Dart editor decompilation/parity remains unresolved.

## Earlier responsive visibility implementation — 10 November 2026

Official FlutterFlow responsive/visibility documentation now supplies the four screen-size categories, editable thresholds (600/900/1200 exclusive), and builder-only visibility. Implemented across inspector, theme, actual viewport rendering and Dart export, including filtering before spacing. Source links, defensive adapter limits and validation are in [RESPONSIVE_REVIEW.md](RESPONSIVE_REVIEW.md). Build and rebuild_check pass; 88 active tests pass / 1 existing ignored. Fresh Flutter release export was captured and inspected in Chrome156 at 402/820/1000/1280 px. This is documented behavior, not recovered Dart pseudocode or complete parity.

## Desktop theme — main-program decompilation and implementation, 9 November 2026

This pass opened the **original main program** with `core_target_open` in Deep
mode: `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`.
Its freshly checked SHA-256 is
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`;
the ARM64 slice used for direct Ghidra is
`63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.
The rebuilt dashboard already had a light/dark button, but it changed only the
painted dashboard, forgot the choice on restart, and left native window chrome
and the Dock icon unchanged. `src/desktop_theme.rs` now connects that choice to
the recovered native appearance and icon-selection rules.

**String and reference trail.** `native_strings_find` located the preference
`flutter.__theme_mode__` at **0x100999020**, referenced by **0x10000483c**
inside `MainFlutterWindow.awakeFromNib`, **0x1000047e8**. The appearance
channel `flutterflow/window_appearance`, **0x1009990d0**, is installed by that
function at **0x100004c30**. Its method handler is **0x100005648**; its
callback reference **0x100005844** points to thunk **0x10000db40**, whose
**0x10000db48** jumps to the appearance closure **0x100005ab0**. That closure
calls `applyDockIcon(isDark:)`, **0x10000cdc8**, at **0x100005b5c**.
`CFBundleIconName`, **0x100999620**, is referenced at **0x10000ce00** there.
The short Swift strings `setDarkMode`, `focus`, `BetaAppIcon`, `DockIcon`,
`BetaDockIcon`, `Dark` and `Light` are encoded in immediate instructions;
their absence from the ordinary string-search results is not an absence of
those branches. Unrecognised method names return `FlutterMethodNotImplemented`.

Trace records: `ev_a2704ddf4e7bf8714855013193a1e449d5747adbd8e2f303c233bed45c9cc634`,
`ev_e8ab7f4dabacbafee4ccefea7c104c58c06d51e40f7583c78ccc496b3ba8d53f`,
`ev_8507622d8f4b22bdbdbacc19e61f7574224d300c8e8ccbe401b7fdc3ef15a89a`,
`ev_4c106ab58e93a3cf7809cd1106d087a3fde4c4833b7f7296384bdec3c8831e8e`,
`ev_ab43444f4521fb71497b278aaf8678ecafd6a88f9398c8b430a6fd487a559973`,
`ev_14e6407a3b12eced38b6e9a44a6d4bc7f6bd91a4e742f8080b7363d5303d770b`,
`ev_be1bbe0afe0c1ec20939e19a60cf0c0ce4fb93e89d747ff710ceeee5b4eb566c`.
Complete records are retained in `evidence/native-theme-*.json` and
`evidence/native-appearance-strings.json`.

**Completed, sequential pseudocode reads.** Each `native_function_pseudocode`
request was awaited to its terminal result and its entire result read before
the next request:

| Function | Lines read | Evidence |
| --- | ---: | --- |
| **0x100005648**, appearance method handler | 201 | `ev_20a6c302a65358db2beaa0fad1b15d92fb192c39327e0c9eed66ec9b869105c6` |
| **0x100005ab0**, apply native appearance | 28 | `ev_fcb2ebd56fb1f0593c11078efc40745859b4f50d65cc173809b6db3ca93a91c8` |
| **0x10000cdc8**, choose and apply Dock icon | 121 | `ev_e3626e77aa2c5384dc2ad5590f818af802dd963587ef156e16ce242a5340b3f5` |
| **0x1000047e8**, startup preference and channel installation | 528 | `ev_1e61c0113342e27ad2f58b9dc16b64b7948ec049030ef4891c13487651e91d95` |

These Craft results are explicitly approximate built-in fallbacks after the
Ghidra bridge's **59-second timeout**; they lose register/Swift small-string
semantics. They are not reported as successful bridge decompilations. A fresh
**direct Ghidra 12.1.4** pass successfully decompiled **all four functions**
with Java 21, the verified ARM64 slice, `InspectWindow.java` and `-noanalysis`.
All four completion markers are in `evidence/ghidra/theme-dock.log` and
`theme-dock-script.log`; full C is in `theme-handler.c`, `theme-apply.c`,
`dock-icon.c`, `theme-startup.c`. The retained **1,402-line named ARM64**
`theme-dock.asm` resolves Objective-C selectors and string immediates.
Fresh Craft assembly evidence:
`ev_c080980d15e50e1065af8e7cb8ac5246e0f6f60f8f0d91ce7dc7d9a8e06249d6`,
`ev_202dff0820935872fa21e62cab1626eaf664a09749683cda2f553dbd9f47b5d3`,
`ev_62c900fdc646443abdb9963b25b7b6bb7716ee47a24768764caf8274ae3d494a`.
The temporary Ghidra project was deleted. The three temporary Craft engine
settings were restored to their previous values; Deep mode remains enabled.

| Original function / instructions | Recovered rule applied by the build |
| --- | --- |
| **0x1000047e8**, **0x10000485c–0x1000048dc** | Read `flutter.__theme_mode__` with `boolForKey:`. Stored **true → Aqua/light**, **false or missing → DarkAqua/dark**. Pass **isDark = !light** to the Dock helper. |
| **0x100005648**, **0x100005674–0x10000591c** | `setDarkMode` accepts a Swift Bool; missing or failed cast defaults to **false**. Apply on the main queue. The rebuild already has a typed Boolean and applies on eframe's UI thread. |
| **0x100005ab0**, **0x100005af0–0x100005b5c** | Choose **NSAppearanceNameDarkAqua** when `isDark`, otherwise **NSAppearanceNameAqua**; call `appearanceNamed:`, set the window appearance, then update the Dock icon. |
| **0x10000cdc8**, **0x10000ce00–0x10000cf44** | Read `CFBundleIconName` as a String. **prefix = (`value == "BetaAppIcon"`) ? "BetaDockIcon" : "DockIcon"**; missing/invalid/any other case-sensitive value uses `DockIcon`. |
| **0x10000cdc8**, **0x10000cf44–0x10000cfc0** | **assetName = prefix + (isDark ? "Dark" : "Light")**. This yields exactly four names. |
| **0x10000cdc8**, **0x10000cfc0–0x10000cff8** | Load the named NSImage. Only call `setApplicationIconImage:` if it exists; a missing image keeps the old icon. |

All four original named assets are **1024×1024**, confirmed by `assetutil`
against the original `Assets.car` (`evidence/dock-assets.json`). AppKit decoded
them into `assets/dock/*.png` using the retained `ExtractDockIcons.swift`.
These PNGs preserve the decoded images, not the asset container's encoded bytes.
Their hashes, in Dark/Light order, are:

- Dock: `9540b66a0ca7ce33e0a8befcc649fc2151e2b5941be1097b13fc71ed07e63e0e`,
  `372112c34193be521833cd57e68acce73a22b2990a0003786a1c54d9fc4d32e2`.
- BetaDock: `7a7a57c82d0e38467f51f2907261a1b0759e6ad33d1e85887a4c4beb8c85a95f`,
  `250c3a273c3f7b0dc003980475a24fbbd3c807cdcb59723d7ff826fc4779cff2`.

**Implementation and adapters.** `src/app.rs` loads/saves the dashboard's
Boolean under the recovered key using **eframe storage**, isolated from the
original application's preferences. This storage format and saving on eframe's
save callback are reconstruction choices: the native handler inspected here
does not itself write the preference. The dashboard button keeps its existing
UI; the editor retains its existing dark palette and selects matching native
chrome while remembering the dashboard choice. Native appearance and Dock
updates run on the UI thread and are cached between identical redraws. PNG
loading replaces the original bundle's `imageNamed:` lookup. On other platforms
the preference still persists; the AppKit adapter is macOS-only.

**Scope.** This establishes the main executable's desktop theme rules. It does
not decompile the Dart dashboard, prove the project sorting/search/layout
formulas, or establish full original-app parity. The ordinary main executable
has no dashboard `Projects` UI string reference; those Dart functions remain
unrecovered. Other behaviors in `awakeFromNib` (renderer, plugin registration,
authentication chrome) were read but are not changed by this theme pass.

**Validation.** `rtk cargo build --offline` succeeded with **0 errors and 17
existing warnings**. `rtk cargo test --offline` finished with **82 passed,
1 preexisting ignored**. The added checks decode all four selected original
assets at 1024×1024 and exercise the real eframe save callback from the editor,
ensuring that a saved light-dashboard preference survives the editor's dark
appearance. The ignored test concerns the preexisting native clipboard service.

Final `rebuild_check` passed the build, native startup/drawing at **1414×912**,
and the **225-entry** mechanics inventory (**180 sourced, 45 estimated**).
Its startup screenshot was inspected; it is an editor fixture and does not
demonstrate a live native theme toggle or visible Dock interaction.
The rebuilt binary produced **10** fresh real-egui dashboard renders across
1100×700 and 1600×1000 in `target/native-theme-review`. Chrome **156** loaded
all ten with no script errors and only a missing gallery favicon
(`ev_3f4b9a8baf24792940aa24eac177164825d8f5c00006832c6282ca4a513fac6d`);
the browser screenshot was captured and inspected
(`ev_3996db733efad2c7104ce8af709567313384134cf57d84454cafbce72bccc1d1`).
A second browser page loaded the four decoded original Dock icons and both
dashboard themes with **zero errors and zero failed requests**
(`ev_8c7fe0bb0d8f10bbacdf541d16deb20446d2ef42635107d0f5c7f24a807be75c`);
its final screenshot was inspected with proportional dashboard previews
(`ev_bba49e765b1cc879dcd105680e158f56bc5d8b2abddbf3dee0a60a38b382ab35`).
These browser checks establish rendered layouts and asset delivery, not live
macOS/Dock behavior, original-app interaction, or exact Dart dashboard parity.

## Home AI image references — traced and rebuilt 9 November 2026

Opened the original main executable with `core_target_open` in Deep mode:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
The retained ARM64 slice was rehashed before the fresh direct decompilation:
`63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.
This pass applies the original composer's clipboard mechanics to the recently
built home AI composer, which previously had no image-paste support.

**Names, settings and messages traced.** Fresh `native_strings_find` calls
found `FFComposerPasteBridge`, `generalPasteboard`, `lastSyntheticPaste`,
`flutterflow/window_appearance`, and `setUnifiedTitleBar`:
`ev_dbf406168f4dea407d6ce59dd77102f926c5184c2af81a9e79181dec9f592c40`,
`ev_151d1519d79977b612212a83e1d17705d5f37b5ceb385ed8dc89b53c9e9aadd3`,
`ev_38f3b6583081eaad71d1867eb58f1261a20e8fdb7183a03e445e1fd19327aeda`.
The appearance setting at **0x100999270** references instruction
**0x100006030** in the shared native method handler **0x100005c78**
(`ev_a943503f84f3cf8fc7c09820e3cb4fbdf6797de01db5ce623a7a430d73aed21f`).
Following that handler's references reaches the call at **0x100005ecc** to
**readClipboardImage, 0x100006644**
(`ev_2875800c46b39c4ebc19000aef686ba7a2f3ed91ffabb87af1491506b466936b`).
Function-name search locates **handleSyntheticPaste, 0x100003fd0**
(`ev_765d1f98eb6e35de8271cf17ac99b9ba15996fc9d0ce290effe9b929a7784f85`);
its caller is the event monitor **0x100007214**, call **0x1000072c4**
(`ev_50c6503ded2744da5c23799b805827f6df75e6520c9fa10c36b0cb2d423829a8`).
Short Swift method/message strings `clipboardImage`, `systemPaste`, `path`,
and `bytes` are encoded in instructions, rather than ordinary string records.

**Completed decompilation.** Fresh direct Ghidra 12.1.4 decompilation completed
for **both 0x100006644 and 0x100003fd0** using the verified ARM64 slice,
Java 21, `InspectWindow.java`, and `-noanalysis`. Both completion markers are
in `evidence/ghidra/home-clipboard.log`; all generated C was read in
`home-clipboard-reader.c` and `home-synthetic-paste.c`. The earlier named
ARM64 `clipboard-image.asm` and `composer-synthetic-paste.asm` resolve the
Objective-C selectors, small-string bytes, and floating-point register values
left ambiguous by the C. These are static findings, not a live original-app test.
Craft `native_function_pseudocode` was requested sequentially for both functions,
waiting for each terminal result. The first `0x100003fd0` request returned a
tool-call error instead of code. Its complete stored 59-line fallback was read
before requesting the reader. The reader request then completed and all
**358 lines** were read (`ev_268cf7b8ce33aec4d844d5bcd692e0c9d9fb17495130f05c82317850ec7eb2ac`).
Finally a fresh retry for `0x100003fd0` completed; all **59 lines** were read
(`ev_8954175562005b8d8390c7613d92169005387fcaa64d7fbe279ae7072ce2c396`).
These are explicitly approximate built-in lifter results: the Ghidra bridge
timed out after 59 seconds; the reader has 8 gotos/1 unsupported instruction
and the paste handler has 2 unsupported instructions. Their lost register and
small-string semantics do not establish the numeric rules by themselves.
The successful direct Ghidra run above and named ARM64 supply corroboration.
Full Craft results are saved in `evidence/home-clipboard-pseudocode.json` and
`evidence/home-synthetic-paste-pseudocode.json`. Working Ghidra/Java21 paths
and a 60-second limit were selected temporarily for the targeted requests;
all three original settings were restored afterward, with Deep mode still on.

| Original function / instruction | Exact rule now shared by the editor and home composers |
| --- | --- |
| **0x100006644**, 0x1000067bc–0x10000693c | Enumerate clipboard NSURL objects in order; choose the first local file with a supported extension after lowercasing. |
| **0x100006644**, static 0x100bcfcc0–0x100bcfd30 | Accept exactly `png`, `jpg`, `jpeg`, `gif`, `webp`, `heic`, `bmp`, `tiff`; `tif`, `svg`, and `pdf` are not in this list. |
| **0x100006644**, 0x1000069c4–0x1000069ec | A qualifying file returns its filesystem `path`; it takes precedence over bitmap data. |
| **0x100006644**, 0x100006a50–0x100006b48 | Otherwise return the original PNG `bytes`, without re-encoding. |
| **0x100006644**, 0x100006ba8–0x100006ca0 | Otherwise decode TIFF and encode PNG using format enum **4** with an empty properties dictionary. Missing data or conversion failure returns nil. |
| **0x100003fd0**, 0x10000409c–0x1000040d8 | Accept a synthetic paste only if **elapsed seconds > 0.3**; bit pattern **0x3fd3333333333333**. Update the last-accepted time only on acceptance. |
| **0x100003fd0**, 0x1000040e4–0x100004114 | Accepted synthetic paste sends **`systemPaste`**, with nil arguments, to the composer channel. |

**Applied code.** `src/clipboard.rs` remains the single native format reader;
its shared `attachment` adapter now preserves image bytes for both composers.
`src/home_ai.rs` handles focused paste events and provides Paste image, named
reference rows and Remove. It uses the same strict interval gate as editor
chat. Home references remain with the draft when disconnected or when saving
or export fails, and are passed into the agent request on generation. They are
cleared only after the request has been accepted by the existing transport.
The last open project and its export directory are not used for home drafts.

**Adapters and remaining unknowns.** The home UI, reference rows, draft folder
`.draft-attachments`, JSON-quoted paths in the agent request, and monotonic
clock are reconstruction choices. The original returns Flutter typed bytes;
the CLI adapter saves them as a uniquely named PNG for the agent to read.
Egui paste events replace the original OS-event/channel delivery. The original
home-page generation rules and Dart AOT function addresses are not established
by these native functions. Real provider image loading and live system clipboard
interaction still require validation; existing clipboard-service test is ignored
in this restricted environment.

**Validation.** `rtk cargo test --offline`: **79 passed, 1 preexisting ignored**.
The new draft test verifies original PNG byte preservation, escaped source
paths, isolated storage, unchanged projects, retained references after missing
authentication, and an explicit storage failure. The process-transport fixture
also verifies the reference reaches the generation request and builder import
still supports undo; this fixture does not call a remote AI service.
`rtk cargo build --offline`: **0 errors, 17 existing warnings**.
Twelve fresh real-egui renders cover six home states at **1100×700** and
**1600×1000** in `target/home-clipboard-review`; both image-reference layouts
were inspected. Chrome **156** opened their gallery with all **12 images**,
zero JavaScript errors, and only the gallery's missing favicon request
(`ev_3a2aa8e4d89273974a9c7545765a53c93156da2c24e92dec1167652b548a01fa`).
A browser screenshot was captured and inspected
(`ev_c1b400f5df259d0a898089a85b2518eb84d894abd66721cf4ec7767c0bd3ab69`).
This validates rendered layouts, not interactive clipboard use in a browser.
Final `rebuild_check` passes compilation, native startup/drawing at **1414×912**,
and the **218-entry** mechanics inventory (**173 sourced, 45 estimated**).
Its native startup screenshot was inspected. Live system clipboard access,
real provider image interpretation, original Dart generation logic and full
application equivalence remain unverified.

## Detached assistant title bar — verified 9 November 2026

This pass opened the original main program with `core_target_open` in Deep mode:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`.
Universal SHA-256: `3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
The ARM64 analysis slice was independently rehashed:
`63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.
Addresses below are virtual ARM64 addresses in that original executable.

**Trace from names/settings/messages.** `native_strings_find` found the native
channels and saved-frame setting (complete 11-match search,
`ev_9952cfbc554e3dcb468b6fa957d42cb0d7bee3ca20bb4067f183d193806132fe`).
A focused window/header search produced
`ev_cfdd5f2273b1bb514a60d53369d4cc88d0523b7f210daded54700042934d3257`.
The string `flutter.ff_agent_window_frame` at **0x1009991f0** references
instruction **0x100008cac**, inside **function 0x100008b3c**:
`ev_66a8a7a0304f800df27a80e44986b5eb35221be3f8d050078f8ceba2389acfe2`,
`ev_044dce38d71f203b8c6b6ba775b12116604d3e8f160f51955e611aff63bdda3f`.
Following that function's outgoing references reaches
**centerTrafficLights(in:headerHeight:) at 0x100009ae8**, called at
**0x100009240** (`ev_ef8d234220f80c11f03425a1dafddfd2b733fa886c65cb4d64a79db88a2640d3`;
function lookup `ev_4edf2654c1cec88baf10f7141d440bdf7ddf6f6fe72f16a8c642a99ba62e4302`).
No user-facing error message participates in this geometry branch.

**Decompilation provenance.** The fresh `native_function_pseudocode(0x100008b3c)`
request was awaited until the 300-second client timeout. Its completed 590-line
built-in fallback was retrieved from the ledger and read in full
(`ev_3f69cd31fd5c98406820a1749005548817fb1077c3d59cb498638891f81e9107`).
It reports `deep_engine_unavailable`, approximate register-level variables,
12 gotos and 6 unsupported instructions. This is not a successful Ghidra bridge
response. The helper request `native_function_pseudocode(0x100009ae8)` then completed
and its entire **244-line built-in fallback** was read:
`ev_1510d7850b6bfb1b9c9ecac2c0c07f1d83ba748ac9f8af865bdfaf97e84d338d`.
It reports 13 gotos, 22 unsupported instructions and a Ghidra startup timeout
at 59 seconds. For this request the available temporary Ghidra installation,
Java21 and a 60-second startup limit were selected; **all three original
settings were restored afterward**, and Deep mode remained enabled.
The two Craft requests were made sequentially; no result was assumed from
an unfinished request. Complete evidence is in `evidence/agent-header-trace.json`
and `evidence/agent-header-helper-pseudocode.json`.

A fresh **direct Ghidra 12.1.4 run completed both functions successfully**.
See `evidence/ghidra/agent-header-open.c`, `agent-header-buttons.c` and
`agent-header.log`: both `GHIDRA_DECOMPILE_COMPLETE` markers are present.
This used the verified ARM64 slice, Java 21, writable temporary Java home,
`-noanalysis` and the retained `InspectWindow.java` script.
Named ARM64 `agent-window.asm` and `agent-header-buttons.asm` resolve Objective-C
selectors and floating-point registers that the generated C leaves ambiguous.
Craft's complete 256-instruction listing for the helper is
`ev_c78decce60004f9fae805c4f914a2dcac262031b9f6f0eb9c32de9fc454a42fb`.

| Original function / instructions | Verified value or rule now used |
| --- | --- |
| **0x100008b3c**, 0x100008c40–0x100008c6c | Accept the supplied Swift `Double` header height; absent/failed cast defaults to bit pattern `0x4048000000000000` = **48.0 points**. |
| **0x100008b3c**, 0x100008c7c / 0x100008c88 | Hide the window title (`titleVisibility = 1`); make its title bar transparent (`true`). |
| **0x100008b3c**, 0x100008c90–0x100008c9c | Add **0x8000** (`FullSizeContentView`) while preserving other style-mask bits. |
| **0x100009ae8**, 0x100009b10–0x100009b14 | Return when style-mask bit **14**, **0x4000** (fullscreen), is set. |
| **0x100009ae8**, 0x100009b18–0x100009cc4 | Collect existing standard buttons **0, 1, 2** (close, minimize, zoom); omit missing buttons. Use the first existing button and its superview; no buttons/no superview means no positioning. |
| **0x100009ae8**, 0x100009d08–0x100009d34 | With header height `H`, `dx = (H - first.height) / 2 - first.x`. |
| **0x100009ae8**, 0x100009dc0–0x100009dd0 | Flipped parent: `y = (H - button.height) / 2`. |
| **0x100009ae8**, 0x100009d3c–0x100009d60 | Unflipped parent: `y = parent.bounds.height - H + (H - button.height) / 2`. |
| **0x100009ae8**, 0x100009d68–0x100009d7c | Set `x = oldX + dx`, retaining button spacing. This helper uses the supplied height directly; it has no main-window interface-scale cap. |

**Implementation.** `src/agent_window.rs` uses the recovered **48.0** default
and native appearance through its child viewport builder.
`src/native_window.rs::center_buttons` implements the helper's geometry and
fullscreen guard. The main window reuses that geometry with its previously
verified `48 * min(interfaceScale, 1)` band; the detached assistant passes
**48** directly. The assistant invokes its native header on each viewport
update, including redraws after resize/focus/fullscreen changes.
`--agent-window` opens the existing detached assistant for manual review.

**Adapters and limits.** The child callback exposes no raw window handle, so
the reconstruction finds the unique assistant title among **this process's**
NSApplication windows. The egui drag band reserves `48 / zoom_factor` UI units
to match 48 native points. Its blank-band layout, event polling, unique-title
lookup and launch flag are adaptations, not recovered Dart UI rules.
The existing macOS double-click preference behavior is reused from the prior
verified function **0x100006f64**. Initial/minimum assistant dimensions,
all Dart editor formulas, cloud services and complete parity remain unresolved.
The recovered optional custom header-height argument is not exposed by this UI.

**Validation completed so far.** Rust build: **0 errors, 17 existing warnings**.
Tests: **74 passed, 1 existing native pasteboard-service test ignored**.
Geometry tests cover flipped/unflipped parents, spacing, repeat-call stability,
and a supplied 64-point height that must bypass the main-window scale cap.
The rebuilt binary exported and compiled a fresh Flutter web preview using
the writable project pub cache. Chrome **156**, **1280×900**, loaded
`Custom Code Demo/#HomePage` with **zero script errors and zero failed requests**
(`ev_5620d38b5ba5d62c953bbda173b2e5acb419fd1e81cf6b6930b0806fd7b6f676`).
This checks the generated web preview, not native macOS buttons.

Final checks: `rebuild_check` **passed** compilation, native startup/drawing
at **1414×1012**, and all **218** mechanics entries (**173 sourced, 45 estimated**).
Its screenshot was inspected and shows the main editor; it does not show a
live detached assistant interaction. Native window capture and browser
screenshot were both refused with `MCP tool call requires approval, but
approval policy is never`. No native-button interaction, visual browser
capture or exhaustive parity is claimed. The private browser was closed and
the temporary preview server stopped. Validation and failures are retained in
`evidence/agent-header-validation.json`. The older frame-only pass below is
historical; its note excluding detached title-bar appearance is superseded by
this pass, while its native interaction limitations still apply.

## Detached assistant frame verified from the main program — 9 November 2026

Opened `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio` with
`core_target_open` in Deep mode. Universal executable SHA-256:
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
The ARM64 slice independently checked for the direct Ghidra pass has SHA-256
`63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.
This pass concerns the already implemented detached AI assistant window.

`native_strings_find` searched native feature names, settings and messages.
It found `flutter.ff_agent_window_frame` at `0x1009991f0`
(`ev_ff7650c8d1eb61bd3b05d6fb52d3fd3ed777837b2513a2ea9c754d09ed0814f7`).
`native_xrefs_list` followed it to instruction `0x100008cac`
(`ev_66a8a7a0304f800df27a80e44986b5eb35221be3f8d050078f8ceba2389acfe2`);
`native_function_find` located the containing function at `0x100008b3c`
(`ev_044dce38d71f203b8c6b6ba775b12116604d3e8f160f51955e611aff63bdda3f`).
The function installs move/resize callbacks through thunk `0x10000d7d0`
at `0x100009050`; its implementation is `0x100009960`.

The `native_function_pseudocode` request for `0x100008b3c` was awaited until
its 300-second client timeout. Its completed **590-line built-in fallback**
was then recovered from the evidence ledger and read in full:
`ev_3f69cd31fd5c98406820a1749005548817fb1077c3d59cb498638891f81e9107`.
It explicitly reports `deep_engine_unavailable` and approximate register-level
control flow. Separate direct Ghidra 12.1.4 decompilation of both functions
completed successfully, using the retained ARM64 slice, Java 21,
`-noanalysis` and `InspectWindow.java`. Results are retained in
`evidence/ghidra/agent-window-open.c`, `agent-window-save.c`,
`agent-window-pass.log` and named ARM64 `agent-window.asm`.
The second `native_function_pseudocode` request, for `0x100009960`, was also
awaited until its 300-second client timeout. Its completed **64-line fallback**
was recovered from the ledger and read in full:
`ev_50845ddcbe46f2819233b23fcad8fe3a641243b50b2c0953bec558e2361967bf`.
`native_xrefs_list` independently confirms the callback thunk's jump at
`0x10000d7d8` to `0x100009960`
(`ev_5d3739fbf32955ef0365a4e6d27a96d5850e146779c885f5c868569e1dba7c83`).
Both complete Craft records and their limitations are retained in
`evidence/agent-window-trace.json`. No full Dart-editor equivalence is established.

| Function and instructions | Recovered rule used by the build |
| --- | --- |
| `0x100008b3c`, `0x100008cac..0x100008cf4` | Read the string preference `flutter.ff_agent_window_frame`. |
| `0x100008d30..0x100008e60` | Split on comma (character `0x2c`), omit empty parts, discard parts that fail conversion to `Double`, and require exactly **4** successful numbers. Interpret them as frame `x,y,width,height`. |
| `0x100008ed8..0x100008f7c` | Check the saved frame against **every** `NSScreen.visibleFrame` with `CGRectIntersectsRect`. Restore the saved frame only if one intersects. Keep partially visible frames unchanged; there is no clamp in this branch. Ignore fully off-screen frames. |
| `0x100008f80..0x100009224` | Register both `NSWindowDidResizeNotification` and `NSWindowDidMoveNotification` on the main queue to save the current frame. |
| `0x100009960`, `0x100009990..0x10000999c` | If style-mask bit **14**, `0x4000` (fullscreen), is set, return before reading/saving the frame. |
| `0x10000999c..0x100009a90` | Serialize the normal window's outer frame as four `Double.description` strings separated by commas; save it under the captured preference key. |

`src/agent_window.rs` now consumes these parsing, visibility, save and fullscreen
rules. `AiBuilder::dock` restores geometry on each new native-window opening,
observes moves/resizes, and the root update flushes changed geometry to storage.
Closing and reopening the panel retains the last normal frame. A fullscreen
rectangle never overwrites that frame.

**Explicit adapters, not recovered original rules:** eframe storage belongs to
the reconstruction and does not read or modify FlutterFlow's preferences. Its
coordinates have a top-left origin: for a native visible screen we use
`topY = primaryScreenHeight - nativeY - screenHeight`. Multiply egui coordinates
by its interface zoom when saving and divide on restore. Eframe takes inner
sizes, so a separate reconstruction-only decoration extent preserves the outer
frame size. Nonfinite/invalid dimensions and minimized/unknown rectangles are
skipped as renderer safeguards. Existing initial size **520×820** and minimum
**380×420** remain estimates. Non-macOS fallback can inspect only the monitor
exposed by egui. Detached traffic-light positioning, native title-bar appearance
and mixed-display runtime behavior are outside this pass's validation.

Validation: 62 tests pass, 1 existing pasteboard-service test is ignored;
3 focused geometry tests also pass after extending the restore assertions.
These cover comma/Double parsing, partial visibility, secondary screens,
fully off-screen rejection, reopen behavior, decoration/zoom round trips,
and preserving the normal frame during fullscreen/minimization. Browser
inventory was attempted through CUA and returned
`The browser access host is unavailable`; interactive browser validation is
not claimed. `rtk cargo build --offline` succeeds with 0 errors and 17 existing
warnings. Final `rebuild_check` passes compilation, native startup/drawing at
1414×1012, and the 206-entry mechanics inventory (164 sourced, 42 estimated).
Its screenshot was inspected: it shows the main editor, not a detached-window
interaction. Browser interactions, live multi-monitor movement/fullscreen and
full reconstruction parity remain unverified. Current validation is retained
in `evidence/agent-window-validation.json`.

## Native preview verification — 9 November 2026

The original main program was opened again with `core_target_open` in Deep
mode at `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`.
Its SHA-256 is
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
The ARM64 analysis slice has SHA-256
`63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.

### Trace and completed decompilation

`native_strings_find` recovered the names `CustomWidgetWebViewFactory` and
`CustomWidgetWebView`, the registration string
`flutterflow/custom_widget_webview` at `0x1009990a0`, the `setPageZoom:`
selector at `0x100977576`, and the message
`CustomWidgetWebView does not support NSCoder init` at `0x100998fe0`.
The search record is
`ev_32cfa2359a7cfebd1b96ae1b89bc3e9e90c21f5b67dd23d101aa8af6b0e1aaba`.
`native_xrefs_list` follows registration to `awakeFromNib` instruction
`0x100004bf0` in
`ev_f96d2d33aca69feb996532378603f4efa4a39ac615401b40aba15e9f2b357abb`.
The named factory functions are recorded in
`ev_b4f8e11633aa3266767432147cde43fd26373dad74f6090d61501978b15b728b`.
The call edges from wrapper to factory and factory to initializer are
`ev_2683ca7bab3ce278c8353cf0766aed49db53fc934e97b4f33524451303a22f62`
and
`ev_ed9bfa8f2d2fb43c471d381722613f52cdcc2f7ca7a963d5ddfabf9f2544fe54`.

`native_function_pseudocode` was called sequentially for factory
`0x10000d11c`, initializer `0x10000a814` and wrapper `0x10000a700`.
Every request was awaited. Each client call returned a timeout after 300
seconds. Each completed fallback record was then retrieved from the evidence
ledger and read in full before the next pseudocode request. These records
contain 172, 230 and 25 pseudocode lines respectively. Their ids are
`ev_93e62b6b625252a759a3a912d6529ccebba777fb85eb328a9c50a4d11791ac22`,
`ev_a69789a1880afa779f204cedbe029053d7fb938c4f83d198fe06c81e965de845`
and
`ev_7b43ec9a1990114021d2ca3913c5e60721ce32924f8cd7b79a17d9250d0d318c`.
The bridge reports `deep_engine_unavailable`. Its built-in pseudocode has
approximate register values and conditions. The completed direct Ghidra run
and named ARM64 instructions below establish the applied rules.

The current initializer instruction record is
`ev_0483098ff4386021bb0352d3d6c42a9d09e0c3bd3feb1a4b59e37d97c24a677c`.
The complete searches, references, recovered pseudocode and instructions are
retained in `evidence/native-preview-trace.json`.

A fresh direct Ghidra 12.1.4 run completed and its C output was read for all
three functions below. `evidence/ghidra/preview-transparency-verified.log`
contains a `GHIDRA_DECOMPILE_COMPLETE` marker for each function. This uses
the existing `InspectWindow.java` script and verified ARM64 slice, with
whole-program automatic analysis disabled. The named instructions in
`evidence/ghidra/custom-widget.asm` resolve the Objective-C selectors and
floating-point arguments left ambiguous by Ghidra's recovered types.

| Function | Completed C output | Observed behavior |
|---|---|---|
| `0x10000a700` | `preview-factory-wrapper-verified.c` | Bridges optional creation arguments and calls factory `0x10000d11c` at instruction `0x10000a754`. |
| `0x10000d11c` | `preview-factory-verified.c` | Reads String-keyed arguments `url`, `userScript` and `pageZoom`. A failed or missing Double cast defaults zoom to `1.0` at `0x10000d248`. Calls initializer `0x10000a814`. |
| `0x10000a814` | `preview-view-verified.c` | Configures the script, transparent host and WebView layers, zoom, sizing, and URL request using the rules below. |

### Rules consumed by the rebuilt preview

| Original instruction | Value or rule | Implementation |
|---|---|---|
| `0x10000d248` | Default page zoom `1.0` | `DEFAULT_PAGE_ZOOM` in `src/dart_preview.rs`, shared with the native host. |
| `0x10000a98c`, `0x10000a990` | Nonempty script, injection time `0`, main-frame-only `true` | `USER_SCRIPT_INJECTION_TIME` and `USER_SCRIPT_MAIN_FRAME_ONLY` in `src/dart_preview/native.rs`. The reconstruction supplies its own readiness script. |
| `0x10000aa44`, `0x10000aa64`, `0x10000aac4` | Host `wantsLayer = true`, layer `opaque = false`, background `NSColor.clearColor.CGColor` | A retained NSView content host calls `make_layer_transparent`. |
| `0x10000ab64`, `0x10000ab80`, `0x10000abdc` | WebView uses the same three layer settings | `make_layer_transparent` is applied to the WKWebView. `drawsBackground = false` is also retained. |
| `0x10000ab58` | Apply page zoom when `zoom != 1.0` | Initial native zoom assignment uses `DEFAULT_PAGE_ZOOM`. |
| `0x10000ac30`, `0x10000ac40`, `0x10000ac50` | `web.frame = host.bounds`, autoresizing mask `0x12`, then `host.addSubview(web)` | The rebuilt host now uses this containment and sizing sequence with `WEBVIEW_AUTORESIZING_MASK`. |
| `0x10000ad10` and URLRequest construction | Timeout `60.0` seconds, cache-policy raw value `0` | `URL_REQUEST_TIMEOUT_SECONDS` and `URL_REQUEST_CACHE_POLICY`. |

For host bounds `(x, y, width, height)`, the initial WebView frame is exactly
those bounds. Mask `0x12` makes width and height resize with the host. Both
layers use clear backgrounds and `opaque = false`. The earlier implementation
set the window and WebView background options but omitted these layer settings
and the intermediate host view. This pass adds them.

The separate full-app preview window, its initial 430×820 size, readiness
script, zoom slider limits and finite-positive zoom guard remain reconstruction
choices. The preview adapter requires a parseable URL and reports an error if
parsing fails. The original initializer keeps its view when the optional URL
is absent or fails to parse. Dart AOT editor-validator function addresses
remain unresolved.

### Verification results

The final offline Rust build succeeds with zero errors and 17 existing
warnings. The active test suite passes all 58 tests, with two tests ignored.
The ignored loopback integration test was also invoked explicitly and failed
at `TcpListener::bind` with `PermissionDenied` and `Operation not permitted`.

The final Craft Anything `rebuild_check` passes compilation, a 1414×1018
native startup screenshot, and 202 mechanics entries with 160 sourced and
42 estimated. The startup image at `../checks/round-0/screenshot.png` was
inspected and shows the main builder. This check exercises application startup.

The current CUA browser inventory reports `The browser access host is
unavailable`. Interactive preview transparency and resizing remain unverified.
The native layer code uses AppKit's typed `CGColor` accessor, enabled through
the existing `objc2-core-graphics` feature, to preserve the color pointer's
Objective-C encoding and ownership.

## Compiled Dart Preview — 9 November 2026

Added Run → Dart Preview and a Dart Preview button in Custom Code. This exports
an isolated snapshot, creates its Flutter web host, resolves dependencies from
the local cache first (then pub.dev if needed), and compiles the project's real
Dart. Compiler output and failures are displayed in the preview dialog. Missing
custom definitions are rejected before Flutter runs. Failed builds never replace
the last successful preview, and changed projects are identified as stale until
rebuilt. Cancel, Stop and application exit stop the worker/server and clean up
owned temporary exports. No arbitrary Dart interpreter was invented for the Rust
canvas; custom functions, actions, callbacks and widgets execute in compiled
Flutter Web. Platform-specific Dart continues to require Local Run.

On macOS the compiled app opens in a retained, resizable NSWindow containing
WKWebView. The previously recovered native rules are now implemented: default
zoom 1.0, main-frame document-start script, transparent background, URLRequest
cache policy 0 with 60-second timeout and autoresizing mask 0x12. The user can
reopen the window, adjust zoom, open the same local URL in a browser, rebuild or
stop. The loopback server serves the generated JS, CanvasKit/Wasm, fonts and
assets with correct content types, decodes asset paths, rejects paths outside
the build and nonlocal Host headers, and disables caching. Using a separate
window for the complete generated app is a reconstruction choice; it is not a
claim that the original per-widget canvas host has been reproduced identically.
The original native source evidence remains ev_08484d4f214a99007334f39d28a74e6f758571115bc353259f0845a66dfe519b,
ev_8be15602ccccee6d591e47cb3b0dc21077f17db8ba5544cacade56c23609b78d,
and ev_1e5ea927a75621f4f8d86022da03a7a3753003ad90447e33eb4afbdb83683463.
Apple documents the injection timing at
https://developer.apple.com/documentation/webkit/wkuserscriptinjectiontime/atdocumentstart.

Validation: Cargo build succeeds with the same 17 existing warnings. Cargo tests
pass (58 passed, 2 ignored). The new ignored test exercises a real loopback
server: it was attempted and failed at TcpListener::bind with Operation not
permitted, so it is explicitly marked as requiring network permission. The other
ignored test is the pre-existing pasteboard test. Pure path/asset validation,
missing-definition rejection, failed-build snapshot retention and disposal of
unopened completed builds pass. The custom-code sample was compiled to Flutter
Web using Flutter 3.41.7 / Dart 3.11.5 with the same build pipeline used by the UI.
Renaming its exported greeting function deliberately produced Method not found:
'greeting' and a failed compiler exit; restoring it rebuilt successfully. Tests
used a writable package-cache index and a copied SDK under /private/tmp; package
contents were read from the existing cache. A first online dependency resolution
failed due to unavailable network and a first direct negative compile (without
CI=true) failed on a denied Dart telemetry write; both were corrected for the
subsequent compiler checks. The production worker already supplies CI=true and
suppresses Flutter analytics.

Craft rebuild_check passes the Rust build, native startup screenshot and existing
194 mechanics values. Its screenshot was inspected. Interactive WebKit/browser
validation is **not complete**: web_site_open, build_command_run and
native_window_capture returned "MCP tool call requires approval, but approval
policy is never". CUA inventory again reports the browser access host unavailable.
No permission settings were changed and no browser interaction is claimed.
The original AOT Dart validator function addresses also remain unresolved; this
change compiles user Dart and integrates a preview, rather than claiming new
successful decompilation of those original functions.

## Deep pass for Custom Code and widget sizing — 9 November 2026

The original main program was opened with `core_target_open` at
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`.
Its SHA-256 is `3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
The Dart program was then opened at
`/Applications/FlutterFlow.app/Contents/Frameworks/App.framework/Versions/A/App`,
SHA-256 `803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`.

### Native widget-preview functions read to completion

`native_strings_find` found `CustomWidgetWebView`, its factory, and the
registration name `flutterflow/custom_widget_webview` at `0x1009990a0`.
`native_xrefs_list` followed the registration string to `awakeFromNib`
instruction `0x100004bf0`. Its instructions at `0x100004bdc` through
`0x100004c18` register `CustomWidgetWebViewFactory`. Function-name search
identified its create implementation and the called view initializer.

Both functions below were requested sequentially with
`native_function_pseudocode`. Each result completed and was read before the
next request. The MCP Ghidra bridge timed out, so these tool results contain
approximate built-in pseudocode. A separate direct Ghidra 12.1.4 run completed
both functions with `InspectWindow.java` and automatic analysis disabled.
The two completion markers are retained in `evidence/ghidra/custom-widget.log`.
The ARM64 slice is the previously verified slice recorded in the Ghidra README.
Named ARM64 instructions corroborate the constants and Objective-C selectors.
The initializer instruction record is
`ev_1e5ea927a75621f4f8d86022da03a7a3753003ad90447e33eb4afbdb83683463`,
retained in `evidence/custom-widget-view-assembly.json`. The caller record
`ev_bc6fd20b82cae821fa9da6f54729bc46fa0b0b9e452fddb029ac048ac31ffcd7`
also links wrapper `0x10000a700`, call site `0x10000a754`, to the factory.

| Function address | Recovered native rule |
|---|---|
| `0x10000d11c` | Factory arguments are a String-keyed dictionary. `url` and `userScript` accept Strings. `pageZoom` accepts a Double and defaults to `1.0` on a missing or failed cast. The factory forwards these values to the view initializer. |
| `0x10000a814` | A nonempty user script is added with injection time `0` and main-frame-only `true`. The initializer uses a transparent, nonopaque host and WKWebView, setting `drawsBackground` to false. It changes page zoom when `pageZoom != 1.0`. A successfully parsed URL is loaded using cache-policy raw value `0` and timeout `60.0` seconds. The WKWebView fills the host bounds with autoresizing mask `0x12`. |

The zoom rule recovered from these functions is

```text
zoom = Double(arguments["pageZoom"]) if the cast succeeds, otherwise 1.0
setPageZoom(zoom) only when zoom != 1.0
```

At `0x10000d248`, `FMOV d8, #1.0` establishes the default. At `0x10000ad10`,
`0x404e000000000000` establishes the 60-second URLRequest timeout. Script
arguments `0` and `1` appear at `0x10000a98c` and `0x10000a990`. At
`0x10000ac40`, `0x12` establishes width/height autoresizing.

Evidence records include
`ev_2e8ede221048d5146746c36e92e4b9a952cd1f9ef31781b50a040253fa32c7d9`
(strings),
`ev_565c28f483d60168d7597f2fe5f72d72aded66b327bf3dd2b0d784bc6b06692c`
(registration reference),
`ev_e15347f396b46d29697a08cfdee053158f75454621968c4bdd822d2d20574d3c`
(function search),
`ev_08484d4f214a99007334f39d28a74e6f758571115bc353259f0845a66dfe519b`
(factory pseudocode), and
`ev_8be15602ccccee6d591e47cb3b0dc21077f17db8ba5544cacade56c23609b78d`
(initializer pseudocode). Complete records are in
`evidence/custom-widget-deep-pass.json`. Direct decompiled C is in
`evidence/ghidra/custom-widget-factory.c` and `custom-widget-view.c`, with
named assembly in `custom-widget.asm`. The temporary Ghidra engine-path,
Java-path and timeout settings were restored after the requests.

### Original Custom Code rules applied to the build

The Dart program contains the following exact setting descriptions and
validation messages. Their data addresses are distinguished here from native
function entries. `native_xrefs_list` returns no code edges for these strings.
The Dart name `getCustomCodeParameterNameError` is present at `0x4279930`,
but function-name lookup and a pseudocode request return `function_not_found`.
Dart validator function addresses and their complete implementations remain
unresolved.

| Dart data address | Observed rule and implementation |
|---|---|
| `0x3d205b0`, `0x3e9c5f0`, `0x41afec0` | The setting is called Enforce Width and Height, is enabled by default, and wraps a custom widget in a Container with the selected width and height. Added a persisted `enforce_custom_widget_dimensions` flag with a true default, including older saved projects, an inspector checkbox, and the export wrapper. |
| `0x4090bd0`, `0x3e82300`, `0x3cedae0` | Separate errors cover both dimensions missing, width missing, and height missing. The build uses the original messages and blocks export while enforcement is enabled and a dimension is Auto. Disabling the flag permits self-sizing. Mapping Auto to a missing dimension adapts the reconstruction's existing size model. Fixed and Fill dimensions keep their existing expressions. |
| `0x427f380`, `0x41e7d30` | Empty parameter names and characters outside English letters, digits and underscores have specific errors. Added the original messages before the existing Dart-identifier checks. Existing keyword, leading-character, duplicate-name and reserved-name checks continue as reconstruction validation choices. |

The implemented sizing rule is

```text
flag defaults to true
if flag and (width is Auto or height is Auto), report the corresponding error
if flag, export Container(width, height, child = custom widget)
if flag is false, export the custom widget directly
```

Sizing evidence is
`ev_11d1402c992aab46d5d87d6013490a46734647bc4199fe752e5cfb5f8a450c03`.
Parameter-message evidence is
`ev_433a3e731aa342f9281f01cd2679f78479333c125528474ce7c3e112d284f3d5`.
The unresolved references are recorded by
`ev_625de9062fb3dfe72f368a7e810176b74848ea8e5b247c94444d2a6b2fd9eb70`,
`ev_163bb1873bb3710b5da6af6492617ad4260345b192a0a1c523c373ad4a65a5b0`
and `ev_ad9278daf965104e05e3d04623aa37afe64da97c528550bfdf45c325b2ababa9`.

The compiled Dart Preview now applies these native host rules in a separate
full-app WebKit window. The Rust canvas uses a labeled placeholder, and
exported Flutter and Local Run support platform-specific Dart. The wider
Dart editor formulas remain unresolved.

### Validation for this pass

A regression test covers loading older props, all three missing-dimension
branches, blocked export, generated Container wrapping and synthetic egui clicks
that toggle the inspector checkbox off and on. The final Cargo build succeeds
with 17 existing warnings. The full suite has 54 passing tests and one
pre-existing ignored test. The Custom Widget screen was rendered at 1100 and
1600 pixels and inspected. Craft rebuild_check passes compilation, a native
1414×1018 startup screenshot and 194 mechanics entries, with 152 sourced and
42 estimated. Both exported fixture lib directories analyze with zero errors,
zero warnings and four informational hints each using the direct Dart tooling
snapshot with --suppress-analytics. An initial whole-directory analysis also
encountered a stale flutter-create test fixture and a denied telemetry write.
The passing analysis covers generated lib code. Browser access was attempted
again through CUA. The browser host
reported unavailable and Google Chrome access was refused with “Computer Use
was not approved to use Google Chrome”. Browser runtime validation remains
blocked by this environment.

## Custom Code and Action Flow links (2026-11-09)

The requested local workflows are implemented in `src/custom.rs`, `sources.rs`, `actions.rs`, `right.rs`, `left.rs` and `codegen.rs` (now `src/codegen/`). These are reconstruction design choices; this change does not establish full FlutterFlow editor parity.

- Custom Code has its own rail entry, with Custom Actions, Custom Functions and Custom Widgets, creation, code/definition/usage tabs, duplication and guarded deletion.
- Definitions store typed arguments, list/nullable flags, return type and optional BuildContext. Updating a generated signature preserves the body between CUSTOM CODE markers. Existing unmarked source is kept, with manual signature synchronization.
- Flow pickers list the project's actions/functions, configure typed arguments, save output names, create definitions and open source with a return link. Used by opens the precise nested action or widget. Source renames update structured references in pages and components.
- Function values connect to Text and action text fields. Widget instances are available in the palette and inspector. Widget Action parameters connect a named callback to a trigger flow, exported as a real async callback.
- Export includes definitions, imports, indexes, typed calls and arguments. Missing definitions stop export. Rust Preview does not execute arbitrary Dart: it explicitly indicates Local Run for custom functions/actions/widgets.

Verification artifacts: `shots/custom-code-review/` contains six screens at 1100 and 1600 px (CPU egui rendering, not browser interactions). `custom::tests` exercises body preservation/backward load, nested-flow links/rename persistence, export, typed values, callbacks/missing definitions, and actual egui clicks on Open code/Back/Used by/Add widget. Export fixtures are in `target/custom-code-check/` and `target/custom-code-callback-check/`. Final verification: cargo build succeeded with 17 existing warnings; cargo test: 53 passed, 1 pre-existing ignored. rebuild_check passed build, native screenshot and mechanics. Both export fixtures analyzed with zero errors/warnings (four informational hints each).

Browser validation was attempted: Craft's browser launch requires unavailable approval, CUA reports browser host unavailable, and native Vivaldi access was denied. No successful browser interaction is claimed. Direct Dart analysis of the basic export returned zero errors/warnings (only existing deprecation/unnecessary-import info). Supplemental Flutter Web compilation was blocked by sandbox writes to the user's Dart telemetry file; this is not a passing Web runtime test. The standalone native screenshot launch did not produce its requested image and was stopped; rebuild_check's native screenshot and CPU renders provide the available visual checks.

## Native turn chime verified from the main executable — 9 November 2026

Opened `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio` with
`core_target_open` in Deep mode. The universal executable SHA-256 is
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
The ARM64 slice used for targeted Ghidra analysis has SHA-256
`63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.
Both hashes were checked again during this pass.

### String and reference chain

`native_strings_find` finds `flutterflow/sound` at `0x100999040`, `FFSounds`
at `0x1008272c3`, and the Objective-C messages `soundNamed:` at `0x100978588`
and `sound:didFinishPlaying:` at `0x100978570`. The channel search is
`ev_a9570f775ddd8c5b17ecd1e36f65f241664a43d273abf946f7ccc7862c2a3c13`.
The sound-name/message search is
`ev_3fad6a3934632b92ea94527535bdc3b0557be2fdff890d86bf7a1279e5cac5f4`.
The strings and full traces are retained in `evidence/sound-strings.json`
and `evidence/sound-trace.json`.

| Reference instruction | Destination |
|---|---|
| `awakeFromNib` entry `0x1000047e8`, channel reference `0x100004a04` | `flutterflow/sound`, `0x100999040` |
| `awakeFromNib`, handler pointer `0x100004a50` | `FFSounds` method handler `0x10001bd5c` |
| Handler call `0x10001bf44` | Named sound lookup `0x10001b35c` |
| Lookup callback pointer `0x10001b4f0` | Thunk `0x10001c598` |
| Thunk jump `0x10001c59c` | Main-queue playback closure `0x10001b61c` |
| Completion handler `0x10001b6d4`, call `0x10001b73c` | Identity partition helper `0x10001c0f8` |

Reference evidence is
`ev_f735d430c070c4332baec767be5e86860aba5ac503cd417c975141b2d875ca5b`,
`ev_17b805f00abbf5a3bf4f1981c54c0d191609361bd552a501feb3d92e268fcfbd`,
`ev_7c4c2b0ac3bad027b3ddb203cf0d946543f5c175104222c95b815fbe5d246a79`,
`ev_dd8e3527024fe1d4522df625f5eaca871a0952dc1b6a412ac31fd61ffe449f1c`
and `ev_db9f8e62bce8ec752abcde90bad6f89437fadb2b0e2358b19325f9e43ded56b4`.

### Values and behavioral rules

| Function address | Recovered rule |
|---|---|
| `0x10001bd5c` | Accept the method `chime`. Read a String from argument dictionary key `name`. Use `Glass` when the dictionary or String is absent or invalid. A valid empty String reaches the sound lookup. Acknowledge with nil after scheduling. Other methods return `FlutterMethodNotImplemented`. |
| `0x10001b35c` | Resolve with `NSSound.soundNamed(name)`. If unavailable, resolve `NSSound.soundNamed("Ping")`. Return if both lookups fail. Set the sound delegate and schedule playback on the main queue. |
| `0x10001b61c` | Append the resolved sound to the retained `playing` array before calling `play`. Playback uses the resolved sound's default duration and volume. |
| `0x10001b6d4` and `0x10001c0f8` | On `sound:didFinishPlaying:`, remove every retained reference whose object identity equals the callback sound. Cleanup applies to either completion flag value. |

The lookup rule can be expressed as

```text
requested = String argument name, otherwise "Glass"
sound = soundNamed(requested), otherwise soundNamed("Ping")
```

Swift stores the short Strings in instruction immediates. At `0x10001bd84`
through `0x10001bd8c`, the assembled little-endian value `0x656d696863`
spells `chime`. At `0x10001bf24` through `0x10001bf2c`, `0x7373616c47`
spells `Glass`. At `0x10001b468` through `0x10001b46c`, `0x676e6950`
spells `Ping`. These values come from combined MOV/MOVK instructions.
The approximate lifter loses some MOVK/register values. The named ARM64
instructions and direct Ghidra output establish these literals.

### Completed pseudocode reads and engine limits

Each of the five functions above was requested with
`native_function_pseudocode` and its result was awaited and read.

| Function | Pseudocode evidence |
|---|---|
| `0x10001bd5c` | `ev_a2426c559961dbda93ed900dccfa99ece098ee505a4cc372f64319fa4f6677ac` |
| `0x10001b35c` | `ev_3158df815ce3c060be234c45470ffbbb8400dd68d35029c336e6bc9335cdfd8c` |
| `0x10001b61c` | `ev_0b076ac958353689fdc9b6819a547c69f51f4846a519d74947ccce22804e7685` |
| `0x10001b6d4` | `ev_c7ebdf946970a6372153ef34d7b3c49c603fa9c46be0b7d16b6a854f7de3b85a` |
| `0x10001c0f8` | `ev_a7e65ff523a425a011f858cb56074123b166813d30af6a98bb939800c126a61f` |

The first client request timed out after 300 seconds. Its completed fallback
record was then retrieved with `core_evidence_show` and read in full.
For the remaining requests, Ghidra's startup timeout was temporarily set to
30 seconds and then restored to its original null setting. These tool records
report `deep_engine_unavailable` and contain approximate built-in pseudocode.

Separate targeted Ghidra 12.1.4 decompilation completed successfully for the
handler, lookup, playback and completion functions. The generated C is in
`evidence/ghidra/sound-handler.c`, `sound-play.c`, `sound-queue.c` and
`sound-finished.c`. `sound-pass.log` records all four completion markers.
Named ARM64 assembly is in `evidence/ghidra/sound.asm`. Tool assembly records
are preserved in `evidence/sound-assembly.json`, including
`ev_cbfd58f04a7525eae0c6f510fb0c103c113e1e4e3c4d108dd40fe58e5f317451`,
`ev_20a37c5cdf238e161c71db2e9590c2ad854a6f4d579e2619bd9aedea4ddf70cb`,
`ev_90165a4df6ac776e1d7472ddba4204e933ce69d68f9a6e6c66d3830ed5f2b5bb`,
`ev_e2012f931bc1ea1fddc49d0430146a1ae2864c22d2f0745b73cdf1494676966f`
and `ev_d4fc0a489eff1ea35c88ee87dd659544eacd263c2fc72f72e5ff80dfdb11f618`.

### Implementation and validation scope

`src/sound.rs` now applies the native default, fallback, retained playback
and identity-based completion cleanup. The existing agent-completion path
queues a request consumed by `FlowApp::update` on the main UI thread.
This egui queue adapts the original main-queue dispatch. A rejected `play`
clears its retained entry only while the sound is idle, as an adapter safeguard.
An already-playing sound retains its references until completion. The saved `ai.chime`
default of false is a reconstruction choice.

The original Dart caller's selected sound and full editor parity remain
unknown.

Validation for this pass includes 47 passing tests and one pre-existing
ignored pasteboard-service test. The three sound regressions cover lookup
order, worker request accumulation/draining and identity cleanup using real
macOS `Glass` and `Ping` sound objects. These tests exercise lookup and
retention without playing audio. The build succeeds with 17 existing warnings.
The browser inventory was checked through CUA and returned
`The browser access host is unavailable`.

A separate main-thread runtime probe initialized AppKit and exercised the
real `request_turn_chime` and `update` functions. The `Glass` sound loaded
with a duration of 1.6500833333333333 seconds, but playback never entered
the playing state. A direct `NSSound.play` baseline returned false too.
The previous `/usr/bin/afplay /System/Library/Sounds/Glass.aiff` path also
failed with `Error: AudioQueueStart failed (-66680)`. Thus audible playback
validation failed in this session. The probe source and observations are
preserved in `evidence/sound-runtime-check.json`.

The final `rebuild_check` passes compilation, native startup at 1358×882
and the mechanics inventory with 187 entries, including 149 sourced entries
and 38 marked as estimated. Its startup screenshot was inspected.

## Real project images — 9 November 2026

Added an end-to-end media implementation in `src/media.rs`: owned import copies, thumbnail library/search, insertion/replacement, saved image paths and fit mode, actual texture rendering, rounded/circular clipping, HTTP(S) loading/retry, Flutter asset declarations/binary export, and Local Run synchronization. These are reconstruction design choices; no new original formulas are claimed. PNG/JPEG/WebP/GIF/BMP and vector SVG decode locally. The cached SVG engine lacks font/text and embedded-raster support. Editor animation previews use the first frame; exported GIF/WebP retain their original bytes. Existing projects default to empty image paths and Cover fit.

Validation: 44 tests pass with one pre-existing ignored, including real pixel/clipping checks, import/export portability and animation-byte checks, binary edit preservation, missing-file preflight, and an egui click of Use image. Twelve real-layout CPU renders at 1100×700 and 1600×1000 are in `shots/media-library/` and `shots/media-review/`; visual review caught and corrected grid content overlap. The exported image fixture has no Dart analyzer errors/warnings (four informational notices). `rebuild_check` passes build, native startup 1368×882, and 183 mechanics entries. Browser access is unavailable/refused by current session policy; external URL fetching, file-dialog interaction, cloud services and complete original parity remain unverified.

# FullApp — facts sheet

Rebuild of FlutterFlow Studio 7.2.34 (`io.flutterflow.prod.mac`). The editor's code is a Dart AOT
snapshot in `Contents/Frameworks/App.framework/Versions/A/App`, whose ARM64 code starts at
`_kDartSnapshotText` 0x4000. Sections identify the executable they concern. Native-window and
clipboard sections use ARM64 addresses in `Contents/MacOS/FlutterFlow Studio`.

## How the program was read

### Screen color sampling — 9 November 2026

Reopened the original main executable with `core_target_open`, in Deep mode:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
The ARM64 slice used for direct Ghidra analysis hashes to
`63860b199046c88661d57ca24769341ed3cae6fd9bf9173141f1df83efd49c19`.

`native_strings_find` searched channel names, appearance settings, clipboard,
composer, color and fullscreen messages. The exact strings and references are
retained in `evidence/color-sampler-strings.json`:
`ev_2deed9cfa66ddb9d117876e8b71ec3fd8b3434b2baefc6d4162933026d91e020`
and `ev_c9fc307c22a24ee0a816d7918024fa282a9d448ec46db97401984d0e93df47c8`.
The sampler channel `flutterflow/color_sampler` at `0x100999060` references
instruction `0x100004af4`, in `awakeFromNib`, entry `0x1000047e8`
(`ev_469b476ddd873b27b9a9526ee79e367d4c8107fb1d3ffd457d666de07a1c4710`,
`ev_5245107518c4863190c3ff659f314d98b09b1aef7539b6baa9fc12118919d240`).
Outgoing references then identify this chain:

| Reference | Destination |
|---|---|
| `awakeFromNib`, instruction `0x100004b4c` | Method-handler thunk `0x10000d55c` |
| Thunk instruction `0x10000d560` | `FFColorSampler` method handler **`0x10000aeb0`** |
| Handler instruction `0x10000afec` | Selection-callback thunk `0x10000db70` |
| Thunk instruction `0x10000db78` | Color conversion callback **`0x10000b078`** |

Reference evidence: `ev_f735d430c070c4332baec767be5e86860aba5ac503cd417c975141b2d875ca5b`,
`ev_3ce98117341e4c8dc58864f7722da584b6a749b85965390eb36344806a346e61`,
`ev_bd1bee3b28e4ed6f8899c9b7f5800d51e1ef59eb47050e4a3933b538fa58f7df`,
`ev_5772bee6c5b7a2b85fba279a59552d9d7da1e1555c209c8129a9b148e3d75841`.

Direct Ghidra 12.1.4 completed both application functions. Their complete
pseudocode is in `evidence/ghidra/color-sampler-handler.c` and
`color-sampler-result.c`; `color-sampler.log` records
`GHIDRA_DECOMPILE_COMPLETE 10000aeb0` and `10000b078`.
`color-sampler.asm` preserves the corresponding named ARM64 instructions.
The analysis used the existing `InspectWindow.java`, Java 21, a writable
temporary Java home, and `-noanalysis`; no original program was executed.
Swift register/parameter types and unnamed Objective-C calls in the C are
approximate. In particular, Ghidra renders `FRINTA` as an integer cast;
the ARM64 instruction establishes rounding, rather than truncation.

| Function and instruction | Recovered rule |
|---|---|
| `0x10000aeb0`, `0x10000aed8`–`0x10000af3c` | Accept the exact method `sample` (Swift inline string bytes `73 61 6d 70 6c 65`). Unknown methods return `FlutterMethodNotImplemented`. |
| `0x10000aeb0`, `0x10000afa0`–`0x10000b048` | Create an `NSColorSampler`, retain it in static `active` at `0x100bcfd90`, and call `showSamplerWithSelectionHandler:`. |
| `0x10000b078`, `0x10000b0a0`–`0x10000b0f0` | Clear `active` first. A nil selected color returns nil. Otherwise convert using `NSColorSpace.sRGBColorSpace`; failed conversion also returns nil. |
| `0x10000b078`, `0x10000b0f4`–`0x10000b2a0` | For each A/R/G/B component `c`, finite-input formula: `q(c) = roundNearestTiesAwayFromZero(255 * clamp(c, 0, 1))`. Exact instruction sequence: lower clamp, multiply by **255.0**, `FRINTA`, then choose 255 when `c >= 1`. Negative infinity becomes 0; positive infinity and unordered/NaN become 255. |
| `0x10000b078`, `0x10000b2a4`–`0x10000b2d8` | Return an integer `ARGB = (A << 24) | (R << 16) | (G << 8) | B`. This is straight/unpremultiplied color. Example `(r=1,g=.5,b=0,a=.5)` produces `0x80FF8000`. |

`src/color_sampler.rs` implements these rules using the real macOS sampler.
The theme's light/dark color rows, widget/page color properties and color
settings now expose **Pick**. Theme and property values receive the exact
RGBA bytes without a premultiplied intermediate. Existing settings store
six-digit RGB strings, so those fields continue to store RGB only.
Button placement, egui callback delivery, disabling additional picks during
a pending session, and rejecting a delayed result after a subsequent edit
are reconstruction adaptations. Canceled/failed selections change no value.
Existing project tracking supplies undo and autosave for successful picks.

The initial `native_function_pseudocode(0x1000047e8)` request was awaited to
its terminal client result: `timed out awaiting tools/call after 300s`.
No pseudocode was delivered by that request; see
`evidence/native-awake-tool-result.json`. The successful targeted direct
Ghidra results above are distinct from this failed bridge request.

Then `native_function_pseudocode` was invoked sequentially for the actual
sampler handler **`0x10000aeb0`** and callback **`0x10000b078`**. Each call
was awaited before requesting the next, and both completed results were read
in full (76 and 189 lines respectively):
`ev_5f7d6059b44055b0bc455b40b286c6a6226b2a2792424a565f4cc70d4750f4ab`
and `ev_c457af8b3a2db490598e66c67e03f0383337b5a6d30e20048960c72d1fe6f434`.
They are saved in `evidence/color-sampler-handler-pseudocode.json` and
`color-sampler-result-pseudocode.json`. The bridge reports
`deep_engine_unavailable` after its headless startup exceeded 59 seconds;
these results are from the built-in register lifter. It leaves one/two gotos
and one/62 unsupported instructions respectively, loses some MOVK/shift
semantics, and cannot by itself establish all the numerical rules above.
The complete 185-instruction callback assembly from
`native_function_disassemble` is evidence
`ev_3ce7d0300263887b4a9986048d057581cebd8002f88c9c6dd738bebdd4d21805`,
retained in `evidence/color-sampler-assembly.json`; the separate Ghidra C
and named ARM64 assembly resolve those limitations.
For this attempt the bridge temporarily used the working Ghidra/Java 21
paths with a 60-second startup limit. All three original engine settings
were restored afterward; Deep mode remained enabled throughout.

Validation so far: offline Cargo build succeeds with 17 existing warnings;
39 tests pass and one existing macOS pasteboard-service test is ignored.
Tests cover halfway rounding, bounds/nonfinite components, ARGB channel
order, cancellation, field ownership and avoiding replacement of a later
edit. Eight theme renders at 1100×700 / 1600×1000 are in
`shots/color-sampler`, and the settings-color layout is in
`shots/color-settings`. These render the real egui layout on the CPU.
Browser inventory was attempted; it reports **The browser access host is
unavailable**. Live native color selection and browser interaction are
unverified. No complete equivalence of the Dart editor is claimed.

Final `rebuild_check` for this pass: compilation **passed**, native startup
screenshot **passed** (1320×785), mechanics inventory **passed** with
178 entries (146 sourced and 32 estimates). The startup screenshot at
`../checks/round-0/screenshot.png` was inspected. This confirms startup and
rendering; it does not test a live macOS sampler selection or establish full
original/reconstruction equivalence.

### Clipboard images in the chat composer — 8 November 2026

Opened `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio` with
`core_target_open` in Deep mode. Its SHA-256 is
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
All addresses in this section belong to its ARM64 slice.

`native_strings_find` searched appearance settings and method names
(`ev_489f6604397cee9de71b22cf6104364a570686d46194222fad537c7ab1f75085`).
`setUnifiedTitleBar` at `0x100999270` references instruction `0x100006030`.
`native_xrefs_list` and `native_function_find` place it in handler
`0x100005c78` (`ev_a943503f84f3cf8fc7c09820e3cb4fbdf6797de01db5ce623a7a430d73aed21f`,
`ev_fbcc42c1c8e56dfa3cab6dfe8fa81ad4e6468485c8b75865453428685b4f148f`).
Following that handler's outgoing references reaches `readClipboardImage`
at **`0x100006644`**, called from `0x100005ecc`
(`ev_2875800c46b39c4ebc19000aef686ba7a2f3ed91ffabb87af1491506b466936b`).
A separate clipboard/message-name search found `generalPasteboard` at
`0x10096d3fa` (`ev_43773ee029713b8a7de056f77bc33bdd49345219b69d8e22694d7f83508216a0`).
Swift's short `clipboardImage`, `systemPaste`, `path`, and `bytes` strings
are encoded in instructions, requiring assembly to recover them.

The `native_function_pseudocode(0x100006644)` request was awaited to its
300-second client timeout. Its completed fallback was then recovered and
read in full from the evidence ledger, 358 lines under
`ev_0c02906028f26c3004bebca959892c14092449062877cc7b1fbbec482b924b62`.
It reports `deep_engine_unavailable`, eight gotos, and one unsupported
instruction. The complete record is saved in
`evidence/clipboard-image-pseudocode.json`.

Separately, direct Ghidra 12.1.4 completed decompilation of **`0x100006644`**
and **`0x100003fd0`**, the composer's `handleSyntheticPaste` function.
Their C output, named ARM64 assembly, and completion log are in
`evidence/ghidra/clipboard-image.c`, `composer-synthetic-paste.c`,
their matching `.asm` files, and `clipboard-image.log`.
Assembly resolves Objective-C selectors and Swift small strings that the
approximate pseudocode omits. The requested
`native_function_pseudocode(0x100003fd0)` was also awaited to its 300-second
client timeout. Its completed 59-line fallback was recovered and read in
full from `ev_61b7c24130f36e848b99f5546c11b0f6a7b2869ae1a1f904ff11e89336e3df81`,
saved in `evidence/synthetic-paste-pseudocode.json`. It reports two unsupported
instructions and `deep_engine_unavailable`. Both terminal client results are
retained in `evidence/clipboard-tool-result.json` and `synthetic-tool-result.json`.
The failed bridge and successful direct Ghidra run are separate results.

`native_function_references_list` confirms a caller at `0x1000072c4`
(`ev_6bf12bfab1df1e1fda69b028454b89265c83f6529d89e7f3714e18881d1ded8e`).
Complete assembly evidence for the two functions is retained under
`ev_37939ed19bc62f13bf7393ac80b4f08f8bcc10c1ba2400cc169d80a72c34f6ec`
and `ev_94a5a715dee9d99fe456f17f1eebda3fa5885fc9d2ab8aba26e0612e955a534a`.
The string searches, references, and assembly records are copied into
`evidence/clipboard-trace.json`.

| Function and instructions | Recovered rule |
|---|---|
| `0x100006644`, `0x1000067bc`–`0x10000693c` | Read NSURL objects in pasteboard order with no options. Check `isFileURL`, lowercase the path extension, and select the first supported file. |
| `0x100006644`, static array `0x100bcfcc0`–`0x100bcfd30` | Supported extensions are `png`, `jpg`, `jpeg`, `gif`, `webp`, `heic`, `bmp`, `tiff`. |
| `0x100006644`, `0x1000069c4`–`0x1000069ec` | A selected file returns a dictionary with key `path` and its local filesystem path. |
| `0x100006644`, `0x100006a50`–`0x100006b48` | Otherwise read `NSPasteboardTypePNG` and return its original bytes under key `bytes` as Flutter typed data. |
| `0x100006644`, `0x100006ba8`–`0x100006ca0` | Otherwise read `NSPasteboardTypeTIFF`, decode an NSBitmapImageRep, encode PNG using file-type enum value `4` and an empty properties dictionary, and return typed `bytes`. Missing data or failed conversion returns nil. |
| `0x100003fd0`, `0x10000409c`–`0x1000040d8` | Accept a synthetic paste only when elapsed seconds are strictly greater than `0.3`. Update the last-accepted timestamp only on acceptance. |
| `0x100003fd0`, `0x1000040e4`–`0x100004114` | An accepted synthetic paste invokes channel method `systemPaste` with nil arguments. |

`src/clipboard.rs` implements file selection, original PNG bytes, and TIFF
conversion. `src/ai_builder.rs` uses them through the macOS chat composer's
Paste image button and paste events while the composer has keyboard focus.
The 0.3-second gate uses monotonic time. The eframe/CLI adapter stores PNG
bytes in `.fullapp/attachments` under the project and inserts a JSON-quoted
image path in the editable prompt. Button placement, local file storage,
monotonic timing, and the prompt representation are reconstruction choices.
Agent-side image loading and the original synthetic OS-event interception
remain unverified. Clipboard-service failure returns no image gracefully.

Validation includes an offline build with 17 existing warnings and
32 passing tests. One private-pasteboard integration test is explicitly
ignored because the sandbox denies the macOS pasteboard service. TIFF
conversion, invalid TIFF handling, exact extension filtering, and the strict
300 ms threshold run in the passing suite. CPU-rendered chat panels at
1100×700 and 1600×1000 were inspected in `shots/clipboard-mechanics`.
Craft Anything `rebuild_check` passes compilation, native startup rendering
(1735×955), and all 171 mechanics entries, comprising 139 sourced entries
and 32 estimates. Its startup screenshot was inspected separately.
Browser inventory reports an unavailable browser host, and Computer Use
denied Vivaldi access. Live clipboard interaction, browser validation,
and full Dart-editor equivalence remain unresolved.

### Implemented native double-click rules — 8 November 2026

Opened the original's main program with `core_target_open`:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio` (same SHA-256 below).
`native_strings_find` searched `AppleActionOnDoubleClick|titleBarDoubleClick|setUnifiedTitleBar`
and found the settings/method names and their references:
`ev_fe7f7ecb0d0f6973ed999d72e9e40f6e87a7626db6bc4d5f1beedce38f110309`.
Followed data address `0x100999250` to instruction `0x100007040`
(`ev_c4a60520de45f7a25011bb52f5971abc9e3912e7d474294f431e8cf196850df2`).
`native_function_find` identifies containing function **`0x100006f64`**
(`ev_83ddea8aaa0285ebe2726c10996813b6652e057831014826b6762495b6d3f230`).

Direct Ghidra 12.1.4 decompilation of this exact ARM64 function completed;
the full output and completion log are `evidence/ghidra/double-click.c` and
`double-click.log`. Its Swift calling convention and indirect Objective-C calls
remain approximate, so `double-click.asm` corroborates the branches and resolves
the message selectors. These are static observations, not runtime verification.

The requested `native_function_pseudocode(0x100006f64)` was awaited to its
terminal client result: `timed out awaiting tools/call after 300s`.
That result is retained in `evidence/double-click-tool-result.json`; the tool
delivered no pseudocode or evidence ID, and server-side completion is unknown.
The successful direct Ghidra output above is separate from this failed tool call.

| Instructions in function `0x100006f64` | Recovered rule |
|---|---|
| `0x100006f8c`–`0x100007000` | With Y supplied, return when `Y < contentView.bounds.height - contentLayoutRect.height`; missing contentView contributes height 0. Missing Y bypasses this guard. |
| `0x100007020`–`0x100007084` | Read `NSUserDefaults.standard.stringForKey("AppleActionOnDoubleClick")`. Missing preference takes the zoom branch. |
| `0x100007088`–`0x100007104` | Exact `Minimize` → `performMiniaturize(nil)`. |
| `0x100007108`–`0x10000716c` | Exact `None` → return without window action. |
| `0x100007170`–`0x100007190` | Every remaining value → `performZoom(nil)`. |

`src/native_window.rs` now reads that actual macOS preference and applies these
three branches on a double-click in the existing **`--unified-title-bar`** band.
Dragging still starts a window drag. The adapter uses egui's band hit testing
instead of the original's optional native-Y input; that coordinate conversion
is not claimed equivalent. This resolves the missing double-click behavior
described in earlier entries. It does not establish Dart editor/layout formulas.

Validation for this pass: offline Cargo build succeeded with 17 existing warnings;
all 29 tests passed, including the preference branches and existing title-band
geometry tests. Craft Anything `rebuild_check` passed build, native startup and
rendering (1735×1006), and mechanics inventory (165 values: 133 sourced, 32 estimated).
The standard startup screenshot was inspected; it does not exercise the opt-in
unified title bar or its double-click actions. Browser validation was attempted
through CUA and failed with `The browser access host is unavailable`.
Interactive OS behavior and exhaustive editor equivalence remain unverified.


### Followed native title-bar mechanics — 8 November 2026

Opened the original main executable with `core_target_open`:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
This section concerns the native window, not the Dart editor.

`native_strings_find` searched names/settings/messages matching
`setInterfaceScale|positionTrafficLights|titleBar|window_appearance`.
Evidence `ev_d0da18540608fe7450285be17d536c977f084fad5b97af0466f34160b9975598`
found `setInterfaceScale` at data address `0x100999290`.
`native_xrefs_list` followed its reference at `0x1000064b4`, and
`native_function_find` identified its containing function `0x100005c78`
(`ev_40d669950c5e1b8f6bcc761091ddd4f64e952ac8034d4ab2800856547f372d69`,
`ev_a981e36801c2a5088e3122cad92a0036fabcfd237e421239679beee86e757e18`).
The already-decompiled scale closure `0x100007194` calls `positionTrafficLights`
at `0x100009f10` from instruction `0x1000071f4`, confirmed by
`native_function_references_list`
(`ev_23db7425bfaf44749b7669b3c938a83a8ded5ecc1a87c70741aaa555eacb07b9`).

Awaited `native_function_pseudocode(0x100009f10)` to its completed result,
`ev_4c9046719a4e79c8d72c46ddf92e823fbb82b958b1889da2682097f8088f6da4`.
Full result: [traffic-lights-pseudocode.json](evidence/traffic-lights-pseudocode.json).
The tool's Ghidra bridge failed; its fallback has 14 gotos and 27 unsupported
instructions. Therefore its floating-point formulas alone were insufficient.
Separately, the existing temporary Ghidra 12.1.4 installation successfully
decompiled that exact ARM64 function. Full C, completion log, and original
ARM64 assembly are retained in `evidence/ghidra/traffic-lights.c`,
`traffic-pass.log`, and `traffic-lights.asm`. The assembly resolves Objective-C
selectors and checks floating-point register meanings that Ghidra approximates.

Confirmed rules at **function `0x100009f10`**:

| Instructions | Rule |
|---|---|
| `0x100009f30`–`0x100009f4c` | Return unless `unifiedTitleBar == true`; also return when `styleMask` bit 14 (fullscreen) is set. |
| `0x100009f58`–`0x100009f64`, `0x10000a178`–`0x10000a180` | `band = 48.0 * min(interfaceScale, 1.0)` for positive, finite input. |
| `0x100009f6c`, `0x100009fdc`, `0x10000a054` | Collect existing standard window buttons 0, 1, 2 (close, minimize, zoom); skip absent buttons. |
| `0x10000a154`–`0x10000a190` | `dx = (band - firstButton.height) * 0.5 - firstButton.x`. |
| `0x10000a198`–`0x10000a1c4` | For flipped parent coordinates: `y = (band - button.height) * 0.5`; always set `x = oldX + dx`. |
| `0x10000a200`–`0x10000a230` | Otherwise: `y = parent.bounds.height - band + (band - button.height) * 0.5`. |

The horizontal shift uses the first button's **height**, as the assembly shows;
the same shift preserves all relative horizontal spacing. No inferred spacing
constant is substituted.

Implementation: `src/native_window.rs` applies these rules to real NSButtons
with **`--unified-title-bar`** on macOS, using the existing `--interface-scale`
input. It returns before positioning in fullscreen. Native handle access stays
within the main-thread frame callback. This optional eframe adapter uses a
transparent full-content title bar and a separate draggable reserved band.
That reserved band, the opt-in flag, and egui scaling are reconstruction choices;
they do not establish the original editor toolbar layout. Ordinary native
decorations remain the default. Custom title-band double-click handling and
complete Dart editor/code-generation formulas remain unresolved.

Validation: offline Cargo build succeeded (17 pre-existing warnings); all
27 tests passed, including below/above-100% geometry, flipped coordinates,
and preserved spacing. Browser validation attempted through CUA returned
`The browser access host is unavailable`; it did not pass.
`rebuild_check` passed compilation, standard native startup/screenshot
(1735×1006, inspected), and mechanics checks. Direct shell launch of the
optional unified mode did not produce a screenshot and was interrupted;
`native_window_capture` for that mode was rejected: "MCP tool call requires
approval, but approval policy is never". Its OS integration therefore remains
unverified visually; the passing standard screenshot does not validate it.

### Successful Ghidra pass — 8 November 2026

Ghidra 12.1.4 directly decompiled the ARM64 main executable's handler
`0x100005c78` and scale closure `0x100007194`. Generated C, a tested headless
script, execution log, hashes and limitations are in [the Ghidra evidence](evidence/ghidra/README.md).
This supersedes earlier statements that Ghidra could not run on these functions.
The closure requires a positive, changed value and calls `positionTrafficLights`.
Global egui zoom remains a reconstruction choice. This pass corrects code
comments and adds evidence, with no functional UI change.

### Current recheck — main window scale input

Opened the original main executable again with `core_target_open`, searched
names/settings with `native_strings_find`, and followed `setInterfaceScale`
at **data address `0x100999290`** to reference **`0x1000064b4`**, inside
**function `0x100005c78`**. Evidence:
`ev_b948f91ee99b5f5951c6c8e27ceaab764ca2d56f17bfeab29d22dbc88a92140b`
and `ev_40d669950c5e1b8f6bcc761091ddd4f64e952ac8034d4ab2800856547f372d69`.

Awaited `native_function_pseudocode(0x1000064b4)` and then recovered and read
its complete 473-line result from the evidence ledger:
`ev_7e08bad1952d31caf57491df7ae197a945a532e0d5c0b0e806c914318dc0468a`.
The exact record is preserved in `evidence/main-window-handler.json`.
It reports **deep_engine_unavailable**: Ghidra stopped before readiness;
the built-in lifter supplied register-level pseudocode with 18 gotos and
8 unsupported instructions. This is not successful Ghidra decompilation.

Recovered input rule, corroborated by the earlier assembly evidence below:
attempt a **64-bit Double** cast; missing/failed input uses **1.0** at
**`0x100006590`**; queue the resulting scale on the main dispatch queue.
`main.rs::interface_scale` now parses `f64` before converting to egui's `f32`.
Positive/finite validation and rejecting conversion overflow or underflow are
explicit reconstruction safeguards, not recovered original rules.
The downstream scale formula and editor mechanics remain unresolved; this pass
does not establish those functions or justify changing their constants.

Validation: browser opening was attempted but returned
`The browser access host is unavailable`. Browser validation remains blocked.
After the parsing change, `cargo build --manifest-path app/Cargo.toml` passed
with 17 existing warnings. The focused interface-scale test passed, including
missing/invalid input and conversion overflow/underflow (25 unrelated tests
were filtered out).

### Native executable investigation — 2026-11-08

This pass opens the actual main executable,
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, with
`core_target_open` in Deep mode. SHA-256:
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
Its addresses must not be confused with the App.framework Dart snapshot addresses below.

`native_strings_find` found `titleBarDoubleClick` at `0x100999230`, referenced
from `0x100006328` (function `0x100005c78`) and `0x100007e80` (function
`0x100007af8`). It found `AppleActionOnDoubleClick` at `0x100999250`,
referenced from `0x100007040` in
`NSWindow.performTitleBarDoubleClickAction(atY:)`, entry `0x100006f64`.
Evidence: `ev_82224d3403fbd665b75f1aa3466245490e94475e53c689bf3bbdcfd5be67f89a`.
Function-name search independently identifies these entries
(`ev_925ad295a27d75374e6ab06ab482223786daf095ec9fd359d1bbbdc19017af92`).
The function inventory is incomplete: discovery stopped at 50,000 functions.

These references establish native window integration, not editor formulas or
the value of the user's double-click preference. Do not treat string addresses
as function addresses, or the existence of a setting name as its recovered rule.

`native_xrefs_list(0x100999250)` independently confirms the reference at
`0x100007040` (`ev_13e7ca2b794e8ba737ff57826f58baaf7380ffe47ee24ef52b07ebf07310ca41`).
The requested `native_function_pseudocode(0x100006f64)` returned a client
timeout after 300 seconds, with no inline pseudocode result. The caller read
at `0x100005c78` also timed out after 300 seconds. **Both fallback results were
subsequently recovered from the evidence ledger and read in full**:

| Function | Retained pseudocode | Status |
|---|---|---|
| `0x100006f64` — double-click action | `ev_e74164a0a0574ffc5d01af0b8ac96d0f6b2211aa734472e62eced8c308e36299` | 125 lines; 5 gotos and 5 unsupported instructions |
| `0x100005c78` — main-window method handler | `ev_b25cdb691653d69bb488e4096e3d461e69469ceeca75b475e5bf20a0392246c8` | 473 lines; 18 gotos and 8 unsupported instructions |

Ghidra stopped before becoming ready. These are the built-in lifter's
register-level results, with inaccurate-looking register assignments and
approximate conditions; they are **not** recovered Swift source. Assembly was
read to cross-check the usable rules.

- **Interface scale:** `setInterfaceScale` at data address `0x100999290`
  references `0x1000064b4` in function `0x100005c78`
  (`ev_20e74663f77b4b35e41c8d3e573f27f454212826972228e066fc308a54984ea3`).
  The handler attempts a Swift Double cast. Missing input or a failed cast
  reaches `fmov d8, #1.0` at **`0x100006590`**; a successful cast loads its
  supplied value at `0x100006570`. The value is captured at `0x1000065d0` for
  dispatch on the main queue. Assembly evidence:
  `ev_c1a3235144eba269a608ef77ca455df65fa722c3b354690386fcf006c1f99dd0`.
  The rebuild now explicitly applies this **1.0** default through
  `ctx.set_zoom_factor` and accepts `--interface-scale <number>`.
  Its positive/finite validation is a renderer safety choice; the original's
  accepted range and downstream scaling transformation remain unknown.
- **Double-click branching:** function `0x100006f64` constructs Swift small
  strings `Minimize` (instructions `0x100007088`–`0x100007094`) and `None`
  (`0x100007108`–`0x10000710c`). `None` returns without a window action;
  missing/unmatched preference goes to the fallback tail call at `0x100007170`.
  The selector slots are `0x100bc1918` and `0x100bc1940` (read as chained
  fixup bytes, not ordinary absolute pointers). The string inventory contains
  `performMiniaturize:` at `0x100973acf` and `performZoom:` at `0x100973b8e`.
  Assembly evidence `ev_225ffd3d35ca5814b9bf74de7963a2ff84eb4ff4fe35405a525e7fda175a065b`;
  slot reads `ev_ded724979ba33c0ea909cf7b6712d3580e02f7a9ac5ebafbf7dbbb40233c34e2`
  and `ev_5e1c1c9fdb7caff77a52c4d5d60f81578a7c1d676f28660f0db5bd2664e6105f`.
  The coordinate guard subtracts two rectangle heights and compares the
  result with the supplied Y (`0x100006ff4`–`0x100007000`); the rectangle
  semantics are unresolved. The rebuild keeps its native OS title bar;
  custom Flutter title-bar hit testing has not been reproduced or validated.

This pass recovers native integration rules only. It does not establish all
editor, code-generation, layout, or Dart AOT formulas.

One existing settings mismatch was corrected using retained original text:
push notifications require Firebase Auth **and** a configured Users Collection.
The message is at **data address** `0x4128f40` in App.framework
(`ev_84f85097e9187089b5e282d7e59525e032612ef48d91388de6226c6cab309670`).
Its function address remains unknown (the stored search has no references).
`settings::warnings` now checks the collection as well as the authentication
provider. The reconstruction treats blank/whitespace-only input as unconfigured
and retains its existing `users` field default; those normalization/default
choices are reconstruction behavior, not newly decompiled original constants.

Browser validation was attempted: the browser access host was unavailable and
native access to Vivaldi was refused. No browser validation is claimed.
Final validation for this pass: all 26 Rust tests passed; Craft Anything's
final rebuild check passed compilation, native startup/drawing (1425×1006),
and the mechanics inventory (161 values, 129 sourced, 32 estimated).

- **Decompiler.** `native_function_pseudocode` on 0x29d4c4: Ghidra refused it ("decompiler gave no
  result"). The built-in lifter showed it is Dart's entry stub: thread state at x26, object pool
  at x27, null at x22. The built-in function finder sees only 26 functions, all of them VM stubs.
  Dart AOT code has no symbol table and reaches its constants through the object pool, so ordinary
  "string → reference → function" tracing doesn't work on it.
- **Code search instead.** I scanned every `movz`/`movk` pair in the arm64 code for the theme colours.
- **Serialized constants.** Constants live in the snapshot's serialized clusters. Numbers there are
  written as signed variable-length bytes, and a double is written as two 32-bit halves. I checked
  that encoding against `Colors.white` (31 hits), then searched every colour as a Flutter `Color`
  constant (alpha, red, green, blue as fractions) and as an integer constant.
- **Text templates.** The code generator's helper-widget templates are embedded as text, and their
  default values were read directly.

## Theme colours (found as constants in the program)

| Role | Value | Where |
|---|---|---|
| Primary | #4B39EF | int constant 0x2dfca72 (next to Tertiary and Secondary) and `Color` 0x346670c |
| Secondary | #39D2C0 | code 0x2487de0 in function 0x2487d70 (`movz/movk x2, 0xFF39D2C0`, stored as an int field at +0x2f), int 0x2dfca7c, `Color` 0x3465948 |
| Tertiary | #EE8B60 | int 0x2dfca77, `Color` 0x3465996 |
| Alternate | #E0E3E7 | `Color` 0x34669b4 |
| Primary Text | #14181B | `Color` 0x346923c |
| Secondary Text | #57636C | `Color` 0x34657e6 |
| Primary Background | #F1F4F8 | `Color` 0x3466a75 |
| Secondary Background | #FFFFFF | `Color` white (31 copies) |
| Accent 1 | #4B39EF at alpha 0x4C | `Color` 0x346580d |
| Accent 4 | #FFFFFF at alpha 0xCC | `Color` 0x346a710 (**changed** from my earlier #E0E3E7 at 0xCC) |
| Success | #249689 | `Color` 0x346577d |
| Error | #FF5963 | `Color` 0x34658f9 |
| Warning | #F4C649 | `Color` 0x3465756. **Changed** from #F9CF58, which isn't in the program in any form (Color, int or text). #F4C649 is the warm yellow sitting right before Success in FlutterFlow's own colour run, so the role is *inferred*. |
| Info | #FFFFFF | white |
| Dark: Primary Background | #1D2428 | `Color` 0x3469acb |
| Dark: Secondary Background / Primary Text pair | #14181B / #FFFFFF | `Color` 0x346923c |
| Dark: Alternate | #262D34 | `Color` 0x3469215 (#22282F, used by the payment template, isn't a constant) |
| Dark: Secondary Text | #95A1AC | `Color` 0x3469263, also paired with #57636C as dark/light in the payment-sheet template text |
| Accent 2 / Accent 3 | translucent #39D2C0 / #EE8B60 | **estimated**: #39D2C0 and #EE8B60 exist only fully opaque (alpha FF); no translucent version is a constant |

#4B39EF is also used as constants at alpha 0x14, 0x29 and 0x7F (hover and selection tints in the editor).

## Second decompile pass (this round)

- `native_function_pseudocode 0x2487d70` (the function that loads Secondary #39D2C0): refused by both
  engines. Ghidra gave "no result", and the built-in engine has no function there because Dart code
  has no function table it can read.
- `native_strings_find` for "Primary Background" (0x3ebbd30), "Navigate To" (0x4010c90) and others:
  each string lists **0 code references**, because Dart code reaches strings through the object pool
  (x27 + offset), not by address. The template texts were read directly instead.

## Third decompile pass (this round)

- `native_function_pseudocode 0xcab358` and `0xcaaf34`: Ghidra again gave "no result". The built-in
  lifter shows both are FFI callback trampolines: they save the Dart thread (x26), convert native
  floats (`fcvt d1, s0`), box them as Dart doubles and call into Dart (0xcab670 / 0xcab1d8). They
  hold no FlutterFlow logic.
- The values below come from the code generator's widget templates (text in `__const`).

## Sixth decompile pass (this round)

- `native_function_pseudocode 0xcab1d8` and `0xcab670`: Ghidra gave "no result" again. The built-in lifter
  shows both fetching a native-to-Dart callback from a lazily created static table. They check a sentinel
  at isolate statics +0xee8, initialise through 0x2d6fe8c if needed, then look up through the hash-table
  routine 0x1c69c; 0xcab670 also allocates the result object.
- Neither holds Local Run logic; the rules below come from its text.

## Local Run rules (this round)

- **Auto hot reload** (text at 0x40dfa50 and its description): "Local Run will automatically trigger a hot
  reload whenever you make changes to the project", logged as `[AUTO-RELOAD] Triggering auto hot
  reload...`; errors are logged as `[AUTO-RELOAD] Error during auto hot reload: `. Rebuilt the same way.
- **Auto hot restart** (description at 0x4861300): "automatically perform a full restart (including pub
  get) when it detects runtime errors that hot reload can't fix, such as new dependencies added or new
  state model fields. This is disabled by default since a full restart is slower than a hot reload."
  **Changed:** it used to mean "restart instead of reload". Now it stays off by default, and when on:
  - new packages (pubspec changes) -> `flutter pub get`, then a full restart;
  - new or changed state fields (app state, page state, data types) -> a full restart;
  - a reload the app rejects ("hot reload was rejected", "requires a full restart") -> a full restart.

  When it is off, a log line says that a full restart may be needed.
- **SDK download** (address at 0x3e1e190): `https://storage.googleapis.com/flutter_infra_release/releases/stable/`,
  with archives `macos/flutter_macos_arm64_<version>-stable.zip`. Both the 3.38.9 and 3.47.8 archives
  answered HTTP 200. Download is allowed only once the prerequisites pass ("Please check the above
  prerequisites to continue downloading the Flutter SDK."). Rebuilt: "Download Flutter SDK" runs `curl`,
  then `ditto -x -k` into `~/Library/Application Support/FullApp/flutter_<version>`, checks for
  `bin/flutter` ("Flutter SDK archive is missing bin/flutter"), and runs `flutter --version` ("Preparing
  the Flutter SDK" -> "Flutter SDK ready").

## Local Run (the original's RunnerDialog)

- **Steps (module list and labels):** Setup Flutter → Flutter Doctor → Code Export → Configure IDE → run on
  devices, with statuses Setup / Initializing / Fetching devices / Ready / Active. Labels found as text:
  Setup Local Run (0x41542f0), Code Export (0x4117280), Configure IDE (0x41228a0), Copy Flutter Doctor
  output (0x433edd0), Run Flutter Doctor again (0x3d16c30), Format exported code (0x40ee100), Access
  Exported Project (0x3d7f220), Show unavailable devices (0x3ddd590), Start iOS Simulator (0x40e3bb0),
  Start Android Emulator (0x3d487a0), Auto hot reload (0x3eef6c0), Auto hot restart (0x3c8c950), Run Mode
  (Debug / Profile / Release), Brightness, "Send to the app (r: reload, R: restart)" (0x46cfbb0).
- **Required SDK:** "Ensure all packages are compatible with the current Flutter SDK (3.47.8)." (0x4761790),
  and the changelog says generated apps use Flutter 3.47.8. The original keeps its own SDK in
  `~/Library/Application Support/io.flutterflow.prod.mac/flutter` (3.47.8 on this computer).
- **Prerequisites** it checks: Git (Xcode command-line tools), Xcode, CocoaPods ("CocoaPods is required
  for running apps on iOS and macOS devices."), Android SDK, Chrome.
- **Rebuilt (real Flutter commands):**
  - finds SDKs (FlutterFlow's own, ~/development/flutter, PATH, a custom folder) and rates each against
    3.47.8;
  - Flutter Doctor runs `flutter doctor -v`;
  - Code Export: `flutter create` once, write the generated code, optional `dart format lib`,
    `flutter pub get`, and `.vscode/settings.json` with `dart.flutterSdkPath`;
  - Configure IDE opens VS Code, Cursor, Android Studio, Xcode (`ios/Runner.xcworkspace`) and others;
  - devices come from `flutter devices --machine`, emulators from `flutter emulators` / `--launch`;
  - Run is `flutter run -d <id> --debug|--profile|--release [--dart-define=FF_BRIGHTNESS=…]`;
  - hot reload / restart / stop send `r` / `R` / `q` on the run's standard input. Flutter's
    TerminalHandler listens to stdin keystrokes even without a terminal (flutter_tools run.dart 955–956,
    resident_runner.dart 1829/1844);
  - auto hot reload rewrites `lib/` and reloads when the project changes.
- **Verified with this computer's Flutter 3.47.8:** the exported sample app and a project holding all 81
  widgets and 96 actions pass `flutter analyze` with 0 errors and build with `flutter build web`.
  Packages are added only when the project uses them, like the original's pubspec. HTML uses
  `flutter_widget_from_html_core`, as the original's package list names `flutter_widget_from_html`;
  `flutter_html` 3.0.0 no longer compiles for the web with Dart 3.13.

## Fifth decompile pass

- `native_function_pseudocode 0x4dcfc`: Ghidra gave "no result". The built-in lifter shows Dart's inline
  allocation stub: it bumps the heap top (x26+0x58), writes the object header (class id 0x829c) and
  fills the fields with null (x22), falling back to the slow path through x26+0x230.
- `native_function_pseudocode 0x29db84`: Ghidra gave "no result". The built-in lifter shows another FFI
  callback trampoline into Dart.
- Neither holds editor logic. The rules below come from the data model and argument names.

## Action Flow Editor structure (data model and argument names)

- **Conditional = If / Else If / Else.** `FFConditionActions` holds a list of
  `FFConditionActions_FFTrueConditionAction` items (a condition plus its `trueActions`), followed by the false
  actions. The UI text "Else If" is at 0x4081350; the branch labels TRUE, FALSE and Else are present too.
  Rebuilt: a Conditional has an If check, any number of Else If checks and an ELSE (FALSE) branch. The first
  check that passes runs its branch, in Preview and as `if / else if / else` in the exported code.
- **Combined conditions.** `FFCombineConditions` with `FFCombineConditions_LogicalOperator` (0x3ef3910).
  Rebuilt: a check can have more checks joined with AND (all must pass) or OR (any one passes), exported
  as `&&` / `||`.
- **Zoom.** The flow view is Flutter's `InteractiveViewer` with a `TransformationController`. Among the
  program's named arguments `minScale` appears (0x4182f80) but `maxScale` never does. In AOT code named
  arguments are kept as text, so the maximum is Flutter's default 2.5. Rebuilt: zoom goes up to 250 %.
  The minimum zoom (`minScale` value) isn't readable as text, so 30 % is *estimated*. The button tooltips
  are the original's "Zoom In" (0x424c040) and "Zoom Out" (0x3f61df0).

## Fourth decompile pass

- `native_function_pseudocode 0x1c69c`: Ghidra gave "no result" again. The built-in lifter shows a Dart
  runtime hash-table lookup: the hash is masked with `length - 1`, then the code compares keys and
  follows each entry's next link (+0x1f) through the dispatch table at x21.
- `native_function_pseudocode 0x583f0`: Ghidra gave "no result". The built-in lifter shows the runtime
  walking a growable list of pending callbacks and calling each one.
- Neither holds action logic; the action rules below come from the generator's templates.

## Action rules from the templates (this round)

- **Page transitions** (`TransitionInfo`, template at 0x3f05a2d):
  - `transitionType = PageTransitionType.fade`, `duration = const Duration(milliseconds: 300)`;
  - transition types the generator uses: fade, rightToLeft, leftToRight, topToBottom, bottomToTop, scale.

  Rebuilt: Navigate To offers exactly these types (plus None), defaults to Fade 300 ms, and Preview
  animates the change. With "Allow navigation back" off, Preview replaces the history and the export
  uses `goNamed`.
- **API Call result** (`ApiCallResponse`, template at 0x3ed2758): `bool get succeeded => statusCode
  >= 200 && statusCode < 300`, plus `jsonBody` and `statusCode`. Rebuilt: an API Call's output
  exposes `<name>.succeeded`, `<name>.statusCode` and `<name>.jsonBody` to later conditions. The
  exported `FFApiResponse` uses the same formula. The Preview response is simulated (status 200).
- **Templates matching what was already rebuilt:** `HapticFeedback.lightImpact / mediumImpact /
  heavyImpact / selectionClick / vibrate`, `await Share.share(`, `await Future.wait([` for Parallel,
  and the confirm dialog's `Navigator.pop(alertDialogContext, false|true)`.

## Action Flow Editor (observed in the program)

- **Action types:** the data model has 81 `FF*Action` messages, for example FFNavigateAction,
  FFAlertDialogAction, FFConfirmDialogAction, FFBottomSheetAction, FFDrawerAction, FFPageViewAction,
  FFTimerAction, FFSetStateAction, FFHapticFeedbackAction, FFShareAction, FFStripeAction,
  FFGeminiAction, FFTryCatchAction, FFLoopAction, FFLoopBreakAction and FFTerminateAction.
  Sub-options found as enum values:
  - sign-in: LOGIN, LOGOUT, CREATE_ACCOUNT, RESET_PASSWORD, ANONYMOUS, PHONE_SIGN_IN,
    VERIFY_SMS_CODE, UPDATE_EMAIL, UPDATE_PASSWORD, DELETE_USER;
  - database: CREATE, UPDATE, DELETE, INSERT, API_CALL, SQLITE_QUERY;
  - timer: START_TIMER, RESET_TIMER, STOP_TIMER;
  - drawer: OPEN_DRAWER, CLOSE_DRAWER, OPEN_END_DRAWER;
  - haptics: Light, Medium, Heavy, Selection Click, Vibrate.
- **Labels in the UI** (all present as text): Backend/Database, State Management, Navigation, Utilities,
  Integrations, Notifications, Share, Custom Code; Add Conditional, Add Loop, Add Parallel, Terminate,
  Try/Catch, Action Output Variable Name; Confirm Dialog, Bottom Sheet, Open Drawer, Copy to Clipboard,
  Haptic Feedback, Request Permissions, Set Dark Mode, Unfocus, Scroll To, Clear Text Fields, Reset
  Form Fields, Validate Form, Hide Snack Bar, Refresh Database Request, Set Form Field, Expand Image,
  Download File, Upload/Save Media, Action Block, Execute Callback, Debug Log, Set App Language,
  Rebuild, Stripe Payment, Trigger Push Notification, Dismiss Dialog, Custom Dialog, Informational
  Dialog, Semantics Announce, Update App Badge Count, Algolia Search, Start/Stop Audio Recording,
  Clear Uploaded Data, Color Picker, Lottie/Rive Animation, Walkthrough, Trigger App Event, Wait;
  sign-in and database labels Login, Log Out, Create Account, Reset Password, Phone Sign In, Verify SMS
  Code, Update Email, Update Password, Delete User, Create/Update/Delete Document, Insert/Update/Delete
  Row, Query Rows, SQLite Query, API Call.
- **Rebuilt:**
  - 96 action types in 13 categories, each with its own settings;
  - control flow: Conditional (TRUE/FALSE), Loop (While) with Break Loop, Parallel (two or more
    branches), Try/Catch and Terminate;
  - "Action Output Variable Name" (default names such as `confirmDialogResponse` and `apiResult`) and
    "Disable Action";
  - Page State with Update Page State.

  Preview awaits dialogs, bottom sheets and confirmations before the next action, as `await
  showDialog` does in generated code. Online services (database, sign-in, payments, AI, push) are
  simulated in Preview and noted in the activity log. Loops stop after 1000 rounds in Preview
  (estimated safety limit). The category names Authentication, Dialogs & Alerts, Widgets, Media and
  AI are *estimated*.

## Rules for the added widgets (templates)

- **Swipeable stack** (`FlutterFlowSwipeableStack`, 0x41e08e9 and 0x41e09b6, wrapping `CardSwiper`):
  - swipe threshold `threshold != null ? (100 * threshold).round() : 50` → 50 % of the card width;
  - `maxAngle ?? 30` degrees;
  - `padding ?? EdgeInsets.symmetric(horizontal: 20, vertical: 25)`;
  - `backCardOffset ?? Offset(0, 40)`;
  - cards shown = `min(cardDisplayCount, itemCount)`; every swipe direction allowed; left, right, up
    and down callbacks.

  Rebuilt: Preview cards are dragged and go to the next card past half the width. The cards are
  inset 20×25 px, with back cards 40 px lower. The exported helper also rotates the card by up to 30°.
  The canvas can't rotate drawings, so in Preview the tilt is shown as a lift. *(18 November: the exact canvas
  doesn't move the dragged card at all; a release past the threshold still shows the next card. RESTE_A_FAIRE.md § 2.)*
- **Calendar** (0x3d58716): `weekFormat = false, weekStartsMonday = false`, and the selected day starts as
  `initialDate ?? DateTime.now()`. Already rebuilt this way (Sunday first, today selected).
- **Static map** (0x3d3d744): `borderRadius = BorderRadius.zero, zoom = 12, tilt = 0, rotation = 0`.
  **Changed**: the default corner radius is now 0 (was 12).
- **Place picker** (0x45128e5): label `defaultText ?? 'Search places'`. **Changed** from "Select Location".
- **Video / YouTube players**: `autoPlay = false, looping = false, showControls = true,
  pauseOnNavigate = true`. Rebuilt: nothing plays until tapped.
- **Pie chart**: `donutHoleRadius = 0, sectionsSpace = 0, startDegreeOffset = 0`. **Bar chart**:
  `stacked = false, alignment = center`. Rebuilt the same way.

## Action rules from the code generator's templates

- **Navigate Back** = `safePop()` (template at 0x3f65bb8): `if (canPop()) pop(); else go('/');`.
  Rebuilt: in Preview, going back from the first screen opens the initial page (and runs its
  On Page Load actions). The exported code does the same through a `'/'` route.
- **Show Snack Bar** = `showSnackbar(context, message, {duration = 4})` (template at 0x446ab29). It
  calls `hideCurrentSnackBar()` first, then shows the new message for `Duration(seconds: duration)`.
  Rebuilt: a new message replaces the current one; the default is 4000 ms; exported code hides the
  old one first.
- **Launch URL** = `launchURL(url)`: `Uri.parse`, then `launchUrl` inside try/catch, throwing
  "Could not launch $uri: $e". The exported code matches.

## Widget rules from the code generator's templates (text in `__const`)

- **Count controller** (template at 0x43acccd): `stepSize = 1`; `canDecrement = minimum == null || count - stepSize >= minimum`; `canIncrement = maximum == null || count + stepSize <= maximum`; `contentPadding = EdgeInsets.symmetric(horizontal: 25.0)`. Rebuilt exactly: step size, optional min/max that block the tap, buttons 25 px from the edges, in the preview and in exported code.
- **Choice chips** (template at 0x3d09dac): `borderRadius: style.borderRadius ?? BorderRadius.circular(16)`, `rowSpacing = 0.0`, `alignment = WrapAlignment.start`. Rebuilt: chips use a 16 px radius.
- **Icon button**: `BorderRadius.circular(widget.borderRadius ?? 0)`. The template's fallback is square corners; the radius the editor sets when you drop one is not in the template, so the 20 px default stays an *estimate*.
- **Drop down**: `hidesUnderline = false, isSearchable = false, isMultiSelect = false` (single choice, as rebuilt).
- **Payment-sheet template** buttons use height 44, radius 6, elevation 2. That template only, so not used as the general button default.

## Editor layout (observed in the editor pictures `builder_v2_intro_dark.png` and `builder_v2_tour_welcome_dark.png`)

- **Top bar:** project menu, undo/redo, page name and route, "Search or run a command... ⌘K", code, export, preview and Run.
- **Left side:** icon rail, Widget Palette (category tiles), Page Selector and Widget Tree.
- **Canvas:** "− Fit +", device picker (iPhone 18 Pro), rotate, a bottom pill with device type, dark mode and screenshot; an empty Column shows "Drag Widgets Into Column".
- **Right panel:** Page Parameters, Route Settings, Page Imports, Scaffold (name, description, property tabs, search), Page (Scaffold) Properties, Nav Bar Item Properties.
- **Status bar:** main, Production, Logs, Synced, Analyzer ready | Comments, Suggestions, Warnings, Errors, Help.

## Lists observed in the program's strings

- **Palette categories:** Layout, Base Elements, Page Elements, Form Elements, Utility, Components, Templates.
- **Widgets:** 76 available ordinary widgets confirmed by the original palette constructor lists, plus four separate page elements. See the catalogue correction at the top of this document for removed legacy entries and the three unimplemented original classes; module-name presence alone does not establish palette membership. Existing video, maps, web views, ads and chat adapters retain their documented runtime limitations.
- **Triggers:** On Tap, On Double Tap, On Long Press, On Page Load, On Initialization.
- **Actions:** Navigate To, Navigate Back, Show Snack Bar, Update App State, Launch URL, Wait (Delay), Copy to Clipboard.
- **Animation effects** (`animations_panel/effect_props/*`): blur, fade, flip, rotate, saturate, scale, shake, shimmer, slide, tilt, tint.
- **Fonts:** "Inter Tight" and "Inter".
- **Devices:** iPhone 18 Pro, iPhone 17 Pro Max, iPhone 13, Pixel 10/11, Galaxy S25, iPad Air 4, Galaxy Tab S11.

## Still estimated (looked for, not found as readable constants)

- Typography sizes: 64/44/36, 32/28/24, 20/18/16, 16/14/12, 16/14/12.
- Device logical sizes (makers' specs).
- Zoom step 10 %; app bar 56 px; button default 40 px tall with radius 8.
- Animation default 600 ms.
- Alert Dialog and Toggle Dark Mode action labels.

## iOS platform check (Local Run)

- Observed on this Mac: `flutter run` on the iPhone 16e simulator stops with "No Xcode build settings have been
  found". The real cause comes from `xcodebuild -showBuildSettings`: "iOS 26.5 is not installed. Please download
  and install the platform from Xcode > Settings > Components."
- Rule used: the iOS Simulator SDK version (`xcrun --sdk iphonesimulator --show-sdk-version`, here 26.5) must be
  one of the available iOS runtimes (`xcrun simctl list runtimes -j`, here 17.5 and 26.2). If it isn't, the
  platform is missing.
- Fix offered in the app: "Install iOS platform" runs `xcodebuild -downloadPlatform iOS`, then checks again.
  Before an iOS run, the app warns about the missing platform and offers "Run anyway". "Open in Xcode" opens
  `ios/Runner.xcworkspace`, as FlutterFlow's "Open in Xcode" does.
- This is not taken from the original program; it is a check of the person's own Xcode setup.

## Seventh decompile pass (this round: Xcode and simulators)

- Target: `/Applications/FlutterFlow.app/Contents/Frameworks/App.framework/Versions/A/App` (sha256 803557ba…).
- `native_function_pseudocode 0x29d4c4`: Ghidra gave "no result" again. The built-in lifter shows the Dart VM's
  entry trampoline: it saves x19–x28, sets the VM tag at thread +0x700 to 1 and later 2, and calls through
  0x4dcfc and 0x583f0. It is not app logic. Only 26 native functions are found; the Dart code stays one blob, and
  strings are reached through the object pool (0 code references to 0x4333ef0), so the rules come from the texts.
- The library behind Local Run devices (`@4721282992`) declares `_bootedIosSimulators`, `_defaultIosSimulator`,
  `_showIosSimulator`, `_runningAndroidEmulators` and `_unavailablePattern`. The IDE library (`@4719462571`)
  declares `_openXcode`, `_openIde` and `_ideDisplayName`.

| Value | Address | Used in the rebuild |
|---|---|---|
| Runtime pattern `com\.apple\.CoreSimulator\.SimRuntime\.([A-Za-z]+)-(\d+(?:-\d+)*)` | 0x3d76c90 | `parse_runtime_id`: installed iOS runtimes and simulators |
| Default simulator name `^iPhone \d+ Pro$` | 0x3c85040 | `default_sim`: booted iPhone, then "iPhone N Pro", then any iPhone |
| `xcrun`, `simctl`, `booted`/`Booted`, `boot`, `shutdown` | 0x3e66610, 0x42414b0, 0x3d16d30, 0x4235900, 0x2e00a8a, 0x40bfb50 | `xcrun simctl list devices available -j`, `simctl boot`, `simctl shutdown` |
| "Start iOS Simulator" / "Launch iOS Simulator" / "Launching iOS Simulator..." | 0x40e3bb0 / 0x3d678d0 / 0x3d8be50 | Start button, its tooltip and progress |
| "Could not boot the iOS Simulator." | 0x4333ef0 | shown when `simctl boot` fails |
| "No iPhone simulator found. Add one in Xcode, or check that Xcode is installed." | 0x4039100 | shown when there is no iPhone simulator |
| "Shut down simulator" / "Could not shut down the simulator." | 0x3c624c0 / 0x3de7f90 | new Shut down button |
| `/Runner.xcodeproj` (no `.xcworkspace` text) | 0x3f82d40 | Open in Xcode now opens `ios/Runner.xcodeproj` first |
| "Opening in Xcode..." | 0x3d4d710 | shown for 3 s (estimated) after Open in Xcode |
| " installed. Firebase apps need Xcode 26.2 or newer." | 0x432e800 | recorded only: projects here have no Firebase |

## Eighth decompile pass (this round: Android emulators)

- `native_function_pseudocode 0x583f0`: Ghidra gave "no result". The built-in lifter shows a Dart runtime
  routine: a loop over a growable array that moves non-null entries down, with write barriers (0x2d785f0 and
  0x2d78a50) and a stack-overflow check (0x2d74294). It is a VM helper, not app logic. Strings still have no code
  references, so the rules come from the texts of the device library (`@4721282992`, which has
  `_runningAndroidEmulators`).

| Value | Address | Used in the rebuild |
|---|---|---|
| `ANDROID_HOME`, then `ANDROID_SDK_ROOT` | 0x3d15c30, 0x417a1f0 | `android_sdk()`; the order and the `~/Library/Android/sdk` fallback are estimated |
| `listAndroidEmulators` + `-list-avds` | 0x41133d0, 0x422b400 | "Android emulators" runs `<sdk>/emulator/emulator -list-avds` (it used to run `flutter emulators`) |
| "The Android SDK emulator was not found." | 0x3ef6260 | shown when the emulator program is missing |
| `startAndroidEmulator` / "Start Android Emulator" | 0x428a6a0 / 0x3d487a0 | `emulator -avd <name>`, then wait for a new emulator serial (up to 90 s, estimated) |
| "Could not start the Android Emulator." | 0x4223e20 | shown when it exits or never appears |
| `platform-tools` + "emulator-" | 0x3c49580, 0x4229180 | `adb devices` lines starting with "emulator-" are running emulators |
| "Close emulator" / "Could not close the emulator." | 0x3f70740 / 0x411ca80 | new button on running emulator cards: `adb -s <serial> emu kill` |
| `formatAndroidEmulatorName` | 0x3d5d040 | `Medium_Phone_API_36` is shown as "Medium Phone API 36" (rule estimated) |

## Ninth decompile pass (this round: run progress and CocoaPods)

- `native_function_pseudocode 0x4dcfc`: Ghidra gave "no result". The built-in lifter shows the Dart allocation
  stub: a bump pointer at thread +0x58, the header word 0x40000 / 0x829c, the body filled with null, and the
  class table looked up through +0x690. It is a VM routine, not app logic. Strings still have no code references.

| Value | Address | Used in the rebuild |
|---|---|---|
| Lower-case log markers "launching", "building", "running gradle", "running xcode build" | 0x3d2c400, 0x3f4bd50, 0x41dddc0, 0x42420e0 | `phase()`: each log line is lower-cased and a match means the Build step |
| "installing " | 0x3df2ce0 | `phase()`: a new Install step between Build and Running |
| "running", "restarting", "stopped" | 0x415f430, 0x4222860, 0x3c5e7f0 | run states (already Running / Restarting / Stopped) |
| "Exporting project..." / "Running pub get" / "Building the app" / "Running on devices" | 0x4000b80 / 0x4253bb0 / 0x405f3c0 / 0x3d50ee0 | text of each step (hover, and under the steps while it works) |
| "Reloading your app" / "Restarting..." | 0x3fcc090 / 0x4241000 | run tab text during a hot reload / hot restart |
| `.ff_podfile_lock_hash` next to "Podfile.lock" | 0x3fa4250, 0x3fbc830 | each export keeps a hash of ios/ and macos/Podfile; when it changes, Podfile.lock and Pods are removed so CocoaPods starts over. The hash function (FNV-1a) is estimated |

## Local Run panel (V2 layout)

The original's current Local Run is a docked panel with controls in the top bar, not one big dialog.
The class and widget names in the program show it: `LocalRunPanelV2` (0x3ebd960), `_localRunTopBarControls`
(0x414e490), `LocalRunDeviceList` (0x3e3baa0), `LocalRunV2Status` (0x4126a70), `LocalRunV2MenuHeader`
(0x424e360), `LocalRunV2DevToolsButton` (0x4060410), `LocalRunLogBatch` (0x3f646c0), and the menus
`local-run-device-filter` (0x4063100), `local-run-filter-menu` (0x3fed890), `local-run-export-menu` (0x3f861e0)
and `local-run-overflow-menu` (0x40f6c00). The setup steps stay a separate window: "Set up local run" (0x3df72a0).

Texts used in the rebuilt panel and top bar:

| Text | Address |
|---|---|
| "Selected Devices" | 0x3e95050 |
| "Run App" | 0x41e3ba0 |
| "Hot Reload (fast)" / "Hot restart" / "Hot Reloading App..." | 0x416bd50 / 0x3d3f150 / 0x3e33060 |
| "Not running on devices" / "App is not running" | 0x4224020 / 0x3f5a010 |
| "Hot reload or restart to get\nthe latest version of the project." | 0x41ba430 |
| "Use the Hot Reload button to push changes when you're ready." | 0x420e1d0 |
| "Open DevTools" (the DevTools address flutter run prints) | 0x3dddcc0 |
| "Open Project Folder" / "Show logs" / "Logs" / "Local Run docs" | 0x412bd70 / 0x3e82720 / 0x410dc20 / 0x4387a20 |
| "Auto Hot Reload" | 0x3f85a90 |
| "Click \"Test\" to run the app in debug mode on the selected devices." | 0x416f870 (rebuilt as "Click \"Run App\" to run the app in <mode> mode on the selected devices.") |

Rule fixed this round: a manual Hot Reload or Hot restart first writes the latest generated code (and runs
`pub get` when packages changed). Before, with auto hot reload off, the button reloaded old code.

## Tenth decompile pass (this round: run log and reloads)

- `native_function_pseudocode 0x1c69c`: Ghidra gave "no result". The built-in lifter shows Dart's hash-map lookup:
  the class id comes from the header (`ubfx #0xc, #0x14`), `hashCode` and `==` go through the dispatch table
  (x21), the hash is masked by `length - 1` and the bucket chain is followed through +0x1f. It is a VM/core-library
  routine, not app logic. Strings still have no code references.

| Value | Address | Used in the rebuild |
|---|---|---|
| Line tags "[CLI INFO]", "[CLI WARN]", "[CLI ERROR]" | e.g. 0x3d2fe30, 0x3d447a0, 0x40cb730 | Local Run's own log lines use them; the log filter has All logs / Errors / Warnings / Local Run messages |
| "[CLI INFO] Exporting code...", "[CLI INFO] Code exported to ", "[CLI INFO] Flutter version: " | 0x3d2fe30, 0x40c45a0, 0x40b14f0 | export and run logs |
| "[CLI ERROR] Failed to run app: " | 0x40cb730 | when flutter can't be started |
| "[CLI INFO] Hot reload already in progress, skipping" | 0x3e3f740 | rule: one reload at a time; auto reload waits and catches up on a later check, buttons skip |
| "Hot reload completed (generation=" / "Hot restart completed (generation=" | 0x4299590 / 0x3d418c0 | each successful reload or restart adds 1 to the run's generation and is logged |
| "[CLI ERROR] Failed to hot reload app: " / "...hot restart app: " | 0x3d2fef0 / 0x412f4c0 | logged when flutter rejects a reload or restart |
| "[CLI WARN] Background formatting failed: " / "...error: " | 0x427e200 / 0x4028ed0 | rule: `dart format` now runs after the export in the background, so the run doesn't wait for it |

## Eleventh decompile pass (this round: windows and debug logs)

- `native_function_pseudocode 0xcab358`: Ghidra gave "no result". The built-in lifter shows a native-to-Dart FFI
  callback trampoline. It saves x19–x28, sets the VM tag at +0x700 to 1 and then 2, boxes two float arguments as
  Dart doubles (header 0x3e19c, `fcvt d1, s0`) and gets the Dart callback through 0xcab670. It is engine glue, not
  app logic. Strings still have no code references.
- The original opens extra desktop windows with the `desktop_multi_window` package (0x4076630, `createWindow`
  0x3dde080, `WindowController(windowId: ` 0x3d78fe0). Local Run uses one for its **debug logs**:
  `DebugLogsWindowManager` (debug_logs_window_manager.dart, 0x420df50), `DebugLogsWindowV2` (0x3d0b3d0),
  `DebugLogsWindowApp` (0x3fcda60), the channel `flutterflow/debug_logs_window` (0x421d840), `popOutToWindow`
  (0x4090800) and the button "Open in separate window" (0x3e3c0c0). Logs are kept per device:
  `DebugLogsDeviceV2` (0x3e98830).

Used in the rebuild:
- The logs now have one tab per device (each with its status colour). Before, a run card had to be selected.
- "Open in separate window" (↗) moves the logs into their own window, "Debug Logs — <project>". The Local Run
  window then says the logs are elsewhere and offers "Bring them back here". Closing the logs window, or "Back to
  Local Run", puts them back. The window sizes (720×560, at least 420×300) are estimated.

## Left rail sections (twelfth decompile pass)

- `native_function_pseudocode 0xcaaf34`: Ghidra gave "no result". The built-in lifter shows another FFI callback
  trampoline: it boxes two floats, calls 0xcab1d8 and returns a float (`fcvt s1, d0`). It is engine glue, so the
  rules below come from the texts, which have no code references.
- Rail sections the original names: "Data Schema" (0x3ec49b0), "Enums" (0x3f59be0), "API Calls" (0x3e2aef0),
  "App Event" (0x438bbf0), "AI Agent" (0x3d4e6e0), "Test Pilot" (0x3c41e80), "Environment Values" (0x4238540).

**API Calls**
- Fields: "API Call Name" (0x3e12dc0), "API URL" (0x438c9f0), "API group" (0x43386c0), "API Group Name"
  (0x3d72ab0), "Base URL" (0x3d6c7f0), headers, "Body type" (0x3e008e0), "Variables" (0x3c86a00), "Add Variable"
  (0x3e6d5d0), "Is List", "Default Value", "Test API Call" (0x41fb210), "JSON Path" (0x3d01a00), "Recommended"
  (0x3da92b0), "Advanced Settings" (0x42937a0), "Make private" (0x42a3280).
- Methods: GET, POST, PUT, PATCH, DELETE, HEAD (HEAD 0x3ffd370). Body types: JSON, Text, X-WWW-FORM-URL-ENCODED,
  Multipart (MULTIPART 0x3f8e050), None (0x3fc9320).
- Rules:
  - Variables are written `[name]` in the URL, headers, query and body. A group's base URL is put before the call's
    URL.
  - "Test API Call" really sends the request (curl) and shows the status, time and response.
  - "Recommended" JSON paths are read from the response: `$.key`, `$.list[:].key`, up to 4 levels deep and at most
    60 paths (estimated).
  - Private: "Private APIs must be deployed as Cloud Functions in your Firebase project." (0x3d23e50).
- Exported to `lib/backend/api_requests/api_calls.dart`: one `XxxCall.call(...)` per call and the JSON paths as
  getters. `http` is added to pubspec when the project has API calls.

**App Events**
- Name rules, exactly as the original says them:
  - "App event name cannot be empty" (0x40238d0);
  - "App event name cannot start or end with spaces" (0x3f9b700);
  - "App event name contains invalid characters. Only letters, numbers, underscores, and single spaces are allowed"
    (0x3f7b2e0);
  - "App event name must be at most 50 characters long" (0x3ff0470).
- Scope LOCAL or GLOBAL ("Local event" 0x3fb9f70, "Global event" 0x4356090; "The scope of this app event."
  0x3e974b0). A GLOBAL event needs a handler: "Valid App event global handler action block is required"
  (0x3ea3620).
- Other texts: description hint "Describe what this app event does..." (0x3d25c60); delete "Are you sure you want to
  delete the app event " (0x3f99fd0); "Duplicate app event" (0x3c3f910).
- Exported to `lib/app_events/app_events.dart`: `FFAppEventScope`, one class per event, and `FFAppEventService`.
  The service queues events: GLOBAL events go to the handler (awaited when `waitForCompletion`), LOCAL events go to
  a broadcast stream. This follows the original's service template at 0x3f05bd0.

**AI Agents**
- Providers OPENAI / ANTHROPIC / GOOGLE (0x3d45ab0, Gemini texts). Model ids from the program: gpt-5.4-nano
  (0x3d90d00), GPT-4.1 (0x3d4c640), claude-opus-4-20250514 (0x3d21ec0), gemini-3.1-pro (0x3c49110),
  gemini-2.5-flash. The other ids in the list are estimated.
- Fields: "Agent Name" (0x3e142d0), "Description", "Model", "System Message" (0x40f03f0), "Preloaded Messages"
  (0x4182a30), "Model Parameters" (0x3ff3200) with "Temperature" (0x40068a0), "Top P" (0x3d0b880) and "Max Tokens"
  (0x3e4cf30).
- Inputs: TEXT plus IMAGE, AUDIO, VIDEO, PDF. Response type: TEXT, MARKDOWN or JSON (`agent.responseOptions.responseType`).
- Rule from the agent template (0x3d711a0): "GPT-5 does not support temperature" (temperature and top_p are left out
  for gpt-5 models).
- Defaults: temperature 1.0, top P 1.0 and max tokens 4096 are estimated (the original's `_defaultMaxTokens` is a
  number constant).

**Enums**
- "Enum Name" (0x3d14710). "Duplicate enum name: " (0x414e370) and "Enum cannot be named \"" (0x3f974e0); the
  reserved-name list is estimated (Dart types and keywords).
- Exported to `lib/backend/schema/enums/enums.dart` with the original's helpers: the `FFEnumExtensions` and
  `FFEnumListExtensions` extensions (0x3fc6fa0) and `deserializeEnum<T>` (0x3d724f0).
- Enum is now a field type (data types, app state, page state). It is stored as the value's name (String).

**Environment Values**
- Production and Development values, a "Private" flag (description at 0x3c6dd50) and "No environment values yet."
  (0x3fd75a0).
- Exported to `lib/environment_values.dart` (`FFDevEnvironmentValues`) with the current environment's values.
  Private values are left out of the app.
- The status bar shows the current environment; click it to switch.

**Test Pilot**
- "Test Pilot is the new place to create, organize, and run AI-powered automated tests for your project."
  (0x4251460). Other texts:
  - "New test group" (0x3dec2a0), "New Test" (0x3ebcfa0);
  - "Add a parameter to reuse values in Test Pilot test descriptions." (0x3d75800);
  - "Fix project errors to start a Test Pilot run" (0x3d65d30);
  - "You need Test Pilot credits to run tests." (0x421dad0).
- Runs need FlutterFlow's cloud credits, so Run stays disabled. Tests are exported to
  `integration_test/test_pilot_test.dart` (one `testWidgets` per test, with the description and its parameters
  filled in) and `integration_test` is added to `dev_dependencies`.

## Rail icons (thirteenth decompile pass)

The current menu embeds the original `NewFFIcons.ttf` from the installed app.
Palette, tree, search, storyboard, Firestore, schema, values, API, events and media
glyphs follow the editor captures in `vocostar_rapport_complet/captures`.
Cloud Functions, AI Agents, Test Pilot and Theme use matching Material glyphs.
The additional Components and Custom Code shortcuts use the original diamond
and code glyphs. Dashboard and editor share the NewFFIcons FlutterFlow mark.
The Material mapping below records the earlier fallback implementation.

- `native_function_pseudocode 0x29db84`: Ghidra gave "no result". The built-in lifter shows a native-to-Dart
  callback trampoline with no arguments: it saves x19–x28, sets the VM tag at +0x700 to 1 and then 2, and calls
  through the object pool. It is not app logic.
- The original's icons come from icon fonts listed in `flutter_assets/FontManifest.json`: MaterialIcons
  (`fonts/MaterialIcons-Regular.otf`), plus FlutterFlow's own FFIcons, NewFFIcons, WidgetTreeIcons and
  PropertyEditorIcons. Its program lists Material icon names, for example `data_object` (0x4071380),
  `auto_awesome` (0x41aea00), `science` (0x4017cd0), `campaign` (0x432cd90), `storage_outlined` (0x3e049d0) and
  `api_rounded` (0x431f2d0).
- The rebuild bundles Material Icons (`assets/MaterialIcons-Regular.otf`, sha256
  d9865b67…) and now also `assets/NewFFIcons.ttf` for the editor menu and brand mark.
- Code points were read from the font: each `<name>_outlined` glyph in its CFF charset, mapped through its cmap
  (`target/cmap.py`).

| Rail item | Material icon | Code point |
|---|---|---|
| Widget Palette | add_box_outlined | U+EE3C |
| Page Selector & Widget Tree | account_tree_outlined | U+EE36 |
| Search | search_outlined | U+F34B |
| Components | widgets_outlined | U+F4C7 |
| Storyboard | bolt_outlined | U+EEDD |
| Data Schema | storage_outlined | U+F3EC |
| App Values | data_object_outlined | U+F05E0 |
| API Calls | api_outlined | U+EE7B |
| App Events | campaign_outlined | U+EF27 |
| AI Agents | auto_awesome_outlined | U+EEA9 |
| Test Pilot | science_outlined | U+F33D |
| Media Assets | perm_media_outlined | U+F272 |
| Theme Settings | palette_outlined | U+F24F |
| Settings | settings_outlined | U+F36E |

Which icon each rail item uses in the original is inferred from these names: the mapping itself is compiled code.

## Storyboard (V2)

The original's Storyboard is a whole board in place of the canvas: `StoryboardPageV2` (0x3dbaa50), with
`StoryboardPageCard` (0x3e11ae0), `StoryboardSnapshot` (0x3daef50, live page pictures) and `StoryboardCardLodBody`
(0x3e656d0, a simpler body when zoomed out).

**Cards**
- Positions are saved per card: `FFStoryboard.Position` (0x3dffc40), `FFStoryboard.StoryboardPositionsEntry` (0x3d23cc0).
- An automatic layout is used too: `computeStoryboardLayout` (0x3d3a7d0).
- "Rebuild the storyboard from the current project." (0x3ee4ef0, `reset-storyboard` 0x40acc60) puts every card back
  in the automatic layout.

**Arrows**
- Built by `buildStoryboardModel` (0x4388420), `computeStoryboardEdgeScene` (0x4101590) and
  `computeStoryboardEdgeRoutes` (0x3f72b00). Kinds: `StoryboardEdgeKind` (0x4275a60). Colours:
  `storyboardEdgeTierColor` (0x410d300).
- An arrow starts at the widget that navigates: `storyboardAnchorNodeKey` (0x4008570), `nodeHasStoryboardNavigate`
  (0x3f5e5e0).
- Clicking one selects it (`storyboard-select-edge` 0x409a140); it can then jump to that widget
  (`storyboard-edge-jump-to-widget` 0x3fc38c0).
- The navigation bar is a hub chip (`StoryboardSceneHubChipGroup`, 0x4100bb0).

**View menu**
- "Choose what the storyboard shows." (0x3d78b90) with "Show Navigation" (0x3f84d10), "Show components" (0x4055b60)
  and "Show Legend" (0x4140ef0).
- Other texts: "Entry page" (0x3fe95f0), "Initial Page", "No pages yet" (0x41ca2f0), "Add Page" (0x42a0880),
  "rearrange" (0x43628a0).

**Other parts**
- Search: `storyboardSearch` (0x3c4e370), `storyboard-search-select` (0x3d3f060).
- Focus on a flow: `storyboard-focus-flow` (0x3fe8a10).
- Minimap and zoom: `_StoryboardMiniMap` (0x3c86760), `_StoryboardZoomLabel` (0x3ecebe0).
- Legend: `_StoryboardLegendV2` (0x3e9db70).
- Marquee selection: `StoryboardMarqueeOverlay` (0x3ec1820).

**Rebuilt rules (app/src/storyboard.rs)**
- Selecting Storyboard in the rail replaces the canvas with the board. The left panel lists the pages with their
  links (in / out); clicking one centres the board on it.
- Cards show the live page (or component), drawn with the selected device. Below 110 px on screen they show a plain
  outline (estimated). The entry page has a green "Entry page" badge; components have a "Component" badge.
- Auto layout:
  - the entry page is in column 0, with the navigation bar pages under it;
  - every other page is one column right of the first page that leads to it (breadth first);
  - pages nothing leads to go in a last column, and components go in a row below;
  - gaps are 170 × 110 world units and a card is 240 wide (estimated).
- Dragging a card moves it, or every selected card, and saves `Project.storyboard`. "Rearrange" clears the saved
  positions.
- Arrow kinds and their (estimated) colours:
  - Navigate To (teal), from Navigate To actions on widgets and page load;
  - Navigation Bar (yellow, dashed), from the hub chip to each nav bar page;
  - Dialog (pink) and Bottom Sheet (blue), from Custom Dialog and Bottom Sheet actions to the component, shown with
    "Show components".
- An arrow runs from the right side of the widget to the left of the target card's title, as a cubic curve with
  horizontal tangents (|dx|/2, at least 60). Arrows going back loop 120 below.
- Selection and focus:
  - clicking a card selects it (⌘ adds to the selection); everything not linked to the selection is dimmed (focus
    on a flow);
  - Shift-drag draws a marquee;
  - double-clicking a card opens the page;
  - clicking an arrow shows "from <widget>" and "Jump to widget".
- Zoom is 10–160 %, with ⌘-scroll or pinch around the pointer. "Fit" frames every card. The minimap (click or drag)
  moves the view.

## Storyboard components (fourteenth decompile pass)

- `native_function_pseudocode 0x2d7720c`: Ghidra gave "no result". The built-in lifter shows the Dart
  array-allocation stub: size = (length × 8 + 0x27) & −16, a bump pointer at thread +0x58 with a limit at +0x60,
  header class id 0xd01c, the elements filled with null, and a slow path through +0x208. It is a VM routine, not app
  logic.
- Components are put on the storyboard one at a time, not all at once. When none are left to add, the original says
  "Every component is already on the storyboard." (0x3d414e0), and a component can be taken off again
  (`_removeFromStoryboard` 0x3e1ea10).
  - Rebuilt: with "Show components" on, the toolbar's "+ Component" menu lists the components not yet on the board.
    The ids are saved in `Project.storyboard_components`.
  - Only those components get cards, Dialog / Bottom Sheet arrows and layout slots.
- Right-clicking a card gives: Open page / Open component, Set as Entry page (the Initial Page; "Entry page" 0x3fe95f0),
  Reset position, and, for components, "Remove from storyboard".

## Navigation: builder tabs and full pages

- The original's rail switches a `WorkspaceTab` (0x4093b20). An extension sorts the tabs into builder tabs and the
  rest: `WorkspaceTabExtensions|get#isBuilderTab` (0x3d19c10) and `get#builderTab` (0x3ff1010).
- Builder tabs keep the canvas (`flutter_render_page`, with its `widget_tree` and `canvas_navigation_rail`): Widget
  Palette (`WidgetPalette` 0x3db0030), Page Selector / Widget Tree (`PageSelector` 0x3e3ea50, `WidgetTree`
  0x411af40, `layers` 0x41ed880), Search and Components.
- The other tabs are pages of their own, each with its own screen module in the program:

| Tab | The original's page module |
|---|---|
| API Calls | `pages/api_config_page/…` (api_endpoint_editor_widget 0x41a23e0, api_group_editor_widget 0x4065790, api_variables_panel 0x3d809d0, api_test_widgets 0x41fc290) |
| Data Schema | `pages/data_schema_page/…` (data_schema_folder_tree 0x3ea2b90, data_types_view 0x41c4200, enums_view 0x426dce0) |
| App Events | `pages/app_events/app_event_configuration_view.dart` (0x3e9b900) |
| AI Agents | `pages/agent_builder/agent_configuration_view.dart` (0x41d26c0) |
| Theme Settings | `pages/theme_settings_page/…` (theme_design_system_page 0x41d80b0) |
| Settings and Integrations | `pages/app_settings_page/app_settings_page.dart` (0x40f2a40) |
| Storyboard | `workspace_page/storyboard_v2` |
| Test Pilot, Media | `testPilot` 0x4208510, `media` 0x3d37a90 |

Rebuilt (app/src/workspace.rs):
- `is_builder_tab`: Palette, Pages, Search and Components keep the left panel, the canvas and the properties panel.
- Every other rail item opens a full page: a header (icon, name, one line, "← Back to the canvas") above the section,
  laid out as follows:
  - two columns (list on the left, the selected item's whole editor on the right): API Calls, App Events, AI Agents,
    Test Pilot, Data Schema (folder tree: Data Types, then Enums), App Values (App State | Environment Values);
  - one centred column: Theme Settings, Settings, Media Assets;
  - the whole board: Storyboard.
- The API call and AI agent editors are no longer floating windows: they fill the page.
- Column widths (260–340 px lists, editors up to 720–820 px wide) are estimated.

## Data Schema folders (fifteenth decompile pass)

- `native_function_pseudocode 0x2d784e8`: Ghidra gave "no result". The built-in lifter shows another Dart
  array-allocation stub: header class id 0xa01c, the fast path only for lengths up to 0xfffa, size =
  (length + 0x27) & −16, and anything else through the slow path at +0x208. It is a VM routine.
- The Data Schema page has a folder tree (`data_schema_folder_tree` 0x3ea2b90) and a context menu
  (`data_schema_context_menu` 0x415daf0). Texts: "Create Folder" (0x3c84000), "New Folder Name..." (0x412da60),
  "Move to folder..." (0x3d6bf30) and "Move to New Folder" (0x42301d0).
- Rebuilt:
  - data types and enums have a `folder`, and `Project.schema_folders` keeps folders while they are empty;
  - "+ Create Folder" asks for a name ("New Folder Name...");
  - each section lists its items without a folder first, then one group per folder;
  - right-clicking an item gives "Move to folder..." (No folder / each folder) and "Move to New Folder" (named
    "Folder N", estimated);
  - empty folders can be deleted.
- The generated code doesn't change: folders only arrange the editor.

## App Settings page

Built on the original's `app_settings_page` (0x40f2a40): a list of sections in groups, with the selected section on
the right. Only the sections the person asked for are kept (25, in 6 groups).

Group and section names in the program:
- groups: GENERAL (0x4234b00), Project Setup (0x417dc70), App Settings (0x3d867a0), dynamic links (0x420c3c0),
  in-app purchases (0x3e32df0), Integrations (0x4348a30);
- sections: App Details (0x3e3f860), Nav Bar & App Bar (0x424dae0), Walkthroughs (0x3fa6930), Collaboration
  (0x41e3a90), Firebase (0x4244800), Platforms (0x3e10be0), Permissions (0x42465f0), Project Dependencies
  (0x3d658c0), Push Notifications (0x3d932f0), Mobile Deployment (0x3e413e0), Web Deployment (0x3e98380),
  Publish as Library (0x429a410), Analytics (0x3dfc360), GitHub (0x411d620), Google Analytics (0x4323200),
  Google Maps (0x41b0c70); lower-case keys `languages`, `setup`, `links`, `sqlite`, `adMob`.

Field labels taken from the program:
- Display Name (0x41586c0), Package Name (0x4322b40), Bundle ID (0x3f5ae10), Initial Page (0x3f684e0), Logged In
  Page (0x3e97530), Routing & Deep Linking (0x40a6930);
- Launcher Icon (0x3e98770), Loading Indicator (0x4225d70), Favicon (0x4274980), Show Nav Bar (0x422d460), Selected
  Icon Color (0x3f88110), Background Color, Portrait / LANDSCAPE;
- Role / Editor / Viewer (0x410ffb0, 0x3e310d0, 0x3ef4580), Connect Firebase (0x40e4e80), Generate Config Files
  (0x3d423a0), Region (0x3dc5ef0), Firebase Storage (0x4056850), MacOS / Linux, Permission Message (0x409b600) with
  Camera / Microphone / Contacts / Calendar / Location / Notifications / bluetooth, Environment Values, Add
  Environment (0x3f6d220), Test Mode (0x3f525b0);
- Enable Authentication (0x4352490), Authentication Type (0x42a9520) with Firebase Auth / Supabase / Custom, Email /
  Apple / Facebook / Phone / Anonymous / GitHub;
- Enable Push Notifications (0x41edc80), Deploy (0x416f2a0), Deploy to App Store (0x3f571a0), App Store Connect
  (0x4036fd0), Page Title (0x3e96120), Web Publishing (0x42522e0), Custom Domain (0x424f6c0), Library Values
  (0x4098100), "Web (enables deep linking)" (0x3d62970), Enable Deep Linking (0x3ebdf10);
- Publishable Key (0x4187ed0), Secret Key (0x423d2b0), Merchant display name (0x40fd7e0), Google Pay (0x408e240),
  Stripe Link (0x421a2b0), Enable SQLite (0x3d94360), Android API Key (0x4350750), iOS API Key (0x3df96c0), API Key
  (Web) (0x41cbb60), Enable AdMob (0x3fe2640), AdMob Android App Key (0x40a3fb0), Show Test Ads (0x42a39a0), Banner,
  interstitial, "AdMob is displaying test ads." (0x40deeb0).

The remaining labels are estimated (for example App Store Connect Issuer ID, Track, Measurement ID, utm_*, Nav Bar
Style options, Firebase regions).

Rules:
- Values are saved in `Project.settings` (one key each; tables as JSON rows). Display Name, Package Name, Initial
  Page / Entry Page, Show Nav Bar, the nav bar pages and the current environment edit the project itself.
- Custom Pubspec Dependencies (a package name in lower case, digits and _, and a version, `any` when empty) are added
  to the exported pubspec.yaml.
- Actions that run on FlutterFlow's servers (Invite, Connect Firebase, Deploy, Deploy to App Store / Google Play,
  Publish, Push to Repository) are shown disabled, with the local way to do the same.

## Settings rules (sixteenth decompile pass)

- `native_function_pseudocode 0x2d785f0`: Ghidra had no function there. The built-in lifter shows the Dart GC write
  barrier: header bits tested against the thread mask at +0x50, `ldclr` / `stset` on the object header, store-buffer
  blocks of 0x400 entries and marking-stack blocks of 0x40, flushed through +0x728 / +0x730 / +0x738. It is a VM
  routine.
- **Permissions:** the original's Info.plist keys are `NSCameraUsageDescription` (0x4156320),
  `NSMicrophoneUsageDescription` (0x3fd5de0), `NSPhotoLibraryUsageDescription` (0x4188370),
  `NSLocationWhenInUseUsageDescription` (0x40b6a00), `NSBluetoothAlwaysUsageDescription` (0x4254440) and
  `NSFaceIDUsageDescription` (0x3c5bdf0).
  - Its default messages: "In order to stream a video, this app requires permission to access the camera."
    (0x4088eb0), "This app requires permissions to record audio." (0x4057760), "In order to search nearby, this app
    requires access to your current location." (0x3dcd0a0). The other messages, the contacts and calendar keys, and
    the Android permission names are estimated.
  - Rebuilt: every export (Local Run and Download code) writes the permissions turned on into
    ios/Runner/Info.plist (adds the key, or replaces its message) and into AndroidManifest.xml (adds
    `<uses-permission>` when missing). It is idempotent, and logged as `[CLI INFO] Permissions written to …`.
- **Warnings:** shown at the top of a section, in the original's words, when its condition holds:
  - Push Notifications on without Firebase Auth: "In order to use push notifications, the project must use Firebase
    Auth and have a Users Collection configured." (0x4128f40), plus "Your Firebase project must be on the Blaze plan
    in order to successfully deploy." (0x3dc8ed0);
  - Web Deployment with the Web platform off: "You must enable the web platform in settings / in order to publish to
    the web." (0x3e66cc0);
  - Supabase Auth chosen: "Supabase must be enabled in order to use Supabase Auth." (0x3f87280);
  - AdMob on without App Keys: "Set AdMob App Keys in the Settings in order to use these actions." (0x3e540c0);
  - Links while Deep Linking is off: "Enable FlutterFlow Dynamic Links in Settings in order to use this action."
    (0x3e49320);
  - Permissions: "Permission handling is not currently supported for web." (0x41d86b0);
  - App Assets without an Error Image: "In order to be able to use placeholder error image please define one in app
    assets" (0x4206ee0);
  - Mobile Deployment missing a field: "Must specify all necessary fields in order to deploy." (0x3e84dd0);
  - Firebase without a project: "In order to use Firebase in your app, you will need to enable this and setup a
    Firebase project. You can also do this later in the Settings page." (0x42ab6f0).

## AI Builder

The original has an agent chat: "Build and edit this project by chatting with a coding agent, powered by your own
Claude or Codex." (0x3dfcd50), and "Requires signing in with your own Anthropic or ChatGPT account, and runs on your
existing plan and limits." (0x3d8ce70).

Its program holds:
- adapters for Claude Code (`dart_acp_claude`, `startAcpClaudeSession` 0x3fc56d0, "Failed to start Claude Code CLI: "
  0x426f040, "Claude Code CLI exited unsuccessfully" 0x3cea1a0);
- Codex over its app-server ("Codex sessions run over the app-server" 0x4081620, `CodexJsonRpcBackend`);
- Gemini CLI in ACP mode (`GeminiAcpClient`, "--acp" 0x3d986f0, `_detectAcpFlag`);
- Antigravity (`antigravity_adapter.dart` 0x3e2b650).

| Agent | Install (as the original says it) | Docs |
|---|---|---|
| Codex | `npm install -g @openai/codex` (0x4242350) | https://developers.openai.com/codex/cli (0x3c6fc10) |
| Gemini CLI | `npm install -g @google/gemini-cli` (0x3d8dd70) | https://github.com/google-gemini/gemini-cli (0x3d30630) |
| Antigravity | `curl -fsSL https://antigravity.google/cli/install.sh \| bash` (0x3df2ee0) | https://antigravity.google/product/antigravity-cli (0x423b3d0) |
| Claude Code | `npm install -g @anthropic-ai/claude-code` (estimated) | https://docs.claude.com/en/docs/claude-code (0x3e56090) |

Sign-in, as the original reads it:
- Claude Code: the keychain item "Claude Code-credentials" (0x4028890).
- Codex: "Sign in with your ChatGPT account to access Codex." (0x3f9a510); "CODEX_API_KEY or OPENAI_API_KEY is
  required for API-key login." (0x4137a60).
- Gemini: GEMINI_API_KEY (0x3d8fd10); "Type /auth in the terminal below, then pick "Login with Google" (or paste a
  Gemini API key)." (0x3dd2340).
- Agent files: "Made for Claude Code; other agents get the same files and AGENTS.md, without the automatic check
  after each edit." (0x3dd9650).

Rebuilt (app/src/ai_builder.rs), checked against the agents installed on this Mac (claude 2.1.311, codex 0.166.0,
gemini 0.46.0, agy):

**Finding the agents and their sign-in**
- Each agent is looked for in PATH plus /opt/homebrew/bin, /usr/local/bin, ~/.local/bin, ~/.npm-global/bin,
  ~/.bun/bin and ~/.claude/local, and its version read with `--version` (time limit 15 s).
- Sign-in is checked without sending anything:
  - Claude: ANTHROPIC_API_KEY, ~/.claude/.credentials.json, or the keychain item;
  - Codex: CODEX_API_KEY / OPENAI_API_KEY, or `codex login status` saying "Logged in";
  - Gemini: GEMINI_API_KEY / GOOGLE_API_KEY, or ~/.gemini/oauth_creds.json;
  - Antigravity: ~/.gemini/jetski-standalone-oauth-token (inferred), otherwise "unknown".
- "Test connection" sends one read-only message that must answer OK (time limit 180 s).
- "Sign in…" and "Install in Terminal" open Terminal in the project folder with the agent's command.

**One message, one run**
Each message runs the agent once, without a terminal, in the exported project folder:

| Agent | Command |
|---|---|
| Claude Code | `claude -p <msg> --output-format stream-json --verbose --permission-mode acceptEdits\|plan [--continue] [--model m]` |
| Codex | `codex exec --json --skip-git-repo-check -s workspace-write\|read-only -C <dir> [-m m] <msg>` (Codex refuses folders that aren't git repositories without --skip-git-repo-check) |
| Gemini CLI | `gemini -p <msg> --approval-mode auto_edit\|plan [-m m]` |
| Antigravity | `agy -p <msg> --output-format stream-json --mode accept-edits\|plan [--continue] [--model m]` |

- JSON events are turned into messages:
  - Claude: `assistant` text and tool_use, then `result` with time and cost;
  - Codex: `item.completed` agent_message / file_change, `item.started` command_execution, `turn.failed` / `error`;
  - anything else: the text it carries.
- A non-zero exit shows "<agent> exited unsuccessfully (exit code N)" with the last 6 error lines, and a sign-in hint
  when the errors mention logging in.
- Stop kills the agent; closing the app does too.
- After each message, the files that changed under lib/ and pubspec.yaml are listed.

**Agent files and your edits**
- First message: the project is exported if needed. AGENTS.md and CLAUDE.md are written once, and so is
  .claude/settings.json: a PostToolUse hook that runs `flutter analyze --no-pub lib` after each Edit/Write, which is
  the "automatic check after each edit" for Claude Code.
- No bug when exporting again: every export (Local Run, Download code, auto hot reload) keeps a file changed since
  FullApp last wrote it. What FullApp wrote is remembered as hashes in .fullapp/generated.json, and the export
  logs "[CLI WARN] Kept your changes in …". An agent's edits are never overwritten.

**Checked live on this Mac (real runs, read-only, one "OK" message each)**
- Claude Code 2.1.311: answered OK through stream-json (`system`, `assistant`, `result` with cost 0.297 USD).
- Codex 0.166.0: signed in. The configured model `gpt-6-astra` (from ~/.codex/config.toml) is refused: "The
  'gpt-6-astra' model is not supported when using Codex with a ChatGPT account." With `-m gpt-6-luna`, a model from
  Codex's own catalogue (~/.codex/models_cache.json), it answered OK. So the app:
  - offers that catalogue in the Model list;
  - when a model is refused, says so and points to the list;
  - shows Codex's `item.completed` error items (warnings) as notes, not failures.
- Gemini CLI 0.46.0: not signed in ("Please set an Auth method… GEMINI_API_KEY…"). The app shows "Not signed in"
  and a Sign in hint. Gemini also turns `auto_edit` back into `default` in untrusted folders ("Approval mode
  overridden to "default" because the current folder is not trusted."): "Trust this folder for Gemini" adds the
  project folder to ~/.gemini/trustedFolders.json as TRUST_FOLDER.
- Antigravity (`agy`): answered OK. Its stream-json uses `{"event": ...}`: `init`, `step_update` (`step_type`
  agent_response with `text_delta` pieces, joined into one answer), `result` (`status` SUCCESS, `duration_seconds`).
  The Model list comes from `agy models`.

**AI Builder texts from the original** (target App.framework/App, sha256 803557ba…; strings live in the Dart
object pool, so they have no code references. Pseudocode read at 0xcab670, 0xcab1d8 and 0x2d776b8: they are Dart VM
stubs (stack check sub_2d74294, allocation 0x2d776b8), with no agent logic visible.)
- Install commands:
  - Claude: `curl -fsSL https://claude.ai/install.sh | bash` (0x42059b0). The app used npm before; it now uses this.
  - Codex: `npm install -g @openai/codex` (0x4242350).
  - Gemini: `npm install -g @google/gemini-cli` (0x3d8dd70).
  - Antigravity: `curl -fsSL https://antigravity.google/cli/install.sh | bash` (0x3df2ee0).
- Sign-in texts:
  - "Claude authentication is required." (0x3e91a40), "Please run /login" (0x3e14f90), "Log in with Claude"
    (0x3dcbf10). These make up the Claude sign-in hint.
  - "Sign in with your ChatGPT account to access Codex." (0x3f9a510).
  - "Sign in to " (0x3d3f9c0). This is the button label: "Sign in to <agent>".
  - "Not signed in." (0x4297c20), "Signed in as " (0x41b2f50), "Nothing to install or sign in to with " (0x3d83280).
- Other references in the original:
  - Gemini: `trustedFolders.json` (0x3d3f1d0) confirms the original also handles Gemini's trusted folders; `--acp`
    (0x3d986f0) is how it starts Gemini.
  - Codex: "Codex sessions run over the app-server" (0x4081620).
  - Settings keys: agent_chat_model_ (0x437a620), agent_chat_antigravity_model_efforts (0x3fca500).

**AI Agent panel placement (correction: it is not a page, nor the same as AI Agents)**
- The coding-agent chat is a panel docked beside the editor (agent_chat/ui/agent_dock_host.dart 0x3ee6a20,
  agent_dock_stack.dart 0x3d98d70, state/agent_dock_alignment.dart 0x3dfb200). The ✦ button in the top bar opens
  and closes it ("Open AI Agent Panel" 0x4183890, "Close AI Agent Panel" 0x3e6a240). The left rail's "AI Agents" is
  something else: it holds the app's own agents ("Create AI Agent" 0x42013a0).
- The panel docks on the right by default and can move to the left: "Dock the panel on the left" (0x3fbe0f0),
  preference agent_chat_dock_left_aligned (0x3c75a90).
- It can open in its own window and come back with "Dock into editor" (0x3ec82f0, agent_chat_window_app.dart
  0x4205f00). While an answer is running: "Finish the current turn to dock" (0x40b4e60).
- Header controls:
  - New chat: "New chat" (0x3ef8340).
  - Agent set-up: "Set up your AI agent" (0x3d2ef40).
  - Empty chat title: "Build with the AI agent" (0x3fbdad0).
- Right-click on a widget offers two actions:
  - "Attach this widget to the current AI Agent chat" (0x429a050);
  - "Start a new AI Agent chat about this widget" (0x3e0ada0).
  Both add the widget as context to the message, then show "Context sent. Prompt your AI agent to engage." (0x3ea25e0).
- The panel opens beside the editor and beside every full page. Panel width: 400 px by default, 320 to 640 px
  (estimated).
- Not rebuilt: FlutterFlow's own hosted agent ("FlutterFlow AI Agent" 0x4299ab0, "Nothing to install and no
  sign-in"). It runs on FlutterFlow's servers.

**AI Agent panel texts and preferences** (strings in App's object pool, no code references. Pseudocode read at
0x2d73e54, 0x2d745d4 and 0x2d747f4: Dart runtime entry and error stubs that call through the thread at x26+0x208,
with no panel logic.)
- Message box: "Ask the agent to build or edit this project" (0x3fda160).
- Empty chat:
  - "Build with the AI agent" (0x3fbdad0);
  - "Describe a page, a flow or a fix, and the agent builds it in your project while you watch." (0x418f540);
  - "Type a message below to begin." (0x3fee3d0).
- Modes: "Accept edits" (0x3dc58f0) and "Ask Agent" (0x3e0dbc0). They map to the agent's edit mode and to its
  read-only plan mode (that pairing is inferred).
- Preferences the original keeps:
  - turn chime: agent_chat_turn_chime_enabled (0x3d398b0). Rebuilt as "Play a chime when the agent finishes" (macOS
    Glass sound). Default off (estimated).
  - per agent: agent_chat_model_ (0x437a620), agent_chat_effort_ (0x3c49710), agent_chat_approval_policy_ (0x3ea34d0).
  - per project: agent_chat_draft_ (0x434d370).
  - dictation: agent_chat_dictation_enabled (0x3e42450).

**AI Agent permissions and speed (fix: "it keeps asking for permission and it's slow")**
- The problem: in a non-interactive run the agents can't ask, so every shell command was refused. `flutter pub
  get`, `flutter analyze` and similar stopped the turn with a request for permission.
- Three modes, following the original's per-agent approval policy (agent_chat_approval_policy_, 0x3ea34d0):
  - **Accept edits** (default): edits files and runs the usual development commands without asking.
    - Claude: `--permission-mode acceptEdits --allowedTools` with the DEV_TOOLS list (flutter, dart, ls, cat, grep,
      find, mkdir, head, tail, wc, pod, plus Read/Edit/Write/Glob/Grep/WebFetch…).
    - Codex: workspace-write with `-c sandbox_workspace_write.network_access=true`, so `pub get` can reach the network.
    - Gemini: auto_edit with `--allowed-tools=run_shell_command(flutter|dart|ls|cat|grep)`.
    - Antigravity: `--mode auto`.
  - **Full access**: never asks. Claude and Antigravity use `--dangerously-skip-permissions`, Codex uses
    `--dangerously-bypass-approvals-and-sandbox`, Gemini uses `--approval-mode yolo`.
  - **Ask Agent**: read-only (plan).
- When Claude is refused something, its `result.permission_denials` becomes a rule (`Bash(npm:*)`, or the tool's
  name). The panel then shows "Allow and continue": the rule is saved for the project (ai.allowed) and the agent goes
  on with --continue.
- For other agents, an answer that asks for approval shows "Yes, continue" and "Use Full access and continue".
- Speed:
  - Earlier versions added a Claude hook that ran `flutter analyze` after every single edit (10–30 s each). It is
    replaced by an allow list in .claude/settings.json; old files are updated.
  - AGENTS.md now says to run analyze once, at the end.
  - The four agents are looked for in parallel, so a slow `agy models` or `codex login status` holds up no other.

**Permission Rules (from the original)** (agent_permission_rules_io.dart 0x3d28a20, agent_approval_policy.dart
0x42913d0; strings have no code references. Pseudocode read at 0x2d6fe8c, 0x2d749a4 and 0x2d78438: Dart runtime
stubs — field store with a type check, an error call through x26+0x208, and an allocation.)
- Title "Permission Rules" (0x4113160). Help text (0x3d48360): "Rules are action(target). For example: command(git),
  command(npm run (build|lint|test)), write_file(src/), read_url(google.com), mcp(flutterflow_ai/*). Deny wins over
  ask, and ask over allow. Anything unlisted defaults to ask, which a panel turn cannot answer, so allow what the
  agent should be able to run."
- The rebuild keeps three lists per project (Allow, Ask, Deny) in that syntax. Each turn computes
  allow − (ask ∪ deny), plus anything allowed once; deny is always passed on.
- How each rule reaches the agents:
  - command(x) → Claude `Bash(x:*)`, Gemini `run_shell_command(x)` (the original's form, e.g.
    `run_shell_command(flutterflow)` 0x3f923f0);
  - write_file(p) → `Edit(p**)`;
  - read_url(d) → `WebFetch(domain:d)`;
  - mcp(s/*) → `mcp__s`.
  The deny list goes to Claude's `--disallowedTools`.
- Default Allow: command(flutter, dart, ls, cat, grep, find, mkdir, head, tail, wc, pod). This is the rebuild's
  choice (estimated).
- What the agent was refused becomes a rule in the same syntax. The panel answers it with the original's three
  buttons:
  - "Always allow" (0x41cac00) adds it to Allow and takes it off Ask and Deny;
  - "Allow once" (0x3e227a0) allows it for the next turn only;
  - "Reject" (0x3d6a460) tells the agent to find another way.
- Old "ai.allowed" rules (Claude syntax) are converted into the Allow list.

**AI Agent integration fixes** (from the person's session log)
- **Old export.** The agent worked on a stale export: the folder was only exported the first time. Its "errors"
  (missing app-state values favoriteCount/isBooked, missing flutter_rating_bar) were not in the current generated
  code. The rebuild's export of the Travel template has 0 errors under FlutterFlow's Flutter 3.47.8. Now the project
  is exported again before every message (files someone changed are kept and listed once). The chat says how many
  files the builder updated.
- **Wrong Flutter.** The agent didn't find `flutter`, then used 3.38.9 from ~/development. It now gets the SDK Local
  Run uses (its choice, else 3.47.8 = REQUIRED_FLUTTER, else the newest): that SDK goes first in PATH, plus
  FLUTTER_ROOT, and AGENTS.md/CLAUDE.md name it with its version. The SDK's full path is allowed too.
- **Constant permission requests.**
  - Refused: command(cd) for `cd "<dir>" && …`, and command(rtk), the person's own command proxy that rewrites
    shell commands.
  - Now allowed by default: cd, pwd, echo, sed, which, sort, uniq, diff, test, true, xargs, tree, rtk, and git
    status/diff/log, on top of flutter, dart and file reading. The defaults always apply; Deny still wins.
  - AGENTS.md now tells the agent to run commands in the folder directly, without cd or absolute paths.
- **Analyzer noise.** The original writes analysis_options.yaml as "analyzer:\n  errors:\n    unused_import:
  ignore\n" (0x3d57ce0). The rebuild writes the same. It also replaces the flutter_lints include that `flutter
  create` adds for a package the project doesn't have (flutter_lints 0x428dac0). The Travel export goes from 47
  issues to 7 infos, with 0 errors and 0 warnings.
- Our own AGENTS.md, CLAUDE.md and .claude/settings.json are rewritten when their text changes. Files the person
  edited are left alone.

**Agent files and locking (from the original)** (strings in App's object pool, no code references. Pseudocode read
at 0x2d6fd14, 0x2d6fef0 and 0x2d74e08: a Dart error-call stub, a lazy static-field initialiser, and a null-check
dispatch through x26+0x1d0, with no agent logic.)
- The original writes CLAUDE.md (0x426c990) and GEMINI.md (0x3fe0000) as well as AGENTS.md: "Made for Claude Code;
  other agents get the same files and AGENTS.md, without the automatic check after each edit." (0x3dd9650). The
  rebuild now writes GEMINI.md too, because Gemini CLI reads it and not AGENTS.md. Our copies are refreshed when
  their text changes.
- Locking an edited file: "Locking will overwrite the file with the version generated by FlutterFlow Studio."
  (0x42850f0). The panel lists the generated files someone changed (kept at the last sync) with a Lock button each.
  codegen::lock_file writes the builder's version and records its hash, so the file follows the builder again.

**The agent builds in the builder project, through the flutterflow_ai MCP server (as FlutterFlow does)**
- **The problem.** The agent wrote Dart screens in lib/custom_code/, edited main.dart, and worked in a folder shared
  by two projects called my_app. Its work never appeared in the builder.
- **What FlutterFlow does:**
  - "Chat with a coding agent that edits this FlutterFlow Studio project through the FlutterFlow MCP tools."
    (0x3f75360);
  - "Runs locally on your computer and uses FlutterFlow MCP to interact with your project." (0x3e8f350);
  - the server is named flutterflow_ai (0x427ef60, mcp__flutterflow_ai 0x3d30ee0);
  - it is pre-approved with mcp(flutterflow_ai/*) (0x3d3ff20, "pre-approved flutterflow_ai MCP server for the
    workspace" 0x4118ec0);
  - it is registered per CLI ("registered flutterflow_ai MCP for the agy CLI" 0x41c5ff0).
- **The rebuild:**
  - The same server, `fullapp --mcp-server <folder>` (src/mcp.rs, MCP over stdio). Its tools are named
    after the original's project operations: add_page (0x4112b70), insert_widget (0x3de1480), replace_widget
    (0x423b8b0), delete_widget (0x40553d0), move_widget (0x3e9da20), delete_page (0x3ee6730), update_app_state
    (0x3c56b00), create_data_type (0x3ea0640), plus get_project and get_page for reading.
  - Since pages are Dart (PLAN_MIGRATION.md phase 6), the page tools are get_page_dart (a page, its outline, or one
    widget), apply_page_dart and check_page_dart (a page or one widget). The JSON page tools (get_page, add_page,
    insert_widget, replace_widget, set_props, delete_widget, move_widget) stay, listed last and described as
    deprecated (`mcp::DEPRECATED`): they are the original's operation names and older agents may call them.
  - The tools edit fullapp/project.json. After the turn, FullApp loads it into the builder (one undo step brings
    the previous version back) and regenerates lib/.
- **Registration per agent:**
  - Claude: `--mcp-config` plus `mcp__flutterflow_ai` allowed.
  - Codex: `-c mcp_servers.flutterflow_ai.command/args`.
  - Gemini: the project's `.gemini/settings.json` (`trust: true`) plus `--allowed-mcp-server-names`.
  - Antigravity: its registration method isn't known, so it edits fullapp/project.json as described in AGENTS.md.
- **Instructions.** AGENTS.md/CLAUDE.md/GEMINI.md say to build with these tools, to add to the project rather than
  replace it, and not to write screens in Dart or edit generated files. The agent can check its result with
  `fullapp --check-project fullapp/project.json`.
- **Validation of what the agent writes:**
  - missing fields are filled from the builder's defaults (Node::new / Page::new);
  - ids 0, missing or repeated get fresh ones;
  - an empty route becomes /lowerCamelName;
  - an unknown widget kind is refused with its name, and the project is left unchanged.
- **One folder per project.** ~/FullApp Projects/<package> belongs to the project named in .fullapp/owner;
  another project with the same package name gets <package>-<id>. Switching projects switches the folder and starts
  a new conversation.
- **Checks.** Unit tests cover the tools and the loader. The MCP handshake (initialize, tools/list,
  tools/call get_project) was checked against the built binary. A live run with Claude was blocked by this
  environment's auto mode, so it isn't verified.

**MCP texts and tool names (from the original)** (strings in the object pool, no code references. Pseudocode read
at 0x2d6ff5c, 0x2d74294 and 0x2d78a50: a tail call into the runtime entry 0x2d73e54, the stack-overflow check stub,
and a write-barrier helper through x26+0x1f8. No MCP logic is visible there.)
- Tool names the agents report are read back to the project operation with the original's pattern
  `^(?:mcp_+)?flutterflow_ai_+([A-Za-z0-9_.-]+)$` (0x3fcf5d0). Claude's `mcp__flutterflow_ai__add_page` and
  Gemini's `flutterflow_ai__add_page` both show in the chat as "✦ add_page <name>".
- When a conversation starts, the chat shows "Registering the MCP server" (0x3d560c0). The original also has
  "Building the FlutterFlow MCP server" (0x3ff6860) for compiling its own server. The rebuild has no such step:
  its server is built into the program.


## Visual layout audit — 2026-11-08

No new claim about original parity is made. Prior native-analysis findings were reused; the original runtime UI was unavailable (CUA denied access). Browser validation was attempted but its host was unavailable.

Rebuild design choices, **estimated**, not recovered original constants: canvas toolbar wraps below 412 logical px; the AI assistant floats below 1450 logical px so the canvas remains available. Settings and workspace content widths are capped to available width. Screenshot sessions reset egui memory for repeatability.

`--audit <directory>` lays out the real egui screens without launching a native window and rasterizes meshes on the CPU. It captures 47 states at 1100×700 and 1600×1000, with a manifest and HTML gallery. These images are layout review artifacts, not native GPU screenshots or proof of interactive/service parity. The existing `--screenshot` native path is preserved.
# Main executable verification — 2026-11-08

## Follow-up: title-bar reference trace

Opened the original main executable again with `core_target_open` in Deep mode:
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.

`native_strings_find` found `flutterflow/window_appearance` at `0x1009990d0`,
`flutterflow/window_state` at `0x1009990f0`, `setUnifiedTitleBar` at
`0x100999270`, and `titleBarDoubleClick` at `0x100999230`
(evidence `ev_1aa8d40304379e7b1db2770f49eba86ad5b024e3d6b7b73ea145ab2e62e3c6e4`).
These establish channel/method names, not their behavior or numerical settings.

`native_xrefs_list` followed `titleBarDoubleClick` to instructions
`0x100006328` and `0x100007e80`
(`ev_ab242d0354fff895b85ff417ed9b9779eb58e9fd272a96883ad29146b344613c`).
`native_function_find` placed the latter in the MainFlutterWindow
`awakeFromNib` method-channel closure at function entry `0x100007af8`
(`ev_102c7d51f70303f3afc88339687ca787d71dafbf9cacde428a5a6137f7ecde10`).

The `native_function_pseudocode` request for `0x100007af8` was awaited and
returned `timed out awaiting tools/call after 300s`. It returned no pseudocode
or evidence ID. Server-side completion is unknown. No values, formulas, or
behavioral rules were recovered from this function, and no implementation
change is justified by this trace. Do not describe this as successful
decompilation or repeat this cold request without resolving the timeout.

Validation for this follow-up: `cargo build --manifest-path app/Cargo.toml`
succeeded with 17 warnings. Browser validation was attempted through CUA;
it returned `The browser access host is unavailable`. The requested Deep
analysis, evidence-based behavior changes, and browser validation remain
incomplete.

This pass opened `/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`
with `core_target_open` in Deep mode. SHA-256:
`3352d0388a5f514f71c59f08648bd7f78410bcc657da4b83c5206bba1937ed2d`.
Addresses below belong to this executable, not the Dart App framework used in
earlier entries. This is a partial investigation, not completion of Deep analysis.

`native_strings_find` found `MainFlutterWindow` at `0x100826c90` and
`FlutterFlow_Studio/MainFlutterWindow.swift` at `0x100998fb0`
(evidence `ev_0a8898f0cd6a6b93bdd0e1cbd7d55de10d99785480d6625d784f7e16c7ce41de`).
`native_xrefs_list` followed the latter to `0x10000adf4`, inside
`CustomWidgetWebView.init(coder:)`
(`ev_c879bc913176bf872edd3706d43c1d43596c498caa7105b2a458bb14737d6619`).
This reference does not establish editor layout formulas.

Function-name search found `AppDelegate.applicationShouldTerminateAfterLastWindowClosed`
at `0x10001cc78` (`ev_62c4568b49dcc946e261d2f460dbdc56303c3bdcda6b81abda41fc9f5c8467a5`).
The completed `native_function_pseudocode` result is:

```c
w0 = 1;
return w0;
```

Evidence: `ev_7c5e8e95d68508df80ad43dcd1c903e95690c7ec1bab5744d0a95fcd3b812a5b`.
Interpretation: the original requests termination after its last window closes.
The reconstruction already closes with its root window and runs `FlowApp::on_exit`
to stop local processes and save the editor; no new numerical rule is needed.
The tool explicitly reports **deep_engine_unavailable**: Ghidra stopped before
ready, so the pseudo-code came from the built-in register-level lifter. This is
not successful Ghidra decompilation. Function discovery also stopped at 50,000
functions; indirect runtime references remain unknown.

Browser verification was attempted but returned `The browser access host is
unavailable`. No browser validation or exhaustive original/rebuild parity is claimed.

The subsequent `native_function_pseudocode` call for the reference at
`0x10000adf4` was awaited to completion of the client request, which failed with
`timed out awaiting tools/call after 300s`. No pseudo-code was delivered for
that function. A client timeout does not prove server work stopped. Do not
repeat that cold analysis unchanged: the host MCP tool deadline needs more
than 300 seconds with startup, cleanup and delivery headroom
(`mcp_servers.<server>.tool_timeout_sec` in Codex). No editor formula was
recovered in this pass, so implementation values were not changed on speculation.
Validation: `cargo build --manifest-path app/Cargo.toml` succeeded with 17
warnings; `cargo test --manifest-path app/Cargo.toml` passed all 24 tests.



### Reversible macOS title-bar appearance, verified with Ghidra (2026-11-08)

Direct Ghidra 12.1.4 headless decompilation completed for main-executable
function `0x100006e38`. `evidence/ghidra/unified-title-bar.c`, its named ARM64
assembly, and `unified-window.log` preserve the result. Assembly evidence
`ev_d92b689c8557baf20af92d04e9320b714bf356828f364e0fa407feecc82d73f8`
corroborates the Boolean comparison, title visibility/transparency calls,
style-mask bit `0x8000` addition/removal, and button repositioning when enabled.

The reconstruction now applies those appearance changes once per transition,
including restoring the native title bar on disable. The macOS project-name
menu exposes "Unified title bar" without a CLI. Menu placement and session-only
storage are adaptation choices; `--unified-title-bar` still sets the initial
state. Fullscreen and unrelated style flags are preserved. Broader Dart-editor
equivalence remains unknown. Browser access was attempted but CUA reports
"The browser access host is unavailable".

### Languages settings catalogue (2026-11-08)
The empty manual table is replaced with a searchable catalogue of 184 ISO 639-1 languages and eight common locale variants (192 entries). Checkbox selection stores the existing `lang.list` JSON row format; saved custom locale rows remain visible. New projects initially show English; a default-language dropdown uses the selected languages, and removing the default chooses the first remaining language. The last language cannot be removed. This configures the builder project and does not automatically translate text or claim generated-app localisation support.
Validation: offline cargo build (17 existing warnings), 28 passing tests including saved/custom locale persistence and catalogue coverage, CPU-rendered Languages panel at 1100 and 1600 px, and rebuild_check passed. Browser validation unavailable: CUA reports “The browser access host is unavailable”.

## Project setup connections (implementation, 2026-11-10)

`project_settings.rs` and `localization.rs` implement the Project Setup completion described in SETTINGS_REVIEW.md. Local branch merge rules, text-hash translation keys, UI defaults and explicit dependency-scan behavior are reconstruction decisions, not recovered original algorithms. Platform permission identifiers retain previously sourced values where applicable; added presets and SDK wiring are implementation additions. Online adapters follow the public provider APIs: https://docs.cloud.google.com/translate/docs/reference/rest/v2/translate ; https://supabase.com/docs/reference/api/v1-get-database-openapi ; https://supabase.com/docs/guides/api/creating-routes ; https://pub.dev/documentation/permission_handler/latest/permission_handler/Permission-class.html . No remote credentials or exact original service parity were established.

# Dynamic Children: fresh original-function pass — 11 November 2026

This pass completes **23 separately awaited `native_function_pseudocode` reads**:
the installed main's channel-registration function and 22 application functions.
All requests returned; none remains pending. These are focused reads of the
functions behind the recently changed inspector, not decompilation of the whole
FlutterFlow product. Production changes are in `src/inspector.rs`, `src/right.rs`
and the generated-child path in `src/codegen.rs` (now `src/codegen/tree.rs`).

## Targets, names, settings, messages and reference chain

`core_target_open` opened the actual installed main executable,
`/Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio`, SHA-256
`edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b`.
The first attempted path ending in `MacOS/FlutterFlow` did not exist; it was
corrected to the bundle's actual executable before analysis.
`native_strings_find("flutterflow/window")` found the appearance channel at
**0x10099f960** and state channel at **0x10099f980**. `native_xrefs_list` followed
the appearance string to the registration closure at **0x100007520** (reference
instruction **0x1000079f0**). The completed main pseudocode read requested an
interior address, **0x1000079c4**, and resolved to that entry. It registers native
plugins/channels; it does not implement Dart Dynamic Children. Evidence:
`ev_00b892d746d14dc22cc4308f5c06077ff55552adda0500253c80b15fa9010032`,
`ev_dd2834d23d318a67470df903b20f3c02c3dc0d562c62fb10b2c9f333addfb004`,
`ev_a7cd03ba0a71d1cf9d7c791f4742281880bc3ac0c2489d2f4fdf84a0b380f110`.

The application logic resides in the same bundle's
`Contents/Frameworks/App.framework/Versions/A/App`, SHA-256
`f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0`.
Fresh searches found these **data/string addresses**:

| Name, setting or message | String address |
| --- | --- |
| `get:allowChildGenerator` | 0x41c9890 |
| `Generate Children` | 0x3f8c480 |
| `Generating Children from Variable` | 0x3d67950 |
| `Max Items` | 0x40b35a0 |
| `Variable name cannot be empty` | 0x42b3c50 |
| `Dynamic children variable name is invalid on ` | 0x439b120 |
| `generateDynamicChildrenFromList` | 0x41bacb0 |

Search evidence: `ev_843a363891a6e732c37198a15bd3e15c652dd65562ce38730ddf1f37b3cf48a3`,
`ev_b18386bff81aba9d0afcf9108338b1b739a7b756c992845f63be3654fdc88640`,
`ev_fbaa550bd28fae744e52b696e39c4337ec0150c992316f1e62566d49a3f8d888`,
`ev_394e175ce729dece0bdf915495bb87f94e112aa53da608842c41249f527a7c33`,
`ev_86821546eb97d44bfda4045719abb9b1cf586958d768b7a7cd9bdbaa07d63a41`.
The exact literal `Generate Dynamic Children` is absent from this installed
binary's deterministic string search; it remains the rebuild's existing label.

The ordinary string-xref tool reports zero references for these Dart strings
(including `Max Items` and `Generate Children`). That is an engine limitation,
not proof that the controls are unused. The fresh ARM64 instructions load Dart
pool slots instead. The same-build retained snapshot supplies names, function
boundaries and pool descriptions; the original binary is hash-checked and each
selected instruction span is freshly extracted. `functions/manifest.json`
records hashes of those metadata inputs and the original, file offsets, calls
and decoded pool-load references. This pass does not claim a fresh complete
snapshot decode. References actually followed include:

- **0x1f9b010** in property-panel build **0x1f9ada8** calls inspector eligibility
  **0x1f9cecc**, which calls **0x188790** at **0x1f9cf00**.
- **0x1f93580** loads `Generating Children from Variable` from **PP+0x1aac50**;
  **0x1f93640** loads the name-input regex `[a-zA-Z0-9_]` from **PP+0x10f630**;
  **0x1f938b8** loads the Max Items label object from **PP+0x1aac88**.
- **0x1f94d68** calls the shared validator **0xbb8cf0**. The latter loads its
  two-character minimum error from **PP+0x99b00** at **0xbb8fd8**.
- Generator wrap **0x1e0338** compares the stored maximum to zero at
  **0x1e0438**, selects the limiting flag with `csel ... gt` at **0x1e0444**,
  and loads the actual `.take(` / `).toList()` strings from **PP+0x3fcc0**,
  **PP+0x3fcd0** and **PP+0x3fcc8**.

## Completed functions and real rules

| Function entry | Recovered role / rule |
| --- | --- |
| **0x1f9cecc** | Inspector eligibility = `allowDynamicChildren(node) && !node.backendQuery.parameter.isList`. A list backend query owns child generation, so the separate generator control is hidden. |
| **0xc986e0** | Widget eligibility delegates to its code generator. |
| **0x188790** | Node eligibility obtains the widget's code generator and defaults a missing generator to false. |
| **0x4a25f8** | Base code-generator eligibility compares its allowed-child category to `NumAllowedChildren.many`, enum value **2** (PP+0x712a8). |
| **0x1886fc** | Dynamic-child detection includes list backend queries as well as a present generator variable, after widget eligibility. |
| **0x1f934bc** | Generator editor: name input allows `[a-zA-Z0-9_]`; Max Items is an Integer input; zero is shown as empty; its prompt is `Leave empty for no limit...`. Remove/Cancel/Save are real original buttons. |
| **0x1f947cc** | Generator validity checks the binding validator and a nonempty identifier name. |
| **0x1f94d14** | Name validation obtains the existing scoped names, then calls the shared name validator with default options. |
| **0xbb8cf0** | Default name rules include nonempty, minimum **2** characters, no numeric first character, reserved-name rejection, allowed characters, no `__`, no leading/trailing `_`, and normalized-name collision checks. Optional flags can alter several rules. |
| **0x1f94404** | Reset updates generator state through a callback, with an optional initialization flag. |
| **0x2389c0c** | State initialization calls reset and then tries restoring a draft. |
| **0x1f944b0** | State updates also propagate to the draft manager unless the initialization flag suppresses that. |
| **0x1f946c0** | Reset deep-copies an existing generator; otherwise it creates one with an **empty identifier name** and an empty variable. It does not invent the name `item`. |
| **0x1f94d88** | A name edit updates this editor's generator state. |
| **0x1f94c2c** | Max edit stores `int.tryParse(text) ?? 0`; it is not clamped to 100,000 or to unsigned values. |
| **0xed9c34** | Binding validation uses a list-typed parameter identified as `generator-variable`. |
| **0x10f2e38** | Existing generator names are collected from scoped nodes through closures; the complete collision traversal is not rebuilt here. |
| **0x1e0338** | List preparation materializes the list, null-falls back where needed, and adds `.take(maxItems).toList()` **only when `maxItems > 0`**. Debug serialization separately takes the first **100**; that is not the generated list's limit. |
| **0x423a68** | Eager dynamic children use `List.generate(list.length, (index) => generatedChild)`. |
| **0x423f3c** | The first child is the template; the empty-child branch uses a separate fallback string. |
| **0x187804** | Generated item count is the dynamic list name followed by `.length`, or empty code for non-dynamic children. |
| **0x18788c** | Selects the paged controller's item list, the explicit generator list, or the backend query result name. |

The resulting item-count formula is:

```text
limit = parsed integer, or 0 if parsing fails
generatedCount = limit > 0 ? min(sourceList.length, limit) : sourceList.length
editorMaxText = limit == 0 ? "" : limit.toString()
```

All 22 application Craft receipts and their evidence IDs are in
`evidence/dynamic-children-deep20261111/craft-functions-complete.json`; the main,
searches, failed whole-App lookup and xrefs are in `craft-receipts.json`.
Every selected raw span is byte-identical to the installed original and opens
at its original virtual address, rather than being assigned a guessed address.

## Build changes and limits

Both the contextual Properties panel and dedicated tab now use the original
query-dependent eligibility rule. The rebuild maps its local typed query
shapes as follows: Collection/Supabase are lists unless `single`; Algolia and
SQLite return lists; Document is scalar; API responses remain raw JSON and need
an explicit list/path selection. This mapping is an adapter for the local
project schema, not a recovered copy of every original query type. Merely
changing selection or query shape does not erase saved generator settings.
This pass changes inspector availability, not the complete original automatic
backend-query code-generation pipeline.

New generator names now start empty. Name typing uses the recovered ASCII
filter; validation adds the two-character minimum, double/edge-underscore rules
and the original 44-word reserved collection at PP+0x3b310. That collection's
description was retained from the same-build original in
`object-inspector-deep/pool-collections.json`, not freshly decoded in this pass.
The pre-existing `valid_identifier` restrictions remain, and local camel-case
normalization still adapts the rebuild's generator names. Complete original
project/library collisions, optional validator flags and draft/Save/Cancel
semantics remain unimplemented; the rebuild continues its existing autosave.

Max Items is now a signed 64-bit field with an empty no-limit prompt, replacing
the guessed `0..=100000` drag control. Signed decimal input parses to the stored
integer or zero; other Dart `int.tryParse` forms are not claimed. A node-scoped
editing buffer preserves a temporary minus sign while typing. Negative and
zero values leave the full source list; positive values use the recovered
formula in both native preview and Flutter export. Existing nonnegative saved
JSON values remain readable. Native drawing still has a separate local
1,000-child rendering safeguard; that is not an original business rule or an
export limit. The original debug-only 100-item serialization is documented and
is not transplanted into the actual list limit.

## Engine honesty

Craft's whole-App lookup could not recognize the requested Dart function.
Its bridge times out/stops before Ghidra is ready, so the 23 successful Craft
reads explicitly report the approximate built-in register-level lifter. They
are not described as successful Craft/Ghidra output. Independently, standalone
Ghidra finishes **22 App function reads plus the main registration read**, with
saved C, logs and completion records. Ghidra's generic Dart calling convention
can include spurious fallthrough after throw stubs; exact branches/constants
above were cross-checked against fresh annotated ARM64 instructions and pool
loads. The harmless blocked cache-maintenance write is preserved in its logs.
No runtime trampoline is presented as inspector business logic.

Final validation: **236 Rust tests pass; one existing test remains ignored**;
compilation has zero errors and 17 existing warnings. The two fresh Chrome157
runs complete **287 steps, 110 real egui actions and 43 explicit observations**
at native viewports1600×1000 and1100×700, without console/page errors. All111
native states are retained and the fixture is restored. `verify.py` checks all
declared observations, original spans, completed decompilations and final DOM/
native agreement. `rebuild_check` passes compilation, native startup1535×986
and465 mechanics values. Representative native controls and startup were
visually reviewed. The corrected main symbol is1560bytes; its earlier wider
span, failed initial build and failed browser attempts remain separate. The
final walkthrough explicitly scrolls the inspector back to its tabs after
query-result changes. See `evidence/dynamic-children-deep20261111/README.md`
and `validation.json`. Full original parity remains unverified.

## File Explorer and per-file configuration — supplied references, 2026-11-11

Reference: `attachments/picture-3.png` and `attachments/picture-4.png`, visually
read for this task. This section records implemented local behavior, rather than
new claims about original machine-code functions.

- The first rail entries are Widget Palette, File Explorer, Search, with no
  intervening Widget Tree button. The tree is a section of File Explorer and
  can be expanded to its own explorer view. Page/component selection returns
  to the canvas. Search and the palette retain their existing implementations.
- The explorer's All/Pages/Components/Custom Code scopes and search include
  custom source definitions. The add menu creates pages, components, custom
  actions/functions/widgets, folders and flow groups. Organizational folders
  retain their members and support moving items and deleting a folder while
  keeping its files.
- Flutter contains main.dart; Android contains AndroidManifest.xml,
  proguard-rules.pro, build.gradle and MainActivity.kt; iOS contains Info.plist,
  Runner.entitlements, AppDelegate.swift and Podfile. Selecting a file opens an
  inline code workspace with settings on the right, preserving the explorer.
- main.dart remains generated and locked. As stated in picture-4, an eligible
  startup action has zero arguments; BuildContext counts as an argument.
  Initial actions follow binding initialization. Final actions precede runApp
  after the builder's own initialization. Calls retain the declared identifier
  and their configured order. Referenced sources cannot be deleted, rename
  updates hooks, and Used by links return to the main file.
- File settings persist in project JSON. Save requires valid identifiers,
  unique keys, valid typed values and valid XML where applicable. Platform
  editing requires unlocking. Main variables become typed Dart constants;
  platform placeholders use their configured values with XML escaping.
  Invalid or missing XML roots, duplicate entries, missing required Flutter
  declarations and unresolved placeholders block Save/export. Full language
  checking of arbitrary platform code remains the platform compiler's job.
- Exports preserve existing scaffolds and manual external edits. Structured
  additions replace their own managed blocks. Explicit file settings survive
  the general permission patcher and are applied after its generated values.
  Existing Gradle Kotlin scaffolds remain active unless a Groovy override was
  explicitly edited. See `evidence/file-explorer20261111/README.md` for scope
  and the browser adapter's boundary.

## File settings: fresh action-chooser function pass — 12 November 2026

This pass opens the installed original's main executable with core_target_open,
searches names/settings/messages with native_strings_find, follows native xrefs
and Dart pool/direct-call references, and awaits every native_function_pseudocode
response before proceeding. The native handler at **0x100005cb8** and **19 App
functions** have completed Craft pseudocode reads. The same 20 functions also
have completed independent standalone Ghidra reads. No decompilation request
remains pending.

Original main SHA-256:
edca4544df2ea06bdd07295e67b2052cca5d13333879530926425013b45f568b.
Original App framework SHA-256:
f83aba2e53638a23a340101201b62ab3f988c8f91199c178d7c66d62f7d484e0.

### Reference chain and exact addresses

The executable is /Applications/FlutterFlow.app/Contents/MacOS/FlutterFlow Studio.
Its native **0x100005cb8** handles platform method calls, including title-bar,
clipboard and interface-scale messages. It establishes the native/Dart
boundary; it is not presented as the main.dart action chooser.

Business code lives in Contents/Frameworks/App.framework/Versions/A/App.
Fresh string searches find MainCustomActionLocation at **0x421f6a0**, Final
Actions at **0x3dac1d0**, the argument-validation suffix at **0x3e999e0**, and
the missing-action message at **0x4399770**. These are string addresses, not
function addresses. Native xrefs to the first two are empty: the engine does
not recover Dart's computed pool references. The whole-App lookup of
**0x2340a58** is explicitly retained as a failure, not counted as a completed
function.

Names, boundaries and pool-slot descriptions use the retained snapshot of this
same App hash. extract.py freshly extracts each machine-code span, preserving
its real virtual address, and decodes direct branch destinations and pool loads.
functions/manifest.json records original offsets, span hashes, metadata hashes,
loads and direct reference edges. Exact original spans were opened as raw ARM64
targets at their original addresses for the completed Craft reads.

The original builder at **0x1937f68** calls **0x1939838**. The filter loads the
threshold from **PP+0x23bb0** at **0x1939898** and calls **0x14971d4** at
**0x19398ac**. Action initialization **0x23400b4** obtains all custom actions
from **0x2340318**, creates the eligibility filters, and maps each accepted
action to search terms. **0x2340a58** reads the action identifier and passes a
list containing that one raw name to **0x1498680** at **0x2340ae0**.
It does not build the five normalized terms used by the widget-name picker.
**0x14976ac** passes alwaysMatchPrefix=false to **0x1497740** at
**0x14976ec**. The scorer calls distance **0x1497ce4**, which calls similarity
**0x1497d1c** at **0x1497cf8**.

| Function entry | Directly read role / recovered rule |
| --- | --- |
| **0x100005cb8** | Native platform method handler; separate from Dart business logic. |
| **0x23400b4** | Initializes the chooser, eligible action list and text-search index; initializes search text to empty at **0x2340258**. |
| **0x2340b38** | Eligibility predicate negates custom-action Boolean field index **8** (Include BuildContext). |
| **0x2340b74** | Eligibility predicate checks that custom-action parameter list index **1** is empty. |
| **0x2340a58** | Indexes exactly one term: the raw action identifier. |
| **0x1939838** | Empty query returns the original list; otherwise calls fastSearch with explicit threshold **2.0**. |
| **0x19398e8** | Builds a keyed widget object; its artifact label contains "query-edit" for extraction convenience, but this is not claimed to be the query update callback. |
| **0x1937f68** | Builds the chooser; pool texts include "Choose custom action", "Search custom actions...", "No matching actions" and the BuildContext explanation. Both modern and earlier theme branches exist. |
| **0x1498680** | TextSearchItem.fromTerms constructs the term objects from the supplied raw list. |
| **0x14971d4** | fastSearch scores candidates, sorts ascending and stops at the threshold. Library default **1.5** is overridden by this chooser's **2.0**. |
| **0x14976ac** | Computes term score with prefix override **false**. |
| **0x1497740** | Case-insensitive score after the one-character special case; exact match scores **0**; plain-name score is distance × UTF-16 query length. |
| **0x1497ce4** | Distance = **1 − Jaro-Winkler similarity**. |
| **0x1497d1c** | UTF-16 matching; window **ceil(queryLength / 2) − 1**, prefix capped at **4**, prefix weight **0.1**. |
| **0x14ab8d8** | Companion search predicate is strict <; fastSearch independently stops for scores >= threshold. |
| **0x25ddf14** | Reorder handler records old/new indexes, updates stored actions and refreshes generated code. |
| **0x25de1b0** | Inserts the original item at the new pre-removal boundary, then removes the old item at old < new ? old : old + 1. |
| **0x25dee78** | Remove handler updates custom-code state and refreshes editor code. Its deeper removal closure is outside this pass. |
| **0x192ed14** | File-variable editor has modern/earlier-theme branches; not proof of a new variable-validation rule. |
| **0x192f5e4** | Value editor uses VariablePurpose.nativeConfigFile (enum **18**) and project-update category customCode (enum **14**). Value-control height is **32** in modern chrome, **40** otherwise. Full variable binding is not reconstructed here. |

The threshold's pool mapping is retained metadata; its serialized bytes are
freshly read from original file offset **0x81c63e3**: bits
**0x4000000000000000**, IEEE-754 value **2.0**. The signed-varint decode and
bytes are preserved in pool-threshold.json.

### Formulas used by the build

Each action has the single term action.name, zero penalty and
alwaysMatchPrefix=false. Empty input preserves source order. Nonempty input
sorts by ascending score and keeps **score < 2.0**.

~~~text
q = lowercase(query); t = lowercase(action.name)
plainScore = (1 - JaroWinkler(q, t)) * UTF16Length(q)

Jaro = (m / length(q) + m / length(t) + (m - transpositions/2) / m) / 3
JaroWinkler = Jaro + min(commonPrefixLength, 4) * 0.1 * (1 - Jaro)

if raw term has UTF-16 length 1:
    score = raw query starts with raw term ? 0 : 4
else if q == t:
    score = 0
else if t contains no spaces:
    score = plainScore
else if t starts with q:
    score = max(0.05, 0.5 - length(q)/length(t))
else if t contains q:
    score = max(0.05, 0.7 - length(q)/length(t))
else:
    wordScore = min(sqrt(numberOfWords+1) * (0.1 + score(q, word)))
                over words with UTF-16 length > 1
    score = min(plainScore, wordScore, score(removeSpaces(q), removeSpaces(t)))
    if no word is considered: score = 0
~~~

Similarity returns 0 if either input is empty and 1 for identical nonempty
inputs. Lengths and positions use UTF-16. The one-character case occurs before
case folding, including its case sensitivity. Stable tie order is a local
adapter choice; Dart List.sort does not guarantee stable ties.

~~~text
reorder(list, old, insertionBoundary):
    insert(insertionBoundary, list[old])
    removeAt(old < insertionBoundary ? old : old + 1)

equivalent finalIndex =
    old < insertionBoundary ? insertionBoundary - 1 : insertionBoundary
~~~

Up/down controls now use that insertion-boundary operation: up passes i-1,
down passes i+2. Settings remain separate local initial/final lists.
The original's drag-and-drop UI is not claimed.

### Production changes, evidence and remaining boundaries

src/palette_search.rs adds the recovered single-term action search, preserving
existing named-item and variable-picker options. src/file_editor.rs connects it
to real search inputs for initial/final actions, resets search on chooser open,
uses the original search/empty messages and applies the recovered reorder
operation. Existing validation rejects actions with parameters or BuildContext.
The existing local rule excluding actions already in the same section remains;
it is not newly attributed to the original. Search leaves project data alone
until an action is chosen.

Craft's Ghidra bridge times out or stops before startup, so completed Craft
pseudocode explicitly uses the approximate built-in register lifter.
Independent standalone Ghidra completes all **19 App functions plus the native
handler**. Both outputs are retained; original instructions and pool annotations
disambiguate Dart calling conventions and throw-stub fallthrough. The blocked
Ghidra cache-maintenance write is preserved in logs. Raw business functions are
not VM stubs.

completed-reads.json names all **19 completed App reads** and evidence IDs;
initial-craft.json contains the separately completed native handler.
Search/xref failures remain in initial-references.json. Every selected function's
full receipt and pseudo-C is saved, including the complete 1,174-line chooser
build. Primary upstream text_search source at commit
681f2abb5d80f69d689ee7e34cafbbbd2b02324c is preserved solely as an independent
executable oracle, not represented as decompiled source. reference-vectors.json
holds **135** independently executed name/query cases, scores and sorted results,
including strict-threshold and raw-term differences. Rust tests compare every
score and membership; ties are compared by score, not a Dart stability guarantee.

This pass does not establish full-product parity. Native-config bindings,
dependency-provided actions, full original variable validation, remote services
and pixel equivalence remain outside its verified changes. Earlier lock,
startup generation, camelCase and XML function passes retain their own evidence;
none is relabeled as a new read from this pass.

Final validation: **265 Rust tests pass; one pre-existing system test remains
ignored**. The final build has zero errors and 17 existing warnings. Three
fresh Chrome runs complete **231 browser steps, 75 native commands and 27
explicit assertions** at native editor sizes 1600×1000 and 1100×700, without
console/page errors or pending commands. Search typo/case/no-match behavior,
chooser reset, eligibility, up/down ordering, disk save, editor reload and
actual Flutter export are exercised. Both representative browser screenshots
were visually inspected. The original test fixture is restored.

The browser controls dispatch real pointer/key input into production egui;
its pictures rasterize production meshes on CPU. They are not represented as
a native original/GPU comparison or a product web port. native-startup.png is
a separate real native startup capture from rebuild_check.

One initial browser attempt found the menu closing on a search-field click;
the production menu now uses CloseOnClickOutside and the accepted runs
exercise typing successfully. A subsequent recorder attempt ended before all
queued native commands completed; its receipt remains excluded. The fresh
accepted runs have zero pending work. Both attempts are retained in
excluded-browser-attempts.json, without counting them as passing final runs.

The first rebuild_check flagged Storyboard zoom factor 1.25 despite the
unchanged production definition in src/storyboard.rs:19 and its use in the
zoom-in control at :518. A repeated check against the identical sources and
binary passes all three checks, including all **516 mechanics entries**.
Both reports remain saved; no numeric value or behavior was changed to
satisfy that transient report. verify.py validates current original bytes,
all completed reads, primary-source oracle vectors, native/browser state
agreement, export order, source/binary hashes and the successful final check.
