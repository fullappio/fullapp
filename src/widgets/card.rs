//! Card in the widget registry (PLAN_MIGRATION.md, phase 4, family 2): a Material card with its colour, elevation
//! and corners, one child inside the padding. It shares with Container the corner editor (`Editor::Radius`), the
//! "Border Radius" prop and `Gen::radius_code` / `Gen::bound_color`.

use super::panel::{Editor, Row};
use super::{color_from, color_value, from, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Card,
    label: "Card",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A Material card: its colour, elevation and corners (each one or all), one child inside the padding.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e964}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // round19/code/Card.dart: elevation 0.0, radius 8.0, no padding.
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.elevation_mut() = 0.0;
    *p.radius_mut() = 8.0;
    p.padding = [0.0; 4];
}

static PROPS: [PropSpec; 3] = [
    // Not Flutter's `color`: the stored `color` (a text's colour) is another field, as for Container.
    PropSpec { name: "fillColor", label: "Color", ty: PropType::Color, optional: true, help: "the Card's color (Flutter's `color`)", binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("fillColor", v)?; Ok(()) }, ff: Some("card.colorValue"), dart: Some("color|backgroundColor") },
    PropSpec { name: "elevation", label: "Elevation", ty: PropType::Number, optional: false, help: "the Card's Material elevation (its shadow)", binding: Some("elevation"), fields: &["elevation"],
        get: |p| json!(p.elevation()), set: |p, v| { *p.elevation_mut() = from("elevation", v)?; Ok(()) }, ff: Some("card.elevationValue"), dart: Some("elevation") },
    super::container::BORDER_RADIUS,
];

/// The Card Properties section (06-card): Color ⚙ | Elevation ⚙, then Border Radius (one radius and its slider, or
/// each corner with ⚙); drawn at the original's pixels by crate::layout_props::card.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::layout_props::card))];

/// `Card(…)` (round19/code/Card.dart: clipBehavior Clip.antiAliasWithSaveLayer) for a call written at `ind`, its
/// first child in a Padding when the Card has one (the padding is inside the Card, not around it).
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let c = Call::new("Card")
        .arg("clipBehavior", "Clip.antiAliasWithSaveLayer")
        .arg("color", g.bound_color(p, "fill", p.fill()))
        .arg("elevation", format!("{:.1}", g.number(p, "elevation", p.elevation())))
        .arg("shape", format!("RoundedRectangleBorder(borderRadius: {})", g.radius_code(p)));
    match g.padded_child_block(n, ind, &p.padding) {
        Some(child) => c.children(child),
        None => c,
    }
}

/// `Card(clipBehavior: antiAliasWithSaveLayer, color, elevation, shape: RoundedRectangleBorder(radius), child:
/// [Padding(padding) ›] child)` (material/card.dart `build`): `Padding(margin: EdgeInsets.all(4), the M3 default)` ›
/// `Material(card)` › `Semantics` › the child. Without a child the Material takes the smallest size; the builder
/// shows an empty Card as a blank 100 × 100 (WidgetsTest capture), an editor substitution (Builder mode only).
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, MaterialSpec};
    let p = &n.props;
    let child = match n.children.first() {
        Some(c) => {
            let b = cx.child(c);
            Some(if p.padding != [0.0; 4] { compose::padding(&mut cx.tree, crate::layout::wrap::edges(p.padding), Some(b)) } else { b })
        }
        None if cx.mode == crate::layout::Mode::Builder => Some(compose::leaf(&mut cx.tree, crate::layout::prim::LeafRule::Fixed(crate::layout::Size::new(100.0, 100.0)))),
        None => None,
    };
    let fill = cx.color(p.fill());
    let radius = Some(super::container::radii(p));
    let material = compose::material(&mut cx.tree, MaterialSpec { color: fill, elevation: p.elevation() as f64, radius, clip: true, ..MaterialSpec::default() }, child);
    let b = compose::padding(&mut cx.tree, crate::layout::Edges::all(4.0), Some(material));
    cx.tree.node_mut(b).origin.flutter = "Card";
    b
}

#[cfg(test)]
mod tests {
    use crate::model::{ColorRef, Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Card).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["fillColor"]["default"], json!("Secondary Background"));
        assert_eq!(props["fillColor"]["label"], json!("Color"));
        assert_eq!(props["fillColor"]["bindable"], json!("fill"));
        assert_eq!(props["elevation"]["default"], json!(0.0));
        assert_eq!(props["elevation"]["bindable"], json!("elevation"));
        assert_eq!(props["borderRadius"]["default"], json!(8.0));
        assert_eq!(props["borderRadius"]["bindable"], json!("radius"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Card");
        let mut card = Node::new(Kind::Card);
        card.props.padding = [8.0; 4];
        let mut text = Node::new(Kind::Text);
        *text.props.text_mut() = "Inside".into();
        card.children.push(text);
        let id = card.id;
        p.pages[0].root.children.push(card);
        let set = |p: &mut Project, props: serde_json::Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "fillColor": "#FF5722", "elevation": 4, "borderRadius": { "topLeft": 4, "topRight": 8, "bottomLeft": 12, "bottomRight": 16 } })).unwrap();
        let stored = p.pages[0].root.find(id).unwrap().props.clone();
        assert_eq!((stored.fill().clone(), stored.elevation()), (ColorRef::Custom([0xFF, 0x57, 0x22, 0xFF]), 4.0));
        assert_eq!((stored.radius(), stored.spec.get("radii").map(String::as_str)), (16.0, Some("4,8,12,16")));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "            Card(
              clipBehavior: Clip.antiAliasWithSaveLayer,
              color: Color(0xFFFF5722),
              elevation: 4.0,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(12.0), bottomRight: Radius.circular(16.0))),
              child:
                Padding(padding: EdgeInsets.all(8.0), child:
                  Text('Inside',
";
        assert!(code.contains(expected), "{code}");
        // The agent reads back what it wrote, and the stored fields the props hold aren't shown again.
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["fillColor"], json!("#FF5722"));
        assert_eq!(view["props"]["elevation"], json!(4.0));
        assert_eq!(view["props"]["borderRadius"], json!({ "topLeft": 4.0, "topRight": 8.0, "bottomLeft": 12.0, "bottomRight": 16.0 }));
        assert!(!view["props"].as_object().unwrap().contains_key("fill") && !view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        // One radius and a theme colour; no colour at all is transparent.
        set(&mut p, json!({ "fillColor": "Primary", "borderRadius": 12 })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("color: context.appColors.primary,\n              elevation: 4.0,\n              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),\n"), "{code}");
        set(&mut p, json!({ "fillColor": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("color: Colors.transparent,\n"));
        let e = set(&mut p, json!({ "elevation": "high" })).unwrap_err();
        assert!(e.contains("\"elevation\" can't be \"high\""), "{e}");
    }
}
