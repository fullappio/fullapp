//! Row, Column and Flex in the widget registry (PLAN_MIGRATION.md, phase 4, family 1): children along an axis, its
//! code holding theirs (crate::dart::Child::Lines). One module for the three: the same props, panel rows and code,
//! Flex with a direction, Row and Column with an intrinsic size and Column with Primary.
//!
//! Main Axis Size isn't one of the props: it is the Additional Properties field "mainAxisSize" of the widget's
//! inspector (`inspector.widget_fields`), which the code reads and the panel edits (`PanelCtx::fields`).
//! ListView shares Items Spacing, Apply to Start & End and Start / End Spacing (the same stored fields, these props and
//! the Start | End Spacing row; crate::widgets::list_view).

use super::panel::{Cell, Editor, PanelCtx, Row};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::app::MUTED;
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{CrossAxis, Kind, MainAxis, Node, ScrollPhysics, VarType};
use crate::right::{seg_bar, toggle};
use egui::{RichText, Ui};
use serde_json::{json, Value};

pub static ROW: WidgetSpec = WidgetSpec {
    kind: Kind::Row,
    label: "Row",
    new: new_row_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Children side by side, from start to end. Main Axis Size is the Additional Properties field mainAxisSize.",
    props: &ROW_PROPS,
    rules: super::rules::row_column,
    panel: &ROW_PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e90e}'),
    value: None,
    triggers: super::TAPS,
    advanced: super::flex::ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::flex::unwritten,
};

fn new_row_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    *p.cross_axis_mut() = CrossAxis::Center;
}

pub static COLUMN: WidgetSpec = WidgetSpec {
    kind: Kind::Column,
    label: "Column",
    new: new_column_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Children one under the other, from top to bottom. Main Axis Size is the Additional Properties field mainAxisSize.",
    props: &COLUMN_PROPS,
    rules: super::rules::row_column,
    panel: &COLUMN_PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e90d}'),
    value: None,
    triggers: super::TAPS,
    advanced: super::flex::ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::flex::unwritten,
};

fn new_column_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    *p.cross_axis_mut() = CrossAxis::Start;
}

pub static FLEX: WidgetSpec = WidgetSpec {
    kind: Kind::Flex,
    label: "Flex",
    new: new_flex_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Children along a direction chosen by a value (a Row or a Column). Main Axis Size is the Additional Properties field mainAxisSize.",
    props: &FLEX_PROPS,
    rules: super::rules::row_column,
    panel: &FLEX_PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9f2}'),
    value: None,
    triggers: super::TAPS,
    advanced: super::flex::FLEX_ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_flex_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // 22-flex/03: Cross Axis Alignment Center.
    *p.cross_axis_mut() = CrossAxis::Center;
}

/// MainAxisAlignment and CrossAxisAlignment as stored and as Flutter names them, in Flutter's order.
const MAIN_AXES: [(MainAxis, &str); 6] = [(MainAxis::Start, "start"), (MainAxis::End, "end"), (MainAxis::Center, "center"),
    (MainAxis::SpaceBetween, "spaceBetween"), (MainAxis::SpaceAround, "spaceAround"), (MainAxis::SpaceEvenly, "spaceEvenly")];
const CROSS_AXES: [(CrossAxis, &str); 4] = [(CrossAxis::Start, "start"), (CrossAxis::End, "end"), (CrossAxis::Center, "center"), (CrossAxis::Stretch, "stretch")];
const MAIN_AXIS_NAMES: &[&str] = &["start", "end", "center", "spaceBetween", "spaceAround", "spaceEvenly"];
const CROSS_AXIS_NAMES: &[&str] = &["start", "end", "center", "stretch"];
const PHYSICS_NAMES: &[&str] = &["BouncingScrollPhysics", "ClampingScrollPhysics", "NeverScrollableScrollPhysics", "AlwaysScrollableScrollPhysics"];
const DIRECTION_NAMES: &[&str] = &["horizontal", "vertical"];

fn main_axis_name(m: MainAxis) -> &'static str {
    MAIN_AXES.iter().find(|(v, _)| *v == m).map_or("start", |(_, name)| *name)
}

fn cross_axis_name(c: CrossAxis) -> &'static str {
    CROSS_AXES.iter().find(|(v, _)| *v == c).map_or("start", |(_, name)| *name)
}

/// A value of `table` from its Flutter name.
fn named<T: Copy>(prop: &str, table: &[(T, &str)], v: Value) -> Result<T, String> {
    let s: String = from(prop, v)?;
    table.iter().find(|(_, name)| *name == s).map(|(value, _)| *value)
        .ok_or_else(|| format!("\"{prop}\" is one of {}", table.iter().map(|(_, n)| *n).collect::<Vec<_>>().join(", ")))
}

const MAIN_AXIS_ALIGNMENT: PropSpec = PropSpec { name: "mainAxisAlignment", label: "Main Axis Alignment", ty: PropType::Choice(MAIN_AXIS_NAMES), optional: false,
    help: "the children along the main axis", binding: Some("main_axis"), fields: &["main_axis"],
    get: |p| json!(main_axis_name(p.main_axis())), set: |p, v| { *p.main_axis_mut() = named("mainAxisAlignment", &MAIN_AXES, v)?; Ok(()) }, ff: None, dart: None };

