//! Container in the widget registry (PLAN_MIGRATION.md, phase 4, family 1): a box with its decoration (colour or
//! gradient, border, corners, shadow, background image), size limits, padding and one child placed by alignment.
//! Card (crate::widgets::card) shares `Gen::radius_code`, `Gen::bound_color`, the "Border Radius" prop and its editor
//! (`Editor::Radius`).

use super::panel::{Cell, Editor, PanelCtx, Row};
use super::{choice_from, choice_value, color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::app::{LUCIDE_CHEVRON_DOWN, LUCIDE_CHEVRON_RIGHT, LUCIDE_SCAN, LUCIDE_SQUARE, MUTED, PANEL2, TEXT};
use crate::codegen::{edge, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, WidgetProps, VarType};
use crate::right::{align_grid_keyed, color_chip, dropdown, lucide_text, size_cell, square_check, sub_section, switch_line, toggle};
use egui::{vec2, Align2, Color32, FontId, RichText, Sense, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Container,
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A box: its size and limits, a fill colour or a gradient, a border, corners, a shadow and a background image; one child placed by alignment, inside the padding.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

/// The panel's choices (label, Flutter name).
/// Border Style: the original's four (Solid, Dotted, Dashed, Dashdotted; shots/chasse-bugs/ff2, D2-1).
const BORDER_STYLES: &[(&str, &str)] = &[("Solid", "solid"), ("Dashed", "dashed"), ("Dotted", "dotted"), ("Dashdotted", "dashdotted")];
const BORDER_STYLE_NAMES: &[&str] = &["solid", "dashed", "dotted", "dashdotted"];
/// The helper a dotted, dashed or dash-dotted border is drawn with (also the focus border's).
pub const STYLED_BORDER_IMPORT: &str = "/«support_dir»/«styled_border_file»";

/// The border's FlutterFlowDashStyle when it isn't solid.
fn dash_style(style: &str) -> Option<&'static str> {
    match style { "Dashed" => Some("dashed"), "Dotted" => Some("dotted"), "Dashdotted" => Some("dashDotted"), _ => None }
}

/// A Container under `root` draws a border that isn't solid.
pub fn uses_styled_border(root: &Node) -> bool {
    root.any(&|n| n.kind == Kind::Container && dash_style(&n.props.container().border_style).is_some() && (n.props.border_width() > 0.0 || n.props.bindings.contains_key("border_width")))
}
const SHAPES: &[&str] = &["rectangle", "circle"];
const CLIPS: &[&str] = &["none", "antiAlias"];
/// Border sides as stored (top, right, bottom, left).
const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];
/// Safe area edges as stored (spec "safe_edges": top, left, right, bottom).
const EDGES: [&str; 4] = ["top", "left", "right", "bottom"];
/// The corners as stored (spec "radii") and as BorderRadius.only names them.
const CORNERS: [&str; 4] = ["topLeft", "topRight", "bottomLeft", "bottomRight"];

/// The size limits: the prop's name, the stored field's key (its ⚙ key, and its unit in spec "<key>_unit").
fn limit(p: &WidgetProps, key: &str) -> f32 {
    let c = p.container();
    match key { "min_width" => c.min_width, "min_height" => c.min_height, "max_width" => c.max_width, _ => c.max_height }
}

fn limit_mut<'a>(p: &'a mut WidgetProps, key: &str) -> &'a mut f32 {
    let c = p.container_mut();
    match key { "min_width" => &mut c.min_width, "min_height" => &mut c.min_height, "max_width" => &mut c.max_width, _ => &mut c.max_height }
}

/// A limit as the agent reads it: a number (0 for none), "infinity", or "<n>%" of the screen.
fn limit_value(p: &WidgetProps, key: &str) -> Value {
    let v = limit(p, key);
    if p.spec.contains_key(&format!("{key}_unit")) { json!(format!("{v}%")) } else if v.is_infinite() { json!("infinity") } else { json!(v) }
}

fn set_limit(p: &mut WidgetProps, name: &str, key: &str, v: Value) -> Result<(), String> {
    let unit = format!("{key}_unit");
    let (value, percent) = match &v {
        Value::Null => (0.0, false),
        Value::String(s) if s == "infinity" => (f32::INFINITY, false),
        Value::String(s) if s.ends_with('%') => (s.trim_end_matches('%').trim().parse::<f32>().map_err(|_| format!("\"{name}\" can't be {v}"))?, true),
        _ => (from(name, v)?, false),
    };
    *limit_mut(p, key) = value;
    if percent { p.spec.insert(unit, "%".into()); } else { p.spec.remove(&unit); }
    Ok(())
}

/// Names on of four switches, as a list.
fn names_on(names: &[&str; 4], on: [bool; 4]) -> Value {
    json!(names.iter().zip(on).filter(|(_, on)| *on).map(|(n, _)| *n).collect::<Vec<_>>())
}

fn names_from(name: &str, names: &[&str; 4], v: Value) -> Result<[bool; 4], String> {
    let list: Vec<String> = from(name, v)?;
    let mut on = [false; 4];
    for item in &list {
        let i = names.iter().position(|n| n == item).ok_or_else(|| format!("\"{name}\" lists some of {}", names.join(", ")))?;
        on[i] = true;
    }
    Ok(on)
}

