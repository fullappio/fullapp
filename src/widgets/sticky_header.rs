//! StickyHeader in the widget registry (PLAN_MIGRATION.md, phase 4, family 5): sticky_headers' StickyHeader, its first
//! child the header that stays on top, the others its content in a Column (a header Container and three ListTiles on
//! a new one, WidgetSpec::children). The package (sticky_headers, exported by widgets.dart) is named in
//! its registry entry (`WidgetSpec::packages`). Its one row is a spec row (`ROWS`); its ⚙ is exported.

use super::panel::{Editor, Row};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::widget_specs::{r, F, R};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::StickyHeader,
    label: "StickyHeader",
    new: new_props,
    children: new_children,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: ROWS,
    title: Some("Sticky Header Properties"),
    packages: &["sticky_headers"],
    stored: &[],
    description: "A header that stays on top while its content scrolls under it (sticky_headers' StickyHeader): its first child is the header, the others its content, in a Column of their height.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9cb}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Allow Header Overlap"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    p.width_mode = SizeMode::Fill;
}

fn new_children() -> Vec<crate::model::Node> {
    #[allow(unused_imports)]
    use crate::model::*;
    // 60-stickyheader/01: « StickyHeader Header » (a Container 12 / 16 in, « Header » in Title Medium) and
    // « StickyHeader Content » (a Column of five rows 4 apart: a white Container 12 / 16 in holding a Row of the
    // « A » circle 44 in Primary, « List Item » and a chevron).
    let slot = |name: &str, child: Node| { let mut s = Node::new(Kind::PlaceholderWidget).kids(vec![child]); s.name = name.into(); s };
    let header = Node::new(Kind::Container)
        .with(|p| {
            p.width_mode = SizeMode::Fill;
            p.height_mode = SizeMode::Auto;
            *p.fill_mut() = ColorRef::theme("Primary Background");
            p.padding = [16.0, 12.0, 16.0, 12.0];
            *p.align_mut() = Align9 { x: -1, y: 0 };
        })
        .kids(vec![super::sample_text("Header", "Title Medium")]);
    let item = || {
        let circle = Node::new(Kind::Container).with(|p| {
            p.width_mode = SizeMode::Fixed;
            p.width = 44.0;
            p.height_mode = SizeMode::Fixed;
            p.height = 44.0;
            *p.fill_mut() = ColorRef::theme("Primary");
            *p.radius_mut() = 22.0;
            *p.align_mut() = Align9 { x: 0, y: 0 };
        }).kids(vec![super::sample_text("A", "Title Large").with(|p| *p.color_mut() = ColorRef::theme("Info"))]);
        let label = super::sample_text("List Item", "Body Large").with(|p| { p.padding = [16.0, 0.0, 0.0, 0.0]; p.flex = 1; *p.color_mut() = ColorRef::theme("Primary Text"); });
        let chevron = Node::new(Kind::Icon).with(|p| { *p.icon_mut() = "chevron_right_rounded".into(); *p.color_mut() = ColorRef::theme("Secondary Text"); *p.icon_size_mut() = 24.0; });
        Node::new(Kind::Container).with(|p| {
            p.width_mode = SizeMode::Fill;
            p.height_mode = SizeMode::Auto;
            *p.fill_mut() = ColorRef::theme("Secondary Background");
            p.padding = [16.0, 12.0, 16.0, 12.0];
        }).kids(vec![Node::new(Kind::Row).with(|p| *p.cross_axis_mut() = crate::model::CrossAxis::Center).kids(vec![circle, label, chevron])])
    };
    let content = Node::new(Kind::Column).with(|p| *p.spacing_mut() = 4.0).kids((0..5).map(|_| item()).collect());
    vec![slot("StickyHeader Header", header), slot("StickyHeader Content", content)]
}

/// Its row (right/strips/stickyheader), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("Allow Header Overlap", "overlap", F::Switch(false)),
];

static PROPS: [PropSpec; 1] = [
    spec_prop!("overlapHeaders", "Allow Header Overlap", PropType::Bool, SpecValue::Bool, "overlap", Some("overlap"),
        "the content scrolls under the header instead of below it; null: false"),
];

/// The Sticky Header Properties section: Allow Header Overlap ⚙.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(|ui, ctx| super::fine::spec(ui, ctx, ROWS)))];