const CROSS_AXIS_ALIGNMENT: PropSpec = PropSpec { name: "crossAxisAlignment", label: "Cross Axis Alignment", ty: PropType::Choice(CROSS_AXIS_NAMES), optional: false,
    help: "the children across the main axis", binding: Some("cross_axis"), fields: &["cross_axis"],
    get: |p| json!(cross_axis_name(p.cross_axis())), set: |p, v| { *p.cross_axis_mut() = named("crossAxisAlignment", &CROSS_AXES, v)?; Ok(()) }, ff: None, dart: None };

const SCROLLABLE: PropSpec = PropSpec { name: "scrollable", label: "Scrollable", ty: PropType::Bool, optional: false,
    help: "in a SingleChildScrollView along the main axis; the panel refuses it while a child is Expanded / Flexible or a Spacer", binding: None,
    fields: &["scroll.scrollable"], get: |p| json!(p.scroll().scrollable), set: |p, v| { p.scroll_mut().scrollable = from("scrollable", v)?; Ok(()) }, ff: None, dart: None };

const PRIMARY: PropSpec = PropSpec { name: "primary", label: "Primary", ty: PropType::Bool, optional: false,
    help: "while scrollable, the scroll view is the primary one (false writes primary: false)", binding: None,
    fields: &["scroll.primary"], get: |p| json!(p.scroll().primary), set: |p, v| { p.scroll_mut().primary = from("primary", v)?; Ok(()) }, ff: None, dart: None };

const PHYSICS: PropSpec = PropSpec { name: "physics", label: "Scroll Physics", ty: PropType::Choice(PHYSICS_NAMES), optional: true,
    help: "while scrollable, the scroll view's physics; null for Flutter's", binding: None, fields: &["scroll.physics"],
    get: |p| p.scroll().physics.dart().map_or(Value::Null, |name| json!(name)),
    set: |p, v| {
        p.scroll_mut().physics = match v {
            Value::Null => ScrollPhysics::Unset,
            v => {
                let s: String = from("physics", v)?;
                ScrollPhysics::ALL.into_iter().find(|x| x.dart() == Some(s.as_str())).ok_or_else(|| format!("\"physics\" is one of {}, or null", PHYSICS_NAMES.join(", ")))?
            }
        };
        Ok(())
    }, ff: None, dart: None };

