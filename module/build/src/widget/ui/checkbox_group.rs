pub(crate) use crate::widget::checkbox_group::*;
use crate::export::codegen::Gen;
use crate::core::model::{Kind, Node, VarType};
use crate::editor::tone::ff;
use egui::Ui;
use super::options;
use super::panel::{Editor, PanelCtx, Row, Section};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::CheckboxGroup, panel: &PANEL, sections: &SECTIONS, build: Some(build) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static SECTIONS: [Section; 7] = [
    Section::Titled("Initially Selected", "initially selected add selected", &[Row::TitleBinding("Initially Selected", "initial", VarType::String), Row::Editor(Editor::Custom(initially_selected))]),
    Section::Untitled("Disable", &[Row::Editor(Editor::Custom(disable))]),
    Section::Untitled("item padding", &[Row::Editor(Editor::Custom(item_padding))]),
    Section::Titled("Checkbox Style", "checked color check border color check color border radius", &[Row::Editor(Editor::Custom(checkbox_style))]),
    Section::Titled("Label Style", "label padding", &[Row::Editor(Editor::Custom(label_style))]),
    Section::Titled("Checked Label Text Style", "checked text style font", &[Row::Editor(Editor::Custom(checked_style))]),
    Section::Titled("Unchecked Label Text Style", "unchecked text style font", &[Row::Editor(Editor::Custom(unchecked_style))]),
];
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    if options::options_from_variable(ui, ctx) { return; }
    let id = ctx.id;
    super::fine::body(ui, |ui, lay| {
        let mut remove = None;
        for i in 0..ctx.props.options().len() {
            if super::form_b::option_row(ui, lay, ctx, i) { remove = Some(i); }
            lay.y += 4.0;
        }
        if let Some(i) = remove { ctx.props.options_mut().remove(i); }
        if super::form_b::link(ui, lay.x + 8.0, lay.y + 1.0, egui::Id::new(("cbg-add-option", id)), &ff("Add Option")) { options::add_option(ctx.props); }
        lay.next(22.0);
    });
}
fn initially_selected(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::form_b as b;
    let id = ctx.id;
    super::fine::body(ui, |ui, lay| {
        lay.y += 4.0;
        let mut picked: Vec<String> = ctx.props.spec.get("initial").map(|s| s.split('\n').filter(|s| !s.is_empty()).map(String::from).collect()).unwrap_or_default();
        let before = picked.clone();
        let options = ctx.props.options().clone();
        let labels: Vec<&str> = options.iter().map(String::as_str).collect();
        let mut drop = None;
        for (i, value) in picked.iter_mut().enumerate() {
            let r = egui::Rect::from_min_size(egui::pos2(lay.x, lay.y), egui::vec2(lay.w - 30.0, 32.0));
            let at = labels.iter().position(|o| *o == value.as_str()).unwrap_or(0);
            if let Some(k) = b::list(ui, egui::Id::new(("cbg-initial", id, i)), r, &labels, at) { *value = labels[k].to_string(); }
            if b::x_button(ui, egui::pos2(lay.x + lay.w - 12.0, r.center().y), egui::Id::new(("cbg-initial-x", id, i))) { drop = Some(i); }
            lay.next(32.0);
        }
        if let Some(i) = drop { picked.remove(i); }
        if b::link(ui, lay.x + 8.0, lay.y, egui::Id::new(("cbg-add-selected", id)), &ff("Add Selected")) {
            if let Some(first) = options.iter().find(|o| !picked.contains(o)) { picked.push(first.clone()); }
        }
        if picked != before { ctx.props.spec.insert("initial".into(), picked.join("\n")); }
        lay.next(22.0);
    });
}
fn disable(ui: &mut Ui, ctx: &mut PanelCtx) {
    let k = Kind::CheckboxGroup;
    let mut on = crate::editor::property::widget_specs::on(ctx.props, k, "disabled");
    let before = on;
    super::form_b::switch_section(ui, ctx, &ff("Disable"), "disabled", &mut on, |_, _, _| 0.0);
    if on != before { ctx.props.spec.insert("disabled".into(), on.to_string()); }
}
fn item_padding(ui: &mut Ui, ctx: &mut PanelCtx) {
    let mut pad = crate::editor::property::widget_specs::pad(ctx.props, Kind::CheckboxGroup, "item_pad");
    super::form_b::untitled(ui, |ui, lay| {
        lay.y -= 12.0;
        if super::form_b::padding(ui, lay, ctx, &[ff("Item").as_str(), ff("Padding").as_str()], "cbg-item-padding", &mut pad) {
            ctx.props.spec.insert("item_pad".into(), pad.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(","));
        }
        lay.space(-9.0);
    });
}
fn checkbox_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::form_b as b;
    use crate::editor::property::widget_specs as ws;
    let k = Kind::CheckboxGroup;
    super::fine::body(ui, |ui, lay| {
        let r = lay.x + super::fine::HALF;
        for (x, label, key) in [(lay.x, "Checked Color", "checked"), (r, "Check Border Color", "border")] {
            let mut c = ws::color(ctx.props, k, key);
            if b::color(ui, lay, ctx, x, &ff(label), Some((key, VarType::Color)), &mut c) { ctx.props.spec.insert(key.into(), ws::encode_color(&c)); }
        }
        lay.next(super::fine::ROW);
        let mut c = ws::color(ctx.props, k, "check");
        if b::color(ui, lay, ctx, lay.x, &ff("Check Color"), Some(("check", VarType::Color)), &mut c) { ctx.props.spec.insert("check".into(), ws::encode_color(&c)); }
        lay.next(super::fine::ROW);
        b::radius_spec(ui, lay, ctx, "radius");
        lay.space(-3.0);
    });
}
fn label_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    let mut pad = crate::editor::property::widget_specs::pad(ctx.props, Kind::CheckboxGroup, "label_pad");
    super::fine::body(ui, |ui, lay| {
        if super::form_b::padding(ui, lay, ctx, &[ff("Label").as_str(), ff("Padding").as_str()], "cbg-label-padding", &mut pad) {
            ctx.props.spec.insert("label_pad".into(), pad.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(","));
        }
        lay.space(-14.0);
    });
}
fn checked_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    ui.push_id("checked", |ui| super::fine::body(ui, |ui, lay| { super::fine::text_block(ui, lay, ctx, super::fine::TextBlock { styling: false, color: "Primary Text" }); lay.space(-14.0); }));
}
fn unchecked_style(ui: &mut Ui, ctx: &mut PanelCtx) {
    let before = crate::editor::property::widget_specs::spec_style(ctx.props, Kind::CheckboxGroup, "unchecked");
    let mut tmp = before.clone();
    let mut bindings = tmp.bindings.clone();
    super::form_b::apart(ui, ctx, 2, &mut tmp, &mut bindings, |ui, ctx| {
        super::fine::body(ui, |ui, lay| { super::fine::text_block(ui, lay, ctx, super::fine::TextBlock { styling: false, color: "Primary Text" }); lay.space(-14.0); });
    });
    let keys = crate::editor::property::widget_specs::prefixed("unchecked");
    for (plain, prefixed) in [("font_size", keys.size), ("color", keys.color), ("line_height", keys.line_height), ("letter_spacing", keys.letter_spacing)] {
        match bindings.get(plain) { Some(b) => { ctx.bindings.insert(prefixed.into(), b.clone()); } None => { ctx.bindings.remove(prefixed); } }
    }
    crate::editor::property::form_kit::store_spec_style(ctx.props, "unchecked", &before, &tmp);
}
fn ticked(rt: Option<&crate::render::RtVal>, initial: &[String], options: &[String], i: usize) -> bool {
    match rt {
        Some(v) if !v.multi.is_empty() => v.multi.contains(&i),
        _ => options.get(i).is_some_and(|o| initial.iter().any(|s| s.trim() == o.trim())),
    }
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::forms::{self as f, Dart};
    use crate::render::layout::geom::Edges;
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let options = d.get("options").and_then(|v| f::dart_texts(cx, v)).unwrap_or_else(|| n.props.options().clone());
    let initial = d.get("initiallySelected").and_then(|v| f::dart_texts(cx, v)).unwrap_or_default();
    let item_padding = d.get("itemPadding").and_then(f::dart_edges).unwrap_or(Edges::ZERO);
    let label_padding = d.get("labelPadding").and_then(f::dart_edges).unwrap_or(Edges::ZERO);
    let size = f::toggle_size(false, true);
    let editor_first = !cx.preview() && initial.is_empty();
    let mut items = Vec::new();
    for (i, o) in options.iter().enumerate() {
        let on = ticked(f::rt_val(cx, n), &initial, &options, i) || (editor_first && i == 0);
        let style = if on || d.get("uncheckedTextStyle").is_none() { d.get("textStyle") } else { d.get("uncheckedTextStyle") };
        let check = f::painted_leaf(cx, n, size, i.min(254) as u8, "Checkbox");
        let label = f::dart_text(cx, style.unwrap_or(""), o, crate::render::layout::style::BODY_MEDIUM);
        let label = compose::padding(&mut cx.tree, label_padding, Some(label));
        let row = f::row_min(cx, &[check, label]);
        cx.part(n.id, row);
        items.push(compose::padding(&mut cx.tree, item_padding, Some(row)));
    }
    let column = f::column_min(cx, &items);
    let start = compose::align_factors(&mut cx.tree, crate::render::layout::geom::Alignment::CENTER_LEFT, None, Some(1.0), Some(column));
    compose::sized_box(&mut cx.tree, Some(f64::INFINITY), None, Some(start))
}
pub fn paint(r: &crate::render::Renderer, n: &Node, part: u8, rect: egui::Rect) {
    use crate::editor::property::widget_specs as ws;
    use egui::{Align2, CornerRadius, FontId, Stroke, StrokeKind, Vec2};
    let p = &n.props;
    let k = Kind::CheckboxGroup;
    let s = r.s;
    let initial: Vec<String> = ws::text(p, k, "initial").lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    let on = ticked(r.rt(n.id), &initial, p.options(), part as usize) || (!r.preview && initial.is_empty() && part == 0);
    let dim = if ws::on(p, k, "disabled") { 0.45 } else { 1.0 };
    let cr = CornerRadius::same((ws::num(p, k, "radius") * s).clamp(0.0, 255.0) as u8);
    let b = egui::Rect::from_center_size(rect.center(), Vec2::splat(18.0 * s));
    if on {
        r.painter.rect_filled(b, cr, r.sc(p, k, "checked").gamma_multiply(dim));
        r.painter.text(b.center(), Align2::CENTER_CENTER, "✔", FontId::proportional(13.0 * s), r.sc(p, k, "check").gamma_multiply(dim));
    } else {
        r.painter.rect_stroke(b, cr, Stroke::new(2.0 * s, r.sc(p, k, "border").gamma_multiply(dim)), StrokeKind::Inside);
    }
}
#[cfg(test)]
mod parity_tests {
    use crate::core::model::{Kind, Node, Project};

    #[test]
    fn the_unchecked_style_is_a_whole_style() {
        let mut p = Project::blank("Group");
        p.app_state.push(crate::core::model::Variable::new("locked", crate::core::model::VarType::Boolean, "false"));
        let mut n = Node::new(Kind::CheckboxGroup);
        let before = crate::editor::property::widget_specs::spec_style(&n.props, Kind::CheckboxGroup, "unchecked");
        let mut after = before.clone();
        after.button_mut().font_weight = 700;
        *after.italic_mut() = true;
        *after.color_mut() = crate::core::model::ColorRef::theme("Secondary Text");
        crate::editor::property::form_kit::store_spec_style(&mut n.props, "unchecked", &before, &after);
        n.props.spec.insert("disabled".into(), "true".into());
        n.props.bindings.insert("disabled".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "locked", "ty": "Boolean" })).unwrap());
        p.pages[0].root.children = vec![n];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("uncheckedTextStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText, fontWeight: FontWeight.w700, fontStyle: FontStyle.italic)"), "{code}");
        assert!(!code.contains("disabled: true") && code.contains("disabled: "), "{code}");
    }
}
