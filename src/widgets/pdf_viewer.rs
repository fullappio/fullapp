//! PdfViewer in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): a PDF from the network or the app's assets
//! in FullPdfViewer (a helper class of widgets.dart over pdfx and internet_file), a network file fetched
//! through a CORS proxy on the web: the custom one, else FlutterFlow's proxy of the app user's region, chosen by the app
//! (it was chosen from the exporting computer's time zone, so two computers exported two codes). The
//! helper class, its imports and the packages come from the registry entry (`packages`) and crate::widgets::support (`helpers`), written only when the
//! project has one. Its rows are spec rows (`ROWS`); Width and Height are the widget's own stored `width` / `height`
//! (the size pair), common stored fields.
//!
//! Kept as it was (PLAN_MIGRATION.md, bugs): the stored `label` of a new viewer has no row and is never exported. Use
//! Proxy and the Proxy URL's ⚙ are exported (useProxy, proxyUrl; they were shown and saved only).

use super::panel::{Editor, Row};
use super::video_player::IS_ASSET;
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{dart_str, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::widget_specs::{head, r, F, R};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::PdfViewer,
    label: "PdfViewer",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("PDF Viewer"),
    packages: &["pdfx", "internet_file"],
    stored: &[],
    description: "A PDF («pdf_viewer», over pdfx and internet_file) from a network address or an asset, scrolled vertically or horizontally, a network file through \
        a CORS proxy (the custom one, else FlutterFlow's). Width and Height are the widget's stored width / height.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{e4c0}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Horizontal Scroll"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // right/strips/pdfviewer: Width unset; Height 300.
    p.height_mode = SizeMode::Fixed;
    p.height = 300.0;
    *p.label_mut() = "https://example.com/file.pdf".into();
}

/// The PDF Viewer rows (49-pdfviewer), drawn by crate::widgets::ff_rows; Proxy Settings in their own section, Use Custom
/// Proxy URL greyed while Use Proxy is off, Proxy Prefix URL under it once on.
pub(crate) static ROWS: &[R] = &[
    r("PDF Source", "source", F::Choice(super::animation::SOURCE3, "Network")),
    r("Network Path", "path", F::Path("http://www.pdf995.com/samples/pdf.pdf")),
    r("", "", F::Size),
    r("Horizontal Scroll", "horizontal", F::Switch(false)),
    head("Proxy Settings"),
    r("Use Proxy", "proxy", F::Switch(true)),
    r("Use Custom Proxy URL", "custom_proxy", F::Switch(false)),
    r("Proxy Prefix URL", "proxy_url", F::Text("")).when("proxy&custom_proxy"),
];

static PROPS: [PropSpec; 6] = [
    PropSpec { label: "PDF Source", help: "the path is an asset of the app (PDF Source Asset); false: a network address (Network); null: false", ..IS_ASSET },
    spec_prop!("path", "Network Path", PropType::Text, SpecValue::Text, "path", Some("path"), "the PDF's address or asset path; null: a sample PDF"),
    spec_prop!("horizontal", "Horizontal Scroll", PropType::Bool, SpecValue::Bool, "horizontal", Some("horizontal"), "pages side by side; null: off").with_ff("pdfViewer.horizontalScrollValue"),
    spec_prop!("useProxy", "Use Proxy", PropType::Bool, SpecValue::Bool, "proxy", None, "a network file goes through a CORS proxy on the web; null: on"),
    spec_prop!("useCustomProxyUrl", "Use Custom Proxy URL", PropType::Bool, SpecValue::Bool, "custom_proxy", None,
        "the proxy is proxyUrl; off: FlutterFlow's proxy of the app user's region; null: off"),
    spec_prop!("proxyUrl", "Proxy URL", PropType::Text, SpecValue::Text, "proxy_url", Some("proxy_url"),
        "the custom proxy, a prefix of the file's encoded address (trimmed; empty: FlutterFlow's); null: none"),
];

/// The PDF Viewer section: its rows.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static PROXY: [Row; 1] = [Row::Editor(Editor::Custom(proxy_panel))];
static SECTIONS: [super::panel::Section; 1] = [super::panel::Section::Titled("Proxy Settings", "proxy custom url prefix", &PROXY)];

fn panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) { super::ff_rows::group(ui, ctx, 0); }
fn proxy_panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) { super::ff_rows::group(ui, ctx, 1); }

