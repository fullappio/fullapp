//! Column Properties as FlutterFlow Studio 7.2.44 draws them (evidence/parite/proprietes, captures 03-column): Main
//! Axis Size, Main Axis Alignment and Cross Axis Alignment ⚙ as bars of icons, Scrollable (Primary and Scroll Physics
//! while on), Items Spacing ⚙, Apply to Start & End, Start | End Spacing ⚙ while it is off, Use Intrinsic Width; the
//! tooltips of the bars under them and those of the labels above them. Measured at the pixel on the captures; each
//! row places its label's ink at the original's height (`INK`).
//!
//! The searchable list of Scroll Physics (`search_dropdown`) is the one Documentation & Accessibility's Role opens.

use crate::bindings::{Bindings, Choice};
use crate::model::{CrossAxis, Kind, MainAxis, ScrollPhysics, VarType};
use crate::widgets::ui::panel::PanelCtx;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Id, Rect, Sense, Stroke, StrokeKind, Ui};

pub const TEXT: Color32 = crate::app_details::TEXT;
pub const MUTED: Color32 = crate::app_details::MUTED;
/// The bars' well (#23272E) and the chosen segment (the panel's own #16181B), 2 inside it.
const WELL: Color32 = Color32::from_rgb(0x23, 0x27, 0x2E);
const CHOSEN: Color32 = crate::app_details::PANEL;
/// The tooltips' edge (#2E333A on the captures).
const TIP_EDGE: Color32 = Color32::from_rgb(0x2E, 0x33, 0x3A);
/// A field's edge and a closed dropdown's fill.
const FIELD_EDGE: Color32 = Color32::from_rgb(0x2E, 0x33, 0x3A);
const BOX_FILL: Color32 = Color32::from_rgb(0x12, 0x13, 0x15);
const OPEN_FILL: Color32 = Color32::from_rgb(0x19, 0x1A, 0x1C);
const FOCUS: Color32 = Color32::from_rgb(0x60, 0x54, 0xEF);
const SWITCH_ON: Color32 = Color32::from_rgb(0x41, 0x36, 0xE6);
const SWITCH_OFF: Color32 = Color32::from_rgb(0x2E, 0x33, 0x3A);
const LABEL: f32 = 13.0;
const BAR: f32 = 32.0;
/// The two halves of Start | End Spacing and Items Spacing: 132 wide, 12 apart.
const HALF: f32 = 132.0;
/// Where a 13-point label's galley starts above the top of its capitals' ink.
const INK: f32 = 3.0;
/// From the section's head to the first label's ink (the original: 30 under the title's ink).
const FIRST: f32 = 7.0;
/// From Use Intrinsic Width's ink to the end of the section (the separator 31 under it on the original).
const LAST: f32 = 30.0;

/// The tooltips of the bars: one per segment, in the bars' order.
pub const MAIN_AXIS_SIZE_TIPS: [&str; 2] = ["Use minimum amount of size on the main axis.", "Use maximum amount of size on the main axis. Expands to fill available space."];
pub const MAIN_AXIS_TIPS: [&str; 6] = [
    "Start. Place child elements as close to the beginning as possible.",
    "Center. Place child elements as close to the middle as possible.",
    "End. Place child elements as close to the end as possible.",
    "Space Evenly. Evenly space child elements.",
    "Space Around. Place the free space evenly between the child elements with some extra space at the beginning and end.",
    "Space Between. Place the free space evenly between the child elements.",
];
pub const CROSS_AXIS_TIPS: [&str; 4] = [
    "Start. Place children elements as close to the beginning as possible.",
    "Center. Place children elements as close to the middle as possible.",
    "End. Place children elements as close to the end as possible.",
    "Stretch. Makes children fill the cross axis (horizontally).",
];
pub const SCROLL_TIPS: [&str; 2] = ["Do not allow scrolling.", "Allow scrolling."];
pub const ITEMS_SPACING_TIP: &str = "Applies equal spacing between items in the row/column.";
pub const APPLY_TIP: &str = "Applies the same spacing to the start and end of the row/column.";
pub const START_TIP: &str = "Applies spacing at the start.";
pub const END_TIP: &str = "Applies spacing at the end.";
pub const INTRINSIC_TIP: &str = "Wraps the column in an IntrinsicWidth widget, making all children match the width of the widest child. This can be expensive performance-wise.";
pub const PRIMARY_TIP: &str = "When this is true, the scroll view remains scrollable regardless of its content size and is used for default scroll actions, such as responding to key events or scrolling to the top on iOS. Otherwise, it only scrolls if there is sufficient content.";
pub const PHYSICS_TIP: &str = "Controls how the column responds to user drag input.";
/// Scroll Physics as the list names them, in its order (Default: Flutter's, nothing written).
pub const PHYSICS: [(ScrollPhysics, &str); 5] = [(ScrollPhysics::Unset, "Default"), (ScrollPhysics::Bouncing, "Bouncing"), (ScrollPhysics::Clamping, "Clamping"), (ScrollPhysics::Never, "Never scrollable"), (ScrollPhysics::Always, "Always scrollable")];
/// Main Axis Alignment in the bar's order.
const MAIN_VALUES: [MainAxis; 6] = [MainAxis::Start, MainAxis::Center, MainAxis::End, MainAxis::SpaceEvenly, MainAxis::SpaceAround, MainAxis::SpaceBetween];
const CROSS_VALUES: [CrossAxis; 4] = [CrossAxis::Start, CrossAxis::Center, CrossAxis::End, CrossAxis::Stretch];
/// The Row's Lucide glyphs (align-horizontal-justify-start, -center, -end, space-evenly, space-around,
/// space-between); the Column's main axis shows them turned a quarter clockwise, as the original does.
const ROW_MAIN_GLYPHS: [char; 6] = ['\u{e274}', '\u{e272}', '\u{e273}', '\u{e03c}', '\u{e275}', '\u{e276}'];
const CROSS_GLYPHS: [char; 4] = ['\u{e274}', '\u{e272}', '\u{e273}', '\u{e27d}'];
const SIZE_GLYPHS: [char; 2] = ['\u{e43b}', '\u{e1c6}'];
const SCROLL_GLYPHS: [char; 2] = ['\u{e175}', '\u{e1c7}'];
/// A Row's (widgets/flutterflow/03-row): the cross axis's glyphs are the Column's main axis ones (align-vertical-…),
/// the scroll's ↔.
const ROW_CROSS_GLYPHS: [char; 4] = ['\u{e279}', '\u{e277}', '\u{e278}', '\u{e27c}'];
const ROW_SCROLL_GLYPHS: [char; 2] = ['\u{e175}', '\u{e1c6}'];
pub const ROW_CROSS_AXIS_TIPS: [&str; 4] = [
    "Start. Place children elements as close to the beginning as possible.",
    "Center. Place children elements as close to the middle as possible.",
    "End. Place children elements as close to the end as possible.",
    "Stretch. Makes children fill the cross axis (vertically).",
];
pub const ROW_INTRINSIC_TIP: &str = "Wraps the row in an IntrinsicHeight widget, making all children match the height of the tallest child. This can be expensive performance-wise.";
pub const ROW_PHYSICS_TIP: &str = "Controls how the row responds to user drag input.";