/// Each corner (spec "radii"), when they are set one by one.
/// `g.radius_code(p)` resolved: every corner, or each one (spec "radii", stored top-left, top-right, bottom-left,
/// bottom-right), clockwise from the top left as a decoration takes them.
pub(super) fn radii(p: &WidgetProps) -> [f64; 4] {
    match corners(p) {
        Some(v) => [v[0] as f64, v[1] as f64, v[3] as f64, v[2] as f64],
        None => [p.radius() as f64; 4],
    }
}

fn corners(p: &WidgetProps) -> Option<Vec<f32>> {
    p.spec.get("radii").map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect()).filter(|v: &Vec<f32>| v.len() == 4)
}

/// "Border Radius": every corner, or each one (spec "radii"), with its ⚙ (Image shares it).
pub(super) const BORDER_RADIUS: PropSpec =
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false,
        help: "every corner, or {\"topLeft\": …, \"topRight\": …, \"bottomLeft\": …, \"bottomRight\": …} for each one", binding: Some("radius"), fields: &["radius", "spec.radii"],
        get: |p| match corners(p) {
            Some(v) => Value::Object(CORNERS.iter().zip(v).map(|(c, r)| (c.to_string(), json!(r))).collect()),
            None => json!(p.radius()),
        },
        set: |p, v| {
            match v {
                Value::Object(o) => {
                    let mut r = [0.0f32; 4];
                    for (k, value) in o {
                        let i = CORNERS.iter().position(|c| *c == k).ok_or_else(|| format!("\"borderRadius\" has the corners {}", CORNERS.join(", ")))?;
                        r[i] = from("borderRadius", value)?;
                    }
                    *p.radius_mut() = r.iter().copied().fold(0.0, f32::max);
                    p.spec.insert("radii".into(), format!("{},{},{},{}", r[0], r[1], r[2], r[3]));
                }
                v => {
                    *p.radius_mut() = from("borderRadius", v)?;
                    p.spec.remove("radii");
                }
            }
            Ok(())
        } };

