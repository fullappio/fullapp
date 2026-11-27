//! WebView in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): a web page, or HTML, in FullWebView (a helper
//! class of widgets.dart over webview_flutter). The helper class, its imports and the package stay in
//! the registry entry (`packages`) and crate::widgets::support (`helpers`), written only when the project has one. Its rows are spec rows (`ROWS`);
//! Width and Height are the widget's own stored `width` / `height` (the size pair, without ∞), common stored fields.
//!
//! Kept as it was (PLAN_MIGRATION.md, bugs): the stored `label` of a new WebView has no row and is never exported.
//! Bypass Domain Restrictions (and its ⚙) is FFWebView's bypass, as the original's FlutterFlowWebView
//! (`initialSourceType: bypass ? SourceType.urlBypass : SourceType.url`, webviewx_plus): on the web the page comes
//! through the public CORS proxy webviewx_plus uses (api.codetabs.com), so a site that refuses to be framed shows all the
//! same; on mobile a web view isn't bound by framing rules and loads the address itself. (Decided 17/11 to load the page
//! as it is; taken back the same day: the setting was then shown and saved but did nothing, which the original doesn't
//! do.)

use super::panel::{spec_rows, Editor, PanelCtx, Row};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::widget_specs::{r, F, R};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::WebView,
    label: "WebView",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("WebView"),
    packages: &["webview_flutter"],
    stored: &[],
    description: "A web page from its address, or HTML («web_view», over webview_flutter), scrolling forced or not. Width and Height are the widget's stored width / \
        height (no height: 500).",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{f2ca}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Bypass Domain Restrictions", "Force Allow Horizontal Scrolling", "Force Allow Vertical Scrolling"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // right/strips/webview: Width unset; Height 500.
    p.height_mode = SizeMode::Fixed;
    p.height = 500.0;
    *p.label_mut() = "https://example.com".into();
}

/// The WebView rows (right/strips/webview), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("", "", F::Size),
    // 37-webview/03, 04: the HTML's field takes the URL's place over the switch; Bypass Domain Restrictions goes.
    r("Webview URL", "url", F::Path("https://flutter.dev")).when("html_on!=true"),
    r("Webview HTML Content", "html", F::Text("")).when("html_on"),
    r("Load content from HTML", "html_on", F::Switch(false)),
    r("Bypass Domain Restrictions", "bypass", F::Switch(false)).when("html_on!=true"),
    r("Force Allow Vertical Scrolling", "vertical", F::Switch(false)),
    r("Force Allow Horizontal Scrolling", "horizontal", F::Switch(false)),
];

static PROPS: [PropSpec; 6] = [
    spec_prop!("url", "Webview URL", PropType::Text, SpecValue::Text, "url", Some("url"), "the page's address; null: https://flutter.dev"),
    spec_prop!("loadFromHtml", "Load content from HTML", PropType::Bool, SpecValue::Bool, "html_on", None, "shows the html instead of the page; null: off"),
    spec_prop!("html", "HTML", PropType::Text, SpecValue::Text, "html", Some("html"), "the HTML shown while loadFromHtml is on («web_view»'s html); null: none"),
    spec_prop!("bypassDomainRestrictions", "Bypass Domain Restrictions", PropType::Bool, SpecValue::Bool, "bypass", Some("bypass"), "as the original (webviewx_plus urlBypass): on the web, the page comes through a public CORS proxy (api.codetabs.com), so a site that refuses to be framed shows; on mobile, no effect needed; null: off"),
    spec_prop!("verticalScroll", "Force Allow Vertical Scrolling", PropType::Bool, SpecValue::Bool, "vertical", Some("vertical"), "null: off"),
    spec_prop!("horizontalScroll", "Force Allow Horizontal Scrolling", PropType::Bool, SpecValue::Bool, "horizontal", Some("horizontal"), "null: off"),
];

/// The WebView's panel: its rows, then the 2 px the original leaves under the last switch.
fn webview_panel(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    super::ff_rows::draw(ui, ctx);
    // The original leaves 2 px more under the panel's last switch than a section's rule does (32-videoplayer/04,
    // 33-youtubeplayer/03, 37-webview/03: at the foot, after the last row).
    ui.add_space(2.0);
}

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(webview_panel))];

