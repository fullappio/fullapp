use crate::core::model::{ColorRef, Node, VarType};
use egui::{FontId, Ui, vec2};
use super::panel::{Editor, PanelCtx, Row, Section};
use super::strip::{HALF, Strip};
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::PageView, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];
static SECTIONS: [Section; 1] = [Section::Titled("Indicator Properties", "indicator dots alignment padding active inactive color dot width height spacing expansion radius outline", &[Row::Editor(Editor::Custom(indicator_panel))])];
pub fn active_page(ui: &mut Ui, n: &mut Node) {
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(14.0);
    let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), egui::Sense::hover());
    ui.painter().text(head.left_center(), egui::Align2::LEFT_CENTER, ff("Active Page"), FontId::new(crate::editor::property::SECTION_TITLE, crate::render::bold_family()), color(ui, Role::Text));
    ui.add_space(8.0);
    let (list, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), egui::Sense::hover());
    let pages = n.children.len().max(1);
    let active: usize = n.props.spec.get("active_page").and_then(|v| v.parse().ok()).unwrap_or(0).min(pages - 1);
    let names: Vec<String> = (1..=pages).map(|i| t!("build-panel-page-view-page-number", number = i.to_string())).collect();
    let options: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let active = crate::editor::property::column_props::search_dropdown(ui, egui::Id::new(("active-page", n.id)), list, &options, active).unwrap_or(active);
    if active == 0 { n.props.spec.remove("active_page"); } else { n.props.spec.insert("active_page".into(), active.to_string()); }
    ui.add_space(10.0);
    crate::editor::property::section_rule(ui);
}
fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let tokens = ctx.spacing_tokens;
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 7.0);
    s.size_pair(ui, p, true);
    s.ink += 64.0;
    s.label(ui, s.x, &ff("Axis"), None, "");
    let v = p.page_view_mut();
    if let Some(i) = s.select(ui, "axis", &[ff("Vertical").as_str(), ff("Horizontal").as_str()], usize::from(!v.vertical)) { v.vertical = i == 0; }
    s.ink += 70.0;
    s.switch(ui, &ff("Allow swipe scrolling"), None, &t!("build-panel-page-view-whether-to-allow-the-user-to-scroll"), &mut v.allow_swipe);
    s.ink += 40.0;
    s.switch(ui, &ff("Keep Page State Alive"), None, &t!("build-panel-page-view-whether-to-keep-each-page-s-state"), &mut v.keep_alive);
    s.ink += 40.0;
    s.switch(ui, &ff("Update Page on Swipe"), None, &t!("build-panel-page-view-whether-to-update-the-pageview-on-a"), &mut v.update_on_swipe);
    s.ink += 35.0;
    let bar_x = s.x + 60.0;
    s.padding(ui, &[ff("Margin").as_str()], "margin", bar_x, 22.0, &mut v.margin, tokens);
    s.ink += 164.0;
    s.label(ui, s.x, &ff("Initial Page Index"), Some(("initial_page_index", VarType::Integer)), "");
    s.integer(ui, s.x, HALF, Some("initial_page_index"), "initial", &mut v.initial_index);
    s.finish(ui, 60.0);
}
fn indicator_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (theme, tokens) = (ctx.theme, ctx.spacing_tokens);
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 14.0);
    let v = p.page_view_mut();
    s.switch(ui, &ff("Show Indicator"), None, "", &mut v.show_indicator);
    if !v.show_indicator { s.finish(ui, 30.0); return; }
    s.ink += 33.0;
    let r = s.label(ui, s.x, &ff("Indicator Alignment"), None, &t!("build-panel-page-view-where-to-position-the-indicator-within-the"));
    let _ = r;
    s.ink += 23.0;
    let mut point = (v.indicator_x, v.indicator_y);
    if alignment(ui, &mut s, &mut point) { v.indicator_x = point.0; v.indicator_y = point.1; }
    s.ink += 128.0;
    let bar_x = s.x + 60.0;
    s.padding(ui, &[ff("Padding").as_str()], "indicator-padding", bar_x, 23.0, &mut v.indicator_padding, tokens);
    s.ink += 164.0;
    let right = s.right();
    s.label(ui, s.x, &ff("Active Color"), Some(("indicator_active", VarType::Color)), "");
    s.label(ui, right, &ff("Inactive Color"), Some(("indicator_inactive", VarType::Color)), "");
    s.color(ui, s.x, Some("indicator_active"), "active", &mut v.active_color, theme, ColorRef::theme("Primary"), false);
    s.color(ui, right, Some("indicator_inactive"), "inactive", &mut v.inactive_color, theme, ColorRef::theme("Accent 1"), false);
    s.ink += 63.0;
    s.label(ui, s.x, &ff("Dot Width"), Some(("dot_width", VarType::Double)), "");
    s.label(ui, right, &ff("Dot Height"), Some(("dot_height", VarType::Double)), "");
    s.double(ui, s.x, HALF, Some("dot_width"), "dot-width", &mut v.dot_width);
    s.double(ui, right, HALF, Some("dot_height"), "dot-height", &mut v.dot_height);
    s.ink += 63.0;
    s.label(ui, s.x, &ff("Expansion Factor"), None, "");
    s.label(ui, right, &ff("Spacing"), Some(("dot_spacing", VarType::Double)), "");
    s.double(ui, s.x, HALF, Some("expansion_factor"), "expansion", &mut v.expansion_factor);
    s.double(ui, right, HALF, Some("dot_spacing"), "spacing", &mut v.spacing);
    s.ink += 63.0;
    s.label(ui, s.x, &ff("Border Radius"), Some(("dot_radius", VarType::Double)), "");
    s.double(ui, s.x, HALF, Some("dot_radius"), "radius", &mut v.radius);
    s.ink += 70.0;
    s.switch(ui, &ff("Outline"), None, "", &mut v.outline);
    s.finish(ui, 30.0);
}
pub fn alignment(ui: &mut Ui, s: &mut Strip, point: &mut (f32, f32)) -> bool {
    let mut changed = false;
    let id = egui::Id::new(("strip-alignment", s.node));
    for (i, axis) in ["X", "Y"].into_iter().enumerate() {
        let ink = s.ink + 63.0 * i as f32;
        let r = crate::editor::property::column_props::label_at(ui, s.x, ink, axis, color(ui, Role::FormTextMuted));
        ui.painter().text(egui::pos2(r.right() + 9.0, ink + 5.0), egui::Align2::CENTER_CENTER, '\u{e986}', FontId::new(13.0, egui::FontFamily::Name("flutterflow-icons".into())), color(ui, Role::BuildPanelAxisGlyph));
        let field = egui::Rect::from_min_size(egui::pos2(s.x, ink + 19.0), vec2(169.0, 32.0));
        let value = if i == 0 { &mut point.0 } else { &mut point.1 };
        let mut v = *value;
        if crate::widget::ui::strip::double_field(ui, field, id.with(axis), &mut v) { *value = v.clamp(-1.0, 1.0); changed = true; }
    }
    if crate::widget::ui::strip::reset(ui, id.with("reset"), egui::pos2(s.x + s.w - 12.0, s.ink + 3.0), &ff("Reset Alignment")) { *point = (0.0, 0.0); changed = true; }
    let grid = egui::Rect::from_min_size(egui::pos2(s.x + s.w - 95.0, s.ink + 19.0), vec2(95.0, 95.0));
    ui.painter().rect_filled(grid, 8, color(ui, Role::BuildPanelAlignmentGrid));
    for dy in -1i8..=1 {
        for dx in -1i8..=1 {
            let c = grid.center() + vec2(dx as f32 * 29.0, dy as f32 * 29.0);
            let hit = egui::Rect::from_center_size(c, vec2(26.0, 26.0));
            let response = ui.interact(hit, id.with(("point", dx, dy)), egui::Sense::click());
            let on = (point.0, point.1) == (dx as f32, dy as f32);
            if on {
                ui.painter().rect_filled(egui::Rect::from_center_size(c, vec2(12.0, 4.0)), 2, color(ui, Role::Accent));
            } else if response.hovered() {
                ui.painter().rect_filled(hit.shrink(1.0), 5, color(ui, Role::FormSurface));
                ui.painter().circle_filled(c, 2.0, color(ui, Role::Text));
            } else {
                ui.painter().circle_filled(c, 1.5, color(ui, Role::TextMuted).gamma_multiply(0.6));
            }
            if response.clicked() { *point = (dx as f32, dy as f32); changed = true; }
        }
    }
    changed
}
pub fn shown_page(cx: &crate::render::layout::BuildCx, n: &Node, initial: usize, count: usize) -> usize {
    let active = if cx.preview() { None } else { n.props.spec.get("active_page").and_then(|v| v.parse::<usize>().ok()) };
    let running = if cx.preview() { cx.rt.vals.get(&n.id).and_then(|v| v.sel) } else { None };
    running.or(active).unwrap_or(initial).min(count.saturating_sub(1))
}
fn indicator(cx: &mut crate::render::layout::BuildCx, n: &Node, count: usize, page: usize) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::tree::{Border, BorderSide, Decoration, Paint, Positioned};
    let v = n.props.page_view();
    let (w, h, gap) = (v.dot_width as f64, v.dot_height as f64, v.spacing as f64);
    let expanding = v.expansion_factor > 1.0;
    let factor = v.expansion_factor as f64;
    let along = if expanding { (w + gap) * (count as f64 - 1.0) + factor * w } else { w * count as f64 + gap * (count as f64 - 1.0) };
    let mut dots: Vec<(f64, f64, bool)> = Vec::new();
    if expanding {
        let mut at = 0.0;
        for i in 0..count {
            let len = if i == page { factor * w } else { w };
            dots.push((at, len, i == page));
            at += len + gap;
        }
    } else {
        dots.extend((0..count).map(|i| (i as f64 * (w + gap), w, false)));
        dots.push((page as f64 * (w + gap), w, true));
    }
    let (active, idle) = (cx.color(&v.active_color), cx.color(&v.inactive_color));
    let radius = v.radius as f64;
    let mut kids = Vec::new();
    for (start, len, on) in dots {
        let color = if on { active } else { idle };
        let d = Decoration {
            color: (!v.outline).then_some(color),
            border: v.outline.then(|| Border::all(1.0, color)).map(|mut b| { for s in [&mut b.left, &mut b.top, &mut b.right, &mut b.bottom] { *s = BorderSide { stroke_align: 0.0, ..*s }; } b }),
            border_radius: Some([radius.min(len / 2.0).min(h / 2.0); 4]),
            ..Default::default()
        };
        let dot = compose::proxy(&mut cx.tree, Paint::Decoration(d, Default::default()), None, "Dot");
        let pos = if v.vertical {
            Positioned { left: Some(0.0), top: Some(start), width: Some(h), height: Some(len), ..Default::default() }
        } else {
            Positioned { left: Some(start), top: Some(0.0), width: Some(len), height: Some(h), ..Default::default() }
        };
        kids.push(compose::positioned(&mut cx.tree, pos, dot));
    }
    let stack = compose::stack(&mut cx.tree, Default::default(), &kids);
    let (bw, bh) = if v.vertical { (h, along) } else { (along, h) };
    compose::sized_box(&mut cx.tree, Some(bw.max(0.0)), Some(bh.max(0.0)), Some(stack))
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose::{self, ContainerSpec};
    use crate::render::layout::geom::{Alignment, Axis, Edges};
    use crate::render::layout::prim::{ScrollOffset, SliverLayout, StackSpec, ViewportSpec};
    let p = &n.props;
    let v = p.page_view();
    let edges = |e: [f32; 4]| Edges::ltrb(e[0] as f64, e[1] as f64, e[2] as f64, e[3] as f64);
    let pages: Vec<_> = if n.inspector.dynamic.is_some() { cx.children(n) } else { n.children.iter().map(|c| cx.child(c)).collect() };
    let count = pages.len();
    let page = shown_page(cx, n, v.initial_index as usize, count);
    let axis = if v.vertical { Axis::Vertical } else { Axis::Horizontal };
    let spec = ViewportSpec { axis, shrink_wrap: false, padding: Edges::ZERO, sliver: SliverLayout::Fill { fraction: 1.0, pad_ends: true }, offset: ScrollOffset::Page(page as f64) };
    let mut view = compose::viewport(&mut cx.tree, spec, &pages, "PageView");
    if v.margin != [0.0; 4] {
        view = compose::padding(&mut cx.tree, edges(v.margin), Some(view));
    }
    let mut children = vec![view];
    if v.show_indicator {
        let dots = indicator(cx, n, n.children.len().max(count), page);
        let padded = compose::padding(&mut cx.tree, edges(v.indicator_padding), Some(dots));
        children.push(compose::align(&mut cx.tree, Alignment::new(v.indicator_x as f64, v.indicator_y as f64), Some(padded)));
    }
    let stack = compose::stack(&mut cx.tree, StackSpec::default(), &children);
    let width = cx.dimension(p, "width", p.width_mode, p.width);
    let height = cx.dimension(p, "height", p.height_mode, p.height);
    compose::container(&mut cx.tree, ContainerSpec { width, height, child: Some(stack), ..Default::default() })
}
