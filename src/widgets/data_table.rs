//! PaginatedDataTable, its DataTableHeader children and DataTable in the widget registry (PLAN_MIGRATION.md, phase 4,
//! family 4).
//!
//! A PaginatedDataTable is a FlutterFlowDataTable (data_table_2's PaginatedDataTable2, the support file
//! lib/flutter_flow/flutter_flow_data_table.dart that codegen::all_files adds with the data_table_2 package):
//! PaginatedDataTableCodeGen.internalGenerateCode (0x464bc0). Its children are its columns: one DataTableHeader
//! (holding the header's widget, "Edit Header 1" in Label Large when new) per column, then one cell widget per column
//! ("Edit Column 1" in Body Medium), repeated on every row (extra::default_table_header / default_table_cell; their
//! number is "Number of Columns"). The rows come from a list (Generate Dynamic Children, `data:`), else from the
//! row count. "Number of Columns" may come from a variable (binding "num_columns"): the first header and cell are then
//! repeated with List.generate, each reading the Dynamic Column Index. The table's Widget State values (selected rows,
//! sort column, order, rows per page: crate::variable_sources) and the Data Table action (crate::actions) read its
//! controller `_ffDataTableControllers['<id>']`.
//!
//! The panel's sections (FFPaginatedDataTableClass.internalPropertyEditors 0xd6eb40) follow Value Key; the table has
//! no section of the common title. A header is a child kind: its panel replaces the whole panel (`header_panel`).
//!
//! A DataTable (not in the palette: the agent, old projects) is a Flutter DataTable of sample rows: its column labels
//! and a row count.

use super::panel::{Editor, PanelCtx, Row, Section};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::app::{FlowApp, MUTED};
use crate::codegen::{color, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, DataTableSettings, Kind, Node, Props, SizeMode};
use crate::right::{color_chip, color_field, corner_radius_editor, number_box, row, size_cell, switch_line, toggle, value_box};
use egui::{vec2, RichText, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::PaginatedDataTable,
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &["data_table_2"],
    description: "A paginated table (FlutterFlowDataTable, data_table_2). Its children are its columns: one DataTableHeader per column (holding the header's widget), then one cell widget per column, repeated on every row; keep as many cells as headers. Its rows come from a list (Generate Dynamic Children; required), each row's item and index named after the dynamic variable. Number of Columns is the number of headers; from a variable with the binding num_columns, the first header and cell are repeated, each reading the Dynamic Column Index (Widget State). Widget State values: Selected Rows, Sort Column Index, Sorted Ascending, Rows Per Page; the Data Table action pages, sorts and sets the rows per page.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &[],
    sections: &SECTIONS,
    build: Some(build),
};

pub static HEADER: WidgetSpec = WidgetSpec {
    kind: Kind::DataTableHeader,
    code: |_, _, _| super::Code::Line("const SizedBox(),".into()),
    rows: &[],
    title: None,
    packages: &[],
    description: "One column header of a PaginatedDataTable (only as its child): its one child is the header's widget (DataColumn2's label); a fixed width and a sort button.",
    props: &HEADER_PROPS,
    rules: super::no_rules,
    panel: &[],
    sections: &HEADER_SECTIONS,
    build: Some(build_header),
};

pub static DATA_TABLE: WidgetSpec = WidgetSpec {
    kind: Kind::DataTable,
    code: |g, n, _| super::Code::Call(data_table_code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    description: "A Flutter DataTable of sample rows: one column per label, the first cell of a row reading \"Row <n>\", the others \"Value <column>\". For real data, use a PaginatedDataTable.",
    props: &DATA_TABLE_PROPS,
    rules: super::no_rules,
    panel: &DATA_TABLE_PANEL,
    sections: &[],
    build: Some(build_table),
};

/// A size of the table (`data_table.<key>` with its unit in spec "<key>_unit") as the agent reads it: null while
/// unset, a number in px, "<n>%" of the screen, "infinity"; the panel's PX | % switch is kept with no size ("%") and
/// with ∞ ("infinity%").
fn size_value(p: &Props, value: Option<f32>, key: &str) -> Value {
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
fn set_size_value(p: &mut Props, key: &str, name: &str, v: Value) -> Result<Option<f32>, String> {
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
            get: |p| color_value(&p.data_table.$field), set: |p, v| { p.data_table.$field = color_from($name, v)?; Ok(()) } }
    };
}

