//! PaginatedDataTable, its DataTableHeader children and DataTable in the widget registry (PLAN_MIGRATION.md, phase 4,
//! family 4).
//!
//! A PaginatedDataTable is a FlutterFlowDataTable (data_table_2's PaginatedDataTable2, the support file
//! lib/core/widgets/full_data_table.dart that codegen::all_files adds with the data_table_2 package):
//! PaginatedDataTableCodeGen.internalGenerateCode (0x464bc0). Its children are its columns: one DataTableHeader
//! (holding the header's widget, "Edit Header 1" in Label Large when new) per column, then one cell widget per column
//! ("Edit Column 1" in Body Medium), repeated on every row (default_table_header / default_table_cell; their
//! number is "Number of Columns"). The rows come from a list (Generate Dynamic Children, `data:`), else from the
//! row count. "Number of Columns" may come from a variable (binding "num_columns"): the first header and cell are then
//! repeated with List.generate, each reading the Dynamic Column Index. The table's Widget State values (selected rows,
//! sort column, order, rows per page: crate::variable_sources) and the Data Table action (crate::actions) read its
//! controller `_dataTableControllers['<id>']`.
//!
//! The panel's sections (FFPaginatedDataTableClass.internalPropertyEditors 0xd6eb40) follow Value Key; the table has
//! no section of the common title. A header is a child kind: its panel replaces the whole panel (`header_panel`).
//!
//! A DataTable (not in the palette: the agent, old projects) is a Flutter DataTable of sample rows: its column labels
//! and a row count.

use super::panel::{Editor, PanelCtx, Row, Section};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::app::MUTED;
use crate::codegen::{color, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, DataTableSettings, Kind, Node, WidgetProps, SizeMode, VarType};
use crate::right::{color_field, row, toggle};
use super::strip::{Strip, HALF};
use egui::{RichText, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::PaginatedDataTable,
    label: "PaginatedDataTable",
    new: new_paginated_data_table_props,
    children: new_paginated_data_table_children,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &["data_table_2"],
    stored: &["options"],
    description: "A paginated table («data_table», data_table_2). Its children are its columns: one DataTableHeader per column (holding the header's widget), then one cell widget per column, repeated on every row; keep as many cells as headers. Its rows come from a list (Generate Dynamic Children; required), each row's item and index named after the dynamic variable. Number of Columns is the number of headers; from a variable with the binding num_columns, the first header and cell are repeated, each reading the Dynamic Column Index (Widget State). Widget State values: Selected Rows, Sort Column Index, Sorted Ascending, Rows Per Page; the Data Table action pages, sorts and sets the rows per page.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &[],
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9ab}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_paginated_data_table_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // FFPaginatedDataTableClass.defaultProto (0xee8874): the settings' defaults; the
    // headers and cells come from default_children.
    p.width_mode = SizeMode::Fill;
    // Exported in Expanded when added to a page (round19/code, round20/code/DataTable.dart).
    p.flex = 1;
}

fn new_paginated_data_table_children() -> Vec<crate::model::Node> {
    #[allow(unused_imports)]
    use crate::model::*;
    // createDefaultChildren (0xee8d70): three headers, then three cells.
    (0..3).map(super::data_table::default_table_header).chain((0..3).map(super::data_table::default_table_cell)).collect()
}

