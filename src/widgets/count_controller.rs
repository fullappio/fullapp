//! CountController in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): the export's
//! FlutterFlowCountController in a Container (Container Properties), its count kept in `_values`
//! (crate::widgets::value): the step and limits, the decrement / increment icons and colours, the count's text style
//! (the text block's props, shared with Text: crate::widgets::text) and the content padding.
//!
//! Older projects kept the limits in the stored `min` / `max` behind `limit`: they are exported while Minimum and
//! Maximum are unset, and the panel moves them there when edited. An icon from a String variable keeps the icon set.

use super::panel::{Editor, PanelCtx, Row, Section};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{color_from, color_value, from, icon::ICON_HELP, value, PropSpec, PropType, WidgetSpec};
use crate::codegen::{color, edge, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, TextAlignment, VarType};
use egui::Ui;
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::CountController,
    label: "CountController",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    // Its box's Shape (circle) and Gradient (83-counter-button: the Container's own fields, its colours, stops and type in
    // the spec, crate::layout_props::container_gradient), and the increment icon's own size.
    stored: &["limit", "min", "max", "circular", "gradient", "gradient_to", "spec.gradient_colors", "spec.gradient_stops", "spec.gradient_type",
        "spec.gradient_radius", "spec.gradient_angle", "spec.inc_icon_size"],
    description: "A count with decrement and increment buttons in a box, between optional limits; the page keeps the count and its On Changed actions run on each change. count can come from an Integer variable (binding \"value\").",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e92b}'),
    value: Some(super::WidgetValue { ty: crate::model::VarType::Double, initial: Some(super::number_value), focus: false }),
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    *p.style_mut() = "Title Large".into();
    p.button_mut().font_weight = 600;
    *p.value_mut() = 0.0;
    *p.step_mut() = 1.0;
    *p.min_mut() = 0.0;
    *p.max_mut() = 10.0;
    // 80-counter-button/04…07: the count in Primary Text, the box 120 × 40, Border Color, Border Width and
    // Elevation empty.
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.radius_mut() = 8.0;
    p.width_mode = SizeMode::Fixed;
    p.width = 120.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 40.0;
}