/// A switch, a number or a whole number of the table settings.
macro_rules! table_value {
    ($name:literal, $label:literal, $ty:expr, $optional:literal, $field:ident, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: $ty, optional: $optional, help: $help, binding: None, fields: &[concat!("data_table.", stringify!($field))],
            get: |p| json!(p.data_table.$field), set: |p, v| { p.data_table.$field = from($name, v)?; Ok(()) } }
    };
}

/// A size of the table with its unit (`size_value`).
macro_rules! table_size {
    ($name:literal, $label:literal, $field:ident, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: PropType::Text, optional: true, help: $help, binding: None,
            fields: &[concat!("data_table.", stringify!($field)), concat!("spec.", stringify!($field), "_unit")],
            get: |p| size_value(p, p.data_table.$field, stringify!($field)),
            set: |p, v| { p.data_table.$field = set_size_value(p, stringify!($field), $name, v)?; Ok(()) } }
    };
}

static PROPS: [PropSpec; 32] = [
    table_value!("numRows", "Number of Rows (Optional)", PropType::Integer, true, num_rows, "the total number of rows the paginator counts (FlutterFlowDataTable's numRows; null: the list's length)"),
    table_value!("builderRows", "UI Builder Number of Rows (Optional)", PropType::Integer, false, builder_rows, "the rows the editor draws (4 by default); the exported row count of a table whose rows aren't generated, without numRows"),
    table_value!("builderColumns", "UI Builder Number of Columns (Optional)", PropType::Integer, true, builder_columns, "the columns the editor draws while Number of Columns comes from a variable (null: the variable's value); not exported"),
    table_value!("paginated", "Paginated", PropType::Bool, false, paginated, "whether the table is paginated"),
    // Not `selectable`: the stored field `selectable` is a Text's.
    table_value!("selectableRows", "Selectable", PropType::Bool, false, selectable, "whether rows are selectable with a checkbox (FlutterFlowDataTable's selectable)"),
    table_value!("rebuildOnSelect", "Rebuild Page on Select", PropType::Bool, false, rebuild_on_select, "rebuild the page when a row is selected (the panel shows it while selectableRows is on)"),
    table_value!("hidePaginator", "Hide Paginator", PropType::Bool, false, hide_paginator, "hide the pagination widget at the bottom"),
    table_value!("showFirstLastButtons", "Show First And Last Buttons", PropType::Bool, false, show_first_last, "also show the first and last page buttons"),
    // Not `width` / `height`: the stored fields are the widget's own size.
    table_size!("tableWidth", "Table Width", table_width, "FlutterFlowDataTable's width: null (unset), a number (px), \"<n>%\" of the screen width or \"infinity\""),
    table_size!("tableHeight", "Table Height", table_height, "FlutterFlowDataTable's height: null (unset), a number (px), \"<n>%\" of the screen height or \"infinity\""),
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
        } },
    // Not `width`: written as DataColumn2's fixedWidth only while widthMode is fixed.
    PropSpec { name: "fixedWidth", label: "Width", ty: PropType::Number, optional: false,
        help: "the column's width (DataColumn2's fixedWidth), written while widthMode is fixed; the panel sets 100 when Width is ticked on a header without one", binding: None,
        fields: &["width"], get: |p| json!(p.width), set: |p, v| { p.width = from("fixedWidth", v)?; Ok(()) } },
    PropSpec { name: "sortable", label: "Sortable", ty: PropType::Bool, optional: false,
        help: "a sort button on the column (onSort: onSortChanged); the sorting itself is left to the app", binding: None, fields: &["sortable"],
        get: |p| json!(p.sortable), set: |p, v| { p.sortable = from("sortable", v)?; Ok(()) } },
];