pub static HEADER: WidgetSpec = WidgetSpec {
    kind: Kind::DataTableHeader,
    label: "DataTableHeader",
    new: |_| {},
    children: Vec::new,
    dropped: |_| {},
    code: |_, _, _| super::Code::Line("const SizedBox(),".into()),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "One column header of a PaginatedDataTable (only as its child): its one child is the header's widget (DataColumn2's label); a fixed width and a sort button.",
    props: &HEADER_PROPS,
    rules: super::no_rules,
    panel: &[],
    sections: &HEADER_SECTIONS,
    build: Some(build_header),
    icon: super::WidgetIcon::new("material", '\u{e047}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

pub static DATA_TABLE: WidgetSpec = WidgetSpec {
    kind: Kind::DataTable,
    label: "DataTable",
    new: new_data_table_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(data_table_code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A Flutter DataTable of sample rows: one column per label, the first cell of a row reading \"Row <n>\", the others \"Value <column>\". For real data, use a PaginatedDataTable.",
    props: &DATA_TABLE_PROPS,
    rules: super::no_rules,
    panel: &DATA_TABLE_PANEL,
    sections: &[],
    build: Some(build_table),
    icon: super::WidgetIcon::new("material", '\u{e047}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_data_table_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    p.width_mode = SizeMode::Fill;
    *p.options_mut() = vec!["Name".into(), "Role".into(), "Status".into()];
    *p.columns_mut() = 3;
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.radius_mut() = 8.0;
}

/// A size of the table (`data_table.<key>` with its unit in spec "<key>_unit") as the agent reads it: null while
/// unset, a number in px, "<n>%" of the screen, "infinity"; the panel's PX | % switch is kept with no size ("%") and
/// with ∞ ("infinity%").
fn size_value(p: &WidgetProps, value: Option<f32>, key: &str) -> Value {
    let percent = if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") { "%" } else { "" };
    match value {
        None if percent.is_empty() => Value::Null,
        None => json!("%"),
        Some(v) if v.is_infinite() => json!(format!("infinity{percent}")),
        Some(v) if percent.is_empty() => json!(v),
        Some(v) => json!(format!("{v}%")),
    }
}

/// A size of the table from the agent's value (`size_value`'s forms).
fn set_size_value(p: &mut WidgetProps, key: &str, name: &str, v: Value) -> Result<Option<f32>, String> {
    let wrong = || format!("\"{name}\" can't be {v}: write a number, \"<n>%\", \"infinity\" or null");
    let (value, percent) = match &v {
        Value::Null => (None, false),
        Value::Number(_) => (Some(from::<f32>(name, v.clone())?), false),
        Value::String(s) => {
            let (rest, percent) = match s.trim().strip_suffix('%') { Some(rest) => (rest.trim(), true), None => (s.trim(), false) };
            let value = match rest {
                "" if percent => None,
                "infinity" => Some(f32::INFINITY),
                n => Some(n.parse::<f32>().ok().filter(|v| v.is_finite()).ok_or_else(wrong)?),
            };
            (value, percent)
        }
        _ => return Err(wrong()),
    };
    if percent { p.spec.insert(format!("{key}_unit"), "%".into()); } else { p.spec.remove(&format!("{key}_unit")); }
    Ok(value)
}

/// A colour of the table settings.
macro_rules! table_color {
    ($name:literal, $label:literal, $field:ident, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: None, fields: &[concat!("data_table.", stringify!($field))],
            get: |p| color_value(&p.data_table().$field), set: |p, v| { p.data_table_mut().$field = color_from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

/// A switch, a number or a whole number of the table settings.
macro_rules! table_value {
    ($name:literal, $label:literal, $ty:expr, $optional:literal, $field:ident, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: $ty, optional: $optional, help: $help, binding: None, fields: &[concat!("data_table.", stringify!($field))],
            get: |p| json!(p.data_table().$field), set: |p, v| { p.data_table_mut().$field = from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

/// A size of the table with its unit (`size_value`).
macro_rules! table_size {
    ($name:literal, $label:literal, $field:ident, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: PropType::Text, optional: true, help: $help, binding: None,
            fields: &[concat!("data_table.", stringify!($field)), concat!("spec.", stringify!($field), "_unit")],
            get: |p| size_value(p, p.data_table().$field, stringify!($field)),
            set: |p, v| { p.data_table_mut().$field = set_size_value(p, stringify!($field), $name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

static PROPS: [PropSpec; 32] = [
    table_value!("numRows", "Number of Rows (Optional)", PropType::Integer, true, num_rows, "the total number of rows the paginator counts («data_table»'s numRows; null: the list's length)"),
    table_value!("builderRows", "UI Builder Number of Rows (Optional)", PropType::Integer, false, builder_rows, "the rows the editor draws (4 by default); the exported row count of a table whose rows aren't generated, without numRows"),
    table_value!("builderColumns", "UI Builder Number of Columns (Optional)", PropType::Integer, true, builder_columns, "the columns the editor draws while Number of Columns comes from a variable (null: the variable's value); not exported"),
    table_value!("paginated", "Paginated", PropType::Bool, false, paginated, "whether the table is paginated"),
    // Not `selectable`: the stored field `selectable` is a Text's.
    table_value!("selectableRows", "Selectable", PropType::Bool, false, selectable, "whether rows are selectable with a checkbox («data_table»'s selectable)"),
    table_value!("rebuildOnSelect", "Rebuild Page on Select", PropType::Bool, false, rebuild_on_select, "rebuild the page when a row is selected (the panel shows it while selectableRows is on)"),
    table_value!("hidePaginator", "Hide Paginator", PropType::Bool, false, hide_paginator, "hide the pagination widget at the bottom"),
    table_value!("showFirstLastButtons", "Show First And Last Buttons", PropType::Bool, false, show_first_last, "also show the first and last page buttons"),
    // Not `width` / `height`: the stored fields are the widget's own size.
    table_size!("tableWidth", "Table Width", table_width, "«data_table»'s width: null (unset), a number (px), \"<n>%\" of the screen width or \"infinity\""),
    table_size!("tableHeight", "Table Height", table_height, "«data_table»'s height: null (unset), a number (px), \"<n>%\" of the screen height or \"infinity\""),
    table_size!("minWidth", "Min Width", min_width, "the minimum width (horizontally scrollable beyond it): null (unset), a number (px), \"<n>%\" of the screen width or \"infinity\""),
    table_value!("headingRowHeight", "Header Row Height", PropType::Number, false, heading_row_height, "the header row's height"),
    table_value!("dataRowHeight", "Data Row Height", PropType::Number, false, data_row_height, "each data row's height"),
    table_value!("columnSpacing", "Column Spacing", PropType::Number, false, column_spacing, "the space between two columns"),
    table_color!("headingRowColor", "Header Row Color", heading_row_color, "the header row's colour"),
    table_color!("rowColor", "Row Color", row_color, "the rows' colour (null: written as transparent)"),
    table_color!("alternateRowColor", "Alternate Row Color", alternate_row_color, "every other row's colour; null: rowColor"),
    table_color!("sortIconColor", "Sort Icon Color", sort_icon_color, "the sort icon's colour, written while a header is sortable"),
    table_value!("borderRadius", "Border Radius", PropType::Number, false, border_radius, "every corner of the table (BorderRadius.circular)"),
    table_value!("addHorizontalDivider", "Add Horizontal Dividers", PropType::Bool, false, add_horizontal_dividers, "dividers between the rows"),
    table_color!("horizontalDividerColor", "Color", horizontal_divider_color, "the horizontal dividers' colour"),
    table_value!("horizontalDividerThickness", "Thickness", PropType::Number, false, horizontal_divider_thickness, "the horizontal dividers' thickness"),
    table_value!("addTopAndBottomDivider", "Add Bottom Horizontal Divider", PropType::Bool, false, add_bottom_divider, "also a divider below the last row"),
    table_value!("hideDefaultHorizontalDivider", "Hide Default Dividers", PropType::Bool, false, hide_default_dividers, "hide the data table's default dividers"),
    table_value!("addVerticalDivider", "Add Vertical Dividers", PropType::Bool, false, add_vertical_dividers, "dividers between the columns"),
    table_color!("verticalDividerColor", "Color", vertical_divider_color, "the vertical dividers' colour, written while addVerticalDivider is on"),
    table_value!("verticalDividerThickness", "Thickness", PropType::Number, false, vertical_divider_thickness, "the vertical dividers' thickness, written while addVerticalDivider is on"),
    table_color!("checkboxSelectedFillColor", "Selected Fill Color", checkbox_selected_fill, "a selected row's checkbox fill, written while selectableRows is on"),
    table_color!("checkboxUnselectedFillColor", "Unselected Fill Color", checkbox_unselected_fill, "an unselected row's checkbox fill, written while selectableRows is on"),
    table_color!("checkboxUnselectedBorderColor", "Unselected Border Color", checkbox_unselected_border, "an unselected row's checkbox border, written while selectableRows is on"),
    table_color!("checkboxSelectedBorderColor", "Selected Border Color", checkbox_selected_border, "a selected row's checkbox border, written while selectableRows is on"),
    table_color!("checkboxCheckColor", "Check Color", checkbox_check, "the check mark's colour, written while selectableRows is on"),
];


/// The header's width mode as the agent writes it (stored `width_mode`).
const WIDTH_MODES: [(SizeMode, &str); 3] = [(SizeMode::Auto, "auto"), (SizeMode::Fixed, "fixed"), (SizeMode::Fill, "fill")];

static HEADER_PROPS: [PropSpec; 3] = [
    PropSpec { name: "widthMode", label: "Width", ty: PropType::Choice(&["auto", "fixed", "fill"]), optional: false,
        help: "fixed: the column is fixedWidth wide (the panel's Width checkbox); auto (and fill): sized by the table", binding: None, fields: &["width_mode"],
        get: |p| json!(WIDTH_MODES.iter().find(|(m, _)| *m == p.width_mode).map_or("auto", |(_, n)| *n)),
        set: |p, v| {
            let name: String = from("widthMode", v)?;
            p.width_mode = WIDTH_MODES.iter().find(|(_, n)| *n == name).map(|(m, _)| *m).ok_or("\"widthMode\" is one of auto, fixed, fill")?;
            Ok(())
        }, ff: None, dart: None },
    // Not `width`: written as DataColumn2's fixedWidth only while widthMode is fixed.
    PropSpec { name: "fixedWidth", label: "Width", ty: PropType::Number, optional: false,
        help: "the column's width (DataColumn2's fixedWidth), written while widthMode is fixed; the panel sets 100 when Width is ticked on a header without one", binding: None,
        fields: &["width"], get: |p| json!(p.width), set: |p, v| { p.width = from("fixedWidth", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "sortable", label: "Sortable", ty: PropType::Bool, optional: false,
        help: "a sort button on the column (onSort: onSortChanged); the sorting itself is left to the app", binding: None, fields: &["sortable"],
        get: |p| json!(p.sortable()), set: |p, v| { *p.sortable_mut() = from("sortable", v)?; Ok(()) }, ff: None, dart: None },
];

// Not `columns` / `rows`: the stored `columns` is the row count here.
static DATA_TABLE_PROPS: [PropSpec; 2] = [
    PropSpec { name: "columnLabels", label: "Columns", ty: PropType::Object, optional: false, help: "the columns' labels, a list of texts", binding: None, fields: &["options"],
        get: |p| json!(p.options()), set: |p, v| { *p.options_mut() = from("columnLabels", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "rowCount", label: "Rows", ty: PropType::Integer, optional: false,
        help: "the number of sample rows (at least 1 written); from a variable with the binding \"columns\"", binding: Some("columns"), fields: &["columns"],
        get: |p| json!(p.columns()), set: |p, v| { *p.columns_mut() = from("rowCount", v)?; Ok(()) }, ff: None, dart: None },
];

/// The sections after Value Key (right/strips/datatable): Paginated Data Table Properties, Layout Properties, Style
/// Properties, and Selectable Checkbox Properties while rows are selectable.
static SECTIONS: [Section; 4] = [
    Section::Titled("Paginated Data Table Properties", "columns rows paginated selectable paginator", &[Row::Editor(Editor::Custom(table_properties))]),
    Section::Titled("Layout Properties", "width height row spacing", &[Row::Editor(Editor::Custom(layout))]),
    Section::Titled("Style Properties", "color row divider radius sort", &[Row::Editor(Editor::Custom(style))]),
    Section::When(|p| p.data_table().selectable, &[Section::Titled("Selectable Checkbox Properties", "checkbox fill border check", &[Row::Editor(Editor::Custom(checkbox_colors))])]),
];

/// The variable keys of the table's settings (their ⚙), as the export reads them.
pub const KEYS: [&str; 21] = ["num_columns", "num_rows", "hide_paginator", "show_first_last", "table_width", "table_height", "min_width", "heading_row_height",
    "data_row_height", "column_spacing", "heading_row_color", "row_color", "alternate_row_color", "sort_icon_color", "add_horizontal_dividers",
    "horizontal_divider_color", "horizontal_divider_thickness", "add_bottom_divider", "hide_default_dividers", "add_vertical_dividers", "radius"];

/// Number of Columns ⚙ (the headers' count; a change is applied to the children once the panel is drawn:
/// `PanelCtx::columns`), Number of Rows (Optional) ⚙ (« Unset »), UI Builder Number of Rows (Optional), UI Builder
/// Number of Columns while the columns come from a variable (0xd6f048), then Paginated, Selectable (Rebuild Page on
/// Select while on), Hide Paginator ⚙ and Show First And Last Buttons ⚙ while paginated (21-datatable/02…10: the inks
/// 63, 63, 70 and 40 apart).
fn table_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let headers = ctx.children.iter().filter(|c| c.kind == Kind::DataTableHeader).count();
    let mut columns = headers as u32;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 7.0);
    s.label(ui, s.x, "Number of Columns", Some(("num_columns", VarType::Integer)), "If the number of Columns is set from a variable, this Data Table will generate its columns dynamically. Simply edit the first column in this Data Table to set how each column will look.\n\nTip: Use the \"Dynamic Column Index\" variable to show the right information for the given column.");
    s.integer(ui, s.x, HALF, Some("num_columns"), "columns", &mut columns);
    let dynamic = s.bindings.contains_key("num_columns");
    let t = ctx.props.data_table_mut();
    s.ink += 63.0;
    s.label(ui, s.x, "Number of Rows (Optional)", Some(("num_rows", VarType::Integer)), "Specify the total number of rows in order to indicate that more should be loaded. Otherwise, the total number of rows will be assumed to be the generated list length.");
    let mut total = t.num_rows.map(|v| v as f32);
    if s.optional(ui, s.x, HALF, Some("num_rows"), "rows", "Unset", &mut total) { t.num_rows = total.map(|v| v.round() as u32).filter(|v| *v > 0); }
    s.ink += 63.0;
    s.label(ui, s.x, "UI Builder Number of Rows (Optional)", None, "In order to visualize, you can edit the number of rows to display in the builder (defaults to 4). This does not affect the actual application.");
    // Empty while it's the default 4, as the original's capture.
    let mut shown = (t.builder_rows != 4).then_some(t.builder_rows as f32);
    if s.optional(ui, s.x, HALF, None, "builder-rows", "", &mut shown) { t.builder_rows = shown.map(|v| (v.round() as u32).clamp(1, 50)).unwrap_or(4); }
    // 0xd6f048: only when the columns come from a variable.
    if dynamic {
        s.ink += 63.0;
        s.label(ui, s.x, "UI Builder Number of Columns (Optional)", None, "");
        let mut builder_columns = t.builder_columns.map(|v| v as f32);
        if s.optional(ui, s.x, HALF, None, "builder-columns", "", &mut builder_columns) { t.builder_columns = builder_columns.map(|v| (v.round() as u32).min(50)); }
    }
    s.ink += 70.0;
    s.switch(ui, "Paginated", None, "Whether this table is paginated. Despite the name, this table works for non-paginated use cases as well.", &mut t.paginated);
    s.ink += 40.0;
    s.switch(ui, "Selectable", None, "Whether rows are selectable via a checkbox.", &mut t.selectable);
    if t.selectable {
        s.ink += 40.0;
        s.switch(ui, "Rebuild Page on Select", None, "Whether to rebuild the page when a row is selected.", &mut t.rebuild_on_select);
    }
    if t.paginated {
        s.ink += 40.0;
        s.switch(ui, "Hide Paginator", Some(("hide_paginator", VarType::Boolean)), "Whether to hide the pagination widget at the bottom.", &mut t.hide_paginator);
        s.ink += 40.0;
        s.switch(ui, "Show First And Last Buttons", Some(("show_first_last", VarType::Boolean)), "Whether to also show first and last page buttons alongside the previous and next buttons.", &mut t.show_first_last);
    }
    s.finish(ui, 31.0);
    if columns as usize != headers && columns > 0 {
        ctx.columns = Some(columns.min(50) as usize);
    }
}

/// A size of the table (`key` its field and its unit's spec entry) on the strip's row at `x`, `w` wide: « Label ⚙ »,
/// PX | % at its end, the value ("inf" when it fills) and its ∞.
#[allow(clippy::too_many_arguments)]
fn table_size(ui: &mut Ui, s: &mut Strip, x: f32, w: f32, label: &str, key: &'static str, value: &mut Option<f32>, spec: &mut std::collections::BTreeMap<String, String>, tip: &str) {
    let l = s.label(ui, x, label, Some((key, VarType::Double)), tip);
    let unit_key = format!("{key}_unit");
    let percent = spec.get(&unit_key).is_some_and(|u| u == "%");
    // The well ends at the field's end, or 8 after the ⚙ when that is further (Table Width ⚙ PX %, 21-datatable/04).
    let end = (x + w).max(l.right() + super::strip::GEAR + 58.0);
    if let Some(pct) = super::strip::units(ui, egui::Id::new(("dt-units", s.node, key)), end, s.ink, percent) {
        if pct { spec.insert(unit_key, "%".into()); } else { spec.remove(&unit_key); }
    }
    let rect = s.field_rect(x, w);
    if !s.bound(ui, rect, key) { super::strip::size_field(ui, rect, egui::Id::new(("dt-size", s.node, key)), label, value); }
}

/// Table Width ⚙ | Table Height ⚙ and Min Width ⚙, each PX | % (spec "<key>_unit", exported as a share of the screen)
/// and ∞; Header Row Height ⚙ | Data Row Height ⚙; Column Spacing ⚙ on half the width (21-datatable/03…04).
fn layout(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 7.0);
    let (left, right) = (s.x, s.right());
    // The table's group edited as a copy next to the spec table, written back when changed.
    let mut table = p.data_table().clone();
    let (t, spec) = (&mut table, &mut p.spec);
    table_size(ui, &mut s, left, HALF, "Table Width", "table_width", &mut t.table_width, spec, "");
    table_size(ui, &mut s, right, HALF, "Table Height", "table_height", &mut t.table_height, spec, "");
    s.ink += 64.0;
    let w = s.w;
    table_size(ui, &mut s, left, w, "Min Width", "min_width", &mut t.min_width, spec, "The minimum width of the data table. If set and the contents exceed this width, the table will become horizontally scrollable.");
    s.ink += 64.0;
    s.label(ui, s.x, "Header Row Height", Some(("heading_row_height", VarType::Double)), "");
    s.label(ui, right, "Data Row Height", Some(("data_row_height", VarType::Double)), "");
    s.double(ui, s.x, HALF, Some("heading_row_height"), "heading-height", &mut t.heading_row_height);
    s.double(ui, right, HALF, Some("data_row_height"), "row-height", &mut t.data_row_height);
    s.ink += 63.0;
    s.label(ui, s.x, "Column Spacing", Some(("column_spacing", VarType::Double)), "");
    s.double(ui, s.x, HALF, Some("column_spacing"), "column-spacing", &mut t.column_spacing);
    s.finish(ui, 60.0);
    if table != *p.data_table() { *p.data_table_mut() = table; }
}

/// Border Radius (21-datatable/05, 02-container/03): its label, the lock pair (each corner | all corners, 80 × 24),
/// copy (once set), token and reset at the row's end; locked, the rail and the value ⚙ in a 96-wide box 23 under the
/// label's ink; unlocked, the four corners ⚙ (top left, top right; bottom left, bottom right) around the corners'
/// glyph. The rows it adds under the locked layout's, and whether the corners are each their own.
fn border_radius(ui: &mut Ui, s: &mut Strip, radius: &mut ([f32; 4], bool)) -> (f32, bool) {
    use egui::{pos2, vec2, Align2, Rect, Sense};
    let id = egui::Id::new(("dt-radius", s.node));
    let mid = s.ink + 5.0;
    s.label(ui, s.x, "Border Radius", None, "");
    let (r, unlocked) = radius;
    let set = r.iter().any(|v| *v != 0.0);
    let end = s.x + s.w;
    if crate::common_props::icon_button(ui, pos2(end - 15.0, mid), '\u{e148}', fullapp_kit::ui::lucide(14.0), id.with("reset"), "Reset Border Radius").clicked() { *r = [0.0; 4]; }
    crate::common_props::icon_button(ui, pos2(end - 45.0, mid), '\u{e0f3}', fullapp_kit::ui::lucide(14.0), id.with("token"), "Set from radius design token");
    if set && crate::common_props::icon_button(ui, pos2(end - 75.0, mid), '\u{e09e}', fullapp_kit::ui::lucide(14.0), id.with("copy"), "Copy").clicked() {
        ui.ctx().copy_text(format!("BorderRadius.only(topLeft: Radius.circular({}), topRight: Radius.circular({}), bottomLeft: Radius.circular({}), bottomRight: Radius.circular({}))", r[0], r[1], r[2], r[3]));
    }
    let track = Rect::from_min_size(pos2(end - if set { 166.0 } else { 144.0 }, mid - 12.0), vec2(80.0, 24.0));
    ui.painter().rect_filled(track, 6, egui::Color32::from_rgb(0x1B, 0x1E, 0x22));
    for (i, (glyph, tip, each)) in [('\u{e10c}', "Each corner", true), ('\u{e10b}', "All corners", false)].into_iter().enumerate() {
        let cell = Rect::from_min_size(track.min + vec2(2.0 + 40.0 * i as f32, 2.0), vec2(36.0, 20.0));
        let response = ui.interact(cell, id.with(("lock", i)), Sense::click());
        let on = *unlocked == each;
        if on { ui.painter().rect_filled(cell, 5, crate::left::CARD_FILL); }
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyph, fullapp_kit::ui::lucide(15.0), if on || response.hovered() { super::strip::TEXT } else { super::strip::MUTED });
        crate::right::panel_tip(ui, &response, tip);
        if response.clicked() && !on { *unlocked = each; if !each { *r = [r[0]; 4]; } }
    }
    if !*unlocked {
        let row = Rect::from_min_size(pos2(s.x, s.ink + 23.0), vec2(s.w, 32.0));
        let mut all = *r;
        crate::common_props::padding_uniform(ui, id.with("all"), row, &mut all);
        if all != *r { *r = all; }
        // The value's ⚙ over the glyph the box draws.
        let gear = Rect::from_center_size(pos2(row.right() - 16.0, row.center().y), vec2(20.0, 21.0));
        crate::bindings::variable_button_at(ui, gear, "Border Radius", s.node, "radius", VarType::Double, s.bindings, s.choices);
        return (0.0, false);
    }
    // Each corner: 105-wide boxes, 40 apart, the corners' glyph between them.
    let glyph = Rect::from_center_size(pos2(s.x + s.w / 2.0, s.ink + 55.0), vec2(50.0, 50.0));
    let stroke = egui::Stroke::new(1.5, egui::Color32::from_rgb(0x90, 0x99, 0xA3));
    for (a, b, c) in [(glyph.left_top() + vec2(0.0, 18.0), glyph.left_top(), glyph.left_top() + vec2(18.0, 0.0)), (glyph.right_top() - vec2(18.0, 0.0), glyph.right_top(), glyph.right_top() + vec2(0.0, 18.0)),
        (glyph.left_bottom() - vec2(0.0, 18.0), glyph.left_bottom(), glyph.left_bottom() + vec2(18.0, 0.0)), (glyph.right_bottom() - vec2(18.0, 0.0), glyph.right_bottom(), glyph.right_bottom() - vec2(0.0, 18.0))] {
        ui.painter().line(vec![a, b, c], stroke);
    }
    for (i, key) in crate::right::RADIUS_KEYS.iter().enumerate() {
        let x = if i % 2 == 0 { s.x } else { s.x + s.w - 105.0 };
        let field = Rect::from_min_size(pos2(x, s.ink + 19.0 + 40.0 * (i / 2) as f32), vec2(105.0, 32.0));
        if !s.bound(ui, field, key) {
            let mut v = Some(r[i]).filter(|v| *v != 0.0);
            if super::strip::optional_field(ui, Rect::from_min_max(field.min, pos2(field.right() - 24.0, field.bottom())), id.with(("corner", i)), "", &mut v) { r[i] = v.unwrap_or(0.0); }
            ui.painter().rect_stroke(field, 8, egui::Stroke::new(1.0, super::strip::EDGE), egui::StrokeKind::Inside);
        }
        let gear = Rect::from_center_size(pos2(field.right() - 16.0, field.center().y), vec2(20.0, 21.0));
        crate::bindings::variable_button_at(ui, gear, "Border Radius", s.node, key, VarType::Double, s.bindings, s.choices);
    }
    (48.0, true)
}

/// The row colours ⚙ (each on its own row, with its ×), Border Radius (all corners or each, its ⚙), then the dividers:
/// their switches ⚙, the colour ⚙ and thickness ⚙ of each kind while it is on (21-datatable/04…14).
fn style(ui: &mut Ui, ctx: &mut PanelCtx) {
    let theme = ctx.theme;
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 7.0);
    let right = s.right();
    // Each corner its own while spec "radii" holds them.
    let corners = p.spec.get("radii").and_then(|v| {
        let v: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        (v.len() == 4).then(|| [v[0], v[1], v[2], v[3]])
    });
    let mut radius = (corners.unwrap_or([p.data_table().border_radius; 4]), corners.is_some());
    let t = p.data_table_mut();
    for (i, (label, key, tip)) in [("Header Row Color", "heading_row_color", ""), ("Row Color", "row_color", ""), ("Alternate Row Color", "alternate_row_color", "If set, the rows will alternate colors."),
        ("Sort Icon Color", "sort_icon_color", "The color of the sort icon for any columns that are sortable.")].into_iter().enumerate() {
        if i > 0 { s.ink += 63.0; }
        s.label(ui, s.x, label, Some((key, VarType::Color)), tip);
        let c = match i { 0 => &mut t.heading_row_color, 1 => &mut t.row_color, 2 => &mut t.alternate_row_color, _ => &mut t.sort_icon_color };
        s.color(ui, s.x, Some(key), key, c, theme, ColorRef::None, true);
    }
    s.ink += 65.0;
    let (extra, unlocked) = border_radius(ui, &mut s, &mut radius);
    let r = radius.0;
    p.data_table_mut().border_radius = r[0];
    if unlocked { p.spec.insert("radii".into(), format!("{},{},{},{}", r[0], r[1], r[2], r[3])); } else { p.spec.remove("radii"); }
    let t = p.data_table_mut();
    s.ink += 72.0 + extra;
    s.switch(ui, "Add Horizontal Dividers", Some(("add_horizontal_dividers", VarType::Boolean)), "", &mut t.add_horizontal_dividers);
    let divider = |ui: &mut Ui, s: &mut Strip, color_key: &'static str, thickness_key: &'static str, c: &mut ColorRef, thickness: &mut f32| {
        s.ink += 33.0;
        s.label(ui, s.x, "Color", Some((color_key, VarType::Color)), "");
        s.label(ui, right, "Thickness", Some((thickness_key, VarType::Double)), "");
        s.color(ui, s.x, Some(color_key), color_key, c, theme, ColorRef::None, true);
        s.double(ui, right, HALF, Some(thickness_key), thickness_key, thickness);
        s.ink += 70.0;
    };
    if t.add_horizontal_dividers { divider(ui, &mut s, "horizontal_divider_color", "horizontal_divider_thickness", &mut t.horizontal_divider_color, &mut t.horizontal_divider_thickness); } else { s.ink += 40.0; }
    s.switch(ui, "Add Bottom Horizontal Divider", Some(("add_bottom_divider", VarType::Boolean)), "Whether to also add the horizontal divider below the last row.", &mut t.add_bottom_divider);
    s.ink += 40.0;
    s.switch(ui, "Hide Default Dividers", Some(("hide_default_dividers", VarType::Boolean)), "Whether to hide the default dividers typically present in the data table.", &mut t.hide_default_dividers);
    s.ink += 40.0;
    s.switch(ui, "Add Vertical Dividers", Some(("add_vertical_dividers", VarType::Boolean)), "", &mut t.add_vertical_dividers);
    if t.add_vertical_dividers {
        divider(ui, &mut s, "vertical_divider_color", "vertical_divider_thickness", &mut t.vertical_divider_color, &mut t.vertical_divider_thickness);
        s.finish(ui, -9.0);
    } else {
        s.finish(ui, 31.0);
    }
}

/// The checkbox colours, each a colour field.
fn checkbox_colors(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme) = (ctx.id, ctx.theme);
    let t = ctx.props.data_table_mut();
    row(ui, "Selected Fill Color", |ui| color_field(ui, ("dt-cbsf", id), &mut t.checkbox_selected_fill, theme, false));
    row(ui, "Unselected Fill Color", |ui| color_field(ui, ("dt-cbuf", id), &mut t.checkbox_unselected_fill, theme, false));
    row(ui, "Unselected Border Color", |ui| color_field(ui, ("dt-cbub", id), &mut t.checkbox_unselected_border, theme, false));
    row(ui, "Selected Border Color", |ui| color_field(ui, ("dt-cbsb", id), &mut t.checkbox_selected_border, theme, false));
    row(ui, "Check Color", |ui| color_field(ui, ("dt-cbc", id), &mut t.checkbox_check, theme, false));
}

/// FFDataTableHeaderClass.internalPropertyEditors (0xd07194): Width (a checkbox, then the width) and Sortable.
static HEADER_SECTIONS: [Section; 1] = [Section::Titled("Data Table Header Properties", "width sortable", &[Row::Editor(Editor::Custom(header_width)), Row::Editor(Editor::Custom(header_sortable))])];

/// Ticked: a fixed width (100 when it had none).
fn header_width(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    let mut fixed = p.width_mode == SizeMode::Fixed;
    row(ui, "Width", |ui| {
        if ui.checkbox(&mut fixed, "").on_hover_text("Use this to set an explicit width for your Data Table Header.").changed() {
            p.width_mode = if fixed { SizeMode::Fixed } else { SizeMode::Auto };
            if fixed && p.width <= 0.0 {
                p.width = 100.0;
            }
        }
        if fixed {
            ui.add(egui::DragValue::new(&mut p.width).range(10.0..=2000.0));
        }
    });
}

fn header_sortable(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    row(ui, "Sortable", |ui| {
        toggle(ui, p.sortable_mut()).on_hover_text("Whether this column is sortable. If so, it will display a sort icon next to it.\nNOTE: You must handle sorting on your own by using the \"On Sort Changed\" action on the data table. This will not be taken care of automatically.");
    });
}

/// The whole properties panel of a header: the registry's sections.
pub fn header_panel(editor: &mut crate::editor::Editor, ui: &mut Ui) {
    let theme = editor.project.theme.clone();
    let q = editor.prop_query.clone();
    let Some(mut n_part) = editor.selected_node_mut() else { return };
    let n = &mut *n_part;
    let mut bindings = n.props.bindings.clone();
    let mut ctx = PanelCtx { kind: Kind::DataTableHeader, id: n.id, props: &mut n.props, theme: &theme, bindings: &mut bindings, choices: &[], assets: &[], custom_icons: &[],
        spacing_tokens: &[], fields: &mut n.inspector.widget_fields, children: &n.children, media_directory: std::path::Path::new(""), imported: None, undone: false,
        testing_key: &mut n.inspector.testing_key, query: &q, components: &[], paginated: false, index_host: None, name: "", columns: None, select_parent: false, vars: &[],
        custom_code: &[], component_definitions: &[], component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None, flows: &[] };
    super::panel::draw(ui, HEADER.panel, &mut ctx);
    super::panel::draw_sections(ui, &q, HEADER.sections, &mut ctx);
}

/// The DataTable's section: its column labels, then Rows ⚙ (a slider).
static DATA_TABLE_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(columns_and_rows))];

fn columns_and_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    ui.label(RichText::new("Columns").color(MUTED).size(12.0));
    crate::right::options_editor(ui, p.options_mut());
    crate::bindings::row(ui, "Rows", ctx.kind, ctx.id, ctx.bindings, ctx.choices, |ui| {
        ui.add(egui::Slider::new(p.columns_mut(), 1..=12));
    });
}

/// The messages of `issues`, which the Issues panel heads « Data Table Config ».
pub const ISSUES: [&str; 3] = ["Data Table must have at least 1 header.", "Data Table rows must be generated dynamically.", "Column headers and data are not properly set in Data Table."];

/// paginatedDataTableErrors (0x4e058c): at least one header, rows generated from a list, as many cells as headers.
/// `project_issues` checks it at its place (after ListView's checks, before the action inputs and the focus border),
/// so it stays there rather than in the kind's rules.
pub fn issues(n: &Node) -> Vec<(u8, String)> {
    let mut v = vec![];
    if n.kind != Kind::PaginatedDataTable {
        return v;
    }
    let (headers, cells) = crate::model::data_table_parts(n);
    if headers.is_empty() {
        v.push((2, ISSUES[0].into()));
    }
    if !n.inspector.dynamic.as_ref().is_some_and(|d| d.value.is_some()) {
        v.push((2, ISSUES[1].into()));
    }
    if headers.len() != cells.len() {
        v.push((2, ISSUES[2].into()));
    }
    v
}

/// `FlutterFlowDataTable<dynamic>(` for a call written at `ind`: its controller, the rows (`data:` the list, else
/// List.generate of Number of Rows or the UI Builder count), `columnsBuilder` (one DataColumn2 per header, or the
/// first header List.generate'd while the columns come from a variable and there is a cell), `dataRowBuilder` (the
/// row colours alternating, the selection, the cells), then the settings: the sizes with their unit, the heights,
/// the colours (null while unset), the dividers, the checkbox colours while selectable.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let t: &DataTableSettings = p.data_table();
    let (headers, cells) = crate::model::data_table_parts(n);
    let rows = t.num_rows.unwrap_or(t.builder_rows).max(1);
    // A setting's variable (its ⚙) or its value: a colour (null while unset), a switch, a number.
    let project = g.project;
    let bound = |key: &str| crate::bindings::dart_value(project, p, key);
    let colour = |key: &str, c: &ColorRef| match bound(key) { Some(v) => v, None if *c == ColorRef::None => "null".to_string(), None => color(c) };
    let flag = |key: &str, v: bool| bound(key).unwrap_or_else(|| v.to_string());
    let number = |key: &str, v: f32| bound(key).map(|v| format!("({v}).toDouble()")).unwrap_or_else(|| format!("{v:.1}"));
    let optional = |c: &ColorRef| if *c == ColorRef::None { "null".to_string() } else { color(c) };
    // Rows generated from a list: `data: <list>` and the item / index names (dynamicVariableName 0x18788c).
    let generated = g.dynamic_items(n);
    let (item, index) = match &generated {
        Some((_, variable)) => (variable.clone(), format!("{variable}Index")),
        None => ("item".to_string(), "index".to_string()),
    };
    let data = match &generated {
        Some((list, _)) => list.clone(),
        None => format!("List.generate({rows}, (index) => index)"),
    };
    // 0x464bc0: with the column count from a variable and a header and a cell, the first of each is repeated with
    // List.generate and `columnIndex`.
    let dynamic_columns = crate::model::data_table_columns_dynamic(n) && !headers.is_empty() && !cells.is_empty();
    let column_count = g.number(p, "num_columns", headers.len()).to_string();
    let columns_builder = g.block(ind + 1, |g, at| {
        if dynamic_columns {
            g.line(at, "columnsBuilder: (onSortChanged) => List.generate(");
            g.line(at + 1, &format!("{column_count},"));
            let c = column(g, headers[0], at + 1, "(columnIndex) => ");
            g.call(&c, at + 1);
            g.line(at, "),");
        } else {
            g.line(at, "columnsBuilder: (onSortChanged) => [");
            for header in &headers {
                let c = column(g, header, at + 1, "");
                g.call(&c, at + 1);
            }
            g.line(at, "],");
        }
    });
    let row_color = colour("row_color", &t.row_color);
    let row_color = if row_color == "null" { color(&t.row_color) } else { row_color };
    let alternate = if t.alternate_row_color == ColorRef::None && bound("alternate_row_color").is_none() { row_color.clone() } else { colour("alternate_row_color", &t.alternate_row_color) };
    let cells_block = g.block(ind + 2, |g, at| {
        if dynamic_columns {
            g.line(at, "cells: List.generate(");
            g.line(at + 1, &format!("{column_count},"));
            g.line(at + 1, "(columnIndex) => DataCell(");
            g.node(cells[0], at + 2);
            g.line(at + 1, "),");
            g.line(at, "),");
        } else {
            // As many cells as columns (DataRow asserts it): a column without its cell (headers set one by one,
            // the cells missing) has an empty one.
            g.line(at, "cells: [");
            for i in 0..headers.len() {
                match cells.get(i) {
                    Some(cell) => g.node(cell, at + 1),
                    None => g.line(at + 1, "const SizedBox(),"),
                }
            }
            g.line(at, "].map((c) => DataCell(c)).toList(),");
        }
    });
    let data_row = Call::new(&format!("({item}, {index}, selected, onSelectChanged) => DataRow"))
        .arg("color", format!("WidgetStateProperty.all({index} % 2 == 0 ? {row_color} : {alternate},)"))
        .arg("selected", "selected")
        .arg("onSelectChanged", if t.rebuild_on_select { "onSelectChanged != null ? (val) { onSelectChanged(val); safeSetState(() {}); } : null" } else { "onSelectChanged" })
        .arg_block(cells_block);
    let size = |key: &str, axis: &str, v: f32| {
        if let Some(b) = bound(key) { return format!("({b}).toDouble()"); }
        // ∞ fills whatever the unit (the PX | % switch stays on % with ∞).
        if v.is_infinite() { "double.infinity".into() } else if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).{axis} * {:.4}", v / 100.0) } else { format!("{v:.1}") }
    };
    let sortable = headers.iter().any(|h| h.props.sortable());
    // Every corner (its ⚙: "radius"), or each one (spec "radii", the Border Radius unlocked).
    let radius = match p.spec.get("radii").map(|v| v.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect::<Vec<_>>()).filter(|v| v.len() == 4) {
        Some(r) if bound("radius").is_none() => format!("BorderRadius.only(topLeft: Radius.circular({:.1}), topRight: Radius.circular({:.1}), bottomLeft: Radius.circular({:.1}), bottomRight: Radius.circular({:.1}))", r[0], r[1], r[2], r[3]),
        _ => format!("BorderRadius.circular({})", number("radius", t.border_radius)),
    };
    Call::new(&g.names.apply("«data_table»<dynamic>"))
        .arg("controller", format!("_dataTableControllers['{}'] ??= {data_table_controller}<dynamic>()", n.id, data_table_controller = g.names.data_table_controller))
        .arg("data", data)
        .arg_if(t.num_rows.is_some() || bound("num_rows").is_some(), "numRows", || g.integer(p, "num_rows", t.num_rows.unwrap_or_default()))
        .arg_block(columns_builder)
        .arg_call("dataRowBuilder", data_row)
        .arg("paginated", t.paginated.to_string())
        .arg("selectable", t.selectable.to_string())
        .arg("hidePaginator", flag("hide_paginator", t.hide_paginator))
        .arg("showFirstLastButtons", flag("show_first_last", t.show_first_last))
        .arg_if(t.table_width.is_some() || bound("table_width").is_some(), "width", || size("table_width", "width", t.table_width.unwrap_or_default()))
        .arg_if(t.table_height.is_some() || bound("table_height").is_some(), "height", || size("table_height", "height", t.table_height.unwrap_or_default()))
        .arg_if(t.min_width.is_some() || bound("min_width").is_some(), "minWidth", || size("min_width", "width", t.min_width.unwrap_or_default()))
        .arg("headingRowHeight", number("heading_row_height", t.heading_row_height))
        .arg("dataRowHeight", number("data_row_height", t.data_row_height))
        .arg("columnSpacing", number("column_spacing", t.column_spacing))
        .arg("headingRowColor", colour("heading_row_color", &t.heading_row_color))
        // round20/code/DataTable.dart: the sort icon, vertical divider and checkbox colours are left out of a new
        // table (no sortable column, no vertical divider, not selectable).
        .arg_if(sortable, "sortIconColor", || colour("sort_icon_color", &t.sort_icon_color))
        .arg("borderRadius", radius)
        .arg("addHorizontalDivider", flag("add_horizontal_dividers", t.add_horizontal_dividers))
        .arg("addTopAndBottomDivider", flag("add_bottom_divider", t.add_bottom_divider))
        .arg("hideDefaultHorizontalDivider", flag("hide_default_dividers", t.hide_default_dividers))
        .arg("horizontalDividerColor", colour("horizontal_divider_color", &t.horizontal_divider_color))
        .arg("horizontalDividerThickness", number("horizontal_divider_thickness", t.horizontal_divider_thickness))
        .arg("addVerticalDivider", flag("add_vertical_dividers", t.add_vertical_dividers))
        .arg_if(t.add_vertical_dividers || bound("add_vertical_dividers").is_some(), "verticalDividerColor", || colour("vertical_divider_color", &t.vertical_divider_color))
        .arg_if(t.add_vertical_dividers || bound("add_vertical_dividers").is_some(), "verticalDividerThickness", || number("vertical_divider_thickness", t.vertical_divider_thickness))
        .arg_if(t.selectable, "checkboxUnselectedFillColor", || optional(&t.checkbox_unselected_fill))
        .arg_if(t.selectable, "checkboxSelectedFillColor", || optional(&t.checkbox_selected_fill))
        .arg_if(t.selectable, "checkboxCheckColor", || optional(&t.checkbox_check))
        .arg_if(t.selectable, "checkboxUnselectedBorderColor", || optional(&t.checkbox_unselected_border))
        .arg_if(t.selectable, "checkboxSelectedBorderColor", || optional(&t.checkbox_selected_border))
}

/// One table column (DataColumn2, 0x4672c4) for a call written at `ind`, `prefix` before it (`(columnIndex) => `):
/// the header's widget as its label (`const SizedBox()` without one), its fixed width and its sort.
fn column(g: &mut Gen, header: &Node, ind: usize, prefix: &str) -> Call {
    let label = g.block(ind + 2, |g, at| {
        g.line(at, "child:");
        match header.children.first() {
            Some(label) => g.node(label, at + 1),
            None => g.line(at + 1, "const SizedBox(),"),
        }
    });
    let hp = &header.props;
    Call::new(&format!("{prefix}DataColumn2"))
        .arg_call("label", Call::new("DefaultTextStyle.merge").arg("softWrap", "true").arg_block(label))
        .arg_if(hp.width_mode == SizeMode::Fixed, "fixedWidth", || format!("{:.1}", hp.width))
        .arg_if(hp.sortable(), "onSort", || "onSortChanged".into())
}

/// `DataTable(`: a DataColumn per label, then List.generate of the row count (at least 1, or its variable) sample
/// rows. Without any column (DataTable asserts some) the table is an empty `const SizedBox()`.
pub fn data_table_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    if p.options().is_empty() {
        return Call::new("const SizedBox").one_line();
    }
    let cols: Vec<String> = p.options().iter().map(|c| format!("DataColumn(label: Text({}))", g.text(c))).collect();
    Call::new("DataTable")
        .arg("columns", format!("[{}]", cols.join(", ")))
        .arg("rows", format!("List.generate({}, (i) => DataRow(cells: List.generate({}, (j) => DataCell(Text(j == 0 ? 'Row ${{i + 1}}' : 'Value $j')))))", g.integer(p, "columns", p.columns().max(1)), p.options().len()))
}

/// One side of a `TableBorder` (`BorderSide`): width and colour, `None` for `BorderSide.none`.
type Side = Option<(f64, u32)>;

/// `TableBorder(top:, right:, bottom:, left:, horizontalInside:, verticalInside:)` (square corners).
#[derive(Clone, Copy, Default)]
struct TableBorder {
    top: Side,
    right: Side,
    bottom: Side,
    left: Side,
    horizontal_inside: Side,
    vertical_inside: Side,
}

/// `TableBorder.paint` (rendering/table_border.dart): the inside verticals then horizontals stroked across the
/// table's rectangle (`_tableWidth` × the rows' height), then the outer sides filled inside it (`paintBorder`).
fn table_border_ops(border: TableBorder, rect: crate::layout::geom::Rect, g: &crate::layout::prim::TableGeometry) -> Vec<crate::layout::paint::Op> {
    use crate::layout::geom::Rect;
    use crate::layout::sketch::{self, Cap, Path, SketchPaint};
    let mut ops = Vec::new();
    let height = g.row_tops.last().copied().unwrap_or(0.0);
    let r = Rect::new(rect.x, rect.y, g.width, height);
    if let Some((w, c)) = border.vertical_inside {
        let mut p = Path::new();
        for x in g.column_lefts.iter().skip(1) {
            p.move_to(r.x + x, r.y).line_to(r.x + x, r.bottom());
        }
        if !p.is_empty() {
            ops.push(sketch::path(p, SketchPaint::stroke(c, w, Cap::Butt)));
        }
    }
    if let Some((w, c)) = border.horizontal_inside {
        let mut p = Path::new();
        let inner = g.row_tops.len().saturating_sub(1);
        for y in g.row_tops.iter().take(inner).skip(1) {
            p.move_to(r.x, r.y + y).line_to(r.right(), r.y + y);
        }
        if !p.is_empty() {
            ops.push(sketch::path(p, SketchPaint::stroke(c, w, Cap::Butt)));
        }
    }
    let width = |s: Side| s.map_or(0.0, |s| s.0);
    if let Some((w, c)) = border.top {
        ops.push(sketch::rect(Rect::new(r.x, r.y, r.w, w), c));
    }
    if let Some((w, c)) = border.bottom {
        ops.push(sketch::rect(Rect::new(r.x, r.bottom() - w, r.w, w), c));
    }
    if let Some((w, c)) = border.left {
        ops.push(sketch::rect(Rect::new(r.x, r.y + width(border.top), w, r.h - width(border.top) - width(border.bottom)), c));
    }
    if let Some((w, c)) = border.right {
        ops.push(sketch::rect(Rect::new(r.right() - w, r.y + width(border.top), w, r.h - width(border.top) - width(border.bottom)), c));
    }
    ops
}

/// `Table(columnWidths:, children: rows, border:)`: the cells row by row, each row's `TableRow.decoration`, the
/// border painted over the cells.
fn table(
    cx: &mut crate::layout::BuildCx,
    columns: usize,
    cells: Vec<crate::layout::BoxId>,
    widths: Vec<crate::layout::prim::ColumnWidth>,
    align: Vec<crate::layout::prim::CellAlign>,
    decorations: Vec<Option<crate::layout::tree::Decoration>>,
    border: Option<TableBorder>,
) -> crate::layout::BoxId {
    use crate::layout::build::Special;
    use crate::layout::compose;
    use crate::layout::prim::{LeafRule, Prim, TableSpec};
    use crate::layout::tree::{DecorationPosition, Paint};
    use std::rc::Rc;
    let rows = cells.len().checked_div(columns).unwrap_or(0);
    let mut spec = TableSpec::new(rows, columns, widths, align);
    let mut kids = Vec::new();
    if decorations.iter().any(Option::is_some) {
        spec.decorated = true;
        for y in 0..rows {
            let b = compose::leaf(&mut cx.tree, LeafRule::Smallest);
            if let Some(Some(d)) = decorations.get(y) {
                cx.tree.node_mut(b).paint = Paint::Decoration(d.clone(), DecorationPosition::Background);
            }
            cx.tree.node_mut(b).origin.flutter = "TableRow.decoration";
            kids.push(b);
        }
    }
    kids.extend(cells);
    let geometry = spec.geometry.clone();
    if let Some(border) = border {
        spec.overlay = true;
        let b = compose::leaf(&mut cx.tree, LeafRule::Smallest);
        cx.tree.node_mut(b).origin.flutter = "TableBorder";
        cx.special.insert(b, Special::Sketch(Rc::new(move |rect| table_border_ops(border, rect, &geometry.borrow()))));
        kids.push(b);
    }
    compose::multi(&mut cx.tree, Prim::Table(Rc::new(spec)), &kids, "Table")
}

/// `Divider.createBorderSide(context, width:)` of Material 3: `colorScheme.outlineVariant` (`ThemeData()`'s, the
/// export's theme doesn't set it).
const OUTLINE_VARIANT: u32 = 0xFFCA_C4D0;

/// `colorScheme.primary` and `onPrimary` of `ThemeData()` (seed 0xFF6750A4): a checkbox's defaults.
const M3_PRIMARY: u32 = 0xFF67_50A4;
const M3_ON_PRIMARY: u32 = 0xFFFF_FFFF;

/// `CircularProgressIndicator()` of Material 3 (`year2023`, indeterminate): `Semantics › ConstrainedBox(minWidth: 36,
/// minHeight: 36) › CustomPaint` whose `_CircularProgressIndicatorPainter` strokes an arc of `colorScheme.primary`, 4 dp
/// wide, centred on the box's edge, square caps, from `−π/2 + tail · 3π/2 + rotation · 2π + offset · π/2` over `max(head ·
/// 3π/2 − tail · 3π/2, 0.001)`; head, tail, offset and rotation are the tweens of its 1333 × 2222 ms controller,
/// repeating from the editor's clock in the preview. At rest it is where the app is once `pumpAndSettle` gives up on
/// it (T6): 10 minutes of 100 ms frames, the frame at 600 100 ms.
fn circular_progress(cx: &mut crate::layout::BuildCx) -> crate::layout::BoxId {
    use crate::layout::build::Special;
    use crate::layout::geom::{Constraints, Rect};
    use crate::layout::prim::LeafRule;
    use crate::layout::sketch::{self, Cap, Path, SketchPaint};
    use std::f64::consts::PI;
    let ms = if cx.time > 0.0 { cx.time * 1000.0 } else { 600_100.0 };
    if cx.time > 0.0 {
        cx.ctx.request_repaint();
    }
    let t = (ms / (1333.0 * 2222.0)).fract();
    // `SawTooth(count)`, `Interval(begin, end, curve: Curves.fastOutSlowIn)`.
    let saw = |count: f64| (t * count).fract();
    let interval = |v: f64, begin: f64, end: f64| if v <= begin { 0.0 } else if v >= end { 1.0 } else { fast_out_slow_in((v - begin) / (end - begin)) };
    let path = saw(2222.0);
    let (head, tail, offset, rotation) = (interval(path, 0.0, 0.5), interval(path, 0.5, 1.0), path, saw(1333.0));
    let start = -PI / 2.0 + tail * 1.5 * PI + rotation * 2.0 * PI + offset * 0.5 * PI;
    let sweep = (head * 1.5 * PI - tail * 1.5 * PI).max(0.001);
    let paint = crate::layout::compose::leaf(&mut cx.tree, LeafRule::Smallest);
    cx.tree.node_mut(paint).origin.flutter = "CustomPaint";
    cx.special.insert(paint, Special::Sketch(std::rc::Rc::new(move |rect: Rect| {
        let mut arc = Path::new();
        arc.add_arc(rect, start, sweep);
        vec![sketch::path(arc, SketchPaint::stroke(M3_PRIMARY, 4.0, Cap::Square))]
    })));
    let b = crate::layout::compose::constrained_box(&mut cx.tree, Constraints { min_w: 36.0, max_w: f64::INFINITY, min_h: 36.0, max_h: f64::INFINITY }, Some(paint));
    crate::layout::compose::proxy(&mut cx.tree, crate::layout::tree::Paint::None, Some(b), "Semantics")
}

/// `Curves.fastOutSlowIn` (`Cubic(0.4, 0.0, 0.2, 1.0)`), solved as `Cubic.transform` does (bisection on x to 0.001).
fn fast_out_slow_in(t: f64) -> f64 {
    let bezier = |a: f64, b: f64, m: f64| 3.0 * a * (1.0 - m) * (1.0 - m) * m + 3.0 * b * (1.0 - m) * m * m + m * m * m;
    let (mut lo, mut hi) = (0.0, 1.0);
    loop {
        let mid = (lo + hi) / 2.0;
        let x = bezier(0.4, 0.2, mid);
        if (t - x).abs() < 0.001 {
            return bezier(0.0, 1.0, mid);
        }
        if x < t { lo = mid } else { hi = mid }
    }
}

/// A `Checkbox(value:, tristate:)` of Material 3 at rest in the `CheckboxThemeData` FlutterFlowDataTable gives the
/// table (full_data_table.dart: fill colours, check colour, a 2 dp side): `CustomPaint(size: 48 × 48)` (padded
/// on a phone), its `_CheckboxPainter` drawing the 18 dp box (`RoundedRectangleBorder(radius 2)`) centred, the box
/// filled then its side inside it, a check (`true`) or a dash (`null`) stroked 2 dp wide.
fn checkbox(cx: &mut crate::layout::BuildCx, value: Option<bool>, colors: CheckboxColors) -> crate::layout::BoxId {
    use crate::layout::build::Special;
    use crate::layout::geom::{Offset, Rect, Size};
    use crate::layout::prim::LeafRule;
    use crate::layout::sketch::{self, Cap, Path, SketchPaint};
    use std::rc::Rc;
    let side = if crate::layout::forms::tap_target_padded(cx) { 48.0 } else { 40.0 };
    let b = crate::layout::compose::leaf(&mut cx.tree, LeafRule::Fixed(Size::new(side, side)));
    cx.tree.node_mut(b).origin.flutter = "Checkbox";
    let active = value != Some(false);
    let fill = if active { colors.selected_fill.unwrap_or(M3_PRIMARY) } else { colors.unselected_fill.unwrap_or(0) };
    let border = if active { colors.selected_border } else { colors.unselected_border };
    let check = colors.check.unwrap_or(M3_ON_PRIMARY);
    cx.special.insert(b, Special::Sketch(Rc::new(move |rect: Rect| {
        const EDGE: f64 = 18.0;
        let o = Offset::new(rect.x + rect.w / 2.0 - EDGE / 2.0, rect.y + rect.h / 2.0 - EDGE / 2.0);
        let outer = Rect::new(o.x, o.y, EDGE, EDGE);
        let mut ops = Vec::new();
        let mut shape = Path::new();
        shape.add_rrect(outer, [2.0; 4]);
        ops.push(sketch::path(shape, SketchPaint::fill(fill)));
        // `RoundedRectangleBorder.paint`: `drawDRRect(rrect, rrect.deflate(2))`.
        let mut ring = Path::new();
        ring.add_rrect(outer, [2.0; 4]).add_rect(Rect::new(o.x + 2.0, o.y + 2.0, EDGE - 4.0, EDGE - 4.0));
        ring.even_odd = true;
        ops.push(sketch::path(ring, SketchPaint::fill(border)));
        let mut mark = Path::new();
        match value {
            Some(true) => {
                mark.move_to(o.x + EDGE * 0.15, o.y + EDGE * 0.45).line_to(o.x + EDGE * 0.4, o.y + EDGE * 0.7).line_to(o.x + EDGE * 0.85, o.y + EDGE * 0.25);
            }
            None => {
                mark.move_to(o.x + EDGE * 0.2, o.y + EDGE * 0.5).line_to(o.x + EDGE * 0.8, o.y + EDGE * 0.5);
            }
            Some(false) => {}
        }
        if !mark.is_empty() {
            ops.push(sketch::path(mark, SketchPaint::stroke(check, 2.0, Cap::Butt)));
        }
        ops
    })));
    b
}

/// The checkbox colours FlutterFlowDataTable writes (`null`: Material's default; a side without colour is
/// transparent).
#[derive(Clone, Copy, Default)]
struct CheckboxColors {
    selected_fill: Option<u32>,
    unselected_fill: Option<u32>,
    selected_border: u32,
    unselected_border: u32,
    check: Option<u32>,
}

/// data_table_2's `DataTable2._calculateDataColumnSizes` (data_table_2.dart:1229), run by the `LayoutBuilder` of
/// `DataTable2.build` with its constraints: the room (at least `minWidth`) less the checkbox column and the side
/// margins shared by the columns (all `ColumnSize.M`), a `fixedWidth` kept, the margins added to the side columns.
struct Table2Widths {
    out: std::rc::Rc<std::cell::RefCell<Vec<f64>>>,
    fixed: Vec<Option<f64>>,
    checkbox: f64,
    margin: f64,
    min_width: Option<f64>,
}

impl crate::layout::prim::LayoutHook for Table2Widths {
    fn constraints(&self, c: crate::layout::geom::Constraints) {
        let n = self.fixed.len();
        let mut available = c.max_w;
        if let Some(m) = self.min_width.filter(|m| available < *m) {
            available = m;
        }
        let side = if self.checkbox > 0.0 { self.margin / 2.0 } else { self.margin };
        available -= self.checkbox + self.margin + side;
        let column = available / n as f64;
        let total_fixed: f64 = self.fixed.iter().flatten().sum();
        let available = (available - total_fixed).max(0.0);
        let mut calculated = 0.0;
        let mut widths: Vec<f64> = self
            .fixed
            .iter()
            .map(|f| match f {
                Some(w) => *w,
                None => {
                    calculated += column;
                    column
                }
            })
            .collect();
        let ratio = available / calculated;
        for (w, f) in widths.iter_mut().zip(&self.fixed) {
            if f.is_none() {
                *w *= ratio;
            }
        }
        if n == 1 {
            widths[0] = (widths[0] + self.margin + side).max(0.0);
        } else if n > 1 {
            widths[0] = (widths[0] + side).max(0.0);
            widths[n - 1] = (widths[n - 1] + self.margin).max(0.0);
        }
        *self.out.borrow_mut() = widths;
    }
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.18): FlutterFlowDataTable
/// (full_data_table.dart) is `ClipRRect(borderRadius) › SizedBox(width:, height:) › PaginatedDataTable2`
/// (data_table_2 2.5.10, `wrapInCard: false`, `renderEmptyRowsInTheEnd: false`), ported:
/// - `PaginatedDataTable2.build` (paginated_data_table_2.dart:935): `LayoutBuilder › Column(stretch)` of the table
///   (`Flexible(tight) › ConstrainedBox(minWidth) › DataTable2`) and the footer unless hidden;
/// - `DataTable2.build` (data_table_2.dart:232): `LayoutBuilder` (the column widths from its constraints,
///   [`Table2Widths`]) › `Container › Material › Row(start)[Flexible(tight) › Scrollbar › Column(min)[horizontal
///   SingleChildScrollView › the heading row's Table, Flexible(tight) › Scrollbar › vertical and horizontal
///   SingleChildScrollViews › the rows' Table]]` (`fixedTopRows: 1`); without rows, the heading's Table over a
///   `Flexible(tight) › SizedBox()`;
/// - the heading cells: `InkWell › Container(padding, height: headingRowHeight, alignment: centerStart) ›
///   AnimatedDefaultTextStyle(titleSmall, softWrap: false) › Row[Flexible(label), the sort arrow, SizedBox(2)]`, the
///   label `DefaultTextStyle.merge(softWrap: true) ›` the DataTableHeader's widget, built by the new engine in the
///   `titleSmall` it inherits;
/// - the data cells: `Container(padding, constraints: dataRowHeight, alignment: centerStart) ›
///   DefaultTextStyle(bodyMedium) ›` the cell widget; the checkbox column (`selectable`) `FixedColumnWidth(24 + 18 +
///   12)` of `Container(alignment: center, constraints: the row's height, padding: (24, 12)) › Checkbox`;
/// - the rows' decorations: the heading row's colour, each row's colour (alternating) with its bottom divider unless
///   hidden (`dividerThickness: 0`); the `TableBorder` of the dividers painted over the cells;
/// - the footer (`_getFooter`): `DefaultTextStyle(bodySmall) › SizedBox(height: 56) › SingleChildScrollView(reverse)
///   › Row[14, 'Rows per page:', ConstrainedBox(minWidth: 64) › Align(centerEnd) › DropdownButton('10'), 32,
///   '<first>–<last> of <count>', 32, IconButtons (first, previous, next, last), 14]`, the reversed scroll view as
///   a `Stack` holding the row by its right side.
///
/// The rows are the page's (`rowsPerPage` 10, the page the preview shows: `RtVal.sel`), from the list of Generate
/// Dynamic Children, else `List.generate(numRows ?? UI Builder rows)`. When Number of Rows counts more rows than the
/// list has, the first row of the page past the list is `_getProgressIndicatorRowFor` (`_getRows`, `getRow` null): a
/// `CircularProgressIndicator` in each column (none is numeric), without the rows' colour, its checkbox unchecked
/// (disabled, drawn as an unselected one: the table's checkbox theme ignores the state); the rows after it aren't
/// built.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, ContainerSpec};
    use crate::layout::geom::{Alignment, Axis, Constraints, Edges};
    use crate::layout::prim::{CellAlign, ColumnWidth, CrossAxisAlignment, FlexSpec, MainAxisSize, Prim, StackSpec};
    use crate::layout::style::{self, BODY_SMALL, TITLE_SMALL};
    use crate::layout::text::TextAlign;
    use crate::layout::tree::{Border, BorderSide, Decoration, Paint, Positioned};
    use crate::layout::{reserved, BuildCx, Mode};
    use std::rc::Rc;
    let p = &n.props;
    let t = p.data_table();
    let opt = |cx: &BuildCx, c: &ColorRef| (*c != ColorRef::None).then(|| cx.color(c));
    // A number, ∞, or `MediaQuery.sizeOf(context).width * {v / 100:.4}`.
    let size = |key: &str, v: Option<f32>, screen: f64| {
        v.map(|v| {
            let v = v as f64;
            if v.is_infinite() {
                f64::INFINITY
            } else if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") {
                screen * ((v / 100.0) * 10000.0).round() / 10000.0
            } else {
                v
            }
        })
    };
    let (w, h) = (size("table_width", t.table_width, cx.media.size.w), size("table_height", t.table_height, cx.media.size.h));
    let min_width = size("min_width", t.min_width, cx.media.size.w);
    // The columns: one per header, or the first header and cell repeated (Number of Columns from a variable).
    let (all_headers, all_cells) = crate::model::data_table_parts(n);
    let dynamic_columns = crate::model::data_table_columns_dynamic(n) && !all_headers.is_empty() && !all_cells.is_empty();
    let (headers, cells): (Vec<Node>, Vec<Option<Node>>) = if dynamic_columns {
        let count = if cx.mode == Mode::Exact { t.variable_columns.unwrap_or(0).min(1000) } else { crate::model::builder_column_count(t) } as usize;
        (0..count).map(|i| (crate::inspector::bind_column(all_headers[0], n.id, i), Some(crate::inspector::bind_column(all_cells[0], n.id, i)))).unzip()
    } else {
        (all_headers.iter().map(|h| (*h).clone()).collect(), (0..all_headers.len()).map(|i| all_cells.get(i).map(|c| (*c).clone())).collect())
    };
    let columns = headers.len();
    // The data: the list's items, else `List.generate(numRows ?? UI Builder rows)`.
    let items = n.inspector.dynamic.as_ref().filter(|d| crate::inspector::dynamic_name_error(&d.variable).is_none()).map(|d| {
        (d.variable.clone(), crate::inspector::list_values(d, cx.project, cx.rt))
    });
    let (data, variable): (usize, Option<(String, Vec<serde_json::Value>)>) = match items {
        Some((variable, Some(values))) => (values.len().min(1000), Some((variable, values))),
        Some((_, None)) if cx.mode == Mode::Exact => (0, None),
        _ => (t.num_rows.unwrap_or(t.builder_rows).max(1) as usize, None),
    };
    let row_count = t.num_rows.map_or(data, |r| r as usize);
    // The editor's paginator offers 5 rows a page (21-datatable/01-ajout: « Rows per page: 5 »), the app 10.
    let rows_per_page = if !t.paginated { row_count.max(1) } else if cx.mode == Mode::Builder { 5 } else { 10 };
    let pages = row_count.div_ceil(rows_per_page).max(1);
    let page = crate::layout::forms::rt_val(cx, n).and_then(|v| v.sel).unwrap_or(0) % pages;
    let first_row = page * rows_per_page;
    let shown: Vec<usize> = (first_row..(first_row + rows_per_page).min(row_count).min(data)).collect();
    let progress = Some(first_row.max(data)).filter(|at| *at < (first_row + rows_per_page).min(row_count));
    // `displayCheckboxColumn`: a row of data can be selected (the progress row has no `onSelectChanged`).
    let selectable = t.selectable && !shown.is_empty();
    let margin = 24.0;
    let spacing = t.column_spacing as f64;
    let (heading_h, row_h) = (t.heading_row_height as f64, t.data_row_height as f64);
    let checkbox_w = if selectable { margin + 18.0 + margin / 2.0 } else { 0.0 };
    let colors = CheckboxColors {
        selected_fill: opt(cx, &t.checkbox_selected_fill),
        unselected_fill: opt(cx, &t.checkbox_unselected_fill),
        selected_border: opt(cx, &t.checkbox_selected_border).unwrap_or(0),
        unselected_border: opt(cx, &t.checkbox_unselected_border).unwrap_or(0),
        check: opt(cx, &t.checkbox_check),
    };
    // The cells' paddings.
    let padding = |i: usize| {
        let start = if i == 0 { if selectable { margin / 2.0 } else { margin } } else { spacing / 2.0 };
        let end = if i + 1 == columns { margin } else { spacing / 2.0 };
        Edges::ltrb(start, 0.0, end, 0.0)
    };
    let checkbox_cell = |cx: &mut BuildCx, value: Option<bool>, height: f64| {
        let b = checkbox(cx, value, colors);
        compose::container(&mut cx.tree, ContainerSpec {
            alignment: Some(Alignment::CENTER),
            constraints: Some(Constraints { min_w: 0.0, max_w: f64::INFINITY, min_h: height, max_h: height }),
            padding: Some(Edges::ltrb(margin, 0.0, margin / 2.0, 0.0)),
            child: Some(b),
            ..ContainerSpec::default()
        })
    };
    // The column widths, shared by both tables.
    let shared = Rc::new(std::cell::RefCell::new(vec![0.0; columns]));
    let mut widths = Vec::new();
    if selectable {
        widths.push(ColumnWidth::Fixed(checkbox_w));
    }
    widths.extend((0..columns).map(|i| ColumnWidth::Shared(shared.clone(), i)));
    let display_columns = widths.len();
    // The heading row.
    let mut heading = Vec::new();
    if selectable {
        heading.push(checkbox_cell(cx, Some(false), heading_h));
    }
    let sort_color = headers.iter().any(|h| h.props.sortable()).then(|| opt(cx, &t.sort_icon_color)).flatten();
    for (i, header) in headers.iter().enumerate() {
        let inherit = std::mem::replace(&mut cx.text_inherit, TITLE_SMALL);
        let label = cx.child(header);
        cx.text_inherit = inherit;
        let mut kids = vec![compose::flexible(&mut cx.tree, 1, label)];
        if header.props.sortable() {
            // `sortArrowBuilder` (a sort icon colour): nothing until sorted; else `_SortArrow`, hidden (opacity 0).
            kids.push(if sort_color.is_some() { compose::sized_box_shrink(&mut cx.tree, None) } else { compose::sized_box(&mut cx.tree, Some(16.0), Some(16.0), None) });
            kids.push(compose::sized_box(&mut cx.tree, Some(2.0), None, None));
        }
        let row = compose::flex(&mut cx.tree, FlexSpec::default(), &kids);
        let b = compose::container(&mut cx.tree, ContainerSpec {
            alignment: Some(Alignment::new(-1.0, 0.0)),
            padding: Some(padding(i)),
            height: Some(heading_h),
            child: Some(row),
            ..ContainerSpec::default()
        });
        heading.push(compose::proxy(&mut cx.tree, Paint::None, Some(b), "InkWell"));
    }
    let heading_decoration = opt(cx, &t.heading_row_color).map(|c| Decoration { color: Some(c), ..Decoration::default() });
    let side = |cx: &BuildCx, add: bool, c: &ColorRef, w: f32| add.then(|| (w as f64, opt(cx, c).unwrap_or(OUTLINE_VARIANT)));
    let horizontal = side(cx, t.add_horizontal_dividers, &t.horizontal_divider_color, t.horizontal_divider_thickness);
    let vertical = side(cx, t.add_vertical_dividers, &t.vertical_divider_color, t.vertical_divider_thickness);
    let edge = if t.add_bottom_divider { horizontal } else { None };
    let border = TableBorder { top: edge, bottom: edge, horizontal_inside: horizontal, vertical_inside: vertical, ..TableBorder::default() };
    let heading_table = table(cx, display_columns, heading, widths.clone(), vec![CellAlign::Top; display_columns], vec![heading_decoration], Some(border));
    let heading_scroll = compose::scroll_view(&mut cx.tree, Axis::Horizontal, 0.0, Some(heading_table));
    // The rows.
    let body = if shown.is_empty() && progress.is_none() {
        let empty = compose::sized_box(&mut cx.tree, None, None, None);
        let empty = compose::expanded(&mut cx.tree, 1, empty);
        compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, ..FlexSpec::default() }, &[heading_scroll, empty])
    } else {
        let mut row_cells = Vec::new();
        let mut decorations = Vec::new();
        let row_color = opt(cx, &t.row_color).unwrap_or(0);
        let alternate = if t.alternate_row_color == ColorRef::None { row_color } else { cx.color(&t.alternate_row_color) };
        for &index in &shown {
            if selectable {
                row_cells.push(checkbox_cell(cx, Some(false), row_h));
            }
            for (i, cell) in cells.iter().enumerate() {
                let label = match cell {
                    Some(c) => {
                        let c = match &variable {
                            Some((name, values)) => crate::inspector::bind_item(c, n.id, name, index, &values[index]),
                            None => c.clone(),
                        };
                        cx.child(&c)
                    }
                    None => compose::sized_box(&mut cx.tree, None, None, None),
                };
                // The editor shows the rows after the first faded, as copies of it (21-datatable/01-ajout).
                let label = if cx.mode == Mode::Builder && variable.is_none() && index > first_row {
                    compose::opacity(&mut cx.tree, crate::render::BUILDER_COPY_OPACITY as f64, Some(label))
                } else { label };
                let b = compose::container(&mut cx.tree, ContainerSpec {
                    alignment: Some(Alignment::new(-1.0, 0.0)),
                    padding: Some(padding(i)),
                    constraints: Some(Constraints { min_w: 0.0, max_w: f64::INFINITY, min_h: row_h, max_h: row_h }),
                    child: Some(label),
                    ..ContainerSpec::default()
                });
                row_cells.push(if selectable { compose::proxy(&mut cx.tree, Paint::None, Some(b), "TableRowInkWell") } else { b });
            }
            // `DataRow(color: index % 2 == 0 ? rowColor : alternate)`, its bottom divider unless hidden.
            let divider = (!t.hide_default_dividers).then(|| Border { bottom: BorderSide::solid(1.0, OUTLINE_VARIANT), ..Border::default() });
            decorations.push(Some(Decoration { color: Some(if index % 2 == 0 { row_color } else { alternate }), border: divider, ..Decoration::default() }));
        }
        if progress.is_some() {
            if selectable {
                row_cells.push(checkbox_cell(cx, Some(false), row_h));
            }
            for i in 0..columns {
                let ring = circular_progress(cx);
                row_cells.push(compose::container(&mut cx.tree, ContainerSpec {
                    alignment: Some(Alignment::new(-1.0, 0.0)),
                    padding: Some(padding(i)),
                    constraints: Some(Constraints { min_w: 0.0, max_w: f64::INFINITY, min_h: row_h, max_h: row_h }),
                    child: Some(ring),
                    ..ContainerSpec::default()
                }));
            }
            let divider = (!t.hide_default_dividers).then(|| Border { bottom: BorderSide::solid(1.0, OUTLINE_VARIANT), ..Border::default() });
            decorations.push(Some(Decoration { color: None, border: divider, ..Decoration::default() }));
        }
        let row_total = shown.len() + usize::from(progress.is_some());
        let core_border = TableBorder { top: None, ..border };
        let core = table(cx, display_columns, row_cells, widths, vec![CellAlign::Top; display_columns * row_total], decorations, Some(core_border));
        let core = compose::scroll_view(&mut cx.tree, Axis::Horizontal, 0.0, Some(core));
        let core = compose::scroll_view(&mut cx.tree, Axis::Vertical, 0.0, Some(core));
        let core = compose::proxy(&mut cx.tree, Paint::None, Some(core), "Scrollbar");
        let core = compose::expanded(&mut cx.tree, 1, core);
        let column = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() }, &[heading_scroll, core]);
        let column = compose::proxy(&mut cx.tree, Paint::None, Some(column), "Scrollbar");
        let column = compose::expanded(&mut cx.tree, 1, column);
        compose::flex(&mut cx.tree, FlexSpec { cross_axis_alignment: CrossAxisAlignment::Start, ..FlexSpec::default() }, &[column])
    };
    let material = compose::material(&mut cx.tree, compose::MaterialSpec::default(), Some(body));
    let container = compose::container(&mut cx.tree, ContainerSpec { decoration: Some(Decoration::default()), child: Some(material), ..ContainerSpec::default() });
    let hook = Table2Widths {
        out: shared,
        fixed: headers.iter().map(|h| (h.props.width_mode == crate::model::SizeMode::Fixed).then_some(h.props.width as f64)).collect(),
        checkbox: checkbox_w,
        margin,
        min_width,
    };
    let data_table = compose::single(&mut cx.tree, Prim::LayoutBuilder(Rc::new(hook)), Some(container), "DataTable2");
    let data_table = compose::proxy(&mut cx.tree, Paint::None, Some(data_table), "ConstrainedBox");
    let mut kids = vec![compose::expanded(&mut cx.tree, 1, data_table)];
    // The footer.
    if t.paginated && !t.hide_paginator {
        let footer_text = |cx: &mut BuildCx, s: String| reserved::span_text(cx, style::material_span(s, BODY_SMALL, None, 400, None), TextAlign::Start, None);
        let gap = |cx: &mut BuildCx, w: f64| compose::container(&mut cx.tree, ContainerSpec { width: Some(w), ..ContainerSpec::default() });
        let mut row = vec![gap(cx, 14.0), footer_text(cx, "Rows per page:".into())];
        // `DropdownButton<int>(value: 10, items: [10], style: bodySmall, iconSize: 24)` under DropdownButtonHideUnderline:
        // `InkWell › DefaultTextStyle › Padding(zero) › Row(min, spaceBetween)[IndexedStack(centerStart)[SizedBox(height:
        // itemHeight 48) › DropdownMenuItem: ConstrainedBox(minHeight: 48) › Align(centerStart) › Text('10')],
        // Icon(arrow_drop_down, 24, grey 700)]`.
        // The items: `availableRowsPerPage` (10, 20, 50, 100) up to the row count, and the value; the IndexedStack is as
        // big as the biggest and paints the value's alone.
        let mut items = Vec::new();
        for value in [5, 10, 20, 50, 100].into_iter().filter(|v| (*v <= row_count && *v >= 10) || *v == rows_per_page) {
            let item = footer_text(cx, value.to_string());
            let item = compose::align(&mut cx.tree, Alignment::new(-1.0, 0.0), Some(item));
            let item = compose::constrained_box(&mut cx.tree, Constraints { min_w: 0.0, max_w: f64::INFINITY, min_h: 48.0, max_h: f64::INFINITY }, Some(item));
            let item = compose::sized_box(&mut cx.tree, None, Some(48.0), Some(item));
            items.push(if value == rows_per_page { item } else { compose::opacity(&mut cx.tree, 0.0, Some(item)) });
        }
        let item = compose::stack(&mut cx.tree, StackSpec { alignment: Alignment::new(-1.0, 0.0), ..StackSpec::default() }, &items);
        cx.tree.node_mut(item).origin.flutter = "IndexedStack";
        let arrow = super::icon::icon_box(cx, "arrow_drop_down", 24.0, 0xFF61_6161);
        let dropdown = compose::flex(&mut cx.tree, FlexSpec { main_axis_size: MainAxisSize::Min, main_axis_alignment: crate::layout::prim::MainAxisAlignment::SpaceBetween, ..FlexSpec::default() }, &[item, arrow]);
        let dropdown = compose::padding(&mut cx.tree, Edges::ZERO, Some(dropdown));
        let dropdown = compose::proxy(&mut cx.tree, Paint::None, Some(dropdown), "DropdownButton");
        let dropdown = compose::align(&mut cx.tree, Alignment::new(1.0, 0.0), Some(dropdown));
        row.push(compose::constrained_box(&mut cx.tree, Constraints { min_w: 64.0, max_w: f64::INFINITY, min_h: 0.0, max_h: f64::INFINITY }, Some(dropdown)));
        row.push(gap(cx, 32.0));
        let last = (first_row + rows_per_page).min(row_count);
        row.push(footer_text(cx, format!("{}–{last} of {row_count}", first_row + 1)));
        row.push(gap(cx, 32.0));
        // `IconButton(padding: zero)` in `IconTheme.merge(opacity: 0.54)`: onSurfaceVariant, onSurface at 38 % when
        // disabled.
        let button = |cx: &mut BuildCx, icon: &str, enabled: bool| {
            let color = if enabled { super::calendar::with_opacity(crate::layout::forms::ON_SURFACE_VARIANT, 0.54) } else { super::calendar::with_opacity(style::M3_ON_SURFACE, 0.38 * 0.54) };
            super::calendar::icon_button(cx, icon, color, 0.0)
        };
        let (back, next) = (first_row > 0, first_row + rows_per_page < row_count);
        // A tap of the preview turns the page (`RtVal.sel`): the value is the page it goes to.
        let last_page = pages as i64 - 1;
        let hit = |cx: &mut BuildCx, b: crate::layout::BoxId, enabled: bool, to: i64| {
            if enabled {
                cx.hits.push((n.id, to, b));
            }
            b
        };
        if t.show_first_last {
            let b = button(cx, "skip_previous", back);
            row.push(hit(cx, b, back, 0));
        }
        let b = button(cx, "chevron_left", back);
        row.push(hit(cx, b, back, page as i64 - 1));
        row.push(gap(cx, 24.0));
        let b = button(cx, "chevron_right", next);
        row.push(hit(cx, b, next, page as i64 + 1));
        if t.show_first_last {
            let b = button(cx, "skip_next", next);
            row.push(hit(cx, b, next, last_page));
        }
        row.push(gap(cx, 14.0));
        let row = compose::flex(&mut cx.tree, FlexSpec::default(), &row);
        // `SingleChildScrollView(horizontal, reverse: true)`: the row unbounded, held by its right side.
        let row = compose::positioned(&mut cx.tree, Positioned { right: Some(0.0), top: Some(0.0), bottom: Some(0.0), ..Positioned::default() }, row);
        let scroll = compose::stack(&mut cx.tree, StackSpec::default(), &[row]);
        cx.tree.node_mut(scroll).origin.flutter = "SingleChildScrollView";
        kids.push(compose::sized_box(&mut cx.tree, None, Some(56.0), Some(scroll)));
    }
    let column = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, cross_axis_alignment: CrossAxisAlignment::Stretch, ..FlexSpec::default() }, &kids);
    let paginated = compose::proxy(&mut cx.tree, Paint::None, Some(column), "PaginatedDataTable2");
    let sized = compose::sized_box(&mut cx.tree, w, h, Some(paginated));
    let radius = t.border_radius as f64;
    compose::proxy(&mut cx.tree, Paint::Clip { radius: (radius > 0.0).then_some([radius; 4]), oval: false }, Some(sized), "ClipRRect")
}