pub(super) const SPACING: PropSpec = PropSpec { name: "spacing", label: "Items Spacing", ty: PropType::Number, optional: false,
    help: "the space between two children", binding: Some("spacing"), fields: &["spacing"],
    get: |p| json!(p.spacing()), set: |p, v| { *p.spacing_mut() = from("spacing", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const APPLY_TO_START_END: PropSpec = PropSpec { name: "applyToStartEnd", label: "Apply to Start & End", ty: PropType::Bool, optional: false,
    help: "the spacing before the first child and after the last too", binding: None, fields: &["list_view.apply_to_start_end"],
    get: |p| json!(p.list_view().apply_to_start_end), set: |p, v| { p.list_view_mut().apply_to_start_end = from("applyToStartEnd", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const START_SPACING: PropSpec = PropSpec { name: "startSpacing", label: "Start Spacing", ty: PropType::Number, optional: true,
    help: "the space before the first child, while applyToStartEnd is off; null for none", binding: Some("start_spacing"), fields: &["list_view.start_spacing"],
    get: |p| json!(p.list_view().start_spacing), set: |p, v| { p.list_view_mut().start_spacing = from("startSpacing", v)?; Ok(()) }, ff: None, dart: None };

pub(super) const END_SPACING: PropSpec = PropSpec { name: "endSpacing", label: "End Spacing", ty: PropType::Number, optional: true,
    help: "the space after the last child, while applyToStartEnd is off; null for none", binding: Some("end_spacing"), fields: &["list_view.end_spacing"],
    get: |p| json!(p.list_view().end_spacing), set: |p, v| { p.list_view_mut().end_spacing = from("endSpacing", v)?; Ok(()) }, ff: None, dart: None };

const INTRINSIC_HEIGHT: PropSpec = PropSpec { name: "intrinsicHeight", label: "Use Intrinsic Height", ty: PropType::Bool, optional: false,
    help: "in an IntrinsicHeight: every child as tall as the tallest (expensive)", binding: None, fields: &["scroll.intrinsic"],
    get: |p| json!(p.scroll().intrinsic), set: |p, v| { p.scroll_mut().intrinsic = from("intrinsicHeight", v)?; Ok(()) }, ff: None, dart: None };

const INTRINSIC_WIDTH: PropSpec = PropSpec { name: "intrinsicWidth", label: "Use Intrinsic Width", ty: PropType::Bool, optional: false,
    help: "in an IntrinsicWidth: every child as wide as the widest (expensive)", binding: None, fields: &["scroll.intrinsic"],
    get: |p| json!(p.scroll().intrinsic), set: |p, v| { p.scroll_mut().intrinsic = from("intrinsicWidth", v)?; Ok(()) }, ff: None, dart: None };

static ROW_PROPS: [PropSpec; 9] = [MAIN_AXIS_ALIGNMENT, CROSS_AXIS_ALIGNMENT, SCROLLABLE.with_ff("row.scrollable"), PHYSICS, SPACING.with_ff("row.listSpacing.spacingValue"), APPLY_TO_START_END.with_ff("row.listSpacing.applyStartEndSpace"), START_SPACING.with_ff("row.listSpacing.startSpacingValue"), END_SPACING.with_ff("row.listSpacing.endSpacingValue"), INTRINSIC_HEIGHT];

static COLUMN_PROPS: [PropSpec; 10] = [MAIN_AXIS_ALIGNMENT, CROSS_AXIS_ALIGNMENT, SCROLLABLE.with_ff("column.scrollable"), PRIMARY, PHYSICS, SPACING.with_ff("column.listSpacing.spacingValue"), APPLY_TO_START_END.with_ff("column.listSpacing.applyStartEndSpace"), START_SPACING.with_ff("column.listSpacing.startSpacingValue"), END_SPACING.with_ff("column.listSpacing.endSpacingValue"), INTRINSIC_WIDTH];

/// Flex has no intrinsic size; the panel shows Apply to Start & End and Start / End Spacing, the export never writes
/// them (PLAN_MIGRATION.md, bugs found during the migration).
static FLEX_PROPS: [PropSpec; 9] = [
    PropSpec { name: "direction", label: "Is Horizontal", ty: PropType::Choice(DIRECTION_NAMES), optional: false, help: "the main axis; a variable (⚙) sets it from a condition",
        binding: Some("flex_horizontal"), fields: &["flex_horizontal"],
        get: |p| json!(DIRECTION_NAMES[usize::from(!p.flex_horizontal())]),
        set: |p, v| { *p.flex_horizontal_mut() = named("direction", &[(true, "horizontal"), (false, "vertical")], v)?; Ok(()) }, ff: None, dart: None },
    MAIN_AXIS_ALIGNMENT, CROSS_AXIS_ALIGNMENT, SCROLLABLE, PHYSICS, SPACING,
    PropSpec { help: "the spacing before the first child and after the last too; a Flex doesn't export it", ..APPLY_TO_START_END },
    PropSpec { help: "the space before the first child, while applyToStartEnd is off; null for none; a Flex doesn't export it", ..START_SPACING },
    PropSpec { help: "the space after the last child, while applyToStartEnd is off; null for none; a Flex doesn't export it", ..END_SPACING },
];

/// Items Spacing ⚙, Apply to Start & End, then Start | End Spacing ⚙ while it is off.
const ITEMS_SPACING: Row = Row::Property("Items Spacing", Editor::Number("spacing", "items-spacing"));
const APPLY_TO_ENDS: Row = Row::Switch("applyToStartEnd", "Apply to Start & End", "");
pub(super) const ENDS: Row = Row::When(|p| !p.list_view().apply_to_start_end, &[Row::Columns([
    Cell::bound("Start Spacing", "start_spacing", VarType::Double, Editor::OptionalBox("startSpacing", "start-spacing")),
    Cell::bound("End Spacing", "end_spacing", VarType::Double, Editor::OptionalBox("endSpacing", "end-spacing")),
])]);

/// The Row Properties section (widgets/flutterflow/03-row): Main Axis Size ⚙ (hidden while scrollable), Main Axis
/// Alignment ⚙, Cross Axis Alignment ⚙, Scrollable (Scroll Physics while on), Items Spacing ⚙, Apply to Start & End,
/// Start | End Spacing ⚙, Use Intrinsic Height; drawn at the original's pixels by crate::column_props.
static ROW_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::column_props::panel))];

/// The Column Properties section: as Row's, Primary while scrollable, Use Intrinsic Width.
/// Drawn at the original's pixels by crate::column_props (FlutterFlow 7.2.44, captures 03-column).
static COLUMN_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::column_props::panel))];

/// The Flex Properties section (22-flex): crate::widgets::flex_panel.
static FLEX_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(super::flex_panel::panel))];

/// Whether the panel lays the widget out in a row (its glyphs follow the axis).
fn horizontal(ctx: &PanelCtx) -> bool {
    ctx.kind == Kind::Row || (ctx.kind == Kind::Flex && ctx.props.flex_horizontal())
}

/// Main Axis Size ⚙ (right/strips/row): min | max, kept in the Additional Properties field "mainAxisSize".
fn main_axis_size(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let fields = &mut *ctx.fields;
    let min = fields.get("mainAxisSize").is_some_and(|i| i.value == "min");
    crate::bindings::row_keyed(ui, "Main Axis Size", id, "main_axis_size", VarType::String, ctx.bindings, ctx.choices, |ui| {
        if let Some(i) = seg_bar(ui, ("main-axis-size", id), &[('\u{e43b}', "Use minimum amount of size on the main axis."), ('\u{e1c6}', "Use maximum amount of size on the main axis. Expands to fill available space.")], if min { 0 } else { 1 }) {
            fields.insert("mainAxisSize".into(), crate::bindings::Input::literal(VarType::String, if i == 0 { "min" } else { "max" }));
        }
    });
    ui.add_space(12.0);
}

