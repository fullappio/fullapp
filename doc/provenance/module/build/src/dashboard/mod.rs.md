# module/build/src/dashboard/mod.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::*;`

```text
Project home, laid out like the original's dashboard (DashboardV2Shell, measured on its live
capture evidence/original-screens20261113/01-home.png at 1440 × 868): a 256-point sidebar
(ProjectsSidebarState.build 0x215b4f8), the creation hero (CreationHeroState 0x2149fac, composer
0x214a4b8) and the projects grid or list (ProjectsPageState 0x21567dc, card 0x2152494).
Teams, plans and the template marketplace are online in the original; here the workspace is
the person's own ("Personal") and lives on this computer.
```

## ligne 132 — `pub fn recent_paths(&self) -> Vec<String> {`

```text
The sidebar's RECENT list: three projects, the latest first (three of ten in the capture).
```

## ligne 146 — `pub const COMPOSER_MAX_WIDTH: f32 = 680.0;`

```text
The hero's composer is at most 680 wide (CreationHeroState.build 0x2149fac, double 680).
```

## ligne 161 — `Self { background: Color32::from_rgb(0x11, 0x12, 0x15), surface: Color32::from_rgb(0x16, 0x19, 0x1d), selected…`

```text
Sampled from the original's capture.
Sampled on 01-home.png and converted from the display profile to sRGB.
```

## ligne 509 — `fn billing_page(dashboard: &mut Dashboard, editor: &mut Editor, ui: &mut Ui, p: Palette) {`

```text
The top-right buttons (ShellTopBar.build 0x287c2f4): Help & support, Toggle appearance and
Notifications, 36 apart.
```

## ligne 1024 — `fn hero(home_ai: &mut HomeAi, dashboard: &mut Dashboard, dialogs: &mut Dialogs, ui: &mut Ui, area: Rect, top: …`

```text
The creation hero: "What should we build?" (_buildHeading 0x214b390), the composer and the two
doors (QuietDoor 0x2897808). Returns its bottom.
```

## ligne 1036 — `let chip = Rect::from_min_size(pos2(composer.left() + 15.0, composer.top() + 78.0), vec2(167.0, 27.0));`

```text
App idea examples (_buildExamplesMenu 0x214ac20: "Try one of these").
```

## ligne 1049 — `let send = Rect::from_center_size(pos2(composer.right() - 32.0, composer.top() + 92.0), vec2(34.0, 34.0));`

```text
RoundSubmitButton (0x28975b4): "Start building from prompt".
```

## ligne 1080 — `const PROJECTS_MAX_WIDTH: f32 = 1056.0;`

```text
Width of the projects list on a wide page (round13/home/dashboard.png).
```

## ligne 1082 — `const SEARCH_HINT: &str = "Search in Personal...";`

```text
"Search in <team>..." (round13/home/dashboard.png); the team here is "Personal".
```

## ligne 1094 — `let width = (area.width() - 128.0).min(PROJECTS_MAX_WIDTH);`

```text
round13/home/dashboard.png: the projects are 1056 wide, centred (cards 341, gap 16), when
the page is wide enough (the maximum is measured, the rule estimated).
```

## ligne 1153 — `fn project_icon(ui: &Ui, r: Rect) {`

```text
The project's icon: the original falls back to a tile of its own mark (ProjectIcon 0x2898e6c), here FullApp's.
```

## ligne 1159 — `fn sharing_label(ui: &Ui, right_center: egui::Pos2, p: Palette) -> f32 {`

```text
The owner and where the project lives ("Personal", ProjectSharingLabel 0x289995c).
```
