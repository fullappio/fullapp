//! Flex Properties as FlutterFlow Studio 7.2.44 draws them (widgets/flutterflow/22-flex): « Is Horizontal ⚙ …… switch »,
//! then Column Properties' rows at its pixels (crate::column_props) without Primary nor Use Intrinsic Width: Main Axis
//! Size ⚙, Main Axis Alignment ⚙ and Cross Axis Alignment ⚙ as bars of icons along the axis, Scrollable (Scroll
//! Physics while on), Items Spacing ⚙, Apply to Start & End, Start | End Spacing ⚙ while it is off.

use super::panel::PanelCtx;
use super::strip::{icon_bar, Strip, HALF};
use crate::column_props::{CROSS_AXIS_TIPS, MAIN_AXIS_SIZE_TIPS, MAIN_AXIS_TIPS, PHYSICS, PHYSICS_TIP, SCROLL_TIPS};
use crate::model::{CrossAxis, Kind, MainAxis, VarType};
use egui::{pos2, vec2, Id, Rect, Ui};

/// The bars' values in their order.
const MAIN_VALUES: [MainAxis; 6] = [MainAxis::Start, MainAxis::Center, MainAxis::End, MainAxis::SpaceEvenly, MainAxis::SpaceAround, MainAxis::SpaceBetween];
const CROSS_VALUES: [CrossAxis; 4] = [CrossAxis::Start, CrossAxis::Center, CrossAxis::End, CrossAxis::Stretch];
/// Lucide align-horizontal-justify-* (the main axis of a horizontal Flex; turned a quarter for a vertical one, as
/// Column's), the cross glyphs of a vertical one and of a horizontal one, Main Axis Size and Scrollable's.
const MAIN_GLYPHS: [char; 6] = ['\u{e274}', '\u{e272}', '\u{e273}', '\u{e03c}', '\u{e275}', '\u{e276}'];
const CROSS_VERTICAL: [char; 4] = ['\u{e274}', '\u{e272}', '\u{e273}', '\u{e27d}'];
const CROSS_HORIZONTAL: [char; 4] = ['\u{e279}', '\u{e277}', '\u{e278}', '\u{e27c}'];
const SIZE_GLYPHS: [char; 2] = ['\u{e43b}', '\u{e1c6}'];
const SCROLL_VERTICAL: [char; 2] = ['\u{e175}', '\u{e1c7}'];
const SCROLL_HORIZONTAL: [char; 2] = ['\u{e175}', '\u{e1c6}'];

