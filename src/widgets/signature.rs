//! Signature in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): the signature package's Signature in a
//! ClipRect, on one line (SignatureCodeGen.internalGenerateCode 0x4744ec). Its controller stays in the page's state
//! (`_signatures`, keyed by the widget's id: variable_sources), where the Clear Signatures and Upload Signature
//! actions (crate::actions) reach it. The package (signature) is named in its registry entry (`WidgetSpec::packages`).
//!
//! Its width (fixed, in % or from a variable) and its height (from a variable too) are the Signature's own `width` and
//! `height`: no SizedBox around it for them (widgets::own_bound_size).

use super::panel::{Editor, PanelCtx, Row};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, VarType};
use egui::Ui;
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Signature,
    label: "Signature",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &["signature"],
    stored: &[],
    description: "A box to draw a signature in (Signature), its controller kept by the page for the Clear Signatures and Upload Signature actions. Its colours are fixed once it has started.",
    props: &PROPS,
    rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e979}'),
    value: None,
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
    // FFSignatureClass.defaultProto 0xeead3c: background SECONDARY_BACKGROUND,
    // pen PRIMARY_TEXT, export background white; Height 120 and Pen Stroke Width 2 as a new
    // Signature shows them (round14/signature).
    // 84-signature/02: its Width empty (the Signature takes its parent's width).
    p.height_mode = SizeMode::Fixed;
    p.height = 120.0;
    *p.color_mut() = ColorRef::theme("Primary Text");
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.export_background_mut() = ColorRef::Custom([255, 255, 255, 255]);
    *p.pen_stroke_width_mut() = 2.0;
}

/// A Signature adds a suggestion of the project (84-signature/01: the bar shows one more): what is drawn is kept only
/// once an Upload Signature action saves it, and none does yet.
fn rules(project: &crate::model::Project, n: &Node) -> Vec<(u8, String)> {
    let saved = crate::action_exports::calls(project).iter()
        .any(|c| c.kind == "upload_signature" && c.params.get("widget").is_some_and(|w| w.trim() == n.id.to_string()));
    if saved { return vec![]; }
    vec![(0, "Signature: what is drawn is lost unless an Upload Signature action saves it (Actions › Upload Signature).".into())]
}

const STATIC: &str = "Colors in the signature widget are static. This means they will not change once the widget has initialized.";

static PROPS: [PropSpec; 4] = [
    // Not `color` nor `fill`: Flutter's names (SignatureController's penColor, Signature's backgroundColor).
    PropSpec { name: "penColor", label: "Pen Color", ty: PropType::Color, optional: true, help: "SignatureController's; null: transparent", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("penColor", v)?; Ok(()) }, ff: Some("signature.penColorValue"), dart: None },
    PropSpec { name: "penStrokeWidth", label: "Pen Stroke Width", ty: PropType::Number, optional: false, help: "SignatureController's; 0 or less draws and exports 2", binding: Some("pen_stroke_width"),
        fields: &["pen_stroke_width"], get: |p| json!(p.pen_stroke_width()), set: |p, v| { *p.pen_stroke_width_mut() = from("penStrokeWidth", v)?; Ok(()) }, ff: Some("signature.strokeWidthValue"), dart: None },
    PropSpec { name: "backgroundColor", label: "Background Color", ty: PropType::Color, optional: true, help: "null: transparent", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("backgroundColor", v)?; Ok(()) }, ff: Some("signature.backgroundColorValue"), dart: None },
    PropSpec { name: "exportBackgroundColor", label: "Export Background Color", ty: PropType::Color, optional: true,
        help: "SignatureController's: the background of the PNG Upload Signature saves; null: transparent", binding: Some("export_background"), fields: &["export_background"],
        get: |p| color_value(p.export_background()), set: |p, v| { *p.export_background_mut() = color_from("exportBackgroundColor", v)?; Ok(()) }, ff: Some("signature.exportBackgroundColorValue"), dart: None },
];