// Not `columns` / `rows`: the stored `columns` is the row count here.
static DATA_TABLE_PROPS: [PropSpec; 2] = [
    PropSpec { name: "columnLabels", label: "Columns", ty: PropType::Object, optional: false, help: "the columns' labels, a list of texts", binding: None, fields: &["options"],
        get: |p| json!(p.options), set: |p, v| { p.options = from("columnLabels", v)?; Ok(()) } },
    PropSpec { name: "rowCount", label: "Rows", ty: PropType::Integer, optional: false,
        help: "the number of sample rows (at least 1 written); from a variable with the binding \"columns\"", binding: Some("columns"), fields: &["columns"],
        get: |p| json!(p.columns), set: |p, v| { p.columns = from("rowCount", v)?; Ok(()) } },
];

/// The sections after Value Key (right/strips/datatable): Paginated Data Table Properties, Layout Properties, Style
/// Properties, and Selectable Checkbox Properties while rows are selectable.
static SECTIONS: [Section; 4] = [
    Section::Titled("Paginated Data Table Properties", "columns rows paginated selectable paginator", &[Row::Editor(Editor::Custom(table_properties))]),
    Section::Titled("Layout Properties", "width height row spacing", &[Row::Editor(Editor::Custom(layout))]),
    Section::Titled("Style Properties", "color row divider radius sort", &[Row::Editor(Editor::Custom(style))]),
    Section::When(|p| p.data_table.selectable, &[Section::Titled("Selectable Checkbox Properties", "checkbox fill border check", &[Row::Editor(Editor::Custom(checkbox_colors))])]),
];