static PROPS: [PropSpec; 21] = [
    PropSpec { name: "shape", label: "Shape", ty: PropType::Choice(SHAPES), optional: false, help: "a circle has no corners", binding: None, fields: &["circular"],
        get: |p| json!(SHAPES[usize::from(p.circular())]),
        set: |p, v| { *p.circular_mut() = choice_from("shape", &[("rectangle", "rectangle"), ("circle", "circle")], v)? == "circle"; Ok(()) } },
    // Not Flutter's `color`: the stored `color` (a text's colour) is another field. Format 2 can give it the name.
    PropSpec { name: "fillColor", label: "Fill Color", ty: PropType::Color, optional: true, help: "BoxDecoration's color; the gradient's first colour", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("fillColor", v)?; Ok(()) } },
    PropSpec { name: "gradient", label: "Gradient", ty: PropType::Bool, optional: false, help: "a LinearGradient from fillColor at the top to gradientTo at the bottom", binding: None, fields: &["gradient"],
        get: |p| json!(p.gradient()), set: |p, v| { *p.gradient_mut() = from("gradient", v)?; Ok(()) } },
    PropSpec { name: "gradientTo", label: "Gradient To", ty: PropType::Color, optional: true, help: "the gradient's last colour", binding: Some("gradient_to"), fields: &["gradient_to"],
        get: |p| color_value(p.gradient_to()), set: |p, v| { *p.gradient_to_mut() = color_from("gradientTo", v)?; Ok(()) } },
    PropSpec { name: "borderColor", label: "Border Color", ty: PropType::Color, optional: true, help: "", binding: Some("border_color"), fields: &["border_color"],
        get: |p| color_value(p.border_color()), set: |p, v| { *p.border_color_mut() = color_from("borderColor", v)?; Ok(()) } },
    PropSpec { name: "borderWidth", label: "Border Width", ty: PropType::Number, optional: false, help: "0 for no border", binding: Some("border_width"), fields: &["border_width"],
        get: |p| json!(p.border_width()), set: |p, v| { *p.border_width_mut() = from("borderWidth", v)?; Ok(()) } },
    PropSpec { name: "borderStyle", label: "Border Style", ty: PropType::Choice(BORDER_STYLE_NAMES), optional: false, help: "dashed, dotted and dashdotted export «styled_border» (dashes 6, gaps 4, as the original)", binding: None, fields: &["container.border_style"],
        get: |p| choice_value(BORDER_STYLES, &p.container().border_style), set: |p, v| { p.container_mut().border_style = choice_from("borderStyle", BORDER_STYLES, v)?; Ok(()) } },
    PropSpec { name: "borderSides", label: "Border Sides", ty: PropType::Object, optional: false, help: "the sides with a border, among [\"top\", \"right\", \"bottom\", \"left\"]", binding: None, fields: &["container.border_sides"],
        get: |p| names_on(&SIDES, p.container().border_sides), set: |p, v| { p.container_mut().border_sides = names_from("borderSides", &SIDES, v)?; Ok(()) } },
    BORDER_RADIUS,
    PropSpec { name: "elevation", label: "Elevation", ty: PropType::Number, optional: false, help: "the shadow's offset (its blur is 3×); 0 for no shadow", binding: Some("elevation"), fields: &["elevation"],
        get: |p| json!(p.elevation()), set: |p, v| { *p.elevation_mut() = from("elevation", v)?; Ok(()) } },
    PropSpec { name: "boxShadow", label: "Box Shadow", ty: PropType::Bool, optional: false, help: "a shadow even at elevation 0 (as at elevation 2)", binding: None, fields: &["container.box_shadow"],
        get: |p| json!(p.container().box_shadow), set: |p, v| { p.container_mut().box_shadow = from("boxShadow", v)?; Ok(()) } },
    PropSpec { name: "minWidth", label: "Min W", ty: PropType::Number, optional: true, help: "a number, \"infinity\" or \"<n>%\" of the screen; 0 for none", binding: Some("min_width"),
        fields: &["container.min_width", "spec.min_width_unit"],
        get: |p| limit_value(p, "min_width"), set: |p, v| set_limit(p, "minWidth", "min_width", v) },
    PropSpec { name: "minHeight", label: "Min H", ty: PropType::Number, optional: true, help: "a number, \"infinity\" or \"<n>%\" of the screen; 0 for none", binding: Some("min_height"),
        fields: &["container.min_height", "spec.min_height_unit"],
        get: |p| limit_value(p, "min_height"), set: |p, v| set_limit(p, "minHeight", "min_height", v) },
    PropSpec { name: "maxWidth", label: "Max W", ty: PropType::Number, optional: true, help: "a number, \"infinity\" or \"<n>%\" of the screen; 0 for none", binding: Some("max_width"),
        fields: &["container.max_width", "spec.max_width_unit"],
        get: |p| limit_value(p, "max_width"), set: |p, v| set_limit(p, "maxWidth", "max_width", v) },
    PropSpec { name: "maxHeight", label: "Max H", ty: PropType::Number, optional: true, help: "a number, \"infinity\" or \"<n>%\" of the screen; 0 for none", binding: Some("max_height"),
        fields: &["container.max_height", "spec.max_height_unit"],
        get: |p| limit_value(p, "max_height"), set: |p, v| set_limit(p, "maxHeight", "max_height", v) },
    PropSpec { name: "clipBehavior", label: "Clip Content", ty: PropType::Choice(CLIPS), optional: false, help: "", binding: None, fields: &["container.clip"],
        get: |p| json!(CLIPS[usize::from(p.container().clip)]),
        set: |p, v| { p.container_mut().clip = choice_from("clipBehavior", &[("none", "none"), ("antiAlias", "antiAlias")], v)? == "antiAlias"; Ok(()) } },
    PropSpec { name: "image", label: "Background Image", ty: PropType::Text, optional: true, help: "an image asset of the project, covering the box; null for none", binding: None, fields: &["container.background_image"],
        get: |p| if p.container().background_image.is_empty() { Value::Null } else { json!(p.container().background_image) },
        set: |p, v| { p.container_mut().background_image = from::<Option<String>>("image", v)?.unwrap_or_default(); Ok(()) } },
    PropSpec { label: "Child Alignment", help: "where the child sits; {\"x\": …, \"y\": …} for another AlignmentDirectional", ..super::stack::ALIGNMENT },
    PropSpec { name: "animated", label: "Implicit Animated", ty: PropType::Bool, optional: false, help: "an AnimatedContainer (100 ms, easeInOut)", binding: None, fields: &["container.implicit_animated"],
        get: |p| json!(p.container().implicit_animated), set: |p, v| { p.container_mut().implicit_animated = from("animated", v)?; Ok(()) } },
    PropSpec { name: "safeArea", label: "Safe Area", ty: PropType::Bool, optional: false, help: "in a SafeArea", binding: None, fields: &["container.safe_area"],
        get: |p| json!(p.container().safe_area), set: |p, v| { p.container_mut().safe_area = from("safeArea", v)?; Ok(()) } },
    PropSpec { name: "safeAreaEdges", label: "Safe Area", ty: PropType::Object, optional: true, help: "the SafeArea's edges, among [\"top\", \"left\", \"right\", \"bottom\"]; null for all of them", binding: None,
        fields: &["spec.safe_edges"],
        get: |p| match p.spec.get("safe_edges") {
            Some(e) => {
                let on: Vec<bool> = e.split(',').map(|x| x.trim() == "1").collect();
                names_on(&EDGES, [0, 1, 2, 3].map(|i| on.get(i).copied().unwrap_or(false)))
            }
            None => Value::Null,
        },
        set: |p, v| {
            match v {
                Value::Null => { p.spec.remove("safe_edges"); }
                v => {
                    let on = names_from("safeAreaEdges", &EDGES, v)?;
                    p.spec.insert("safe_edges".into(), on.iter().map(|e| if *e { "1" } else { "0" }).collect::<Vec<_>>().join(","));
                }
            }
            Ok(())
        } },
];

/// The Container Properties section (right/strips/container): shape; Width | Height with ⚙, PX | % and ∞; Fill |
/// Border Color ⚙; the corner editor with ⚙ in each corner; Border Width | Elevation ⚙; Border Style; Border Sides;
/// Min / Max W and H with ⚙, PX | % and ∞; Clip Content; Box Shadow, Gradient, Background Image; Child Alignment;
/// Implicit Animated; Safe Area.
static PANEL: [Row; 20] = [
    Row::Editor(Editor::Custom(shape)),
    Row::Editor(Editor::Size),
    Row::Columns([
        Cell::bound("Fill Color", "fill", VarType::Color, Editor::Color("fillColor", "cf", "")),
        Cell::bound("Border Color", "border_color", VarType::Color, Editor::Color("borderColor", "cb", "")),
    ]),
    Row::Editor(Editor::Radius("container-radius")),
    Row::Columns([
        Cell::bound("Border Width", "border_width", VarType::Double, Editor::Number("borderWidth", "border-width")),
        Cell::bound("Elevation", "elevation", VarType::Double, Editor::Number("elevation", "elevation")),
    ]),
    Row::Labeled("Border Style", "", Editor::Choice("borderStyle", BORDER_STYLES)),
    Row::Editor(Editor::Custom(border_sides)),
    Row::Editor(Editor::Custom(limits)),
    Row::Editor(Editor::Custom(clip)),
    Row::Separator,
    Row::Editor(Editor::Custom(box_shadow)),
    Row::Separator,
    Row::Editor(Editor::Custom(gradient)),
    Row::Separator,
    Row::Editor(Editor::Custom(background_image)),
    // Child: foldable, with the child's alignment (X ⚙, Y ⚙, reset, grid).
    Row::Editor(Editor::Custom(child_alignment)),
    Row::Separator,
    Row::Editor(Editor::Custom(implicit_animated)),
    Row::Separator,
    Row::Editor(Editor::Custom(safe_area)),
];