/// The Signature section (FFSignatureClass.internalPropertyEditors 0xe17f88: labels and help texts).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// 84-signature/02, 03: Width ⚙ | Height ⚙ (PX | %, ∞), Pen Color ⚙ | Pen Stroke Width ⚙, Background Color ⚙, Export
/// Background Color ⚙; the help texts show on hover, as in the original (nothing printed under the rows).
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    fine::body(ui, |ui, lay| {
        b::size_pair(ui, lay, ctx);
        let mut pen = ctx.props.color().clone();
        if b::color(ui, lay, ctx, lay.x, "Pen Color", Some(("color", VarType::Color)), &mut pen) { *ctx.props.color_mut() = pen; }
        let w = ctx.props.pen_stroke_width();
        let r = b::right(lay);
        if let Some(Some(v)) = b::number(ui, lay, ctx, r, HALF, "Pen Stroke Width", Some(("pen_stroke_width", VarType::Double)), Some(w), false) { *ctx.props.pen_stroke_width_mut() = v; }
        tip(ui, lay, STATIC);
        lay.next(ROW);
        let mut fill = ctx.props.fill().clone();
        if b::color(ui, lay, ctx, lay.x, "Background Color", Some(("fill", VarType::Color)), &mut fill) { *ctx.props.fill_mut() = fill; }
        tip(ui, lay, STATIC);
        lay.next(ROW);
        let mut export = ctx.props.export_background().clone();
        if b::color(ui, lay, ctx, lay.x, "Export Background Color", Some(("export_background", VarType::Color)), &mut export) { *ctx.props.export_background_mut() = export; }
        tip(ui, lay, EXPORT_TIP);
        lay.next(ROW);
    });
}

const EXPORT_TIP: &str = "Change the color of the signature PNG that is saved.  Colors in the signature widget are static. This means they will not change once the widget has initialized.";

/// The row's help on its left field while hovered.
fn tip(ui: &mut Ui, lay: &super::fine::Lay, text: &str) {
    let r = super::form_b::field(lay, lay.x, super::fine::HALF);
    if ui.rect_contains_pointer(r) { crate::text_panel::tip_under(ui, r, text); }
}

/// ClipRect(child: Signature(controller: <controller> ??= SignatureController(penStrokeWidth, penColor,
/// exportBackgroundColor), backgroundColor, height)) on one line, each call closed by `,)`; the controller is the
/// page's (0x49ef68).
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let controller = Call::new("SignatureController").one_line().trailing_comma()
        .arg("penStrokeWidth", format!("{:.1}", g.number(p, "pen_stroke_width", crate::model::signature_pen_width(p))))
        .arg("penColor", g.bound_color(p, "color", p.color()))
        .arg("exportBackgroundColor", g.bound_color(p, "export_background", p.export_background()));
    let signature = Call::new("Signature").one_line().trailing_comma()
        .arg("controller", format!("_signatures['{}'] ??= {}", n.id, controller.flat()))
        .arg("backgroundColor", g.bound_color(p, "fill", p.fill()))
        .arg("height", format!("{:.1}", g.number(p, "height", p.height)));
    // Width fixed, in % of the screen or from a variable; unset or ∞, the parent's.
    let width = g.dimension(p, "width", p.width_mode, p.width).filter(|_| p.width_mode == crate::model::SizeMode::Fixed || p.bindings.contains_key("width"));
    let signature = match width { Some(w) => signature.arg("width", w), None => signature };
    Call::new("ClipRect").one_line().trailing_comma().child_inline(signature)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Signature).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["penColor"]["default"], json!("Primary Text"));
        assert_eq!(props["penColor"]["bindable"], json!("color"));
        assert_eq!(props["penStrokeWidth"]["default"], json!(2.0));
        assert_eq!(props["backgroundColor"]["bindable"], json!("fill"));
        assert_eq!(props["exportBackgroundColor"]["default"], json!("#FFFFFF"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Signature");
        let signature = Node::new(Kind::Signature);
        let id = signature.id;
        p.pages[0].root.children.push(signature);
        let set = json!({ "penColor": "#FF5722", "penStrokeWidth": 3.5, "backgroundColor": null, "exportBackgroundColor": "Primary", "height": 200 });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.pen_stroke_width(), n.props.height), (3.5, 200.0));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            ClipRect(child: Signature(controller: _signatures['{id}'] ??= SignatureController(penStrokeWidth: 3.5, penColor: Color(0xFFFF5722), exportBackgroundColor: context.appColors.primary,), backgroundColor: Colors.transparent, height: 200.0,),),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["penColor"], &view["props"]["backgroundColor"], &view["props"]["exportBackgroundColor"]), (&json!("#FF5722"), &json!(null), &json!("Primary")));
        assert!(view["props"].get("color").is_none() && view["props"].get("fill").is_none(), "{view}");
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "penStrokeWidth": "thick" }) }).is_err());
    }

    /// A fixed width, or one in % of the screen, is the Signature's width (bug: shown and saved, never exported).
    #[test]
    fn a_fixed_width_is_exported() {
        let mut p = Project::blank("Bugs");
        let mut fixed = Node::new(Kind::Signature);
        fixed.props.width_mode = crate::model::SizeMode::Fixed;
        fixed.props.width = 300.0;
        let mut percent = Node::new(Kind::Signature);
        percent.props.width_mode = crate::model::SizeMode::Fixed;
        percent.props.width = 80.0;
        percent.props.spec.insert("width_unit".into(), "%".into());
        p.pages[0].root.children = vec![fixed, percent, Node::new(Kind::Signature)];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("height: 120.0, width: 300.0,)") && code.contains("height: 120.0, width: MediaQuery.sizeOf(context).width * 0.80,)"), "{code}");
        assert_eq!(code.matches("width: ").count(), 2, "{code}");
    }
}