/// A limit (Minimum, Maximum): unset or a whole number.
macro_rules! limit {
    ($name:literal, $label:literal, $key:literal, $field:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Number, optional: true, help: "null for none", binding: Some($key), fields: &[concat!("form.", stringify!($field))],
            get: |p| json!(p.form().$field), set: |p, v| { p.form_mut().$field = from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

/// An icon of the buttons.
macro_rules! button_icon {
    ($name:literal, $label:literal, $key:literal, $field:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Text, optional: false, help: ICON_HELP, binding: Some($key), fields: &[concat!("form.", stringify!($field))],
            get: |p| json!(p.form().$field), set: |p, v| { p.form_mut().$field = from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

/// A colour of the buttons.
macro_rules! button_color {
    ($name:literal, $label:literal, $help:literal, $key:literal, $field:ident) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: Some($key), fields: &[concat!("form.", stringify!($field))],
            get: |p| color_value(&p.form().$field), set: |p, v| { p.form_mut().$field = color_from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}

static PROPS: [PropSpec; 30] = [
    // Not `value`: Flutter's name for the count.
    PropSpec { name: "count", label: "Initial Count", ty: PropType::Number, optional: false,
        help: "Flutter's count: the count at the start (and in the editor) when it has no variable; the page then keeps it (a whole number)",
        binding: Some("value"), fields: &["value"], get: |p| json!(p.value()), set: |p, v| { *p.value_mut() = from("count", v)?; Ok(()) }, ff: Some("countController.initialCountValue"), dart: None },
    // Not `step`: the name Flutter gives it.
    PropSpec { name: "stepSize", label: "Step Size", ty: PropType::Integer, optional: false, help: "a whole number; less than 1 counts by 1", binding: None, fields: &["step"],
        get: |p| value::whole(p.step()), set: |p, v| { *p.step_mut() = from("stepSize", v)?; Ok(()) }, ff: Some("countController.stepSizeValue"), dart: None },
    limit!("minimum", "Minimum", "count_min", count_min).with_ff("countController.minimumValue"),
    limit!("maximum", "Maximum", "count_max", count_max).with_ff("countController.maximumValue"),
    button_icon!("decrementIcon", "Decrement Icon", "decrement_icon", decrement_icon),
    button_icon!("incrementIcon", "Increment Icon", "increment_icon", increment_icon),
    PropSpec { name: "iconSize", label: "Icon Size", ty: PropType::Number, optional: false, help: "both icons' size", binding: Some("control_icon_size"), fields: &["form.control_icon_size"],
        get: |p| json!(p.form().control_icon_size), set: |p, v| { p.form_mut().control_icon_size = from("iconSize", v)?; Ok(()) }, ff: None, dart: None },
    button_color!("decrementColor", "Decrement Icon › Icon Color", "", "decrement_color", decrement_color),
    button_color!("incrementColor", "Increment Icon › Icon Color", "", "increment_color", increment_color),
    button_color!("disabledColor", "Disabled Icon Color", "an icon at its limit", "disabled_icon_color", disabled_icon_color).with_ff("countController.disabledColorValue"),
    PropSpec { help: "Flutter's textStyle: a theme text style; empty for Title Large", ..THEME_STYLE },
    PropSpec { help: "the count's colour", ..COLOR },
    FONT_SIZE,
    FONT_WEIGHT,
    BOLD,
    FONT_FAMILY,
    ITALIC,
    UNDERLINE,
    LINE_THROUGH,
    LETTER_SPACING,
    LINE_HEIGHT,
    PropSpec { help: "the count's alignment (textAlign)", ..TEXT_ALIGN },
    PropSpec { help: "the count's overflow (overflow)", ..OVERFLOW },
    SHADOWS,
    PropSpec { name: "contentPadding", label: "Content Padding", ty: PropType::Object, optional: false, help: "around the count, between the buttons: [start, top, end, bottom]", binding: None,
        fields: &["form.content_padding"], get: |p| json!(p.form().content_padding), set: |p, v| { p.form_mut().content_padding = from("contentPadding", v)?; Ok(()) }, ff: None, dart: None },
    // Container Properties. Not `fill`, `border_color`, `border_width` nor `radius`: Flutter's names (the box's
    // BoxDecoration).
    PropSpec { name: "fillColor", label: "Fill Color", ty: PropType::Color, optional: true, help: "the box's colour; null for Secondary Background", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("fillColor", v)?; Ok(()) }, ff: Some("countController.containerProps.boxDecoration.colorValue"), dart: None },
    PropSpec { name: "borderColor", label: "Border Color", ty: PropType::Color, optional: true, help: "null for none", binding: Some("border_color"), fields: &["border_color"],
        get: |p| color_value(p.border_color()), set: |p, v| { *p.border_color_mut() = color_from("borderColor", v)?; Ok(()) }, ff: Some("countController.containerProps.boxDecoration.borderColorValue"), dart: None },
    PropSpec { name: "borderWidth", label: "Border Width", ty: PropType::Number, optional: false, help: "", binding: None, fields: &["border_width"],
        get: |p| json!(p.border_width()), set: |p, v| { *p.border_width_mut() = from("borderWidth", v)?; Ok(()) }, ff: Some("countController.containerProps.boxDecoration.borderWidthValue"), dart: None },
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "every corner", binding: None, fields: &["radius"],
        get: |p| json!(p.radius()), set: |p, v| { *p.radius_mut() = from("borderRadius", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "elevation", label: "Elevation", ty: PropType::Number, optional: false, help: "the box's shadow", binding: Some("elevation"), fields: &["elevation"],
        get: |p| json!(p.elevation()), set: |p, v| { *p.elevation_mut() = from("elevation", v)?; Ok(()) }, ff: Some("countController.containerProps.elevationValue"), dart: None },
];

/// The Count Controller Properties (80-counter-button/02, 03): Initial Count ⚙ | Step Size, Minimum ⚙ | Maximum ⚙;
/// then the Style Properties, the Count Text Style with Content Padding, the Container Properties and Gradient.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(count_limits))];
static SECTIONS: [Section; 4] = [
    Section::Titled("Style Properties", "decrement increment icon size color disabled", &[Row::Editor(Editor::Custom(style_properties))]),
    Section::Titled("Count Text Style", "text style font content padding", &[Row::Editor(Editor::Custom(count_text))]),
    Section::Titled("Container Properties", "width height fill border radius elevation", &[Row::Editor(Editor::Custom(container))]),
    Section::Untitled("gradient", &[Row::Editor(Editor::Custom(gradient))]),
];

/// Initial Count ⚙ | Step Size (whole numbers), then Minimum ⚙ | Maximum ⚙ (empty while unset); the older projects'
/// limits show there and move to them when edited.
fn count_limits(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    fine::body(ui, |ui, lay| {
        let r = b::right(lay);
        let (value, step) = (ctx.props.value(), ctx.props.step());
        if let Some(Some(v)) = b::number(ui, lay, ctx, lay.x, HALF, "Initial Count", Some(("value", VarType::Integer)), Some(value), true) { *ctx.props.value_mut() = v; }
        if let Some(Some(v)) = b::number(ui, lay, ctx, r, HALF, "Step Size", None, Some(step), true) { *ctx.props.step_mut() = v; }
        lay.next(ROW);
        let p = &*ctx.props;
        let legacy = p.limit() && p.form().count_min.is_none() && p.form().count_max.is_none();
        let (min, max) = if legacy { (Some(p.min()), Some(p.max())) } else { (p.form().count_min, p.form().count_max) };
        let new_min = b::number(ui, lay, ctx, lay.x, HALF, "Minimum", Some(("count_min", VarType::Integer)), min, true);
        let new_max = b::number(ui, lay, ctx, r, HALF, "Maximum", Some(("count_max", VarType::Integer)), max, true);
        if new_min.is_some() || new_max.is_some() {
            let f = ctx.props.form_mut();
            f.count_min = new_min.unwrap_or(min);
            f.count_max = new_max.unwrap_or(max);
            *ctx.props.limit_mut() = false;
        }
        lay.next(ROW);
        lay.space(-2.0);
    });
}

/// Style Properties (80-counter-button/03, 04): « Decrement Icon ⚙ » and « Increment Icon ⚙ » folding their icon, Icon
/// Size ⚙ | Icon Color ⚙; Disabled Icon Color ⚙.
fn style_properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    fine::body(ui, |ui, lay| {
        // 80-counter-button/03: the first sub-head 36 under the section's title.
        lay.y += 6.0;
        for decrement in [true, false] {
          // Each icon's rows in a scope of their own: the two « Icon Size » fields keep their ids apart.
          ui.push_id(decrement, |ui| {
            let (title, icon_key, color_key) = if decrement { ("Decrement Icon", "decrement_icon", "decrement_color") } else { ("Increment Icon", "increment_icon", "increment_color") };
            if b::sub_head(ui, lay, ctx, title, Some((icon_key, VarType::String))) {
                lay.y -= 4.0;
                let r = b::field(lay, lay.x, HALF).translate(egui::vec2(0.0, -22.0));
                let f = ctx.props.form_mut();
                let icon = if decrement { &mut f.decrement_icon } else { &mut f.increment_icon };
                b::icon(ui, r, ("cc-icon", title, ctx.id), icon, ctx.custom_icons, false);
                lay.next(32.0 - 9.0 + 6.0);
                // Each icon its own size (80-counter-button/03): the increment's kept under « inc_icon_size » once it
                // differs.
                let (key, size) = if decrement { ("control_icon_size", ctx.props.form().control_icon_size) } else { ("inc_icon_size", increment_size(ctx.props)) };
                if let Some(Some(v)) = b::number(ui, lay, ctx, lay.x, HALF, "Icon Size", Some((key, VarType::Double)), Some(size), false) {
                    if decrement { ctx.props.form_mut().control_icon_size = v; } else { ctx.props.spec.insert("inc_icon_size".into(), v.to_string()); }
                }
                let mut c = if decrement { ctx.props.form().decrement_color.clone() } else { ctx.props.form().increment_color.clone() };
                let x = b::right(lay);
                if b::color(ui, lay, ctx, x, "Icon Color", Some((color_key, VarType::Color)), &mut c) {
                    if decrement { ctx.props.form_mut().decrement_color = c; } else { ctx.props.form_mut().increment_color = c; }
                }
                lay.next(ROW);
                // 80-counter-button/03: the next sub-head 69 under « Icon Size ».
                if decrement { lay.space(6.0); }
            }
          });
        }
        let mut c = ctx.props.form().disabled_icon_color.clone();
        if b::color(ui, lay, ctx, lay.x, "Disabled Icon Color", Some(("disabled_icon_color", VarType::Color)), &mut c) { ctx.props.form_mut().disabled_icon_color = c; }
        lay.next(ROW);
        // 80-counter-button/03: Count Text Style 40 under Disabled Icon Color's value.
        lay.space(-14.0);
    });
}

/// Count Text Style (80-counter-button/03…05): the text block without Styling, then Content Padding.
fn count_text(ui: &mut Ui, ctx: &mut PanelCtx) {
    super::fine::body(ui, |ui, lay| {
        super::fine::text_block(ui, lay, ctx, super::fine::TextBlock { styling: false, color: "Primary Text" });
        let mut pad = ctx.props.form().content_padding;
        if super::form_b::padding_at(ui, lay, ctx, &["Content", "Padding"], "cc-content-padding", &mut pad, 59.0) { ctx.props.form_mut().content_padding = pad; }
    });
}

/// Container Properties (05…07): the shape (rectangle | circle), Width ⚙ | Height ⚙ (PX | %, ∞), Fill Color ⚙,
/// Border Color ⚙, Border Radius, Border Width ⚙ | Elevation ⚙.
fn container(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    fine::body(ui, |ui, lay| {
        let shape = egui::Rect::from_min_size(egui::pos2(lay.x, lay.y - 2.0), egui::vec2(80.0, 32.0));
        let circle = ctx.props.circular();
        if let Some(i) = crate::layout_props::bar(ui, egui::Id::new(("cc-shape", ctx.id)), shape, &[crate::app::LUCIDE_SQUARE, '\u{e076}'], &["Rectangular Shape", "Circular Shape"], usize::from(circle)) {
            *ctx.props.circular_mut() = i == 1;
        }
        lay.next(31.0);
        b::size_pair(ui, lay, ctx);
        for (label, key) in [("Fill Color", "fill"), ("Border Color", "border_color")] {
            let mut c = if key == "fill" { ctx.props.fill().clone() } else { ctx.props.border_color().clone() };
            if b::color(ui, lay, ctx, lay.x, label, Some((key, VarType::Color)), &mut c) {
                if key == "fill" { *ctx.props.fill_mut() = c; } else { *ctx.props.border_color_mut() = c; }
            }
            lay.next(ROW);
        }
        if !ctx.props.circular() { b::radius(ui, lay, ctx); }
        let r = b::right(lay);
        let bw = (ctx.props.border_width() > 0.0).then_some(ctx.props.border_width());
        if let Some(v) = b::number(ui, lay, ctx, lay.x, HALF, "Border Width", Some(("border_width", VarType::Double)), bw, false) { *ctx.props.border_width_mut() = v.unwrap_or(0.0).max(0.0); }
        let el = (ctx.props.elevation() > 0.0).then_some(ctx.props.elevation());
        if let Some(v) = b::number(ui, lay, ctx, r, HALF, "Elevation", Some(("elevation", VarType::Double)), el, false) { *ctx.props.elevation_mut() = v.unwrap_or(0.0).max(0.0); }
        lay.next(ROW);
        lay.space(-2.0);
    });
}

/// Gradient (08): the Container's own section (crate::layout_props::container_gradient), its head a switch.
fn gradient(ui: &mut Ui, ctx: &mut PanelCtx) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let x = ui.max_rect().left();
    let w = ui.available_width();
    let top = ui.cursor().top() - 1.0;
    let colors = crate::layout_props::gradient_colors(ctx.props).len() as f32;
    let h = if ctx.props.gradient() { 371.0 + 68.0 * (colors - 2.0) } else { 53.0 };
    let at = crate::layout_props::At { x, w, node: ctx.id };
    crate::layout_props::container_gradient(ui, at, top, ctx.props, ctx.theme, ctx.bindings, ctx.choices);
    ui.allocate_exact_size(egui::vec2(w, (top + h - ui.cursor().top()).max(0.0)), egui::Sense::hover());
}

/// The increment icon's size: its own once set, else the decrement icon's.
fn increment_size(p: &crate::model::WidgetProps) -> f32 {
    p.spec.get("inc_icon_size").and_then(|v| v.parse().ok()).unwrap_or(p.form().control_icon_size)
}

/// The counter in its box (right/counterbutton): `Container(…, child:`, then FlutterFlowCountController on one line
/// (the count, updateCount keeping it then running the actions, the step, the limits, the icons, their size and
/// colours, the text style, the content padding), then `),`.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    let bound = |key: &str| crate::bindings::dart_value(g.project, p, key);
    let count = bound("value").map(|v| format!("({v}).toInt()")).unwrap_or_else(|| format!("(_values['{}'] as int?) ?? {}", n.id, p.value() as i64));
    let (head, body) = value::on_changed(g, n, "c");
    // Minimum / Maximum, or their variables, or the older projects' limits.
    let minimum = bound("count_min").or_else(|| f.count_min.or(p.limit().then_some(p.min())).map(|v| (v as i64).to_string()));
    let maximum = bound("count_max").or_else(|| f.count_max.or(p.limit().then_some(p.max())).map(|v| (v as i64).to_string()));
    let mut counter = Call::new(g.names.count_controller).one_line()
        .arg("count", count)
        .arg_callback("updateCount", head, body)
        .arg("stepSize", (p.step().max(1.0) as i64).to_string());
    if let Some(v) = minimum { counter = counter.arg("minimum", v); }
    if let Some(v) = maximum { counter = counter.arg("maximum", v); }
    let counter = counter
        // An icon from a String variable keeps the icon set (Gen::bound_icon).
        .arg("decrementIcon", g.bound_icon(p, "decrement_icon", &f.decrement_icon))
        .arg("incrementIcon", g.bound_icon(p, "increment_icon", &f.increment_icon))
        .arg("iconSize", format!("{:.1}", g.number(p, "control_icon_size", f.control_icon_size)))
        .arg_if(p.spec.contains_key("inc_icon_size") || p.bindings.contains_key("inc_icon_size"), "incrementIconSize", || format!("{:.1}", g.number(p, "inc_icon_size", increment_size(p))))
        .arg("decrementColor", g.bound_color(p, "decrement_color", &f.decrement_color))
        .arg("incrementColor", g.bound_color(p, "increment_color", &f.increment_color))
        .arg("disabledColor", g.bound_color(p, "disabled_icon_color", &f.disabled_icon_color))
        .arg("textStyle", g.text_style_code(p, if p.style().is_empty() { "Title Large" } else { p.style() }))
        // Count Text Style's Text Align and Text Overflow Replacement, on the count's Text.
        .arg_if(p.text_align() != TextAlignment::Start, "textAlign", || format!("TextAlign.{}", match p.text_align() { TextAlignment::Center => "center", TextAlignment::End => "end", _ => "justify" }))
        .arg_if(p.text_overflow().is_some(), "overflow", || p.text_overflow().map(|m| m.dart()).unwrap_or_default().to_string())
        .arg("contentPadding", edge(&f.content_padding));
    // Container Properties (right/strips/counterbutton): the box around the controller, Border Color and Elevation
    // from their variables when they have some.
    let fill = if *p.fill() == ColorRef::None { color(&ColorRef::theme("Secondary Background")) } else { g.bound_color(p, "fill", p.fill()) };
    let border = if *p.border_color() == ColorRef::None && !p.bindings.contains_key("border_color") { "Colors.transparent".to_string() } else { g.bound_color(p, "border_color", p.border_color()) };
    let shadow = match crate::bindings::dart_value(g.project, p, "elevation") {
        Some(_) => {
            let e = g.number(p, "elevation", p.elevation());
            Some(format!("[BoxShadow(blurRadius: {e} * 2, color: Color(0x33000000), offset: Offset(0, {e}))]"))
        }
        None => (p.elevation() > 0.0).then(|| format!("[BoxShadow(blurRadius: {:.1}, color: Color(0x33000000), offset: Offset(0, {:.1}))]", p.elevation() * 2.0, p.elevation())),
    };
    // The shape (80-counter-button/05: rectangle | circle) and the Gradient section (08).
    let decoration = Call::new("BoxDecoration")
        .arg("color", fill)
        .arg_if(p.gradient(), "gradient", || crate::widgets::container::gradient_code(g.names, p))
        .arg_if(!p.circular(), "borderRadius", || format!("BorderRadius.circular({:.1})", g.number(p, "radius", p.radius())))
        .arg_if(p.circular(), "shape", || "BoxShape.circle".into())
        .arg("border", format!("Border.all(color: {border}, width: {:.1})", g.number(p, "border_width", p.border_width())))
        .arg_if(shadow.is_some(), "boxShadow", || shadow.clone().unwrap_or_default());
    Call::new("Container")
        .inline(format!("width: {}", g.dimension(p, "width", p.width_mode, p.width).unwrap_or("120.0".into())))
        .inline(format!("height: {}", g.dimension(p, "height", p.height_mode, p.height).unwrap_or("40.0".into())))
        .inline(format!("decoration: {}", decoration.flat()))
        .child_inline(counter)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::CountController).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["count"]["default"], json!(0.0));
        assert_eq!(props["count"]["bindable"], json!("value"));
        assert_eq!(props["stepSize"]["default"], json!(1));
        assert_eq!(props["minimum"]["default"], serde_json::Value::Null);
        assert_eq!(props["decrementIcon"]["default"], json!("remove_rounded"));
        assert_eq!(props["themeStyle"]["default"], json!("Title Large"));
        assert_eq!(props["fontWeight"]["default"], json!(600));
        assert_eq!(props["fillColor"]["default"], json!("Secondary Background"));
        assert_eq!(props["contentPadding"]["default"], json!([12.0, 0.0, 12.0, 0.0]));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("CountController");
        let counter = Node::new(Kind::CountController);
        let id = counter.id;
        p.pages[0].root.children.push(counter);
        let set = json!({ "count": 3, "stepSize": 2, "minimum": 1, "maximum": 9, "decrementIcon": "arrow_back", "incrementIcon": "arrow_forward", "iconSize": 18, "decrementColor": "#FF5722",
            "incrementColor": "Secondary", "disabledColor": null, "themeStyle": "Title Medium", "fontSize": 18, "contentPadding": [8, 2, 8, 2], "fillColor": null, "borderColor": "Primary",
            "borderWidth": 1.5, "borderRadius": 12, "elevation": 3 });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.step(), n.props.form().count_min, n.props.radius()), (2.0, Some(1.0), 12.0));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            Container(width: 120.0, height: 40.0, decoration: BoxDecoration(color: context.appColors.secondaryBackground, borderRadius: BorderRadius.circular(12.0), border: Border.all(color: context.appColors.primary, width: 1.5), boxShadow: [BoxShadow(blurRadius: 6.0, color: Color(0x33000000), offset: Offset(0, 3.0))]), child:\n              FullCountController(count: (_values['{id}'] as int?) ?? 3, updateCount: (c) async {{\nsafeSetState(() {{ _values['{id}'] = c; }});\n}}, stepSize: 2, minimum: 1, maximum: 9, decrementIcon: Icons.arrow_back, incrementIcon: Icons.arrow_forward, iconSize: 18.0, decrementColor: Color(0xFFFF5722), incrementColor: context.appColors.secondary, disabledColor: Colors.transparent, textStyle: context.appTextStyles.titleMedium.override(fontSize: 18.0, fontWeight: FontWeight.w600), contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 2.0, 8.0, 2.0)),\n            ),\n");
        assert!(code.contains(&expected), "{code}");
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "minimum": "one" }) }).is_err());
    }

    fn bug_code(nodes: Vec<Node>) -> (String, String) {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("tint", crate::model::VarType::Color, "#FF5722"));
        p.pages[0].root.children = nodes;
        (crate::codegen::widgets_page_file(&p, &p.pages[0]).text, crate::codegen::widgets_file(&p).text)
    }

    /// The ⚙ of Border Color and Elevation are exported (bug: shown and saved, never exported).
    #[test]
    fn the_border_color_and_elevation_variables_are_exported() {
        let mut counter = Node::new(Kind::CountController);
        for (key, name, ty) in [("border_color", "tint", "Color"), ("elevation", "value", "Double")] {
            counter.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        let (code, _) = bug_code(vec![counter]);
        assert!(code.contains("border: Border.all(color: tint, width: 0.0), boxShadow: [BoxShadow(blurRadius: (value).toDouble() * 2, color: Color(0x33000000), offset: Offset(0, (value).toDouble()))]"), "{code}");
    }

    /// Text Align and Text Overflow Replacement of Count Text Style are exported (bug: shown and saved, never
    /// exported).
    #[test]
    fn the_counts_text_align_and_overflow_are_exported() {
        let mut counter = Node::new(Kind::CountController);
        *counter.props.text_align_mut() = crate::model::TextAlignment::Center;
        *counter.props.text_overflow_mut() = Some(crate::model::TextOverflowMode::Ellipsis);
        let (code, widgets) = bug_code(vec![counter]);
        assert!(code.contains("textAlign: TextAlign.center, overflow: TextOverflow.ellipsis,"), "{code}");
        assert!(widgets.contains("Text('$count', style: widget.textStyle, textAlign: widget.textAlign, overflow: widget.overflow)"), "{widgets}");
    }
}