/// Rectangle | Circle.
fn shape(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (glyph, tip, circle) in [(LUCIDE_SQUARE, "Rectangle", false), ('\u{e076}', "Circle", true)] {
                let on = p.circular() == circle;
                let (r, resp) = ui.allocate_exact_size(vec2(36.0, 24.0), Sense::click());
                if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x2C, 0x2E, 0x34)); }
                ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), if on { TEXT } else { MUTED });
                if resp.on_hover_text(tip).clicked() { *p.circular_mut() = circle; }
            }
        });
    });
}

/// Border Sides: four panel icons, each side on or off (lucide panel-top e435, panel-right e431, panel-bottom e42c,
/// panel-left e12a).
fn border_sides(ui: &mut Ui, ctx: &mut PanelCtx) {
    let c = ctx.props.container_mut();
    ui.horizontal(|ui| {
        ui.label(RichText::new("Border Sides").color(MUTED).size(12.5));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    // Laid out from the right: listed in reverse.
                    for (i, glyph, tip) in [(0usize, '\u{e435}', "Top"), (1, '\u{e431}', "Right"), (2, '\u{e42c}', "Bottom"), (3, '\u{e12a}', "Left")].into_iter().rev() {
                        let on = c.border_sides[i];
                        let (r, resp) = ui.allocate_exact_size(vec2(30.0, 24.0), Sense::click());
                        if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x14, 0x15, 0x18)); }
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if on { TEXT } else { MUTED });
                        if resp.on_hover_text(tip).clicked() { c.border_sides[i] = !on; }
                    }
                });
            });
        });
    });
}

/// Min / Max with ⚙, PX | % and ∞ (spec "<key>_unit"); 0 is unset.
fn limits(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let (b, ch) = (&mut *ctx.bindings, ctx.choices);
    for row in [[("Min W", "min_width"), ("Min H", "min_height")], [("Max W", "max_width"), ("Max H", "max_height")]] {
        let p = &mut *ctx.props;
        ui.columns(2, |cols| {
            for (col, (label, key)) in row.into_iter().enumerate() {
                let value = limit(p, key);
                let mut v = (value != 0.0).then_some(value);
                let unit_key = format!("{key}_unit");
                let mut percent = p.spec.get(&unit_key).is_some_and(|u| u == "%");
                let expected = VarType::Double;
                if size_cell(&mut cols[col], ("container-limit", id, key), label, &mut v, &mut percent, |ui| crate::bindings::variable_button(ui, label, id, key, expected, b, ch)) {
                    *limit_mut(p, key) = v.unwrap_or(0.0);
                    if percent { p.spec.insert(unit_key, "%".into()); } else { p.spec.remove(&unit_key); }
                }
            }
        });
    }
}

fn clip(ui: &mut Ui, ctx: &mut PanelCtx) {
    switch_line(ui, "Clip Content", false, &mut ctx.props.container_mut().clip);
}

/// Box Shadow and Gradient: bold, an icon, the switch (right/strips/container).
fn bold_switch(ui: &mut Ui, label: &str, glyph: char, tip: &str, value: &mut bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).font(FontId::new(13.5, crate::render::bold_family())).color(TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            toggle(ui, value);
            ui.add_space(6.0);
            ui.label(lucide_text(glyph, 14.0).color(MUTED)).on_hover_text(tip);
        });
    });
}

fn box_shadow(ui: &mut Ui, ctx: &mut PanelCtx) {
    bold_switch(ui, "Box Shadow", '\u{e0f3}', "Shadow design tokens", &mut ctx.props.container_mut().box_shadow);
}

/// The Gradient switch, then Gradient To ⚙ while it is on.
fn gradient(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, theme) = (ctx.id, ctx.theme);
    let p = &mut *ctx.props;
    bold_switch(ui, "Gradient", '\u{e1dd}', "Gradient colors", p.gradient_mut());
    if p.gradient() {
        crate::bindings::row_keyed(ui, "Gradient To", id, "gradient_to", VarType::Color, ctx.bindings, ctx.choices, |ui| color_chip(ui, ("cg", id), p.gradient_to_mut(), theme, ColorRef::None));
    }
}

