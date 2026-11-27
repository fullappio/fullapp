# module/build/src/widget/support.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 37 — `tab_bar: when(super::tab_bar::uses_button_tab_bar(root), import(super::tab_bar::BUTTON_TAB_BAR_IMPORT)),`

```text
TabBarCodeGen.requiredImportsInternal (0x40a5cc), for the button styles (crate::widget::tab_bar).
```

## ligne 40 — `declared: [super::text::AUTO_SIZE_IMPORT, super::text::GRADIENT_IMPORT, super::divider::STYLED_IMPORT, super::…`

```text
TextCodeGen.requiredImportsInternal (0x40a73c) and DividerCodeGen.requiredImportsInternal (0x406c60): declared by
the code of a Text (crate::widget::text) or of a divider whose line isn't solid (crate::widget::divider).
```

## ligne 46 — `shader: when(super::shader::uses_shaders(root), format!("import '{}';\n", super::shader::IMPORT)),`

```text
ShaderWrapperCodeGen.requiredImportsInternal (0x40a0dc): crate::widget::shader.
```

## ligne 48 — `data_table: when(uses_kind(root, Kind::PaginatedDataTable), import("/«support_dir»/«data_table_file»")),`

```text
PaginatedDataTableCodeGen.requiredImportsInternal (0x409aa8).
```