/// `code()` lowered (conception § 3.5, step 6): `Container(width, height, decoration)` › FullCountController
/// as widgets.dart builds it: `Padding(contentPadding)` › `Row(min, [IconButton, Text(count),
/// IconButton])`. An IconButton is 48 × 48 on a phone (Material 3, `_InputPadding`), its icon drawn by `paint`.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, ContainerSpec};
    use crate::layout::forms::{self as f, Dart};
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let counter = d.child().unwrap_or_default();
    let count = f::rt_val(cx, n).and_then(|v| v.num).unwrap_or(n.props.value()) as i64;
    let icon = counter.num("iconSize").unwrap_or(24.0);
    // 80-counter-button/01: the icons as they are (no button's padding), the count in its Content Padding, spread
    // evenly across the box (« − 0 + », the icons' centres 23 in from its sides).
    let size = crate::layout::geom::Size::new(icon, icon);
    let minus = f::painted_leaf(cx, n, size, 0, "Icon");
    let label = f::dart_text(cx, counter.get("textStyle").unwrap_or(""), &count.to_string(), crate::layout::style::BODY_MEDIUM);
    let padding = counter.get("contentPadding").and_then(f::dart_edges).unwrap_or(crate::layout::geom::Edges::ltrb(12.0, 0.0, 12.0, 0.0));
    let label = compose::padding(&mut cx.tree, padding, Some(label));
    let inc = counter.num("incrementIconSize").unwrap_or(icon);
    let plus = f::painted_leaf(cx, n, crate::layout::geom::Size::new(inc, inc), 1, "Icon");
    // The buttons a tap presses in the preview: decrement, increment.
    cx.part(n.id, minus);
    cx.part(n.id, plus);
    let spec = crate::layout::prim::FlexSpec { main_axis_alignment: crate::layout::prim::MainAxisAlignment::SpaceEvenly, ..Default::default() };
    let inner = compose::flex(&mut cx.tree, spec, &[minus, label, plus]);
    let spec = ContainerSpec {
        width: d.get("width").and_then(|v| f::dart_len(cx, v)),
        height: d.get("height").and_then(|v| f::dart_len(cx, v)),
        decoration: d.get("decoration").map(|v| f::dart_box_decoration(cx, v)),
        child: Some(inner),
        ..ContainerSpec::default()
    };
    compose::container(&mut cx.tree, spec)
}

