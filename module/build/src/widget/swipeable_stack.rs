use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{Kind, Node};
use crate::editor::property::widget_specs::{F, R, h, r};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::SwipeableStack,
    label: "SwipeableStack",
    new: new_props,
    children: new_children,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: ROWS,
    title: Some("SwipeableStack Properties"),
    packages: &[],
    stored: &[],
    description: "A stack of cards swiped away one by one («swipeable_stack»): each child is a card (or cards generated from a list); its height is the stored height.",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e989}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Loop"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
    p.height_mode = SizeMode::Fixed;
    p.height = 280.0;
    p.flex = 1;
}

fn new_children() -> Vec<crate::core::model::Node> {
    #[allow(unused_imports)]
    use crate::core::model::*;
    (0..4u32)
        .map(|i| {
            Node::new(Kind::PlaceholderWidget).kids(vec![Node::new(Kind::Image).with(|p| {
                p.width_mode = SizeMode::Fill;
                p.height_mode = SizeMode::Fill;
                *p.radius_mut() = 16.0;
                *p.image_fit_mut() = crate::core::model::ImageFit::Cover;
                *p.image_seed_mut() = 30 + i;
                *p.image_path_mut() = crate::core::model::default_photo();
            })])
        })
        .collect()
}

pub(crate) const DIRECTIONS: &[(&str, &str)] = &[("All", "all"), ("Down", "down"), ("Up", "up"), ("Left", "left"), ("Right", "right"), ("Horizontal", "horizontal"), ("Vertical", "vertical")];

pub fn allowed_drag(direction: &str, dx: f32, dy: f32) -> (f32, f32) {
    let mut x = if matches!(direction, "Vertical" | "Up" | "Down") { 0.0 } else { dx };
    let mut y = if matches!(direction, "Horizontal" | "Left" | "Right") { 0.0 } else { dy };
    if (direction == "Left" && x > 0.0) || (direction == "Right" && x < 0.0) { x = 0.0; }
    if (direction == "Up" && y > 0.0) || (direction == "Down" && y < 0.0) { y = 0.0; }
    (x, y)
}

pub(crate) static ROWS: &[R] = &[
    r("Loop", "loop", F::Switch(false)),
    r("Allowed Swipe Direction", "direction", F::Choice(&["All", "Down", "Up", "Left", "Right", "Horizontal", "Vertical"], "All")),
    h("Card Display Count", "count", F::Int(3)), h("Next Card Scale", "scale", F::Num(0.9)),
    h("Swipe Threshold", "threshold", F::Opt), h("Max Angle", "max_angle", F::Opt),
    r("Back Card Offset", "", F::Note),
    h("Horizontal", "offset_x", F::Opt), h("Vertical", "offset_y", F::Opt),
    r("Card Padding", "card_pad", F::Pad(0.0, 0.0, 0.0, 0.0)),
];

static PROPS: [PropSpec; 10] = [
    spec_prop!("loop", "Loop", PropType::Bool, SpecValue::Bool, "loop", Some("loop"), "the first card comes back after the last; null: false").with_ff("swipeableStack.loopValue"),
    spec_prop!("direction", "Allowed Swipe Direction", PropType::Choice(&["all", "down", "up", "left", "right", "horizontal", "vertical"]), SpecValue::Choice(DIRECTIONS), "direction", Some("direction"),
        "the directions a card can be swiped in; null: all"),
    spec_prop!("displayCount", "Card Display Count", PropType::Number, SpecValue::Number, "count", Some("count"),
        "the cards shown at once (rounded, at least 1); null: 3").with_ff("swipeableStack.cardDisplayCountValue"),
    spec_prop!("nextCardScale", "Next Card Scale", PropType::Number, SpecValue::Number, "scale", Some("scale"), "the scale of each card behind the top one; null: 0.9").with_ff("swipeableStack.scaleValue"),
    spec_prop!("threshold", "Swipe Threshold", PropType::Number, SpecValue::Number, "threshold", Some("threshold"),
        "the share of the width a card must be dragged to go; null or empty: 0.5"),
    spec_prop!("maxAngle", "Max Angle", PropType::Number, SpecValue::Number, "max_angle", Some("max_angle"),
        "the card's rotation (degrees) at a full width's drag; null or empty: 30"),
    spec_prop!("backCardOffsetX", "Back Card Offset › Horizontal", PropType::Number, SpecValue::Number, "offset_x", Some("offset_x"),
        "backCardOffset's dx for each card behind; null or empty: 0"),
    spec_prop!("backCardOffsetY", "Back Card Offset › Vertical", PropType::Number, SpecValue::Number, "offset_y", Some("offset_y"),
        "backCardOffset's dy for each card behind; null or empty: 40"),
    spec_prop!("cardPadding", "Card Padding", PropType::Object, SpecValue::Padding, "card_pad", None, "the padding around each card, [start, top, end, bottom]; null: none"),
    super::page_view::ACTIVE_PAGE,
];

pub(crate) fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let cards = g.block(ind + 1, |g, at| {
        if !g.dynamic_list(n, at, "", None) { g.list(&n.children, at); }
    });
    let (dx, dy) = (g.number(p, "offset_x", ws::opt(p, k, "offset_x").unwrap_or(0.0)), g.number(p, "offset_y", ws::opt(p, k, "offset_y").unwrap_or(40.0)));
    let constant = if p.bindings.contains_key("offset_x") || p.bindings.contains_key("offset_y") { "" } else { "const " };
    let count = crate::core::bindings::dart_value(g.project, p, "count").map_or_else(|| (ws::num(p, k, "count").round() as i64).max(1).to_string(), |v| format!("({v}).round()"));
    let pad = ws::pad(p, k, "card_pad");
    let mut c = Call::new(g.names.swipeable_stack)
        .inline(format!("height: {:.1}", g.number(p, "height", p.height)))
        .inline(format!("loop: {}", g.spec_on(p, k, "loop")))
        .inline(format!("direction: {}", g.spec_text(p, k, "direction")))
        .inline(format!("displayCount: {count}"))
        .inline(format!("nextCardScale: {:.2}", g.number(p, "scale", ws::num(p, k, "scale"))))
        .inline(format!("maxAngle: {:.1}", g.number(p, "max_angle", ws::opt(p, k, "max_angle").unwrap_or(30.0))))
        .inline(format!("threshold: {:.2}", g.number(p, "threshold", ws::opt(p, k, "threshold").unwrap_or(0.5))))
        .inline(format!("backCardOffset: {constant}Offset({dx:.1}, {dy:.1})"));
    if pad != [0.0; 4] {
        c = c.inline(format!("cardPadding: {}", crate::export::codegen::edge(&pad)));
    }
    c.inline(format!("controller: _swipeableStackControllers['{}'] ??= {swipeable_stack_controller}()", n.id, swipeable_stack_controller = g.names.swipeable_stack_controller))
        .inline("children:")
        .open()
        .children(cards)
}

pub const THRESHOLD: f32 = 0.5;

pub const PAD_X: f32 = 20.0;