/// Number of Columns ⚙ (the headers' count; a change is applied to the children once the panel is drawn:
/// `PanelCtx::columns`), the row counts, UI Builder Number of Columns while the columns come from a variable
/// (0xd6f048), then the switches with their help in the tooltips (right/live/datatable-0).
fn table_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let headers = ctx.children.iter().filter(|c| c.kind == Kind::DataTableHeader).count();
    let mut columns = headers;
    // Three half-width boxes, the help texts as tooltips.
    let half = |ui: &Ui| (ui.available_width() / 2.0 - 4.0).max(80.0);
    crate::bindings::row(ui, "Number of Columns", Kind::PaginatedDataTable, id, ctx.bindings, ctx.choices, |ui| {
        let w = half(ui);
        ui.scope(|ui| { ui.set_max_width(w); number_box(ui, ("dt-columns", id), &mut columns); })
            .response.on_hover_text("If the number of Columns is set from a variable, this Data Table will generate its columns dynamically. Simply edit the first column in this Data Table to set how each column will look.\n\nTip: Use the \"Dynamic Column Index\" variable to show the right information for the given column.");
    });
    let dynamic = ctx.bindings.contains_key("num_columns");
    let t = &mut ctx.props.data_table;
    ui.add_space(4.0);
    ui.label(RichText::new("Number of Rows (Optional)").color(MUTED).size(12.5))
        .on_hover_text("Specify the total number of rows in order to indicate that more should be loaded. Otherwise, the total number of rows will be assumed to be the generated list length.");
    let mut total = t.num_rows.unwrap_or(0);
    let w = half(ui);
    ui.scope(|ui| {
        ui.set_max_width(w);
        let key = ui.make_persistent_id(("dt-rows", id));
        let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| if total == 0 { String::new() } else { total.to_string() });
        let r = ui.add_sized([w, 30.0], egui::TextEdit::singleline(&mut text).hint_text("Unset").vertical_align(egui::Align::Center));
        if r.changed() { total = text.trim().parse().unwrap_or(0); t.num_rows = (total > 0).then_some(total); }
        if r.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    });
    ui.add_space(4.0);
    ui.label(RichText::new("UI Builder Number of Rows (Optional)").color(MUTED).size(12.5))
        .on_hover_text("In order to visualize, you can edit the number of rows to display in the builder (defaults to 4). This does not affect the actual application.");
    // Empty while it's the default 4, as the original's capture.
    let mut shown = if t.builder_rows == 4 { 0 } else { t.builder_rows };
    ui.scope(|ui| { ui.set_max_width(w); if number_box(ui, ("dt-builder-rows", id), &mut shown) { t.builder_rows = if shown == 0 { 4 } else { shown.min(50) }; } });
    // 0xd6f048: only when the columns come from a variable.
    if dynamic {
        let mut set = t.builder_columns.is_some();
        row(ui, "UI Builder Number of Columns (Optional)", |ui| {
            if ui.checkbox(&mut set, "").changed() {
                t.builder_columns = set.then_some(4);
            }
            if let Some(v) = t.builder_columns.as_mut() {
                ui.add(egui::DragValue::new(v).range(0..=50));
            }
        });
    }
    // Switches on their label's row; help in the tooltips (right/strips/datatable).
    switch_line(ui, "Paginated", false, &mut t.paginated).on_hover_text("Whether this table is paginated. Despite the name, this table works for non-paginated use cases as well.");
    switch_line(ui, "Selectable", false, &mut t.selectable).on_hover_text("Whether rows are selectable via a checkbox.");
    if t.selectable { switch_line(ui, "Rebuild Page on Select", false, &mut t.rebuild_on_select).on_hover_text("Whether to rebuild the page when a row is selected."); }
    switch_line(ui, "Hide Paginator", false, &mut t.hide_paginator).on_hover_text("Whether to hide the pagination widget at the bottom.");
    switch_line(ui, "Show First And Last Buttons", false, &mut t.show_first_last).on_hover_text("Whether to also show first and last page buttons alongside the previous and next buttons.");
    if columns != headers {
        ctx.columns = Some(columns);
    }
}

/// Table Width | Table Height and Min Width, each PX | % (spec "<key>_unit", exported as a share of the screen) and
/// ∞; Header Row Height | Data Row Height; Column Spacing on half the width.
fn layout(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let p = &mut *ctx.props;
    let (t, spec) = (&mut p.data_table, &mut p.spec);
    let unit = |spec: &std::collections::BTreeMap<String, String>, key: &str| spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%");
    let (mut pa, mut pb, mut pm) = (unit(spec, "table_width"), unit(spec, "table_height"), unit(spec, "min_width"));
    ui.columns(2, |cols| {
        size_cell(&mut cols[0], ("dt-w", id), "Table Width", &mut t.table_width, &mut pa, |_| {});
        size_cell(&mut cols[1], ("dt-h", id), "Table Height", &mut t.table_height, &mut pb, |_| {});
    });
    ui.scope(|ui| size_cell(ui, ("dt-min", id), "Min Width", &mut t.min_width, &mut pm, |_| {})).response
        .on_hover_text("The minimum width of the data table. If set and the contents exceed this width, the table will become horizontally scrollable.");
    for (key, on) in [("table_width", pa), ("table_height", pb), ("min_width", pm)] {
        if on { spec.insert(format!("{key}_unit"), "%".into()); } else { spec.remove(&format!("{key}_unit")); }
    }
    ui.columns(2, |cols| {
        row(&mut cols[0], "Header Row Height", |ui| { value_box(ui, ("dt-hrh", id), &mut t.heading_row_height); });
        row(&mut cols[1], "Data Row Height", |ui| { value_box(ui, ("dt-drh", id), &mut t.data_row_height); });
    });
    ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| { row(ui, "Column Spacing", |ui| { value_box(ui, ("dt-cs", id), &mut t.column_spacing); }); });
}