/// A DataTableHeader: the widget it holds (its column's label), or nothing (`const SizedBox()`), built by its table in
/// its heading cell.
pub fn build_header(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    crate::layout::reserved::one_child(cx, n)
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.18): `const SizedBox` without columns; else Material's
/// `DataTable` (material/data_table.dart:1032): `Material(transparency) › Table(columnWidths: IntrinsicColumnWidth
/// (flex: 1 for the only text column), defaultVerticalAlignment: middle)`, the heading row (`TableRow` without
/// decoration) of `InkWell › Container(padding, height: 56, alignment: centerStart) › AnimatedDefaultTextStyle(titleSmall,
/// softWrap: false) › Row[Text(label)]`, then a row per sample row (`TableRow(decoration: BoxDecoration(border:
/// Border(top: Divider.createBorderSide)))`) of `TableCell › Container(padding, constraints: 48 high, alignment:
/// centerStart) › DefaultTextStyle(bodyMedium) › Text('Row <i>' | 'Value <j>')`. The paddings: 24 at the table's
/// sides, `columnSpacing / 2` (28) between columns.
pub fn build_table(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, ContainerSpec};
    use crate::layout::geom::{Alignment, Constraints, Edges};
    use crate::layout::prim::{CellAlign, ColumnWidth, FlexSpec, TextOverflow};
    use crate::layout::style::{self, BODY_MEDIUM, TITLE_SMALL};
    use crate::layout::text::TextAlign;
    use crate::layout::tree::{Border, BorderSide, Decoration, Paint};
    let p = &n.props;
    if p.options().is_empty() {
        return compose::sized_box(&mut cx.tree, None, None, None);
    }
    let columns = p.options().len();
    let rows = p.columns().max(1) as usize;
    let padding = |i: usize| Edges::ltrb(if i == 0 { 24.0 } else { 28.0 }, 0.0, if i + 1 == columns { 24.0 } else { 28.0 }, 0.0);
    let mut cells = Vec::new();
    for (i, label) in p.options().iter().enumerate() {
        let span = style::material_span(label.clone(), TITLE_SMALL, None, 500, None);
        let text = crate::layout::forms::text(cx, span, TextAlign::Start, None, false, TextOverflow::Clip);
        let row = compose::flex(&mut cx.tree, FlexSpec::default(), &[text]);
        let b = compose::container(&mut cx.tree, ContainerSpec { alignment: Some(Alignment::new(-1.0, 0.0)), padding: Some(padding(i)), height: Some(56.0), child: Some(row), ..ContainerSpec::default() });
        cells.push(compose::proxy(&mut cx.tree, Paint::None, Some(b), "InkWell"));
    }
    for r in 0..rows {
        for j in 0..columns {
            let s = if j == 0 { format!("Row {}", r + 1) } else { format!("Value {j}") };
            let text = crate::layout::reserved::span_text(cx, style::material_span(s, BODY_MEDIUM, None, 400, None), TextAlign::Start, None);
            cells.push(compose::container(&mut cx.tree, ContainerSpec {
                alignment: Some(Alignment::new(-1.0, 0.0)),
                padding: Some(padding(j)),
                constraints: Some(Constraints { min_w: 0.0, max_w: f64::INFINITY, min_h: 48.0, max_h: 48.0 }),
                child: Some(text),
                ..ContainerSpec::default()
            }));
        }
    }
    let widths = vec![ColumnWidth::Intrinsic { flex: (columns == 1).then_some(1.0) }; columns];
    let divider = Decoration { border: Some(Border { top: BorderSide::solid(1.0, OUTLINE_VARIANT), ..Border::default() }), ..Decoration::default() };
    let decorations = std::iter::once(None).chain((0..rows).map(|_| Some(divider.clone()))).collect();
    let t = table(cx, columns, cells, widths, vec![CellAlign::Middle; columns * (rows + 1)], decorations, None);
    let material = compose::material(&mut cx.tree, compose::MaterialSpec::default(), Some(t));
    cx.tree.node_mut(material).origin.flutter = "DataTable";
    material
}


