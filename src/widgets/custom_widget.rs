//! CustomWidget in the widget registry (PLAN_MIGRATION.md, phase 4, family 7): a widget of the project's custom code
//! (Custom Code › Widgets, crate::custom), exported as `custom_widgets.<Name>(width:, height:, <parameter>: <value>, …)`
//! (every page and component file imports `/custom_code/widgets/index.dart` as `custom_widgets`, `IMPORT`). Each value
//! is the text the panel keeps by parameter name (`custom_args`, crate::custom::value_dart); an Action parameter is
//! connected to a trigger whose action flow becomes the callback (`() async {…}`, else `null`), and a flow connected so
//! isn't put in a gesture around the widget (`callback_triggers`). With Enforce Width and Height (on for a new one), a
//! `Container(width:, height:)` of the widget's size (a share of the screen, a variable) holds it (`enforced_size`,
//! written by `Gen::node_inner` with the other wrappers). A definition left out of compilation (a warning, `rules`), or
//! none (an error), leaves `const SizedBox.shrink()` and a comment (`MISSING`). Drawing the panel stores nothing
//! (crate::custom::arguments_ui stores a value once edited).

use super::panel::{Editor, PanelCtx, Row, Section};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::app::{MUTED, RED};
use crate::codegen::{pascal, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, Project, SizeMode, Trigger, VarType};
use egui::{RichText, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::CustomWidget,
    label: "Custom Widget",
    new: |_| {},
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| code(g, n, ind).map_or_else(|| super::Code::Line(MISSING.into()), super::Code::Call),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A widget of the project's custom code (Custom Code › Widgets), exported as `custom_widgets.<widgetName>(width:, height:, <parameter>: <value>, …)`. `parameters` are the values by parameter name, each the text the panel keeps (\"Rate us\", \"4\", \"true\", \"[\\\"a\\\"]\", \"{{variable}}\"); an Action parameter's value is the trigger (\"On Tap\", \"On Long Press\"…) whose action flow of this widget becomes the callback. The size is the widget's width / height; with enforceWidthAndHeight a Container of that size holds it.",
    props: &PROPS,
    rules,
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("widget-lucide", '\u{e29c}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

static PROPS: [PropSpec; 3] = [
    // Not `name`: the widget's own name in the tree is the node's.
    PropSpec { name: "widgetName", label: "Custom Widget", ty: PropType::Text, optional: false, help: "the name of the custom code widget (Custom Code › Widgets); one without a definition exports const SizedBox.shrink()",
        binding: None, fields: &["custom_name"], get: |p| json!(p.custom_name()), set: |p, v| { *p.custom_name_mut() = from("widgetName", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "parameters", label: "Parameters", ty: PropType::Object, optional: true,
        help: "the values of the widget's parameters by name, each the text of its value (\"4\", \"true\", \"[\\\"a\\\"]\", \"{{variable}}\"; an Action parameter's is a trigger, \"On Tap\"); an object changes the values it names (null takes one out), null takes them all out",
        binding: None, fields: &["custom_args"], get: super::component_ref::parameters_value, set: |p, v| super::component_ref::set_parameters(p, "parameters", v), ff: None, dart: None },
    PropSpec { name: "enforceWidthAndHeight", label: "Enforce Width and Height", ty: PropType::Bool, optional: false,
        help: "wrap the widget in a Container of its width and height (new widgets: true); off when the widget sizes itself", binding: None,
        fields: &["enforce_custom_widget_dimensions"], get: |p| json!(p.enforce_custom_widget_dimensions()),
        set: |p, v| { *p.enforce_custom_widget_dimensions_mut() = from("enforceWidthAndHeight", v)?; Ok(()) }, ff: None, dart: None },
];

/// The Custom Widget Properties section (05-…-camerarecord-properties-rightpanel.png): Width | Height, each parameter
/// « name [Type] * ⚙ » with its value (a variable as its chip, a Boolean as a switch, a colour as its chip, else typed),
/// each callback under its name as « Open Action Flow Editor · N actions configured », then Enforce Width and Height.
static PANEL: [Row; 3] = [Row::Editor(Editor::Size), Row::Editor(Editor::Custom(panel)), Row::Editor(Editor::Custom(enforce))];

static SECTIONS: [Section; 0] = [];

/// The value's type for its chip's icon.
fn var_type(arg: &crate::custom::Parameter) -> VarType {
    match arg.ty.as_str() {
        "double" => VarType::Double, "int" => VarType::Integer, "bool" => VarType::Boolean, "Color" => VarType::Color, "DateTime" => VarType::DateTime,
        "ImagePath" => VarType::ImagePath, "JSON" | "dynamic" => VarType::Json, _ => VarType::String,
    }
}

fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, sources) = (ctx.id, ctx.custom_code);
    let Some(file) = sources.iter().find(|f| f.category == "Widgets" && f.name == *ctx.props.custom_name()) else {
        // No definition: choose one (the original names it only by its definition).
        let p = &mut *ctx.props;
        egui::ComboBox::from_id_salt(("custom_widget", id)).selected_text(p.custom_name()).show_ui(ui, |ui| {
            for file in sources.iter().filter(|f| f.category == "Widgets") { ui.selectable_value(p.custom_name_mut(), file.name.clone(), &file.name); }
        });
        ui.colored_label(RED, "Missing custom widget definition");
        return;
    };
    let choices = ctx.choices;
    for arg in file.parameters.iter().filter(|arg| arg.ty != "Action") {
        ui.push_id(("custom_widget_parameter", arg.name.as_str()), |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            let variable = crate::model::Variable { required: !arg.nullable, is_list: arg.is_list, ..crate::model::Variable::new(&arg.name, var_type(arg), "") };
            let stored = ctx.props.custom_args().get(&arg.name).cloned();
            let mut value = stored.clone().unwrap_or_default();
            // The ⚙ menu sets it from a variable (stored as `bindings::bound_value`).
            let mut input = crate::bindings::Input { ty: variable.ty, value: String::new(), variable: crate::bindings::bound(&value).map(Box::new) };
            let before = input.variable.clone();
            crate::inspector::parameter_title(ui, &arg.name, &variable, &mut input, choices);
            if input.variable != before { if let Some(b) = &input.variable { value = crate::bindings::bound_value(b); } }
            let bound = crate::bindings::bound(&value);
            let named = value.strip_prefix("{{").and_then(|v| v.strip_suffix("}}")).filter(|v| !v.starts_with("var:")).map(str::to_string);
            if let Some(binding) = bound {
                let chip = crate::bindings::chip(ui, "value", crate::bindings::type_glyph(variable.ty, arg.is_list), &crate::bindings::describe(&binding), false);
                if chip.removed { value.clear(); }
            } else if let Some(name) = named {
                let chip = crate::bindings::chip(ui, "value", crate::bindings::type_glyph(variable.ty, arg.is_list), &name, false);
                if chip.removed { value.clear(); }
            } else if arg.ty == "bool" && !arg.is_list {
                let mut on = value == "true";
                if crate::right::toggle(ui, &mut on).changed() { value = on.to_string(); }
            } else if arg.ty == "Color" && !arg.is_list {
                let hex: String = value.trim_start_matches('#').chars().filter(|c| c.is_ascii_hexdigit()).collect();
                let argb = u32::from_str_radix(&hex, 16).ok().filter(|_| hex.len() == 8).or_else(|| u32::from_str_radix(&hex, 16).ok().filter(|_| hex.len() == 6).map(|v| v | 0xFF00_0000));
                let mut colour = argb.map(|v| crate::model::ColorRef::Custom([(v >> 16) as u8, (v >> 8) as u8, v as u8, (v >> 24) as u8])).unwrap_or(crate::model::ColorRef::None);
                let was = colour.clone();
                crate::right::color_chip(ui, ("custom_widget_colour", id, arg.name.as_str()), &mut colour, ctx.theme, crate::model::ColorRef::None);
                if colour != was {
                    let rgba = match &colour { crate::model::ColorRef::Custom(c) => Some(*c), crate::model::ColorRef::Theme(name) => Some(ctx.theme.color(name, false)), crate::model::ColorRef::None => None };
                    value = rgba.map(|c| format!("#{:02X}{:02X}{:02X}{:02X}", c[3], c[0], c[1], c[2])).unwrap_or_default();
                }
            } else {
                ui.add(egui::TextEdit::singleline(&mut value).desired_width(f32::INFINITY).min_size(egui::vec2(0.0, 30.0)).vertical_align(egui::Align::Center)
                    .hint_text(if arg.nullable { "Optional" } else { "" }));
            }
            // Drawing changes nothing: a value is stored once edited.
            if stored.as_ref() != Some(&value) && !(stored.is_none() && value.is_empty()) { ctx.props.custom_args_mut().insert(arg.name.clone(), value); }
        });
    }
    // The callbacks: each under its name, the flow its trigger runs (an import connects each to its own, « Callback 1 »…).
    let callbacks: Vec<_> = file.parameters.iter().filter(|arg| arg.ty == "Action").collect();
    let count = callbacks.len();
    for (i, arg) in callbacks.into_iter().enumerate() {
        ui.add_space(2.0);
        ui.label(RichText::new(&arg.name).font(egui::FontId::new(13.5, crate::render::bold_family())).color(crate::app::TEXT));
        ui.add_space(4.0);
        let trigger = ctx.props.custom_args().get(&arg.name).and_then(|v| Trigger::from_label(v));
        // Its flow's actions as FlutterFlow counts them (`configured`).
        let actions = trigger.and_then(|t| ctx.flows.iter().find(|f| f.trigger == t)).map(|f| configured(&f.actions)).unwrap_or(0);
        let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 52.0), egui::Sense::click());
        let painter = ui.painter();
        painter.rect(rect, 8, if response.hovered() { crate::app::PANEL2 } else { egui::Color32::TRANSPARENT }, egui::Stroke::new(1.0, egui::Color32::from_rgb(46, 51, 58)), egui::StrokeKind::Inside);
        painter.text(rect.left_top() + egui::vec2(12.0, 17.0), egui::Align2::LEFT_CENTER, "Open Action Flow Editor", egui::FontId::new(13.0, crate::render::bold_family()), crate::app::TEXT);
        let configured = match actions { 0 => "No actions configured".to_string(), 1 => "1 action configured".to_string(), n => format!("{n} actions configured") };
        painter.text(rect.left_top() + egui::vec2(12.0, 36.0), egui::Align2::LEFT_CENTER, configured, egui::FontId::proportional(11.5), MUTED);
        painter.text(egui::pos2(rect.right() - 18.0, rect.center().y), egui::Align2::CENTER_CENTER, "\u{e04d}", egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        if response.clicked() {
            // Not connected yet: its own callback trigger, as an import connects them.
            let trigger = trigger.unwrap_or_else(|| { let t = Trigger::callbacks(count).nth(i).unwrap_or(Trigger::OnTap); ctx.props.custom_args_mut().insert(arg.name.clone(), t.label().to_string()); t });
            ctx.open_flow = Some(trigger);
        }
        ui.add_space(6.0);
    }
}

/// The actions a flow has as FlutterFlow counts them (« 3 actions configured »): those in the branches of a condition
/// too, not the condition itself; the fields one Update State sets in a row are one action (FlutterFlow's single
/// « Update Page State » with its fields, made one step per field).
fn configured(list: &[crate::model::Action]) -> usize {
    use crate::model::Action;
    let state = |a: &Action| match a { Action::Do(call) if call.kind.starts_with("update_") && call.kind.ends_with("_state") => Some(call.kind.clone()), _ => None };
    let mut n = 0;
    let mut previous: Option<String> = None;
    for a in list {
        if matches!(a, Action::Conditional { .. }) {
            previous = None;
        } else {
            let kind = state(a);
            if kind.is_none() || kind != previous { n += 1; }
            previous = kind;
        }
        n += a.branches().into_iter().map(|b| configured(b)).sum::<usize>();
    }
    n
}

fn enforce(ui: &mut Ui, ctx: &mut PanelCtx) {
    ui.add_space(2.0);
    let row = ui.horizontal(|ui| {
        crate::right::square_check(ui, ctx.props.enforce_custom_widget_dimensions_mut(), "Enforce Width and Height", crate::app::TEXT);
        let (r, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, '\u{e0f9}'.to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        ui.interact(r, ui.id().with("enforce_info"), egui::Sense::hover())
    });
    row.inner.on_hover_text("Wrap this custom widget in a Container with the specified width and height. Disable this when the widget handles its own dimensions.");
}

/// The import every page and component file has.
pub const IMPORT: &str = "import '/custom_code/widgets/index.dart' as custom_widgets;";

/// What stands for a widget whose definition is left out of compilation or missing: it keeps its place, empty.
pub const MISSING: &str = "const SizedBox.shrink(), // Missing custom widget definition";

/// `custom_widgets.<Name>(width:, height:, <parameter>: <value>, …)`, on one line without callbacks; with them, the
/// first line ends after the values and each callback follows (`() async {` and its flow's actions, or `null`). None
/// when the definition is left out of compilation or missing (`MISSING`).
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Option<Call> {
    let p = &n.props;
    let project = g.project;
    let file = crate::custom::find(project, "Widgets", p.custom_name()).filter(|f| !f.exclude)?;
    let args: Vec<String> = file.parameters.iter().filter(|arg| arg.ty != "Action").filter_map(|arg| {
        let value = p.custom_args().get(&arg.name).map(String::as_str).unwrap_or("");
        // An icon argument is a widget: the icon chosen (none: an empty box).
        if arg.ty == "Icon" {
            return Some(format!("{}: {}", arg.name, if value.trim().is_empty() { "const SizedBox.shrink()".to_string() } else { format!("Icon({})", crate::icon_picker::dart(value)) }));
        }
        // Nothing given to a parameter the widget's code gives a default (`this.cornerStyle = RadialBarCorner.bothCurve`):
        // its default, as FlutterFlow leaves it out (Ultimate Widget Pack's RadialBarChart took '' for an enum).
        if value.trim().is_empty() && has_default(&file.source, &arg.name) { return None; }
        let value = builder_callbacks(g, n, value, project);
        Some(format!("{}: {}", arg.name, crate::custom::argument_dart(&value, arg, project)))
    }).collect();
    let width = g.dimension(p, "width", p.width_mode, p.width).unwrap_or("null".into());
    let height = g.dimension(p, "height", p.height_mode, p.height).unwrap_or("null".into());
    let mut call = Call::new(&format!("custom_widgets.{}", pascal(&file.name))).inline(format!("width: {width}")).inline(format!("height: {height}"));
    for arg in args {
        call = call.inline(arg);
    }
    let callbacks: Vec<_> = file.parameters.iter().filter(|arg| arg.ty == "Action").collect();
    if callbacks.is_empty() {
        return Some(call.one_line());
    }
    for arg in callbacks {
        let trigger = p.custom_args().get(&arg.name).and_then(|v| Trigger::from_label(v));
        call = match trigger {
            Some(trigger) => {
                // The callback takes the arguments the widget's code declares for it (`Function(String position)?
                // onPositionUpdate`): its flow reads them as action inputs (`{{position}}`).
                let arguments = callback_arguments(&file.source, &arg.name).join(", ");
                let lines = g.block(ind + 1, |g, at| {
                    g.line(at, &format!("{}: ({arguments}) async {{", arg.name));
                    if let Some(flow) = n.flows.iter().find(|f| f.trigger == trigger) { g.actions(at + 1, &flow.actions); }
                    g.line(at, "},");
                });
                call.arg_block(lines)
            }
            // No actions on it: an empty callback, as FlutterFlow writes one (a required `Future Function(String?)`
            // parameter took no `null`).
            None => call.arg(&arg.name, &format!("({}) async {{}}", callback_arguments(&file.source, &arg.name).iter().enumerate().map(|(i, _)| "_".repeat(i + 1)).collect::<Vec<_>>().join(", "))),
        };
    }
    Some(call)
}

/// Whether the widget's constructor gives parameter `name` a default (`this.name = …`).
fn has_default(source: &str, name: &str) -> bool {
    regex::Regex::new(&format!(r"\bthis\.{}\s*=[^=]", regex::escape(name))).is_ok_and(|r| r.is_match(source))
}

/// A Widget Builder's value (`{{builder:…}}`) whose component takes a callback of this custom widget (`{{callback:<trigger>}}`,
/// `ff_import_actions`): the callback written there, its flow run with the component's arguments (GemLuxe's
/// DetailComponent's updateAction updates the page's state with the id and list it is given).
fn builder_callbacks(g: &Gen, n: &Node, value: &str, project: &crate::model::Project) -> String {
    let Some(mut spec) = value.strip_prefix("{{builder:").and_then(|v| v.strip_suffix("}}")).filter(|v| v.contains("{{callback:")).and_then(|j| serde_json::from_str::<serde_json::Value>(j).ok()) else { return value.to_string() };
    let component = spec.get("component").and_then(serde_json::Value::as_u64).and_then(|id| project.components.iter().find(|c| c.id == id));
    let Some(args) = spec.get_mut("args").and_then(serde_json::Value::as_object_mut) else { return value.to_string() };
    for (name, v) in args.iter_mut() {
        let Some(label) = v.as_str().and_then(|s| s.strip_prefix("{{callback:")).and_then(|s| s.strip_suffix("}}")).map(str::to_string) else { continue };
        let names: Vec<String> = component.and_then(|c| c.root.inspector.component_parameters.iter().find(|p| p.name == *name))
            .map(|p| p.action_args.iter().map(|a| crate::codegen::camel(&a.name)).collect()).unwrap_or_default();
        let mut child = g.child();
        if let Some(flow) = Trigger::from_label(&label).and_then(|t| n.flows.iter().find(|f| f.trigger == t)) { child.actions(1, &flow.actions); }
        g.imports.borrow_mut().extend(child.imports.borrow().iter().copied());
        if child.uses_state.get() { g.uses_state.set(true); }
        *v = serde_json::Value::String(format!("{{{{dart:({}) async {{\n  if (!context.mounted) return;\n{}}}}}}}", names.join(", "), child.out));
    }
    format!("{{{{builder:{spec}}}}}")
}

/// The names of the arguments a custom widget's code gives its callback `name` (`final Future Function(String position,
/// int total)? onPositionUpdate;` → position, total); none for `Future Function()?` or a declaration it doesn't find.
pub fn callback_arguments(source: &str, name: &str) -> Vec<String> {
    // Flutter's one-argument callbacks (`final ValueChanged<bool>? onChanged;`: « Custom Switch toggle widget »).
    if let Ok(single) = regex::Regex::new(&format!(r"\b(ValueChanged|ValueSetter)\s*<[^;]*>\s*\??\s+{}\s*;", regex::escape(name))) {
        if single.is_match(source) { return vec!["value".into()]; }
    }
    let Ok(declaration) = regex::Regex::new(&format!(r"Function\s*\(([^()]*)\)\s*\??\s+{}\s*;", regex::escape(name))) else { return vec![] };
    let Some(found) = declaration.captures(source) else { return vec![] };
    found[1].split(',').filter_map(|a| a.trim().trim_start_matches(['{', '[']).trim_end_matches(['}', ']']).split_whitespace().last().map(str::to_string))
        .filter(|a| !a.is_empty()).collect()
}

/// Enforce Width and Height (original custom-widget inspector help at 0x41afec0): the first line of the Container
/// holding the widget, `Container(width: …, height: …, child:`, the size the widget gets (a share of the screen, a
/// variable: Gen::dimension; null when automatic).
pub fn enforced_size(g: &Gen, n: &Node) -> Option<String> {
    if n.kind != Kind::CustomWidget || !n.props.enforce_custom_widget_dimensions() {
        return None;
    }
    let p = &n.props;
    let width = g.dimension(p, "width", p.width_mode, p.width).unwrap_or("null".into());
    let height = g.dimension(p, "height", p.height_mode, p.height).unwrap_or("null".into());
    Some(format!("Container(width: {width}, height: {height}, child:"))
}

/// The triggers the widget's Action parameters are connected to (a custom widget's, a component instance's: crate::
/// widgets::component_ref::callback_triggers): their flows are those callbacks, not gestures around the widget.
pub fn callback_triggers(project: &Project, n: &Node) -> Vec<Trigger> {
    if n.kind == Kind::ComponentRef { return super::component_ref::callback_triggers(project, n); }
    if n.kind != Kind::CustomWidget { return vec![]; }
    let Some(file) = crate::custom::find(project, "Widgets", n.props.custom_name()) else { return vec![] };
    file.parameters.iter().filter(|p| p.ty == "Action")
        .filter_map(|p| n.props.custom_args().get(&p.name).and_then(|v| Trigger::from_label(v)))
        .collect()
}

/// A custom widget whose definition is left out of compilation ("Exclude from compilation"): the export leaves an empty
/// space (`MISSING`), a warning says so.
fn rules(project: &Project, n: &Node) -> Vec<(u8, String)> {
    match crate::custom::find(project, "Widgets", n.props.custom_name()) {
        Some(file) if file.exclude => vec![(1, format!("Custom widget '{}' is excluded from compilation: the export leaves an empty space.", file.name))],
        _ => vec![],
    }
}

/// A custom widget naming no widget of the custom code. crate::custom::project_errors checks it with the project's
/// other custom code (its messages are sorted), so it stays there rather than in the kind's rules.
pub fn missing_definition(project: &Project, n: &Node) -> Option<String> {
    (n.kind == Kind::CustomWidget && crate::custom::find(project, "Widgets", n.props.custom_name()).is_none()).then(|| match n.props.custom_name().as_str() {
        "" => "Custom widget has no definition selected: choose one of the project's custom widgets".to_string(),
        name => format!("Custom widget '{name}' has no definition"),
    })
}

/// Enforce Width and Height without a width or a height (original inspector messages at 0x4090bd0, 0x3e82300 and
/// 0x3cedae0), checked by crate::custom::project_errors.
pub fn dimension_error(node: &Node) -> Option<&'static str> {
    if node.kind != Kind::CustomWidget || !node.props.enforce_custom_widget_dimensions() {
        return None;
    }
    // A size set from a variable, or given as null on purpose (FlutterFlow's constant NULL), is set.
    let unset = |axis: &str, mode: SizeMode| mode == SizeMode::Auto && !node.props.bindings.contains_key(axis) && !node.props.spec.contains_key(&format!("{axis}_null"));
    match (unset("width", node.props.width_mode), unset("height", node.props.height_mode)) {
        (true, true) => Some("Dimensions not specified for custom code widget. Set a width and height, or uncheck 'Enforce Width and Height'."),
        (true, false) => Some("Width not specified for custom code widget. Set a width, or uncheck 'Enforce Width and Height'."),
        (false, true) => Some("Height not specified for custom code widget. Set a height, or uncheck 'Enforce Width and Height'."),
        (false, false) => None,
    }
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `custom_widgets.<Name>(width:, height:,
/// …)` runs the project's own code, which the canvas can't run: its Width and Height (Fill: the room; automatic: 220 ×
/// 100) within the constraints, painted as the original's builder placeholder (`platform_paint`). Enforce Width and Height puts
/// it in `Container(width:, height:)` (`custom_widget::enforced_size`, inside its padding); a widget left out of
/// compilation or without definition is `const SizedBox.shrink()`.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::reserved::Dim;
    use crate::model::SizeMode;
    use crate::layout::{compose, reserved};
    let p = &n.props;
    if crate::custom::find(cx.project, "Widgets", p.custom_name()).filter(|f| !f.exclude).is_none() && cx.mode == crate::layout::Mode::Exact {
        return compose::sized_box_shrink(&mut cx.tree, None);
    }
    let s = |mode: SizeMode, value: f32, key: &str, auto: f64| match mode {
        SizeMode::Fixed if p.spec.get(key).is_some_and(|u| u == "%") => Dim::Fixed((if key.starts_with('w') { cx.media.size.w } else { cx.media.size.h }) * value as f64 / 100.0),
        SizeMode::Fixed => Dim::Fixed(value as f64),
        SizeMode::Fill => Dim::Max,
        SizeMode::Auto => Dim::Fixed(auto),
    };
    let rule = reserved::RuleBox { w: s(p.width_mode, p.width, "width_unit", 220.0), h: s(p.height_mode, p.height, "height_unit", 100.0) };
    let widget = compose::single(&mut cx.tree, crate::layout::prim::Prim::Custom(std::rc::Rc::new(rule)), None, "RenderBox");
    let widget = reserved::painted(cx, n, widget, 0);
    if !p.enforce_custom_widget_dimensions() {
        return widget;
    }
    let (width, height) = reserved::dims(cx, p);
    compose::container(&mut cx.tree, compose::ContainerSpec { width, height, child: Some(widget), ..Default::default() })
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::CustomWidget).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::PROPS.len());
        assert_eq!((&props["widgetName"]["default"], &props["parameters"]["default"], &props["enforceWidthAndHeight"]["default"]), (&json!(""), &json!({}), &json!(true)));
    }

    /// The agent's widget name, parameter values (a callback connected to a trigger) and Enforce Width and Height reach
    /// the exported call; a wrong value is refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = crate::custom::sample_project();
        let w = Node::new(Kind::CustomWidget);
        let id = w.id;
        p.pages[0].root.children.push(w);
        let set = |p: &mut crate::model::Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "widgetName": "WelcomeCard", "parameters": { "caption": "Hi there" }, "width": 120.0, "width_mode": "Fixed", "height": 40.0, "height_mode": "Fixed" })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Container(width: 120.0, height: 40.0, child:\n") && code.contains("custom_widgets.WelcomeCard(width: 120.0, height: 40.0, caption: 'Hi there'),"), "{code}");
        set(&mut p, json!({ "enforceWidthAndHeight": false, "parameters": { "caption": 7 } })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(!code.contains("Container(width: 120.0, height: 40.0, child:") && code.contains("custom_widgets.WelcomeCard(width: 120.0, height: 40.0, caption: '7'),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["widgetName"], &view["props"]["parameters"], &view["props"]["enforceWidthAndHeight"]), (&json!("WelcomeCard"), &json!({ "caption": "7" }), &json!(false)));
        assert!(!view["props"].as_object().unwrap().contains_key("custom_name"), "{view}");
        set(&mut p, json!({ "widgetName": "Gone" })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains(super::MISSING));
        assert!(set(&mut p, json!({ "enforceWidthAndHeight": "yes" })).is_err());
    }

    /// Enforce Width and Height reads % and the size's variable; a flow connected to a callback (On Long Press) isn't also
    /// a gesture around the widget; a definition left out of compilation gives a warning.
    #[test]
    fn enforced_size_callbacks_and_excluded_definitions() {
        use crate::model::{Action, ActionFlow, Trigger, VarType, Variable};
        let mut p = crate::custom::sample_project();
        p.app_state.push(Variable::new("value", VarType::Double, "4"));
        let file = p.custom_code.iter_mut().find(|f| f.name == "WelcomeCard").unwrap();
        file.parameters.push(crate::custom::Parameter { name: "onClear".into(), ty: "Action".into(), ..Default::default() });
        let mut w = Node::new(Kind::CustomWidget);
        *w.props.custom_name_mut() = "WelcomeCard".into();
        w.props.custom_args_mut().insert("onClear".into(), "On Long Press".into());
        w.props.width = 50.0;
        w.props.width_mode = crate::model::SizeMode::Fixed;
        w.props.spec.insert("width_unit".into(), "%".into());
        w.props.bindings.insert("height".into(), serde_json::from_value(json!({ "source": "AppState", "name": "value" })).unwrap());
        w.flows.push(ActionFlow { trigger: Trigger::OnLongPress, actions: vec![Action::ShowSnackBar { message: "Cleared".into(), millis: 4000 }] });
        let id = w.id;
        p.pages[0].root.children.push(w);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Container(width: MediaQuery.sizeOf(context).width * 0.50, height: (value).toDouble(), child:\n"), "{code}");
        assert!(!code.contains("onLongPress:") && code.contains("onClear: () async {"), "{code}");
        let node = p.pages[0].root.find(id).unwrap();
        assert!(super::rules(&p, node).is_empty());
        p.custom_code.iter_mut().find(|f| f.name == "WelcomeCard").unwrap().exclude = true;
        let node = p.pages[0].root.find(id).unwrap();
        assert_eq!(super::rules(&p, node), [(1, "Custom widget 'WelcomeCard' is excluded from compilation: the export leaves an empty space.".to_string())]);
    }

    /// Selecting a custom widget (its panel drawn) leaves its parameter values as they are: none is added empty.
    #[test]
    fn selecting_a_custom_widget_changes_nothing() {
        use crate::app::{FlowApp, LeftTab, RightTab};
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut p = crate::custom::sample_project();
        let file = p.custom_code.iter_mut().find(|f| f.name == "WelcomeCard").unwrap();
        file.parameters.push(crate::custom::Parameter { name: "subtitle".into(), ..Default::default() });
        let mut w = Node::new(Kind::CustomWidget);
        *w.props.custom_name_mut() = "WelcomeCard".into();
        let id = w.id;
        p.pages[0].root.children.push(w);
        app.open_project(p, None);
        let before = app.project.clone();
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        for _ in 0..3 { crate::audit::ui_test::frame(&ctx, &mut app, [1500.0, 2000.0], vec![]); }
        assert_eq!(app.project.pages[0].root.find(id).unwrap().props.custom_args(), before.pages[0].root.find(id).unwrap().props.custom_args());
    }
}
