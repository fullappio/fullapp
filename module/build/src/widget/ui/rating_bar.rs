pub(crate) use crate::widget::rating_bar::*;
use crate::export::codegen::Gen;
use crate::core::model::{Node, VarType};
use egui::Ui;
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::RatingBar, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{self, HALF, ROW};
    use super::form_b as b;
    use crate::editor::tone::ff;
    fine::body(ui, |ui, lay| {
        let r = b::right(lay);
        let interactive = ctx.props.form().interactive;
        let v = ctx.props.value();
        let name = if interactive { ff("Initial Rating") } else { ff("Rating") };
        if let Some(Some(v)) = b::number(ui, lay, ctx, lay.x, HALF, &name, Some(("value", VarType::Double)), Some(v), false) { *ctx.props.value_mut() = v; }
        lay.next(ROW);
        let mut on = interactive;
        if b::switch(ui, lay, ctx, &ff("Interactive"), None, &mut on) { ctx.props.form_mut().interactive = on; }
        let (count, size) = (ctx.props.max(), ctx.props.icon_size());
        if let Some(Some(v)) = b::number(ui, lay, ctx, lay.x, HALF, &ff("Icon Count"), Some(("max", VarType::Integer)), Some(count), true) { *ctx.props.max_mut() = v.max(1.0); }
        if let Some(Some(v)) = b::number(ui, lay, ctx, r, HALF, &ff("Icon Size"), Some(("icon_size", VarType::Double)), Some(size), false) { *ctx.props.icon_size_mut() = v; }
        lay.next(ROW);
        crate::editor::property::text_panel::label(ui, lay.x, lay.y, &ff("Icon Selector"));
        let mut glyph = if ctx.props.icon().is_empty() { "star_rounded".to_string() } else { ctx.props.icon().clone() };
        if b::icon(ui, b::field(lay, lay.x, HALF), ("rating-icon", ctx.id), &mut glyph, ctx.custom_icons, false) { *ctx.props.icon_mut() = glyph; }
        lay.next(ROW + 3.0);
        let mut rated = ctx.props.color().clone();
        if b::color(ui, lay, ctx, lay.x, &ff("Rated Color"), Some(("color", VarType::Color)), &mut rated) { *ctx.props.color_mut() = rated; }
        let mut unrated = ctx.props.form().unrated_color.clone();
        if b::color(ui, lay, ctx, r, &ff("Unrated Color"), Some(("unrated_color", VarType::Color)), &mut unrated) { ctx.props.form_mut().unrated_color = unrated; }
        lay.next(ROW);
        let mut pad = ctx.props.form().icon_padding;
        if b::padding(ui, lay, ctx, &[ff("Icon").as_str(), ff("Padding").as_str()], "rating-icon-padding", &mut pad) { ctx.props.form_mut().icon_padding = pad; }
        lay.space(2.0);
        let vertical = ctx.props.form().vertical;
        if let Some(i) = b::list_row(ui, lay, ctx, &ff("Axis"), None, &[ff("Vertical").as_str(), ff("Horizontal").as_str()], if vertical { 0 } else { 1 }) { ctx.props.form_mut().vertical = i == 0; }
        lay.space(-2.0);
    });
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::forms::{self as f, Dart};
    use crate::render::layout::geom::{Edges, Size};
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let count = d.num("itemCount").unwrap_or(5.0).max(0.0);
    let size = d.num("itemSize").unwrap_or(40.0);
    let pad = d.get("itemPadding").and_then(f::dart_edges).unwrap_or(Edges::ZERO);
    let (w, h) = (size + pad.horizontal(), size + pad.vertical());
    let total = if d.get("direction") == Some("Axis.vertical") { Size::new(w, h * count) } else { Size::new(w * count, h) };
    let b = f::painted_leaf(cx, n, total, 0, "RatingBar");
    cx.part(n.id, b);
    b
}
pub fn cells(n: &Node, rect: egui::Rect) -> Vec<egui::Rect> {
    let count = n.props.max().max(1.0) as usize;
    let vertical = n.props.form().vertical;
    (0..count)
        .map(|i| {
            if vertical {
                let h = rect.height() / count as f32;
                egui::Rect::from_min_size(rect.min + egui::vec2(0.0, h * i as f32), egui::vec2(rect.width(), h))
            } else {
                let w = rect.width() / count as f32;
                egui::Rect::from_min_size(rect.min + egui::vec2(w * i as f32, 0.0), egui::vec2(w, rect.height()))
            }
        })
        .collect()
}
pub fn paint(r: &crate::render::Renderer, n: &Node, _part: u8, rect: egui::Rect) {
    use egui::{pos2, Align2};
    let p = &n.props;
    let s = r.s;
    let v = r.rt(n.id).and_then(|v| v.num).unwrap_or(p.value());
    let name = if p.icon().is_empty() { "star_rounded" } else { p.icon().as_str() };
    for (i, cell) in cells(n, rect).into_iter().enumerate() {
        let c = pos2(cell.center().x, cell.center().y);
        let on = (i as f32) < v;
        r.painter.text(c, Align2::CENTER_CENTER, crate::render::icon_glyph(name), crate::render::atlas_safe_font(r.painter.ctx(), crate::editor::property::icon_picker::font(name, p.icon_size() * s)), if on { r.color(p.color()) } else { r.tc("Accent 1") });
    }
}