/// "Background Image" folding over the project's assets (open while one is set).
fn background_image(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    let bg_open = ui.make_persistent_id(("background-image", ctx.id));
    let mut open = ui.data(|d| d.get_temp::<bool>(bg_open).unwrap_or(!p.container().background_image.is_empty()));
    ui.horizontal(|ui| {
        if ui.add(egui::Label::new(RichText::new("Background Image").font(FontId::new(13.5, crate::render::bold_family())).color(TEXT)).sense(Sense::click())).clicked() { open = !open; }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(lucide_text(if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }, 14.0).color(MUTED)).frame(false)).clicked() { open = !open; }
        });
    });
    ui.data_mut(|d| d.insert_temp(bg_open, open));
    if open {
        let c = p.container_mut();
        let shown = if c.background_image.is_empty() { "None".to_string() } else { crate::media::name(&c.background_image) };
        dropdown(ui, &shown, |ui| {
            if ui.selectable_label(c.background_image.is_empty(), "None").clicked() { c.background_image.clear(); ui.close(); }
            for asset in ctx.assets { if ui.selectable_label(c.background_image == *asset, crate::media::name(asset)).clicked() { c.background_image = asset.clone(); ui.close(); } }
        });
    }
}

fn child_alignment(ui: &mut Ui, ctx: &mut PanelCtx) {
    if sub_section(ui, "", "Child") {
        ui.label(RichText::new("Child Alignment").color(MUTED).size(12.5));
        align_grid_keyed(ui, "child-align-dot", ctx.props.align_mut());
    }
}

fn implicit_animated(ui: &mut Ui, ctx: &mut PanelCtx) {
    let c = ctx.props.container_mut();
    ui.horizontal(|ui| {
        ui.label(RichText::new("Implicit Animated").font(FontId::new(13.5, crate::render::bold_family())).color(TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { toggle(ui, &mut c.implicit_animated); });
    });
}

/// Safe Area: [each edge | all edges], then the switch, as the page's (spec "safe_edges": top, left, right, bottom).
fn safe_area(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    let mut edges: [bool; 4] = p.spec.get("safe_edges").map(|s| {
        let v: Vec<bool> = s.split(',').map(|x| x.trim() == "1").collect();
        [v.first() == Some(&true), v.get(1) == Some(&true), v.get(2) == Some(&true), v.get(3) == Some(&true)]
    }).unwrap_or([true; 4]);
    let mut each = p.spec.contains_key("safe_edges");
    let before = (edges, each);
    let c = p.container_mut();
    ui.horizontal(|ui| {
        ui.label(RichText::new("Safe Area").color(MUTED).size(12.5));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            toggle(ui, &mut c.safe_area);
            ui.add_space(6.0);
            egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (glyph, tip, value) in [(LUCIDE_SCAN, "Independent edges", true), (LUCIDE_SQUARE, "All edges", false)].into_iter().rev() {
                        let on = each == value;
                        let (r, resp) = ui.allocate_exact_size(vec2(30.0, 24.0), Sense::click());
                        if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x14, 0x15, 0x18)); }
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), if on { TEXT } else { MUTED });
                        if resp.on_hover_text(tip).clicked() { each = value; }
                    }
                });
            });
        });
    });
    if each && c.safe_area {
        ui.horizontal(|ui| {
            for (i, name) in ["Top", "Left", "Right", "Bottom"].into_iter().enumerate() { square_check(ui, &mut edges[i], name, MUTED); }
        });
    }
    if (edges, each) != before {
        if each { p.spec.insert("safe_edges".into(), edges.iter().map(|e| if *e { "1" } else { "0" }).collect::<Vec<_>>().join(",")); }
        else { p.spec.remove("safe_edges"); }
    }
}

/// `BoxDecoration(…)`: the background image, the circle, the gradient or the colour, the shadow, the corners, the
/// border, each when set.
fn decoration(g: &Gen, p: &WidgetProps) -> Call {
    let x = p.container();
    let mut d = Call::new("BoxDecoration");
    if !x.background_image.is_empty() {
        d = d.arg("image", format!("DecorationImage(fit: BoxFit.cover, image: Image.asset('assets/images/{}').image)", crate::media::name(&x.background_image).replace('\'', "")));
    }
    d = d.arg_if(p.circular(), "shape", || "BoxShape.circle".into());
    d = if p.gradient() {
        d.arg("gradient", format!("LinearGradient(colors: [{}, {}], begin: AlignmentDirectional(0.0, -1.0), end: AlignmentDirectional(0, 1.0))", g.bound_color(p, "fill", p.fill()), g.bound_color(p, "gradient_to", p.gradient_to())))
    } else {
        d.arg("color", g.bound_color(p, "fill", p.fill()))
    };
    if p.elevation() > 0.0 || p.bindings.contains_key("elevation") || x.box_shadow {
        let elevation = if p.elevation() > 0.0 { p.elevation() } else { 2.0 };
        d = d.arg("boxShadow", format!("[BoxShadow(blurRadius: {:.1}, color: Color(0x33000000), offset: Offset(0.0, {:.1}))]", elevation * 3.0, g.number(p, "elevation", elevation)));
    }
    // Each corner (spec "radii") or its variable, else all of them.
    let rounded = p.radius() > 0.0 || p.bindings.contains_key("radius") || p.spec.contains_key("radii") || crate::right::RADIUS_KEYS.iter().any(|k| p.bindings.contains_key(*k));
    d = d.arg_if(!p.circular() && rounded, "borderRadius", || g.radius_code(p));
    if p.border_width() > 0.0 || p.bindings.contains_key("border_width") {
        let side = format!("BorderSide(color: {}, width: {:.1})", g.bound_color(p, "border_color", p.border_color()), g.number(p, "border_width", p.border_width()));
        // Not solid: the original's FlutterFlowStyledBorder, dashes 6.0 and gaps 4.0 (no dash length for dots), the
        // sides left out as `showTop: false`… (ff2/code/D2-D4/home_page_widget.dart 800-846). It was written solid.
        d = if let Some(style) = dash_style(&x.border_style) {
            let mut parts = vec![format!("side: {side}"), format!("style: {dash_style}.{style}", dash_style = g.names.dash_style)];
            if style != "dotted" { parts.push("dashLength: 6.0".into()); }
            parts.push("dashGap: 4.0".into());
            for (name, on) in ["showTop", "showRight", "showBottom", "showLeft"].iter().zip(x.border_sides) { if !on { parts.push(format!("{name}: false")); } }
            d.arg("border", format!("{styled_border}({})", parts.join(", "), styled_border = g.names.styled_border)).import(STYLED_BORDER_IMPORT)
        } else if x.border_sides == [true; 4] {
            d.arg("border", format!("Border.fromBorderSide({side})"))
        } else {
            let parts: Vec<String> = SIDES.iter().zip(x.border_sides).filter(|(_, on)| *on).map(|(k, _)| format!("{k}: {side}")).collect();
            d.arg("border", format!("Border({})", parts.join(", ")))
        };
    }
    d
}