/// `FullPdfViewer(path: …, isAsset: …, width: …, height: …, horizontal: …)` on one line, then `useProxy: false` without a
/// proxy, or the custom `proxyUrl` (written or from its ⚙); FlutterFlow's regional proxy is the app's choice.
pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let w = g.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
    let h = g.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into());
    let custom = ws::text(p, k, "proxy_url");
    let use_proxy = ws::on(p, k, "proxy");
    let proxy = if !use_proxy || !ws::on(p, k, "custom_proxy") { None }
        else if let Some(v) = crate::bindings::dart_value(g.project, p, "proxy_url") { Some(v) }
        else { (!custom.trim().is_empty()).then(|| dart_str(custom.trim())) };
    Call::new(g.names.pdf_viewer)
        .one_line()
        .arg("path", g.spec_text(p, k, "path"))
        .arg("isAsset", matches!(ws::text(p, k, "source").as_str(), "Asset" | "Uploaded file").to_string())
        .arg("width", w)
        .arg("height", h)
        .arg("horizontal", g.spec_on(p, k, "horizontal"))
        .arg_if(!use_proxy, "useProxy", || "false".into())
        .arg_if(proxy.is_some(), "proxyUrl", || proxy.clone().unwrap_or_default())
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `FullPdfViewer` = `SizedBox(width:,
/// height:)` around pdfx 2.9.2's `PdfViewPinch`, which once loaded takes the room it is given (an `InteractiveViewer`,
/// pdf_view_pinch.dart:507-589). The document is reserved.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::{prim::LeafRule, reserved};
    let (w, h) = reserved::dims(cx, &n.props);
    reserved::painted_sized(cx, n, w, h, LeafRule::Biggest)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::PdfViewer).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["isAsset"]["label"], &props["proxyUrl"]["bindable"]), (&json!("PDF Source"), &json!("proxy_url")));
    }

    /// The agent's source, path, scrolling and custom proxy reach FullPdfViewer; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Pdf");
        let pdf = Node::new(Kind::PdfViewer);
        let id = pdf.id;
        p.pages[0].root.children.push(pdf);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "isAsset": true, "path": "assets/pdfs/a.pdf", "horizontal": true, "useProxy": false, "useCustomProxyUrl": true, "proxyUrl": "https://p.example/?u=" }))
            .unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullPdfViewer(path: 'assets/pdfs/a.pdf', isAsset: true, width: null, height: 300.0, horizontal: true, useProxy: false),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["isAsset"], &view["props"]["useProxy"], &view["props"]["proxyUrl"]), (&json!(true), &json!(false), &json!("https://p.example/?u=")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "isAsset": null, "path": null, "horizontal": null, "useCustomProxyUrl": null })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: null, height: 300.0, horizontal: false, useProxy: false),"), "{code}");
        assert!(!code.contains("https://p.example/"), "{code}");
        let e = set(&mut p, json!({ "horizontal": 1 })).unwrap_err();
        assert!(e.contains("\"horizontal\" can't be 1"), "{e}");
    }

    /// Use Proxy off and the Proxy URL's ⚙ are exported; FlutterFlow's regional proxy is the app's choice, so the code
    /// is the same on every computer.
    #[test]
    fn the_proxy_settings_are_exported_the_same_everywhere() {
        let mut p = Project::blank("Pdf");
        p.app_state.push(crate::model::Variable::new("name", crate::model::VarType::String, "https://proxy/?u="));
        let mut off = Node::new(Kind::PdfViewer);
        off.props.spec.insert("proxy".into(), "false".into());
        let mut bound = Node::new(Kind::PdfViewer);
        bound.props.spec.insert("custom_proxy".into(), "true".into());
        bound.props.bindings.insert("proxy_url".into(), serde_json::from_value(json!({ "source": "AppState", "name": "name", "ty": "String" })).unwrap());
        p.pages[0].root.children = vec![off, bound, Node::new(Kind::PdfViewer)];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("horizontal: false, useProxy: false),") && code.contains("horizontal: false, proxyUrl: name),"), "{code}");
        assert!(code.contains("horizontal: false),") && !code.contains("flutterflowcors"), "{code}");
        let widgets = crate::codegen::widgets_file(&p).text;
        assert!(widgets.contains("static const regionalProxies = ['https://us-central1-flutterflowcors.cloudfunctions.net/corsAmericas?url=',"), "{widgets}");
    }
}
