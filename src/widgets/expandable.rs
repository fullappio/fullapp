//! Expandable in the widget registry (PLAN_MIGRATION.md, phase 4, family 5).
//!
//! An Expandable is exported as a Flutter ExpansionTile (right/expandable): its header's text as the title (in Title
//! Medium), Initially Expanded, Has Icon (showTrailingIcon), the background and icon colours (collapsed or not), the
//! header alignment as expandedAlignment, and its children as the body. Its header's text is `text` (an imported
//! Expandable takes the text of its header; its expanded view, else its collapsed one, becomes its children:
//! ff_import). The Toggle Expandable action stays in actions.rs. Its rows are spec rows (`ROWS`, drawn by
//! right::spec_ui), Active View, Tap Header / Body and the icons read by the canvas.
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): Active View, Tap Header to Toggle, Tap Body to Expand / Collapse, the
//! Collapsed / Expanded Icon, Icon Size and the fixed or % Width / Height are shown and saved, never exported (the
//! ⚙ of Tap Body to Expand, the icons and Icon Size neither); Additional Flutter Properties are never written (they
//! are looked for in an `Expandable(` the code doesn't have).

use super::panel::{Editor, PanelCtx, Row};
use super::{from, spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{style, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::right::spec_ui;
use crate::widget_specs::{h, head, r, F, R};
use egui::Ui;
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Expandable,
    description: "A header that shows or hides its body when tapped, exported as Flutter's ExpansionTile: the header's text (title) and its children as the body (ExpansionTile's children). The Toggle Expandable action opens or closes it.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

/// Its rows (right/strips/expandable), drawn by right::spec_ui after Header.
pub(crate) static ROWS: &[R] = &[
    r("Active View", "view", F::Choice(&["Collapsed", "Expanded"], "Collapsed")),
    r("Initially Expanded", "initial", F::Switch(false)),
    r("Tap Header to Toggle", "tap_header", F::Switch(true)),
    r("Tap Body to Expand", "tap_expand", F::Switch(false)),
    r("Tap Body to Collapse", "tap_collapse", F::Switch(false)),
    head("Style Properties"),
    r("", "", F::Size),
    h("Background Color", "background", F::Color("")),
    r("Header Alignment", "header_align", F::Choice(&["Center", "Start", "End"], "Center")),
    head("Icon Properties"),
    r("Has Icon", "has_icon", F::Switch(true)),
    r("Collapsed Icon", "collapsed_icon", F::Icon("expand_more")).when("has_icon"),
    r("Expanded Icon", "expanded_icon", F::Icon("expand_less")).when("has_icon"),
    h("Icon Size", "icon_size", F::Opt).when("has_icon"), h("Icon Color", "icon_color", F::Color("")).when("has_icon"),
];

const VIEWS: &[(&str, &str)] = &[("Collapsed", "collapsed"), ("Expanded", "expanded")];
const ALIGNS: &[(&str, &str)] = &[("Center", "center"), ("Start", "start"), ("End", "end")];

// `title` is ExpansionTile's: the header's text, kept in the stored `text`.
static PROPS: [PropSpec; 13] = [
    PropSpec { name: "title", label: "Header", ty: PropType::Text, optional: false, help: "the header's text (ExpansionTile's title: Text(…) in Title Medium)", binding: Some("text"),
        fields: &["text"], get: |p| json!(p.text), set: |p, v| { p.text = from("title", v)?; Ok(()) } },
    spec_prop!("activeView", "Active View", PropType::Choice(&["collapsed", "expanded"]), SpecValue::Choice(VIEWS), "view", None,
        "the view the editor's canvas shows; null: collapsed; not exported"),
    spec_prop!("initiallyExpanded", "Initially Expanded", PropType::Bool, SpecValue::Bool, "initial", Some("initial"),
        "open when the page shows; null: false; a variable on \"initial\" is exported (the panel has no ⚙)"),
    spec_prop!("tapHeaderToExpand", "Tap Header to Toggle", PropType::Bool, SpecValue::Bool, "tap_header", None, "null: true; not exported"),
    spec_prop!("tapBodyToExpand", "Tap Body to Expand", PropType::Bool, SpecValue::Bool, "tap_expand", Some("tap_expand"), "null: false; not exported, nor its ⚙"),
    spec_prop!("tapBodyToCollapse", "Tap Body to Collapse", PropType::Bool, SpecValue::Bool, "tap_collapse", None, "null: false; not exported"),
    spec_prop!("backgroundColor", "Background Color", PropType::Color, SpecValue::Color, "background", Some("background"),
        "the tile's background, open or closed (backgroundColor and collapsedBackgroundColor); null or \"\": none"),
    spec_prop!("expandedAlignment", "Header Alignment", PropType::Choice(&["center", "start", "end"]), SpecValue::Choice(ALIGNS), "header_align", None,
        "Alignment.center, centerLeft or centerRight; null: center"),
    spec_prop!("showTrailingIcon", "Has Icon", PropType::Bool, SpecValue::Bool, "has_icon", Some("has_icon"),
        "the arrow at the end of the header; null: true; a variable on \"has_icon\" is exported (the panel has no ⚙)"),
    spec_prop!("expandIcon", "Collapsed Icon", PropType::Text, SpecValue::Text, "collapsed_icon", Some("collapsed_icon"),
        "the icon while collapsed, a Material icon's name; null: expand_more; not exported, nor its ⚙"),
    spec_prop!("collapseIcon", "Expanded Icon", PropType::Text, SpecValue::Text, "expanded_icon", Some("expanded_icon"),
        "the icon while expanded, a Material icon's name; null: expand_less; not exported, nor its ⚙"),
    spec_prop!("iconSize", "Icon Size", PropType::Number, SpecValue::Number, "icon_size", Some("icon_size"), "null: unset; not exported, nor its ⚙"),
    spec_prop!("iconColor", "Icon Color", PropType::Color, SpecValue::Color, "icon_color", Some("icon_color"),
        "the arrow's colour, open or closed (iconColor and collapsedIconColor); null or \"\": the theme's"),
];

/// The Expandable Properties section (right/strips/expandable): Header ⚙ (a one-line field), then the rows.
static PANEL: [Row; 2] = [Row::Property("Header", Editor::TextLine("title")), Row::Editor(Editor::Custom(rows))];

fn rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    spec_ui(ui, ctx.kind, ctx.id, ctx.props, ctx.theme, ctx.bindings, ctx.choices, ctx.custom_icons, ctx.spacing_tokens, 0..usize::MAX);
}

/// `ExpansionTile(title, initiallyExpanded, showTrailingIcon, the colours, expandedAlignment, children)` for a call
/// written at `ind`: the header's text (or its variable) in Title Medium, the switches (or their variables), the
/// background and icon colours (or their variables) each written twice on one line while set.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let k = n.kind;
    let mut c = Call::new("ExpansionTile")
        .arg("title", format!("Text({}, style: {})", g.bound_text(p, "text", &p.text), style("Title Medium")))
        .arg("initiallyExpanded", g.spec_on(p, k, "initial"))
        .arg("showTrailingIcon", g.spec_on(p, k, "has_icon"));
    if let Some(color) = g.spec_color(p, k, "background") {
        c = c.arg_block(vec![(Some(0), format!("backgroundColor: {color}, collapsedBackgroundColor: {color},"))]);
    }
    if let Some(color) = g.spec_color(p, k, "icon_color") {
        c = c.arg_block(vec![(Some(0), format!("iconColor: {color}, collapsedIconColor: {color},"))]);
    }
    let alignment = match crate::widget_specs::text(p, k, "header_align").as_str() { "Start" => "centerLeft", "End" => "centerRight", _ => "center" };
    c.arg("expandedAlignment", format!("Alignment.{alignment}")).children(g.children_block(n, ind, None))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::Expandable).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["title"]["default"], &props["title"]["bindable"]), (&json!("Expandable header"), &json!("text")));
        assert_eq!(props["activeView"]["choices"], json!(["collapsed", "expanded"]));
        assert_eq!(props["expandedAlignment"]["choices"], json!(["center", "start", "end"]));
        // The rows' defaults hold while their entries aren't stored.
        for name in ["activeView", "initiallyExpanded", "backgroundColor", "showTrailingIcon", "expandIcon", "iconSize", "iconColor"] {
            assert_eq!(props[name]["default"], Value::Null, "{name}");
        }
        assert_eq!((&props["initiallyExpanded"]["bindable"], &props["showTrailingIcon"]["bindable"]), (&json!("initial"), &json!("has_icon")));
        assert!(schema["description"].as_str().unwrap().contains("ExpansionTile"));
    }

    fn set(p: &mut Project, id: u64, props: Value) -> Result<(), String> {
        crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props }).map(|_| ())
    }

    /// The agent's props reach the Expandable and its ExpansionTile; wrong values are refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Expandable");
        let mut expandable = Node::new(Kind::Expandable);
        expandable.children.push(Node::new(Kind::Text));
        let id = expandable.id;
        p.pages[0].root.children.push(expandable);
        set(&mut p, id, json!({ "title": "More", "activeView": "expanded", "initiallyExpanded": true, "tapHeaderToExpand": false, "tapBodyToExpand": true, "tapBodyToCollapse": true,
            "backgroundColor": "Primary", "expandedAlignment": "start", "showTrailingIcon": false, "expandIcon": "add", "collapseIcon": "remove", "iconSize": 20, "iconColor": "#E53935" })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!(n.props.text, "More");
        assert_eq!((n.props.spec["view"].as_str(), n.props.spec["header_align"].as_str(), n.props.spec["icon_color"].as_str()), ("Expanded", "Start", "#e53935ff"));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        for line in ["ExpansionTile(", "title: Text('More', style: FlutterFlowTheme.of(context).titleMedium),", "initiallyExpanded: true,", "showTrailingIcon: false,",
            "backgroundColor: FlutterFlowTheme.of(context).primary, collapsedBackgroundColor: FlutterFlowTheme.of(context).primary,",
            "iconColor: Color(0xFFE53935), collapsedIconColor: Color(0xFFE53935),", "expandedAlignment: Alignment.centerLeft,", "children: <Widget>[", "Text('Hello World',"] {
            assert!(code.contains(line), "{line}\n{code}");
        }
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["title"], &view["props"]["expandedAlignment"], &view["props"]["iconColor"], &view["props"]["iconSize"]),
            (&json!("More"), &json!("start"), &json!("#E53935"), &json!(20)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec") && !view["props"].as_object().unwrap().contains_key("text"), "{view}");
        // Null gives a row back its default.
        set(&mut p, id, json!({ "expandedAlignment": null, "backgroundColor": null })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("expandedAlignment: Alignment.center,") && !code.contains("collapsedBackgroundColor:"), "{code}");
        for (prop, wrong, message) in [("expandedAlignment", json!("left"), "\"expandedAlignment\" is one of center, start, end"), ("activeView", json!("open"), "\"activeView\" is one of collapsed, expanded"),
            ("initiallyExpanded", json!(1), "\"initiallyExpanded\" can't be 1"), ("title", json!(3), "\"title\" can't be 3")] {
            let e = set(&mut p, id, json!({ prop: wrong })).unwrap_err();
            assert!(e.contains(message), "{e}");
        }
    }
}