/// Main Axis Alignment ⚙: Lucide glyphs (lucide_icons_flutter 3.1.14 codepoints.json) along the axis and the
/// tooltips of the App strings, in the captures' order.
fn main_axis_alignment(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let main_glyphs = if horizontal(ctx) { ['\u{e274}', '\u{e272}', '\u{e273}', '\u{e03c}', '\u{e275}', '\u{e276}'] } else { ['\u{e279}', '\u{e277}', '\u{e278}', '\u{e27e}', '\u{e27a}', '\u{e27b}'] };
    let main_values = [MainAxis::Start, MainAxis::Center, MainAxis::End, MainAxis::SpaceEvenly, MainAxis::SpaceAround, MainAxis::SpaceBetween];
    let main_tips = ["Start. Place child elements as close to the beginning as possible.", "Center. Place child elements as close to the middle as possible.", "End. Place child elements as close to the end as possible.", "Space Evenly. Evenly space child elements.", "Space Around. Place the free space evenly between the child elements with some extra space at the beginning and end.", "Space Between. Place the free space evenly between the child elements."];
    let p = &mut *ctx.props;
    crate::bindings::row_keyed(ui, "Main Axis Alignment", id, "main_axis", VarType::String, ctx.bindings, ctx.choices, |ui| {
        let options: Vec<(char, &str)> = main_glyphs.iter().copied().zip(main_tips.iter().copied()).collect();
        let at = main_values.iter().position(|m| *m == p.main_axis()).unwrap_or(0);
        if let Some(i) = seg_bar(ui, ("main-axis", id), &options, at) { *p.main_axis_mut() = main_values[i]; }
    });
    ui.add_space(12.0);
}

/// Cross Axis Alignment ⚙: across the axis, Stretch's tooltip naming the cross direction.
fn cross_axis_alignment(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let horizontal = horizontal(ctx);
    let cross_glyphs = if horizontal { ['\u{e279}', '\u{e277}', '\u{e278}', '\u{e27c}'] } else { ['\u{e274}', '\u{e272}', '\u{e273}', '\u{e27d}'] };
    let cross_values = [CrossAxis::Start, CrossAxis::Center, CrossAxis::End, CrossAxis::Stretch];
    let stretch_tip = if horizontal { "Stretch. Makes children fill the cross axis (vertically)." } else { "Stretch. Makes children fill the cross axis (horizontally)." };
    let cross_tips = ["Start. Place children elements as close to the beginning as possible.", "Center. Place children elements as close to the middle as possible.", "End. Place children elements as close to the end as possible.", stretch_tip];
    let p = &mut *ctx.props;
    crate::bindings::row_keyed(ui, "Cross Axis Alignment", id, "cross_axis", VarType::String, ctx.bindings, ctx.choices, |ui| {
        let options: Vec<(char, &str)> = cross_glyphs.iter().copied().zip(cross_tips.iter().copied()).collect();
        let at = cross_values.iter().position(|c| *c == p.cross_axis()).unwrap_or(0);
        if let Some(i) = seg_bar(ui, ("cross-axis", id), &options, at) { *p.cross_axis_mut() = cross_values[i]; }
    });
    ui.add_space(12.0);
}

/// Scrollable (no | yes along the axis), then while on: Primary (Column), Scroll Physics and its note. Turning it
/// on with an Expanded / Flexible child or a Spacer would crash the layout: the change is undone (`undone`).
fn scrolling(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id) = (ctx.kind, ctx.id);
    let horizontal = horizontal(ctx);
    let what = match k { Kind::Row => "row", Kind::Column => "column", _ => "flex widget" };
    let crashes_when_scrolled = ctx.children.iter().any(|c| c.props.flex > 0 || c.kind == Kind::Spacer);
    let sc = ctx.props.scroll_mut();
    ui.label(RichText::new("Scrollable").color(MUTED).size(12.5));
    if let Some(i) = seg_bar(ui, ("scrollable", id), &[('\u{e175}', "Do not allow scrolling."), (if horizontal { '\u{e1c6}' } else { '\u{e1c7}' }, "Allow scrolling.")], if sc.scrollable { 1 } else { 0 }) {
        if i == 1 && crashes_when_scrolled { ctx.undone = true; } else { sc.scrollable = i == 1; }
    }
    ui.add_space(12.0);
    if sc.scrollable {
        if k == Kind::Column {
            crate::bindings::row(ui, "Primary", k, id, ctx.bindings, ctx.choices, |ui| { toggle(ui, &mut sc.primary).on_hover_text("When this is true, the scroll view remains scrollable regardless of its content size and is used for default scroll actions, such as responding to key events or scrolling to the top on iOS."); });
        }
        crate::bindings::row(ui, "Scroll Physics", k, id, ctx.bindings, ctx.choices, |ui| {
            egui::ComboBox::from_id_salt(("scroll-physics", id)).selected_text(sc.physics.label()).show_ui(ui, |ui| {
                for physics in ScrollPhysics::ALL {
                    ui.selectable_value(&mut sc.physics, physics, physics.label());
                }
            });
        });
        ui.label(RichText::new(format!("Controls how the {what} responds to user drag input.")).color(MUTED).size(11.0));
    }
}

/// The widget without its scroll view: `Row(`, `Column(` or `Flex(direction: …,` with Main Axis Size (the
/// Additional Properties field or its variable), the alignments (or their variables) and the children, Items
/// A text variable on an axis setting, as the value of `ty` it names: Flutter's name ("spaceBetween") or the panel's
/// label ("Space Between"); any other text keeps the panel's value. It used to be written as is, and Dart refused a
/// String there.
fn enum_from_text(ty: &str, variable: &str, panel: &str) -> String {
    format!("{ty}.values.firstWhere((e) => e.name.toLowerCase() == ({variable}).toString().replaceAll(' ', '').toLowerCase(), orElse: () => {panel})")
}

