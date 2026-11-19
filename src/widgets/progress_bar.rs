//! ProgressBar in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): percent_indicator's
//! CircularPercentIndicator or LinearPercentIndicator, with a text in the middle styled by the text block (the props
//! shared with Text, crate::widgets::text, and the editor right::text_block). The package (percent_indicator, exported
//! by flutter_flow_widgets.dart) is named in its registry entry (`WidgetSpec::packages`). width (a linear bar's Width) stays a common stored field.
//!
//! Kept as it was (PLAN_MIGRATION.md, bugs): the ⚙ of Thickness (the stored `height`) also sizes the bar's box
//! (`SizedBox(width: null, height: …)`). Fixed: the text block's Text Color is the centre text's own (spec
//! "text_color", ⚙ "text_color"; it was Progress Color's field and ⚙, two ⚙ buttons of one id, and the text kept its
//! style's colour); Text Align and Text Overflow Replacement are the centre Text's (they were shown, never exported); a
//! linear bar's rounded ends follow the Thickness' ⚙ (they were half the written thickness).

use super::panel::{Editor, PanelCtx, Row};
use super::text::{BOLD, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, TEXT, TEXT_ALIGN, THEME_STYLE, UNDERLINE};
use super::{color_from, color_value, from, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::app::MUTED;
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, VarType};
use crate::right::{color_chip, dropdown, number_box, optional_box, size_cell, size_mode, sub_section, text_block, text_with_translate, toggle};
use egui::{RichText, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ProgressBar,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &["percent_indicator"],
    stored: &[],
    description: "A progress bar (percent_indicator): circular (CircularPercentIndicator, its diameter) or linear (LinearPercentIndicator, the widget's width), a percent from 0 to 1, an optional text in the middle styled from a theme text style (Headline Small unless set).",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

static PROPS: [PropSpec; 23] = [
    // Not `value`: the stored `value` holds it, and is a number of another meaning on other widgets.
    PropSpec { name: "percent", label: "Progress Value", ty: PropType::Number, optional: false, help: "the progress, from 0 to 1", binding: Some("value"), fields: &["value"],
        get: |p| json!(p.value()), set: |p, v| { *p.value_mut() = from("percent", v)?; Ok(()) } },
    PropSpec { name: "circular", label: "Progress Bar Shape", ty: PropType::Bool, optional: false, help: "Circular (CircularPercentIndicator); false: Linear (LinearPercentIndicator)", binding: None, fields: &["circular"],
        get: |p| json!(p.circular()), set: |p, v| { *p.circular_mut() = from("circular", v)?; Ok(()) } },
    PropSpec { name: "diameter", label: "Diameter", ty: PropType::Number, optional: false, help: "a circular bar's diameter (twice Flutter's radius), a number or \"<n>%\" of the screen width", binding: Some("diameter"),
        fields: &["form.diameter", "spec.diameter_unit"], get: diameter_value, set: set_diameter },
    // Not `height`: the stored `height` holds it, the widget's height elsewhere.
    PropSpec { name: "lineWidth", label: "Thickness", ty: PropType::Number, optional: false, help: "the bar's thickness (a linear bar's lineHeight, and twice its corner radius)", binding: Some("height"), fields: &["height"],
        get: |p| json!(p.height), set: |p, v| { p.height = from("lineWidth", v)?; Ok(()) } },
    PropSpec { name: "startAngle", label: "Start Angle (degree)", ty: PropType::Number, optional: true, help: "a circular bar's start, in degrees; null for the top", binding: Some("start_angle"), fields: &["form.start_angle"],
        get: |p| json!(p.form().start_angle), set: |p, v| { p.form_mut().start_angle = from("startAngle", v)?; Ok(()) } },
    PropSpec { name: "animation", label: "Animate Progress", ty: PropType::Bool, optional: false, help: "animate changes of the progress (from the last percent)", binding: Some("animate"), fields: &["form.animate"],
        get: |p| json!(p.form().animate), set: |p, v| { p.form_mut().animate = from("animation", v)?; Ok(()) } },
    // Not `color`: the stored `color` holds it, a text's colour elsewhere.
    PropSpec { name: "progressColor", label: "Progress Color", ty: PropType::Color, optional: true, help: "the progress' colour", binding: Some("color"),
        fields: &["color"], get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("progressColor", v)?; Ok(()) } },
    PropSpec { name: "backgroundColor", label: "Background Color", ty: PropType::Color, optional: true, help: "the track's colour", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("backgroundColor", v)?; Ok(()) } },
    PropSpec { help: "the text in the middle (center); empty for none", ..TEXT },
    PropSpec { help: "a theme text style; empty for Headline Small", ..THEME_STYLE },
    spec_prop!("textColor", "Text Color", PropType::Color, SpecValue::Color, "text_color", Some("text_color"), "the centre text's colour; null or \"\": its theme style's"),
    FONT_SIZE,
    FONT_WEIGHT,
    BOLD,
    FONT_FAMILY,
    ITALIC,
    UNDERLINE,
    LINE_THROUGH,
    LETTER_SPACING,
    LINE_HEIGHT,
    PropSpec { help: "the centre Text's textAlign", ..TEXT_ALIGN },
    PropSpec { help: "the centre Text's overflow", ..OVERFLOW },
    SHADOWS,
];

