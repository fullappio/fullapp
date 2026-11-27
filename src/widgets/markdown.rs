//! Markdown and HtmlView in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): a text shown formatted,
//! flutter_markdown's MarkdownBody (Markdown) or flutter_widget_from_html_core's HtmlWidget (HtmlView), the text from
//! the stored `text` or a variable. The packages (exported by widgets.dart) are named in its registry entry (`WidgetSpec::packages`). A
//! new Markdown is exported in Expanded (its stored flex, model::Node::new).
//!
//! Fixed (PLAN_MIGRATION.md, bugs): the ⚙ of Markdown's Selectable is exported (it was shown and saved only).

use super::panel::{Editor, PanelCtx, Row};
use super::{from, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, VarType};
use egui::Ui;
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Markdown,
    label: "Markdown",
    new: new_markdown_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &["flutter_markdown"],
    stored: &[],
    description: "Markdown text shown formatted (flutter_markdown's MarkdownBody), from the data or a variable; selectable or not.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9db}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_markdown_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    p.width_mode = SizeMode::Fill;
    // right/strips/markdown, round19/code/Markdown.dart: the new widget's text, selectable.
    *p.text_mut() = "# Header 1\n## Header 2\n### Header 3\n\n*This text will be italic*\n\n**This text will be bold**".into();
    p.form_mut().selectable = true;
    // Exported in Expanded when added to a page (round19/code, round20/code/DataTable.dart).
    p.flex = 1;
}

pub static HTML: WidgetSpec = WidgetSpec {
    kind: Kind::HtmlView,
    label: "HtmlView",
    new: new_html_view_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(html_code(g, n)),
    rows: &[],
    title: None,
    packages: &["flutter_widget_from_html_core"],
    stored: &[],
    description: "HTML shown as widgets (flutter_widget_from_html_core's HtmlWidget), from the html or a variable.",
    props: &HTML_PROPS,
    rules: super::no_rules,
    panel: &HTML_PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e93a}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_html_view_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    p.width_mode = SizeMode::Fill;
    *p.text_mut() = "<h2>Hello</h2><p>Some <b>HTML</b> content.</p><ul><li>One</li><li>Two</li></ul>".into();
}

static PROPS: [PropSpec; 2] = [
    PropSpec { name: "data", label: "Data", ty: PropType::Text, optional: false, help: "the Markdown text", binding: Some("text"), fields: &["text"],
        get: |p| json!(p.text()), set: |p, v| { *p.text_mut() = from("data", v)?; Ok(()) }, ff: None, dart: None },
    // Not `selectable`: the stored `selectable` is a Text's (SelectionArea).
    PropSpec { name: "selectableText", label: "Selectable", ty: PropType::Bool, optional: false, help: "MarkdownBody's selectable: the text can be selected",
        binding: Some("selectable"), fields: &["form.selectable"], get: |p| json!(p.form().selectable), set: |p, v| { p.form_mut().selectable = from("selectableText", v)?; Ok(()) }, ff: Some("markdown.selectableValue"), dart: None },
];

static HTML_PROPS: [PropSpec; 1] = [
    // The panel has no ⚙ for it; the export reads the variable.
    PropSpec { name: "html", label: "HTML", ty: PropType::Text, optional: false, help: "the HTML shown (HtmlWidget's html)", binding: Some("text"), fields: &["text"],
        get: |p| json!(p.text()), set: |p, v| { *p.text_mut() = from("html", v)?; Ok(()) }, ff: None, dart: None },
];

/// Its rows after Value Key, without a title (right/strips/markdown): Data ⚙ and Selectable ⚙.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// The HtmlView Properties section: the HTML in a code editor.
static HTML_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(html_panel))];

/// Data ⚙ in a box 104 high that scrolls its text (61-markdown/02: five lines show), Selectable ⚙ (on); at the
/// original's measures (crate::widgets::fine).
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine;
    use egui::{pos2, vec2, Id, Rect};
    let id = ctx.id;
    fine::body(ui, |ui, lay| {
        fine::label(ui, ctx, lay.x, lay.y, "Data", Some(("text", VarType::String)));
        let r = Rect::from_min_size(pos2(lay.x, lay.y + fine::UNDER), vec2(lay.w, 104.0));
        if !crate::text_panel::bound_chip(ui, Rect::from_min_size(r.min, vec2(lay.w, fine::FIELD)), (id, "text"), ctx.bindings, "text") {
            let edit = Id::new(("markdown-data", id));
            let focused = ui.memory(|m| m.has_focus(edit));
            crate::text_panel::frame(ui, r, egui::Color32::TRANSPARENT, focused);
            let inner = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 4.0), pos2(r.right() - 4.0, r.bottom() - 4.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
            child.set_clip_rect(inner.intersect(ui.clip_rect()));
            egui::ScrollArea::vertical().id_salt(("markdown-scroll", id)).max_height(inner.height()).auto_shrink([false, false]).show(&mut child, |ui| {
                ui.add(egui::TextEdit::multiline(ctx.props.text_mut()).id(edit).frame(false).font(crate::setup_kit::regular(13.0)).text_color(fine::TEXT)
                    .margin(egui::Margin { left: 0, right: 0, top: 0, bottom: 4 }).desired_width(f32::INFINITY));
            });
        }
        lay.next(fine::UNDER + 104.0);
        // Selectable's label 179 under Data's (61-markdown/02).
        lay.y += 3.0;
        let mut on = ctx.props.form().selectable;
        if fine::switch_row(ui, lay, ctx, "Selectable", Some(("selectable", VarType::Boolean)), &mut on, true) { ctx.props.form_mut().selectable = on; }
    });
}