/// The row colours, Border Radius (one value for every corner), then the dividers: their switches, the colour and
/// thickness of each kind while it is on.
fn style(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme) = (ctx.id, ctx.theme);
    let t = &mut ctx.props.data_table;
    ui.columns(2, |cols| {
        row(&mut cols[0], "Header Row Color", |ui| color_chip(ui, ("dt-head", id), &mut t.heading_row_color, theme, ColorRef::None));
        row(&mut cols[1], "Row Color", |ui| color_chip(ui, ("dt-row", id), &mut t.row_color, theme, ColorRef::None));
    });
    ui.columns(2, |cols| {
        cols[0].scope(|ui| row(ui, "Alternate Row Color", |ui| color_chip(ui, ("dt-alt", id), &mut t.alternate_row_color, theme, ColorRef::None))).response.on_hover_text("If set, the rows will alternate colors.");
        cols[1].scope(|ui| row(ui, "Sort Icon Color", |ui| color_chip(ui, ("dt-sort", id), &mut t.sort_icon_color, theme, ColorRef::None))).response.on_hover_text("The color of the sort icon for any columns that are sortable.");
    });
    let mut radius = Some([t.border_radius; 4]);
    corner_radius_editor(ui, ("dt-radius", id), &mut radius);
    t.border_radius = radius.map(|r| r[0]).unwrap_or(0.0);
    switch_line(ui, "Add Horizontal Dividers", false, &mut t.add_horizontal_dividers);
    if t.add_horizontal_dividers {
        ui.columns(2, |cols| {
            row(&mut cols[0], "Color", |ui| color_chip(ui, ("dt-hdiv", id), &mut t.horizontal_divider_color, theme, ColorRef::None));
            row(&mut cols[1], "Thickness", |ui| { value_box(ui, ("dt-hth", id), &mut t.horizontal_divider_thickness); });
        });
    }
    switch_line(ui, "Add Bottom Horizontal Divider", false, &mut t.add_bottom_divider).on_hover_text("Whether to also add the horizontal divider below the last row.");
    switch_line(ui, "Hide Default Dividers", false, &mut t.hide_default_dividers).on_hover_text("Whether to hide the default dividers typically present in the data table.");
    switch_line(ui, "Add Vertical Dividers", false, &mut t.add_vertical_dividers);
    if t.add_vertical_dividers {
        ui.columns(2, |cols| {
            row(&mut cols[0], "Color", |ui| color_chip(ui, ("dt-vdiv", id), &mut t.vertical_divider_color, theme, ColorRef::None));
            row(&mut cols[1], "Thickness", |ui| { value_box(ui, ("dt-vth", id), &mut t.vertical_divider_thickness); });
        });
    }
}

/// The checkbox colours, each a colour field.
fn checkbox_colors(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme) = (ctx.id, ctx.theme);
    let t = &mut ctx.props.data_table;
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
        toggle(ui, &mut p.sortable).on_hover_text("Whether this column is sortable. If so, it will display a sort icon next to it.\nNOTE: You must handle sorting on your own by using the \"On Sort Changed\" action on the data table. This will not be taken care of automatically.");
    });
}

/// The whole properties panel of a header: the registry's sections.
pub fn header_panel(app: &mut FlowApp, ui: &mut Ui) {
    let theme = app.project.theme.clone();
    let q = app.prop_query.clone();
    let Some(n) = app.selected_node_mut() else { return };
    let mut bindings = n.props.bindings.clone();
    let mut ctx = PanelCtx { kind: Kind::DataTableHeader, id: n.id, props: &mut n.props, theme: &theme, bindings: &mut bindings, choices: &[], assets: &[], custom_icons: &[],
        spacing_tokens: &[], fields: &mut n.inspector.widget_fields, children: &n.children, media_directory: std::path::Path::new(""), imported: None, undone: false,
        testing_key: &mut n.inspector.testing_key, query: &q, components: &[], paginated: false, index_host: None, name: "", columns: None, select_parent: false, vars: &[],
        custom_code: &[], component_definitions: &[], component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None };
    super::panel::draw(ui, HEADER.panel, &mut ctx);
    super::panel::draw_sections(ui, &q, HEADER.sections, &mut ctx);
}