/// The rows, their labels' inks 37 (Is Horizontal under the head), 41, 71, 71, 71, 75, 70 and 41 apart.
pub fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 13.0);
    let base = Id::new(("flex-props", s.node));
    let mut horizontal = ctx.props.flex_horizontal();
    if s.switch(ui, "Is Horizontal", Some(("flex_horizontal", VarType::Boolean)), "Indicates whether the flex widget is horizontal (true) or vertical (false).", &mut horizontal) {
        *ctx.props.flex_horizontal_mut() = horizontal;
    }
    // A bar under its label, or its variable's chip.
    let bar = |s: &Strip| Rect::from_min_size(pos2(s.x, s.ink + 19.0), vec2(s.w, 32.0));
    s.ink += 41.0;
    s.label(ui, s.x, "Main Axis Size", Some(("main_axis_size", VarType::String)), "");
    if !s.bound(ui, bar(&s), "main_axis_size") {
        let min = ctx.fields.get("mainAxisSize").is_some_and(|i| i.value == "min");
        if let Some(i) = icon_bar(ui, base.with("size"), bar(&s), &SIZE_GLYPHS, &MAIN_AXIS_SIZE_TIPS, if min { 0 } else { 1 }, false) {
            ctx.fields.insert("mainAxisSize".into(), crate::bindings::Input::literal(VarType::String, if i == 0 { "min" } else { "max" }));
        }
    }
    s.ink += 71.0;
    s.label(ui, s.x, "Main Axis Alignment", Some(("main_axis", VarType::String)), "");
    if !s.bound(ui, bar(&s), "main_axis") {
        let at = MAIN_VALUES.iter().position(|m| *m == ctx.props.main_axis()).unwrap_or(0);
        if let Some(i) = icon_bar(ui, base.with("main"), bar(&s), &MAIN_GLYPHS, &MAIN_AXIS_TIPS, at, !horizontal) { *ctx.props.main_axis_mut() = MAIN_VALUES[i]; }
    }
    s.ink += 71.0;
    s.label(ui, s.x, "Cross Axis Alignment", Some(("cross_axis", VarType::String)), "");
    if !s.bound(ui, bar(&s), "cross_axis") {
        let at = CROSS_VALUES.iter().position(|c| *c == ctx.props.cross_axis()).unwrap_or(0);
        let mut tips = CROSS_AXIS_TIPS;
        if horizontal { tips[3] = "Stretch. Makes children fill the cross axis (vertically)."; }
        let glyphs = if horizontal { CROSS_HORIZONTAL } else { CROSS_VERTICAL };
        if let Some(i) = icon_bar(ui, base.with("cross"), bar(&s), &glyphs, &tips, at, false) { *ctx.props.cross_axis_mut() = CROSS_VALUES[i]; }
    }
    s.ink += 71.0;
    // Scrollable: refused over an Expanded / Flexible child or a Spacer (the layout would crash).
    s.label(ui, s.x, "Scrollable", None, "");
    let scroll_bar = Rect::from_min_size(pos2(s.x, s.ink + 23.0), vec2(s.w, 32.0));
    let crashes_when_scrolled = ctx.children.iter().any(|c| c.props.flex > 0 || c.kind == Kind::Spacer);
    let scrollable = ctx.props.scroll().scrollable;
    let glyphs = if horizontal { SCROLL_HORIZONTAL } else { SCROLL_VERTICAL };
    if let Some(i) = icon_bar(ui, base.with("scroll"), scroll_bar, &glyphs, &SCROLL_TIPS, usize::from(scrollable), false) {
        if i == 1 && crashes_when_scrolled { ctx.undone = true; } else { ctx.props.scroll_mut().scrollable = i == 1; }
    }
    if ctx.props.scroll().scrollable {
        s.ink += 82.0;
        let tip = PHYSICS_TIP.replace("column", "flex widget");
        s.label(ui, s.x, "Scroll Physics", None, &tip);
        let names: Vec<&str> = PHYSICS.iter().map(|(_, n)| *n).collect();
        let at = PHYSICS.iter().position(|(p, _)| *p == ctx.props.scroll().physics).unwrap_or(0);
        if let Some(i) = s.select(ui, "physics", &names, at) { ctx.props.scroll_mut().physics = PHYSICS[i].0; }
        s.ink += 71.0;
    } else {
        s.ink += 75.0;
    }
    s.label(ui, s.x, "Items Spacing", Some(("spacing", VarType::Double)), crate::column_props::ITEMS_SPACING_TIP);
    let mut spacing = (ctx.props.spacing() > 0.0).then_some(ctx.props.spacing());
    if s.optional(ui, s.x, HALF, Some("spacing"), "items-spacing", "", &mut spacing) { *ctx.props.spacing_mut() = spacing.unwrap_or(0.0); }
    s.ink += 70.0;
    let mut apply = ctx.props.list_view().apply_to_start_end;
    if s.switch(ui, "Apply to Start & End", None, crate::column_props::APPLY_TIP, &mut apply) { ctx.props.list_view_mut().apply_to_start_end = apply; }
    if apply { s.finish(ui, 30.0); return; }
    s.ink += 41.0;
    let right = s.right();
    s.label(ui, s.x, "Start Spacing", Some(("start_spacing", VarType::Double)), crate::column_props::START_TIP);
    s.label(ui, right, "End Spacing", Some(("end_spacing", VarType::Double)), crate::column_props::END_TIP);
    let lv = ctx.props.list_view_mut();
    s.optional(ui, s.x, HALF, Some("start_spacing"), "start-spacing", "", &mut lv.start_spacing);
    s.optional(ui, right, HALF, Some("end_spacing"), "end-spacing", "", &mut lv.end_spacing);
    s.finish(ui, 60.0);
}