/// `code()` lowered (conception § 3.5, step 6): `ClipRect` › the signature package's Signature (5.4.0): with a
/// width or a height, `Center` › `LimitedBox(width ?? ∞, height ?? ∞)` › the background's `DecoratedBox` ›
/// `ConstrainedBox(tight width ?? ∞ × height ?? ∞)`, drawn by `paint`.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::forms::{self as f, Dart};
    use crate::layout::geom::Constraints;
    use crate::layout::tree::Paint;
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let sig = d.child().unwrap_or_default();
    let w = sig.get("width").and_then(|v| f::dart_len(cx, v));
    let h = sig.get("height").and_then(|v| f::dart_len(cx, v));
    let (mw, mh) = (w.unwrap_or(f64::INFINITY), h.unwrap_or(f64::INFINITY));
    let pad = compose::constrained_box(&mut cx.tree, Constraints::new(mw, mw, mh, mh), None);
    cx.special.insert(pad, crate::layout::build::Special::Paint(std::rc::Rc::new(n.clone()), 0));
    // Where the preview's strokes are drawn (their points in 0..1 of this box).
    cx.part(n.id, pad);
    let mut b = pad;
    if w.is_some() || h.is_some() {
        b = compose::limited_box(&mut cx.tree, mw, mh, Some(b));
        b = compose::center(&mut cx.tree, Some(b));
    }
    compose::proxy(&mut cx.tree, Paint::Clip { radius: None, oval: false }, Some(b), "ClipRect")
}

/// The pad in its rectangle (moved from extra.rs): a box of the background colour and the strokes drawn in the
/// preview.
pub fn paint(r: &crate::render::Renderer, n: &Node, _part: u8, rect: egui::Rect) {
    use egui::{pos2, Shape, Stroke};
    let p = &n.props;
    let s = r.s;
    let painter = &r.painter;
    painter.rect_filled(rect, 0.0, r.color(p.fill()));
    let col = r.color(p.color());
    if let Some(rt) = r.rt(n.id) {
        for stroke in &rt.points {
            let pts: Vec<egui::Pos2> = stroke.iter().map(|(x, y)| pos2(rect.left() + x * rect.width(), rect.top() + y * rect.height())).collect();
            if pts.len() > 1 {
                painter.add(Shape::line(pts, Stroke::new(crate::model::signature_pen_width(p) * s, col)));
            }
        }
    }
}

#[cfg(test)]
mod parity_tests {
    use crate::model::{Kind, Node, Project, SizeMode};

    /// 84-signature: a new Signature's width is unset; Pen Stroke Width and Export Background Color take a variable;
    /// the widget adds a suggestion to the project.
    #[test]
    fn a_signature_takes_its_variables_and_suggests() {
        let mut p = Project::blank("Signature");
        p.app_state.push(crate::model::Variable::new("stroke", crate::model::VarType::Double, "3"));
        let mut n = Node::new(Kind::Signature);
        assert_eq!(n.props.width_mode, SizeMode::Auto);
        n.props.bindings.insert("pen_stroke_width".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "stroke", "ty": "Double" })).unwrap());
        assert_eq!(super::rules(&p, &n).len(), 1);
        p.pages[0].root.children = vec![n];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("penStrokeWidth: (") || code.contains("penStrokeWidth: FFAppState().stroke") || code.contains("stroke"), "{code}");
    }
}