fn font(size: f32) -> FontId { FontId::proportional(size) }

/// A label whose capitals' ink starts at `ink_top`; its rect.
pub fn label_at(ui: &Ui, x: f32, ink_top: f32, text: &str, color: Color32) -> Rect {
    ui.painter().text(pos2(x, ink_top - INK), Align2::LEFT_TOP, text, font(LABEL), color)
}

/// Reserves `h` of height from the cursor (the rows are placed one under the other); the rect.
fn take(ui: &mut Ui, h: f32) -> Rect {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    r
}

/// The tooltip of the original: the panel's fill, a #2E333A edge, 4 round, the text 12.2 on 16-point lines wrapped at
/// `wrap`; centred on `anchor`, `gap` under it (`below`) or above it. Shown once the pointer rests half a second on
/// `hover`.
pub fn tip(ui: &Ui, id: Id, hover: Rect, anchor: Rect, text: &str, wrap: f32, below: bool) {
    let hovered = ui.rect_contains_pointer(hover) && ui.ctx().dragged_id().is_none();
    let since_id = id.with("tip-since");
    let now = ui.input(|i| i.time);
    if !hovered || text.is_empty() { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); return; }
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
    if now - since < 0.5 { ui.ctx().request_repaint(); return; }
    let mut job = egui::text::LayoutJob::simple(text.to_string(), font(crate::app_details::TIP), TEXT, wrap);
    for s in &mut job.sections { s.format.line_height = Some(16.0); }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let pad_y = if below { 6.0 } else { 5.0 };
    let size = vec2(galley.size().x + 14.0, galley.size().y + 2.0 * pad_y);
    let screen = ui.ctx().content_rect();
    let x = (anchor.center().x - size.x / 2.0).clamp(screen.left() + 4.0, screen.right() - size.x - 4.0);
    let y = if below { anchor.bottom() + 8.0 } else { anchor.top() - 9.0 - size.y };
    let rect = Rect::from_min_size(pos2(x.round(), y.round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("tip")));
    painter.add(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(90) }.as_shape(rect, 4));
    painter.rect(rect, 4, crate::app_details::PANEL, Stroke::new(1.0, TIP_EDGE), StrokeKind::Inside);
    painter.galley(rect.min + vec2(7.0, pad_y), galley, TEXT);
}