#[cfg(test)]
mod tests {
    use crate::model::{ColorRef, Kind, Node, Project, SizeMode};
    use serde_json::{json, Value};

    /// Format 4: a PaginatedDataTable saved compact (its flex left out, being the template's) opens Expanded; the same
    /// widget in a format-3 file had the old template's flex, 0, and keeps it (crate::model::formats::data_table_to_format_4).
    #[test]
    fn a_table_of_an_older_file_keeps_its_flex() {
        let mut p = Project::blank("Tables");
        p.pages[0].root.children.push(Node::new(Kind::PaginatedDataTable));
        let mut v = crate::model::project_to_value(&p);
        assert!(v["pages"][0]["root"]["children"][0]["props"].get("flex").is_none(), "{v}");
        let flex = |v: &Value| crate::model::project_from_json(&v.to_string()).unwrap().pages[0].root.children[0].props.flex;
        assert_eq!(flex(&v), 1);
        v["format_version"] = json!(3);
        assert_eq!(flex(&v), 0);
    }

    /// A new PaginatedDataTable is Expanded, as FlutterFlow adds it (round20/code/DataTable.dart: `Expanded(child:
    /// FullDataTable<dynamic>(…))`, its Expansion strip on Expanded): without a Table Height its
    /// `PaginatedDataTable2` (a Column with an Expanded) then gets the page's bounded height instead of an unbounded
    /// one, which the app would throw on; the canvas has no constraint error for it any more. Without Expanded nor a
    /// height it is still the app's error.
    #[test]
    fn a_new_table_is_expanded_and_lays_out_without_error() {
        let mut p = Project::blank("Tables");
        let table = Node::new(Kind::PaginatedDataTable);
        assert_eq!((table.props.flex, table.props.data_table().table_height), (1, None));
        p.pages[0].root.children.push(table);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let at = code.find("FullDataTable<").expect("the table");
        let before: String = code[..at].chars().filter(|c| !c.is_whitespace()).collect();
        assert!(before.ends_with("Expanded(child:") || before.ends_with("Expanded(flex:1,child:"), "{code}");
        assert!(crate::layout::diagnose(&p).is_empty(), "{:?}", crate::layout::diagnose(&p));
        p.pages[0].root.children[0].props.flex = 0;
        assert!(crate::layout::diagnose(&p).iter().any(|(_, _, m)| m.contains("non-zero flex but incoming height constraints are unbounded")));
    }

