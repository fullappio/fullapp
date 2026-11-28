use crate::studio::LUCIDE_TRASH;
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::export::codegen::app_text_selection;
use crate::core::model::{Kind, Node, TextAlignment, VarType};
use crate::editor::property::section;
use egui::{Color32, Ui, vec2};
use super::panel::{Editor, PanelCtx, Row, Section};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::RichText, panel: &PANEL, sections: &[], build: Some(build) };
pub(crate) static SPAN: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::RichTextSpan, panel: &SPAN_PANEL, sections: &SPAN_SECTIONS, build: None };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(rich_rows))];
fn rich_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::text_rows::{self as tr, Rows};
    let top = ui.cursor().top();
    let (x, w) = (ui.max_rect().left(), ui.available_width());
    let t = top + 27.0;
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::pos2(x, top), vec2(w, 2000.0))));
    let unset = ctx.props.style().is_empty();
    let mut q = ctx.props.clone();
    if unset { *q.style_mut() = "Body Medium".into(); }
    let rows = Rows { styling: false, align: true, max_lines: true, shadows: false, overflow: false, color: "Primary Text",
        keys: [Some("font_size"), Some("text_color"), Some("line_height"), Some("letter_spacing"), Some("max_lines")] };
    let bottom = tr::draw(&mut child, x, w, t, ctx.id, 0, &mut q, ctx.theme, ctx.bindings, ctx.choices, rows);
    if unset && q.style() == "Body Medium" { q.style_mut().clear(); }
    if q != *ctx.props { *ctx.props = q; }
    ui.allocate_exact_size(vec2(w, bottom - 1.0 - top), egui::Sense::hover());
}
static SPAN_PANEL: [Row; 0] = [];
static SPAN_SECTIONS: [Section; 0] = [];
pub fn spans_editor(editor: &mut crate::editor::Editor, ui: &mut Ui) {
    use crate::editor::property::text_panel as tp;
    let Some(rich) = editor.selected_node() else { return };
    let rich_id = rich.id;
    let spans: Vec<u64> = rich.children.iter().filter(|c| c.kind == Kind::RichTextSpan).map(|c| c.id).collect();
    let q = editor.prop_query.clone();
    let choices = crate::editor::property::inspector::scoped_choices(editor);
    let mut select = None;
    let mut delete = None;
    let mut add = false;
    let mut moved: Option<(u64, u64)> = None;
    let terms = "text span spans add textspan";
    section(ui, &q, &ff("Rich Text Content"), terms, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let top = ui.cursor().top();
        let (x, w) = (ui.max_rect().left(), ui.available_width());
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::pos2(x, top), vec2(w, 20000.0))));
        let height = { let ui = &mut child;
        let (text_color, muted) = (color(ui, Role::Text), color(ui, Role::TextMuted));
        let fx = x + 32.0;
        let field_w = 191.0;
        let mut cap = top + 7.0;
        for (i, span_id) in spans.iter().enumerate() {
            let Some(mut span_part) = editor.find_widget_mut(*span_id) else { continue };
            let span = &mut *span_part;
            let name = t!("build-panel-rich-text-span", number = (i + 1).to_string());
            let l = tp::label(ui, fx, cap - 3.0, &name);
            let mut bindings = span.props.bindings.clone();
            tp::variable(ui, l, &name, *span_id, "text", VarType::String, &mut bindings, &choices);
            if bindings != span.props.bindings { span.props.bindings = bindings.clone(); }
            let field_top = cap + 18.0;
            let wrap = field_w - 42.0;
            let galley = ui.painter().layout(span.props.text().clone(), egui::FontId::proportional(13.0), text_color, wrap);
            let lines = galley.rows.len().max(1) as f32;
            let h = (16.0 * lines + 8.0).max(32.0);
            let field = egui::Rect::from_min_size(egui::pos2(fx, field_top), vec2(field_w, h));
            if !tp::bound_chip(ui, field, (*span_id, "text"), &mut bindings, "text") {
                let edit_id = egui::Id::new(("rich-span-text", *span_id));
                let focused = ui.memory(|m| m.has_focus(edit_id));
                tp::frame(ui, field, Color32::TRANSPARENT, focused);
                let inner = egui::Rect::from_min_max(egui::pos2(field.left() + 10.0, field.top() + if lines > 1.0 { 4.0 } else { 8.0 }), egui::pos2(field.left() + 10.0 + wrap, field.bottom() - 4.0));
                let mut text = span.props.text().clone();
                ui.put(inner, egui::TextEdit::multiline(&mut text).id(edit_id).frame(false).font(egui::FontId::proportional(13.0)).text_color(text_color)
                    .margin(egui::Margin::ZERO).desired_rows(1).desired_width(wrap).hint_text(t!("build-panel-rich-text-type-something")));
                if text != *span.props.text() { *span.props.text_mut() = text.replace(['\n', '\r'], ""); }
                let clear = egui::Rect::from_center_size(egui::pos2(field.right() - 17.0, field.center().y), vec2(20.0, 20.0));
                let cr = ui.interact(clear, egui::Id::new(("rich-span-clear", *span_id)), egui::Sense::click());
                ui.painter().text(clear.center(), egui::Align2::CENTER_CENTER, fullapp_ui::control::icon::X.to_string(), fullapp_ui::control::lucide(14.0), if cr.hovered() { text_color } else { muted });
                if cr.clicked() { span.props.text_mut().clear(); }
            }
            let row_y = field_top + 14.0;
            let handle = egui::Rect::from_center_size(egui::pos2(x + 12.5, row_y), vec2(16.0, 22.0));
            let drag = ui.interact(handle, egui::Id::new(("rich-span-drag", *span_id)), egui::Sense::drag()).on_hover_cursor(egui::CursorIcon::Grab);
            if drag.drag_started() { egui::DragAndDrop::set_payload(ui.ctx(), *span_id); }
            for (dx, dy) in [(-3.0, -5.5), (3.0, -5.5), (-3.0, 0.0), (3.0, 0.0), (-3.0, 5.5), (3.0, 5.5)] {
                ui.painter().circle_filled(handle.center() + vec2(dx, dy), 1.7, muted);
            }
            let row_rect = egui::Rect::from_min_max(egui::pos2(x, field_top), egui::pos2(x + w, field_top + h));
            if let Some(source) = ui.interact(row_rect, egui::Id::new(("rich-span-row", *span_id)), egui::Sense::hover()).dnd_release_payload::<u64>() {
                moved = Some((*source, *span_id));
            }
            let a = egui::Rect::from_center_size(egui::pos2(x + 241.5, row_y), vec2(22.0, 22.0));
            let ar = ui.interact(a, egui::Id::new(("rich-span-style", *span_id)), egui::Sense::click());
            ui.painter().text(a.center(), egui::Align2::CENTER_CENTER, '\u{e64a}'.to_string(), egui::FontId::new(18.0, egui::FontFamily::Name("material".into())), text_color);
            if ar.clicked() { select = Some(*span_id); }
            let t = egui::Rect::from_center_size(egui::pos2(x + 268.0, row_y), vec2(22.0, 22.0));
            let trash = ui.interact(t, egui::Id::new(("rich-span-delete", *span_id)), egui::Sense::click());
            ui.painter().text(t.center(), egui::Align2::CENTER_CENTER, LUCIDE_TRASH.to_string(), fullapp_ui::control::lucide(16.0), color(ui, Role::BuildPanelRichTextTrash));
            if trash.clicked() { delete = Some(*span_id); }
            cap = field.bottom() + 9.0;
        }
        let add_cap = cap + 12.0;
        let g = ui.painter().text(egui::pos2(fx, add_cap - 3.0), egui::Align2::LEFT_TOP, ff("Add TextSpan"), fullapp_ui::control::semibold(13.0), color(ui, Role::BuildPanelWarm));
        if ui.interact(g.expand(3.0), egui::Id::new(("rich-add-span", rich_id)), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { add = true; }
        add_cap + 28.0 - top };
        ui.allocate_exact_size(vec2(w, height), egui::Sense::hover());
    });
    if let Some(rich) = editor.selected_node_mut().as_deref_mut() {
        if let Some((from, to)) = moved {
            if let (Some(a), Some(b)) = (rich.children.iter().position(|c| c.id == from), rich.children.iter().position(|c| c.id == to)) {
                let span = rich.children.remove(a);
                rich.children.insert(b, span);
            }
        }
        if let Some(id) = delete {
            rich.children.retain(|c| c.id != id);
        }
    }
    if add {
        let mut span = Node::new(Kind::RichTextSpan);
        crate::editor::theme::apply_widget_defaults(&editor.project, &mut span);
        let at = editor.selected_node().map(|n| n.children.len()).unwrap_or(0);
        editor.insert_node(span, Some((rich_id, at)));
        editor.selected = Some(rich_id);
    }
    if let Some(id) = select {
        editor.selected = Some(id);
        ui.data_mut(|d| d.insert_temp(egui::Id::new("rich-span-focus"), id));
    }
}
pub fn span_panel(editor: &mut crate::editor::Editor, ui: &mut Ui) {
    use crate::editor::property::text_panel as tp;
    let parent = editor.selected.and_then(|id| editor.root().and_then(|r| r.parent_of(id))).map(|(p, _)| p);
    let theme = editor.project.theme.clone();
    let q = editor.prop_query.clone();
    let mut choices = crate::editor::property::inspector::scoped_choices(editor);
    if editor.page().is_none() {
        crate::editor::data::variable_sources::extend_widget_choices(editor.root(), &mut choices);
    }
    ui.spacing_mut().item_spacing.y = 0.0;
    let top = ui.cursor().top();
    let (x, w) = (ui.max_rect().left(), ui.available_width());
    let mut back = false;
    {
        let row = egui::Rect::from_min_size(egui::pos2(x, top + 9.0), vec2(w, 24.0));
        ui.allocate_exact_size(vec2(w, 41.0), egui::Sense::hover());
        let text_color = color(ui, Role::Text);
        let arrow = ui.painter().text(egui::pos2(x + 9.0, row.center().y), egui::Align2::CENTER_CENTER, '\u{e048}'.to_string(), fullapp_ui::control::lucide(16.0), text_color);
        let label = ui.painter().text(egui::pos2(x + 24.0, row.center().y), egui::Align2::LEFT_CENTER, t!("build-panel-rich-text-back"), fullapp_ui::control::semibold(13.0), text_color);
        if parent.is_some() && ui.interact(arrow.union(label).expand(4.0), egui::Id::new("rich-span-back"), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { back = true; }
        crate::editor::property::section_rule(ui);
    }
    if back { editor.selected = parent; return; }
    let focus = ui.data_mut(|d| d.remove_temp::<u64>(egui::Id::new("rich-span-focus")));
    let Some(mut n_part) = editor.selected_node_mut() else { return };
    let n = &mut *n_part;
    let id = n.id;
    let mut bindings = n.props.bindings.clone();
    {
        let (r, _) = ui.allocate_exact_size(vec2(w, 75.0), egui::Sense::hover());
        let l = tp::label(ui, x, r.top() + 11.0, &ff("TextSpan"));
        tp::variable(ui, l, "TextSpan", id, "text", VarType::String, &mut bindings, &choices);
        let field = egui::Rect::from_min_size(egui::pos2(x, r.top() + 33.0), vec2(w, 32.0));
        if !tp::bound_chip(ui, field, (id, "text"), &mut bindings, "text") {
            let edit_id = egui::Id::new(("rich-span-field", id));
            if focus == Some(id) { ui.memory_mut(|m| m.request_focus(edit_id)); }
            let mut text = n.props.text().clone();
            if tp::line(ui, field, edit_id, &mut text, &t!("build-panel-rich-text-type-something")).changed() { *n.props.text_mut() = text; }
        }
        let gap = field.bottom() + 11.0 - ui.cursor().top();
        ui.add_space(gap);
        crate::editor::property::section_rule(ui);
    }
    let mut sp = n.props.clone();
    if sp.bold() { *sp.bold_mut() = false; sp.button_mut().font_weight = 700; }
    if sp.style().is_empty() { *sp.style_mut() = "Body Medium".into(); }
    crate::editor::property::section(ui, &q, &ff("Text Style"), "text style font color size bold italic underline", |ui| {
        use super::text_rows::{self as tr, Rows};
        ui.spacing_mut().item_spacing.y = 0.0;
        let top = ui.cursor().top();
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::pos2(x, top), vec2(w, 2000.0))));
        let rows = Rows { styling: true, align: false, max_lines: false, shadows: false, overflow: false, color: "Primary Text",
            keys: [Some("font_size"), Some("color"), Some("line_height"), Some("letter_spacing"), None] };
        let bottom = tr::draw(&mut child, x, w, top + 25.0, id, 0, &mut sp, &theme, &mut bindings, &choices, rows);
        ui.allocate_exact_size(vec2(w, bottom + 11.0 - top), egui::Sense::hover());
    });
    let weight = sp.button().font_weight;
    let (bold, weight) = if weight == 700 { (true, if n.props.bold() { n.props.button().font_weight } else { 0 }) } else { (false, weight) };
    *sp.bold_mut() = bold;
    sp.button_mut().font_weight = weight;
    if n.props.style().is_empty() && sp.style() == "Body Medium" { sp.style_mut().clear(); }
    sp.bindings = bindings;
    if sp != n.props { n.props = sp; }
    crate::editor::property::section(ui, &q, &ff("Additional Flutter Properties"), "additional flutter properties", |ui| { let _ = ui; });
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::prim::{ParagraphBox, TextOverflow, TextWidthBasis};
    use crate::render::layout::style::{span_in, NOTHING};
    use crate::render::layout::text::{ParagraphSpec, TextAlign};
    let p = &n.props;
    let b = p.button();
    let parent_letter_spacing = (b.letter_spacing != 0.0).then_some(b.letter_spacing as f64);
    let parent_height = (b.line_height > 0.0).then_some(b.line_height as f64);
    let spans = n.children.iter().filter(|c| c.kind == Kind::RichTextSpan).map(|c| {
        let c = cx.resolved(c);
        let sp = &c.props;
        let text = crate::render::resolve_text(cx.project, cx.rt, sp.text());
        let mut span = span_in(cx, sp, sp.style(), text, NOTHING);
        span.font_weight = if sp.bold() { 700 } else if sp.button().font_weight != 0 && sp.button().font_weight != 400 { sp.button().font_weight }
            else if sp.spec.contains_key("weight_regular") { 400 } else if cx.project.theme.style(sp.style()).bold { 600 } else { 400 };
        span.gradient = None;
        span.letter_spacing = span.letter_spacing.or(parent_letter_spacing);
        span.height = span.height.or(parent_height);
        span
    }).collect();
    let mut spec = ParagraphSpec::new(spans);
    spec.text_scale = cx.media.text_scale;
    spec.align = match p.text_align() {
        TextAlignment::Start => TextAlign::Start,
        TextAlignment::Center => TextAlign::Center,
        TextAlignment::End => TextAlign::End,
        TextAlignment::Justify => TextAlign::Justify,
    };
    spec.max_lines = (p.max_lines() > 0).then_some(p.max_lines() as u32);
    let mut out = compose::paragraph(&mut cx.tree, ParagraphBox::new(cx.text, spec, true, TextOverflow::Clip, TextWidthBasis::Parent));
    if app_text_selection(cx.project) {
        out = compose::proxy(&mut cx.tree, crate::render::layout::tree::Paint::None, Some(out), "MouseRegion");
    }
    out
}