/// A bar of icon segments: the #23272E well, 32 high and 8 round, the chosen one #16181B 2 inside it; an icon white
/// when chosen or hovered, grey otherwise; each segment's tooltip under the bar (wrapped at 350). `turned` draws the
/// glyphs a quarter turn clockwise. The newly chosen index.
pub(crate) fn icon_bar(ui: &mut Ui, id: Id, rect: Rect, glyphs: &[char], tips: &[&str], selected: usize, turned: bool) -> Option<usize> {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(8), WELL);
    let n = glyphs.len().max(1) as f32;
    let w = (rect.width() - 4.0) / n;
    let mut picked = None;
    for (i, glyph) in glyphs.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(rect.left() + 2.0 + w * i as f32, rect.top() + 2.0), vec2(w, rect.height() - 4.0));
        let response = ui.interact(cell, id.with(i), Sense::click());
        let on = i == selected;
        if on { painter.rect_filled(cell, CornerRadius::same(6), CHOSEN); }
        let color = if on || response.hovered() { TEXT } else { MUTED };
        let galley = painter.layout_no_wrap(glyph.to_string(), fullapp_kit::ui::lucide(14.0), color);
        let size = galley.size();
        let c = cell.center();
        if turned {
            let at = pos2(c.x + size.y / 2.0, c.y - size.x / 2.0);
            painter.add(egui::epaint::TextShape::new(at, galley, color).with_angle(std::f32::consts::FRAC_PI_2));
        } else {
            painter.galley(c - size / 2.0, galley, color);
        }
        response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, tips.get(i).copied().unwrap_or_default()));
        tip(ui, id.with(("tip", i)), cell, Rect::from_x_y_ranges(cell.x_range(), rect.y_range()), tips.get(i).copied().unwrap_or_default(), 350.0, true);
        if response.clicked() && !on { picked = Some(i); }
    }
    picked
}

/// The original's switch: a 30 × 18 track, 9 round, a white knob of 7; its centre-right at (`right`, `cy`).
pub fn switch(ui: &mut Ui, id: Id, right: f32, cy: f32, on: &mut bool) -> egui::Response {
    let track = Rect::from_min_max(pos2(right - 30.0, cy - 9.0), pos2(right, cy + 9.0));
    let mut response = ui.interact(track.expand(2.0), id, Sense::click());
    if response.clicked() { *on = !*on; response.mark_changed(); }
    let p = ui.painter();
    p.rect_filled(track, CornerRadius::same(9), if *on { SWITCH_ON } else { SWITCH_OFF });
    let x = if *on { track.right() - 8.0 } else { track.left() + 8.0 };
    p.circle_filled(pos2(x, cy), 7.0, Color32::WHITE);
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, ""));
    response
}

/// A label line: the label (its ink at `ink`), its ⚙ 4 after it when it takes a variable, its tooltip above it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn label_line(ui: &mut Ui, ink: f32, x: f32, label: &str, binding: Option<(&'static str, VarType)>, tip_text: &str, node: u64, bindings: &mut Bindings, choices: &[Choice]) -> Rect {
    let r = label_at(ui, x, ink, label, MUTED);
    if let Some((key, ty)) = binding {
        let button = Rect::from_center_size(pos2(r.right() + 11.0, ink + 6.0), vec2(20.0, 21.0));
        crate::bindings::variable_button_at(ui, button, label, node, key, ty, bindings, choices);
    }
    let hover = ui.interact(r, Id::new(("column-label", node, label)), Sense::hover());
    if !tip_text.is_empty() { tip(ui, hover.id, r, r, tip_text, 279.0, false); }
    r
}

/// The control of a row bound to a variable is its chip; true when the row is bound (the chip drawn in `rect`'s
/// place, its × taking the variable out).
pub(crate) fn bound_chip(ui: &mut Ui, rect: Rect, key: &str, ty: VarType, bindings: &mut Bindings) -> bool {
    let Some(binding) = bindings.get(key).cloned() else { return false };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    let chip = crate::bindings::chip(&mut child, key, crate::bindings::type_glyph(binding.ty.unwrap_or(ty), false), &crate::bindings::describe(&binding), false);
    if chip.removed { bindings.remove(key); }
    true
}

/// A field drawn in `rect` by `add` (a number box).
pub(crate) fn field<R>(ui: &mut Ui, rect: Rect, add: impl FnOnce(&mut Ui) -> R) -> R {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    add(&mut child)
}