/// Spacing between them; Row and Column add Start / End Spacing (`.addToStart(…)` / `.addToEnd(…)`) to a list
/// that isn't generated. `ind` is where the call is written.
fn bare(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let project = g.project;
    let horizontal = crate::model::lays_out_horizontally(n);
    let axis = if horizontal { "width" } else { "height" };
    let mut c = match n.kind {
        // FlexCodeGen.internalGenerateCode 0x44485c: `direction: <cond> ? Axis.horizontal : Axis.vertical` when
        // bound, else the literal axis.
        Kind::Flex => Call::new("Flex").arg("direction", match crate::bindings::dart_value(project, p, "flex_horizontal") {
            Some(condition) => format!("({condition}) ? Axis.horizontal : Axis.vertical"),
            None => if horizontal { "Axis.horizontal".into() } else { "Axis.vertical".into() },
        }),
        Kind::Row => Call::new("Row"),
        _ => Call::new("Column"),
    };
    let min = n.inspector.widget_fields.get("mainAxisSize").is_some_and(|i| i.value == "min");
    // Each setting can come from a text variable (⚙): read as the enum value it names.
    let setting = |key: &str, ty: &str, panel: String| match crate::bindings::dart_value(project, p, key) {
        Some(variable) => enum_from_text(ty, &variable, &panel),
        None => panel,
    };
    c = c.arg("mainAxisSize", setting("main_axis_size", "MainAxisSize", if min { "MainAxisSize.min".into() } else { "MainAxisSize.max".into() }))
        .arg("mainAxisAlignment", setting("main_axis", "MainAxisAlignment", format!("MainAxisAlignment.{}", main_axis_name(p.main_axis()))))
        .arg("crossAxisAlignment", setting("cross_axis", "CrossAxisAlignment", format!("CrossAxisAlignment.{}", cross_axis_name(p.cross_axis()))));
    let sep = (p.spacing() > 0.0 || p.bindings.contains_key("spacing")).then(|| format!("SizedBox({axis}: {:.1})", g.number(p, "spacing", p.spacing())));
    // Apply to Start & End / Start Spacing / End Spacing, for Flex too (it used to skip them); Start / End Spacing
    // can come from variables (⚙), as doubles like Items Spacing.
    let (lead, trail) = crate::model::list_padding(project, n);
    let mut ends = String::new();
    let lead_var = crate::bindings::dart_value(project, p, "start_spacing").filter(|_| !p.list_view().apply_to_start_end).map(|v| format!("({v}).toDouble()"));
    let trail_var = crate::bindings::dart_value(project, p, "end_spacing").filter(|_| !p.list_view().apply_to_start_end).map(|v| format!("({v}).toDouble()"));
    if let Some(v) = lead_var { ends.push_str(&format!(".addToStart(SizedBox({axis}: {v}))")); } else if lead > 0.0 { ends.push_str(&format!(".addToStart(SizedBox({axis}: {lead:.1}))")); }
    if let Some(v) = trail_var { ends.push_str(&format!(".addToEnd(SizedBox({axis}: {v}))")); } else if trail > 0.0 { ends.push_str(&format!(".addToEnd(SizedBox({axis}: {trail:.1}))")); }
    let children = if ends.is_empty() || n.inspector.dynamic.is_some() { g.children_block(n, ind, sep) } else { g.children_block_ends(n, ind, sep, &ends) };
    c.children(children)
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5): [ScrollView] › [IntrinsicHeight / Width] ›
/// Flex, its children divided by `SizedBox(spacing)` and Start / End Spacing added as `SizedBox` children
/// (`.divide`, `.addToStart`, `.addToEnd`) as `bare` writes them.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::geom::Axis;
    use crate::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisAlignment, MainAxisSize};
    let p = &n.props;
    let horizontal = crate::model::lays_out_horizontally(n);
    let axis = if horizontal { Axis::Horizontal } else { Axis::Vertical };
    let gap = |cx: &mut crate::layout::BuildCx, v: f32| {
        let v = Some(v as f64);
        if horizontal { compose::sized_box(&mut cx.tree, v, None, None) } else { compose::sized_box(&mut cx.tree, None, v, None) }
    };
    let kids = cx.children(n);
    let mut children = Vec::with_capacity(kids.len() * 2 + 2);
    for (i, k) in kids.into_iter().enumerate() {
        if i > 0 && p.spacing() > 0.0 {
            children.push(gap(cx, p.spacing()));
        }
        children.push(k);
    }
    let (lead, trail) = crate::model::list_padding(cx.project, n);
    if n.inspector.dynamic.is_none() {
        if lead > 0.0 {
            let b = gap(cx, lead);
            children.insert(0, b);
        }
        if trail > 0.0 {
            children.push(gap(cx, trail));
        }
    }
    let min = n.inspector.widget_fields.get("mainAxisSize").is_some_and(|i| i.value == "min");
    let spec = FlexSpec {
        direction: axis,
        main_axis_size: if min { MainAxisSize::Min } else { MainAxisSize::Max },
        main_axis_alignment: match p.main_axis() {
            MainAxis::Start => MainAxisAlignment::Start,
            MainAxis::Center => MainAxisAlignment::Center,
            MainAxis::End => MainAxisAlignment::End,
            MainAxis::SpaceBetween => MainAxisAlignment::SpaceBetween,
            MainAxis::SpaceAround => MainAxisAlignment::SpaceAround,
            MainAxis::SpaceEvenly => MainAxisAlignment::SpaceEvenly,
        },
        cross_axis_alignment: match p.cross_axis() {
            CrossAxis::Start => CrossAxisAlignment::Start,
            CrossAxis::Center => CrossAxisAlignment::Center,
            CrossAxis::End => CrossAxisAlignment::End,
            CrossAxis::Stretch => CrossAxisAlignment::Stretch,
        },
        ..FlexSpec::default()
    };
    let mut b = compose::flex(&mut cx.tree, spec, &children);
    if n.kind == Kind::Flex {
        cx.tree.node_mut(b).origin.flutter = "Flex";
    }
    let sc = p.scroll();
    if sc.intrinsic && n.kind != Kind::Flex {
        b = if n.kind == Kind::Row { compose::intrinsic_height(&mut cx.tree, Some(b)) } else { compose::intrinsic_width(&mut cx.tree, Some(b)) };
    }
    if sc.scrollable {
        let offset = cx.scroll_offset(n.id).unwrap_or(crate::layout::prim::ScrollOffset::Pixels(0.0));
        b = compose::scroll_view_at(&mut cx.tree, axis, offset, Some(b));
        cx.scrollable(n.id, b);
    }
    b
}

