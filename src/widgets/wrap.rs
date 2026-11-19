//! Wrap in the widget registry (PLAN_MIGRATION.md, phase 4, family 1): children in runs, its code holding theirs
//! (crate::dart::Child::Lines).

use super::panel::{Cell, Editor, Row};
use super::{choice_from, choice_value, from, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, VarType};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Wrap,
    code: |g, n, ind| super::Code::Call(code(g, n, ind)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Children side by side (direction), starting a new run when the line is full.",
    props: &PROPS,
    rules: super::rules::multi_child,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

/// The panel's choices (label, Flutter name); the first is what the code writes for a value not listed.
const DIRECTIONS: &[(&str, &str)] = &[("Horizontal", "horizontal"), ("Vertical", "vertical")];
const ALIGNMENTS: &[(&str, &str)] = &[("Start", "start"), ("End", "end"), ("Center", "center"), ("Space Between", "spaceBetween"), ("Space Around", "spaceAround"), ("Space Evenly", "spaceEvenly")];
const CROSS: &[(&str, &str)] = &[("Start", "start"), ("End", "end"), ("Center", "center")];
const VERTICAL_DIRECTIONS: &[(&str, &str)] = &[("Down", "down"), ("Up", "up")];
const CLIPS: &[(&str, &str)] = &[("No clip", "none"), ("Hard Edge", "hardEdge"), ("Anti Alias", "antiAlias"), ("Anti Alias With Save Layer", "antiAliasWithSaveLayer")];

const DIRECTION_NAMES: &[&str] = &["horizontal", "vertical"];
const ALIGNMENT_NAMES: &[&str] = &["start", "end", "center", "spaceBetween", "spaceAround", "spaceEvenly"];
const CROSS_NAMES: &[&str] = &["start", "end", "center"];
const VERTICAL_DIRECTION_NAMES: &[&str] = &["down", "up"];
const CLIP_NAMES: &[&str] = &["none", "hardEdge", "antiAlias", "antiAliasWithSaveLayer"];

/// A bool kept for a choice of two (false, true), as the agent reads and writes it.
fn two(choices: &[(&str, &str)], on: bool) -> serde_json::Value {
    json!(choices[usize::from(on)].1)
}

fn two_from(name: &str, choices: &[(&str, &'static str)], v: serde_json::Value) -> Result<bool, String> {
    Ok(choice_from(name, choices, v)? == choices[1].0)
}

static PROPS: [PropSpec; 8] = [
    PropSpec { name: "spacing", label: "Spacing", ty: PropType::Number, optional: false, help: "the space between children in a run", binding: Some("spacing"), fields: &["spacing"],
        get: |p| json!(p.spacing()), set: |p, v| { *p.spacing_mut() = from("spacing", v)?; Ok(()) } },
    PropSpec { name: "runSpacing", label: "Run Spacing", ty: PropType::Number, optional: false, help: "the space between runs", binding: None, fields: &["form.run_spacing"],
        get: |p| json!(p.form().run_spacing), set: |p, v| { p.form_mut().run_spacing = from("runSpacing", v)?; Ok(()) } },
    PropSpec { name: "direction", label: "Direction", ty: PropType::Choice(DIRECTION_NAMES), optional: false, help: "the axis of the runs", binding: None, fields: &["form.wrap_vertical"],
        get: |p| two(DIRECTIONS, p.form().wrap_vertical), set: |p, v| { p.form_mut().wrap_vertical = two_from("direction", DIRECTIONS, v)?; Ok(()) } },
    PropSpec { name: "alignment", label: "Alignment", ty: PropType::Choice(ALIGNMENT_NAMES), optional: false, help: "the children in a run, along it", binding: None, fields: &["form.wrap_alignment"],
        get: |p| choice_value(ALIGNMENTS, &p.form().wrap_alignment), set: |p, v| { p.form_mut().wrap_alignment = choice_from("alignment", ALIGNMENTS, v)?; Ok(()) } },
    PropSpec { name: "runAlignment", label: "Run Alignment", ty: PropType::Choice(ALIGNMENT_NAMES), optional: false, help: "the runs, across them", binding: None, fields: &["form.run_alignment"],
        get: |p| choice_value(ALIGNMENTS, &p.form().run_alignment), set: |p, v| { p.form_mut().run_alignment = choice_from("runAlignment", ALIGNMENTS, v)?; Ok(()) } },
    PropSpec { name: "crossAxisAlignment", label: "Cross Axis Alignment", ty: PropType::Choice(CROSS_NAMES), optional: false, help: "the children in a run, across it", binding: None, fields: &["form.wrap_cross"],
        get: |p| choice_value(CROSS, &p.form().wrap_cross), set: |p, v| { p.form_mut().wrap_cross = choice_from("crossAxisAlignment", CROSS, v)?; Ok(()) } },
    PropSpec { name: "verticalDirection", label: "Vertical Direction", ty: PropType::Choice(VERTICAL_DIRECTION_NAMES), optional: false, help: "", binding: None, fields: &["form.vertical_up"],
        get: |p| two(VERTICAL_DIRECTIONS, p.form().vertical_up), set: |p, v| { p.form_mut().vertical_up = two_from("verticalDirection", VERTICAL_DIRECTIONS, v)?; Ok(()) } },
    PropSpec { name: "clipBehavior", label: "Clip Behavior", ty: PropType::Choice(CLIP_NAMES), optional: false, help: "", binding: None, fields: &["form.clip"],
        get: |p| choice_value(CLIPS, &p.form().clip), set: |p, v| { p.form_mut().clip = choice_from("clipBehavior", CLIPS, v)?; Ok(()) } },
];

/// The Wrap Properties section (right/wrap): Spacing ⚙ | Run Spacing, Direction, Alignment, Run Alignment, Cross
/// Axis Alignment, Vertical Direction, Clip Behavior.
static PANEL: [Row; 7] = [
    Row::Columns([Cell::bound("Spacing", "spacing", VarType::Double, Editor::Value("spacing", "wrap-spacing")), Cell::new("Run Spacing", Editor::Value("runSpacing", "wrap-run"))]),
    Row::Labeled("Direction", "", Editor::Choice("direction", DIRECTIONS)),
    Row::Labeled("Alignment", "", Editor::Choice("alignment", ALIGNMENTS)),
    Row::Labeled("Run Alignment", "", Editor::Choice("runAlignment", ALIGNMENTS)),
    Row::Labeled("Cross Axis Alignment", "", Editor::Choice("crossAxisAlignment", CROSS)),
    Row::Labeled("Vertical Direction", "", Editor::Choice("verticalDirection", VERTICAL_DIRECTIONS)),
    Row::Labeled("Clip Behavior", "", Editor::Choice("clipBehavior", CLIPS)),
];

/// The Flutter name the code writes for a stored label: the first choice's when it isn't listed.
fn dart(choices: &[(&str, &'static str)], label: &str) -> &'static str {
    choices.iter().find(|(l, _)| *l == label).map_or(choices[0].1, |(_, name)| *name)
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5): `Wrap` with the arguments `code()` writes.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::geom::{Axis, VerticalDirection};
    use crate::layout::prim::{WrapAlignment, WrapCrossAlignment, WrapSpec};
    let p = &n.props;
    let f = p.form();
    let alignment = |label: &str| match dart(ALIGNMENTS, label) {
        "end" => WrapAlignment::End,
        "center" => WrapAlignment::Center,
        "spaceBetween" => WrapAlignment::SpaceBetween,
        "spaceAround" => WrapAlignment::SpaceAround,
        "spaceEvenly" => WrapAlignment::SpaceEvenly,
        _ => WrapAlignment::Start,
    };
    let spec = WrapSpec {
        direction: if f.wrap_vertical { Axis::Vertical } else { Axis::Horizontal },
        alignment: alignment(&f.wrap_alignment),
        spacing: p.spacing() as f64,
        run_alignment: alignment(&f.run_alignment),
        run_spacing: f.run_spacing as f64,
        cross_axis_alignment: match dart(CROSS, &f.wrap_cross) {
            "end" => WrapCrossAlignment::End,
            "center" => WrapCrossAlignment::Center,
            _ => WrapCrossAlignment::Start,
        },
        vertical_direction: if f.vertical_up { VerticalDirection::Up } else { VerticalDirection::Down },
        clip: dart(CLIPS, &f.clip) != "none",
        ..WrapSpec::default()
    };
    let children = cx.children(n);
    crate::layout::compose::wrap(&mut cx.tree, spec, &children)
}

/// `Wrap(spacing: …, …, clipBehavior: Clip.…,` with every argument on the first line, then the children. `ind` is
/// where the call is written (crate::codegen::Gen::children_block).
pub fn code(g: &mut Gen, n: &Node, ind: usize) -> Call {
    let p = &n.props;
    let f = p.form();
    Call::new("Wrap")
        .inline(format!("spacing: {:.1}", g.number(p, "spacing", p.spacing())))
        .inline(format!("runSpacing: {:.1}", f.run_spacing))
        .inline(format!("direction: Axis.{}", DIRECTIONS[usize::from(f.wrap_vertical)].1))
        .inline(format!("alignment: WrapAlignment.{}", dart(ALIGNMENTS, &f.wrap_alignment)))
        .inline(format!("runAlignment: WrapAlignment.{}", dart(ALIGNMENTS, &f.run_alignment)))
        .inline(format!("crossAxisAlignment: WrapCrossAlignment.{}", dart(CROSS, &f.wrap_cross)))
        .inline(format!("verticalDirection: VerticalDirection.{}", VERTICAL_DIRECTIONS[usize::from(f.vertical_up)].1))
        .inline(format!("clipBehavior: Clip.{}", dart(CLIPS, &f.clip)))
        .children(g.children_block(n, ind, None))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Wrap).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["spacing"]["default"], serde_json::json!(8.0));
        assert_eq!(props["spacing"]["bindable"], serde_json::json!("spacing"));
        assert_eq!(props["alignment"]["default"], serde_json::json!("start"));
        assert_eq!(props["clipBehavior"]["default"], serde_json::json!("none"));
        assert_eq!(props["clipBehavior"]["choices"], serde_json::json!(["none", "hardEdge", "antiAlias", "antiAliasWithSaveLayer"]));
        assert_eq!(props["direction"]["default"], serde_json::json!("horizontal"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Wrap");
        let mut wrap = Node::new(Kind::Wrap);
        wrap.children.push(Node::new(Kind::Text));
        let id = wrap.id;
        p.pages[0].root.children.push(wrap);
        let set = serde_json::json!({ "spacing": 6, "runSpacing": 2.5, "direction": "vertical", "alignment": "spaceEvenly", "crossAxisAlignment": "center", "verticalDirection": "up", "clipBehavior": "antiAlias" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let f = p.pages[0].root.find(id).unwrap().props.form();
        assert_eq!((f.wrap_vertical, f.wrap_alignment.as_str(), f.run_alignment.as_str(), f.wrap_cross.as_str(), f.vertical_up, f.clip.as_str()), (true, "Space Evenly", "Start", "Center", true, "Anti Alias"));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Wrap(spacing: 6.0, runSpacing: 2.5, direction: Axis.vertical, alignment: WrapAlignment.spaceEvenly, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.center, verticalDirection: VerticalDirection.up, clipBehavior: Clip.antiAlias,\n"), "{code}");
        let e = crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: serde_json::json!({ "alignment": "middle" }) }).unwrap_err();
        assert!(e.contains("\"alignment\" is one of start, end, center, spaceBetween, spaceAround, spaceEvenly"), "{e}");
    }
}
