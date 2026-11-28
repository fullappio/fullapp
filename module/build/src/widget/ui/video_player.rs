pub(crate) use crate::widget::video_player::*;
use crate::core::model::{Kind, Node};
use crate::editor::property::widget_specs::R;
use super::panel::{Editor, PanelCtx, Row};
use crate::editor::tone::ff;

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::VideoPlayer, panel: &PANEL, sections: &[], build: Some(build_video) };
pub(crate) static MEDIA: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::MediaDisplay, panel: &MEDIA_PANEL, sections: &MEDIA_SECTIONS, build: Some(build_media) };

static MEDIA_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(media_panel))];
static MEDIA_IMAGE: [Row; 1] = [Row::Editor(Editor::Custom(media_image))];
static MEDIA_VIDEO: [Row; 1] = [Row::Editor(Editor::Custom(media_video))];
static MEDIA_SECTIONS: [super::panel::Section; 2] = [
    super::panel::Section::Titled("Image Properties", "width height border radius box fit cached", &MEDIA_IMAGE),
    super::panel::Section::Titled("Video Player Properties", "width height aspect ratio auto play loop controls full screen speed pause", &MEDIA_VIDEO),
];
fn media_panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    use super::ff_rows as ff;
    use crate::core::model::VarType;
    let mut f = ff::Form::begin(ui);
    let cap = f.line();
    ff::label_var(ui, f.x, cap, &ff("Media Path"), Some(("path", VarType::String)), ctx.id, ctx.bindings, ctx.choices);
    let cell = f.full(cap + 19.0);
    if !ff::bound_chip(ui, cell, "path", VarType::String, ctx.bindings) {
        let path = crate::editor::property::widget_specs::text(ctx.props, ctx.kind, "path");
        if path.trim().is_empty() {
            ff::unset_box(ui, cell);
        } else {
            ff::frame(ui, cell, egui::Color32::TRANSPARENT, false);
            ui.painter().with_clip_rect(cell.shrink(2.0)).text(egui::pos2(cell.left() + 11.0, cell.center().y), egui::Align2::LEFT_CENTER, path, ff::font(13.0), fullapp_theme::color(ui, fullapp_theme::Role::FormText));
        }
        let response = ui.interact(cell, egui::Id::new(("media-path-box", ctx.id)), egui::Sense::click());
        crate::core::bindings::variable_popup(ui, &response, ctx.id, "path", VarType::String, ctx.bindings, ctx.choices);
    }
    let rows: Vec<R> = MEDIA_ROWS.iter().filter(|r| r.key == "view").copied().collect();
    ff::rows_in(ui, ctx, &mut f, &rows);
    f.finish(ui);
}
fn media_image(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    use super::ff_rows as ff;
    let mut f = ff::Form::begin(ui);
    ff::stored_size(ui, ctx, &mut f, true);
    ff::border_radius(ui, ctx, &mut f, "radius", true, true);
    let rows: Vec<R> = MEDIA_ROWS.iter().filter(|r| matches!(r.key, "fit" | "cached")).copied().collect();
    ff::rows_in(ui, ctx, &mut f, &rows);
    f.finish(ui);
}
fn media_video(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) { super::ff_rows::group(ui, ctx, 2); }
fn video_panel(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    super::ff_rows::draw(ui, ctx);
    ui.add_space(2.0);
}
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(video_panel))];
pub fn build_video(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::{compose, prim::LeafRule, reserved};
    let (w, h) = reserved::dims(cx, &n.props);
    if h.is_none() && n.kind == Kind::VideoPlayer {
        let ratio = crate::editor::property::widget_specs::opt(&n.props, n.kind, "aspect").map(f64::from).filter(|r| *r > 0.0)
            .or_else(|| match crate::render::video::poster(&cx.ctx, &crate::widget::platform_paint::video_source(&n.props)) {
                crate::render::video::State::Ready(poster) if poster.size[1] > 0 => Some(poster.size[0] as f64 / poster.size[1] as f64),
                _ => None,
            })
            .unwrap_or(16.0 / 9.0);
        let leaf = reserved::painted_sized(cx, n, None, None, LeafRule::Biggest);
        let boxed = compose::aspect_ratio(&mut cx.tree, ratio, Some(leaf));
        return compose::sized_box(&mut cx.tree, w, None, Some(boxed));
    }
    reserved::painted_sized(cx, n, w, h, LeafRule::Biggest)
}
pub fn build_media(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let path = ws::text(p, n.kind, "path");
    let file = path.to_lowercase().split('?').next().unwrap_or("").to_string();
    if [".mp4", ".mov", ".webm", ".m3u8"].iter().any(|e| file.ends_with(e)) {
        return build_video(cx, n);
    }
    let written = if path.trim().is_empty() { media_sample(p) } else { path.trim().to_string() };
    let (w, h) = crate::render::layout::reserved::dims(cx, p);
    let fit_name = crate::export::codegen::fit_dart(&ws::text(p, n.kind, "fit"));
    use crate::core::model::ImageFit as Fit;
    let fit = [Fit::Cover, Fit::Contain, Fit::Fill, Fit::FitWidth, Fit::FitHeight, Fit::None, Fit::ScaleDown].into_iter().find(|f| f.dart() == fit_name).unwrap_or(Fit::Cover);
    crate::render::layout::reserved::image(cx, &written, w, h, fit, ws::num(p, n.kind, "radius") as f64)
}
