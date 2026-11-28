use crate::editor::property::column_props::PHYSICS;
use crate::editor::tone::ff;
use fullapp_i18n::t;
use crate::core::model::{CrossAxis, Kind, MainAxis, VarType};
use egui::{Id, Rect, Ui, pos2, vec2};
use super::panel::PanelCtx;
use super::strip::{HALF, Strip, icon_bar};

const MAIN_VALUES: [MainAxis; 6] = [MainAxis::Start, MainAxis::Center, MainAxis::End, MainAxis::SpaceEvenly, MainAxis::SpaceAround, MainAxis::SpaceBetween];
const CROSS_VALUES: [CrossAxis; 4] = [CrossAxis::Start, CrossAxis::Center, CrossAxis::End, CrossAxis::Stretch];
const MAIN_GLYPHS: [char; 6] = ['\u{e274}', '\u{e272}', '\u{e273}', '\u{e03c}', '\u{e275}', '\u{e276}'];
const CROSS_VERTICAL: [char; 4] = ['\u{e274}', '\u{e272}', '\u{e273}', '\u{e27d}'];
const CROSS_HORIZONTAL: [char; 4] = ['\u{e279}', '\u{e277}', '\u{e278}', '\u{e27c}'];
const SIZE_GLYPHS: [char; 2] = ['\u{e43b}', '\u{e1c6}'];
const SCROLL_VERTICAL: [char; 2] = ['\u{e175}', '\u{e1c7}'];
const SCROLL_HORIZONTAL: [char; 2] = ['\u{e175}', '\u{e1c6}'];
pub fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 13.0);
    let base = Id::new(("flex-props", s.node));
    let mut horizontal = ctx.props.flex_horizontal();
    if s.switch(ui, &ff("Is Horizontal"), Some(("flex_horizontal", VarType::Boolean)), &t!("build-panel-flex-panel-horizontal-tip"), &mut horizontal) {
        *ctx.props.flex_horizontal_mut() = horizontal;
    }
    let bar = |s: &Strip| Rect::from_min_size(pos2(s.x, s.ink + 19.0), vec2(s.w, 32.0));
    s.ink += 41.0;
    s.label(ui, s.x, &ff("Main Axis Size"), Some(("main_axis_size", VarType::String)), "");
    if !s.bound(ui, bar(&s), "main_axis_size") {
        let min = ctx.props.spec.get("mainAxisSize").is_some_and(|v| v == "min");
        let tips = [t!("build-panel-flex-panel-size-min-tip"), t!("build-panel-flex-panel-size-max-tip")];
        if let Some(i) = icon_bar(ui, base.with("size"), bar(&s), &SIZE_GLYPHS, &tips.each_ref().map(String::as_str), if min { 0 } else { 1 }, false) {
            ctx.props.spec.insert("mainAxisSize".into(), if i == 0 { "min" } else { "max" }.into());
        }
    }
    s.ink += 71.0;
    s.label(ui, s.x, &ff("Main Axis Alignment"), Some(("main_axis", VarType::String)), "");
    if !s.bound(ui, bar(&s), "main_axis") {
        let at = MAIN_VALUES.iter().position(|m| *m == ctx.props.main_axis()).unwrap_or(0);
        let tips = [t!("build-panel-flex-panel-main-start-tip"), t!("build-panel-flex-panel-main-center-tip"), t!("build-panel-flex-panel-main-end-tip"), t!("build-panel-flex-panel-main-evenly-tip"), t!("build-panel-flex-panel-main-around-tip"), t!("build-panel-flex-panel-main-between-tip")];
        if let Some(i) = icon_bar(ui, base.with("main"), bar(&s), &MAIN_GLYPHS, &tips.each_ref().map(String::as_str), at, !horizontal) { *ctx.props.main_axis_mut() = MAIN_VALUES[i]; }
    }
    s.ink += 71.0;
    s.label(ui, s.x, &ff("Cross Axis Alignment"), Some(("cross_axis", VarType::String)), "");
    if !s.bound(ui, bar(&s), "cross_axis") {
        let at = CROSS_VALUES.iter().position(|c| *c == ctx.props.cross_axis()).unwrap_or(0);
        let stretch = if horizontal { t!("build-panel-flex-panel-cross-stretch-vertical-tip") } else { t!("build-panel-flex-panel-cross-stretch-tip") };
        let tips = [t!("build-panel-flex-panel-cross-start-tip"), t!("build-panel-flex-panel-cross-center-tip"), t!("build-panel-flex-panel-cross-end-tip"), stretch];
        let tips = tips.each_ref().map(String::as_str);
        let glyphs = if horizontal { CROSS_HORIZONTAL } else { CROSS_VERTICAL };
        if let Some(i) = icon_bar(ui, base.with("cross"), bar(&s), &glyphs, &tips, at, false) { *ctx.props.cross_axis_mut() = CROSS_VALUES[i]; }
    }
    s.ink += 71.0;
    s.label(ui, s.x, &ff("Scrollable"), None, "");
    let scroll_bar = Rect::from_min_size(pos2(s.x, s.ink + 23.0), vec2(s.w, 32.0));
    let crashes_when_scrolled = ctx.children.iter().any(|c| c.props.flex > 0 || c.kind == Kind::Spacer);
    let scrollable = ctx.props.scroll().scrollable;
    let glyphs = if horizontal { SCROLL_HORIZONTAL } else { SCROLL_VERTICAL };
    let scroll_tips = [t!("build-panel-flex-panel-scroll-off-tip"), t!("build-panel-flex-panel-scroll-on-tip")];
    if let Some(i) = icon_bar(ui, base.with("scroll"), scroll_bar, &glyphs, &scroll_tips.each_ref().map(String::as_str), usize::from(scrollable), false) {
        if i == 1 && crashes_when_scrolled { ctx.undone = true; } else { ctx.props.scroll_mut().scrollable = i == 1; }
    }
    if ctx.props.scroll().scrollable {
        s.ink += 82.0;
        let tip = t!("build-panel-flex-panel-physics-tip");
        s.label(ui, s.x, &ff("Scroll Physics"), None, &tip);
        let names: Vec<String> = PHYSICS.iter().map(|(_, n)| ff(n)).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let at = PHYSICS.iter().position(|(p, _)| *p == ctx.props.scroll().physics).unwrap_or(0);
        if let Some(i) = s.select(ui, "physics", &names, at) { ctx.props.scroll_mut().physics = PHYSICS[i].0; }
        s.ink += 71.0;
    } else {
        s.ink += 75.0;
    }
    s.label(ui, s.x, &ff("Items Spacing"), Some(("spacing", VarType::Double)), &t!("build-panel-flex-panel-items-spacing-tip"));
    let mut spacing = (ctx.props.spacing() > 0.0).then_some(ctx.props.spacing());
    if s.optional(ui, s.x, HALF, Some("spacing"), "items-spacing", "", &mut spacing) { *ctx.props.spacing_mut() = spacing.unwrap_or(0.0); }
    s.ink += 70.0;
    let mut apply = ctx.props.list_view().apply_to_start_end;
    if s.switch(ui, &ff("Apply to Start & End"), None, &t!("build-panel-flex-panel-apply-tip"), &mut apply) { ctx.props.list_view_mut().apply_to_start_end = apply; }
    if apply { s.finish(ui, 30.0); return; }
    s.ink += 41.0;
    let right = s.right();
    s.label(ui, s.x, &ff("Start Spacing"), Some(("start_spacing", VarType::Double)), &t!("build-panel-flex-panel-start-tip"));
    s.label(ui, right, &ff("End Spacing"), Some(("end_spacing", VarType::Double)), &t!("build-panel-flex-panel-end-tip"));
    let lv = ctx.props.list_view_mut();
    s.optional(ui, s.x, HALF, Some("start_spacing"), "start-spacing", "", &mut lv.start_spacing);
    s.optional(ui, right, HALF, Some("end_spacing"), "end-spacing", "", &mut lv.end_spacing);
    s.finish(ui, 60.0);
}