/// The diameter with its unit (spec "diameter_unit"), as the agent reads it: a number, or "<n>%" of the screen width.
fn diameter_value(p: &crate::model::WidgetProps) -> Value {
    if p.spec.get("diameter_unit").is_some_and(|u| u == "%") { json!(format!("{}%", p.form().diameter)) } else { json!(p.form().diameter) }
}

fn set_diameter(p: &mut crate::model::WidgetProps, v: Value) -> Result<(), String> {
    let (value, percent) = match &v {
        Value::String(s) if s.ends_with('%') => (s.trim_end_matches('%').trim().parse::<f32>().map_err(|_| format!("\"diameter\" can't be {v}"))?, true),
        _ => (from("diameter", v)?, false),
    };
    p.form_mut().diameter = value;
    if percent { p.spec.insert("diameter_unit".into(), "%".into()); } else { p.spec.remove("diameter_unit"); }
    Ok(())
}

/// The Progress Bar Properties section.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// right/progressbar: Progress Value, Progress Bar Shape, Width (linear), Diameter | Thickness, Start Angle, Animate
/// Progress, Progress Color | Background Color, then the Text block. Progress Value, Diameter, Thickness, Start Angle
/// and Animate Progress carry ⚙; the Text is a sub-section with Text ⚙ 文A (right/strips/progressbar).
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (k, id, theme, ch) = (ctx.kind, ctx.id, ctx.theme, ctx.choices);
    let bindings = &mut *ctx.bindings;
    let p = &mut *ctx.props;
    let mut value = p.value();
    ui.columns(2, |cols| { crate::bindings::row_keyed(&mut cols[0], "Progress Value", id, "value", VarType::Double, bindings, ch, |ui| { number_box(ui, ("pb-value", id), &mut value); }); });
    if value != p.value() { *p.value_mut() = value; }
    ui.label(RichText::new("Progress Bar Shape").color(MUTED).size(12.5));
    dropdown(ui, if p.circular() { "Circular" } else { "Linear" }, |ui| {
        if ui.selectable_label(p.circular(), "Circular").clicked() { *p.circular_mut() = true; ui.close(); }
        if ui.selectable_label(!p.circular(), "Linear").clicked() { *p.circular_mut() = false; ui.close(); }
    });
    // The form group edited as a copy next to the common size and spec, written back when changed.
    let mut form_v = p.form().clone();
    let f = &mut form_v;
    if !p.circular() {
        crate::bindings::row(ui, "Width", k, id, bindings, ch, |ui| size_mode(ui, "w", &mut p.width_mode, &mut p.width));
    }
    let (circular, spec, thickness) = (p.circular(), &mut p.spec, &mut p.height);
    ui.columns(2, |cols| {
        if circular {
            // "Diameter ⚙" with PX | % (right/strips/progressbar).
            let mut v = (f.diameter > 0.0).then_some(f.diameter);
            let mut pct = spec.get("diameter_unit").is_some_and(|u| u == "%");
            if size_cell(&mut cols[0], ("pb-diameter", id), "Diameter", &mut v, &mut pct, |ui| crate::bindings::variable_button(ui, "Diameter", id, "diameter", VarType::Double, bindings, ch)) {
                f.diameter = v.filter(|x| x.is_finite()).unwrap_or(0.0);
                if pct { spec.insert("diameter_unit".into(), "%".into()); } else { spec.remove("diameter_unit"); }
            }
        }
        crate::bindings::row_keyed(&mut cols[1], "Thickness", id, "height", VarType::Double, bindings, ch, |ui| { number_box(ui, ("pb-thickness", id), thickness); });
    });
    if circular {
        let angle = &mut f.start_angle;
        ui.columns(2, |cols| { crate::bindings::row_keyed(&mut cols[0], "Start Angle (degree)", id, "start_angle", VarType::Double, bindings, ch, |ui| optional_box(ui, ("pb-angle", id), angle)); });
    }
    crate::bindings::row_inline(ui, "Animate Progress", id, "animate", VarType::Boolean, bindings, ch, |ui| { toggle(ui, &mut f.animate); });
    if form_v != *p.form() { *p.form_mut() = form_v; }
    ui.columns(2, |cols| {
        crate::bindings::row(&mut cols[0], "Progress Color", k, id, bindings, ch, |ui| color_chip(ui, ("pc", id), p.color_mut(), theme, ColorRef::None));
        crate::bindings::row(&mut cols[1], "Background Color", k, id, bindings, ch, |ui| color_chip(ui, ("pt", id), p.fill_mut(), theme, ColorRef::None));
    });
    if sub_section(ui, "", "Text") {
        text_with_translate(ui, id, "text", bindings, ch, p.text_mut());
        text_block(ui, k, id, p, theme, bindings, ch, None);
    }
}

