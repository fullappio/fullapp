//! Wrap in the widget registry (PLAN_MIGRATION.md, phase 4, family 1): children in runs, its code holding theirs
//! (crate::dart::Child::Lines).

use super::panel::{Editor, PanelCtx, Row};
use super::strip::{Strip, HALF};
use super::{choice_from, choice_value, from, PropSpec, PropType, WidgetSpec};
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node, VarType};
use egui::Ui;
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Wrap,
    label: "Wrap",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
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
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e939}'),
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
    // 16-wrap/03: Spacing 0.0.
    *p.spacing_mut() = 0.0;
}

/// The panel's choices (label, Flutter name); the first is what the code writes for a value not listed.
const DIRECTIONS: &[(&str, &str)] = &[("Horizontal", "horizontal"), ("Vertical", "vertical")];
const ALIGNMENTS: &[(&str, &str)] = &[("Start", "start"), ("End", "end"), ("Center", "center"), ("Space Between", "spaceBetween"), ("Space Around", "spaceAround"), ("Space Evenly", "spaceEvenly")];
const CROSS: &[(&str, &str)] = &[("Start", "start"), ("End", "end"), ("Center", "center")];
const VERTICAL_DIRECTIONS: &[(&str, &str)] = &[("Down", "down"), ("Up", "up")];
/// The panel offers « Clip content » and « No clip » (16-wrap/10); the other clips are an agent's or an older project's.
const CLIPS: &[(&str, &str)] = &[("No clip", "none"), ("Clip content", "hardEdge"), ("Hard Edge", "hardEdge"), ("Anti Alias", "antiAlias"), ("Anti Alias With Save Layer", "antiAliasWithSaveLayer")];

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
        get: |p| json!(p.spacing()), set: |p, v| { *p.spacing_mut() = from("spacing", v)?; Ok(()) }, ff: Some("wrap.spacingValue"), dart: Some("spacing") },
    PropSpec { name: "runSpacing", label: "Run Spacing", ty: PropType::Number, optional: false, help: "the space between runs", binding: Some("run_spacing"), fields: &["form.run_spacing"],
        get: |p| json!(p.form().run_spacing), set: |p, v| { p.form_mut().run_spacing = from("runSpacing", v)?; Ok(()) }, ff: Some("wrap.runSpacingValue"), dart: Some("runSpacing") },
    PropSpec { name: "direction", label: "Direction", ty: PropType::Choice(DIRECTION_NAMES), optional: false, help: "the axis of the runs", binding: None, fields: &["form.wrap_vertical"],
        get: |p| two(DIRECTIONS, p.form().wrap_vertical), set: |p, v| { p.form_mut().wrap_vertical = two_from("direction", DIRECTIONS, v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "alignment", label: "Alignment", ty: PropType::Choice(ALIGNMENT_NAMES), optional: false, help: "the children in a run, along it", binding: None, fields: &["form.wrap_alignment"],
        get: |p| choice_value(ALIGNMENTS, &p.form().wrap_alignment), set: |p, v| { p.form_mut().wrap_alignment = choice_from("alignment", ALIGNMENTS, v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "runAlignment", label: "Run Alignment", ty: PropType::Choice(ALIGNMENT_NAMES), optional: false, help: "the runs, across them", binding: None, fields: &["form.run_alignment"],
        get: |p| choice_value(ALIGNMENTS, &p.form().run_alignment), set: |p, v| { p.form_mut().run_alignment = choice_from("runAlignment", ALIGNMENTS, v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "crossAxisAlignment", label: "Cross Axis Alignment", ty: PropType::Choice(CROSS_NAMES), optional: false, help: "the children in a run, across it", binding: None, fields: &["form.wrap_cross"],
        get: |p| choice_value(CROSS, &p.form().wrap_cross), set: |p, v| { p.form_mut().wrap_cross = choice_from("crossAxisAlignment", CROSS, v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "verticalDirection", label: "Vertical Direction", ty: PropType::Choice(VERTICAL_DIRECTION_NAMES), optional: false, help: "", binding: None, fields: &["form.vertical_up"],
        get: |p| two(VERTICAL_DIRECTIONS, p.form().vertical_up), set: |p, v| { p.form_mut().vertical_up = two_from("verticalDirection", VERTICAL_DIRECTIONS, v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "clipBehavior", label: "Clip Behavior", ty: PropType::Choice(CLIP_NAMES), optional: false, help: "", binding: None, fields: &["form.clip"],
        get: |p| choice_value(CLIPS, &p.form().clip), set: |p, v| { p.form_mut().clip = choice_from("clipBehavior", CLIPS, v)?; Ok(()) }, ff: None, dart: None },
];

/// The Wrap Properties section (16-wrap/02…10): Spacing ⚙ | Run Spacing ⚙, then Direction, Alignment, Run Alignment,
/// Cross Axis Alignment, Vertical Direction and Clip Behavior, each a searchable list in the original's order, their
/// labels' inks 63 apart.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];

/// The lists' options as the original orders them.
const DIRECTION_LIST: [&str; 2] = ["Vertical", "Horizontal"];
const ALIGNMENT_LIST: [&str; 6] = ["Start", "Center", "End", "Space Evenly", "Space Around", "Space Between"];
const CROSS_LIST: [&str; 3] = ["Start", "Center", "End"];
const VERTICAL_LIST: [&str; 2] = ["Down", "Up"];
const CLIP_LIST: [&str; 2] = ["Clip content", "No clip"];

fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 7.0);
    let right = s.right();
    s.label(ui, s.x, "Spacing", Some(("spacing", VarType::Double)), "");
    s.label(ui, right, "Run Spacing", Some(("run_spacing", VarType::Double)), "");
    let mut spacing = p.spacing();
    if s.double(ui, s.x, HALF, Some("spacing"), "spacing", &mut spacing) { *p.spacing_mut() = spacing.max(0.0); }
    let f = p.form_mut();
    let mut run = f.run_spacing;
    if s.double(ui, right, HALF, Some("run_spacing"), "run-spacing", &mut run) { f.run_spacing = run.max(0.0); }
    // Each list: its label, its options, the option shown (a value not listed shows the first).
    let mut list = |ui: &mut Ui, s: &mut Strip, label: &str, options: &[&str], current: &str| -> Option<usize> {
        s.ink += 63.0;
        s.label(ui, s.x, label, None, "");
        let at = options.iter().position(|o| *o == current).unwrap_or(0);
        s.select(ui, label, options, at)
    };
    if let Some(i) = list(ui, &mut s, "Direction", &DIRECTION_LIST, if f.wrap_vertical { "Vertical" } else { "Horizontal" }) { f.wrap_vertical = i == 0; }
    let alignment = f.wrap_alignment.clone();
    if let Some(i) = list(ui, &mut s, "Alignment", &ALIGNMENT_LIST, &alignment) { f.wrap_alignment = ALIGNMENT_LIST[i].into(); }
    let run_alignment = f.run_alignment.clone();
    if let Some(i) = list(ui, &mut s, "Run Alignment", &ALIGNMENT_LIST, &run_alignment) { f.run_alignment = ALIGNMENT_LIST[i].into(); }
    let cross = f.wrap_cross.clone();
    if let Some(i) = list(ui, &mut s, "Cross Axis Alignment", &CROSS_LIST, &cross) { f.wrap_cross = CROSS_LIST[i].into(); }
    if let Some(i) = list(ui, &mut s, "Vertical Direction", &VERTICAL_LIST, if f.vertical_up { "Up" } else { "Down" }) { f.vertical_up = i == 1; }
    let clip = if dart(CLIPS, &f.clip) == "none" { "No clip" } else { "Clip content" };
    if let Some(i) = list(ui, &mut s, "Clip Behavior", &CLIP_LIST, clip) { f.clip = CLIP_LIST[i].into(); }
    s.finish(ui, 60.0);
}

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
        .inline(format!("runSpacing: {:.1}", g.number(p, "run_spacing", f.run_spacing)))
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
        assert_eq!(props["spacing"]["default"], serde_json::json!(0.0));
        assert_eq!(props["spacing"]["bindable"], serde_json::json!("spacing"));
        assert_eq!(props["alignment"]["default"], serde_json::json!("start"));
        assert_eq!(props["clipBehavior"]["default"], serde_json::json!("none"));
        assert_eq!(props["runSpacing"]["bindable"], serde_json::json!("run_spacing"));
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