/// The DataTable's section: its column labels, then Rows ⚙ (a slider).
static DATA_TABLE_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(columns_and_rows))];

fn columns_and_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    ui.label(RichText::new("Columns").color(MUTED).size(12.0));
    crate::right::options_editor(ui, &mut p.options);
    crate::bindings::row(ui, "Rows", ctx.kind, ctx.id, ctx.bindings, ctx.choices, |ui| {
        ui.add(egui::Slider::new(&mut p.columns, 1..=12));
    });
}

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
        v.push((2, "Data Table must have at least 1 header.".into()));
    }
    if !n.inspector.dynamic.as_ref().is_some_and(|d| d.value.is_some()) {
        v.push((2, "Data Table rows must be generated dynamically.".into()));
    }
    if headers.len() != cells.len() {
        v.push((2, "Column headers and data are not properly set in Data Table.".into()));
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
    let t: &DataTableSettings = &p.data_table;
    let (headers, cells) = crate::model::data_table_parts(n);
    let rows = t.num_rows.unwrap_or(t.builder_rows).max(1);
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
    let alternate = if t.alternate_row_color == ColorRef::None { color(&t.row_color) } else { color(&t.alternate_row_color) };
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
        .arg("color", format!("MaterialStateProperty.all({index} % 2 == 0 ? {} : {alternate},)", color(&t.row_color)))
        .arg("selected", "selected")
        .arg("onSelectChanged", if t.rebuild_on_select { "onSelectChanged != null ? (val) { onSelectChanged(val); safeSetState(() {}); } : null" } else { "onSelectChanged" })
        .arg_block(cells_block);
    let size = |key: &str, axis: &str, v: f32| {
        // ∞ fills whatever the unit (the PX | % switch stays on % with ∞).
        if v.is_infinite() { "double.infinity".into() } else if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).{axis} * {:.4}", v / 100.0) } else { format!("{v:.1}") }
    };
    let sortable = headers.iter().any(|h| h.props.sortable);
    Call::new("FlutterFlowDataTable<dynamic>")
        .arg("controller", format!("_ffDataTableControllers['{}'] ??= FlutterFlowDataTableController<dynamic>()", n.id))
        .arg("data", data)
        .arg_if(t.num_rows.is_some(), "numRows", || t.num_rows.unwrap_or_default().to_string())
        .arg_block(columns_builder)
        .arg_call("dataRowBuilder", data_row)
        .arg("paginated", t.paginated.to_string())
        .arg("selectable", t.selectable.to_string())
        .arg("hidePaginator", t.hide_paginator.to_string())
        .arg("showFirstLastButtons", t.show_first_last.to_string())
        .arg_if(t.table_width.is_some(), "width", || size("table_width", "width", t.table_width.unwrap_or_default()))
        .arg_if(t.table_height.is_some(), "height", || size("table_height", "height", t.table_height.unwrap_or_default()))
        .arg_if(t.min_width.is_some(), "minWidth", || size("min_width", "width", t.min_width.unwrap_or_default()))
        .arg("headingRowHeight", format!("{:.1}", t.heading_row_height))
        .arg("dataRowHeight", format!("{:.1}", t.data_row_height))
        .arg("columnSpacing", format!("{:.1}", t.column_spacing))
        .arg("headingRowColor", optional(&t.heading_row_color))
        // round20/code/DataTable.dart: the sort icon, vertical divider and checkbox colours are left out of a new
        // table (no sortable column, no vertical divider, not selectable).
        .arg_if(sortable, "sortIconColor", || optional(&t.sort_icon_color))
        .arg("borderRadius", format!("BorderRadius.circular({:.1})", t.border_radius))
        .arg("addHorizontalDivider", t.add_horizontal_dividers.to_string())
        .arg("addTopAndBottomDivider", t.add_bottom_divider.to_string())
        .arg("hideDefaultHorizontalDivider", t.hide_default_dividers.to_string())
        .arg("horizontalDividerColor", optional(&t.horizontal_divider_color))
        .arg("horizontalDividerThickness", format!("{:.1}", t.horizontal_divider_thickness))
        .arg("addVerticalDivider", t.add_vertical_dividers.to_string())
        .arg_if(t.add_vertical_dividers, "verticalDividerColor", || optional(&t.vertical_divider_color))
        .arg_if(t.add_vertical_dividers, "verticalDividerThickness", || format!("{:.1}", t.vertical_divider_thickness))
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
        .arg_if(hp.sortable, "onSort", || "onSortChanged".into())
}

