pub(crate) use crate::widget::list_view::*;
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::core::model::{DragHandle, Node};
use crate::editor::property::{dropdown, field_choice, optional_box, switch_line};
use egui::{RichText, Ui};
use super::panel::{Editor, PanelCtx, Row, Section};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::ListView, panel: &PANEL, sections: &[], build: Some(lower) };

pub fn physics_choice(ui: &mut Ui, salt: &'static str, id: u64, fields: &mut crate::widget::field::FieldsMut<'_>) {
    field_choice(ui, (salt, id), fields, "physics", &ff("Scroll Physics"), "Default", &PHYSICS);
}
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::editor::property::layout_props::list_view))];
pub static EMPTY: [Section; 1] = [Section::Titled("Empty List Widget", "empty list widget component image", &[Row::Editor(Editor::Custom(empty_list_widget))])];
fn empty_list_widget(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, components) = (ctx.id, ctx.components);
    let lv = ctx.props.list_view_mut();
    switch_line(ui, &ff("Show Empty List Widget"), false, &mut lv.show_empty);
    if !lv.show_empty {
        return;
    }
    let image = lv.empty_kind == "Image";
    ui.label(RichText::new(ff("Widget Type")).color(color(ui, Role::TextMuted)).size(12.5));
    let kind_shown = ff(if image { "Image" } else { "Component" });
    dropdown(ui, &kind_shown, |ui| {
        for kind in ["Image", "Component"] { if ui.selectable_label((kind == "Image") == image, ff(kind)).clicked() { lv.empty_kind = kind.into(); ui.close(); } }
    });
    switch_line(ui, &ff("View in UI Builder"), false, &mut lv.empty_view_in_builder);
    if image {
        ui.label(RichText::new(ff("Image Path")).color(color(ui, Role::TextMuted)).size(12.5));
        ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut lv.empty_image).hint_text(t!("build-panel-list-view-image-hint")).vertical_align(egui::Align::Center));
    } else {
        ui.label(RichText::new(ff("Select Component")).color(color(ui, Role::TextMuted)).size(12.5));
        let current = component_name(components, lv.empty_component);
        dropdown(ui, &current, |ui| {
            for (cid, name) in components { if ui.selectable_value(&mut lv.empty_component, *cid, name).clicked() { ui.close(); } }
        });
    }
    ui.columns(2, |cols| {
        let muted = color(&cols[0], Role::TextMuted);
        cols[0].label(RichText::new(ff("Width")).color(muted).size(12.5));
        optional_box(&mut cols[0], ("empty-width", id), &mut lv.empty_width);
        cols[1].label(RichText::new(ff("Height")).color(muted).size(12.5));
        optional_box(&mut cols[1], ("empty-height", id), &mut lv.empty_height);
    });
    let center = if image { "Center Image" } else { "Center Component" };
    switch_line(ui, &ff(center), false, &mut lv.empty_center);
}
pub fn lower(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::geom::{Axis, Edges};
    use crate::render::layout::prim::{ScrollOffset, ViewportSpec};
    use crate::render::layout::tree::Positioned;
    let p = &n.props;
    let lv = p.list_view();
    let horizontal = crate::core::model::list_horizontal(n);
    let axis = if horizontal { Axis::Horizontal } else { Axis::Vertical };
    let component_separator = crate::core::model::list_separator_component(cx.project, n).map(|c| c.id);
    let padding = if lv.apply_to_start_end && component_separator.is_none() {
        let v = p.spacing().max(0.0) as f64;
        if horizontal { Edges::symmetric(v, 0.0) } else { Edges::symmetric(0.0, v) }
    } else {
        let (start, end) = (lv.start_spacing.unwrap_or(0.0) as f64, lv.end_spacing.unwrap_or(0.0) as f64);
        if horizontal { Edges::ltrb(start, 0.0, end, 0.0) } else { Edges::ltrb(0.0, start, 0.0, end) }
    };
    let reorderable = lv.reorderable && n.inspector.dynamic.is_some() && !crate::action::uses_positioned_list(cx.project, n);
    let kids = cx.children(n);
    let mut children = Vec::with_capacity(kids.len() * 2);
    for (i, k) in kids.into_iter().enumerate() {
        if i > 0 && !lv.reorderable {
            if let Some(component) = component_separator {
                let leaf = crate::render::layout::scrolling::component_leaf(cx, component);
                let (w, h) = (lv.separator_width.map(|v| v as f64), lv.separator_height.map(|v| v as f64));
                children.push(compose::sized_box(&mut cx.tree, w, h, Some(leaf)));
            } else if p.spacing() > 0.0 {
                let v = Some(p.spacing() as f64);
                children.push(if horizontal { compose::sized_box(&mut cx.tree, v, None, None) } else { compose::sized_box(&mut cx.tree, None, v, None) });
            }
        }
        let item = match lv.drag_handle {
            DragHandle::Custom if reorderable && cx.project.component(lv.drag_component).is_some() => {
                let handle = crate::render::layout::scrolling::component_leaf(cx, lv.drag_component);
                let align = compose::align(&mut cx.tree, crate::render::layout::geom::Alignment::CENTER_RIGHT, Some(handle));
                let fill = compose::positioned(&mut cx.tree, Positioned::FILL, align);
                compose::stack(&mut cx.tree, Default::default(), &[k, fill])
            }
            _ => k,
        };
        children.push(item);
    }
    let shrink_wrap = crate::render::layout::scrolling::field_on(n, "shrinkWrap", true);
    let offset = cx.scroll_offset(n.id).unwrap_or(if starts_at_end_as_plain_list(cx.project, n) { ScrollOffset::Fraction(1.0) } else { ScrollOffset::Pixels(0.0) });
    let spec = ViewportSpec { shrink_wrap, offset, ..ViewportSpec::list(axis, padding) };
    let b = compose::viewport(&mut cx.tree, spec, &children, if reorderable { "ReorderableListView" } else { "ListView" });
    cx.scrollable(n.id, b);
    b
}
