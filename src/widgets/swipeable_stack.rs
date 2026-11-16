//! SwipeableStack in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): FFSwipeableStack (a class of
//! flutter_flow_widgets.dart, codegen.rs) showing its children as a stack of cards swiped away one by one (three Cards
//! with a photo on a new one, extra::default_children), or cards generated from a list. Its rows are spec rows
//! (`ROWS`); the card the canvas shows is the "Active Page" selector above Visibility, shared with PageView
//! (`page_view::active_page`, spec "active_page"). The Swipeable Stack actions are in actions.rs.
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): Card Padding is shown and saved, never exported; the ⚙ of Card
//! Display Count, Swipe Threshold, Max Angle and the Back Card Offset are shown and saved, never exported.

use super::panel::{spec_rows, Editor, Row};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use crate::widget_specs::{h, r, F, R};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::SwipeableStack,
    description: "A stack of cards swiped away one by one (FFSwipeableStack): each child is a card (or cards generated from a list); its height is the stored height.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

/// Allowed Swipe Direction (label, the agent's name).
const DIRECTIONS: &[(&str, &str)] = &[("All", "all"), ("Horizontal", "horizontal"), ("Vertical", "vertical")];

/// Its rows (right/strips/swipeablestack), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("Loop", "loop", F::Switch(false)),
    r("Allowed Swipe Direction", "direction", F::Choice(&["All", "Horizontal", "Vertical"], "All")),
    // right/strips/swipeablestack: Swipe Threshold | Max Angle and the offsets are empty until set.
    h("Card Display Count", "count", F::Int(3)), h("Next Card Scale", "scale", F::Num(0.9)),
    h("Swipe Threshold", "threshold", F::Opt), h("Max Angle", "max_angle", F::Opt),
    r("Back Card Offset", "", F::Note),
    h("Horizontal", "offset_x", F::Opt), h("Vertical", "offset_y", F::Opt),
    r("Card Padding", "card_pad", F::Pad(0.0, 0.0, 0.0, 0.0)),
];

static PROPS: [PropSpec; 10] = [
    spec_prop!("loop", "Loop", PropType::Bool, SpecValue::Bool, "loop", Some("loop"), "the first card comes back after the last; null: false"),
    spec_prop!("direction", "Allowed Swipe Direction", PropType::Choice(&["all", "horizontal", "vertical"]), SpecValue::Choice(DIRECTIONS), "direction", Some("direction"),
        "the directions a card can be swiped in; null: all"),
    spec_prop!("displayCount", "Card Display Count", PropType::Number, SpecValue::Number, "count", Some("count"),
        "the cards shown at once (rounded, at least 1); null: 3; its ⚙ isn't exported"),
    spec_prop!("nextCardScale", "Next Card Scale", PropType::Number, SpecValue::Number, "scale", Some("scale"), "the scale of each card behind the top one; null: 0.9"),
    spec_prop!("threshold", "Swipe Threshold", PropType::Number, SpecValue::Number, "threshold", Some("threshold"),
        "the share of the width a card must be dragged to go; null or empty: 0.5; its ⚙ isn't exported"),
    spec_prop!("maxAngle", "Max Angle", PropType::Number, SpecValue::Number, "max_angle", Some("max_angle"),
        "the card's rotation (degrees) at a full width's drag; null or empty: 30; its ⚙ isn't exported"),
    spec_prop!("backCardOffsetX", "Back Card Offset › Horizontal", PropType::Number, SpecValue::Number, "offset_x", Some("offset_x"),
        "backCardOffset's dx for each card behind; null or empty: 0; its ⚙ isn't exported"),
    spec_prop!("backCardOffsetY", "Back Card Offset › Vertical", PropType::Number, SpecValue::Number, "offset_y", Some("offset_y"),
        "backCardOffset's dy for each card behind; null or empty: 40; its ⚙ isn't exported"),
    spec_prop!("cardPadding", "Card Padding", PropType::Object, SpecValue::Padding, "card_pad", None, "[start, top, end, bottom]; null: none; not exported"),
    // The card the canvas shows: the selector PageView and Carousel have.
    super::page_view::ACTIVE_PAGE,
];

/// The SwipeableStack Properties section: its rows.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(spec_rows))];

/// `FFSwipeableStack(height: …, loop: …, …, children:` on one line, then its cards (written out, or generated from a
/// list), for a call written at `ind`.
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let cards = g.block(ind + 1, |g, at| {
        if !g.dynamic_list(n, at, "", None) { g.list(&n.children, at); }
    });
    Call::new("FFSwipeableStack")
        .inline(format!("height: {:.1}", g.number(p, "height", p.height)))
        .inline(format!("loop: {}", g.spec_on(p, k, "loop")))
        .inline(format!("direction: {}", g.spec_text(p, k, "direction")))
        .inline(format!("displayCount: {}", (ws::num(p, k, "count").round() as i64).max(1)))
        .inline(format!("nextCardScale: {:.2}", g.number(p, "scale", ws::num(p, k, "scale"))))
        .inline(format!("maxAngle: {:.1}", ws::opt(p, k, "max_angle").unwrap_or(30.0)))
        .inline(format!("threshold: {:.2}", ws::opt(p, k, "threshold").unwrap_or(0.5)))
        .inline(format!("backCardOffset: const Offset({:.1}, {:.1})", ws::opt(p, k, "offset_x").unwrap_or(0.0), ws::opt(p, k, "offset_y").unwrap_or(40.0)))
        .inline("children:")
        .open()
        .children(cards)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::SwipeableStack).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["direction"]["choices"], json!(["all", "horizontal", "vertical"]));
        assert_eq!((&props["nextCardScale"]["default"], &props["nextCardScale"]["bindable"]), (&Value::Null, &json!("scale")));
        assert_eq!(props["cardPadding"]["type"], json!("object"));
    }

    /// The agent's settings reach FFSwipeableStack; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Swipe");
        let stack = Node::new(Kind::SwipeableStack);
        let id = stack.id;
        p.pages[0].root.children.push(stack);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "loop": true, "direction": "vertical", "displayCount": 4.6, "nextCardScale": 0.75, "threshold": 0.25, "maxAngle": 15, "backCardOffsetX": 2,
            "backCardOffsetY": -6, "cardPadding": [1, 2, 3, 4], "activePage": 2 })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FFSwipeableStack(height: 280.0, loop: true, direction: 'Vertical', displayCount: 5, nextCardScale: 0.75, maxAngle: 15.0, threshold: 0.25, backCardOffset: const Offset(2.0, -6.0), children:\n"), "{code}");
        let spec = &p.pages[0].root.find(id).unwrap().props.spec;
        assert_eq!((spec.get("direction").map(String::as_str), spec.get("card_pad").map(String::as_str), spec.get("active_page").map(String::as_str)), (Some("Vertical"), Some("1,2,3,4"), Some("2")));
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["direction"], &view["props"]["cardPadding"], &view["props"]["activePage"]), (&json!("vertical"), &json!([1, 2, 3, 4]), &json!(2)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "loop": null, "direction": null, "displayCount": null, "nextCardScale": null, "threshold": null, "maxAngle": null, "backCardOffsetX": null, "backCardOffsetY": null })).unwrap();
        assert!(crate::codegen::page_file(&p, &p.pages[0]).text.contains("FFSwipeableStack(height: 280.0, loop: false, direction: 'All', displayCount: 3, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, backCardOffset: const Offset(0.0, 40.0), children:\n"));
        let e = set(&mut p, json!({ "direction": "diagonal" })).unwrap_err();
        assert!(e.contains("\"direction\" is one of all, horizontal, vertical"), "{e}");
    }
}
