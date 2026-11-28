pub(crate) use crate::widget::wrap::*;
use crate::core::model::{Node, VarType};
use crate::editor::tone::ff;
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};
use super::strip::{HALF, Strip};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Wrap, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];
fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 7.0);
    let right = s.right();
    s.label(ui, s.x, &ff("Spacing"), Some(("spacing", VarType::Double)), "");
    s.label(ui, right, &ff("Run Spacing"), Some(("run_spacing", VarType::Double)), "");
    let mut spacing = p.spacing();
    if s.double(ui, s.x, HALF, Some("spacing"), "spacing", &mut spacing) { *p.spacing_mut() = spacing.max(0.0); }
    let f = p.form_mut();
    let mut run = f.run_spacing;
    if s.double(ui, right, HALF, Some("run_spacing"), "run-spacing", &mut run) { f.run_spacing = run.max(0.0); }
    let list = |ui: &mut Ui, s: &mut Strip, label: &str, options: &[&str], current: &str| -> Option<usize> {
        s.ink += 63.0;
        s.label(ui, s.x, &ff(label), None, "");
        let at = options.iter().position(|o| *o == current).unwrap_or(0);
        let shown: Vec<String> = options.iter().map(|o| ff(o)).collect();
        let shown: Vec<&str> = shown.iter().map(String::as_str).collect();
        s.select(ui, label, &shown, at)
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
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::geom::{Axis, VerticalDirection};
    use crate::render::layout::prim::{WrapAlignment, WrapCrossAlignment, WrapSpec};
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
    crate::render::layout::compose::wrap(&mut cx.tree, spec, &children)
}