/// `BoxConstraints(…)` of the limits set: a number, ∞, a share of the screen (%) or a variable.
fn constraints(g: &Gen, p: &WidgetProps) -> Option<String> {
    let limits = [("minWidth", "min_width"), ("minHeight", "min_height"), ("maxWidth", "max_width"), ("maxHeight", "max_height")];
    let parts: Vec<String> = limits.iter().filter_map(|(arg, key)| {
        let v = limit(p, key);
        let value = if let Some(var) = crate::bindings::dart_value(g.project, p, key) { var }
            else if v == 0.0 { return None }
            else if v.is_infinite() { "double.infinity".into() }
            else if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") {
                format!("MediaQuery.sizeOf(context).{} * {:.2}", if key.ends_with("width") { "width" } else { "height" }, v / 100.0)
            } else { format!("{v:.1}") };
        Some(format!("{arg}: {value}"))
    }).collect();
    (!parts.is_empty()).then(|| format!("BoxConstraints({})", parts.join(", ")))
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5): [SafeArea → Padding(insets)] › Container
/// (`layout::compose::container`: ConstrainedBox(tighten(width, height) of `constraints`) › DecoratedBox ›
/// [ClipPath] › Padding(padding + border) › Align(alignment) › child; without child LimitedBox › ConstrainedBox
/// (expand)). The animated one at rest is the same.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, ContainerSpec};
    use crate::layout::geom::{Alignment, Constraints, Edges};
    use crate::layout::tree::{Border, BorderSide, BoxShadow, BoxShape, Decoration};
    let p = &n.props;
    let x = p.container();
    let child = n.children.first().map(|c| cx.child(c));
    let limit = |key: &str| -> Option<f64> {
        let v = limit(p, key);
        if v == 0.0 {
            return None;
        }
        if v.is_infinite() {
            return Some(f64::INFINITY);
        }
        if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") {
            let screen = if key.ends_with("width") { cx.media.size.w } else { cx.media.size.h };
            return Some(screen * ((v as f64 / 100.0) * 100.0).round() / 100.0);
        }
        Some(v as f64)
    };
    let (min_w, min_h, max_w, max_h) = (limit("min_width"), limit("min_height"), limit("max_width"), limit("max_height"));
    let constraints = (min_w.is_some() || min_h.is_some() || max_w.is_some() || max_h.is_some()).then(|| Constraints {
        min_w: min_w.unwrap_or(0.0),
        max_w: max_w.unwrap_or(f64::INFINITY),
        min_h: min_h.unwrap_or(0.0),
        max_h: max_h.unwrap_or(f64::INFINITY),
    });
    // `BoxDecoration(…)` as `decoration()` writes it.
    let rounded = p.radius() > 0.0 || p.spec.contains_key("radii");
    let radius = (!p.circular() && rounded).then(|| match corners(p) {
        // Stored topLeft, topRight, bottomLeft, bottomRight; the decoration takes them clockwise.
        Some(v) => [v[0] as f64, v[1] as f64, v[3] as f64, v[2] as f64],
        None => [p.radius() as f64; 4],
    });
    let border = (p.border_width() > 0.0).then(|| {
        let side = BorderSide::solid(p.border_width() as f64, cx.color(p.border_color()));
        let on = |i: usize| if x.border_sides[i] { side } else { BorderSide::default() };
        Border { top: on(0), right: on(1), bottom: on(2), left: on(3) }
    });
    let shadows = if p.elevation() > 0.0 || x.box_shadow {
        let elevation = if p.elevation() > 0.0 { p.elevation() } else { 2.0 } as f64;
        vec![BoxShadow { color: 0x3300_0000, dx: 0.0, dy: elevation, blur_radius: elevation * 3.0, spread_radius: 0.0 }]
    } else {
        vec![]
    };
    let decoration = Decoration {
        color: (!p.gradient()).then(|| cx.color(p.fill())),
        border,
        border_radius: radius,
        shape: if p.circular() { BoxShape::Circle } else { BoxShape::Rectangle },
        shadows,
        gradient: p.gradient().then(|| vec![cx.color(p.fill()), cx.color(p.gradient_to())]),
    };
    let (width, height) = (cx.dimension(p, "width", p.width_mode, p.width), cx.dimension(p, "height", p.height_mode, p.height));
    let mut b = compose::container(&mut cx.tree, ContainerSpec {
        alignment: child.is_some().then(|| Alignment::new(p.align().x as f64, p.align().y as f64)),
        padding: (p.padding != [0.0; 4]).then(|| crate::layout::wrap::edges(p.padding)),
        decoration: Some(decoration),
        width,
        height,
        constraints,
        clip: x.clip,
        child,
        ..ContainerSpec::default()
    });
    cx.tree.node_mut(b).origin.flutter = if x.implicit_animated { "AnimatedContainer" } else { "Container" };
    if x.safe_area {
        // `SafeArea(top:, left:, right:, bottom:)`: the MediaQuery padding of the edges kept (all when unset).
        let on: Vec<bool> = p.spec.get("safe_edges").map(|e| e.split(',').map(|v| v.trim() == "1").collect()).unwrap_or_default();
        let at = |i: usize| on.get(i).copied().unwrap_or(true);
        let m = cx.media.padding;
        let insets = Edges::ltrb(if at(1) { m.left } else { 0.0 }, if at(0) { m.top } else { 0.0 }, if at(2) { m.right } else { 0.0 }, if at(3) { m.bottom } else { 0.0 });
        b = compose::padding(&mut cx.tree, insets, Some(b));
        cx.tree.node_mut(b).origin.flutter = "SafeArea";
    }
    b
}

