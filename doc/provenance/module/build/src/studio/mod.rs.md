# module/build/src/studio/mod.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 20 — `pub const RIGHT_PANEL_WIDTH: f32 = 318.0;`

```text
The properties panel on the right: its cards 302 wide from 1288 to 1590 in a 1600 window (FlutterFlow 7.2.44,
evidence/parite/proprietes/flutterflow/*/01-panneau-haut), inside the panel's margins (6 left, 10 right).
```

## ligne 39 — `pub const LUCIDE_GIT_BRANCH: char = '\u{e0e2}';`

```text
Codepoints in the original's Lucide300.ttf, identified on rendered glyph sheets
(evidence/original-capture20261112/tools/lucide-*.png) and matched to the
icons in the original's builder tour videos.
```

## ligne 241 — `pub fn format_relative_timestamp(elapsed_secs: u64) -> String {`

```text
formatRelativeTimestamp (0x28996d4): the dashboard's age of a project, from whole minutes, hours
and days (weeks of 7, months of 30 and years of 365 days).
```

## ligne 267 — `pub fn project_meta_line(updated: u64) -> String {`

```text
projectMetaLine (0x28995a4) for a project of the person's own: "Edited <time> by you".
```

## ligne 283 — `crate::setting::integration::upgrade(p);`

```text
Settings › Gemini isn't a page of the original 7.2.44: its keys become Dev Environments values.
```

## ligne 726 — `for component in &p.components {`

```text
_orphanedChildSlotErrors (0x13f546c): a ChildSlot whose parameter is gone (crate::widget::child_slot).
```

## ligne 732 — `for page in &p.pages {`

```text
On a page there is no Child Widget parameter (FlutterFlow can't place a slot there: shots/chasse-bugs/ff/C7);
one an import or the agent put there is its orphaned slot.
```

## ligne 743 — `for d in &p.data_types {`

```text
FlutterFlow's « Data Type Setup » error (7.2.41, pp+0xf1210; seen: shots/chasse-bugs/ff/C8-11).
```

## ligne 754 — `for (value, env) in crate::setting::project_setup::environment::page::missing_values(p) {`

```text
FlutterFlow's « Environment Values Config » error (7.2.44): a value left empty in an environment.
```

## ligne 778 — `if let Action::Do(c) = a {`

```text
ScrollToIndexActionCodeGen.projectErrorsInternal (0x11cc2bc).
```

## ligne 787 — `let root = p.page(page).map(|pg| &pg.root).or_else(|| p.component(page).map(|c| &c.root));`

```text
FlutterFlow names the widget whose action it is ("Alert Dialog action for Button…", seen in 7.2.41:
shots/chasse-bugs/ff/C4-1, C6-5), the page for a page's own actions; this said the page always.
```

## ligne 851 — `for (severity, message, slot) in crate::widget::component_ref::orphaned_slots(p, n, &pg.name) {`

```text
_orphanedChildSlotErrors (0x13f546c): an instance slot whose parameter is gone (crate::widget::component_ref).
```

## ligne 863 — `for (severity, message) in crate::widget::list_view::issues(p, n) {`

```text
ListViewCodeGen.projectErrorsInternal (0x4df278), in the original's order (crate::widget::list_view).
```

## ligne 867 — `for (severity, message) in crate::widget::data_table::issues(n) {`

```text
paginatedDataTableErrors (0x4e058c), at its place (crate::widget::data_table).
```

## ligne 871 — `for error in crate::action::action_input_errors(n) {`

```text
ActionInputsModule.baseVariableErrorMessage (0x23f1868).
```

## ligne 875 — `for (severity, message) in crate::widget::tab_bar::issues(n) {`

```text
TabBarCodeGen.projectErrorsInternal (0x4e4544), at its place (crate::widget::tab_bar).
```

## ligne 879 — `for error in crate::editor::property::inspector::focus_border_errors(n) {`

```text
_misconfiguredFocusBorderErrors (0x13f5db4).
```

## ligne 883 — `if let Some(warning) = crate::editor::property::inspector::missing_semantic_label_warning(p, n) {`

```text
"Add Warnings for Semantic Widgets" (0x13fa3c8, a warning).
```

## ligne 1062 — `let project_id = format!("{}-{:06x}", self.editor.project.name.to_lowercase().replace(' ', "-"),`

```text
FlutterFlow's project menu (captures 22/11, barre-haut/01-menu-projet): its entries first, then FullApp's
own (rename, history, download…) under a separator. Where FlutterFlow writes its name, FullApp writes
« FullApp » (doc/parite_methode.md).
```

## ligne 1129 — `if ui.button(format!("{}    ⌘⇧D", if self.dashboard.light { "☾  Dark Mode" } else { "☀  Light Mode" })).clicke…`