    /// Number of Rows above the list's length: the page's first row past the list is data_table_2's progress row (a
    /// CircularProgressIndicator, 36 × 36, in each column, without the rows' colour), the rows after it are left out;
    /// a page wholly past the list has only it, and no checkbox column.
    #[test]
    fn rows_past_the_list_show_the_progress_row() {
        use crate::layout::{wrap, BuildCx, Constraints, Edges, Media, Mode, Platform, Size};
        let mut p = Project::blank("Tables");
        let mut items = crate::model::Variable::new("items", crate::model::VarType::String, "[\"a\",\"b\",\"c\"]");
        items.is_list = true;
        p.app_state.push(items);
        let mut table = Node::new(Kind::PaginatedDataTable);
        table.id = 8800;
        let mut value = crate::bindings::Binding::new(crate::bindings::Source::AppState, "items");
        value.ty = Some(crate::model::VarType::String);
        table.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
        table.props.data_table_mut().table_height = Some(400.0);
        table.props.flex = 0;
        p.pages[0].root.children.push(table);
        // The rings, the CustomPaints' sizes, and the checkboxes, on a page.
        let built = |p: &Project, page: Option<usize>| {
            let mut rt = crate::canvas::editor_runtime(p);
            if let Some(page) = page {
                rt.vals.insert(8800, crate::render::RtVal { sel: Some(page), ..Default::default() });
            }
            let engine = crate::layout::text::fixed::FixedTextEngine;
            let media = Media { size: Size::new(600.0, 800.0), padding: Edges::ZERO, text_scale: 1.0 };
            let mut cx = BuildCx::new(p, &rt, media, Platform::Android, Mode::Exact, false, &engine, egui::Context::default());
            let root = wrap::node(&mut cx, &p.pages[0].root, false).unwrap();
            crate::layout::layout_root(&mut cx.tree, root, Constraints::loose(Size::new(600.0, 800.0)));
            let rings: Vec<Size> = cx.tree.nodes.iter().filter(|b| b.origin.flutter == "CustomPaint").map(|b| b.size).collect();
            let checkboxes = cx.tree.nodes.iter().filter(|b| b.origin.flutter == "Checkbox").count();
            (rings, checkboxes)
        };
        assert_eq!(built(&p, None).0, vec![]);
        p.pages[0].root.children[0].props.data_table_mut().num_rows = Some(25);
        let (rings, _) = built(&p, None);
        assert_eq!(rings, vec![Size::new(36.0, 36.0); 3]);
        // The second page (rows 10 to 19) is past the list: the progress row alone; selectable, no checkbox column.
        p.pages[0].root.children[0].props.data_table_mut().selectable = true;
        assert_eq!(built(&p, Some(1)), (vec![Size::new(36.0, 36.0); 3], 0));
        // On the first page the data rows have their checkboxes, the progress row its own (and the heading's).
        assert_eq!(built(&p, Some(0)).1, 5);
    }