/// The HTML with its ⚙ (the variable on "text", which the export reads).
fn html_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, choices) = (ctx.id, ctx.choices);
    let text = ctx.props.text_mut();
    crate::bindings::row_keyed(ui, "HTML", id, "text", VarType::String, ctx.bindings, choices, |ui| {
        ui.add(egui::TextEdit::multiline(text).desired_rows(5).desired_width(f32::INFINITY).code_editor());
    });
}

/// The Markdown sheet of FlutterFlow's apps (Material 2), whatever the app's own theme.
const MARKDOWN_SHEET: &str = "MarkdownStyleSheet.fromTheme(ThemeData(useMaterial3: false, brightness: Theme.of(context).brightness))";

/// `MarkdownBody(data: …, selectable: …, styleSheet: …)` on one line.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    Call::new("MarkdownBody").one_line().arg("data", g.bound_text(p, "text", p.text())).arg("selectable", crate::bindings::dart_value(g.project, p, "selectable").unwrap_or_else(|| p.form().selectable.to_string()))
        // FlutterFlow's apps run under `ThemeData(useMaterial3: false)`: its Markdown has the Material 2 sheet, as its
        // builder draws it (61-markdown/01).
        .arg("styleSheet", MARKDOWN_SHEET)
}

/// `HtmlWidget(…)` on one line.
pub fn html_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    Call::new("HtmlWidget").one_line().inline(g.bound_text(p, "text", p.text()))
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7; § 3.18, contenu réservé): the package's
/// own composition in the new engine, from the text as the export writes it (its variable already resolved in `n`):
/// `MarkdownBody(data:, selectable:)` of flutter_markdown 0.7.3+1 (`layout::markdown`) or `HtmlWidget(html)` of
/// flutter_widget_from_html_core 0.16 (`layout::html`).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    let p = &n.props;
    let text = crate::render::resolve_text(cx.project, cx.rt, p.text());
    match n.kind {
        Kind::HtmlView => crate::layout::html::html_widget(cx, &text),
        _ => crate::layout::markdown::markdown_body_m2(cx, &text, p.form().selectable),
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Markdown).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["selectableText"]["default"], &props["data"]["bindable"]), (&json!(true), &json!("text")));
        assert!(props["data"]["default"].as_str().unwrap().starts_with("# Header 1"));
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::HtmlView).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::HTML.props.len());
        assert_eq!((&props["html"]["type"], &props["html"]["bindable"]), (&json!("string"), &json!("text")));
    }

    /// The agent's data, Selectable and HTML reach MarkdownBody and HtmlWidget.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Markdown");
        let (md, html) = (Node::new(Kind::Markdown), Node::new(Kind::HtmlView));
        let (md_id, html_id) = (md.id, html.id);
        p.pages[0].root.children.extend([md, html]);
        let set = |p: &mut Project, id: u64, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, md_id, json!({ "data": "**Hi**", "selectableText": false })).unwrap();
        set(&mut p, html_id, json!({ "html": "<b>Hi</b>" })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("MarkdownBody(data: '**Hi**', selectable: false, styleSheet: {}),", super::MARKDOWN_SHEET)) && code.contains("HtmlWidget('<b>Hi</b>'),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(md_id).unwrap());
        assert_eq!((&view["props"]["data"], &view["props"]["selectableText"]), (&json!("**Hi**"), &json!(false)));
        assert!(!view["props"].as_object().unwrap().contains_key("text"), "{view}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(html_id).unwrap());
        assert_eq!(view["props"]["html"], json!("<b>Hi</b>"));
        let e = set(&mut p, md_id, json!({ "selectableText": "yes" })).unwrap_err();
        assert!(e.contains("\"selectableText\" can't be"), "{e}");
    }

    /// The ⚙ of Markdown's Selectable is exported.
    #[test]
    fn selectable_from_a_variable_is_exported() {
        fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
            n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        let mut p = Project::blank("Bugs");
        for (name, ty, value) in [("value", crate::model::VarType::Double, "4"), ("flag", crate::model::VarType::Boolean, "true"), ("name", crate::model::VarType::String, "Ada"),
            ("tint", crate::model::VarType::Color, "#FF5722")] {
            p.app_state.push(crate::model::Variable::new(name, ty, value));
        }
        let mut md = Node::new(Kind::Markdown);
        bind(&mut md, "selectable", "flag", "Boolean");
        p.pages[0].root.children.push(md);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("selectable: flag, styleSheet:"), "{code}");
    }
}
