use crate::export::codegen::{Gen, color};
use crate::core::dart::Call;
use crate::core::model::{ColorRef, DataTableSettings, Kind, Node, SizeMode, WidgetProps};
use serde_json::{Value, json};
use super::{PropSpec, PropType, WidgetSpec, color_from, color_value, from};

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
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9ab}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_paginated_data_table_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
    p.flex = 1;
}

fn new_paginated_data_table_children() -> Vec<crate::core::model::Node> {
    #[allow(unused_imports)]
    use crate::core::model::*;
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
    icon: super::WidgetIcon::new("material", '\u{e047}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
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
    icon: super::WidgetIcon::new("material", '\u{e047}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_data_table_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
    *p.options_mut() = vec!["Name".into(), "Role".into(), "Status".into()];
    *p.columns_mut() = 3;
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.radius_mut() = 8.0;
}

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

macro_rules! table_color {
    ($name:literal, $label:literal, $field:ident, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: None, fields: &[concat!("data_table.", stringify!($field))],
            get: |p| color_value(&p.data_table().$field), set: |p, v| { p.data_table_mut().$field = color_from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

macro_rules! table_value {
    ($name:literal, $label:literal, $ty:expr, $optional:literal, $field:ident, $help:literal) => {
        PropSpec { name: $name, label: $label, ty: $ty, optional: $optional, help: $help, binding: None, fields: &[concat!("data_table.", stringify!($field))],
            get: |p| json!(p.data_table().$field), set: |p, v| { p.data_table_mut().$field = from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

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
    table_value!("selectableRows", "Selectable", PropType::Bool, false, selectable, "whether rows are selectable with a checkbox («data_table»'s selectable)"),
    table_value!("rebuildOnSelect", "Rebuild Page on Select", PropType::Bool, false, rebuild_on_select, "rebuild the page when a row is selected (the panel shows it while selectableRows is on)"),
    table_value!("hidePaginator", "Hide Paginator", PropType::Bool, false, hide_paginator, "hide the pagination widget at the bottom"),
    table_value!("showFirstLastButtons", "Show First And Last Buttons", PropType::Bool, false, show_first_last, "also show the first and last page buttons"),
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
    PropSpec { name: "fixedWidth", label: "Width", ty: PropType::Number, optional: false,
        help: "the column's width (DataColumn2's fixedWidth), written while widthMode is fixed; the panel sets 100 when Width is ticked on a header without one", binding: None,
        fields: &["width"], get: |p| json!(p.width), set: |p, v| { p.width = from("fixedWidth", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "sortable", label: "Sortable", ty: PropType::Bool, optional: false,
        help: "a sort button on the column (onSort: onSortChanged); the sorting itself is left to the app", binding: None, fields: &["sortable"],
        get: |p| json!(p.sortable()), set: |p, v| { *p.sortable_mut() = from("sortable", v)?; Ok(()) }, ff: None, dart: None },
];

static DATA_TABLE_PROPS: [PropSpec; 2] = [
    PropSpec { name: "columnLabels", label: "Columns", ty: PropType::Object, optional: false, help: "the columns' labels, a list of texts", binding: None, fields: &["options"],
        get: |p| json!(p.options()), set: |p, v| { *p.options_mut() = from("columnLabels", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "rowCount", label: "Rows", ty: PropType::Integer, optional: false,
        help: "the number of sample rows (at least 1 written); from a variable with the binding \"columns\"", binding: Some("columns"), fields: &["columns"],
        get: |p| json!(p.columns()), set: |p, v| { *p.columns_mut() = from("rowCount", v)?; Ok(()) }, ff: None, dart: None },
];

pub const KEYS: [&str; 21] = ["num_columns", "num_rows", "hide_paginator", "show_first_last", "table_width", "table_height", "min_width", "heading_row_height",
    "data_row_height", "column_spacing", "heading_row_color", "row_color", "alternate_row_color", "sort_icon_color", "add_horizontal_dividers",
    "horizontal_divider_color", "horizontal_divider_thickness", "add_bottom_divider", "hide_default_dividers", "add_vertical_dividers", "radius"];

pub const ISSUES: [&str; 3] = ["Data Table must have at least 1 header.", "Data Table rows must be generated dynamically.", "Column headers and data are not properly set in Data Table."];

pub fn issues(n: &Node) -> Vec<(u8, String)> {
    let mut v = vec![];
    if n.kind != Kind::PaginatedDataTable {
        return v;
    }
    let (headers, cells) = crate::core::model::data_table_parts(n);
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

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let t: &DataTableSettings = p.data_table();
    let (headers, cells) = crate::core::model::data_table_parts(n);
    let rows = t.num_rows.unwrap_or(t.builder_rows).max(1);
    let project = g.project;
    let bound = |key: &str| crate::core::bindings::dart_value(project, p, key);
    let colour = |key: &str, c: &ColorRef| match bound(key) { Some(v) => v, None if *c == ColorRef::None => "null".to_string(), None => color(c) };
    let flag = |key: &str, v: bool| bound(key).unwrap_or_else(|| v.to_string());
    let number = |key: &str, v: f32| bound(key).map(|v| format!("({v}).toDouble()")).unwrap_or_else(|| format!("{v:.1}"));
    let optional = |c: &ColorRef| if *c == ColorRef::None { "null".to_string() } else { color(c) };
    let generated = g.dynamic_items(n);
    let (item, index) = match &generated {
        Some((_, variable)) => (variable.clone(), format!("{variable}Index")),
        None => ("item".to_string(), "index".to_string()),
    };
    let data = match &generated {
        Some((list, _)) => list.clone(),
        None => format!("List.generate({rows}, (index) => index)"),
    };
    let dynamic_columns = crate::core::model::data_table_columns_dynamic(n) && !headers.is_empty() && !cells.is_empty();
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
        if v.is_infinite() { "double.infinity".into() } else if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).{axis} * {:.4}", v / 100.0) } else { format!("{v:.1}") }
    };
    let sortable = headers.iter().any(|h| h.props.sortable());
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

pub(crate) fn column(g: &mut Gen, header: &Node, ind: usize, prefix: &str) -> Call {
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

pub(crate) fn data_table_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    if p.options().is_empty() {
        return Call::new("const SizedBox").one_line();
    }
    let cols: Vec<String> = p.options().iter().map(|c| format!("DataColumn(label: Text({}))", g.text(c))).collect();
    Call::new("DataTable")
        .arg("columns", format!("[{}]", cols.join(", ")))
        .arg("rows", format!("List.generate({}, (i) => DataRow(cells: List.generate({}, (j) => DataCell(Text(j == 0 ? 'Row ${{i + 1}}' : 'Value $j')))))", g.integer(p, "columns", p.columns().max(1)), p.options().len()))
}

pub(crate) type Side = Option<(f64, u32)>;

#[derive(Clone, Copy, Default)]
pub(crate) struct TableBorder {
    pub(crate) top: Side,
    pub(crate) right: Side,
    pub(crate) bottom: Side,
    pub(crate) left: Side,
    pub(crate) horizontal_inside: Side,
    pub(crate) vertical_inside: Side,
}

pub(crate) const OUTLINE_VARIANT: u32 = 0xFFCA_C4D0;

pub(crate) const M3_PRIMARY: u32 = 0xFF67_50A4;

pub(crate) const M3_ON_PRIMARY: u32 = 0xFFFF_FFFF;

pub(crate) fn fast_out_slow_in(t: f64) -> f64 {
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

#[derive(Clone, Copy, Default)]
pub(crate) struct CheckboxColors {
    pub(crate) selected_fill: Option<u32>,
    pub(crate) unselected_fill: Option<u32>,
    pub(crate) selected_border: u32,
    pub(crate) unselected_border: u32,
    pub(crate) check: Option<u32>,
}

pub(crate) struct Table2Widths {
    pub(crate) out: std::rc::Rc<std::cell::RefCell<Vec<f64>>>,
    pub(crate) fixed: Vec<Option<f64>>,
    pub(crate) checkbox: f64,
    pub(crate) margin: f64,
    pub(crate) min_width: Option<f64>,
}

pub fn default_table_header(index: usize) -> Node {
    let label = Node::new(Kind::Text).with(|p| {
        *p.text_mut() = format!("Edit Header {}", index + 1);
        *p.style_mut() = "Label Large".into();
        *p.color_mut() = ColorRef::theme(crate::core::model::Theme::style_default_color("Label Large"));
    });
    Node::new(Kind::DataTableHeader).kids(vec![label])
}

pub fn default_table_cell(index: usize) -> Node {
    Node::new(Kind::Text).with(|p| {
        *p.text_mut() = format!("Edit Column {}", index + 1);
        *p.style_mut() = "Body Medium".into();
        *p.color_mut() = ColorRef::None;
    })
}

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

pub fn upgrade_data_tables(project: &mut crate::core::model::Project) {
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