    #[test]
    fn the_schemas_tell_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::PaginatedDataTable).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["numRows"]["default"], Value::Null);
        assert_eq!(props["numRows"]["nullable"], json!(true));
        assert_eq!(props["builderRows"]["default"], json!(4));
        assert_eq!(props["paginated"]["default"], json!(true));
        assert_eq!(props["selectableRows"]["default"], json!(false));
        assert_eq!(props["tableWidth"]["default"], Value::Null);
        assert_eq!(props["headingRowHeight"]["default"], json!(56.0));
        assert_eq!(props["headingRowColor"]["default"], json!("Primary"));
        assert_eq!(props["alternateRowColor"]["default"], json!("Primary Background"));
        assert_eq!(props["checkboxCheckColor"]["default"], json!("#8A000000"));
        assert_eq!(props["checkboxSelectedFillColor"]["default"], json!("#00000000"));
        assert_eq!(props["hideDefaultHorizontalDivider"]["default"], json!(true));
        // Number of Columns, the rows from a list and the Widget State values are told in the description.
        let description = schema["description"].as_str().unwrap();
        for word in ["DataTableHeader", "num_columns", "Dynamic Column Index", "Generate Dynamic Children", "Selected Rows", "Data Table action"] {
            assert!(description.contains(word), "{word}");
        }
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::DataTableHeader).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::HEADER.props.len());
        assert_eq!((&props["widthMode"]["default"], &props["fixedWidth"]["default"], &props["sortable"]["default"]), (&json!("auto"), &json!(100.0), &json!(false)));
        assert_eq!(props["widthMode"]["choices"], json!(["auto", "fixed", "fill"]));
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::DataTable).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::DATA_TABLE.props.len());
        assert_eq!(props["columnLabels"]["default"], json!(["Name", "Role", "Status"]));
        assert_eq!(props["rowCount"]["default"], json!(3));
        assert_eq!(props["rowCount"]["bindable"], json!("columns"));
    }

    fn set(p: &mut Project, id: u64, props: Value) -> Result<(), String> {
        crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props }).map(|_| ())
    }

    /// The agent's props reach the table and its Dart: options, sizes in each form, heights, colours (null: unset),
    /// dividers, the checkbox colours; a wrong size is refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Tables");
        let table = Node::new(Kind::PaginatedDataTable);
        let id = table.id;
        p.pages[0].root.children.push(table);
        set(&mut p, id, json!({ "numRows": 12, "paginated": false, "selectableRows": true, "rebuildOnSelect": true, "hidePaginator": true, "showFirstLastButtons": true,
            "tableWidth": "50%", "tableHeight": 300, "minWidth": "infinity", "headingRowHeight": 64, "dataRowHeight": 40.5, "columnSpacing": 12,
            "headingRowColor": "#123456", "rowColor": "Primary Background", "alternateRowColor": null, "borderRadius": 0, "addHorizontalDivider": false,
            "addTopAndBottomDivider": true, "hideDefaultHorizontalDivider": false, "addVerticalDivider": true, "verticalDividerColor": "Alternate",
            "verticalDividerThickness": 2, "checkboxCheckColor": "Primary", "checkboxUnselectedFillColor": null })).unwrap();
        let t = p.pages[0].root.find(id).unwrap().props.data_table();
        assert_eq!((t.num_rows, t.selectable, t.table_width, t.table_height, t.min_width), (Some(12), true, Some(50.0), Some(300.0), Some(f32::INFINITY)));
        assert_eq!((t.alternate_row_color.clone(), t.checkbox_check.clone()), (ColorRef::None, ColorRef::theme("Primary")));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for line in ["data: List.generate(12, (index) => index),", "paginated: false,", "selectable: true,", "hidePaginator: true,", "showFirstLastButtons: true,",
            "width: MediaQuery.sizeOf(context).width * 0.5000,", "height: 300.0,", "minWidth: double.infinity,", "headingRowHeight: 64.0,", "dataRowHeight: 40.5,",
            "columnSpacing: 12.0,", "headingRowColor: Color(0xFF123456),", "borderRadius: BorderRadius.circular(0.0),", "addHorizontalDivider: false,",
            "addTopAndBottomDivider: true,", "hideDefaultHorizontalDivider: false,", "verticalDividerColor: context.appColors.alternate,",
            "verticalDividerThickness: 2.0,", "checkboxCheckColor: context.appColors.primary,", "checkboxUnselectedFillColor: null,",
            "onSelectChanged: onSelectChanged != null ? (val) { onSelectChanged(val); safeSetState(() {}); } : null,",
            "color: WidgetStateProperty.all(index % 2 == 0 ? context.appColors.primaryBackground : context.appColors.primaryBackground,),"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        // The agent reads back what it wrote; the stored settings aren't shown again.
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["tableWidth"], &view["props"]["tableHeight"], &view["props"]["minWidth"]), (&json!("50%"), &json!(300.0), &json!("infinity")));
        assert!(!view["props"].as_object().unwrap().contains_key("data_table"), "{view}");
        // Null takes a size out with its unit; a number drops the %.
        set(&mut p, id, json!({ "tableWidth": null, "tableHeight": "25%" })).unwrap();
        set(&mut p, id, json!({ "tableHeight": 200 })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.data_table().table_width, n.props.data_table().table_height), (None, Some(200.0)));
        assert!(!n.props.spec.contains_key("table_width_unit") && !n.props.spec.contains_key("table_height_unit"));
        for wrong in [json!("wide"), json!(true), json!("-inf")] {
            let e = set(&mut p, id, json!({ "tableWidth": wrong })).unwrap_err();
            assert!(e.contains("\"tableWidth\" can't be"), "{e}");
        }
        let e = set(&mut p, id, json!({ "numRows": "many" })).unwrap_err();
        assert!(e.contains("\"numRows\" can't be \"many\""), "{e}");
    }

    /// ∞ with the % unit fills, as without it: `double.infinity` (it was written `* inf`, which Dart doesn't know).
    #[test]
    fn an_infinite_size_in_percent_is_double_infinity() {
        let mut p = Project::blank("Tables");
        let table = Node::new(Kind::PaginatedDataTable);
        let id = table.id;
        p.pages[0].root.children.push(table);
        set(&mut p, id, json!({ "tableWidth": "infinity%", "tableHeight": "infinity%", "minWidth": "infinity%" })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        for arg in ["width: double.infinity,", "height: double.infinity,", "minWidth: double.infinity,"] {
            assert!(code.contains(arg), "{arg}\n{code}");
        }
        assert!(!code.contains("* inf"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["minWidth"], json!("infinity%"));
    }

    /// A header's props (the header chosen in its table) reach its DataColumn2.
    #[test]
    fn set_props_takes_flutter_names_on_a_header() {
        let mut p = Project::blank("Tables");
        let table = Node::new(Kind::PaginatedDataTable);
        let header = table.children[1].id;
        p.pages[0].root.children.push(table);
        set(&mut p, header, json!({ "widthMode": "fixed", "fixedWidth": 120.5, "sortable": true })).unwrap();
        let h = p.pages[0].root.find(header).unwrap();
        assert_eq!((h.props.width_mode, h.props.width, h.props.sortable()), (SizeMode::Fixed, 120.5, true));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("fixedWidth: 120.5,\n") && code.contains("onSort: onSortChanged,\n") && code.contains("sortIconColor: context.appColors.primary,"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(header).unwrap());
        assert_eq!((&view["props"]["widthMode"], &view["props"]["fixedWidth"], &view["props"]["sortable"]), (&json!("fixed"), &json!(120.5), &json!(true)));
        set(&mut p, header, json!({ "widthMode": "auto" })).unwrap();
        assert!(!crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("fixedWidth:"));
        let e = set(&mut p, header, json!({ "widthMode": "wide" })).unwrap_err();
        assert!(e.contains("\"widthMode\" is one of auto, fixed, fill"), "{e}");
    }

    /// A DataTable's labels and row count reach its Dart.
    #[test]
    fn set_props_takes_flutter_names_on_a_data_table() {
        let mut p = Project::blank("Tables");
        let table = Node::new(Kind::DataTable);
        let id = table.id;
        p.pages[0].root.children.push(table);
        set(&mut p, id, json!({ "columnLabels": ["Id", "Name"], "rowCount": 5 })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("columns: [DataColumn(label: Text('Id')), DataColumn(label: Text('Name'))],"), "{code}");
        assert!(code.contains("rows: List.generate(5, (i) => DataRow(cells: List.generate(2,"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["columnLabels"], &view["props"]["rowCount"]), (&json!(["Id", "Name"]), &json!(5)));
        assert!(!view["props"].as_object().unwrap().contains_key("options") && !view["props"].as_object().unwrap().contains_key("columns"), "{view}");
        let e = set(&mut p, id, json!({ "columnLabels": "Id" })).unwrap_err();
        assert!(e.contains("\"columnLabels\" can't be \"Id\""), "{e}");
    }

    fn bind(n: &mut Node, key: &str) {
        n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": "count", "ty": "Integer" })).unwrap());
    }

    /// A DataTable's Rows from a variable (its ⚙) is exported; without any column it writes an empty box, not a
    /// DataTable without columns.
    #[test]
    fn a_data_table_row_variable_and_no_columns() {
        let mut p = Project::blank("Tables");
        p.app_state.push(crate::model::Variable::new("count", crate::model::VarType::Integer, "3"));
        let mut bound = Node::new(Kind::DataTable);
        *bound.props.options_mut() = vec!["Id".into()];
        bind(&mut bound, "columns");
        let mut empty = Node::new(Kind::DataTable);
        empty.props.options_mut().clear();
        p.pages[0].root.children = vec![bound, empty];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("rows: List.generate((count).toInt(), (i) => DataRow(cells: List.generate(1,"), "{code}");
        assert!(!code.contains("columns: []") && code.contains("const SizedBox(),"), "{code}");
    }

    /// Number of Rows is FullDataTable's numRows; columns from a variable without any cell still give each
    /// row as many cells as headers.
    #[test]
    fn a_paginated_table_writes_num_rows_and_a_cell_per_column() {
        let mut p = Project::blank("Tables");
        p.app_state.push(crate::model::Variable::new("count", crate::model::VarType::Integer, "3"));
        let mut table = Node::new(Kind::PaginatedDataTable);
        table.props.data_table_mut().num_rows = Some(40);
        table.children.retain(|c| c.kind == Kind::DataTableHeader);
        let headers = table.children.len();
        bind(&mut table, "num_columns");
        p.pages[0].root.children.push(table);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("numRows: 40,\n"), "{code}");
        assert!(!code.contains("cells: [].map") && code.matches("const SizedBox(),").count() >= headers, "{code}");
    }
}