/// `Container(…)` or `AnimatedContainer(…)`, in a SafeArea written at the same level when it has one. `ind` is where
/// the call is written (crate::codegen::Gen::child_block).
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let x = p.container();
    let mut c = Call::new(if x.implicit_animated { "AnimatedContainer" } else { "Container" });
    if x.implicit_animated {
        c = c.arg("duration", "const Duration(milliseconds: 100)").arg("curve", "Curves.easeInOut");
    }
    if let Some(w) = g.dimension(p, "width", p.width_mode, p.width) { c = c.arg("width", w); }
    if let Some(h) = g.dimension(p, "height", p.height_mode, p.height) { c = c.arg("height", h); }
    if let Some(limits) = constraints(g, p) { c = c.arg("constraints", limits); }
    c = c.arg_if(x.clip, "clipBehavior", || "Clip.antiAlias".into());
    c = c.arg_call("decoration", decoration(g, p));
    c = c.arg_if(p.padding != [0.0; 4], "padding", || edge(&p.padding));
    c = c.arg_if(!n.children.is_empty(), "alignment", || p.align().dart());
    if let Some(child) = g.child_block(n, ind) { c = c.children(child); }
    if !x.safe_area { return c; }
    // Each edge of the Safe Area (spec "safe_edges": top, left, right, bottom), all of them when unset.
    let safe = match p.spec.get("safe_edges") {
        Some(e) => {
            let on: Vec<bool> = e.split(',').map(|x| x.trim() == "1").collect();
            let at = |i: usize| on.get(i).copied().unwrap_or(true);
            Call::new("SafeArea").inline(format!("top: {}, left: {}, right: {}, bottom: {}", at(0), at(1), at(2), at(3)))
        }
        None => Call::new("SafeArea"),
    };
    safe.child_same(c)
}

#[cfg(test)]
mod tests {
    use crate::model::{Align9, ColorRef, Kind, Node, Project};
    use serde_json::json;

    /// The agent's props of a Container: its compact stored props with the registry's in their place.
    fn agent_view(n: &Node) -> serde_json::Map<String, serde_json::Value> {
        let v = crate::ai_builder::compact_node(n);
        v["props"].as_object().cloned().unwrap_or_default()
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::Container).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["fillColor"]["default"], json!("Secondary Background"));
        assert_eq!(props["fillColor"]["bindable"], json!("fill"));
        assert_eq!(props["shape"]["choices"], json!(["rectangle", "circle"]));
        assert_eq!(props["borderRadius"]["default"], json!(0.0));
        assert_eq!(props["borderSides"]["default"], json!(["top", "right", "bottom", "left"]));
        assert_eq!(props["borderStyle"]["default"], json!("solid"));
        assert_eq!(props["alignment"]["label"], json!("Child Alignment"));
        assert_eq!(props["alignment"]["default"], json!("center"));
        assert_eq!(props["minWidth"]["default"], json!(0.0));
        assert_eq!(props["clipBehavior"]["default"], json!("none"));
        assert_eq!(props["image"]["default"], serde_json::Value::Null);
        assert_eq!(props["safeAreaEdges"]["nullable"], json!(true));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Container");
        let mut boxed = Node::new(Kind::Container);
        boxed.children.push(Node::new(Kind::Text));
        let id = boxed.id;
        p.pages[0].root.children.push(boxed);
        let set = |p: &mut Project, props: serde_json::Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({
            "fillColor": "#FF5722", "borderColor": "Primary", "borderWidth": 2, "borderSides": ["top", "bottom"], "borderStyle": "dashed",
            "borderRadius": { "topLeft": 4, "topRight": 8, "bottomLeft": 12, "bottomRight": 16 }, "elevation": 3, "boxShadow": true,
            "minWidth": "50%", "maxWidth": 200, "maxHeight": 300, "clipBehavior": "antiAlias", "image": "assets/images/photo.png",
            "alignment": "bottomCenter", "animated": true, "safeArea": true, "safeAreaEdges": ["top", "right", "bottom"],
        })).unwrap();
        let stored = p.pages[0].root.find(id).unwrap().props.clone();
        assert_eq!(*stored.fill(), ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]));
        assert_eq!((stored.container().border_sides, stored.container().border_style.as_str()), ([true, false, true, false], "Dashed"));
        assert_eq!((stored.radius(), stored.spec.get("radii").map(String::as_str)), (16.0, Some("4,8,12,16")));
        assert_eq!((stored.container().min_width, stored.spec.get("min_width_unit").map(String::as_str)), (50.0, Some("%")));
        assert_eq!(stored.align(), Align9 { x: 0, y: 1 });
        assert_eq!(stored.spec.get("safe_edges").map(String::as_str), Some("1,0,1,1"));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = "SafeArea(top: true, left: false, right: true, bottom: true, child:
            AnimatedContainer(
              duration: const Duration(milliseconds: 100),
              curve: Curves.easeInOut,
              width: 100.0,
              height: 100.0,
              constraints: BoxConstraints(minWidth: MediaQuery.sizeOf(context).width * 0.50, maxWidth: 200.0, maxHeight: 300.0),
              clipBehavior: Clip.antiAlias,
              decoration: BoxDecoration(
                image: DecorationImage(fit: BoxFit.cover, image: Image.asset('assets/images/photo.png').image),
                color: Color(0xFFFF5722),
                boxShadow: [BoxShadow(blurRadius: 9.0, color: Color(0x33000000), offset: Offset(0.0, 3.0))],
                borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(12.0), bottomRight: Radius.circular(16.0)),
                border: FlutterFlowStyledBorder(side: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), style: FlutterFlowDashStyle.dashed, dashLength: 6.0, dashGap: 4.0, showRight: false, showLeft: false),
              ),
              alignment: AlignmentDirectional(0.0, 1.0),
              child:
