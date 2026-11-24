//! Barcode in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): barcode_widget's BarcodeWidget, a 2D code
//! (QR code, Data Matrix, PDF417, Aztec) or a 1D one (Code 128 … ITF) of a text, its size and colours. The package
//! (barcode_widget, exported by widgets.dart) is named in its registry entry (`WidgetSpec::packages`). Its rows are spec rows
//! (`ROWS`); the stored `text` (Data in old projects, "123456789012" on a new one) stays a stored field: an old
//! project's Data is still read by the export while no Barcode Value is typed nor set from a variable; a new
//! Barcode's "123456789012" isn't (it exported that text while the panel and the canvas showed https://flutterflow.io/,
//! and the ⚙ of Barcode Value was exported only once a value was typed).
//!
//! Fixed (PLAN_MIGRATION.md, bugs): the ⚙ of Width and Height are exported (they were shown and saved only), and an
//! emptied Width or Height is left out (it was written 0.0).

use super::panel::{Editor, Row};
use super::{spec_prop, spec_size_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::widget_specs::{h, r, F, R};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Barcode,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Barcode"),
    packages: &["barcode_widget"],
    stored: &[],
    description: "A barcode of a text (barcode_widget's BarcodeWidget): a 2D code (QR code, Data Matrix, PDF417, Aztec) or a 1D one (Code 128, Code 39, Code 93, EAN-13, EAN-8, UPC-A, ITF), its size and colours.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

/// The stored text of a new Barcode (extra::defaults), not shown by the panel nor the canvas.
const NEW_TEXT: &str = "123456789012";
/// A new Barcode's value (PLAN_CODE_PROPRE.md phase 6): FullApp's site. A Barcode of a project saved before format 7
/// keeps the original's (`OLD_VALUE`, `upgrade_to_format_7`).
const NEW_VALUE: &str = "https://fullapp.dev";
/// A Barcode's value until format 7, the original's: written into the older Barcodes that had no value of their own.
const OLD_VALUE: &str = "https://flutterflow.io/";

/// Format 6 → 7 (crate::model::upgrade), on a widget as saved: a Barcode that showed the old default value (no
/// Barcode Value of its own, none from a variable, no older Data read instead) keeps it, written into its own value;
/// a new Barcode starts with `NEW_VALUE`.
pub fn upgrade_to_format_7(node: &mut serde_json::Value) {
    if node.get("kind").and_then(serde_json::Value::as_str) != Some("Barcode") { return; }
    let Some(o) = node.as_object_mut() else { return };
    let props = o.entry("props").or_insert_with(|| serde_json::json!({}));
    let Some(p) = props.as_object_mut() else { return };
    let bound = |key: &str| p.get("bindings").and_then(|b| b.get(key)).is_some_and(|b| !b.is_null());
    let text = p.get("text").and_then(serde_json::Value::as_str).unwrap_or(NEW_TEXT);
    let old_data = bound("text") || (!text.is_empty() && text != NEW_TEXT);
    if p.get("spec").and_then(|s| s.get("value")).is_some() || bound("value") || old_data { return; }
    let spec = p.entry("spec").or_insert_with(|| serde_json::json!({}));
    if let Some(spec) = spec.as_object_mut() { spec.insert("value".into(), OLD_VALUE.into()); }
}

/// Barcode Dimensions (label, the agent's name).
const DIMENSIONS: &[(&str, &str)] = &[("1D Barcode", "1D"), ("2D Barcode", "2D")];
/// The 2D Barcode Types (label, Barcode's constructor).
const TWO_D: &[(&str, &str)] = &[("RM4SCC", "rm4scc"), ("QR-Code", "qrCode"), ("PDF417", "pdf417"), ("Data Matrix", "dataMatrix"), ("Aztec", "aztec")];
/// The 1D Barcode Types (label, Barcode's constructor).
const ONE_D: &[(&str, &str)] = &[("Code 128", "code128"), ("Code 39", "code39"), ("Code 93", "code93"), ("EAN-13", "ean13"), ("EAN-8", "ean8"), ("UPC-A", "upcA"), ("ITF", "itf")];

/// Its rows (right/strips/barcode), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("Barcode Dimensions", "dims", F::Choice(&["1D Barcode", "2D Barcode"], "2D Barcode")),
    // 57-barcode/06: RM4SCC first, then QR-Code (checked), PDF417, Data Matrix, Aztec.
    r("Barcode Type", "type", F::Choice(&["RM4SCC", "QR-Code", "PDF417", "Data Matrix", "Aztec"], "QR-Code")).when("dims=2D Barcode"),
    r("Barcode Type", "type1", F::Choice(&["Code 128", "Code 39", "Code 93", "EAN-13", "EAN-8", "UPC-A", "ITF"], "Code 128")).when("dims=1D Barcode"),
    r("Barcode Value", "value", F::Text(NEW_VALUE)),
    h("Width", "w", F::Num(200.0)), h("Height", "h", F::Num(200.0)),
    h("Foreground Color", "fg", F::Color("Primary Text")), h("Background Color", "bg", F::Color("#00000000")),
    // round19/code/Barcode.dart: drawText true; right/strips/barcode: on, greyed for a 2D code.
    r("Show Text", "show_text", F::Switch(true)),
];