#[cfg(test)]
mod layout_tests {
    use crate::layout::geom::{Constraints, Size};
    use crate::layout::prim::LayoutHook;
    use crate::model::{Kind, Node, Project};

    /// The outer boxes `[x, y, w, h]` of a page's nodes on a frameless screen.
    fn boxes(children: Vec<Node>, size: [f32; 2]) -> Vec<(u64, [f64; 4])> {
        let mut p = Project::blank("Tables");
        p.pages[0].root.children = children;
        p.pages[0].app_bar = None;
        p.pages[0].safe_area = false;
        let device = crate::screen::Device { name: "T", w: size[0], h: size[1], kind: crate::screen::DeviceKind::Desktop, island: false };
        let rows = crate::layout::dump::page_on(&p, &p.pages[0], &device).expect("laid out");
        rows.into_iter().filter(|r| r.role == "outer").map(|r| (r.id, r.rect)).collect()
    }

    fn rect(rows: &[(u64, [f64; 4])], id: u64) -> [f64; 4] {
        rows.iter().find(|r| r.0 == id).map(|r| r.1).unwrap_or_else(|| panic!("no box for {id}"))
    }

    /// data_table_2's column widths: the room less the margins (24 each side, 12 after a checkbox column of 54)
    /// shared by the columns, a fixed width kept, at least `minWidth`.
    #[test]
    fn data_table_2_shares_the_room() {
        let out = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let widths = |fixed: Vec<Option<f64>>, checkbox: f64, min_width: Option<f64>, room: f64| {
            super::Table2Widths { out: out.clone(), fixed, checkbox, margin: 24.0, min_width }.constraints(Constraints::tight(Size::new(room, 300.0)));
            out.borrow().iter().map(|w| (w * 1000.0).round() / 1000.0).collect::<Vec<f64>>()
        };
        assert_eq!(widths(vec![None; 3], 0.0, None, 384.0), vec![136.0, 112.0, 136.0]);
        assert_eq!(widths(vec![Some(120.0), None, None], 54.0, None, 400.0), vec![132.0, 95.0, 119.0]);
        assert_eq!(widths(vec![None, None], 0.0, Some(480.0), 320.0), vec![240.0, 240.0]);
    }