/// generateInternalCodeFlex (0x4449f8): the widget in IntrinsicWidth (Column) or IntrinsicHeight (Row), then in a
/// SingleChildScrollView when scrollable (horizontal along a row; `primary: false` on a Column that isn't primary;
/// its physics; its controller when a Scroll To action moves it). A Flex has no intrinsic size. `ind` is where the
/// call is written.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let sc = n.props.scroll();
    let intrinsic = sc.intrinsic && n.kind != Kind::Flex;
    let at = if sc.scrollable { ind + 2 } else { ind };
    let mut c = bare(g, n, at + usize::from(intrinsic));
    if intrinsic {
        c = Call::new(if n.kind == Kind::Row { "IntrinsicHeight" } else { "IntrinsicWidth" }).child_inline(c);
    }
    if !sc.scrollable {
        return c;
    }
    let mut scroll = Call::new("SingleChildScrollView")
        .arg_if(crate::model::lays_out_horizontally(n), "scrollDirection", || "Axis.horizontal".into())
        .arg_if(n.kind == Kind::Column && !sc.primary, "primary", || "false".into());
    if let Some(physics) = sc.physics.dart() {
        scroll = scroll.arg("physics", format!("const {physics}()"));
    }
    scroll
        .arg_if(crate::actions::scroll_targets(g.project).contains(&n.id.to_string()), "controller", || crate::codegen::scroll_controller(n.id))
        .child_line(c)
}

pub const FLEX_ADVANCED: &[super::AdvancedField] = &[("mainAxisSize", "Main Axis Size", crate::model::VarType::String, "max", &["min", "max"], "MainAxisSize")];

pub const ADVANCED: &[super::AdvancedField] = &[
    ("mainAxisSize", "Main Axis Size", crate::model::VarType::String, "max", &["min", "max"], "MainAxisSize"),
    ("textDirection", "Text Direction", crate::model::VarType::String, "ltr", &["ltr", "rtl"], "TextDirection"),
    ("verticalDirection", "Vertical Direction", crate::model::VarType::String, "down", &["down", "up"], "VerticalDirection"),
];

pub fn unwritten(n: &crate::model::Node, setting: &str) -> Option<&'static str> {
    (setting.ends_with(".primary") && !n.props.scroll().scrollable)
        .then_some("the measured Column or Row doesn't scroll: primary is a scroll view's, FlutterFlow writes none")
}

#[cfg(test)]
mod tests {
    use crate::model::{CrossAxis, Kind, MainAxis, Node, Project, ScrollPhysics};
    use serde_json::json;

    /// Scroll actions on a Row, Column or Flex (the agent, an older project) aren't exported: a warning says so,
    /// one per trigger holding actions; a ListView's are exported and don't warn.
    #[test]
    fn scroll_actions_outside_a_list_warn() {
        use crate::model::{Action, ActionFlow, Trigger};
        let p = Project::blank("Scroll");
        let snack = || vec![Action::ShowSnackBar { message: "End".into(), millis: 4000 }];
        for kind in [Kind::Row, Kind::Column, Kind::Flex] {
            let mut n = Node::new(kind);
            n.flows.push(ActionFlow { trigger: Trigger::OnScrolledToEnd, actions: snack() });
            n.flows.push(ActionFlow { trigger: Trigger::OnScrollDirectionChanged, actions: snack() });
            n.flows.push(ActionFlow { trigger: Trigger::OnScrolledToStart, actions: vec![] });
            let got = (crate::widgets::spec(kind).unwrap().rules)(&p, &n);
            let name = kind.label();
            assert_eq!(got, vec![(1, format!("{name}: On Scrolled To End actions aren't exported; only a ListView has this trigger.")),
                (1, format!("{name}: On Scroll Direction Changed actions aren't exported; only a ListView has this trigger."))]);
        }
        let mut list = Node::new(Kind::ListView);
        list.flows.push(ActionFlow { trigger: Trigger::OnScrolledToEnd, actions: snack() });
        assert!((crate::widgets::spec(Kind::ListView).unwrap().rules)(&p, &list).is_empty());
    }