static PROPS: [PropSpec; 9] = [
    spec_prop!("dimensions", "Barcode Dimensions", PropType::Choice(&["1D", "2D"]), SpecValue::Choice(DIMENSIONS), "dims", None,
        "a 2D code (barcode2D) or a 1D one (barcode1D); null: 2D"),
    spec_prop!("barcode2D", "Barcode Type", PropType::Choice(&["rm4scc", "qrCode", "pdf417", "dataMatrix", "aztec"]), SpecValue::Choice(TWO_D), "type", None,
        "Barcode's constructor while dimensions is 2D (Barcode.qrCode()…); null: qrCode"),
    spec_prop!("barcode1D", "Barcode Type", PropType::Choice(&["code128", "code39", "code93", "ean13", "ean8", "upcA", "itf"]), SpecValue::Choice(ONE_D), "type1", None,
        "Barcode's constructor while dimensions is 1D (Barcode.code128()…); null: code128"),
    spec_prop!("data", "Barcode Value", PropType::Text, SpecValue::Text, "value", Some("value"),
        "the text encoded; null: an old project's stored Data when there is one, else https://fullapp.dev"),
    // Not `width` / `height`: the stored ones are the widget's own (not exported).
    spec_size_prop!("barcodeWidth", "Width", "w", "BarcodeWidget's width: a number, \"<n>%\" of the screen width, or \"inf\"; null: 200"),
    spec_size_prop!("barcodeHeight", "Height", "h", "BarcodeWidget's height: a number, \"<n>%\" of the screen height, or \"inf\"; null: 200"),
    // Not `color`: the stored `color` isn't exported.
    spec_prop!("foregroundColor", "Foreground Color", PropType::Color, SpecValue::Color, "fg", Some("fg"),
        "BarcodeWidget's color (the bars); null: Primary Text; \"\" (Unset): black"),
    spec_prop!("backgroundColor", "Background Color", PropType::Color, SpecValue::Color, "bg", Some("bg"),
        "BarcodeWidget's backgroundColor; null: transparent; \"\" (Unset): transparent"),
    spec_prop!("drawText", "Show Text", PropType::Bool, SpecValue::Bool, "show_text", Some("show_text"),
        "the text under a 1D code (the panel shows it on and greyed for a 2D code); null: true"),
];

/// The Barcode section: its rows.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(|ui, ctx| super::fine::spec(ui, ctx, ROWS)))];

/// `BarcodeWidget(barcode: Barcode.…(), data: …, width: …, height: …, color: …, backgroundColor: …, drawText: …)` on
/// one line.
pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let label = if ws::text(p, k, "dims") == "1D Barcode" { ws::text(p, k, "type1") } else { ws::text(p, k, "type") };
    let barcode = TWO_D.iter().chain(ONE_D).find(|(l, _)| *l == label).map_or("qrCode", |(_, name)| name);
    // An old project's Data (the stored text) while Barcode Value is neither typed nor set from a variable; not the
    // text every new Barcode stores, which the panel and the canvas don't show.
    let old_data = !p.spec.contains_key("value") && !p.bindings.contains_key("value") && (p.bindings.contains_key("text") || (!p.text().is_empty() && p.text() != NEW_TEXT));
    let data = if old_data { g.bound_text(p, "text", p.text()) } else { g.spec_text(p, k, "value") };
    let mut c = Call::new("BarcodeWidget")
        .one_line()
        .arg("barcode", format!("Barcode.{barcode}()"))
        .arg("data", data);
    for (key, name) in [("w", "width"), ("h", "height")] {
        if let Some(v) = ws::bound_dim(g.project, p, k, key) { c = c.arg(name, v); }
    }
    c.arg("color", g.spec_color(p, k, "fg").unwrap_or_else(|| "Colors.black".into()))
        .arg("backgroundColor", g.spec_color(p, k, "bg").unwrap_or_else(|| "Colors.transparent".into()))
        .arg("drawText", g.spec_on(p, k, "show_text"))
}