```text
round13/home/project-menu.png: "Light Mode  ⌘⇧D" ("Dark Mode" while light).
```

## ligne 1142 — `let undo = ui.add_enabled(can_undo, egui::Button::new(chrome_icon("undo_outlined", 17.0)).frame(false))`

```text
FlutterFlow's undo button: hovering says what Undo would do; right-click opens Edit History
(captures 22/11, barre-haut/02-menu-edit-history).
```

## ligne 1197 — `ui.add_space(8.0);`

```text
"Open it from the brain button beside the command palette"
(changelog.d/20260711-061410-ai-agent-panel.md; tooltips 0x4183890 / 0x3e6a240).
```

## ligne 1239 — `let menu_fill = Color32::from_rgb(0x15, 0x18, 0x1b);`

```text
The original's run panel: a 430-wide menu whose right edge sits under the split button's
chevron, square corners and a 1 px #23262c edge (capture 03-menu-run).
```

## ligne 1267 — `crate::run::localrun::auto_probe_devices(&mut self.local, ui.ctx());`

```text
RunModeMenuState.build (0x1d0d3a8) as FlutterFlow 7.2.44 draws it: Test/Run, the new-test-mode
switch, Local run with its devices and simulators, web publishing, and the run versions.
```

## ligne 1296 — `ui.horizontal(|ui| {`

```text
Use new test mode: the original's 30 × 17 pill at the right, its label at the left.
```

## ligne 1590 — `let local_controls = self.local.panel || running > 0;`

```text
Local Run's top bar controls (_localRunTopBarControls 0x414e490) only
while it is open or running; the tour videos show none otherwise.
```

## ligne 1598 — `let blocking = self.editor.issues().iter().any(|issue| issue.0 == 2);`

```text
_PreviewProjectButtonState::build 0x14a0784: Lucide eye at size 19;
without a valid project (blocking errors, 0x18e4808) it is disabled.
```

## ligne 1607 — `let share = ui.add(egui::Button::new(RichText::new("\u{e999}").font(FontId::new(18.0, egui::FontFamily::Name("…`

```text
Share Project (closure 0x1cb964c, NewFFIcons 0xe999) opens the sharing dialog
(ShareProjectDialogState._buildV2 0x1d5362c).
```

## ligne 1619 — `let dev = ui.add(egui::Button::new(lucide(LUCIDE_CODE, 18.0).color(TEXT)).frame(false)).on_hover_text("Develop…`

```text
DeveloperMenuButton (0x2702f84) opens _buildDeveloperOptionsMenu
(0x22f4208): "Developer Menu". Refactor Project commits, then opens the
refactor view (crate::editor::refactor).
```

## ligne 1623 — `egui::Popup::menu(&dev).show(|ui| {`

```text
round14/developer-menu.png: View Code, Connect GitHub Repo, Download Code, Open in
VS Code, Refactor Project (BETA), Download Project YAMLs, Download APK, then the
FlutterFlow CLI command (account-bound items are shown disabled here).
```

## ligne 1687 — `fn create_commit_dialog(&mut self, ctx: &egui::Context) {`

```text
Refactor Project starts with "Create Commit" on the branch (round14/refactor.png): a commit
message and Commit, which keeps a version of the project with that message; then the refactor
session starts ("Starting refactor session...", crate::editor::refactor).
```

## ligne 1756 — `ui.horizontal_centered(|ui| {`

```text
Items, icons and zero-count states follow the original's status bar in
builder_v2_tour_status_bar_dark.mp4 / ff_studio_showcase_agent_dark.mp4
(evidence/original-capture20261112). Tooltips are App strings.
```

## ligne 1779 — `use crate::render::status_rules::{AnalysisIcon, AnalysisStatus, SyncStatus};`

```text
SyncIndicator::build 0x272e6c4: label, tooltip and icon by SyncStatus.
```

## ligne 1789 — `let check = self.code_check.state();`

```text
_analyzerLabel 0x270b320 / toStatusWidget 0x1cd3d20: the state of the custom code's check by Dart's
analyzer (crate::editor::code::check), or the code export running.
```

## ligne 1902 — `egui::Event::Screenshot { image, user_data, .. } if user_data.data.as_ref().is_none_or(|d| !d.is::<fullapp_ui:…`

```text
Not a capture of fullapp_ui::backdrop (the window behind a modal).
```

## ligne 2280 — `let code_open = self.editor.file_editor.path.as_ref().is_some_and(|path| self.editor.project.custom_code.iter(…`

```text
A custom function, action or widget narrows the explorer (orig/08-custom-items/03: its
edge at 373 instead of 421).
```

## ligne 2290 — `let theme = self.editor.left == LeftTab::Theme && !code_open;`

```text
Theme's card is the palette's width (52-374 in the original's 1500 x 1346 captures).
```
