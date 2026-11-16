//! PdfViewer in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): a PDF from the network or the app's assets
//! in FFPdfViewer (a helper class of flutter_flow_widgets.dart over pdfx and internet_file), a network file fetched
//! through a CORS proxy: the custom one, else FlutterFlow's proxy of the computer's region (codegen::proxy_region). The
//! helper class, its imports and the packages stay in codegen.rs (`PACKAGES`, `widgets_file`), written only when the
//! project has one. Its rows are spec rows (`ROWS`); Width and Height are the widget's own stored `width` / `height`
//! (the size pair), common stored fields.
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): Use Proxy isn't exported (a proxy is always given), nor the Proxy
//! URL's ⚙; the stored `label` of a new viewer has no row and is never exported.

use super::panel::{spec_rows, Editor, Row};
use super::video_player::IS_ASSET;
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{dart_str, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::widget_specs::{head, r, F, R, SOURCE};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::PdfViewer,
    description: "A PDF (FFPdfViewer, over pdfx and internet_file) from a network address or an asset, scrolled vertically or horizontally, a network file through \
        a CORS proxy (the custom one, else FlutterFlow's). Width and Height are the widget's stored width / height.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

/// The PDF Viewer rows (right/strips/pdfviewer), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("PDF Source", "source", F::Choice(SOURCE, "Network")),
    r("Network Path", "path", F::Path("http://www.pdf995.com/samples/pdf.pdf")),
    r("", "", F::Size),
    r("Horizontal Scroll", "horizontal", F::Switch(false)),
    head("Proxy Settings"),
    r("Use Proxy", "proxy", F::Switch(true)),
    r("Use Custom Proxy URL", "custom_proxy", F::Switch(false)),
    r("Proxy URL", "proxy_url", F::Text("")).when("custom_proxy"),
];

static PROPS: [PropSpec; 6] = [
    PropSpec { label: "PDF Source", help: "the path is an asset of the app (PDF Source Asset); false: a network address (Network); null: false", ..IS_ASSET },
    spec_prop!("path", "Network Path", PropType::Text, SpecValue::Text, "path", Some("path"), "the PDF's address or asset path; null: a sample PDF"),
    spec_prop!("horizontal", "Horizontal Scroll", PropType::Bool, SpecValue::Bool, "horizontal", Some("horizontal"), "pages side by side; null: off"),
    spec_prop!("useProxy", "Use Proxy", PropType::Bool, SpecValue::Bool, "proxy", None, "null: on; not exported (a proxy is always given)"),
    spec_prop!("useCustomProxyUrl", "Use Custom Proxy URL", PropType::Bool, SpecValue::Bool, "custom_proxy", None,
        "the proxy is proxyUrl; off: FlutterFlow's proxy of the computer's region; null: off"),
    spec_prop!("proxyUrl", "Proxy URL", PropType::Text, SpecValue::Text, "proxy_url", Some("proxy_url"),
        "the custom proxy, a prefix of the file's encoded address (trimmed; empty: FlutterFlow's); null: none; its ⚙ isn't exported"),
];

/// The PDF Viewer section: its rows.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(spec_rows))];

/// `FFPdfViewer(path: …, isAsset: …, width: …, height: …, horizontal: …, proxyUrl: …)` on one line.
pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::codegen::{proxy_region, FF_CORS_PROXIES};
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let w = g.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
    let h = g.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into());
    // FlutterFlow's regional proxies (App strings); the region picker isn't found.
    let custom = ws::text(p, k, "proxy_url");
    let proxy = if ws::on(p, k, "custom_proxy") && !custom.trim().is_empty() { dart_str(custom.trim()) } else { dart_str(FF_CORS_PROXIES[proxy_region(&crate::codegen::local_time_zone())].1) };
    Call::new("FFPdfViewer")
        .one_line()
        .arg("path", g.spec_text(p, k, "path"))
        .arg("isAsset", (ws::text(p, k, "source") == "Asset").to_string())
        .arg("width", w)
        .arg("height", h)
        .arg("horizontal", g.spec_on(p, k, "horizontal"))
        .arg("proxyUrl", proxy)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::PdfViewer).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["isAsset"]["label"], &props["proxyUrl"]["bindable"]), (&json!("PDF Source"), &json!("proxy_url")));
    }

    /// The agent's source, path, scrolling and custom proxy reach FFPdfViewer; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Pdf");
        let pdf = Node::new(Kind::PdfViewer);
        let id = pdf.id;
        p.pages[0].root.children.push(pdf);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "isAsset": true, "path": "assets/pdfs/a.pdf", "horizontal": true, "useProxy": false, "useCustomProxyUrl": true, "proxyUrl": "https://p.example/?u=" }))
            .unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FFPdfViewer(path: 'assets/pdfs/a.pdf', isAsset: true, width: null, height: 300.0, horizontal: true, proxyUrl: 'https://p.example/?u='),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["isAsset"], &view["props"]["useProxy"], &view["props"]["proxyUrl"]), (&json!(true), &json!(false), &json!("https://p.example/?u=")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "isAsset": null, "path": null, "horizontal": null, "useCustomProxyUrl": null })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FFPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: null, height: 300.0, horizontal: false, proxyUrl: '"), "{code}");
        assert!(!code.contains("https://p.example/"), "{code}");
        let e = set(&mut p, json!({ "horizontal": 1 })).unwrap_err();
        assert!(e.contains("\"horizontal\" can't be 1"), "{e}");
    }
}
