pub(crate) use crate::widget::transform::*;
use crate::core::model::Node;
use crate::editor::tone::ff;
use egui::Ui;
use fullapp_theme::{color, Role};
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Transform, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(rows))];
fn rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as fr;
    use crate::core::model::VarType;
    use crate::editor::property::widget_specs as ws;
    use egui::Id;
    let (id, k) = (ctx.id, ctx.kind);
    let mut f = fr::Form::begin(ui);
    let cap = f.line();
    fr::label(ui, f.x, cap, &ff("Transform Type"), color(ui, Role::FormTextMuted));
    let kind = kind_of(ctx.props);
    let types = ["Scale", "Skew", "Rotate", "Translate"];
    let at = types.iter().position(|t| *t == kind).unwrap_or(2);
    let shown: Vec<String> = types.iter().map(|t| ff(t)).collect();
    let shown: Vec<&str> = shown.iter().map(String::as_str).collect();
    if let Some(i) = fr::dropdown(ui, Id::new(("transform-type", id)), f.full(cap + 19.0), &shown, at) { ctx.props.spec.insert("type".into(), types[i].into()); }
    let num = |p: &crate::core::model::WidgetProps, key: &str| ws::opt(p, k, key).map(|v| v as f64);
    let set = |p: &mut crate::core::model::WidgetProps, key: &str, v: Option<f64>| { match v { Some(v) => { p.spec.insert(key.into(), fr::decimal(v)); } None => { p.spec.insert(key.into(), String::new()); } } };
    match kind_of(ctx.props).as_str() {
        "Scale" => {
            let v = if ctx.props.spec.contains_key("scale") || ctx.props.value() == 0.0 { num(ctx.props, "scale") } else { Some(ctx.props.value() as f64) };
            if let Some(v) = fr::slider_row(ui, &mut f, id, "scale", &ff("Scale"), Some(("scale", VarType::Double)), v, 0.0..=5.0, ctx.bindings, ctx.choices) { set(ctx.props, "scale", v); }
        }
        "Skew" => for (key, label) in [("skew_x", "Skew X (degree)"), ("skew_y", "Skew Y (degree)")] {
            if let Some(v) = fr::slider_row(ui, &mut f, id, key, &ff(label), None, num(ctx.props, key), -90.0..=90.0, ctx.bindings, ctx.choices) { set(ctx.props, key, v); }
        },
        "Translate" => {
            let cap = f.line();
            for (c, (key, label)) in [("dx", "Translate X"), ("dy", "Translate Y")].into_iter().enumerate() {
                let x = if c == 0 { f.x } else { f.right_x() };
                fr::label_var(ui, x, cap, &ff(label), Some((key, VarType::Double)), id, ctx.bindings, ctx.choices);
                let cell = if c == 0 { f.left(cap + 19.0) } else { f.right(cap + 19.0) };
                if fr::bound_chip(ui, cell, key, VarType::Double, ctx.bindings) { continue; }
                if let Some(t) = fr::number_field(ui, cell, Id::new(("transform-offset", id, key)), &fr::decimal(ws::num(ctx.props, k, key) as f64), 0.0) { ctx.props.spec.insert(key.into(), t); }
            }
        }
        _ => {
            if let Some(v) = fr::slider_row(ui, &mut f, id, "rotate", &ff("Rotate (degree)"), Some(("rotate", VarType::Double)), num(ctx.props, "rotate"), 0.0..=360.0, ctx.bindings, ctx.choices) {
                set(ctx.props, "rotate", v);
            }
        }
    }
    let fold = Id::new(("transform-origin-open", id));
    let mut open = ui.data(|d| d.get_temp::<bool>(fold)).unwrap_or(false);
    let cap = f.custom(19.0, 21.0, 10.0);
    let row = egui::Rect::from_min_max(egui::pos2(f.x, cap - 6.0), egui::pos2(f.x + f.w, cap + 16.0));
    let response = ui.interact(row, fold.with("click"), egui::Sense::click());
    if response.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(fold, open)); }
    let (ink, muted) = (color(ui, Role::FormText), color(ui, Role::FormTextMuted));
    ui.painter().text(egui::pos2(f.x, cap - 3.0), egui::Align2::LEFT_TOP, ff("Transform Origin and Alignment"), egui::FontId::new(crate::editor::property::SECTION_TITLE, crate::render::bold_family()), ink);
    let chevron = if open { fullapp_ui::control::icon::CHEVRON_DOWN } else { fullapp_ui::control::icon::CHEVRON_RIGHT };
    ui.painter().text(egui::pos2(f.x + f.w - 8.0, cap + 5.0), egui::Align2::CENTER_CENTER, chevron.to_string(), egui::FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if response.hovered() { ink } else { muted });
    if open {
        let cap = f.custom(8.0, 15.0, 10.0);
        fr::label(ui, f.x, cap, &ff("Origin Alignment"), muted);
        let area = egui::Rect::from_min_size(egui::pos2(f.x, f.end), egui::vec2(f.w, 122.0));
        let mut value = origin_alignment(ctx.props);
        let before = value;
        crate::editor::property::common_props::alignment_area(ui, Id::new(("transform-origin", id)), area, &mut value);
        if value != before {
            match value {
                Some((x, y)) => { ctx.props.spec.insert("origin_x".into(), fr::decimal(x as f64)); ctx.props.spec.insert("origin_y".into(), fr::decimal(y as f64)); }
                None => { ctx.props.spec.remove("origin_x"); ctx.props.spec.remove("origin_y"); }
            }
            ctx.props.spec.remove("origin");
        }
        f.space(122.0);
        for (key, label) in [("origin_dx", "Origin Horizontal Offset"), ("origin_dy", "Origin Vertical Offset")] {
            if let Some(v) = fr::slider_row(ui, &mut f, id, key, &ff(label), Some((key, VarType::Double)), num(ctx.props, key), -100.0..=100.0, ctx.bindings, ctx.choices) {
                match v { Some(v) => { ctx.props.spec.insert(key.into(), fr::decimal(v)); } None => { ctx.props.spec.remove(key); } }
            }
        }
    }
    let cap = f.custom(21.0, 17.0, 13.0);
    ui.painter().text(egui::pos2(f.x, cap - 3.0), egui::Align2::LEFT_TOP, ff("Implicit Animation"), egui::FontId::new(crate::editor::property::SECTION_TITLE, crate::render::bold_family()), ink);
    let mut on = ws::on(ctx.props, k, "animate");
    if fr::switch(ui, Id::new(("transform-animate", id)), f.x + f.w, cap + 4.5, &mut on).changed() { ctx.props.spec.insert("animate".into(), on.to_string()); }
    if on {
        let cap = f.line();
        fr::label(ui, f.x, cap, &ff("Animation Curve"), muted);
        let current = ws::text(ctx.props, k, "curve");
        let at = CURVE_NAMES.iter().position(|c| *c == current).unwrap_or(4);
        let curves: Vec<String> = CURVE_NAMES.iter().map(|c| ff(c)).collect();
        let curves: Vec<&str> = curves.iter().map(String::as_str).collect();
        if let Some(i) = fr::dropdown(ui, Id::new(("transform-curve", id)), f.full(cap + 19.0), &curves, at) { ctx.props.spec.insert("curve".into(), CURVE_NAMES[i].into()); }
        if let Some(v) = fr::slider_row(ui, &mut f, id, "duration", &ff("Duration (ms)"), Some(("duration", VarType::Integer)), num(ctx.props, "duration"), 0.0..=5000.0, ctx.bindings, ctx.choices) {
            match v { Some(v) => { ctx.props.spec.insert("duration".into(), fr::decimal(v)); } None => { ctx.props.spec.remove("duration"); } }
        }
    }
    f.finish(ui);
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::geom::{Alignment, Offset};
    use crate::render::layout::tree::Transform;
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let child = super::aspect_ratio::one_child(cx, n);
    let kind = kind_of(p);
    let alignment = || {
        let (x, y) = origin_alignment(p).unwrap_or((0.0, 0.0));
        Some(Alignment::new(x as f64, y as f64))
    };
    let (matrix, alignment) = match kind.as_str() {
        "Scale" => {
            let s = if p.spec.contains_key("scale") || p.value() == 0.0 { ws::num(p, k, "scale") } else { p.value() } as f64;
            ([s, 0.0, 0.0, s, 0.0, 0.0], alignment())
        }
        "Translate" => ([1.0, 0.0, 0.0, 1.0, ws::num(p, k, "dx") as f64, ws::num(p, k, "dy") as f64], None),
        "Skew" => {
            let (a, b) = ((ws::num(p, k, "skew_x") as f64).to_radians().tan(), (ws::num(p, k, "skew_y") as f64).to_radians().tan());
            ([1.0, b, a, 1.0, 0.0, 0.0], alignment())
        }
        _ => {
            let a = ((ws::num(p, k, "rotate") as f64).to_radians() * 1e5).round() / 1e5;
            ([a.cos(), a.sin(), -a.sin(), a.cos(), 0.0, 0.0], alignment())
        }
    };
    let name = match (kind.as_str(), ws::on(p, k, "animate")) {
        ("Scale", true) => "AnimatedScale",
        ("Scale", false) => "Transform.scale",
        ("Translate", _) => "Transform.translate",
        ("Skew", _) => "Transform",
        (_, true) => "AnimatedRotation",
        _ => "Transform.rotate",
    };
    let origin = if kind != "Translate" && !ws::on(p, k, "animate") {
        Offset::new(ws::opt(p, k, "origin_dx").unwrap_or(0.0) as f64, ws::opt(p, k, "origin_dy").unwrap_or(0.0) as f64)
    } else { Offset::ZERO };
    let b = crate::render::layout::compose::transform(&mut cx.tree, Transform { matrix, origin, alignment, perspective: [0.0; 2] }, Some(child));
    cx.tree.node_mut(b).origin.flutter = name;
    b
}