/// The Column Properties section's rows (crate::widgets::ui::flex::COLUMN_PANEL), and a Row's (ROW_PANEL,
/// widgets/flutterflow/03-row): the same rows, no Primary (Scroll Physics 75
/// under Scrollable), the Row's glyphs unturned and Use Intrinsic Height.
pub fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let node = ctx.id;
    let row = ctx.kind == Kind::Row;
    ui.spacing_mut().item_spacing.y = 0.0;
    let x = ui.max_rect().left();
    let width = ui.available_width();
    let top = ui.cursor().top();
    let mut ink = top + FIRST;
    // The rows are drawn at their heights from the top, then their height is taken in one go.
    let base = Id::new(("column-props", node));

    // Main Axis Size ⚙: min | max (the Additional Properties field "mainAxisSize"), kept while scrollable (03-row/05:
    // Scrollable stays where it was, Scroll Physics pushes the rest down).
    {
        label_line(ui, ink, x, "Main Axis Size", Some(("main_axis_size", VarType::String)), "", node, ctx.bindings, ctx.choices);
        let bar = Rect::from_min_size(pos2(x, ink + 19.0), vec2(width, BAR));
        if !bound_chip(ui, bar, "main_axis_size", VarType::String, ctx.bindings) {
            let min = ctx.fields.get("mainAxisSize").is_some_and(|i| i.value == "min");
            if let Some(i) = icon_bar(ui, base.with("size"), bar, &SIZE_GLYPHS, &MAIN_AXIS_SIZE_TIPS, if min { 0 } else { 1 }, false) {
                ctx.fields.insert("mainAxisSize".into(), crate::bindings::Input::literal(VarType::String, if i == 0 { "min" } else { "max" }));
            }
        }
        ink += 71.0;
    }

    // Main Axis Alignment ⚙, the Row's glyphs turned.
    label_line(ui, ink, x, "Main Axis Alignment", Some(("main_axis", VarType::String)), "", node, ctx.bindings, ctx.choices);
    let bar = Rect::from_min_size(pos2(x, ink + 19.0), vec2(width, BAR));
    if !bound_chip(ui, bar, "main_axis", VarType::String, ctx.bindings) {
        let at = MAIN_VALUES.iter().position(|m| *m == ctx.props.main_axis()).unwrap_or(0);
        if let Some(i) = icon_bar(ui, base.with("main"), bar, &ROW_MAIN_GLYPHS, &MAIN_AXIS_TIPS, at, !row) { *ctx.props.main_axis_mut() = MAIN_VALUES[i]; }
    }
    ink += 71.0;

    // Cross Axis Alignment ⚙.
    label_line(ui, ink, x, "Cross Axis Alignment", Some(("cross_axis", VarType::String)), "", node, ctx.bindings, ctx.choices);
    let bar = Rect::from_min_size(pos2(x, ink + 19.0), vec2(width, BAR));
    if !bound_chip(ui, bar, "cross_axis", VarType::String, ctx.bindings) {
        let at = CROSS_VALUES.iter().position(|c| *c == ctx.props.cross_axis()).unwrap_or(0);
        let (glyphs, tips) = if row { (&ROW_CROSS_GLYPHS, &ROW_CROSS_AXIS_TIPS) } else { (&CROSS_GLYPHS, &CROSS_AXIS_TIPS) };
        if let Some(i) = icon_bar(ui, base.with("cross"), bar, glyphs, tips, at, false) { *ctx.props.cross_axis_mut() = CROSS_VALUES[i]; }
    }
    ink += 71.0;

    // Scrollable: refused over an Expanded / Flexible child or a Spacer (the layout would crash).
    label_at(ui, x, ink, "Scrollable", MUTED);
    let bar = Rect::from_min_size(pos2(x, ink + 23.0), vec2(width, BAR));
    let crashes_when_scrolled = ctx.children.iter().any(|c| c.props.flex > 0 || c.kind == Kind::Spacer);
    let scrollable = ctx.props.scroll().scrollable;
    if let Some(i) = icon_bar(ui, base.with("scroll"), bar, if row { &ROW_SCROLL_GLYPHS } else { &SCROLL_GLYPHS }, &SCROLL_TIPS, usize::from(scrollable), false) {
        if i == 1 && crashes_when_scrolled { ctx.undone = true; } else { ctx.props.scroll_mut().scrollable = i == 1; }
    }
    if ctx.props.scroll().scrollable && row {
        // A Row: Scroll Physics and its list only (03-row/05-scrollable-on).
        ink += 75.0;
        let r = label_at(ui, x, ink, "Scroll Physics", MUTED);
        let hover = ui.interact(r, base.with("physics-label"), Sense::hover());
        tip(ui, hover.id, r, r, ROW_PHYSICS_TIP, 279.0, false);
        let field_rect = Rect::from_min_size(pos2(x, ink + 19.0), vec2(width, BAR));
        let names: Vec<&str> = PHYSICS.iter().map(|(_, n)| *n).collect();
        let at = PHYSICS.iter().position(|(p, _)| *p == ctx.props.scroll().physics).unwrap_or(0);
        if let Some(i) = search_dropdown(ui, base.with("physics"), field_rect, &names, at) { ctx.props.scroll_mut().physics = PHYSICS[i].0; }
        ink += 71.0;
    } else if ctx.props.scroll().scrollable {
        // Primary …… switch, then Scroll Physics and its list.
        ink += 82.0;
        let r = label_at(ui, x, ink, "Primary", MUTED);
        let hover = ui.interact(r, base.with("primary-label"), Sense::hover());
        tip(ui, hover.id, r, r, PRIMARY_TIP, 279.0, false);
        let mut primary = ctx.props.scroll().primary;
        if switch(ui, base.with("primary"), x + width, ink + 5.0, &mut primary).changed() { ctx.props.scroll_mut().primary = primary; }
        ink += 41.0;
        let r = label_at(ui, x, ink, "Scroll Physics", MUTED);
        let hover = ui.interact(r, base.with("physics-label"), Sense::hover());
        tip(ui, hover.id, r, r, PHYSICS_TIP, 279.0, false);
        let field_rect = Rect::from_min_size(pos2(x, ink + 19.0), vec2(width, BAR));
        let names: Vec<&str> = PHYSICS.iter().map(|(_, n)| *n).collect();
        let at = PHYSICS.iter().position(|(p, _)| *p == ctx.props.scroll().physics).unwrap_or(0);
        if let Some(i) = search_dropdown(ui, base.with("physics"), field_rect, &names, at) { ctx.props.scroll_mut().physics = PHYSICS[i].0; }
        ink += 71.0;
    } else {
        ink += 75.0;
    }

    // Items Spacing ⚙ in a 132-wide box.
    label_line(ui, ink, x, "Items Spacing", Some(("spacing", VarType::Double)), ITEMS_SPACING_TIP, node, ctx.bindings, ctx.choices);
    let boxed = Rect::from_min_size(pos2(x, ink + 20.0), vec2(HALF, 30.0));
    if !bound_chip(ui, Rect::from_min_size(boxed.min, vec2(width, 32.0)), "spacing", VarType::Double, ctx.bindings) {
        let mut v = ctx.props.spacing();
        if field(ui, boxed, |ui| crate::right::number_box(ui, ("items-spacing", node), &mut v)) { *ctx.props.spacing_mut() = v.max(0.0); }
    }
    ink += 70.0;

    // Apply to Start & End …… switch; Start | End Spacing ⚙ while it is off.
    label_line(ui, ink, x, "Apply to Start & End", None, APPLY_TIP, node, ctx.bindings, ctx.choices);
    let mut apply = ctx.props.list_view().apply_to_start_end;
    if switch(ui, base.with("apply"), x + width, ink + 5.0, &mut apply).changed() { ctx.props.list_view_mut().apply_to_start_end = apply; }
    if !ctx.props.list_view().apply_to_start_end {
        ink += 41.0;
        let right_x = x + width - HALF;
        label_line(ui, ink, x, "Start Spacing", Some(("start_spacing", VarType::Double)), START_TIP, node, ctx.bindings, ctx.choices);
        label_line(ui, ink, right_x, "End Spacing", Some(("end_spacing", VarType::Double)), END_TIP, node, ctx.bindings, ctx.choices);
        for (key, at, salt) in [("start_spacing", x, "start-spacing"), ("end_spacing", right_x, "end-spacing")] {
            let boxed = Rect::from_min_size(pos2(at, ink + 20.0), vec2(HALF, 30.0));
            if bound_chip(ui, Rect::from_min_size(boxed.min, vec2(HALF, 32.0)), key, VarType::Double, ctx.bindings) { continue; }
            let lv = ctx.props.list_view_mut();
            let value = if key == "start_spacing" { &mut lv.start_spacing } else { &mut lv.end_spacing };
            field(ui, boxed, |ui| crate::right::optional_box(ui, (salt, node), value));
        }
        ink += 78.0;
    } else {
        ink += 48.0;
    }

    // Use Intrinsic Width …… switch.
    let (name, intrinsic_tip) = if row { ("Use Intrinsic Height", ROW_INTRINSIC_TIP) } else { ("Use Intrinsic Width", INTRINSIC_TIP) };
    label_line(ui, ink, x, name, None, intrinsic_tip, node, ctx.bindings, ctx.choices);
    let mut intrinsic = ctx.props.scroll().intrinsic;
    if switch(ui, base.with("intrinsic"), x + width, ink + 5.0, &mut intrinsic).changed() { ctx.props.scroll_mut().intrinsic = intrinsic; }
    take(ui, ink + LAST - top);
}