/// The decrement (part 0) or increment (part 1) icon of a CountController, centred in its IconButton.
pub fn paint(r: &crate::render::Renderer, n: &Node, part: u8, rect: egui::Rect) {
    let f = n.props.form();
    let (name, color) = if part == 0 { (&f.decrement_icon, &f.decrement_color) } else { (&f.increment_icon, &f.increment_color) };
    let size = if part == 0 { f.control_icon_size } else { increment_size(&n.props) }.max(1.0) * r.s;
    let at = egui::Rect::from_center_size(rect.center(), egui::vec2(size, size));
    super::list_tile::paint_icon(r, name, at, r.color(color));
}

#[cfg(test)]
mod parity_tests {
    use crate::model::{Kind, Node, Project, SizeMode};

    fn page_code(n: Node) -> String {
        let mut p = Project::blank("Counter");
        p.pages[0].root.children = vec![n];
        crate::codegen::widgets_page_file(&p, &p.pages[0]).text
    }

    /// 80-counter-button: a new counter's box is 120 × 40 without border, its count in Primary Text; each icon has
    /// its own size (incrementIconSize once it differs); the circle shape and the gradient are written.
    #[test]
    fn each_icon_has_its_size() {
        let mut n = Node::new(Kind::CountController);
        assert_eq!((n.props.width_mode, n.props.width, n.props.height_mode, n.props.height), (SizeMode::Fixed, 120.0, SizeMode::Fixed, 40.0));
        assert_eq!(*n.props.color(), crate::model::ColorRef::None);
        let code = page_code(n.clone());
        assert!(code.contains("width: 120.0") && code.contains("height: 40.0") && !code.contains("incrementIconSize"), "{code}");
        n.props.spec.insert("inc_icon_size".into(), "30".into());
        *n.props.circular_mut() = true;
        *n.props.gradient_mut() = true;
        let code = page_code(n);
        for expected in ["iconSize: 24.0, incrementIconSize: 30.0", "shape: BoxShape.circle", "gradient: "] {
            assert!(code.contains(expected), "{expected}\n{code}");
        }
    }
}
