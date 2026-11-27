# module/build/src/setting/general/nav_bar_settings.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::{Editing, FlowApp, LeftTab};`

```text
GENERAL › Nav Bar & App Bar as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
01-general/03-nav-bar-app-bar): the Nav Bar section (Show Nav Bar, its responsive visibility; with two pages or
more the Layout card — Nav Bar Style and its preview — and the Styling card of that style; the Pages card with
each page's label and icons) and the App Bar section (Add App Bar on new pages, its responsive visibility, and
the Styling card: TYPE, STYLE, ICON, TEXT).

Settings (`project.settings`): navbar.visibility, navbar.style, navbar.background / selected / unselected /
indicator / border, navbar.labels_selected / labels_unselected, navbar.border_width, navbar.radius,
navbar.button_radius, navbar.gap, navbar.animation_ms, navbar.alignment, navbar.unselected_border, navbar.haptic,
navbar.safe_area, navbar.width (+ navbar.width_unit), navbar.elevation, navbar.button_margin /
navbar.button_padding (« l,t,r,b »), navbar.component, navbar.order; each page's `nav_item` and `nav_style`;
appbar.show, appbar.visibility, appbar.type, appbar.height (+ appbar.height_unit), appbar.elevation,
appbar.background, appbar.back_icon, appbar.icon_size, appbar.icon_color, appbar.font_family, appbar.title_size,
appbar.title_color, appbar.text_style. Their effect on the exported code: codegen::main_file (the nav bar) and
codegen::page (each page's app bar, settings_visual::apply_app_bar_default for new pages).
```

## ligne 126 — `pub fn dart_icons(dart: &str) -> Vec<(String, u32)> {`

```text
The icons a Dart file generated with an icon font declares: `static const IconData name = IconData(0xe800, …)`.
```

## ligne 233 — `fn visibility_row(ui: &mut Ui, id: &str, x: f32, cy: f32, value: &mut crate::export::responsive::Visibility) -…`

```text
« Responsive Visibility » and its four device buttons from `x` (pitch 40, 30 × 32, the active ones filled).
```