/// `DataTable(`: a DataColumn per label, then List.generate of the row count (at least 1, or its variable) sample
/// rows. Without any column (DataTable asserts some) the table is an empty `const SizedBox()`.
pub fn data_table_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    if p.options.is_empty() {
        return Call::new("const SizedBox").one_line();
    }
    let cols: Vec<String> = p.options.iter().map(|c| format!("DataColumn(label: Text({}))", g.text(c))).collect();
    Call::new("DataTable")
        .arg("columns", format!("[{}]", cols.join(", ")))
        .arg("rows", format!("List.generate({}, (i) => DataRow(cells: List.generate({}, (j) => DataCell(Text(j == 0 ? 'Row ${{i + 1}}' : 'Value $j')))))", g.integer(p, "columns", p.columns.max(1)), p.options.len()))
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `FlutterFlowDataTable`
/// (flutter_flow_data_table.dart:166-232) is `ClipRRect › SizedBox(width:, height:) › PaginatedDataTable2`, which
/// fills its room (data_table_2 2.5.10, paginated_data_table_2.dart:935-981: a `Column(stretch, max)` with a tight
/// `Flexible`; an unbounded height is a constraint error, as in the app). The table is reserved (its headers and
/// cells drawn by the old renderer inside it).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::{compose, prim::LeafRule, reserved, tree::Paint};
    let p = &n.props;
    let t = &p.data_table;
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
    let table = reserved::sized(cx, n, w, h, LeafRule::Biggest);
    compose::proxy(&mut cx.tree, Paint::Clip { radius: None, oval: false }, Some(table), "ClipRRect")
}

