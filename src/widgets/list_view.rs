//! ListView in the widget registry (PLAN_MIGRATION.md, phase 4, family 4): items along an axis, separated by spacing
//! or by a component, with the list's padding at its ends (FFListViewClass.internalPropertyEditors 0xd62f48,
//! ListViewCodeGen.internalGenerateCode 0x45b400). Its children may be generated from a list (crate::inspector's
//! Generate Dynamic Children); a generated list can be reorderable (ReorderableListView.builder, On Reorder), or a
//! ScrollablePositionedList when Scroll To Index moves it or a binding reads its visible items. Start at End jumps once
//! to its end; On Scrolled To End / Start and On Scroll Direction Changed, and bindings on its scroll values (Widget
//! State, crate::variable_sources), wrap it in scroll listeners. The backend query around a list (BackendQuery,
//! infinite scroll) is a wrapper of `Gen::node_inner`, as for every widget.
//!
//! Axis, Shrink Wrap, Primary, Reverse and Scroll Physics aren't props: they are the Additional Properties fields
//! "scrollDirection", "shrinkWrap", "primary", "reverse" and "physics" of the widget's inspector (`ADVANCED`, which
//! GridView shares), drawn in its panel and written into the code by `inspector::apply_advanced`, as Main Axis Size
//! is for a Column. Items Spacing, Apply to Start & End and Start / End Spacing are Row's and Column's
//! (crate::widgets::flex: the same stored fields, props and rows).

use super::panel::{Editor, PanelCtx, Row, Section};
use super::{choice_from, choice_value, from, PropSpec, PropType, WidgetSpec};
use crate::app::MUTED;
use crate::codegen::{dart_str, esc, scroll_controller, Gen};
use crate::dart::Call;
use crate::model::{DragHandle, Kind, Node, Project, SeparatorType, Trigger, VarType};
use crate::right::{dropdown, field_choice, field_switch, optional_box, optional_number, switch_line};
use egui::{RichText, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ListView,
    label: "ListView",
    new: new_props,
    children: Vec::new,
    dropped: super::list_view::palette_defaults,
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Items along an axis, separated by spacing or by a component; its children may be generated from a list (then reorderable, or scrolled to an index). Axis, Shrink Wrap, Primary, Reverse and Scroll Physics are the Additional Properties fields scrollDirection (vertical / horizontal), shrinkWrap, primary, reverse and physics (a ScrollPhysics class or Default).",
    props: &PROPS,
    rules: super::rules::multi_child,
    panel: &PANEL,
    sections: &[],
    build: Some(lower),
    icon: super::WidgetIcon::new("material", '\u{f8b6}'),
    value: None,
    triggers: &[crate::model::Trigger::OnTap, crate::model::Trigger::OnDoubleTap, crate::model::Trigger::OnLongPress, crate::model::Trigger::OnReorder, crate::model::Trigger::OnScrolledToEnd, crate::model::Trigger::OnScrolledToStart, crate::model::Trigger::OnScrollDirectionChanged],
    advanced: &super::list_view::ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    *p.spacing_mut() = 8.0;
}

const SEPARATORS: [(SeparatorType, &str); 2] = [(SeparatorType::Spacing, "spacing"), (SeparatorType::Component, "component")];
const SEPARATOR_NAMES: &[&str] = &["spacing", "component"];
const DRAG_HANDLES: [(DragHandle, &str); 3] = [(DragHandle::Default, "default"), (DragHandle::EntireItem, "entireItem"), (DragHandle::Custom, "custom")];
const DRAG_HANDLE_NAMES: &[&str] = &["default", "entireItem", "custom"];
/// Widget Type of the Empty List Widget as stored (the panel's label) and as the agent names it; "" is Component.
const EMPTY_TYPES: &[(&str, &str)] = &[("Component", "component"), ("Image", "image")];
const EMPTY_TYPE_NAMES: &[&str] = &["component", "image"];

/// A value of `table` from its name.
fn named<T: Copy>(prop: &str, table: &[(T, &str)], v: Value) -> Result<T, String> {
    let s: String = from(prop, v)?;
    table.iter().find(|(_, name)| *name == s).map(|(value, _)| *value)
        .ok_or_else(|| format!("\"{prop}\" is one of {}", table.iter().map(|(_, n)| *n).collect::<Vec<_>>().join(", ")))
}