/// `CircularPercentIndicator(…)` or `LinearPercentIndicator(…)` on one line: the percent, the diameter (its radius:
/// half the number, the share of the screen width in %, or half the variable) or the line height, the thickness, the
/// animation (and from the last percent when animated or bound), a circular bar's start angle, the centre text
/// (round19/code/ProgressBar.dart: in its theme style's colour), the colours; a linear bar's rounded ends and no padding.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    // The centre text's own colour (spec "text_color" and its ⚙), not the Progress Color.
    let mut text_props = p.clone();
    *text_props.color_mut() = crate::widget_specs::decode_color(p.spec.get("text_color").map(String::as_str).unwrap_or(""));
    text_props.bindings.remove("color");
    if let Some(b) = p.bindings.get("text_color") { text_props.bindings.insert("color".into(), b.clone()); }
    let center = (!p.text().is_empty() || p.bindings.contains_key("text"))
        .then(|| format!("Text({}, style: {}{})", g.bound_text(p, "text", p.text()), g.text_style_code(&text_props, if p.style().is_empty() { "Headline Small" } else { p.style() }),
            super::text::align_overflow_tail(p)));
    // Animate Progress, Diameter and Start Angle can come from variables (their ⚙).
    let animate = crate::bindings::dart_value(g.project, p, "animate").unwrap_or_else(|| f.animate.to_string());
    let from_last = f.animate || p.bindings.contains_key("animate");
    let c = if p.circular() {
        // Diameter in % of the screen width (its PX | % switch), or its variable.
        let radius = if let Some(d) = crate::bindings::dart_value(g.project, p, "diameter") { format!("({d}) / 2") }
            else if p.spec.get("diameter_unit").is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).width * {:.4}", f.diameter / 200.0) } else { format!("{:.1}", f.diameter / 2.0) };
        let angle = crate::bindings::dart_value(g.project, p, "start_angle").or_else(|| f.start_angle.map(|a| format!("{a:.1}")));
        Call::new("CircularPercentIndicator").one_line()
            .arg("percent", format!("{:.2}", g.number(p, "value", p.value())))
            .arg("radius", radius)
            .arg("lineWidth", format!("{:.1}", g.number(p, "height", p.height)))
            .arg("animation", animate)
            .arg_if(from_last, "animateFromLastPercent", || "true".into())
            .arg_if(angle.is_some(), "startAngle", || angle.clone().unwrap_or_default())
    } else {
        Call::new("LinearPercentIndicator").one_line()
            .arg("percent", format!("{:.2}", g.number(p, "value", p.value())))
            .arg("lineHeight", format!("{:.1}", g.number(p, "height", p.height)))
            .arg("animation", animate)
            .arg_if(from_last, "animateFromLastPercent", || "true".into())
    };
    let c = c.arg_if(center.is_some(), "center", || center.clone().unwrap_or_default())
        .arg("progressColor", g.bound_color(p, "color", p.color()))
        .arg("backgroundColor", g.bound_color(p, "fill", p.fill()));
    // A linear bar's rounded ends: half the thickness, or of its variable.
    let radius = crate::bindings::dart_value(g.project, p, "height").map_or_else(|| format!("{:.1}", p.height / 2.0), |v| format!("({v}).toDouble() / 2"));
    if p.circular() { c } else { c.arg("barRadius", format!("Radius.circular({radius})")).arg("padding", "EdgeInsets.zero") }
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7), percent_indicator 4.2.2, at rest (the
/// animation settled on `percent`):
/// - circular (circular_percent_indicator.dart:237-317): `Material › Container › Column(min, center, center) ›
///   Container(width: 2r, height: 2r) › Stack › CustomPaint(_CirclePainter, child: Center(Text) or SizedBox.expand)`:
///   the background circle and the progress arc from `startAngle - 90°`, both stroked `lineWidth` wide on the radius
///   `r - lineWidth / 2` (butt caps);
/// - linear (linear_percent_indicator.dart:238-417): `Material › Container › Row(max, center) › Expanded(Container(width:
///   ∞, height: lineHeight) › Stack › CustomPaint(_LinearPainter, child: Center(Text) or Container()))`: the background
///   rounded by `barRadius`, then the progress `percent` of the width, clipped to it (a progress of 0 is transparent).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::geom::{Axis, Offset, Rect};
    use crate::layout::paint::Op;
    use crate::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisAlignment, MainAxisSize};
    use crate::layout::sketch::{self, Cap, Path, SketchPaint};
    use crate::layout::{build::Special, compose, reserved, tree::Paint};
    use std::rc::Rc;
    let p = &n.props;
    let f = p.form();
    let percent = ((p.value() as f64 * 100.0).round() / 100.0).clamp(0.0, 1.0);
    let (progress, background) = (cx.color(p.color()), cx.color(p.fill()));
    // `center: Text(…, style: <theme style>.override(color: <the text's own colour>))`.
    let center = (!p.text().is_empty()).then(|| {
        let mut text_props = p.clone();
        *text_props.color_mut() = crate::widget_specs::decode_color(p.spec.get("text_color").map(String::as_str).unwrap_or(""));
        if text_props.style().is_empty() {
            *text_props.style_mut() = "Headline Small".into();
        }
        let text = cx.rt.resolve(p.text());
        let t = reserved::text(cx, &text_props, text);
        compose::center(&mut cx.tree, Some(t))
    });
    let body = if p.circular() {
        // `radius`: the Diameter / 2, or `MediaQuery.sizeOf(context).width * {diameter / 200:.4}`.
        let r = if p.spec.get("diameter_unit").is_some_and(|u| u == "%") {
            cx.media.size.w * ((f.diameter as f64 / 200.0) * 10000.0).round() / 10000.0
        } else {
            f.diameter as f64 / 2.0
        };
        let line_width = ((p.height as f64) * 10.0).round() / 10.0;
        let start = f.start_angle.unwrap_or(0.0) as f64;
        let child = center.unwrap_or_else(|| compose::sized_box_expand(&mut cx.tree, None));
        let square = compose::sized_box(&mut cx.tree, Some(2.0 * r), Some(2.0 * r), Some(child));
        let painter: sketch::SketchFn = Rc::new(move |rect: Rect| {
            let c = Offset::new(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
            let radius = r - line_width / 2.0;
            let oval = Rect::new(c.x - radius, c.y - radius, 2.0 * radius, 2.0 * radius);
            let mut circle = Path::new();
            circle.add_oval(oval);
            let mut arc = Path::new();
            arc.add_arc(oval, (start - 90.0).to_radians(), (percent * 360.0).to_radians());
            vec![sketch::path(circle, SketchPaint::stroke(background, line_width, Cap::Butt)), sketch::path(arc, SketchPaint::stroke(progress, line_width, Cap::Butt))]
        });
        cx.special.insert(square, Special::Sketch(painter));
        let spec = FlexSpec {
            direction: Axis::Vertical,
            main_axis_size: MainAxisSize::Min,
            main_axis_alignment: MainAxisAlignment::Center,
            cross_axis_alignment: CrossAxisAlignment::Center,
            ..FlexSpec::default()
        };
        compose::flex(&mut cx.tree, spec, &[square])
    } else {
        let bar_radius = p.height as f64 / 2.0;
        let child = center.unwrap_or_else(|| compose::sized_box_shrink(&mut cx.tree, None));
        let line = compose::sized_box(&mut cx.tree, Some(f64::INFINITY), Some(p.height as f64), Some(child));
        let painter: sketch::SketchFn = Rc::new(move |rect: Rect| {
            let radius = [bar_radius.min(rect.h / 2.0).min(rect.w / 2.0); 4];
            let mut back = Path::new();
            back.add_rrect(rect, radius);
            let mut ops = vec![sketch::path(back, SketchPaint::fill(background))];
            if percent > 0.0 {
                let w = rect.w * percent;
                let mut bar = Path::new();
                bar.add_rrect(Rect::new(rect.x, rect.y, w, rect.h), [bar_radius.min(rect.h / 2.0).min(w / 2.0); 4]);
                ops.push(Op::ClipRRect { rect, radius, oval: false });
                ops.push(sketch::path(bar, SketchPaint::fill(progress)));
                ops.push(Op::ClipPop);
            }
            ops
        });
        cx.special.insert(line, Special::Sketch(painter));
        let line = compose::expanded(&mut cx.tree, 1, line);
        let spec = FlexSpec { cross_axis_alignment: CrossAxisAlignment::Center, ..FlexSpec::default() };
        compose::flex(&mut cx.tree, spec, &[line])
    };
    compose::proxy(&mut cx.tree, Paint::None, Some(body), "Material")
}

