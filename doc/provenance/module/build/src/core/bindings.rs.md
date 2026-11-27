# module/build/src/core/bindings.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 11 — `pub const CHIP_ORANGE: egui::Color32 = egui::Color32::from_rgb(223, 137, 89);`

```text
The orange of a value set from a variable in FlutterFlow's panel (its chip's text, 04-…-rightpanel.png).
```

## ligne 138 — `const VARIABLE_DIALOG_TITLE: &str = "Set Variable";`

```text
Original 7.2.41: fixed width at 0x20e3c04 / PP+0x164988,
vertical resize at 0x20e85d0. Earlier notes incorrectly called these width limits.
The dialog's title on the original (orig/03-custom-code, orig/06-animations/18).
```

## ligne 145 — `const VARIABLE_DIALOG_INITIAL_HEIGHT: f32 = 480.0;`

```text
Size at PP+0x164988.
Modern chrome, 0x20e8000.
```

## ligne 152 — `fn height(self, pointer_y: f32, maximum: f32) -> f32 {`

```text
Bottom bar branch of original 0x20e85d0: direction +1, absolute pointer Y.
```

## ligne 252 — `"Is Horizontal" => ("flex_horizontal", Boolean),`

```text
Flex direction can follow a condition (FFFlexClass 0xd39f5c, flex.isHorizontalValue).
```

## ligne 268 — `"Number of Columns" if kind == Kind::PaginatedDataTable => ("num_columns", Integer),`

```text
FFPaginatedDataTableClass 0xd6eb40: "Number of Columns" (numColumnsValue) can be set from a variable.
```

## ligne 293 — `pub fn condition_box(ui: &mut egui::Ui, id: u64, key: &str, bindings: &mut Bindings, choices: &[Choice]) {`

```text
The condition of "… Disable Options" (round13/switch/condition.png): a full-width box showing
the bound variable, or "Unset" in red while it has none; a click opens "Set from Variable"
(Type: Boolean) and the binding is kept under `key`.
```

## ligne 381 — `let gap = (response.rect.left() - ui.clip_rect().left() + 6.0).max(4.0);`

```text
Beside the panel, to its left (orig/06-animations/18).
```

## ligne 383 — `let anchor = response.rect.translate(egui::vec2(0.0, if key == "uploaded_file" { -49.0 } else { -67.0 }));`

```text
Its top 67 above the button (orig/06-animations/18: title at 459 for a button at 507); 49 above an Uploaded File's
box (25-image/14: the menu's top at 507 for the box at 556).
```

## ligne 413 — `ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "\u{e986}",`

```text
BuilderV2SetFromVariableIcon (0x2540858): NewFFIcons 0xe986 (_glyph 0x2540948).
```