/// `FullWebView(url: …, html: …, width: …, height: …, verticalScroll: …, horizontalScroll: …)` on one line: html null
/// unless the content comes from HTML, a height of 500 when it has none.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let k = n.kind;
    let w = g.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
    let h = g.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "500.0".into());
    let html = if crate::widget_specs::on(p, k, "html_on") { g.spec_text(p, k, "html") } else { "null".into() };
    Call::new(g.names.web_view)
        .one_line()
        .arg("url", g.spec_text(p, k, "url"))
        .arg("html", html)
        .arg("width", w)
        .arg("height", h)
        .arg("verticalScroll", g.spec_on(p, k, "vertical"))
        .arg("horizontalScroll", g.spec_on(p, k, "horizontal"))
        .arg_if(g.spec_on(p, k, "bypass") != "false", "bypass", || g.spec_on(p, k, "bypass"))
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `FullWebView` = `SizedBox(width:, height:
/// ?? 500)` around webview_flutter's platform view, which takes the room it is given (rendering/platform_view.dart:
/// 144-155). The page is reserved.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::{prim::LeafRule, reserved};
    let (w, h) = reserved::dims(cx, &n.props);
    reserved::painted_sized(cx, n, w, Some(h.unwrap_or(500.0)), LeafRule::Biggest)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::WebView).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["html"]["bindable"], &props["loadFromHtml"]["type"]), (&json!("html"), &json!("boolean")));
    }

    /// The agent's address, HTML and scrolling reach FullWebView; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Web");
        let web = Node::new(Kind::WebView);
        let id = web.id;
        p.pages[0].root.children.push(web);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "url": "https://example.com", "loadFromHtml": true, "html": "<b>Hi</b>", "verticalScroll": true, "horizontalScroll": true,
            "bypassDomainRestrictions": true })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullWebView(url: 'https://example.com', html: '<b>Hi</b>', width: null, height: 500.0, verticalScroll: true, horizontalScroll: true, bypass: true),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["loadFromHtml"], &view["props"]["html"]), (&json!(true), &json!("<b>Hi</b>")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "url": null, "loadFromHtml": null, "verticalScroll": null, "horizontalScroll": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("FullWebView(url: 'https://flutter.dev', html: null, width: null, height: 500.0, \
            verticalScroll: false, horizontalScroll: false, bypass: true),"));
        let e = set(&mut p, json!({ "html": 3 })).unwrap_err();
        assert!(e.contains("\"html\" can't be 3"), "{e}");
    }

    /// Bypass Domain Restrictions (and its ⚙) is FullWebView's bypass.
    #[test]
    fn bypass_is_exported() {
        let mut p = Project::blank("Web");
        p.app_state.push(crate::model::Variable::new("flag", crate::model::VarType::Boolean, "true"));
        let mut on = Node::new(Kind::WebView);
        on.props.spec.insert("bypass".into(), "true".into());
        let mut bound = Node::new(Kind::WebView);
        bound.props.bindings.insert("bypass".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        p.pages[0].root.children = vec![on, bound, Node::new(Kind::WebView)];
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("horizontalScroll: false, bypass: true),") && code.contains("horizontalScroll: false, bypass: flag),"), "{code}");
        assert!(code.contains("horizontalScroll: false),"), "{code}");
        assert!(crate::codegen::widgets_file(&p).text.contains("kIsWeb && widget.bypass"));
    }

    /// Bypass Domain Restrictions does something, as in the original (webviewx_plus's urlBypass): on the web the page
    /// comes through its CORS proxy; off, or on mobile, the address itself. (It was exported but did nothing.)
    #[test]
    fn bypass_comes_through_the_original_s_proxy_on_the_web() {
        let mut p = Project::blank("Web");
        let mut on = Node::new(Kind::WebView);
        on.props.spec.insert("bypass".into(), "true".into());
        p.pages[0].root.children = vec![on];
        let widgets = crate::codegen::widgets_file(&p).text;
        assert!(widgets.contains("controller.loadRequest(Uri.parse(kIsWeb && widget.bypass ? 'https://api.codetabs.com/v1/proxy/?quest=${Uri.encodeComponent(widget.url)}' : widget.url));"), "{widgets}");
        assert!(widgets.contains("import 'package:flutter/foundation.dart' show Factory, kIsWeb;\n"), "{widgets}");
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::WebView).unwrap();
        assert!(schema["props"]["bypassDomainRestrictions"]["help"].as_str().unwrap_or_default().contains("CORS proxy"));
    }
}