    /// Material's DataTable: a heading row of 56 and a row of 48 per sample row; a PaginatedDataTable fills its
    /// SizedBox, its header's label and the cell of its single row in their cells (24 from the table's side, the
    /// label in the 56 heading row, the cell in the 48 row under it).
    #[test]
    fn table_boxes() {
        let mut one = Node::new(Kind::DataTable);
        *one.props.options_mut() = vec!["Name".into()];
        *one.props.columns_mut() = 2;
        let mut paginated = Node::new(Kind::PaginatedDataTable);
        paginated.props.data_table_mut().table_height = Some(240.0);
        // Not Expanded (a new table is): its own height.
        paginated.props.flex = 0;
        paginated.props.data_table_mut().builder_rows = 1;
        let label = paginated.children[0].children[0].id;
        let cell = paginated.children[3].id;
        let ids = [one.id, paginated.id];
        let rows = boxes(vec![one, paginated], [400.0, 800.0]);
        assert_eq!(rect(&rows, ids[0])[3], 56.0 + 2.0 * 48.0);
        let table = rect(&rows, ids[1]);
        assert_eq!((table[1], table[3]), (152.0, 240.0));
        let (l, c) = (rect(&rows, label), rect(&rows, cell));
        assert!((l[0] - 24.0).abs() < 1e-9 && (c[0] - 24.0).abs() < 1e-9, "{l:?} {c:?}");
        assert!(l[1] > 152.0 && l[1] + l[3] < 152.0 + 56.0, "{l:?}");
        assert!(c[1] >= 152.0 + 56.0 && c[1] + c[3] <= 152.0 + 56.0 + 48.0, "{c:?}");
    }
}

/// FFPaginatedDataTableClass._createDefaultHeader (0xd06f70): a DataTableHeader holding
/// the Text "Edit Header <index + 1>" in Label Large.
pub fn default_table_header(index: usize) -> Node {
    let label = Node::new(Kind::Text).with(|p| {
        *p.text_mut() = format!("Edit Header {}", index + 1);
        *p.style_mut() = "Label Large".into();
        // Its style's own colour (Secondary Text), grey on the header row (21-datatable/01-ajout).
        *p.color_mut() = ColorRef::theme(crate::model::Theme::style_default_color("Label Large"));
    });
    Node::new(Kind::DataTableHeader).kids(vec![label])
}

/// FFPaginatedDataTableClass._createDefaultDataRowCell (0xd06dbc): the Text
/// "Edit Column <index + 1>" in Body Medium.
pub fn default_table_cell(index: usize) -> Node {
    Node::new(Kind::Text).with(|p| {
        *p.text_mut() = format!("Edit Column {}", index + 1);
        *p.style_mut() = "Body Medium".into();
        *p.color_mut() = ColorRef::None;
    })
}

/// Sets a Paginated Data Table to `count` columns: a header and a cell each.
pub fn resize_table_columns(n: &mut Node, count: usize) {
    let (mut headers, mut cells): (Vec<Node>, Vec<Node>) = std::mem::take(&mut n.children).into_iter().partition(|c| c.kind == Kind::DataTableHeader);
    headers.truncate(count);
    cells.truncate(count);
    while headers.len() < count {
        headers.push(default_table_header(headers.len()));
    }
    while cells.len() < count {
        cells.push(default_table_cell(cells.len()));
    }
    n.children = headers;
    n.children.extend(cells);
}

/// Projects saved before headers and cells were widgets kept the column names in
/// `options`; they become headers labelled with those names and default cells.
pub fn upgrade_data_tables(project: &mut crate::model::Project) {
    fn visit(n: &mut Node) {
        if n.kind == Kind::PaginatedDataTable && !n.children.iter().any(|c| c.kind == Kind::DataTableHeader) {
            let names = std::mem::take(n.props.options_mut());
            resize_table_columns(n, names.len().max(1));
            for (header, name) in n.children.iter_mut().filter(|c| c.kind == Kind::DataTableHeader).zip(&names) {
                if let Some(label) = header.children.first_mut() {
                    *label.props.text_mut() = name.clone();
                }
            }
        }
        for c in &mut n.children {
            visit(c);
        }
    }
    for page in &mut project.pages {
        visit(&mut page.root);
    }
    for comp in &mut project.components {
        visit(&mut comp.root);
    }
}
