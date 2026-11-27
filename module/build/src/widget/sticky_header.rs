use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use crate::editor::property::widget_specs::{F, R, r};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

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
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e9cb}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Allow Header Overlap"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
}

fn new_children() -> Vec<crate::core::model::Node> {
    #[allow(unused_imports)]
    use crate::core::model::*;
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
        }).kids(vec![Node::new(Kind::Row).with(|p| *p.cross_axis_mut() = crate::core::model::CrossAxis::Center).kids(vec![circle, label, chevron])])
    };
    let content = Node::new(Kind::Column).with(|p| *p.spacing_mut() = 4.0).kids((0..5).map(|_| item()).collect());
    vec![slot("StickyHeader Header", header), slot("StickyHeader Content", content)]
}

pub(crate) static ROWS: &[R] = &[
    r("Allow Header Overlap", "overlap", F::Switch(false)),
];

static PROPS: [PropSpec; 1] = [
    spec_prop!("overlapHeaders", "Allow Header Overlap", PropType::Bool, SpecValue::Bool, "overlap", Some("overlap"),
        "the content scrolls under the header instead of below it; null: false"),
];

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let parts = g.block(ind + 1, |g, at| {
        g.line(at, "header:");
        g.one(n.children.first(), at + 1, "const SizedBox()");
        g.line(at, "content: Column(mainAxisSize: MainAxisSize.min, children:");
        g.list(n.children.get(1..).unwrap_or_default(), at + 1);
        g.line(at, "),");
    });
    Call::new("StickyHeader").inline(format!("overlapHeaders: {}", g.spec_on(&n.props, n.kind, "overlap"))).arg_block(parts)
}