/// barcode_widget 2.0.3's `RenderBarcode` (painter.dart:141-157, `sizedByParent`): the room it is given; an unbounded
/// width is twice the height (200 × 100 when both are unbounded), an unbounded height half the width.
struct BarcodeBox;

impl crate::layout::prim::CustomBox for BarcodeBox {
    fn name(&self) -> &'static str {
        "RenderBarcode"
    }
    fn dry_layout(&self, c: crate::layout::Constraints) -> crate::layout::Size {
        let (w, h) = match (c.max_w.is_finite(), c.max_h.is_finite()) {
            (true, true) => (c.max_w, c.max_h),
            (false, false) => (200.0, 100.0),
            (false, true) => (c.max_h * 2.0, c.max_h),
            (true, false) => (c.max_w, c.max_w / 2.0),
        };
        c.constrain(crate::layout::Size::new(w, h))
    }
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `BarcodeWidget(width:, height:)` =
/// `SizedBox(width, height)` (when either is set) › `DecoratedBox(color: backgroundColor)` › `RenderBarcode`
/// (widget.dart:159-183), painted as `RenderBarcode.paint` does (painter.dart): the recipe of `barcode_codes::make`
/// at the box's size, each black bar a `drawRect` of its own (anti-aliased: the paint made by `createRenderObject`),
/// a 1D code's texts in the `DefaultTextStyle` (Material 3's `bodyMedium`: `fontHeight` 14, `textPadding` 5), each a
/// paragraph of one line with an ellipsis, drawn at `top + alphabeticBaseline - height`; invalid data the debug
/// `RenderErrorBox` (dark red, its message in bold yellow `monospace` 14, padded once there is room).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use super::barcode_codes::{self as codes, Element};
    use crate::layout::geom::{Offset, Rect};
    use crate::layout::paint::Op;
    use crate::layout::sketch::{self, Path, SketchPaint};
    use crate::layout::text::{ParagraphSpec, ShapedText, Span, TextAlign};
    use crate::layout::tree::{Decoration, DecorationPosition, Paint};
    use crate::layout::{build::Special, compose, prim::Prim, reserved, style};
    use crate::widget_specs as ws;
    use std::sync::Arc;
    let p = &n.props;
    let k = n.kind;
    let (w, h) = (reserved::sheet_dim(cx, p, k, "w"), reserved::sheet_dim(cx, p, k, "h"));
    let label = if ws::text(p, k, "dims") == "1D Barcode" { ws::text(p, k, "type1") } else { ws::text(p, k, "type") };
    let constructor = TWO_D.iter().chain(ONE_D).find(|(l, _)| *l == label).map_or("qrCode", |(_, name)| name);
    let code = codes::Code::from_constructor(constructor).unwrap_or(codes::Code::Qr);
    let old_data = !p.spec.contains_key("value") && !p.bindings.contains_key("value") && (p.bindings.contains_key("text") || (!p.text().is_empty() && p.text() != NEW_TEXT));
    let data = cx.rt.resolve(&if old_data { p.text().clone() } else { ws::text(p, k, "value") });
    let color = |c: crate::model::ColorRef, unset: u32| if c == crate::model::ColorRef::None { unset } else { cx.color(&c) };
    let (fg, bg) = (color(ws::color(p, k, "fg"), 0xFF00_0000), color(ws::color(p, k, "bg"), 0));
    let draw_text = ws::on(p, k, "show_text");
    // The texts don't depend on the size: shaped once (`fontSize: element.height`, `maxLines: 1`, `ellipsis: '...'`).
    let base = style::material_span(String::new(), style::BODY_MEDIUM, None, 400, None);
    let shape = |cx: &crate::layout::BuildCx, span: Span, align: TextAlign| -> Arc<dyn ShapedText> {
        let mut spec = ParagraphSpec::new(vec![span]);
        spec.align = align;
        spec.max_lines = Some(1);
        spec.ellipsis = Some("...".into());
        spec.text_scale = cx.media.text_scale;
        cx.text.shape(&spec)
    };
    let mut texts: Vec<Arc<dyn ShapedText>> = Vec::new();
    let error: Option<sketch::SketchFn> = match codes::make(code, &data, 200.0, 100.0, draw_text, 14.0, 5.0) {
        Ok(elements) => {
            for e in elements {
                if let Element::Text { text, align, .. } = e {
                    let align = match align {
                        codes::TextAlign::Left => TextAlign::Left,
                        codes::TextAlign::Center => TextAlign::Center,
                        codes::TextAlign::Right => TextAlign::Right,
                    };
                    texts.push(shape(cx, Span { text, ..base.clone() }, align));
                }
            }
            None
        }
        Err(message) => Some(reserved::error_painter(cx, message)),
    };
    let painter: sketch::SketchFn = std::rc::Rc::new(move |rect: Rect| {
        let mut ops = Vec::new();
        if let Some(error) = &error {
            return error(rect);
        }
        let Ok(elements) = codes::make(code, &data, rect.w, rect.h, draw_text, 14.0, 5.0) else { return ops };
        let mut t = texts.iter();
        for e in elements {
            match e {
                Element::Bar { left, top, width, height } => {
                    let mut path = Path::new();
                    path.add_rect(Rect::new(rect.x + left, rect.y + top, width, height));
                    ops.push(sketch::path(path, SketchPaint::fill(fg)));
                }
                Element::Text { left, top, width, .. } => {
                    if let Some(shaped) = t.next() {
                        let lines = shaped.layout(width);
                        let y = rect.y + top + lines.alphabetic_baseline() - lines.height();
                        ops.push(Op::Text { origin: Offset::new(rect.x + left, y), lines });
                    }
                }
            }
        }
        ops
    });
    let painted = compose::single(&mut cx.tree, Prim::Custom(std::rc::Rc::new(BarcodeBox)), None, "RenderBarcode");
    cx.special.insert(painted, Special::Sketch(painter));
    let background = Decoration { color: Some(bg), ..Decoration::default() };
    let decorated = compose::proxy(&mut cx.tree, Paint::Decoration(background, DecorationPosition::Background), Some(painted), "DecoratedBox");
    if w.is_none() && h.is_none() {
        return decorated;
    }
    compose::sized_box(&mut cx.tree, w, h, Some(decorated))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    /// Format 7 (PLAN_CODE_PROPRE.md phase 6): a new Barcode encodes https://fullapp.dev; one of an older file that
    /// showed the original's default keeps it, one with its own value or an older Data keeps that; and the older
    /// setting « Style du code » is read and dropped.
    #[test]
    fn an_older_barcode_keeps_its_value_and_the_code_style_is_dropped() {
        let mut p = Project::blank("Barcodes");
        p.pages[0].root.children.push(Node::new(Kind::Barcode));
        let mut typed = Node::new(Kind::Barcode);
        typed.props.spec.insert("value".into(), "typed".into());
        p.pages[0].root.children.push(typed);
        let mut data = Node::new(Kind::Barcode);
        *data.props.text_mut() = "OLD-DATA".into();
        p.pages[0].root.children.push(data);
        p.settings.insert(crate::codegen::OLD_CODE_STYLE_SETTING.into(), "Standard".into());
        let mut v = crate::model::project_to_value(&p);
        let data_of = |v: &Value| {
            let opened = crate::model::project_from_json(&v.to_string()).unwrap();
            if v["format_version"] == json!(6) { assert!(!opened.settings.contains_key(crate::codegen::OLD_CODE_STYLE_SETTING)); }
            let code = crate::codegen::widgets_page_file(&opened, &opened.pages[0]).text;
            ["https://fullapp.dev", "https://flutterflow.io/", "'typed'", "'OLD-DATA'"].map(|d| code.matches(d).count())
        };
        assert_eq!(data_of(&v), [1, 0, 1, 1]);
        v["format_version"] = json!(6);
        assert_eq!(data_of(&v), [0, 1, 1, 1]);
        // Saved again, the older Barcode's value is its own.
        let opened = crate::model::project_from_json(&v.to_string()).unwrap();
        assert_eq!(opened.pages[0].root.children[0].props.spec.get("value").map(String::as_str), Some("https://flutterflow.io/"));
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Barcode).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["barcode1D"]["choices"].as_array().unwrap().len(), 7);
        assert_eq!((&props["data"]["default"], &props["data"]["bindable"]), (&Value::Null, &json!("value")));
        assert_eq!((&props["barcodeWidth"]["type"], &props["barcodeWidth"]["bindable"]), (&json!("number"), &json!("w")));
    }

    /// The agent's type, data, size and colours reach the BarcodeWidget; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Barcode");
        let barcode = Node::new(Kind::Barcode);
        let id = barcode.id;
        p.pages[0].root.children.push(barcode);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "dimensions": "1D", "barcode1D": "ean13", "data": "4006381333931", "barcodeWidth": "50%", "barcodeHeight": 80,
            "foregroundColor": "#123456", "backgroundColor": "Primary", "drawText": false })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("BarcodeWidget(barcode: Barcode.ean13(), data: '4006381333931', width: MediaQuery.sizeOf(context).width * 0.50, height: 80.0, \
            color: Color(0xFF123456), backgroundColor: context.appColors.primary, drawText: false),"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.spec.get("type1").map(String::as_str), stored.spec.get("w_unit").map(String::as_str)), (Some("EAN-13"), Some("%")));
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["barcode1D"], &view["props"]["barcodeWidth"], &view["props"]["barcodeHeight"]), (&json!("ean13"), &json!("50%"), &json!(80)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "dimensions": null, "barcode2D": "aztec", "barcodeWidth": "inf", "barcodeHeight": null, "foregroundColor": "", "backgroundColor": null, "drawText": null })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("BarcodeWidget(barcode: Barcode.aztec(), data: '4006381333931', width: double.infinity, height: 200.0, color: Colors.black, \
            backgroundColor: Color(0x00000000), drawText: true),"), "{code}");
        assert!(!p.pages[0].root.find(id).unwrap().props.spec.contains_key("w_unit"));
        let e = set(&mut p, json!({ "barcode2D": "code128" })).unwrap_err();
        assert!(e.contains("\"barcode2D\" is one of rm4scc, qrCode, pdf417, dataMatrix, aztec"), "{e}");
        let e = set(&mut p, json!({ "barcodeWidth": "wide%" })).unwrap_err();
        assert!(e.contains("\"barcodeWidth\" can't be"), "{e}");
    }

    /// A new Barcode exports the Barcode Value the panel and the canvas show, and its ⚙ without a typed value; an old
    /// project's Data is still read while no value is set.
    #[test]
    fn a_new_barcode_exports_what_the_editor_shows() {
        fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
            n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        let mut p = Project::blank("Bugs");
        for (name, ty, value) in [("value", crate::model::VarType::Double, "4"), ("flag", crate::model::VarType::Boolean, "true"), ("name", crate::model::VarType::String, "Ada"),
            ("tint", crate::model::VarType::Color, "#FF5722")] {
            p.app_state.push(crate::model::Variable::new(name, ty, value));
        }
        let mut bound = Node::new(Kind::Barcode);
        bind(&mut bound, "value", "name", "String");
        let mut old = Node::new(Kind::Barcode);
        *old.props.text_mut() = "OLD-DATA".into();
        p.pages[0].root.children = vec![Node::new(Kind::Barcode), bound, old];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: 200.0,"), "{code}");
        assert!(code.contains("BarcodeWidget(barcode: Barcode.qrCode(), data: name, width: 200.0,"), "{code}");
        assert!(code.contains("data: 'OLD-DATA',") && !code.contains("123456789012"), "{code}");
    }

    /// The ⚙ of Width and Height are exported; an emptied Width or Height is left out (not 0.0).
    #[test]
    fn the_size_from_variables_is_exported_and_an_emptied_one_left_out() {
        fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
            n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        let mut p = Project::blank("Bugs");
        for (name, ty, value) in [("value", crate::model::VarType::Double, "4"), ("flag", crate::model::VarType::Boolean, "true"), ("name", crate::model::VarType::String, "Ada"),
            ("tint", crate::model::VarType::Color, "#FF5722")] {
            p.app_state.push(crate::model::Variable::new(name, ty, value));
        }
        let mut bound = Node::new(Kind::Barcode);
        bind(&mut bound, "w", "value", "Double");
        bind(&mut bound, "h", "value", "Double");
        let mut emptied = Node::new(Kind::Barcode);
        emptied.props.spec.insert("w".into(), "".into());
        p.pages[0].root.children = vec![bound, emptied];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("width: (value).toDouble(), height: (value).toDouble(),"), "{code}");
        assert!(code.contains("data: 'https://fullapp.dev', height: 200.0,") && !code.contains("width: 0.0"), "{code}");
    }
}