/// The pass in which a searchable dropdown was last open (`search_dropdown`).
pub const SEARCH_DROPDOWN_OPEN: &str = "search_dropdown_open";

/// Whether a searchable dropdown is open in this pass: its list covers the panel, no section shows its ⓘ.
pub fn search_dropdown_open(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<u64>(Id::new(SEARCH_DROPDOWN_OPEN))) == Some(ctx.cumulative_pass_nr())
}

/// FlutterFlow's searchable dropdown (Scroll Physics, Role): closed, the choice in a #121315 box with a ⌄; clicked,
/// the box takes the focus (its text editable, a × to clear it) and the list opens 5 under it, the box's width, 30
/// per choice, the chosen one ✓; typing filters the list. The newly chosen index.
pub fn search_dropdown(ui: &mut Ui, id: Id, rect: Rect, options: &[&str], selected: usize) -> Option<usize> {
    let open_id = id.with("open");
    let text_id = id.with("text");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    let current = options.get(selected).copied().unwrap_or_default();
    let painter = ui.painter().clone();
    let mut picked = None;
    if !open {
        let response = ui.interact(rect, id, Sense::click());
        painter.rect(rect, CornerRadius::same(8), BOX_FILL, Stroke::new(1.0, FIELD_EDGE), StrokeKind::Inside);
        painter.text(pos2(rect.left() + 11.0, rect.center().y), Align2::LEFT_CENTER, current, font(LABEL), TEXT);
        painter.text(pos2(rect.right() - 14.5, rect.center().y), Align2::CENTER_CENTER, crate::setup_kit::icon::CHEVRON_DOWN.to_string(), fullapp_kit::ui::lucide(14.0), MUTED);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, current));
        if response.clicked() {
            open = true;
            ui.data_mut(|d| { d.insert_temp(open_id, true); d.insert_temp(text_id, current.to_string()); d.insert_temp(id.with("focus"), true); });
        }
        if !open { return None; }
    }
    // Open: the box edits its text. Its list covers the panel: a section's ⓘ goes (07-listview/11-axis-liste).
    let pass = ui.ctx().cumulative_pass_nr();
    ui.ctx().data_mut(|d| d.insert_temp(Id::new(SEARCH_DROPDOWN_OPEN), pass));
    painter.rect(rect, CornerRadius::same(8), OPEN_FILL, Stroke::new(1.5, FOCUS), StrokeKind::Inside);
    let mut text: String = ui.data(|d| d.get_temp(text_id)).unwrap_or_else(|| current.to_string());
    let edit_rect = Rect::from_min_max(pos2(rect.left() + 10.0, rect.top() + 1.0), pos2(rect.right() - 30.0, rect.bottom() - 1.0));
    let edit = field(ui, edit_rect, |ui| ui.add_sized(edit_rect.size(), egui::TextEdit::singleline(&mut text).id(id.with("edit")).frame(false).font(font(LABEL)).text_color(TEXT).vertical_align(egui::Align::Center).margin(vec2(0.0, 0.0))));
    // The field takes the focus once the click that opened it is over.
    if ui.data(|d| d.get_temp::<bool>(id.with("focus")).unwrap_or(false)) && !ui.input(|i| i.pointer.any_click() || i.pointer.any_released()) {
        edit.request_focus();
        ui.data_mut(|d| d.remove::<bool>(id.with("focus")));
    }
    let clear = Rect::from_center_size(pos2(rect.right() - 15.0, rect.center().y), vec2(20.0, 20.0));
    let clear_response = ui.interact(clear, id.with("clear"), Sense::click());
    painter.text(clear.center(), Align2::CENTER_CENTER, crate::setup_kit::icon::X.to_string(), fullapp_kit::ui::lucide(14.0), if clear_response.hovered() { TEXT } else { MUTED });
    if clear_response.clicked() { text.clear(); ui.memory_mut(|m| m.request_focus(id.with("edit"))); }
    // The list: every choice while the text is the chosen one, else those holding the text.
    let query = text.trim().to_lowercase();
    let shown: Vec<usize> = (0..options.len()).filter(|i| text == current || query.is_empty() || options[*i].to_lowercase().contains(&query)).collect();
    let visible = shown.len().min(8) as f32;
    let list = Rect::from_min_size(pos2(rect.left(), rect.bottom() + 5.0), vec2(rect.width(), visible * 30.0 + 12.0));
    let area = egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(list.min).show(ui.ctx(), |ui| {
        let p = ui.painter();
        p.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(80) }.as_shape(list, 8));
        p.rect(list, CornerRadius::same(8), crate::app_details::PANEL, Stroke::new(1.0, Color32::from_rgb(0x23, 0x28, 0x2D)), StrokeKind::Inside);
        let (inner, _) = ui.allocate_exact_size(list.size(), Sense::hover());
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner.shrink2(vec2(4.0, 6.0))));
        egui::ScrollArea::vertical().id_salt(id.with("scroll")).max_height(visible * 30.0).show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for &i in &shown {
                let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                if response.hovered() { ui.painter().rect_filled(row, CornerRadius::same(6), crate::app_details::MENU_HIGHLIGHT); }
                ui.painter().text(pos2(row.left() + 11.0, row.center().y), Align2::LEFT_CENTER, options[i], font(LABEL), TEXT);
                if i == selected {
                    ui.painter().text(pos2(row.right() - 18.0, row.center().y), Align2::CENTER_CENTER, crate::setup_kit::icon::CHECK.to_string(), fullapp_kit::ui::lucide(14.0), TEXT);
                }
                response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, i == selected, options[i]));
                if response.clicked() { picked = Some(i); }
            }
        });
    });
    let outside = ui.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !rect.contains(p) && !area.response.rect.contains(p)));
    let escape = edit.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape));
    if picked.is_some() || outside || escape {
        ui.data_mut(|d| { d.remove::<bool>(open_id); d.remove::<String>(text_id); });
        ui.memory_mut(|m| m.surrender_focus(id.with("edit")));
    } else {
        ui.data_mut(|d| d.insert_temp(text_id, text));
    }
    picked.filter(|i| *i != selected)
}