    #[test]
    fn the_schema_tells_every_prop() {
        for (kind, spec) in [(Kind::Row, &super::ROW), (Kind::Column, &super::COLUMN), (Kind::Flex, &super::FLEX)] {
            let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, kind).unwrap();
            let props = schema["props"].as_object().unwrap();
            assert_eq!(props.len(), spec.props.len());
            assert_eq!(props["mainAxisAlignment"]["default"], json!("start"));
            assert_eq!(props["mainAxisAlignment"]["bindable"], json!("main_axis"));
            // A Flex starts centred across (22-flex/03).
            assert_eq!(props["crossAxisAlignment"]["default"], json!(if kind == Kind::Column { "start" } else { "center" }));
            assert_eq!(props["crossAxisAlignment"]["choices"], json!(["start", "end", "center", "stretch"]));
            assert_eq!(props["spacing"]["default"], json!(0.0));
            assert_eq!(props["scrollable"]["default"], json!(false));
            assert_eq!(props["physics"]["default"], serde_json::Value::Null);
            assert_eq!(props["physics"]["nullable"], json!(true));
            assert_eq!(props["startSpacing"]["bindable"], json!("start_spacing"));
            assert_eq!(props.contains_key("primary"), kind == Kind::Column);
            assert_eq!(props.contains_key("direction"), kind == Kind::Flex);
            assert_eq!(props.contains_key("intrinsicHeight"), kind == Kind::Row);
            assert_eq!(props.contains_key("intrinsicWidth"), kind == Kind::Column);
        }
        let flex = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Flex).unwrap();
        assert_eq!(flex["props"]["direction"]["default"], json!("vertical"));
        assert_eq!(flex["props"]["direction"]["bindable"], json!("flex_horizontal"));
        assert_eq!(crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Column).unwrap()["props"]["primary"]["default"], json!(true));
    }

    /// Scrollable turns on from the panel, except over an Expanded child: the change is undone and the panel says so.
    #[test]
    fn scrollable_is_refused_over_an_expanded_child() {
        use crate::app::{FlowApp, LeftTab, RightTab};
        let size = [1500.0, 9000.0];
        for expanded in [false, true] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            let mut project = Project::blank("Scroll");
            let mut column = Node::new(Kind::Column);
            let mut child = Node::new(Kind::Text);
            child.props.flex = u32::from(expanded) as _;
            column.children.push(child);
            let id = column.id;
            project.pages[0].root.children.push(column);
            app.open_project(project, None);
            app.left = LeftTab::Pages;
            app.selected = Some(id);
            app.right = RightTab::Properties;
            for _ in 0..4 { crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]); }
            let output = crate::audit::ui_test::frame(&ctx, &mut app, size, vec![]);
            fn find(shape: &egui::Shape) -> Option<egui::Pos2> {
                match shape {
                    egui::Shape::Text(t) if t.galley.job.text == "Scrollable" => Some(t.pos + egui::vec2(0.0, t.galley.size().y)),
                    egui::Shape::Vec(v) => v.iter().find_map(find),
                    _ => None,
                }
            }
            let below = output.shapes.iter().find_map(|s| find(&s.shape)).expect("the Scrollable row");
            // "Allow scrolling.", the right half of the bar under the label.
            crate::audit::ui_test::click_at(&ctx, &mut app, size, egui::pos2(1386.0, below.y + 20.0));
            assert_eq!(app.project.pages[0].root.find(id).unwrap().props.scroll().scrollable, !expanded);
            assert_eq!(app.toasts.iter().any(|(t, _)| t.starts_with("Change undone")), expanded);
        }
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Flex");
        let mut column = Node::new(Kind::Column);
        column.children.push(Node::new(Kind::Text));
        let mut row = Node::new(Kind::Row);
        row.children.push(Node::new(Kind::Text));
        let mut flex = Node::new(Kind::Flex);
        flex.children.push(Node::new(Kind::Text));
        let (cid, rid, fid) = (column.id, row.id, flex.id);
        p.pages[0].root.children = vec![column, row, flex];
        let set = |p: &mut Project, id: u64, props: serde_json::Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, cid, json!({ "mainAxisAlignment": "spaceBetween", "crossAxisAlignment": "stretch", "scrollable": true, "primary": false,
            "physics": "BouncingScrollPhysics", "spacing": 6, "startSpacing": 10, "endSpacing": 2.5, "intrinsicWidth": true })).unwrap();
        set(&mut p, rid, json!({ "mainAxisAlignment": "end", "spacing": 4, "applyToStartEnd": true, "intrinsicHeight": true })).unwrap();
        set(&mut p, fid, json!({ "direction": "horizontal", "crossAxisAlignment": "center", "scrollable": true, "physics": "NeverScrollableScrollPhysics", "spacing": 3 })).unwrap();
        let c = p.pages[0].root.find(cid).unwrap().props.clone();
        assert_eq!((c.main_axis(), c.cross_axis(), c.scroll().scrollable, c.scroll().primary, c.scroll().physics, c.scroll().intrinsic), (MainAxis::SpaceBetween, CrossAxis::Stretch, true, false, ScrollPhysics::Bouncing, true));
        assert_eq!((c.list_view().start_spacing, c.list_view().end_spacing), (Some(10.0), Some(2.5)));
        assert!(p.pages[0].root.find(fid).unwrap().props.flex_horizontal());
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let column = "SingleChildScrollView(
              primary: false,
              physics: const BouncingScrollPhysics(),
              child:
                IntrinsicWidth(child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
";
        assert!(code.contains(column), "{code}");
        assert!(code.contains("].divide(SizedBox(height: 6.0)).addToStart(SizedBox(height: 10.0)).addToEnd(SizedBox(height: 2.5)),\n"), "{code}");
        assert!(code.contains("IntrinsicHeight(child:\n              Row(\n                mainAxisSize: MainAxisSize.max,\n                mainAxisAlignment: MainAxisAlignment.end,\n                crossAxisAlignment: CrossAxisAlignment.center,\n"), "{code}");
        assert!(code.contains("].divide(SizedBox(width: 4.0)).addToStart(SizedBox(width: 4.0)).addToEnd(SizedBox(width: 4.0)),\n"), "{code}");
        assert!(code.contains("SingleChildScrollView(\n              scrollDirection: Axis.horizontal,\n              physics: const NeverScrollableScrollPhysics(),\n              child:\n                Flex(\n                  direction: Axis.horizontal,\n"), "{code}");
        // The agent reads back what it wrote; the stored fields the props hold aren't shown again.
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(cid).unwrap());
        assert_eq!(view["props"]["physics"], json!("BouncingScrollPhysics"));
        assert_eq!(view["props"]["startSpacing"], json!(10.0));
        assert!(!view["props"].as_object().unwrap().contains_key("scroll") && !view["props"].as_object().unwrap().contains_key("main_axis"), "{view}");
        // Back to unset physics; a wrong name is refused with the choices.
        set(&mut p, cid, json!({ "physics": null, "startSpacing": null })).unwrap();
        let c = p.pages[0].root.find(cid).unwrap().props.clone();
        assert_eq!((c.scroll().physics, c.list_view().start_spacing), (ScrollPhysics::Unset, None));
        let e = set(&mut p, cid, json!({ "mainAxisAlignment": "middle" })).unwrap_err();
        assert!(e.contains("\"mainAxisAlignment\" is one of start, end, center, spaceBetween, spaceAround, spaceEvenly"), "{e}");
        let e = set(&mut p, cid, json!({ "physics": "Bouncing" })).unwrap_err();
        assert!(e.contains("\"physics\" is one of BouncingScrollPhysics"), "{e}");
        let e = set(&mut p, fid, json!({ "direction": "diagonal" })).unwrap_err();
        assert!(e.contains("\"direction\" is one of horizontal, vertical"), "{e}");
    }
}