/// A DataTableHeader: the widget it holds (its column's label), or nothing (`const SizedBox()`).
pub fn build_header(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    crate::layout::reserved::one_child(cx, n)
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `const SizedBox` without columns; else
/// Material's `DataTable`: a heading row of 56 and a row of 48 per data row (`dataRowMinHeight`, Material 3), as wide
/// as its columns' texts (the old renderer's measure) within the constraints. Reserved.
pub fn build_table(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::{compose, reserved};
    let p = &n.props;
    if p.options.is_empty() {
        return compose::sized_box(&mut cx.tree, None, None, None);
    }
    let height = 56.0 + 48.0 * p.columns.max(1) as f64;
    let table = reserved::measured(cx, n);
    compose::sized_box(&mut cx.tree, None, Some(height), Some(table))
}

#[cfg(test)]
mod tests {
    use crate::model::{ColorRef, Kind, Node, Project, SizeMode};
    use serde_json::{json, Value};

    #[test]
    fn the_schemas_tell_every_prop() {
        let schema = crate::widgets::schema(Kind::PaginatedDataTable).unwrap();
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
        let schema = crate::widgets::schema(Kind::DataTableHeader).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::HEADER.props.len());
        assert_eq!((&props["widthMode"]["default"], &props["fixedWidth"]["default"], &props["sortable"]["default"]), (&json!("auto"), &json!(100.0), &json!(false)));
        assert_eq!(props["widthMode"]["choices"], json!(["auto", "fixed", "fill"]));
        let schema = crate::widgets::schema(Kind::DataTable).unwrap();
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
        let t = &p.pages[0].root.find(id).unwrap().props.data_table;
        assert_eq!((t.num_rows, t.selectable, t.table_width, t.table_height, t.min_width), (Some(12), true, Some(50.0), Some(300.0), Some(f32::INFINITY)));
        assert_eq!((t.alternate_row_color.clone(), t.checkbox_check.clone()), (ColorRef::None, ColorRef::theme("Primary")));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        for line in ["data: List.generate(12, (index) => index),", "paginated: false,", "selectable: true,", "hidePaginator: true,", "showFirstLastButtons: true,",
            "width: MediaQuery.sizeOf(context).width * 0.5000,", "height: 300.0,", "minWidth: double.infinity,", "headingRowHeight: 64.0,", "dataRowHeight: 40.5,",
            "columnSpacing: 12.0,", "headingRowColor: Color(0xFF123456),", "borderRadius: BorderRadius.circular(0.0),", "addHorizontalDivider: false,",
            "addTopAndBottomDivider: true,", "hideDefaultHorizontalDivider: false,", "verticalDividerColor: FlutterFlowTheme.of(context).alternate,",
            "verticalDividerThickness: 2.0,", "checkboxCheckColor: FlutterFlowTheme.of(context).primary,", "checkboxUnselectedFillColor: null,",
            "onSelectChanged: onSelectChanged != null ? (val) { onSelectChanged(val); safeSetState(() {}); } : null,",
            "color: MaterialStateProperty.all(index % 2 == 0 ? FlutterFlowTheme.of(context).primaryBackground : FlutterFlowTheme.of(context).primaryBackground,),"] {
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
        assert_eq!((n.props.data_table.table_width, n.props.data_table.table_height), (None, Some(200.0)));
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
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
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
        assert_eq!((h.props.width_mode, h.props.width, h.props.sortable), (SizeMode::Fixed, 120.5, true));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("fixedWidth: 120.5,\n") && code.contains("onSort: onSortChanged,\n") && code.contains("sortIconColor: FlutterFlowTheme.of(context).primary,"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(header).unwrap());
        assert_eq!((&view["props"]["widthMode"], &view["props"]["fixedWidth"], &view["props"]["sortable"]), (&json!("fixed"), &json!(120.5), &json!(true)));
        set(&mut p, header, json!({ "widthMode": "auto" })).unwrap();
        assert!(!crate::codegen::page_file(&p, &p.pages[0]).text.contains("fixedWidth:"));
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
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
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
        bound.props.options = vec!["Id".into()];
        bind(&mut bound, "columns");
        let mut empty = Node::new(Kind::DataTable);
        empty.props.options.clear();
        p.pages[0].root.children = vec![bound, empty];
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("rows: List.generate((FFAppState().count).toInt(), (i) => DataRow(cells: List.generate(1,"), "{code}");
        assert!(!code.contains("columns: []") && code.contains("const SizedBox(),"), "{code}");
    }

    /// Number of Rows is FlutterFlowDataTable's numRows; columns from a variable without any cell still give each
    /// row as many cells as headers.
    #[test]
    fn a_paginated_table_writes_num_rows_and_a_cell_per_column() {
        let mut p = Project::blank("Tables");
        p.app_state.push(crate::model::Variable::new("count", crate::model::VarType::Integer, "3"));
        let mut table = Node::new(Kind::PaginatedDataTable);
        table.props.data_table.num_rows = Some(40);
        table.children.retain(|c| c.kind == Kind::DataTableHeader);
        let headers = table.children.len();
        bind(&mut table, "num_columns");
        p.pages[0].root.children.push(table);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("numRows: 40,\n"), "{code}");
        assert!(!code.contains("cells: [].map") && code.matches("const SizedBox(),").count() >= headers, "{code}");
    }
}
