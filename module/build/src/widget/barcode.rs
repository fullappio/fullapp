use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::formats::BARCODE_NEW_TEXT as NEW_TEXT;
use crate::core::model::{Kind, Node};
use crate::editor::property::widget_specs::{F, R, h, r};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop, spec_size_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Barcode,
    label: "Barcode",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Barcode"),
    packages: &["barcode_widget"],
    stored: &[],
    description: "A barcode of a text (barcode_widget's BarcodeWidget): a 2D code (QR code, Data Matrix, PDF417, Aztec) or a 1D one (Code 128, Code 39, Code 93, EAN-13, EAN-8, UPC-A, ITF), its size and colours.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9a5}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.text_mut() = "123456789012".into();
    p.width_mode = SizeMode::Fixed;
    p.width = 200.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 200.0;
    *p.color_mut() = ColorRef::theme("Primary Text");
}

const NEW_VALUE: &str = "https://fullapp.dev";

const DIMENSIONS: &[(&str, &str)] = &[("1D Barcode", "1D"), ("2D Barcode", "2D")];

pub(crate) const TWO_D: &[(&str, &str)] = &[("RM4SCC", "rm4scc"), ("QR-Code", "qrCode"), ("PDF417", "pdf417"), ("Data Matrix", "dataMatrix"), ("Aztec", "aztec")];

pub(crate) const ONE_D: &[(&str, &str)] = &[("Code 128", "code128"), ("Code 39", "code39"), ("Code 93", "code93"), ("EAN-13", "ean13"), ("EAN-8", "ean8"), ("UPC-A", "upcA"), ("ITF", "itf")];

pub(crate) static ROWS: &[R] = &[
    r("Barcode Dimensions", "dims", F::Choice(&["1D Barcode", "2D Barcode"], "2D Barcode")),
    r("Barcode Type", "type", F::Choice(&["RM4SCC", "QR-Code", "PDF417", "Data Matrix", "Aztec"], "QR-Code")).when("dims=2D Barcode"),
    r("Barcode Type", "type1", F::Choice(&["Code 128", "Code 39", "Code 93", "EAN-13", "EAN-8", "UPC-A", "ITF"], "Code 128")).when("dims=1D Barcode"),
    r("Barcode Value", "value", F::Text(NEW_VALUE)),
    h("Width", "w", F::Num(200.0)), h("Height", "h", F::Num(200.0)),
    h("Foreground Color", "fg", F::Color("Primary Text")), h("Background Color", "bg", F::Color("#00000000")),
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
    spec_size_prop!("barcodeWidth", "Width", "w", "BarcodeWidget's width: a number, \"<n>%\" of the screen width, or \"inf\"; null: 200"),
    spec_size_prop!("barcodeHeight", "Height", "h", "BarcodeWidget's height: a number, \"<n>%\" of the screen height, or \"inf\"; null: 200"),
    spec_prop!("foregroundColor", "Foreground Color", PropType::Color, SpecValue::Color, "fg", Some("fg"),
        "BarcodeWidget's color (the bars); null: Primary Text; \"\" (Unset): black").with_ff("barcode.foregroundColorValue"),
    spec_prop!("backgroundColor", "Background Color", PropType::Color, SpecValue::Color, "bg", Some("bg"),
        "BarcodeWidget's backgroundColor; null: transparent; \"\" (Unset): transparent").with_ff("barcode.backgroundColorValue"),
    spec_prop!("drawText", "Show Text", PropType::Bool, SpecValue::Bool, "show_text", Some("show_text"),
        "the text under a 1D code (the panel shows it on and greyed for a 2D code); null: true").with_ff("barcode.showTextValue"),
];

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let label = if ws::text(p, k, "dims") == "1D Barcode" { ws::text(p, k, "type1") } else { ws::text(p, k, "type") };
    let barcode = TWO_D.iter().chain(ONE_D).find(|(l, _)| *l == label).map_or("qrCode", |(_, name)| name);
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

