pub(crate) use crate::widget::google_map::*;
use crate::core::model::{Kind, Node, VarType};
use crate::editor::property::widget_specs::R;
use egui::{RichText, Ui};
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::GoogleMap, panel: &PANEL, sections: &[], build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(rows))];
fn rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as fr;
    let mut f = fr::Form::begin(ui);
    let mut from = 0;
    for (at, row) in ROWS.iter().enumerate() {
        if !matches!(row.key, "marker_image" | "marker_document" | "marker_documents") { continue; }
        fr::rows_in(ui, ctx, &mut f, &ROWS[from..at]);
        from = at + 1;
        if !crate::editor::property::widget_specs::visible(ctx.props, ctx.kind, row) { continue; }
        let cap = f.line();
        fr::label(ui, f.x, cap, &crate::editor::tone::ff(row.label), fullapp_theme::color(ui, fullapp_theme::Role::FormTextMuted));
        let cell = f.full(cap + 19.0);
        if row.key == "marker_image" { marker_image(ui, ctx, cell); } else { document_box(ui, ctx, row, cell); }
    }
    fr::rows_in(ui, ctx, &mut f, &ROWS[from..]);
    f.finish(ui);
}
fn document_choice(c: &crate::core::bindings::Choice, list: bool) -> bool {
    use crate::core::bindings::Source;
    match c.binding.source {
        Source::BackendQuery => c.is_list == list,
        Source::DynamicItem => !list && !c.binding.name.contains('.') && c.ty == VarType::DataType,
        _ => c.ty == VarType::Document && c.is_list == list,
    }
}
fn document_box(ui: &mut Ui, ctx: &mut PanelCtx, row: &R, rect: egui::Rect) {
    use egui::{vec2, Align2, FontId, Sense, Stroke, StrokeKind};
    use crate::editor::tone::ff;
    use fullapp_i18n::t;
    use fullapp_theme::{color, Role};
    let key = row.key;
    let list = key == "marker_documents";
    let bound = ctx.bindings.get(key).cloned();
    let response = ui.interact(rect, egui::Id::new(("marker-document", ctx.id, key)), Sense::click());
    let edge = color(ui, if response.hovered() { Role::FieldEdgeHover } else { Role::BuildPanelVariableEdge });
    ui.painter().rect_stroke(rect, 8, Stroke::new(1.0, edge), StrokeKind::Inside);
    let (text, tint) = match &bound {
        Some(b) => {
            let name = ctx.choices.iter().find(|c| c.binding.source == b.source && c.binding.name == b.name && c.binding.page == b.page)
                .map(|c| c.label.clone()).unwrap_or_else(|| b.name.clone());
            (format!("{} · {name}", ff(b.source.label())), color(ui, Role::AccentHover))
        }
        None => (ff("Unset"), color(ui, Role::BuildPanelUnset)),
    };
    ui.painter().text(rect.left_center() + vec2(11.0, -1.0), Align2::LEFT_CENTER, &text, FontId::proportional(13.0), tint);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{}: {text}", ff(row.label))));
    if bound.is_some() {
        let x = egui::Rect::from_center_size(rect.right_center() - vec2(16.0, 0.0), vec2(20.0, 20.0));
        let remove = ui.interact(x, egui::Id::new(("marker-document-remove", ctx.id, key)), Sense::click());
        ui.painter().text(x.center(), Align2::CENTER_CENTER, "×", FontId::proportional(15.0), color(ui, Role::TextMuted));
        if remove.on_hover_text(t!("build-panel-google-map-remove-variable")).clicked() { ctx.bindings.remove(key); return; }
    }
    egui::Popup::menu(&response).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        let documents: Vec<&crate::core::bindings::Choice> = ctx.choices.iter().filter(|c| c.available && document_choice(c, list)).collect();
        if documents.is_empty() {
            let tint = color(ui, Role::TextMuted);
            ui.label(RichText::new(if list { t!("build-panel-google-map-no-documents") } else { t!("build-panel-google-map-no-document") }).color(tint).size(12.0));
        }
        for c in documents {
            if ui.button(format!("{} · {}", ff(c.binding.source.label()), c.label)).clicked() {
                let mut b = c.binding.clone();
                b.ty = Some(VarType::Document);
                ctx.bindings.insert(key.into(), b);
                ui.close();
            }
        }
    });
}
fn marker_image(ui: &mut Ui, ctx: &mut PanelCtx, rect: egui::Rect) {
    let images: Vec<String> = ctx.assets.iter().filter(|a| crate::render::media::asset_kind(a) == crate::render::media::AssetKind::Image).cloned().collect();
    let p = &mut *ctx.props;
    let current = crate::editor::property::widget_specs::text(p, Kind::GoogleMap, "marker_image");
    let mut names = vec![crate::editor::tone::ff("None")];
    names.extend(images.iter().map(|a| crate::render::media::name(a)));
    let options: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let at = images.iter().position(|a| *a == current).map_or(0, |i| i + 1);
    if let Some(i) = super::ff_rows::dropdown(ui, egui::Id::new(("marker-image", ctx.id)), rect, &options, at) {
        if i == 0 { p.spec.remove("marker_image"); } else { p.spec.insert("marker_image".into(), images[i - 1].clone()); }
    }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::{prim::LeafRule, reserved};
    let (w, h) = reserved::dims(cx, &n.props);
    reserved::painted_sized(cx, n, w, h, LeafRule::Biggest)
}
