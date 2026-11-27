use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use serde_json::json;
use super::{PropSpec, PropType, WidgetSpec, from};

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
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9db}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_markdown_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
    *p.text_mut() = "# Header 1\n## Header 2\n### Header 3\n\n*This text will be italic*\n\n**This text will be bold**".into();
    p.form_mut().selectable = true;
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
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e93a}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_html_view_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
    *p.text_mut() = "<h2>Hello</h2><p>Some <b>HTML</b> content.</p><ul><li>One</li><li>Two</li></ul>".into();
}

static PROPS: [PropSpec; 2] = [
    PropSpec { name: "data", label: "Data", ty: PropType::Text, optional: false, help: "the Markdown text", binding: Some("text"), fields: &["text"],
        get: |p| json!(p.text()), set: |p, v| { *p.text_mut() = from("data", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "selectableText", label: "Selectable", ty: PropType::Bool, optional: false, help: "MarkdownBody's selectable: the text can be selected",
        binding: Some("selectable"), fields: &["form.selectable"], get: |p| json!(p.form().selectable), set: |p, v| { p.form_mut().selectable = from("selectableText", v)?; Ok(()) }, ff: Some("markdown.selectableValue"), dart: None },
];

static HTML_PROPS: [PropSpec; 1] = [
    PropSpec { name: "html", label: "HTML", ty: PropType::Text, optional: false, help: "the HTML shown (HtmlWidget's html)", binding: Some("text"), fields: &["text"],
        get: |p| json!(p.text()), set: |p, v| { *p.text_mut() = from("html", v)?; Ok(()) }, ff: None, dart: None },
];

const MARKDOWN_SHEET: &str = "MarkdownStyleSheet.fromTheme(ThemeData(useMaterial3: false, brightness: Theme.of(context).brightness))";

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    Call::new("MarkdownBody").one_line().arg("data", g.bound_text(p, "text", p.text())).arg("selectable", crate::core::bindings::dart_value(g.project, p, "selectable").unwrap_or_else(|| p.form().selectable.to_string()))
        .arg("styleSheet", MARKDOWN_SHEET)
}

pub(crate) fn html_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    Call::new("HtmlWidget").one_line().inline(g.bound_text(p, "text", p.text()))
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Markdown).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["selectableText"]["default"], &props["data"]["bindable"]), (&json!(true), &json!("text")));
        assert!(props["data"]["default"].as_str().unwrap().starts_with("# Header 1"));
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::HtmlView).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::HTML.props.len());
        assert_eq!((&props["html"]["type"], &props["html"]["bindable"]), (&json!("string"), &json!("text")));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Markdown");
        let (md, html) = (Node::new(Kind::Markdown), Node::new(Kind::HtmlView));
        let (md_id, html_id) = (md.id, html.id);
        p.pages[0].root.children.extend([md, html]);
        let set = |p: &mut Project, id: u64, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, md_id, json!({ "data": "**Hi**", "selectableText": false })).unwrap();
        set(&mut p, html_id, json!({ "html": "<b>Hi</b>" })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("MarkdownBody(data: '**Hi**', selectable: false, styleSheet: {}),", super::MARKDOWN_SHEET)) && code.contains("HtmlWidget('<b>Hi</b>'),"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(md_id).unwrap());
        assert_eq!((&view["props"]["data"], &view["props"]["selectableText"]), (&json!("**Hi**"), &json!(false)));
        assert!(!view["props"].as_object().unwrap().contains_key("text"), "{view}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(html_id).unwrap());
        assert_eq!(view["props"]["html"], json!("<b>Hi</b>"));
        let e = set(&mut p, md_id, json!({ "selectableText": "yes" })).unwrap_err();
        assert!(e.contains("\"selectableText\" can't be"), "{e}");
    }

    #[test]
    fn selectable_from_a_variable_is_exported() {
        fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
            n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
        }
        let mut p = Project::blank("Bugs");
        for (name, ty, value) in [("value", crate::core::model::VarType::Double, "4"), ("flag", crate::core::model::VarType::Boolean, "true"), ("name", crate::core::model::VarType::String, "Ada"),
            ("tint", crate::core::model::VarType::Color, "#FF5722")] {
            p.app_state.push(crate::core::model::Variable::new(name, ty, value));
        }
        let mut md = Node::new(Kind::Markdown);
        bind(&mut md, "selectable", "flag", "Boolean");
        p.pages[0].root.children.push(md);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("selectable: flag, styleSheet:"), "{code}");
    }
}