";
        assert!(code.contains(expected), "{code}");
        assert!(code.contains("import '/flutter_flow/flutter_flow_styled_border.dart';"), "{code}");
        assert!(crate::codegen::all_files(&p).iter().any(|f| f.path == "lib/flutter_flow/flutter_flow_styled_border.dart"));
        // Dotted has no dash length, Dash Dotted is the original's fourth style, Solid stays a plain Border (ff2, D2).
        for (style, border) in [("dotted", "style: FlutterFlowDashStyle.dotted, dashGap: 4.0, showRight"), ("dashdotted", "style: FlutterFlowDashStyle.dashDotted, dashLength: 6.0, dashGap: 4.0"),
            ("solid", "border: Border(top: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), bottom:")] {
            set(&mut p, json!({ "borderStyle": style })).unwrap();
            let code = crate::codegen::page_file(&p, &p.pages[0]).text;
            assert!(code.contains(border), "{style}: {code}");
            assert_eq!(code.contains("flutter_flow_styled_border.dart"), style != "solid", "{style}");
        }
        // The agent reads back what it wrote, and the stored fields the props hold aren't shown again.
        let view = agent_view(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["borderRadius"], json!({ "topLeft": 4.0, "topRight": 8.0, "bottomLeft": 12.0, "bottomRight": 16.0 }));
        assert_eq!(view["minWidth"], json!("50%"));
        assert_eq!(view["maxWidth"], json!(200.0));
        assert_eq!(view["safeAreaEdges"], json!(["top", "right", "bottom"]));
        assert!(!view.contains_key("spec") && !view.contains_key("container") && !view.contains_key("fill"), "{view:?}");
        // Back to plain: one radius, no limits, a circle, the edges all; the other spec entries stay.
        set(&mut p, json!({ "borderRadius": 8, "minWidth": null, "maxWidth": 0, "shape": "circle", "safeAreaEdges": null, "gradient": true, "gradientTo": null })).unwrap();
        let stored = p.pages[0].root.find(id).unwrap().props.clone();
        assert_eq!((stored.radius(), stored.spec.contains_key("radii"), stored.spec.contains_key("min_width_unit"), stored.spec.contains_key("safe_edges")), (8.0, false, false, false));
        assert!(stored.circular() && stored.gradient());
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("SafeArea(child:\n            AnimatedContainer(\n") && code.contains("constraints: BoxConstraints(maxHeight: 300.0),\n"), "{code}");
        assert!(code.contains("shape: BoxShape.circle,\n                gradient: LinearGradient(colors: [Color(0xFFFF5722), Colors.transparent]"), "{code}");
        // ∞ as the panel's button stores it (f32::INFINITY), read back as "infinity"; "<n>%" with ∞ too.
        let mut props = crate::model::WidgetProps::default();
        let max_width = super::SPEC.props.iter().find(|p| p.name == "maxWidth").unwrap();
        for value in [json!("infinity"), json!("inf%"), json!("12.5%"), json!(0.0), json!(320.0)] {
            (max_width.set)(&mut props, value.clone()).unwrap();
            assert_eq!((max_width.get)(&props), value);
        }
        (max_width.set)(&mut props, serde_json::Value::Null).unwrap();
        assert_eq!(((max_width.get)(&props), props.spec.contains_key("max_width_unit")), (json!(0.0), false));
        let e = set(&mut p, json!({ "borderSides": ["middle"] })).unwrap_err();
        assert!(e.contains("\"borderSides\" lists some of top, right, bottom, left"), "{e}");
        let e = set(&mut p, json!({ "borderRadius": { "top": 3 } })).unwrap_err();
        assert!(e.contains("\"borderRadius\" has the corners topLeft"), "{e}");
        let e = set(&mut p, json!({ "shape": "oval" })).unwrap_err();
        assert!(e.contains("\"shape\" is one of rectangle, circle"), "{e}");
    }
}