#[cfg(test)]
mod tests {
    use crate::app::{FlowApp, LeftTab, RightTab};
    use crate::audit::ui_test::{click_at, frame, type_char};
    use crate::model::{CrossAxis, Kind, MainAxis, Node, Project, ScrollPhysics};
    use egui::{pos2, Context, Pos2};

    const SIZE: [f32; 2] = [1600.0, 3000.0];

    /// A blank project with a Column holding a Text on its page, the Column selected, its Properties tab open.
    fn open() -> (Context, FlowApp, u64) {
        let ctx = Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        let mut project = Project::blank("Column props");
        let mut column = Node::new(Kind::Column);
        column.children.push(Node::new(Kind::Text));
        let id = column.id;
        project.pages[0].root.children.push(column);
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = RightTab::Properties;
        for _ in 0..4 { frame(&ctx, &mut app, SIZE, vec![]); }
        (ctx, app, id)
    }

    /// The top-left of the galley of the panel's text `label` (right of the canvas), in the last frame.
    fn text_at(ctx: &Context, app: &mut FlowApp, label: &str) -> Option<Pos2> {
        let output = frame(ctx, app, SIZE, vec![]);
        fn find(shape: &egui::Shape, label: &str) -> Option<Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label && t.pos.x > 1200.0 => Some(t.pos),
                egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, label)),
                _ => None,
            }
        }
        output.shapes.iter().find_map(|s| find(&s.shape, label))
    }

    /// The centre of segment `i` of `n` in the bar under the label `label` (its ink 19 above the bar, 23 for Scrollable).
    fn segment(ctx: &Context, app: &mut FlowApp, label: &str, i: usize, n: usize) -> Pos2 {
        let at = text_at(ctx, app, label).unwrap_or_else(|| panic!("no {label}"));
        let below = if label == "Scrollable" { 23.0 } else { 19.0 };
        let x0 = 1301.0;
        let w = (276.0 - 4.0) / n as f32;
        pos2(x0 + 2.0 + w * (i as f32 + 0.5), at.y + super::INK + below + 16.0)
    }

    fn column(app: &FlowApp, id: u64) -> Node { app.project.pages[0].root.find(id).unwrap().clone() }

    /// The bars set the Column and its code: Main Axis Alignment in the original's order (Start, Center, End, Space
    /// Evenly, Space Around, Space Between), Cross Axis Alignment, Main Axis Size min.
    #[test]
    fn the_bars_set_the_column_and_its_code() {
        let (ctx, mut app, id) = open();
        for (i, expected) in [(3, MainAxis::SpaceEvenly), (4, MainAxis::SpaceAround), (5, MainAxis::SpaceBetween), (1, MainAxis::Center)] {
            let p = segment(&ctx, &mut app, "Main Axis Alignment", i, 6);
            click_at(&ctx, &mut app, SIZE, p);
            assert_eq!(column(&app, id).props.main_axis(), expected);
        }
        let p = segment(&ctx, &mut app, "Cross Axis Alignment", 3, 4);
        click_at(&ctx, &mut app, SIZE, p);
        assert_eq!(column(&app, id).props.cross_axis(), CrossAxis::Stretch);
        let p = segment(&ctx, &mut app, "Main Axis Size", 0, 2);
        click_at(&ctx, &mut app, SIZE, p);
        let code = crate::codegen::widget_code(&app.project, &column(&app, id));
        assert!(code.contains("mainAxisSize: MainAxisSize.min,") && code.contains("MainAxisAlignment.center") && code.contains("CrossAxisAlignment.stretch"), "{code}");
    }

    /// Scrollable reveals Primary and Scroll Physics; Primary off and Bouncing picked in the searchable list are
    /// written in the Column's SingleChildScrollView; Allow scrolling off hides them again.
    #[test]
    fn scrollable_reveals_primary_and_scroll_physics() {
        let (ctx, mut app, id) = open();
        assert!(text_at(&ctx, &mut app, "Primary").is_none());
        let p = segment(&ctx, &mut app, "Scrollable", 1, 2);
        click_at(&ctx, &mut app, SIZE, p);
        assert!(column(&app, id).props.scroll().scrollable);
        let primary = text_at(&ctx, &mut app, "Primary").expect("Primary while scrollable");
        assert!(text_at(&ctx, &mut app, "Scroll Physics").is_some());
        // Primary's switch, at the right end of its line.
        click_at(&ctx, &mut app, SIZE, pos2(1562.0, primary.y + super::INK + 5.0));
        assert!(!column(&app, id).props.scroll().primary);
        // The list: Default (chosen) then the four physics; typing filters it.
        let default = text_at(&ctx, &mut app, "Default").expect("Scroll Physics shows Default");
        click_at(&ctx, &mut app, SIZE, default + egui::vec2(10.0, 6.0));
        for name in ["Bouncing", "Clamping", "Never scrollable", "Always scrollable"] { assert!(text_at(&ctx, &mut app, name).is_some(), "{name}"); }
        let bouncing = text_at(&ctx, &mut app, "Bouncing").unwrap();
        click_at(&ctx, &mut app, SIZE, bouncing + egui::vec2(10.0, 6.0));
        assert_eq!(column(&app, id).props.scroll().physics, ScrollPhysics::Bouncing);
        assert!(text_at(&ctx, &mut app, "Clamping").is_none(), "the list closes once a physics is picked");
        let code = crate::codegen::widget_code(&app.project, &column(&app, id));
        assert!(code.contains("SingleChildScrollView(") && code.contains("primary: false,") && code.contains("physics: const BouncingScrollPhysics(),"), "{code}");
        // Typing in the open list keeps the physics holding the text.
        let shown = text_at(&ctx, &mut app, "Bouncing").unwrap();
        click_at(&ctx, &mut app, SIZE, shown + egui::vec2(10.0, 6.0));
        frame(&ctx, &mut app, SIZE, vec![]);
        assert!(ctx.memory(|m| m.focused()).is_some(), "the list's field has the focus");
        frame(&ctx, &mut app, SIZE, vec![egui::Event::Key { key: egui::Key::End, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]);
        for _ in 0..8 { frame(&ctx, &mut app, SIZE, vec![egui::Event::Key { key: egui::Key::Backspace, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]); }
        for c in "never".chars() { type_char(&ctx, &mut app, SIZE, c); }
        let output = frame(&ctx, &mut app, SIZE, vec![]);
        let texts: Vec<String> = output.shapes.iter().filter_map(|s| match &s.shape { egui::Shape::Text(t) if t.pos.x > 1290.0 => Some(t.galley.job.text.clone()), _ => None }).collect();
        assert!(text_at(&ctx, &mut app, "Never scrollable").is_some(), "{texts:?}");
        assert!(text_at(&ctx, &mut app, "Clamping").is_none());
        // Saved and read back.
        let json = serde_json::to_string(&app.project).unwrap();
        let back: Project = serde_json::from_str(&json).unwrap();
        let sc = back.pages[0].root.find(id).unwrap().props.scroll().clone();
        assert!(sc.scrollable && !sc.primary && sc.physics == ScrollPhysics::Bouncing);
    }

    /// Apply to Start & End hides Start | End Spacing; Use Intrinsic Width wraps the Column in an IntrinsicWidth.
    #[test]
    fn apply_to_start_and_end_hides_the_end_spacings() {
        let (ctx, mut app, id) = open();
        assert!(text_at(&ctx, &mut app, "Start Spacing").is_some() && text_at(&ctx, &mut app, "End Spacing").is_some());
        let apply = text_at(&ctx, &mut app, "Apply to Start & End").unwrap();
        click_at(&ctx, &mut app, SIZE, pos2(1562.0, apply.y + super::INK + 5.0));
        assert!(column(&app, id).props.list_view().apply_to_start_end);
        assert!(text_at(&ctx, &mut app, "Start Spacing").is_none() && text_at(&ctx, &mut app, "End Spacing").is_none());
        let intrinsic = text_at(&ctx, &mut app, "Use Intrinsic Width").unwrap();
        // 48 under Apply to Start & End once the spacings are hidden, as on the original.
        assert_eq!(intrinsic.y - apply.y, 48.0);
        click_at(&ctx, &mut app, SIZE, pos2(1562.0, intrinsic.y + super::INK + 5.0));
        assert!(column(&app, id).props.scroll().intrinsic);
        assert!(crate::codegen::widget_code(&app.project, &column(&app, id)).contains("IntrinsicWidth(child:"));
    }

    /// The empty page's Column shows « Drag Widgets Into Column » in the middle of the page on the canvas; scrollable,
    /// it shrinks to « Example ↓ Column ».
    #[test]
    fn the_empty_page_column_shows_its_hint() {
        let ctx = Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.open_project(Project::blank("Hint"), None);
        app.left = LeftTab::Pages;
        let texts = |ctx: &Context, app: &mut FlowApp| {
            for _ in 0..3 { frame(ctx, app, [1600.0, 1000.0], vec![]); }
            let output = frame(ctx, app, [1600.0, 1000.0], vec![]);
            let mut all = vec![];
            fn walk(shape: &egui::Shape, v: &mut Vec<String>) {
                match shape { egui::Shape::Text(t) => v.push(t.galley.job.text.clone()), egui::Shape::Vec(s) => s.iter().for_each(|s| walk(s, v)), _ => {} }
            }
            for s in &output.shapes { walk(&s.shape, &mut all); }
            all.extend(crate::layout::paint::painted_texts(ctx).into_iter().map(|(t, _)| t));
            all
        };
        let shown = texts(&ctx, &mut app);
        assert!(shown.iter().any(|t| t.contains("Drag Widgets Into")), "{shown:?}");
        app.project.setup().pages[0].root.props.scroll_mut().scrollable = true;
        let shown = texts(&ctx, &mut app);
        assert!(!shown.iter().any(|t| t.contains("Drag Widgets Into")), "{shown:?}");
    }

    /// A blank page's Column centres its children across (the original's Cross Axis Alignment: Center).
    #[test]
    fn a_blank_page_column_is_centred_across() {
        assert_eq!(crate::model::page_from_template("Blank", "SecondPage").root.props.cross_axis(), CrossAxis::Center);
        // A page made in code (Page::new: MCP, Dart, imports) keeps a Column's own default.
        assert_eq!(crate::model::Page::new("Other").root.props.cross_axis(), CrossAxis::Start);
        // A Column from the palette keeps its start.
        assert_eq!(Node::new(Kind::Column).props.cross_axis(), CrossAxis::Start);
    }
}