#[cfg(test)]
mod export_bug_tests {
    use crate::model::{Kind, Node, Project, VarType};

    fn bound(kind: Kind, keys: &[&str]) -> Node {
        let mut n = Node::new(kind);
        n.children.push(Node::new(Kind::Text));
        for key in keys {
            n.props.bindings.insert(key.to_string(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "setting", "ty": "String" })).unwrap());
        }
        n
    }

    /// A text variable on Main Axis Size or an alignment was written as is: Dart refused a String for the enum.
    #[test]
    fn axis_settings_from_a_text_variable_are_read_as_their_enum() {
        let n = bound(Kind::Column, &["main_axis_size", "main_axis", "cross_axis"]);
        let code = crate::codegen::widget_code(&Project::blank("Axis"), &n);
        for (ty, panel) in [("MainAxisSize", "MainAxisSize.max"), ("MainAxisAlignment", "MainAxisAlignment.start"), ("CrossAxisAlignment", "CrossAxisAlignment.start")] {
            assert!(code.contains(&format!("{ty}.values.firstWhere((e) => e.name.toLowerCase() == (AppState.instance.setting).toString().replaceAll(' ', '').toLowerCase(), orElse: () => {panel}),")), "{ty}:\n{code}");
        }
    }

    /// Flex left out Apply to Start & End and Start / End Spacing; variables on them lacked `.toDouble()`.
    #[test]
    fn flex_spacing_at_the_ends_is_exported() {
        let mut flex = Node::new(Kind::Flex);
        flex.children.push(Node::new(Kind::Text));
        *flex.props.spacing_mut() = 6.0;
        flex.props.list_view_mut().start_spacing = Some(10.0);
        flex.props.list_view_mut().end_spacing = Some(2.5);
        let code = crate::codegen::widget_code(&Project::blank("Flex"), &flex);
        assert!(code.contains(".divide(SizedBox(height: 6.0)).addToStart(SizedBox(height: 10.0)).addToEnd(SizedBox(height: 2.5)),"), "{code}");
        let mut row = bound(Kind::Row, &[]);
        for key in ["start_spacing", "end_spacing"] {
            row.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "gap", "ty": "Integer" })).unwrap());
        }
        let code = crate::codegen::widget_code(&Project::blank("Row"), &row);
        assert!(code.contains(".addToStart(SizedBox(width: (AppState.instance.gap).toDouble())).addToEnd(SizedBox(width: (AppState.instance.gap).toDouble())),"), "{code}");
    }

    /// Main Axis Size = min used to be written twice (`mainAxisSize: MainAxisSize.min,` by the widget, then again by
    /// the Additional Properties), and the exported Dart didn't compile.
    #[test]
    fn main_axis_size_min_is_written_once() {
        for kind in [Kind::Row, Kind::Column, Kind::Flex] {
            let mut n = Node::new(kind);
            n.children.push(Node::new(Kind::Text));
            n.inspector.widget_fields.insert("mainAxisSize".into(), crate::bindings::Input::literal(VarType::String, "min"));
            let code = crate::codegen::widget_code(&Project::blank("Axis"), &n);
            assert_eq!(code.matches("mainAxisSize:").count(), 1, "{kind:?}:\n{code}");
            assert!(code.contains("mainAxisSize: MainAxisSize.min,"), "{kind:?}:\n{code}");
        }
    }
}