/// `StickyHeader(overlapHeaders: …,` then `header:` the first child (`[child][0]`, or `const SizedBox()`) and `content:
/// Column(mainAxisSize: MainAxisSize.min, children:` the others, written by the generator, for a call at `ind`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let parts = g.block(ind + 1, |g, at| {
        g.line(at, "header:");
        g.one(n.children.first(), at + 1, "const SizedBox()");
        g.line(at, "content: Column(mainAxisSize: MainAxisSize.min, children:");
        g.list(n.children.get(1..).unwrap_or_default(), at + 1);
        g.line(at, "),");
    });
    Call::new("StickyHeader").inline(format!("overlapHeaders: {}", g.spec_on(&n.props, n.kind, "overlap"))).arg_block(parts)
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `StickyHeader(header:, content:
/// Column(min, children))`, sticky_headers' render box at rest (`prim::sticky`): as wide as the content, the content
/// under the header (or under it with Overlap Headers). Without a `Scrollable` above, the app throws
/// (`Scrollable.of(context)!`, widget.dart:63); the canvas lays it out all the same.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::geom::Axis;
    use crate::layout::prim::{FlexSpec, MainAxisSize, Prim};
    use crate::layout::{compose, reserved};
    let header = reserved::one_or(cx, n.children.first(), |cx| compose::sized_box(&mut cx.tree, None, None, None));
    let mut holder = n.clone();
    holder.children = n.children.get(1..).unwrap_or_default().to_vec();
    let kids = cx.children(&holder);
    let column = FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() };
    let content = compose::flex(&mut cx.tree, column, &kids);
    let overlap = crate::widget_specs::on(&n.props, n.kind, "overlap");
    compose::multi(&mut cx.tree, Prim::StickyHeader { overlap }, &[content, header], "StickyHeader")
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::StickyHeader).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["overlapHeaders"]["default"], &props["overlapHeaders"]["bindable"]), (&Value::Null, &json!("overlap")));
        assert!(schema["description"].as_str().unwrap().contains("first child is the header"));
    }

    /// The agent's Allow Header Overlap reaches the StickyHeader; null gives the row's default back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Sticky");
        let sticky = Node::new(Kind::StickyHeader);
        let id = sticky.id;
        p.pages[0].root.children.push(sticky);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "overlapHeaders": true })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("StickyHeader(overlapHeaders: true,\n") && code.contains("content: Column(mainAxisSize: MainAxisSize.min, children:\n"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["overlapHeaders"], json!(true));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "overlapHeaders": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("StickyHeader(overlapHeaders: false,\n"));
        let e = set(&mut p, json!({ "overlapHeaders": "yes" })).unwrap_err();
        assert!(e.contains("\"overlapHeaders\" can't be \"yes\""), "{e}");
    }

    /// Allow Header Overlap from a variable (its ⚙) is exported.
    #[test]
    fn the_overlap_variable_is_exported() {
        let mut p = Project::blank("Sticky");
        p.app_state.push(crate::model::Variable::new("flag", crate::model::VarType::Boolean, "true"));
        let mut sticky = Node::new(Kind::StickyHeader);
        sticky.props.bindings.insert("overlap".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        p.pages[0].root.children.push(sticky);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("StickyHeader(overlapHeaders: flag,\n"), "{code}");
    }

    /// Without a scroll view above it the app throws (`Scrollable.of()`); the canvas reports it as a constraint error
    /// (hatched, in the project's diagnostics). Under a scrolling Column it lays out quietly.
    #[test]
    fn without_a_scroll_view_it_is_an_error() {
        let mut p = Project::blank("Sticky");
        let sticky = Node::new(Kind::StickyHeader);
        let id = sticky.id;
        p.pages[0].root.props.scroll_mut().scrollable = false;
        p.pages[0].root.children.push(sticky);
        let errors = crate::layout::diagnose(&p);
        assert!(errors.iter().any(|(_, n, m)| *n == id && m.starts_with("Scrollable.of() was called")), "{errors:?}");
        p.pages[0].root.props.scroll_mut().scrollable = true;
        let errors = crate::layout::diagnose(&p);
        assert!(!errors.iter().any(|(_, n, _)| *n == id), "{errors:?}");
    }
}