pub(crate) struct BarcodeBox;

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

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
        p.settings.insert(crate::export::codegen::OLD_CODE_STYLE_SETTING.into(), "Standard".into());
        let mut v = crate::core::model::project_to_value(&p);
        let data_of = |v: &Value| {
            let opened = crate::core::model::project_from_json(&v.to_string()).unwrap();
            if v["format_version"] == json!(6) { assert!(!opened.settings.contains_key(crate::export::codegen::OLD_CODE_STYLE_SETTING)); }
            let code = crate::export::codegen::widgets_page_file(&opened, &opened.pages[0]).text;
            ["https://fullapp.dev", "https://flutterflow.io/", "'typed'", "'OLD-DATA'"].map(|d| code.matches(d).count())
        };
        assert_eq!(data_of(&v), [1, 0, 1, 1]);
        v["format_version"] = json!(6);
        assert_eq!(data_of(&v), [0, 1, 1, 1]);
        let opened = crate::core::model::project_from_json(&v.to_string()).unwrap();
        assert_eq!(opened.pages[0].root.children[0].props.spec.get("value").map(String::as_str), Some("https://flutterflow.io/"));
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Barcode).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["barcode1D"]["choices"].as_array().unwrap().len(), 7);
        assert_eq!((&props["data"]["default"], &props["data"]["bindable"]), (&Value::Null, &json!("value")));
        assert_eq!((&props["barcodeWidth"]["type"], &props["barcodeWidth"]["bindable"]), (&json!("number"), &json!("w")));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Barcode");
        let barcode = Node::new(Kind::Barcode);
        let id = barcode.id;
        p.pages[0].root.children.push(barcode);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "dimensions": "1D", "barcode1D": "ean13", "data": "4006381333931", "barcodeWidth": "50%", "barcodeHeight": 80,
            "foregroundColor": "#123456", "backgroundColor": "Primary", "drawText": false })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("BarcodeWidget(barcode: Barcode.ean13(), data: '4006381333931', width: MediaQuery.sizeOf(context).width * 0.50, height: 80.0, \
            color: Color(0xFF123456), backgroundColor: context.appColors.primary, drawText: false),"), "{code}");
        let stored = &p.pages[0].root.find(id).unwrap().props;
        assert_eq!((stored.spec.get("type1").map(String::as_str), stored.spec.get("w_unit").map(String::as_str)), (Some("EAN-13"), Some("%")));
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["barcode1D"], &view["props"]["barcodeWidth"], &view["props"]["barcodeHeight"]), (&json!("ean13"), &json!("50%"), &json!(80)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "dimensions": null, "barcode2D": "aztec", "barcodeWidth": "inf", "barcodeHeight": null, "foregroundColor": "", "backgroundColor": null, "drawText": null })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("BarcodeWidget(barcode: Barcode.aztec(), data: '4006381333931', width: double.infinity, height: 200.0, color: Colors.black, \
            backgroundColor: Color(0x00000000), drawText: true),"), "{code}");
        assert!(!p.pages[0].root.find(id).unwrap().props.spec.contains_key("w_unit"));
        let e = set(&mut p, json!({ "barcode2D": "code128" })).unwrap_err();
        assert!(e.contains("\"barcode2D\" is one of rm4scc, qrCode, pdf417, dataMatrix, aztec"), "{e}");
        let e = set(&mut p, json!({ "barcodeWidth": "wide%" })).unwrap_err();
        assert!(e.contains("\"barcodeWidth\" can't be"), "{e}");
    }

    #[test]
    fn a_new_barcode_exports_what_the_editor_shows() {
        fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
            n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        let mut p = Project::blank("Bugs");
        for (name, ty, value) in [("value", crate::core::model::VarType::Double, "4"), ("flag", crate::core::model::VarType::Boolean, "true"), ("name", crate::core::model::VarType::String, "Ada"),
            ("tint", crate::core::model::VarType::Color, "#FF5722")] {
            p.app_state.push(crate::core::model::Variable::new(name, ty, value));
        }
        let mut bound = Node::new(Kind::Barcode);
        bind(&mut bound, "value", "name", "String");
        let mut old = Node::new(Kind::Barcode);
        *old.props.text_mut() = "OLD-DATA".into();
        p.pages[0].root.children = vec![Node::new(Kind::Barcode), bound, old];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: 200.0,"), "{code}");
        assert!(code.contains("BarcodeWidget(barcode: Barcode.qrCode(), data: name, width: 200.0,"), "{code}");
        assert!(code.contains("data: 'OLD-DATA',") && !code.contains("123456789012"), "{code}");
    }

    #[test]
    fn the_size_from_variables_is_exported_and_an_emptied_one_left_out() {
        fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
            n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        let mut p = Project::blank("Bugs");
        for (name, ty, value) in [("value", crate::core::model::VarType::Double, "4"), ("flag", crate::core::model::VarType::Boolean, "true"), ("name", crate::core::model::VarType::String, "Ada"),
            ("tint", crate::core::model::VarType::Color, "#FF5722")] {
            p.app_state.push(crate::core::model::Variable::new(name, ty, value));
        }
        let mut bound = Node::new(Kind::Barcode);
        bind(&mut bound, "w", "value", "Double");
        bind(&mut bound, "h", "value", "Double");
        let mut emptied = Node::new(Kind::Barcode);
        emptied.props.spec.insert("w".into(), "".into());
        p.pages[0].root.children = vec![bound, emptied];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("width: (value).toDouble(), height: (value).toDouble(),"), "{code}");
        assert!(code.contains("data: 'https://fullapp.dev', height: 200.0,") && !code.contains("width: 0.0"), "{code}");
    }
}