fn name_of<T: PartialEq>(table: &[(T, &'static str)], value: T) -> &'static str {
    table.iter().find(|(v, _)| *v == value).map_or(table[0].1, |(_, name)| *name)
}

/// A component chosen by its id, as the agent reads it: null for none (0).
fn component_value(id: u64) -> Value {
    if id == 0 { Value::Null } else { json!(id) }
}

fn set_component(name: &str, v: Value) -> Result<u64, String> {
    Ok(from::<Option<u64>>(name, v)?.unwrap_or(0))
}

static PROPS: [PropSpec; 20] = [
    PropSpec { name: "separatorType", label: "List Separator Type", ty: PropType::Choice(SEPARATOR_NAMES), optional: false,
        help: "what separates the items: the spacing, or separatorComponent; a reorderable list has none", binding: None, fields: &["list_view.separator"],
        get: |p| json!(name_of(&SEPARATORS, p.list_view().separator)), set: |p, v| { p.list_view_mut().separator = named("separatorType", &SEPARATORS, v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "separatorComponent", label: "Component Name", ty: PropType::Integer, optional: true,
        help: "the id of the component between two items, while separatorType is component; null for none", binding: None, fields: &["list_view.separator_component"],
        get: |p| component_value(p.list_view().separator_component), set: |p, v| { p.list_view_mut().separator_component = set_component("separatorComponent", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "separatorWidth", label: "Width", ty: PropType::Number, optional: true,
        help: "the separator component's width; null for its own", binding: Some("separator_width"), fields: &["list_view.separator_width"],
        get: |p| json!(p.list_view().separator_width), set: |p, v| { p.list_view_mut().separator_width = from("separatorWidth", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "separatorHeight", label: "Height", ty: PropType::Number, optional: true,
        help: "the separator component's height; null for its own", binding: Some("separator_height"), fields: &["list_view.separator_height"],
        get: |p| json!(p.list_view().separator_height), set: |p, v| { p.list_view_mut().separator_height = from("separatorHeight", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { help: "the space between two items (a SizedBox along the axis) while separatorType is spacing", ..super::flex::SPACING }.with_ff("listView.listSpacing.spacingValue"),
    PropSpec { help: "the spacing as the list's padding before the first item and after the last too (not with a component separator)", ..super::flex::APPLY_TO_START_END }.with_ff("listView.listSpacing.applyStartEndSpace"),
    PropSpec { help: "the list's padding before the first item, while applyToStartEnd is off; null for none", ..super::flex::START_SPACING }.with_ff("listView.listSpacing.startSpacingValue"),
    PropSpec { help: "the list's padding after the last item, while applyToStartEnd is off; null for none", ..super::flex::END_SPACING }.with_ff("listView.listSpacing.endSpacingValue"),
    PropSpec { name: "startAtEnd", label: "Start at End", ty: PropType::Bool, optional: false,
        help: "opens scrolled to its end (one jump once built), the items in their order; not on an infinite-scroll list nor on a Scroll To Index target", binding: None,
        fields: &["list_view.start_at_end"], get: |p| json!(p.list_view().start_at_end), set: |p, v| { p.list_view_mut().start_at_end = from("startAtEnd", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "reorderable", label: "Reorderable", ty: PropType::Bool, optional: false,
        help: "items reordered by dragging (ReorderableListView.builder), its On Reorder actions reading Old / New Index; needs generated children, not with infinite scroll", binding: None,
        fields: &["list_view.reorderable"], get: |p| json!(p.list_view().reorderable), set: |p, v| { p.list_view_mut().reorderable = from("reorderable", v)?; Ok(()) }, ff: Some("listView.reorderable"), dart: None },
    PropSpec { name: "dragHandle", label: "Drag Handle", ty: PropType::Choice(DRAG_HANDLE_NAMES), optional: false,
        help: "how a reorderable item is grabbed: default (Flutter's drag handles), entireItem (anywhere on it), custom (dragHandleComponent at its end)", binding: None,
        fields: &["list_view.drag_handle"], get: |p| json!(name_of(&DRAG_HANDLES, p.list_view().drag_handle)), set: |p, v| { p.list_view_mut().drag_handle = named("dragHandle", &DRAG_HANDLES, v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "dragHandleComponent", label: "Component Name", ty: PropType::Integer, optional: true,
        help: "the id of the component used as the drag handle, while dragHandle is custom; null for none", binding: None, fields: &["list_view.drag_component"],
        get: |p| component_value(p.list_view().drag_component), set: |p, v| { p.list_view_mut().drag_component = set_component("dragHandleComponent", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "showEmptyListWidget", label: "Show Empty List Widget", ty: PropType::Bool, optional: false,
        help: "a generated list shows emptyListWidgetType while its list is empty", binding: None, fields: &["list_view.show_empty"],
        get: |p| json!(p.list_view().show_empty), set: |p, v| { p.list_view_mut().show_empty = from("showEmptyListWidget", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "emptyListWidgetType", label: "Widget Type", ty: PropType::Choice(EMPTY_TYPE_NAMES), optional: true,
        help: "the Empty List Widget: emptyListComponent or emptyListImage; null is component", binding: None, fields: &["list_view.empty_kind"],
        get: |p| if p.list_view().empty_kind.is_empty() { Value::Null } else { choice_value(EMPTY_TYPES, &p.list_view().empty_kind) },
        set: |p, v| { p.list_view_mut().empty_kind = if v.is_null() { String::new() } else { choice_from("emptyListWidgetType", EMPTY_TYPES, v)? }; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "emptyListComponent", label: "Select Component", ty: PropType::Integer, optional: true,
        help: "the id of the component shown while the list is empty; null for none", binding: None, fields: &["list_view.empty_component"],
        get: |p| component_value(p.list_view().empty_component), set: |p, v| { p.list_view_mut().empty_component = set_component("emptyListComponent", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "emptyListImage", label: "Image Path", ty: PropType::Text, optional: false,
        help: "the image shown while the list is empty: a URL or an asset path", binding: None, fields: &["list_view.empty_image"],
        get: |p| json!(p.list_view().empty_image), set: |p, v| { p.list_view_mut().empty_image = from("emptyListImage", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "emptyListViewInBuilder", label: "View in UI Builder", ty: PropType::Bool, optional: false,
        help: "the canvas shows the Empty List Widget instead of the items", binding: None, fields: &["list_view.empty_view_in_builder"],
        get: |p| json!(p.list_view().empty_view_in_builder), set: |p, v| { p.list_view_mut().empty_view_in_builder = from("emptyListViewInBuilder", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "emptyListWidth", label: "Width", ty: PropType::Number, optional: true,
        help: "the Empty List Widget's width (a SizedBox); null for its own", binding: None, fields: &["list_view.empty_width"],
        get: |p| json!(p.list_view().empty_width), set: |p, v| { p.list_view_mut().empty_width = from("emptyListWidth", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "emptyListHeight", label: "Height", ty: PropType::Number, optional: true,
        help: "the Empty List Widget's height (a SizedBox); null for its own", binding: None, fields: &["list_view.empty_height"],
        get: |p| json!(p.list_view().empty_height), set: |p, v| { p.list_view_mut().empty_height = from("emptyListHeight", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "emptyListCenter", label: "Center Component", ty: PropType::Bool, optional: false,
        help: "the Empty List Widget in a Center", binding: None, fields: &["list_view.empty_center"],
        get: |p| json!(p.list_view().empty_center), set: |p, v| { p.list_view_mut().empty_center = from("emptyListCenter", v)?; Ok(()) }, ff: None, dart: None },
];

/// The Additional Properties fields of a ListView and a GridView (key, label, type, default, options, how a value is
/// written), drawn in their own sections.
pub const ADVANCED: [super::AdvancedField; 5] = [
    ("scrollDirection", "Axis", VarType::String, "vertical", &["vertical", "horizontal"], "Axis"),
    ("reverse", "Reverse", VarType::Boolean, "false", &[], ""),
    ("shrinkWrap", "Shrink Wrap", VarType::Boolean, "true", &[], ""),
    ("primary", "Primary", VarType::Boolean, "false", &[], ""),
    ("physics", "Scroll Physics", VarType::String, "Default", &["Default", "ClampingScrollPhysics", "BouncingScrollPhysics", "NeverScrollableScrollPhysics", "AlwaysScrollableScrollPhysics"], "constructor"),
];

/// Scroll Physics as the panel offers it (value, label): a ListView's and a GridView's.
const PHYSICS: [(&str, &str); 5] = [("Default", "Default"), ("ClampingScrollPhysics", "Clamping"), ("BouncingScrollPhysics", "Bouncing"), ("NeverScrollableScrollPhysics", "Never Scrollable"), ("AlwaysScrollableScrollPhysics", "Always Scrollable")];

/// The Scroll Physics dropdown on the Additional Properties field "physics" (a ListView's, a GridView's: `salt` is
/// its id).
pub fn physics_choice(ui: &mut Ui, salt: &'static str, id: u64, fields: &mut std::collections::BTreeMap<String, crate::bindings::Input>) {
    field_choice(ui, (salt, id), fields, "physics", "Scroll Physics", "Default", &PHYSICS);
}

/// What `apply_advanced` finds already written for an Additional Properties field of a ListView, which the field's
/// value replaces instead of adding an argument: `primary: false,` and `scrollDirection: Axis.vertical,`.
pub fn written_default(key: &str) -> Option<&'static str> {
    match key {
        "primary" => Some("false"),
        "scrollDirection" => Some("Axis.vertical"),
        _ => None,
    }
}

/// Whether the list's own code (`code`, its items' code inside) is a ScrollablePositionedList: one comes before any
/// ListView. A positioned list among its items doesn't make it one.
fn positioned_code(code: &str) -> bool {
    match (code.find("ScrollablePositionedList."), code.find(Kind::ListView.dart_name())) {
        (Some(positioned), Some(list)) => positioned < list,
        (positioned, _) => positioned.is_some(),
    }
}

/// An Additional Properties field `apply_advanced` leaves out of `code`: Primary in a ScrollablePositionedList, which
/// has no such argument (the list's own, not one among its items).
pub fn advanced_left_out(key: &str, code: &str) -> bool {
    key == "primary" && positioned_code(code)
}

/// The constructor the Additional Properties go into: the ScrollablePositionedList's, else the first ListView.
pub fn constructor(code: &str) -> &'static str {
    if positioned_code(code) { "ScrollablePositionedList." } else { Kind::ListView.dart_name() }
}

/// The ListView Properties section (07-listview): Axis, List Separator Type (Items Spacing ⚙ and Apply to Start & End,
/// or Select Component), Start | End Spacing ⚙, Shrink Wrap, Primary, Reverse, Start at End, Scroll Physics,
/// Reorderable (its Drag Handle); drawn at the original's pixels by crate::layout_props::list_view.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::layout_props::list_view))];

/// What the palette's tile gives a new ListView (07-listview/01-ajout): no Items Spacing, Primary on.
pub fn palette_defaults(node: &mut Node) {
    *node.props.spacing_mut() = 0.0;
    node.inspector.widget_fields.insert("primary".into(), crate::bindings::Input::literal(VarType::Boolean, "true"));
}

/// The Empty List Widget section, after Value Key and before the ListView Properties (right/listview/lv-empty*.png):
/// drawn by right.rs at its place.
pub static EMPTY: [Section; 1] = [Section::Titled("Empty List Widget", "empty list widget component image", &[Row::Editor(Editor::Custom(empty_list_widget))])];

/// Axis: vertical | horizontal, the Additional Properties field "scrollDirection".
fn axis(ui: &mut Ui, ctx: &mut PanelCtx) {
    field_choice(ui, ("list-axis", ctx.id), ctx.fields, "scrollDirection", "Axis", "vertical", &[("vertical", "Vertical"), ("horizontal", "Horizontal")]);
}

/// The project's component `id` by name ("" when there is none).
fn component_name(components: &[(u64, String)], id: u64) -> String {
    components.iter().find(|(cid, _)| *cid == id).map(|(_, name)| name.clone()).unwrap_or_default()
}

/// List Separator Type (disabled on a reorderable list), then its Component Name, Width and Height, whose ⚙ are the
/// separator's ("separator_width", "separator_height"), not the list's size.
fn separator(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (kind, id, choices, components) = (ctx.kind, ctx.id, ctx.choices, ctx.components);
    let bindings = &mut *ctx.bindings;
    let lv = ctx.props.list_view_mut();
    ui.label(RichText::new("List Separator Type").color(MUTED).size(12.5));
    let tip = if lv.reorderable { "Not supported for reorderable lists." } else { "Whether to separate items with fixed spacing or with a custom component." };
    ui.add_enabled_ui(!lv.reorderable, |ui| {
        dropdown(ui, lv.separator.label(), |ui| {
            for kind in SeparatorType::ALL {
                if ui.selectable_value(&mut lv.separator, kind, kind.label()).clicked() { ui.close(); }
            }
        });
    }).response.on_hover_text(tip).on_disabled_hover_text(tip);
    if lv.separator == SeparatorType::Component && !lv.reorderable {
        let current = component_name(components, lv.separator_component);
        crate::bindings::row(ui, "Component Name", kind, id, bindings, choices, |ui| {
            egui::ComboBox::from_id_salt(("separator-component", id)).selected_text(current).show_ui(ui, |ui| {
                for (cid, name) in components {
                    ui.selectable_value(&mut lv.separator_component, *cid, name);
                }
            }).response.on_hover_text("The component that will render as a separator between list items.");
        });
        crate::bindings::row_keyed(ui, "Width", id, "separator_width", VarType::Double, bindings, choices, |ui| optional_number(ui, &mut lv.separator_width, 0.0));
        crate::bindings::row_keyed(ui, "Height", id, "separator_height", VarType::Double, bindings, choices, |ui| optional_number(ui, &mut lv.separator_height, 0.0));
    }
}

/// Shrink Wrap (on unless set), Primary and Reverse: Additional Properties fields.
fn scroll_fields(ui: &mut Ui, ctx: &mut PanelCtx) {
    field_switch(ui, ctx.fields, "shrinkWrap", "Shrink Wrap", true);
    field_switch(ui, ctx.fields, "primary", "Primary", false);
    field_switch(ui, ctx.fields, "reverse", "Reverse", false);
}

/// Start at End, disabled while a Scroll To Index action moves the list (_startAtEndLockedTooltip 0xd64e7c).
fn start_at_end_switch(ui: &mut Ui, ctx: &mut PanelCtx) {
    let start_help = "Opens the list already scrolled to the bottom, keeping the normal item order (first item at the top). Good for a log, a transaction history, or a leaderboard you want to land at the end of.\n\nIt moves the scroll position once, on load — later items do not scroll the list. For a chat, where new messages should push older ones up, use Reverse instead: it flips the order so the newest item sits at the bottom.";
    let start_tip = match ctx.index_host {
        Some(host) => format!("Unavailable: {} is scrolled by index, because of a Scroll To Index action on {host}. Aligning the last item exactly with the bottom of the screen needs the other kind of scrolling, and a list can only use one. Remove that to turn this on.\n\n{start_help}", ctx.name),
        None => start_help.to_string(),
    };
    let lv = ctx.props.list_view_mut();
    ui.add_enabled_ui(ctx.index_host.is_none(), |ui| switch_line(ui, "Start at End", false, &mut lv.start_at_end)).inner.on_hover_text(&start_tip).on_disabled_hover_text(&start_tip);
}

/// Reorderable (disabled on an infinite-scroll list that isn't already), then its Drag Handle and the custom handle's
/// component.
fn reordering(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (kind, id, choices, components, paginated) = (ctx.kind, ctx.id, ctx.choices, ctx.components, ctx.paginated);
    let bindings = &mut *ctx.bindings;
    let lv = ctx.props.list_view_mut();
    let reorder_tip = if paginated { "Cannot enable reordering when infinite scrolling is enabled." } else { "Whether to allow reordering of items in the list.\n\nNote: This will not automatically persist the order of items in the list, but instead lets you define an \"On Reorder\" action to make any necessary changes yourself.\n\nOn Web or Desktop this will add drag handles, but on mobile the reorder is triggered by long pressing an item." };
    ui.add_enabled_ui(!paginated || lv.reorderable, |ui| switch_line(ui, "Reorderable", false, &mut lv.reorderable)).inner.on_hover_text(reorder_tip).on_disabled_hover_text(reorder_tip);
    if !lv.reorderable {
        return;
    }
    crate::bindings::row(ui, "Drag Handle", kind, id, bindings, choices, |ui| {
        egui::ComboBox::from_id_salt(("drag-handle", id)).selected_text(lv.drag_handle.label()).show_ui(ui, |ui| {
            for handle in DragHandle::ALL {
                ui.selectable_value(&mut lv.drag_handle, handle, handle.label());
            }
        }).response.on_hover_text("Controls how items are grabbed for reordering.\n\nDefault: shows a drag handle icon on each item.\nEntire Item: dragging anywhere on the item starts a reorder.\nCustom: use a component as the drag handle.");
    });
    if lv.drag_handle == DragHandle::Custom {
        let current = component_name(components, lv.drag_component);
        crate::bindings::row(ui, "Component Name", kind, id, bindings, choices, |ui| {
            egui::ComboBox::from_id_salt(("drag-component", id)).selected_text(current).show_ui(ui, |ui| {
                for (cid, name) in components {
                    ui.selectable_value(&mut lv.drag_component, *cid, name);
                }
            }).response.on_hover_text("The component to use as the drag handle for reordering.");
        });
    }
}

/// Show Empty List Widget, then Widget Type, View in UI Builder, the image's path or the component, Width | Height and
/// Center.
fn empty_list_widget(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, components) = (ctx.id, ctx.components);
    let lv = ctx.props.list_view_mut();
    switch_line(ui, "Show Empty List Widget", false, &mut lv.show_empty);
    if !lv.show_empty {
        return;
    }
    let image = lv.empty_kind == "Image";
    ui.label(RichText::new("Widget Type").color(MUTED).size(12.5));
    dropdown(ui, if image { "Image" } else { "Component" }, |ui| {
        for kind in ["Image", "Component"] { if ui.selectable_label((kind == "Image") == image, kind).clicked() { lv.empty_kind = kind.into(); ui.close(); } }
    });
    switch_line(ui, "View in UI Builder", false, &mut lv.empty_view_in_builder);
    if image {
        ui.label(RichText::new("Image Path").color(MUTED).size(12.5));
        ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut lv.empty_image).hint_text("https://… or an asset").vertical_align(egui::Align::Center));
    } else {
        ui.label(RichText::new("Select Component").color(MUTED).size(12.5));
        let current = component_name(components, lv.empty_component);
        dropdown(ui, &current, |ui| {
            for (cid, name) in components { if ui.selectable_value(&mut lv.empty_component, *cid, name).clicked() { ui.close(); } }
        });
    }
    ui.columns(2, |cols| {
        cols[0].label(RichText::new("Width").color(MUTED).size(12.5));
        optional_box(&mut cols[0], ("empty-width", id), &mut lv.empty_width);
        cols[1].label(RichText::new("Height").color(MUTED).size(12.5));
        optional_box(&mut cols[1], ("empty-height", id), &mut lv.empty_height);
    });
    switch_line(ui, if image { "Center Image" } else { "Center Component" }, false, &mut lv.empty_center);
}

/// ListViewCodeGen.projectErrorsInternal (0x4df278), in the original's order: infinite scroll with Reorderable or Start
/// at End, Reorderable without generated children, the custom drag handle's component, the optimisation hint of a
/// generated list that shrink-wraps, the separator's component. `project_issues` calls it where these checks always
/// were (after the nested primary scrollables, before the other checks of the widget), so they aren't in `rules`.
pub fn issues(p: &Project, n: &Node) -> Vec<(u8, String)> {
    if n.kind != Kind::ListView {
        return vec![];
    }
    let lv = n.props.list_view();
    let dynamic = n.inspector.dynamic.as_ref().is_some_and(|d| d.value.is_some());
    let paginated = n.inspector.backend.as_ref().is_some_and(|q| q.infinite_scroll);
    let mut v = vec![];
    let mut error = |text: &str| v.push((2, text.to_string()));
    if lv.reorderable && paginated {
        error("Reorderable List View cannot use Infinite Scrolling.");
    }
    if lv.start_at_end && paginated {
        error("Start at End isn't supported on infinite-scrolling lists.");
    }
    if lv.reorderable && !dynamic {
        error("Reorderable List View must have dynamic children.");
    }
    if lv.reorderable && lv.drag_handle == DragHandle::Custom {
        if lv.drag_component == 0 {
            error("Custom drag handle requires a component to be selected.");
        } else if p.component(lv.drag_component).is_none() {
            error("ListView's drag handle is set to a non-existent component.");
        }
    }
    // 0x4dfc24-0x4dfd8c: a generated list that shrink-wraps (Shrink Wrap on, or left unset) gets an optimisation
    // hint (listViewShrinkWrap, class "optimization").
    let shrink_wraps = n.inspector.widget_fields.get("shrinkWrap").map_or(true, |input| input.variable.is_none() && input.value == "true");
    if dynamic && shrink_wraps {
        v.push((0, format!("Go to {}.", n.display_name())));
    }
    if !lv.reorderable && lv.separator == SeparatorType::Component {
        if lv.separator_component == 0 {
            v.push((2, "List View separator requires a component to be selected.".into()));
        } else if p.component(lv.separator_component).is_none() {
            v.push((2, "ListView's separator is set to a non-existent component.".into()));
        }
    }
    v
}

/// How close to an end a finished scroll must stop for On Scrolled To End / Start
/// (_wrapInScrollNotificationListener 0x45d174, pool double PP+0x537c8): 50.0, read in the
/// original's own generated code ("Copy Widget Code", round19/code/ListView-scroll-end.dart).
const SCROLL_EDGE_THRESHOLD: &str = "50.0";

/// How far the scroll offset moves before the page rebuilds with it (0x45d390, pool double
/// PP+0x67f68): 120.0, read in round19/code/ListView-scroll-offset.dart.
const SCROLL_OFFSET_REBUILD_THRESHOLD: &str = "120.0";

/// Whether a tree needs FlutterFlow's built-in scroll direction (ListViewCodeGen
/// .requiredImportsInternal 0x408650): an On Scroll Direction Changed action, or a binding on a
/// list's Scroll Direction (nodeReadsScrollDirectionState 0x304084).
pub fn imports_scroll_direction(root: &Node) -> bool {
    let mut found = uses_scroll_direction_trigger(root);
    root.walk(&mut |n| found |= n.kind == Kind::ListView && crate::variable_sources::root_reads(root, n.id, &["_ScrollDirection_"]));
    found
}

/// Whether a widget tree holds a ListView with an On Scroll Direction Changed action
/// (_hasScrollDirectionChangedAction 0x40892c: the trigger is set, empty or not). Such a list
/// imports package:flutter/rendering.dart and /core/list_scroll_direction.dart
/// (ListViewCodeGen.requiredImportsInternal 0x408650).
pub fn uses_scroll_direction_trigger(root: &Node) -> bool {
    root.any(&|n| n.kind == Kind::ListView && n.flows.iter().any(|f| f.trigger == Trigger::OnScrollDirectionChanged))
}

/// _startsAtEndAsPlainList (0x445d70): a ListView with Start at End, not paginated and not a
/// positioned list, gets the jump to its end (wrapInStartAtEnd 0x45c628).
pub fn starts_at_end_as_plain_list(project: &Project, n: &Node) -> bool {
    n.kind == Kind::ListView
        && n.props.list_view().start_at_end
        && !n.inspector.backend.as_ref().is_some_and(|q| q.infinite_scroll)
        && !crate::actions::uses_positioned_list(project, n)
}

/// The ListView's Primary switch (Additional Properties "primary", off by default).
fn primary(n: &Node) -> bool {
    n.inspector.widget_fields.get("primary").is_some_and(|input| input.variable.is_some() || input.value == "true")
}

/// Whether the list has its own scroll controller: Start at End jumps with it, a Scroll To action moves it.
fn controlled(project: &Project, n: &Node) -> bool {
    starts_at_end_as_plain_list(project, n) || crate::actions::scroll_targets(project).contains(&n.id.to_string())
}

/// The list's padding (0x45bbd4-0x45bd2c): `EdgeInsets.symmetric(<axis>: <spacing>)` with
/// Apply to Start & End and no component separator, else `EdgeInsets.fromLTRB(...)` with
/// Start / End Spacing on the list's axis, or `EdgeInsets.zero` when none is set.
fn padding_code(g: &Gen, n: &Node) -> String {
    let p = &n.props;
    let lv = p.list_view();
    let horizontal = crate::model::list_horizontal(n);
    if lv.apply_to_start_end && crate::model::list_separator_component(g.project, n).is_none() {
        if p.spacing() <= 0.0 && !p.bindings.contains_key("spacing") {
            return "EdgeInsets.zero".into();
        }
        return format!("EdgeInsets.symmetric({}: {:.1})", if horizontal { "horizontal" } else { "vertical" }, g.number(p, "spacing", p.spacing()));
    }
    // A spacing set from a variable (its ⚙) is the variable, as a double (an Integer one too), as Items Spacing.
    let bound = |key: &str| crate::bindings::dart_value(g.project, p, key).map(|v| format!("({v}).toDouble()"));
    let (start_var, end_var) = (bound("start_spacing"), bound("end_spacing"));
    if lv.start_spacing.is_none() && lv.end_spacing.is_none() && start_var.is_none() && end_var.is_none() {
        return "EdgeInsets.zero".into();
    }
    let value = |var: &Option<String>, v: Option<f32>, on: bool| if !on { "0".to_string() } else if let Some(e) = var { e.clone() } else { v.map(|v| format!("{v:.1}")).unwrap_or_else(|| "0".into()) };
    format!("EdgeInsets.fromLTRB({}, {}, {}, {})", value(&start_var, lv.start_spacing, horizontal), value(&start_var, lv.start_spacing, !horizontal), value(&end_var, lv.end_spacing, horizontal), value(&end_var, lv.end_spacing, !horizontal))
}

/// What separates the items (_isSeparated 0x45e0f0): the component, as
/// `SizedBox(width: <w|null>, height: <h|null>, child: <Component>Widget())`, each size maybe its variable
/// (_generateSeparatorComponentCode 0x45e210), else the spacing as `SizedBox(height: …)`
/// (`width:` on a horizontal list); none without spacing. Reorderable lists have none.
fn separator_code(g: &Gen, n: &Node) -> Option<String> {
    let p = &n.props;
    if p.list_view().reorderable {
        return None;
    }
    if let Some(component) = crate::model::list_separator_component(g.project, n) {
        let dimension = |key: &str, v: Option<f32>| match crate::bindings::dart_value(g.project, p, key) {
            Some(var) => format!("({var}).toDouble()"),
            None => v.map(|v| format!("{v:.1}")).unwrap_or_else(|| "null".into()),
        };
        return Some(format!("SizedBox(width: {}, height: {}, child: {}({}))", dimension("separator_width", p.list_view().separator_width), dimension("separator_height", p.list_view().separator_height),
            g.names.component_class(&component.name), super::component_ref::default_args(component)));
    }
    (p.spacing() > 0.0 || p.bindings.contains_key("spacing"))
        .then(|| format!("SizedBox({}: {:.1})", if crate::model::list_horizontal(n) { "width" } else { "height" }, g.number(p, "spacing", p.spacing())))
}

/// The Empty List Widget as code, with the generated list it watches.
fn empty_list_widget_code(g: &mut Gen, n: &Node) -> Option<(String, String)> {
    if !n.props.list_view().show_empty { return None; }
    let (list, _) = g.dynamic_items(n)?;
    Some((list, empty_widget(g, n)?))
}

/// The Empty List Widget (`ListViewSettings::show_empty`) as an expression: its image or component (with the values
/// given to its parameters), in a SizedBox of its size, centred with Center Component. A ListView's, a StaggeredView's.
pub(super) fn empty_widget(g: &mut Gen, n: &Node) -> Option<String> {
    let lv = n.props.list_view();
    if !lv.show_empty { return None; }
    let mut widget = if lv.empty_kind == "Image" {
        let source = lv.empty_image.trim();
        if source.is_empty() { return None; }
        if crate::media::is_remote(source) { format!("Image.network({})", crate::platform_settings::web_image_url(g.project, &dart_str(source))) } else { format!("Image.asset('{}')", esc(&crate::media::export_path(source))) }
    } else {
        g.project.component(lv.empty_component)?;
        let mut node = Node::new(Kind::ComponentRef);
        *node.props.component_mut() = lv.empty_component;
        // The values its parameters are given (an imported Empty List Widget's), as an instance's.
        node.inspector.component_arguments = lv.empty_args.clone();
        let start = g.out.len();
        g.node(&node, 0);
        g.out.split_off(start).trim().trim_end_matches(',').to_string()
    };
    if lv.empty_width.is_some() || lv.empty_height.is_some() {
        let dim = |v: Option<f32>| v.map(|v| format!("{v:.1}")).unwrap_or_else(|| "null".into());
        widget = format!("SizedBox(width: {}, height: {}, child: {widget})", dim(lv.empty_width), dim(lv.empty_height));
    }
    if lv.empty_center { widget = format!("Center(child: {widget})"); }
    Some(widget)
}

/// What the list is built as, inside its scroll listeners.
enum Body {
    /// `ListView(` with its children (or the generated ones).
    Plain,
    /// A reorderable generated list: the items' expression and the item's name.
    Reorderable(String, String),
    /// A generated list moved by index or whose visible items are read: the items' expression and the item's name.
    Positioned(String, String),
}

/// ListViewCodeGen.internalGenerateCode (0x45b400): a ScrollablePositionedList (Scroll To Index, a binding on the
/// visible items), a reorderable generated list, or a ListView, in its scroll listeners; the Empty List Widget around
/// any list of generated children. `ind` is where the call is written.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let body = match g.dynamic_items(n) {
        Some((list, item)) if crate::actions::uses_positioned_list(g.project, n) => Body::Positioned(list, item),
        Some((list, item)) if n.props.list_view().reorderable => Body::Reorderable(list, item),
        _ => Body::Plain,
    };
    match empty_list_widget_code(g, n) {
        // Empty List Widget: a Builder returns it while the generated list is empty.
        Some((list, widget)) => {
            let body = g.block(ind + 1, |g, at| {
                g.line(at, &format!("if (({list}).isEmpty) {{"));
                // In parentheses: a `const` the code rules drop later doesn't glue « return » to the widget.
                g.line(at + 1, &format!("return ({widget});"));
                g.line(at, "}");
                g.line(at, "return");
                let c = scroll_listener(g, n, at, &body).statement("");
                g.call(&c, at);
            });
            Call::new("Builder").function("builder: (context)", body)
        }
        None => scroll_listener(g, n, ind, &body),
    }
}

/// The list itself, at `ind`.
fn build(g: &mut Gen, n: &Node, ind: usize, body: &Body) -> Call {
    match body {
        Body::Plain => plain_list(g, n, ind),
        Body::Reorderable(list, item) => reorderable_list(g, n, ind, list, item),
        Body::Positioned(list, item) => positioned_with_positions(g, n, ind, list, item),
    }
}

/// `ListView(`: its controller when it starts at its end or a Scroll To action moves it, its padding, `primary:
/// false,` unless Primary is on (0x45bb00), then its children, separated.
fn plain_list(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let sep = separator_code(g, n);
    let c = Call::new("ListView")
        .arg_if(controlled(g.project, n), "controller", || scroll_controller(n.id))
        .arg("padding", padding_code(g, n))
        .arg_if(!primary(n), "primary", || "false".into())
        .arg("shrinkWrap", "true")
        .arg("scrollDirection", "Axis.vertical");
    c.children(g.children_block(n, ind, sep))
}

/// _wrapInScrollNotificationListener (0x45d174): the list (after wrapInStartAtEnd) inside a
/// `NotificationListener<ScrollNotification>` running On Scrolled To End when a scroll ends
/// at the end, On Scrolled To Start when it ends at the start, and On Scroll Direction Changed
/// when the user's scroll direction changes; each in `(() async { ... })();`. A binding on the scroll offset adds
/// _wrapInScrollMetricsListener (0x45cfc0) around it.
fn scroll_listener(g: &mut Gen, n: &Node, ind: usize, body: &Body) -> Call {
    let project = g.project;
    let has = |trigger: Trigger| n.flows.iter().any(|f| f.trigger == trigger && !f.actions.is_empty());
    let positioned = crate::actions::uses_positioned_list(project, n);
    // Bindings on the list's scroll offset (not on a positioned list) and direction.
    let reads_pixels = !positioned && crate::variable_sources::list_reads(project, n.id, &crate::variable_sources::PIXEL_STATES);
    let reads_direction = crate::variable_sources::list_reads(project, n.id, &["_ScrollDirection_"]);
    let (offset, max_extent, rebuilt) = (format!("_scrollOffsets['{}']", n.id), format!("_scrollMaxExtents['{}']", n.id), format!("_scrollOffsetsRebuilt['{}']", n.id));
    let at = if reads_pixels { ind + 2 } else { ind };
    let listened = has(Trigger::OnScrolledToEnd) || has(Trigger::OnScrolledToStart) || has(Trigger::OnScrollDirectionChanged) || reads_pixels || reads_direction;
    let mut c = if !listened {
        wrapped(g, n, at, body)
    } else {
        let locals = |body: &str| {
            let mut lines = vec![];
            if body.contains("scrollPixels") {
                lines.push(format!("final scrollPixels = {};", if positioned { "0.0" } else { "notification.metrics.pixels" }));
            }
            if body.contains("scrollMaxExtent") {
                lines.push(format!("final scrollMaxExtent = {};", if positioned { "0.0" } else { "notification.metrics.maxScrollExtent" }));
            }
            lines
        };
        let on_notification = g.block(at + 1, |g, a| {
            g.line(a, "onNotification: (notification) {");
            // 0x45d344-0x45d408: the scroll offset follows updates (rebuilding past a threshold) and
            // settles at the end of a scroll.
            if reads_pixels {
                g.line(a + 1, "if (notification is ScrollUpdateNotification && notification.depth == 0) {");
                g.line(a + 2, &format!("{offset} = notification.metrics.pixels;"));
                g.line(a + 2, &format!("{max_extent} = notification.metrics.maxScrollExtent;"));
                g.line(a + 2, &format!("if ((({offset} ?? 0.0) - ({rebuilt} ?? 0.0)).abs() >= {SCROLL_OFFSET_REBUILD_THRESHOLD}) {{"));
                g.line(a + 3, &format!("{rebuilt} = {offset} ?? 0.0;"));
                g.line(a + 3, "safeSetState(() {});");
                g.line(a + 2, "}");
                g.line(a + 1, "}");
                g.line(a + 1, "if (notification is ScrollEndNotification && notification.depth == 0) {");
                g.line(a + 2, &format!("{offset} = notification.metrics.pixels;"));
                g.line(a + 2, &format!("{max_extent} = notification.metrics.maxScrollExtent;"));
                g.line(a + 2, &format!("{rebuilt} = {offset} ?? 0.0;"));
                g.line(a + 2, "safeSetState(() {});");
                g.line(a + 1, "}");
            }
            // 0x45d454: the direction value, when a binding reads it.
            if reads_direction {
                let field = format!("_scrollDirections['{}']", n.id);
                g.line(a + 1, &format!("if (notification is UserScrollNotification && notification.depth == 0 && notification.direction != ScrollDirection.idle && notification.direction.{scroll_direction_getter} != {field}) {{", scroll_direction_getter = g.names.scroll_direction_getter));
                g.line(a + 2, &format!("safeSetState(() => {field} = notification.direction.{scroll_direction_getter});", scroll_direction_getter = g.names.scroll_direction_getter));
                g.line(a + 1, "}");
            }
            let threshold = SCROLL_EDGE_THRESHOLD;
            for (trigger, condition) in [
                (Trigger::OnScrolledToEnd, format!("notification is ScrollEndNotification && notification.depth == 0 && notification.metrics.maxScrollExtent > 0 && notification.metrics.extentAfter <= {threshold} && notification.metrics.extentAfter <= notification.metrics.extentBefore")),
                (Trigger::OnScrolledToStart, format!("notification is ScrollEndNotification && notification.depth == 0 && notification.metrics.maxScrollExtent > 0 && notification.metrics.extentBefore <= {threshold} && notification.metrics.extentBefore < notification.metrics.extentAfter")),
            ] {
                if !has(trigger) {
                    continue;
                }
                let body = g.callback_body(n, &[trigger], "");
                g.line(a + 1, &format!("if ({condition}) {{"));
                for local in locals(&body) {
                    g.line(a + 2, &local);
                }
                g.line(a + 2, "(() async {");
                g.out.push_str(&body);
                g.line(a + 2, "})();");
                g.line(a + 1, "}");
            }
            if has(Trigger::OnScrollDirectionChanged) {
                let last = format!("_scrollLastDirections['{}']", n.id);
                let body = g.callback_body(n, &[Trigger::OnScrollDirectionChanged], "");
                g.line(a + 1, &format!("if (notification is UserScrollNotification && notification.depth == 0 && notification.direction != ScrollDirection.idle && notification.direction != {last}) {{"));
                g.line(a + 2, &format!("{last} = notification.direction;"));
                // 0x45d6b0: the actions may read the direction as ListScrollDirection.
                if body.contains("scrollDirection") {
                    g.line(a + 2, &g.names.apply("final scrollDirection = notification.direction.«scroll_direction_getter»;"));
                }
                g.line(a + 2, "(() async {");
                g.out.push_str(&body);
                g.line(a + 2, "})();");
                g.line(a + 1, "}");
            }
            g.line(a + 1, "return false;");
            g.line(a, "},");
        });
        let child = wrapped(g, n, at + 2, body);
        Call::new("NotificationListener<ScrollNotification>").arg_block(on_notification).child_line(child)
    };
    if reads_pixels {
        let metrics = g.block(ind + 1, |g, a| {
            g.line(a, "onNotification: (notification) {");
            g.line(a + 1, &format!("if (notification.depth == 0 && (({offset} ?? 0.0) != notification.metrics.pixels || ({max_extent} ?? 0.0) != notification.metrics.maxScrollExtent)) {{"));
            g.line(a + 2, &format!("{offset} = notification.metrics.pixels;"));
            g.line(a + 2, &format!("{max_extent} = notification.metrics.maxScrollExtent;"));
            g.line(a + 2, &format!("{rebuilt} = {offset} ?? 0.0;"));
            g.line(a + 2, "safeSetState(() {});");
            g.line(a + 1, "}");
            g.line(a + 1, "return false;");
            g.line(a, "},");
        });
        c = Call::new("NotificationListener<ScrollMetricsNotification>").arg_block(metrics).child_line(c);
    }
    c
}

/// The list, in wrapInStartAtEnd's Builder (0x45c628) when it starts at its end.
fn wrapped(g: &mut Gen, n: &Node, ind: usize, body: &Body) -> Call {
    if !starts_at_end_as_plain_list(g.project, n) {
        return build(g, n, ind, body);
    }
    // After the first frame, jump once to the end of the list.
    let controller = format!("_scrollControllers['{}']", n.id);
    let applied = format!("_startAtEndApplied['{}']", n.id);
    let builder = g.block(ind + 1, |g, at| {
        g.line(at, "builder: (context) {");
        g.line(at + 1, "WidgetsBinding.instance.addPostFrameCallback((_) {");
        g.line(at + 2, &format!("if (true && !({applied} ?? false) && ({controller}?.hasClients ?? false)) {{"));
        g.line(at + 3, &format!("{applied} = true;"));
        g.line(at + 3, &format!("{controller}!.jumpTo({controller}!.position.maxScrollExtent);"));
        g.line(at + 2, "}");
        g.line(at + 1, "});");
        g.line(at + 1, "return");
        let c = build(g, n, at + 2, body).statement("");
        g.call(&c, at + 2);
        g.line(at, "},");
    });
    Call::new("Builder").arg_block(builder)
}

/// ListViewCodeGen.internalGenerateCode (0x45b400) for a reorderable list: a
/// `ReorderableListView.builder` with `proxyDecorator`, `buildDefaultDragHandles: false`
/// unless the default handles are kept, and `onReorder`; each item gets a key and, by drag
/// handle, a drag listener on the whole item or on a component at its end
/// (internalGeneratedChildCode 0x423b5c).
fn reorderable_list(g: &mut Gen, n: &Node, ind: usize, list: &str, variable: &str) -> Call {
    let lv = n.props.list_view();
    let template = &n.children[0];
    let index = format!("{variable}Index");
    let project = g.project;
    let body = g.block(ind + 1, |g, at| {
        g.line(at, &format!("final items{} = {list};", n.id));
        let item_builder = g.block(at + 1, |g, a| {
            g.line(a, &format!("itemBuilder: (context, {index}) {{"));
            g.line(a + 1, &format!("final {variable} = items{}[{index}];", n.id));
            let key = format!("ValueKey(\"{}\" + '_' + {index}.toString())", template.id);
            let handle = project.component(lv.drag_component).filter(|_| lv.drag_handle == DragHandle::Custom);
            let item = if let Some(component) = handle {
                let grip = Call::new("ReorderableDragStartListener").arg("index", index.clone())
                    .arg("child", format!("{}({})", g.names.component_class(&component.name), super::component_ref::default_args(component)));
                let mouse = Call::new("MouseRegion").arg("cursor", "SystemMouseCursors.grab").arg_call("child", grip);
                let align = Call::new("Align").arg("alignment", "AlignmentDirectional.centerEnd").arg_call("child", mouse);
                let handle = Call::new("Positioned.fill").arg_call("child", align);
                let children = g.block(a + 2, |g, c| {
                    g.line(c, "children: [");
                    g.node(template, c + 1);
                    g.call(&handle, c + 1);
                    g.line(c, "],");
                });
                Call::new("Stack").arg("key", key).arg_block(children)
            } else if lv.drag_handle == DragHandle::EntireItem {
                let listener = Call::new("ReorderableDragStartListener").arg("index", index.clone());
                let listener = match g.child_block(n, a + 2) { Some(child) => listener.children(child), None => listener };
                Call::new("MouseRegion").arg("key", key).arg("cursor", "SystemMouseCursors.grab").arg_call("child", listener)
            } else {
                let container = Call::new("Container").arg("key", key);
                match g.child_block(n, a + 1) { Some(child) => container.children(child), None => container }
            };
            g.call(&item.statement("return "), a + 1);
            g.line(a, "},");
        });
        // onReorder comes last (0x45c05c, the final argument of the list).
        let reorder = g.callback_body(n, &[Trigger::OnReorder], "");
        let on_reorder = g.block(at + 1, |g, a| {
            g.line(a, "onReorder: (int reorderableOldIndex, int reorderableNewIndex) async {");
            g.out.push_str(&reorder);
            g.line(a, "},");
        });
        let c = Call::new("ReorderableListView.builder")
            .arg("padding", padding_code(g, n))
            .arg_if(!primary(n), "primary", || "false".into())
            .arg("shrinkWrap", "true")
            .arg("scrollDirection", "Axis.vertical")
            .arg_if(controlled(project, n), "scrollController", || scroll_controller(n.id))
            .arg("proxyDecorator", "(Widget child, int index, Animation<double> animation) => Material(color: Colors.transparent, child: child)")
            .arg_if(lv.drag_handle != DragHandle::Default, "buildDefaultDragHandles", || "false".into())
            .arg("itemCount", format!("items{}.length", n.id))
            .arg_block(item_builder)
            .arg_block(on_reorder)
            .statement("return ");
        g.call(&c, at);
    });
    Call::new("Builder").function("builder: (context)", body)
}

/// _generatePositionedListViewCode (0x45cb04): a generated ListView moved by Scroll To Index
/// is a `ScrollablePositionedList.builder` (`.separated` with spacing) with an item scroll
/// controller and an item positions listener, built item by item.
fn positioned_list(g: &mut Gen, n: &Node, ind: usize, list: &str, variable: &str) -> Call {
    let separator = separator_code(g, n);
    let body = g.block(ind + 1, |g, at| {
        g.line(at, &format!("final items{} = {list};", n.id));
        let item_builder = g.block(at + 1, |g, a| {
            g.line(a, &format!("itemBuilder: (context, {variable}Index) {{"));
            let item = g.out.len();
            g.line(a + 1, &format!("final {variable} = items{}[{variable}Index];", n.id));
            g.line(a + 1, "return [");
            g.collection_node(&n.children[0], a + 2);
            g.allow_unused_item(item, a + 1, variable);
            g.line(a + 1, "].first;");
            g.line(a, "},");
        });
        let mut c = Call::new(if separator.is_some() { "ScrollablePositionedList.separated" } else { "ScrollablePositionedList.builder" })
            .arg("itemScrollController", format!("_itemScrollControllers['{}'] ??= ItemScrollController()", n.id))
            .arg("itemPositionsListener", format!("_itemPositionsListeners['{}'] ??= ItemPositionsListener.create()", n.id))
            .arg("padding", padding_code(g, n))
            .arg("shrinkWrap", "true")
            .arg("scrollDirection", "Axis.vertical")
            .arg("itemCount", format!("items{}.length", n.id));
        if let Some(separator) = &separator {
            c = c.arg("separatorBuilder", format!("(_, __) => {separator}"));
        }
        g.call(&c.arg_block(item_builder).statement("return "), at);
    });
    Call::new("Builder").function("builder: (context)", body)
}

/// _wrapInItemPositionsListener (0x45c818): a positioned list whose visible items a binding
/// reads listens to its item positions once, keeping the first, last and visible indexes.
fn positioned_with_positions(g: &mut Gen, n: &Node, ind: usize, list: &str, variable: &str) -> Call {
    if !crate::variable_sources::list_reads(g.project, n.id, &crate::variable_sources::ITEM_STATES) {
        return positioned_list(g, n, ind, list, variable);
    }
    let id = n.id;
    let (attached, listener) = (format!("_itemPositionsAttached['{id}']"), format!("_itemPositionsListeners['{id}']"));
    let (first, last, visible) = (format!("_firstVisibleIndexes['{id}']"), format!("_lastVisibleIndexes['{id}']"), format!("_visibleIndexes['{id}']"));
    let builder = g.block(ind + 1, |g, at| {
        g.line(at, "builder: (context) {");
        g.line(at + 1, &format!("if (!({attached} ?? false)) {{"));
        g.line(at + 2, &format!("{attached} = true;"));
        g.line(at + 2, &format!("({listener} ??= ItemPositionsListener.create()).itemPositions.addListener(() {{"));
        g.line(at + 3, &format!("final positions = {listener}!.itemPositions.value;"));
        g.line(at + 3, "if (positions.isEmpty) {");
        g.line(at + 4, &format!("if (({visible} ?? <int>[]).isNotEmpty) {{"));
        g.line(at + 5, "safeSetState(() {");
        g.line(at + 6, &format!("{first} = 0;"));
        g.line(at + 6, &format!("{last} = 0;"));
        g.line(at + 6, &format!("{visible} = [];"));
        g.line(at + 5, "});");
        g.line(at + 4, "}");
        g.line(at + 4, "return;");
        g.line(at + 3, "}");
        g.line(at + 3, "final indexes = positions.map((position) => position.index).toList()..sort();");
        g.line(at + 3, &format!("if (indexes.length == ({visible} ?? <int>[]).length && indexes.first == ({first} ?? 0) && indexes.last == ({last} ?? 0)) {{"));
        g.line(at + 4, "return;");
        g.line(at + 3, "}");
        g.line(at + 3, "safeSetState(() {");
        g.line(at + 4, &format!("{first} = indexes.first;"));
        g.line(at + 4, &format!("{last} = indexes.last;"));
        g.line(at + 4, &format!("{visible} = indexes;"));
        g.line(at + 3, "});");
        g.line(at + 2, "});");
        g.line(at + 1, "}");
        g.line(at + 1, "return");
        let c = positioned_list(g, n, at + 2, list, variable).statement("");
        g.call(&c, at + 2);
        g.line(at, "},");
    });
    Call::new("Builder").arg_block(builder)
}

/// `code()` lowered (conception § 3.5, step 5): `ListView(padding:, shrinkWrap:, scrollDirection:, children:
/// [...].divide(separator))` = a viewport (`RenderShrinkWrappingViewport` unless Shrink Wrap is off) around
/// `SliverPadding(padding)` › `SliverList`; a reorderable generated list (`ReorderableListView.builder`) wraps each
/// item as its drag handle says (on Android and iOS the default handles are the whole item, nothing drawn); the
/// scroll listeners, `Builder`s and `KeepAlive`s have no box. Its offset is the runtime's, else its end when it
/// Starts at End (the export jumps there after the first frame).
pub fn lower(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::geom::{Axis, Edges};
    use crate::layout::prim::{ScrollOffset, ViewportSpec};
    use crate::layout::tree::Positioned;
    let p = &n.props;
    let lv = p.list_view();
    let horizontal = crate::model::list_horizontal(n);
    let axis = if horizontal { Axis::Horizontal } else { Axis::Vertical };
    let component_separator = crate::model::list_separator_component(cx.project, n).map(|c| c.id);
    // `padding_code`.
    let padding = if lv.apply_to_start_end && component_separator.is_none() {
        let v = p.spacing().max(0.0) as f64;
        if horizontal { Edges::symmetric(v, 0.0) } else { Edges::symmetric(0.0, v) }
    } else {
        let (start, end) = (lv.start_spacing.unwrap_or(0.0) as f64, lv.end_spacing.unwrap_or(0.0) as f64);
        if horizontal { Edges::ltrb(start, 0.0, end, 0.0) } else { Edges::ltrb(0.0, start, 0.0, end) }
    };
    let reorderable = lv.reorderable && n.inspector.dynamic.is_some() && !crate::actions::uses_positioned_list(cx.project, n);
    let kids = cx.children(n);
    let mut children = Vec::with_capacity(kids.len() * 2);
    for (i, k) in kids.into_iter().enumerate() {
        if i > 0 && !lv.reorderable {
            // `separator_code`: the component in its SizedBox, else the spacing.
            if let Some(component) = component_separator {
                let leaf = crate::layout::scrolling::component_leaf(cx, component);
                let (w, h) = (lv.separator_width.map(|v| v as f64), lv.separator_height.map(|v| v as f64));
                children.push(compose::sized_box(&mut cx.tree, w, h, Some(leaf)));
            } else if p.spacing() > 0.0 {
                let v = Some(p.spacing() as f64);
                children.push(if horizontal { compose::sized_box(&mut cx.tree, v, None, None) } else { compose::sized_box(&mut cx.tree, None, v, None) });
            }
        }
        let item = match lv.drag_handle {
            // `Stack(children: [item, Positioned.fill(Align(centerEnd, MouseRegion(ReorderableDragStartListener(<Handle>Widget()))))])`.
            DragHandle::Custom if reorderable && cx.project.component(lv.drag_component).is_some() => {
                let handle = crate::layout::scrolling::component_leaf(cx, lv.drag_component);
                let align = compose::align(&mut cx.tree, crate::layout::geom::Alignment::CENTER_RIGHT, Some(handle));
                let fill = compose::positioned(&mut cx.tree, Positioned::FILL, align);
                compose::stack(&mut cx.tree, Default::default(), &[k, fill])
            }
            _ => k,
        };
        children.push(item);
    }
    let shrink_wrap = crate::layout::scrolling::field_on(n, "shrinkWrap", true);
    let offset = cx.scroll_offset(n.id).unwrap_or(if starts_at_end_as_plain_list(cx.project, n) { ScrollOffset::Fraction(1.0) } else { ScrollOffset::Pixels(0.0) });
    let spec = ViewportSpec { shrink_wrap, offset, ..ViewportSpec::list(axis, padding) };
    let b = compose::viewport(&mut cx.tree, spec, &children, if reorderable { "ReorderableListView" } else { "ListView" });
    cx.scrollable(n.id, b);
    b
}

#[cfg(test)]
mod tests {
    use crate::model::{Component, DragHandle, Kind, Node, Project, SeparatorType, VarType};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::ListView).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["separatorType"]["default"], json!("spacing"));
        assert_eq!(props["separatorType"]["choices"], json!(["spacing", "component"]));
        assert_eq!(props["separatorComponent"]["default"], Value::Null);
        assert_eq!(props["separatorComponent"]["nullable"], json!(true));
        assert_eq!(props["spacing"]["default"], json!(8.0));
        assert_eq!(props["spacing"]["bindable"], json!("spacing"));
        assert_eq!(props["startSpacing"]["bindable"], json!("start_spacing"));
        assert_eq!(props["endSpacing"]["bindable"], json!("end_spacing"));
        assert_eq!(props["dragHandle"]["choices"], json!(["default", "entireItem", "custom"]));
        assert_eq!(props["reorderable"]["default"], json!(false));
        assert_eq!(props["emptyListWidgetType"]["default"], Value::Null);
        assert_eq!(props["emptyListWidgetType"]["choices"], json!(["component", "image"]));
        // The separator's Width / Height ⚙ are the separator's own.
        assert_eq!((&props["separatorWidth"]["bindable"], &props["separatorHeight"]["bindable"]), (&json!("separator_width"), &json!("separator_height")));
        // The Additional Properties fields are told in the description.
        let description = schema["description"].as_str().unwrap();
        for field in ["scrollDirection", "shrinkWrap", "primary", "reverse", "physics"] {
            assert!(description.contains(field), "{field}");
        }
    }

    /// The agent's props reach the list and its Dart: a component separator, a custom drag handle with Start at End,
    /// an Empty List Widget image with Start / End Spacing; null takes a component or the widget type back out.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Lists");
        let mut items = crate::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
        items.is_list = true;
        p.app_state.push(items);
        let (divider, grip) = (crate::model::new_id(), crate::model::new_id());
        p.components.push(Component { id: divider, name: "ItemDivider".into(), root: Node::new(Kind::Container) });
        p.components.push(Component { id: grip, name: "Grip".into(), root: Node::new(Kind::Container) });
        let generated = |n: &mut Node| {
            let mut value = crate::bindings::Binding::new(crate::bindings::Source::AppState, "items");
            value.ty = Some(VarType::String);
            n.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
        };
        let separated = Node::new(Kind::ListView).kids(vec![Node::new(Kind::Text), Node::new(Kind::Text)]);
        let mut reorderable = Node::new(Kind::ListView).kids(vec![Node::new(Kind::Text)]);
        generated(&mut reorderable);
        let mut empty = Node::new(Kind::ListView).kids(vec![Node::new(Kind::Text)]);
        generated(&mut empty);
        let (sid, rid, eid) = (separated.id, reorderable.id, empty.id);
        p.pages[0].root.children = vec![separated, reorderable, empty];
        let set = |p: &mut Project, id: u64, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, sid, json!({ "separatorType": "component", "separatorComponent": divider, "separatorHeight": 12, "applyToStartEnd": true, "spacing": 6 })).unwrap();
        set(&mut p, rid, json!({ "reorderable": true, "dragHandle": "custom", "dragHandleComponent": grip, "startAtEnd": true })).unwrap();
        set(&mut p, eid, json!({ "showEmptyListWidget": true, "emptyListWidgetType": "image", "emptyListImage": "https://example.com/e.png", "emptyListHeight": 80,
            "emptyListCenter": true, "startSpacing": 10, "endSpacing": 4 })).unwrap();
        let lv = p.pages[0].root.find(sid).unwrap().props.list_view().clone();
        assert_eq!((lv.separator, lv.separator_component, lv.separator_width, lv.separator_height, lv.apply_to_start_end), (SeparatorType::Component, divider, None, Some(12.0), true));
        let lv = p.pages[0].root.find(rid).unwrap().props.list_view().clone();
        assert_eq!((lv.reorderable, lv.drag_handle, lv.drag_component, lv.start_at_end), (true, DragHandle::Custom, grip, true));
        let lv = p.pages[0].root.find(eid).unwrap().props.list_view().clone();
        assert_eq!((lv.show_empty, lv.empty_kind.as_str(), lv.empty_height, lv.empty_center), (true, "Image", Some(80.0), true));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("].divide(SizedBox(width: null, height: 12.0, child: ItemDivider())),"), "{code}");
        assert!(code.contains("return ReorderableListView.builder(") && code.contains("child: Grip(),") && code.contains("buildDefaultDragHandles: false,"), "{code}");
        assert!(code.contains(&format!("_startAtEndApplied['{rid}'] = true;")) && code.contains(&format!("scrollController: _scrollControllers['{rid}'] ??= ScrollController(),")), "{code}");
        assert!(code.contains("return (Center(child: SizedBox(width: null, height: 80.0, child: Image.network('https://example.com/e.png'))));"), "{code}");
        assert!(code.contains("padding: EdgeInsets.fromLTRB(0, 10.0, 0, 4.0),"), "{code}");
        // The agent reads back what it wrote; the stored fields the props hold aren't shown again.
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(sid).unwrap());
        assert_eq!(view["props"]["separatorType"], json!("component"));
        assert_eq!(view["props"]["separatorComponent"], json!(divider));
        assert_eq!(view["props"]["spacing"], json!(6.0));
        assert!(!view["props"].as_object().unwrap().contains_key("list_view"), "{view}");
        // Null takes a component and the widget type back out; a wrong name is refused with the choices.
        set(&mut p, sid, json!({ "separatorComponent": null })).unwrap();
        set(&mut p, eid, json!({ "emptyListWidgetType": null })).unwrap();
        assert_eq!(p.pages[0].root.find(sid).unwrap().props.list_view().separator_component, 0);
        assert_eq!(p.pages[0].root.find(eid).unwrap().props.list_view().empty_kind, "");
        let e = set(&mut p, rid, json!({ "dragHandle": "grip" })).unwrap_err();
        assert!(e.contains("\"dragHandle\" is one of default, entireItem, custom"), "{e}");
        let e = set(&mut p, sid, json!({ "separatorType": "line" })).unwrap_err();
        assert!(e.contains("\"separatorType\" is one of spacing, component"), "{e}");
    }

    /// A project with the app state list `items`, `value` and the components ItemDivider (4501) and NoItems (4502).
    fn project() -> Project {
        let mut p = Project::blank("Lists");
        let mut items = crate::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
        items.is_list = true;
        p.app_state.push(items);
        p.app_state.push(crate::model::Variable::new("value", VarType::Double, "4"));
        for (id, name) in [(4501, "ItemDivider"), (4502, "NoItems")] {
            p.components.push(Component { id, name: name.into(), root: Node::new(Kind::Container) });
        }
        p
    }

    /// Its children generated from `items`.
    fn generated(n: &mut Node) {
        n.children.truncate(1);
        let mut value = crate::bindings::Binding::new(crate::bindings::Source::AppState, "items");
        value.ty = Some(VarType::String);
        n.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
    }

    /// The separator component's Width / Height ⚙ size the separator, not the list; the Empty List Widget shows on a
    /// reorderable list and on a list moved by Scroll To Index; Primary is written on a list holding a positioned
    /// list among its items.
    #[test]
    fn separator_variables_empty_widget_and_primary() {
        let mut p = project();
        let bind = |n: &mut Node, key: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap()); };
        let texts = || vec![Node::new(Kind::Text), Node::new(Kind::Text)];
        let mut separated = Node::new(Kind::ListView).kids(texts());
        separated.props.list_view_mut().separator = SeparatorType::Component;
        separated.props.list_view_mut().separator_component = 4501;
        bind(&mut separated, "separator_height");
        let mut reorderable = Node::new(Kind::ListView).kids(texts());
        generated(&mut reorderable);
        reorderable.props.list_view_mut().reorderable = true;
        reorderable.props.list_view_mut().show_empty = true;
        reorderable.props.list_view_mut().empty_component = 4502;
        let mut positioned = Node::new(Kind::ListView).kids(texts());
        generated(&mut positioned);
        positioned.props.list_view_mut().show_empty = true;
        positioned.props.list_view_mut().empty_component = 4502;
        let target = positioned.id;
        let mut outer = Node::new(Kind::ListView).kids(vec![positioned]);
        outer.inspector.widget_fields.insert("primary".into(), crate::bindings::Input::literal(VarType::Boolean, "true"));
        let mut call = crate::actions::new_call(crate::actions::def("scroll_to_index").unwrap());
        call.params.insert("widget".into(), target.to_string());
        let button = Node::new(Kind::Button).on_tap(crate::model::Action::Do(call));
        p.pages[0].root.children = vec![separated, reorderable, outer, button];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("SizedBox(width: null, height: (value).toDouble(), child: ItemDivider())"), "{code}");
        assert!(!code.contains("SizedBox(width: null, height: null, child:"), "{code}");
        assert_eq!(code.matches("return (NoItems());").count(), 2, "{code}");
        assert!(code.contains("primary: true,"), "{code}");
    }
}

/// Width of the pick-up zone for a custom drag handle, at the item's end (estimated: the preview
/// doesn't draw the handle component).
pub const CUSTOM_HANDLE_ZONE: f32 = 48.0;