#[cfg(test)]
mod tests {
    use crate::model::{ColorRef, Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::ProgressBar).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["percent"]["default"], &props["percent"]["bindable"]), (&json!(0.5), &json!("value")));
        assert_eq!((&props["diameter"]["default"], &props["lineWidth"]["default"]), (&json!(120.0), &json!(12.0)));
        assert_eq!((&props["progressColor"]["default"], &props["backgroundColor"]["default"]), (&json!("Primary"), &json!("Accent 4")));
        assert_eq!((&props["text"]["default"], &props["themeStyle"]["default"]), (&json!("50%"), &json!("Headline Small")));
        assert_eq!(props["startAngle"]["default"], Value::Null);
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Progress");
        let bar = Node::new(Kind::ProgressBar);
        let id = bar.id;
        p.pages[0].root.children.push(bar);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "percent": 0.25, "diameter": "40%", "lineWidth": 8, "startAngle": 90, "animation": false, "progressColor": "#123456", "backgroundColor": "Secondary", "text": "25%", "fontSize": 18 })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("CircularPercentIndicator(percent: 0.25, radius: MediaQuery.sizeOf(context).width * 0.2000, lineWidth: 8.0, animation: false, startAngle: 90.0, center: Text('25%', style: FlutterFlowTheme.of(context).headlineSmall.override(fontSize: 18.0)), progressColor: Color(0xFF123456), backgroundColor: FlutterFlowTheme.of(context).secondary),\n"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.form().diameter, stored.spec.get("diameter_unit").map(String::as_str), stored.height, stored.color()), (40.0, Some("%"), 8.0, &ColorRef::Custom([0x12, 0x34, 0x56, 0xFF])));
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["diameter"], &view["props"]["startAngle"], &view["props"]["progressColor"]), (&json!("40%"), &json!(90.0), &json!("#123456")));
        assert!(!view["props"].as_object().unwrap().contains_key("form") && !view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "circular": false, "text": "", "animation": true })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("LinearPercentIndicator(percent: 0.25, lineHeight: 8.0, animation: true, animateFromLastPercent: true, progressColor: Color(0xFF123456), backgroundColor: FlutterFlowTheme.of(context).secondary, barRadius: Radius.circular(4.0), padding: EdgeInsets.zero),\n"), "{code}");
        let e = set(&mut p, json!({ "diameter": "big%" })).unwrap_err();
        assert!(e.contains("\"diameter\" can't be \"big%\""), "{e}");
    }

    /// The text block's Text Color is the centre text's own (spec "text_color" and its ⚙), not the Progress Color; Text
    /// Align and Text Overflow Replacement are the centre Text's; a linear bar's rounded ends follow Thickness' ⚙.
    #[test]
    fn the_text_has_its_own_colour_and_alignment() {
        fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
            n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("tint", crate::model::VarType::Color, "#FF5722"));
        let mut bar = Node::new(Kind::ProgressBar);
        *bar.props.color_mut() = ColorRef::theme("Secondary");
        bar.props.spec.insert("text_color".into(), "Tertiary".into());
        *bar.props.text_align_mut() = crate::model::TextAlignment::Center;
        *bar.props.text_overflow_mut() = Some(crate::model::TextOverflowMode::Ellipsis);
        let mut bound = Node::new(Kind::ProgressBar);
        *bound.props.circular_mut() = false;
        bind(&mut bound, "text_color", "tint", "Color");
        bind(&mut bound, "height", "value", "Double");
        p.pages[0].root.children = vec![bar, bound];
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("center: Text('50%', style: FlutterFlowTheme.of(context).headlineSmall.override(color: FlutterFlowTheme.of(context).tertiary), textAlign: TextAlign.center, overflow: TextOverflow.ellipsis), progressColor: FlutterFlowTheme.of(context).secondary,"), "{code}");
        assert!(code.contains("center: Text('50%', style: FlutterFlowTheme.of(context).headlineSmall.override(color: FFAppState().tint)), progressColor: FlutterFlowTheme.of(context).primary,"), "{code}");
        assert!(code.contains("barRadius: Radius.circular((FFAppState().value).toDouble() / 2), padding: EdgeInsets.zero),"), "{code}");
    }
}
