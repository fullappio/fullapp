pub(crate) use crate::widget::carousel::*;
use crate::studio::{LUCIDE_CHEVRON_DOWN, LUCIDE_CHEVRON_RIGHT};
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::core::model::{Node, VarType};
use crate::editor::property::title_info;
use egui::{Align2, FontId, Rect, Sense, Ui, pos2, vec2};
use super::panel::{Editor, PanelCtx, Row};
use super::strip::{HALF, Strip, checkbox};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Carousel, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(properties))];
fn properties(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    let mut s = Strip::new(ui, ctx.id, ctx.bindings, ctx.choices, 7.0);
    s.size_pair(ui, p, true);
    s.ink += 64.0;
    s.label(ui, s.x, &ff("Axis"), None, "");
    let c = p.carousel_mut();
    if let Some(i) = s.select(ui, "axis", &[ff("Vertical").as_str(), ff("Horizontal").as_str()], usize::from(!c.vertical)) { c.vertical = i == 0; }
    s.ink += 63.0;
    s.label(ui, s.x, &ff("Initial index"), Some(("initial_index", VarType::Integer)), "");
    s.integer(ui, s.x, HALF, Some("initial_index"), "initial", &mut c.initial_index);
    s.ink += 70.0;
    s.switch(ui, &ff("Loop carousel contents"), None, &t!("build-panel-carousel-loop-tip"), &mut c.loop_items);
    s.ink += 40.0;
    s.switch(ui, &ff("Wrap items in Center widget"), Some(("center_items", VarType::Boolean)), &t!("build-panel-carousel-center-tip"), &mut c.center_items);
    s.ink += 33.0;
    let right = s.right();
    s.label(ui, s.x, &ff("Viewport fraction"), Some(("viewport_fraction", VarType::Double)), "");
    s.label(ui, right, &ff("Shrink factor"), Some(("shrink_factor", VarType::Double)), "");
    s.double(ui, s.x, HALF, Some("viewport_fraction"), "viewport", &mut c.viewport_fraction);
    s.double(ui, right, HALF, Some("shrink_factor"), "shrink", &mut c.shrink_factor);
    s.ink += 71.0;
    let fold = egui::Id::new(("carousel-autoplay", s.node));
    let mut open = ui.data(|d| d.get_temp::<bool>(fold)).unwrap_or(true);
    let head = Rect::from_min_size(pos2(s.x, s.ink - 7.0), vec2(s.w, 24.0));
    let response = ui.interact(head, fold.with("head"), Sense::click());
    let (ink, muted) = (color(ui, Role::Text), color(ui, Role::TextMuted));
    let title = ui.painter().text(pos2(s.x, head.center().y), Align2::LEFT_CENTER, ff("Auto Play Properties"), FontId::new(crate::editor::property::SECTION_TITLE, crate::render::bold_family()), ink);
    ui.painter().text(head.right_center() - vec2(8.0, 0.0), Align2::CENTER_CENTER, (if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }).to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if response.hovered() { ink } else { muted });
    title_info(ui, head, ui.rect_contains_pointer(head), title.width(), &t!("build-panel-carousel-auto-play-tip"));
    if response.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(fold, open)); }
    if !open { s.finish(ui, 31.0); return; }
    s.ink += 30.0;
    s.label(ui, s.x, &ff("Enable auto play"), Some(("auto_play", VarType::Boolean)), &t!("build-panel-carousel-enable-auto-play-tip"));
    if !s.bound(ui, Rect::from_min_size(pos2(s.x, s.ink + 19.0), vec2(s.w, 32.0)), "auto_play") {
        checkbox(ui, egui::Id::new(("carousel-autoplay-check", s.node)), s.x, s.ink + 34.0, &ff("Enable auto play"), &mut c.auto_play);
    }
    s.ink += 61.0;
    ui.painter().text(pos2(s.x, s.ink - 3.0), Align2::LEFT_TOP, ff("Animation Settings"), FontId::new(12.5, crate::render::bold_family()), muted);
    s.ink += 26.0;
    s.label(ui, s.x, &ff("Duration"), Some(("auto_play_duration", VarType::Integer)), "");
    s.label(ui, right, &ff("Delay"), Some(("auto_play_delay", VarType::Integer)), "");
    s.integer(ui, s.x, HALF, Some("auto_play_duration"), "duration", &mut c.auto_play_duration_ms);
    s.integer(ui, right, HALF, Some("auto_play_delay"), "delay", &mut c.auto_play_delay_ms);
    if c.loop_items { s.finish(ui, 60.0); return; }
    s.ink += 70.0;
    s.switch(ui, &ff("Replay after last item"), None, "", &mut c.replay);
    s.finish(ui, 30.0);
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose::{self, ContainerSpec};
    use crate::render::layout::geom::{Axis, Edges};
    use crate::render::layout::prim::{ScrollOffset, SliverLayout, ViewportSpec};
    use crate::render::layout::tree::Paint;
    let p = &n.props;
    let c = p.carousel();
    let items: Vec<&Node> = n.children.iter().collect();
    let count = items.len();
    let shown = super::page_view::shown_page(cx, n, c.initial_index as usize, count.max(1));
    let (order, page): (Vec<usize>, usize) = if c.loop_items && count > 0 {
        let before = (count - 1) / 2;
        ((0..count).map(|k| (shown + count + k - before) % count).collect(), before)
    } else {
        ((0..count).collect(), shown)
    };
    let fraction = c.viewport_fraction as f64;
    let enlarge = c.shrink_factor != 0.0;
    let factor = (c.shrink_factor as f64).clamp(0.0, 1.0);
    let extent = cx.media.size.w * 9.0 / 16.0;
    let mut pages = Vec::with_capacity(count);
    for (k, &i) in order.iter().enumerate() {
        let item = cx.child(items[i]);
        let distortion = if enlarge { ease_out((1.0 - (k as f64 - page as f64).abs() * factor).clamp(0.0, 1.0)) } else { 1.0 };
        let sized = if c.vertical {
            compose::container(&mut cx.tree, ContainerSpec { width: Some(distortion * cx.media.size.w), child: Some(item), ..Default::default() })
        } else {
            compose::container(&mut cx.tree, ContainerSpec { height: Some(distortion * extent), child: Some(item), ..Default::default() })
        };
        let paint = if distortion < 1.0 { Paint::Transform(crate::render::layout::tree::Transform::scale(distortion, distortion, crate::render::layout::geom::Alignment::CENTER)) } else { Paint::None };
        let scaled = compose::proxy(&mut cx.tree, paint, Some(sized), "Transform");
        pages.push(if c.center_items { compose::center(&mut cx.tree, Some(scaled)) } else { scaled });
    }
    let axis = if c.vertical { Axis::Vertical } else { Axis::Horizontal };
    let spec = ViewportSpec { axis, shrink_wrap: false, padding: Edges::ZERO, sliver: SliverLayout::Fill { fraction, pad_ends: true }, offset: ScrollOffset::Page(page as f64) };
    let view = compose::viewport(&mut cx.tree, spec, &pages, "PageView");
    let ratio = compose::aspect_ratio(&mut cx.tree, 16.0 / 9.0, Some(view));
    let width = cx.dimension(p, "width", p.width_mode, p.width);
    let height = cx.dimension(p, "height", p.height_mode, p.height);
    compose::container(&mut cx.tree, ContainerSpec { width, height, child: Some(ratio), ..Default::default() })
}
