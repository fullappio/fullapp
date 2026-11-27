pub(crate) use crate::widget::list_view::*;
use crate::studio::MUTED;
use crate::core::model::{DragHandle, Node, SeparatorType, VarType};
use crate::editor::property::{dropdown, field_choice, field_switch, optional_box, optional_number, switch_line};
use egui::{RichText, Ui};
use super::panel::{Editor, PanelCtx, Row, Section};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::ListView, panel: &PANEL, sections: &[], build: Some(lower) };

pub fn physics_choice(ui: &mut Ui, salt: &'static str, id: u64, fields: &mut crate::widget::field::FieldsMut<'_>) {
    field_choice(ui, (salt, id), fields, "physics", "Scroll Physics", "Default", &PHYSICS);
}
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(crate::editor::property::layout_props::list_view))];
pub static EMPTY: [Section; 1] = [Section::Titled("Empty List Widget", "empty list widget component image", &[Row::Editor(Editor::Custom(empty_list_widget))])];
fn axis(ui: &mut Ui, ctx: &mut PanelCtx) {
    field_choice(ui, ("list-axis", ctx.id), &mut ctx.fields(), "scrollDirection", "Axis", "vertical", &[("vertical", "Vertical"), ("horizontal", "Horizontal")]);
}
fn separator(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (kind, id, choices, components) = (ctx.kind, ctx.id, ctx.choices, ctx.components);
    let bindings = &mut *ctx.bindings;
    let lv = ctx.props.list_view_mut();
    ui.label(RichText::new("List Separator Type").color(MUTED).size(12.5));
    let tip = if lv.reorderable { "Not supported for reorderable lists." } else { "Whether to separate items with fixed spacing or with a custom component." };
    ui.add_enabled_ui(!lv.reorderable, |ui| {
        dropdown(ui, lv.separator.label(), |ui| {
            for kind in SeparatorType::ALL {
                if ui.selectable_value(&mut lv.separator, kind, kind.label()).clicked() { ui.close(); }
            }
        });
    }).response.on_hover_text(tip).on_disabled_hover_text(tip);
    if lv.separator == SeparatorType::Component && !lv.reorderable {
        let current = component_name(components, lv.separator_component);
        crate::core::bindings::row(ui, "Component Name", kind, id, bindings, choices, |ui| {
            egui::ComboBox::from_id_salt(("separator-component", id)).selected_text(current).show_ui(ui, |ui| {
                for (cid, name) in components {
                    ui.selectable_value(&mut lv.separator_component, *cid, name);
                }
            }).response.on_hover_text("The component that will render as a separator between list items.");
        });
        crate::core::bindings::row_keyed(ui, "Width", id, "separator_width", VarType::Double, bindings, choices, |ui| optional_number(ui, &mut lv.separator_width, 0.0));
        crate::core::bindings::row_keyed(ui, "Height", id, "separator_height", VarType::Double, bindings, choices, |ui| optional_number(ui, &mut lv.separator_height, 0.0));
    }
}
fn scroll_fields(ui: &mut Ui, ctx: &mut PanelCtx) {
    field_switch(ui, &mut ctx.fields(), "shrinkWrap", "Shrink Wrap", true);
    field_switch(ui, &mut ctx.fields(), "primary", "Primary", false);
    field_switch(ui, &mut ctx.fields(), "reverse", "Reverse", false);
}
fn start_at_end_switch(ui: &mut Ui, ctx: &mut PanelCtx) {
    let start_help = "Opens the list already scrolled to the bottom, keeping the normal item order (first item at the top). Good for a log, a transaction history, or a leaderboard you want to land at the end of.\n\nIt moves the scroll position once, on load — later items do not scroll the list. For a chat, where new messages should push older ones up, use Reverse instead: it flips the order so the newest item sits at the bottom.";
    let start_tip = match ctx.index_host {
        Some(host) => format!("Unavailable: {} is scrolled by index, because of a Scroll To Index action on {host}. Aligning the last item exactly with the bottom of the screen needs the other kind of scrolling, and a list can only use one. Remove that to turn this on.\n\n{start_help}", ctx.name),
        None => start_help.to_string(),
    };
    let lv = ctx.props.list_view_mut();
    ui.add_enabled_ui(ctx.index_host.is_none(), |ui| switch_line(ui, "Start at End", false, &mut lv.start_at_end)).inner.on_hover_text(&start_tip).on_disabled_hover_text(&start_tip);
}
fn reordering(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (kind, id, choices, components, paginated) = (ctx.kind, ctx.id, ctx.choices, ctx.components, ctx.paginated);
    let bindings = &mut *ctx.bindings;
    let lv = ctx.props.list_view_mut();
    let reorder_tip = if paginated { "Cannot enable reordering when infinite scrolling is enabled." } else { "Whether to allow reordering of items in the list.\n\nNote: This will not automatically persist the order of items in the list, but instead lets you define an \"On Reorder\" action to make any necessary changes yourself.\n\nOn Web or Desktop this will add drag handles, but on mobile the reorder is triggered by long pressing an item." };
    ui.add_enabled_ui(!paginated || lv.reorderable, |ui| switch_line(ui, "Reorderable", false, &mut lv.reorderable)).inner.on_hover_text(reorder_tip).on_disabled_hover_text(reorder_tip);
    if !lv.reorderable {
        return;
    }
    crate::core::bindings::row(ui, "Drag Handle", kind, id, bindings, choices, |ui| {
        egui::ComboBox::from_id_salt(("drag-handle", id)).selected_text(lv.drag_handle.label()).show_ui(ui, |ui| {
            for handle in DragHandle::ALL {
                ui.selectable_value(&mut lv.drag_handle, handle, handle.label());
            }
        }).response.on_hover_text("Controls how items are grabbed for reordering.\n\nDefault: shows a drag handle icon on each item.\nEntire Item: dragging anywhere on the item starts a reorder.\nCustom: use a component as the drag handle.");
    });
    if lv.drag_handle == DragHandle::Custom {
        let current = component_name(components, lv.drag_component);
        crate::core::bindings::row(ui, "Component Name", kind, id, bindings, choices, |ui| {
            egui::ComboBox::from_id_salt(("drag-component", id)).selected_text(current).show_ui(ui, |ui| {
                for (cid, name) in components {
                    ui.selectable_value(&mut lv.drag_component, *cid, name);
                }
            }).response.on_hover_text("The component to use as the drag handle for reordering.");
        });
    }
}
fn empty_list_widget(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (id, components) = (ctx.id, ctx.components);
    let lv = ctx.props.list_view_mut();
    switch_line(ui, "Show Empty List Widget", false, &mut lv.show_empty);
    if !lv.show_empty {
        return;
    }
    let image = lv.empty_kind == "Image";
    ui.label(RichText::new("Widget Type").color(MUTED).size(12.5));
    dropdown(ui, if image { "Image" } else { "Component" }, |ui| {
        for kind in ["Image", "Component"] { if ui.selectable_label((kind == "Image") == image, kind).clicked() { lv.empty_kind = kind.into(); ui.close(); } }
    });
    switch_line(ui, "View in UI Builder", false, &mut lv.empty_view_in_builder);
    if image {
        ui.label(RichText::new("Image Path").color(MUTED).size(12.5));
        ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut lv.empty_image).hint_text("https://… or an asset").vertical_align(egui::Align::Center));
    } else {
        ui.label(RichText::new("Select Component").color(MUTED).size(12.5));
        let current = component_name(components, lv.empty_component);
        dropdown(ui, &current, |ui| {
            for (cid, name) in components { if ui.selectable_value(&mut lv.empty_component, *cid, name).clicked() { ui.close(); } }
        });
    }
    ui.columns(2, |cols| {
        cols[0].label(RichText::new("Width").color(MUTED).size(12.5));
        optional_box(&mut cols[0], ("empty-width", id), &mut lv.empty_width);
        cols[1].label(RichText::new("Height").color(MUTED).size(12.5));
        optional_box(&mut cols[1], ("empty-height", id), &mut lv.empty_height);
    });
    switch_line(ui, if image { "Center Image" } else { "Center Component" }, false, &mut lv.empty_center);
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
