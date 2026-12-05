use crate::core::bindings::{Binding, Choice, Source};
use crate::editor::property::column_props::label_at;
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::editor::property::inspector::{dynamic_name_error, DynamicChildren};
use crate::core::model::{Node, VarType};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use crate::editor::Editor;

const TITLE: f32 = 8.0;

fn bold(size: f32) -> FontId { FontId::new(size, crate::render::bold_family()) }

fn line_field(ui: &mut Ui, rect: Rect, id: Id, text: &mut String, hint: &str) -> egui::Response {
    let focused = ui.memory(|m| m.has_focus(id));
    ui.painter().rect(rect, CornerRadius::same(8), Color32::TRANSPARENT, Stroke::new(if focused { 1.5 } else { 1.0 }, if focused { color(ui, Role::BuildPanelFocus) } else { color(ui, Role::BuildPanelEdge) }), StrokeKind::Inside);
    let inner = Rect::from_min_max(pos2(rect.left() + 10.0, rect.top()), pos2(rect.right() - 8.0, rect.bottom() - 2.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
    child.add_sized(inner.size(), egui::TextEdit::singleline(text).id(id).frame(false).font(FontId::proportional(12.0)).text_color(color(ui, Role::FormText))
        .hint_text(egui::RichText::new(hint).color(color(ui, Role::FormTextMuted)).size(12.0)).vertical_align(egui::Align::Center).margin(vec2(0.0, 0.0)))
}

fn button(ui: &mut Ui, rect: Rect, id: Id, text: &str, ink: Color32, fill: Option<Color32>, edge: Color32, strong: bool) -> egui::Response {
    let response = ui.interact(rect, id, Sense::click());
    let fill = fill.map(|f| if response.hovered() { f.gamma_multiply(0.9) } else { f }).unwrap_or(if response.hovered() { color(ui, Role::BuildPropsButtonHover) } else { Color32::TRANSPARENT });
    ui.painter().rect(rect, CornerRadius::same(6), fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, if strong { bold(12.0) } else { FontId::proportional(12.0) }, ink);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, text));
    response
}

pub fn dynamic_children(ui: &mut Ui, node: &mut Node, choices: &[Choice]) {
    let draft_id = Id::new(("dynamic-draft", node.id));
    let max_id = Id::new(("dynamic_max_items", node.id));
    let name_id = Id::new(("dynamic_variable_name", node.id));
    let stored = node.inspector.dynamic.clone();
    let saved: Option<(Option<DynamicChildren>, DynamicChildren, String)> = ui.data(|d| d.get_temp(draft_id));
    let (mut draft, mut max_text) = match saved {
        Some((owner, draft, text)) if owner == stored => (draft, text),
        _ => { let d = stored.clone().unwrap_or_default(); let t = d.max_items_text(); (d, t) }
    };
    let x = ui.max_rect().left();
    let width = ui.available_width();
    let top = ui.cursor().top();
    let t = top + TITLE;
    ui.painter().text(pos2(x, t - 2.0), Align2::LEFT_TOP, t!("build-props-generating-children-from-variable"), bold(12.5), color(ui, Role::BuildPropsVariable));

    label_at(ui, x, t + 28.0, &ff("Variable Name"), color(ui, Role::FormTextMuted));
    let name_rect = Rect::from_min_size(pos2(x, t + 46.0), vec2(width, 30.0));
    if line_field(ui, name_rect, name_id, &mut draft.variable, "").changed() {
        draft.variable.retain(|c| c.is_ascii_alphanumeric() || c == '_');
    }
    let mut y = t + 93.0;
    if !draft.variable.is_empty() {
        if let Some(error) = dynamic_name_error(&draft.variable) {
            ui.painter().text(pos2(x, name_rect.bottom() + 4.0), Align2::LEFT_TOP, error, FontId::proportional(12.0), color(ui, Role::BuildPropsError));
            y += 16.0;
        }
    }

    label_at(ui, x, y, &ff("Max Items"), color(ui, Role::FormTextMuted));
    let max_rect = Rect::from_min_size(pos2(x, y + 20.0), vec2(width, 30.0));
    if line_field(ui, max_rect, max_id, &mut max_text, &t!("build-props-leave-empty-for-no-limit")).changed() {
        draft.set_max_items_text(&max_text);
    }
    if !ui.memory(|m| m.has_focus(max_id)) { max_text = draft.max_items_text(); }
    y += 67.0;

    label_at(ui, x, y, &ff("Value"), color(ui, Role::FormTextMuted));
    let value_rect = Rect::from_min_size(pos2(x, y + 20.0), vec2(width, 30.0));
    let value_response = ui.interact(value_rect, Id::new(("dynamic-value", node.id)), Sense::click());
    ui.painter().rect(value_rect, CornerRadius::same(8), Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::BuildPanelEdge)), StrokeKind::Inside);
    ui.painter().text(pos2(value_rect.left() + 17.0, value_rect.center().y), Align2::CENTER_CENTER, '\u{e473}'.to_string(),
        FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), color(ui, Role::FormTextMuted));
    let shown = draft.value.as_ref().map(crate::core::bindings::describe).unwrap_or_else(|| t!("build-props-unset-upper"));
    ui.painter().with_clip_rect(value_rect.shrink(1.0)).text(pos2(value_rect.left() + 33.0, value_rect.center().y), Align2::LEFT_CENTER, shown, bold(12.0), color(ui, Role::BuildPropsVariable));
    ui.painter().text(pos2(value_rect.right() - 17.0, value_rect.center().y), Align2::CENTER_CENTER, '\u{e1f9}'.to_string(), fullapp_ui::lucide(13.0), color(ui, Role::FormTextMuted));
    let value_label = ff("Value");
    value_response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &value_label));
    let lists: Vec<&Choice> = choices.iter().filter(|c| c.is_list && c.available).collect();
    egui::Popup::menu(&value_response).show(|ui| {
        if lists.is_empty() { ui.label(egui::RichText::new(t!("build-props-create-a-list-field")).color(color(ui, Role::FormTextMuted))); }
        for choice in &lists {
            if ui.button(format!("{} · {}", ff(choice.binding.source.label()), choice.label)).clicked() { draft.value = Some(choice.binding.clone()); ui.close(); }
        }
    });
    y = value_rect.bottom() + 1.0;
    if let Some(binding) = draft.value.as_mut().filter(|b: &&mut Binding| b.source == Source::BackendQuery) {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(x, y + 8.0), vec2(width, 70.0))));
        crate::editor::property::inspector::input_ui(&mut child, &ff("JSON Path"), binding.args.entry("path".into()).or_insert_with(|| crate::core::bindings::Input::literal(VarType::String, "$")), &[]);
        y += 78.0;
    }
    if node.children.is_empty() && draft.value.is_some() {
        ui.painter().text(pos2(x, y + 6.0), Align2::LEFT_TOP, t!("build-props-add-a-child-widget-template"), FontId::proportional(12.0), color(ui, Role::BuildEditorYellow));
        y += 22.0;
    }

    let row = y + 31.0;
    let [red, text, edge, edge_strong, white, accent] = fullapp_theme::colors(ui, [Role::BuildPropsError, Role::FormText, Role::BuildPropsButtonEdge, Role::BuildPropsButtonEdgeStrong, Role::AccentText, Role::FormAccent]);
    let (remove_id, cancel_id, save_id) = (Id::new(("dynamic-remove", node.id)), Id::new(("dynamic-cancel", node.id)), Id::new(("dynamic-save", node.id)));
    let remove = button(ui, Rect::from_min_size(pos2(x, row), vec2(89.0, 32.0)), remove_id, &t!("remove"), red, None, edge, false);
    let cancel = button(ui, Rect::from_min_size(pos2(x + width - 161.0, row), vec2(83.0, 32.0)), cancel_id, &t!("cancel"), text, None, edge_strong, true);
    let save = button(ui, Rect::from_min_size(pos2(x + width - 70.0, row), vec2(70.0, 32.0)), save_id, &t!("save"), white, Some(accent), accent, true);
    let (rect, _) = ui.allocate_exact_size(vec2(width, row + 32.0 - top), Sense::hover());
    let _ = rect;
    if remove.clicked() {
        node.inspector.dynamic = None;
        draft = DynamicChildren::default();
        max_text.clear();
    }
    if cancel.clicked() {
        draft = node.inspector.dynamic.clone().unwrap_or_default();
        max_text = draft.max_items_text();
    }
    if save.clicked() && draft.value.is_some() && dynamic_name_error(&draft.variable).is_none() {
        node.inspector.dynamic = Some(draft.clone());
    }
    let owner = node.inspector.dynamic.clone();
    ui.data_mut(|d| d.insert_temp(draft_id, (owner, draft, max_text)));
}

fn rule(ui: &Ui, x: f32, width: f32, y: f32) {
    ui.painter().hline((x - 12.0)..=(x + width + 12.0), y + 0.5, Stroke::new(1.0, color(ui, Role::BuildPropsRule)));
}

fn title(ui: &Ui, x: f32, ink: f32, glyph: Option<char>, text: &str) -> Rect {
    let tx = if let Some(g) = glyph {
        ui.painter().text(pos2(x + 7.0, ink + 5.5), Align2::CENTER_CENTER, g.to_string(), fullapp_ui::lucide(14.0), color(ui, Role::FormTextMuted));
        x + 22.0
    } else { x };
    ui.painter().text(pos2(tx, ink - 3.0), Align2::LEFT_TOP, text, bold(12.0), color(ui, Role::FormText))
}

fn note(ui: &Ui, x: f32, ink: f32, width: f32, text: &str) -> f32 {
    let mut job = egui::text::LayoutJob::simple(text.to_string(), FontId::proportional(12.0), color(ui, Role::FormTextMuted), width);
    for s in &mut job.sections { s.format.line_height = Some(17.0); }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let h = galley.size().y;
    ui.painter().galley(pos2(x, ink - 4.0), galley, color(ui, Role::FormTextMuted));
    h
}

#[allow(clippy::too_many_arguments)]
fn docs_label(ui: &mut Ui, x: f32, width: f32, ink: f32, text: &str, info: Option<&str>, owner: u64, key: &'static str, ty: VarType, bindings: &mut crate::core::bindings::Bindings, choices: &[Choice], trash: bool) -> bool {
    let shown = ff(text);
    let text = shown.as_str();
    let r = label_at(ui, x, ink, text, color(ui, Role::FormTextMuted));
    let mut cx = r.right() + 16.0;
    if let Some(info) = info {
        let icon = Rect::from_center_size(pos2(cx, ink + 5.0), vec2(16.0, 16.0));
        ui.painter().text(icon.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::INFO.to_string(), fullapp_ui::lucide(13.0), color(ui, Role::FormTextMuted));
        let hover = ui.interact(icon, Id::new(("docs-info", owner, key)), Sense::hover());
        crate::editor::property::column_props::tip(ui, hover.id, icon, icon, info, 279.0, true);
        cx += 24.0;
    } else {
        cx = r.right() + 16.0;
    }
    crate::core::bindings::variable_button_at(ui, Rect::from_center_size(pos2(cx, ink + 5.5), vec2(20.0, 21.0)), text, owner, key, ty, bindings, choices);
    if !trash { return false; }
    let bin = Rect::from_center_size(pos2(x + width - 15.5, ink + 5.0), vec2(20.0, 20.0));
    let response = ui.interact(bin, Id::new(("docs-trash", owner, key)), Sense::click());
    ui.painter().text(bin.center(), Align2::CENTER_CENTER, crate::studio::LUCIDE_TRASH.to_string(), fullapp_ui::lucide(13.0), if response.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
    response.clicked()
}

fn docs_field(ui: &mut Ui, rect: Rect, id: Id, value: &mut String, hint: &str) -> egui::Response {
    line_field(ui, rect, id, value, hint)
}

const DOC_INK: f32 = 14.0;

pub fn documentation(editor: &mut Editor, ui: &mut Ui, choices: &[Choice]) {
    use crate::editor::property::inspector::{semantic_key, SEMANTIC_PROPERTIES, SEMANTIC_ROLES};
    ui.spacing_mut().item_spacing.y = 0.0;
    let x = ui.max_rect().left();
    let width = ui.available_width();
    let top = ui.cursor().top();
    let mut ink = top + DOC_INK;
    title(ui, x, ink, Some('\u{e0cc}'), &t!("build-props-documentation"));
    note(ui, x, ink + 27.0, width, &t!("build-props-appears-as-a-comment"));
    let page_selected = editor.selected.is_none() && matches!(editor.editing, crate::studio::Editing::Page(_));
    let owner_id = editor.selected.unwrap_or_default();
    let area = Rect::from_min_size(pos2(x, ink + 47.0), vec2(width, 92.0));
    let edit_id = Id::new(("docs-description", owner_id, page_selected));
    let opened = Id::new("docs-tab-opened");
    if ui.data(|d| d.get_temp::<u64>(opened)) != Some(owner_id) {
        ui.data_mut(|d| d.insert_temp(opened, owner_id));
        ui.memory_mut(|m| m.request_focus(edit_id));
    }
    {
        let focused = ui.memory(|m| m.has_focus(edit_id));
        ui.painter().rect(area, CornerRadius::same(8), Color32::TRANSPARENT, Stroke::new(if focused { 1.5 } else { 1.0 }, if focused { color(ui, Role::FormAccent) } else { color(ui, Role::BuildPanelEdge) }), StrokeKind::Inside);
        let mut description = |text: &mut String| {
            let inner = Rect::from_min_max(pos2(area.left() + 10.0, area.top() + 10.0), pos2(area.right() - 10.0, area.bottom() - 6.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
            child.add_sized(inner.size(), egui::TextEdit::multiline(text).id(edit_id).frame(false).font(FontId::proportional(12.0)).text_color(color(ui, Role::FormText))
                .hint_text(egui::RichText::new(t!("build-props-add-a-description-here")).color(color(ui, Role::FormTextMuted)).size(12.0)).margin(vec2(0.0, 0.0)));
        };
        if page_selected {
            if let Some(page) = editor.page_mut() { description(&mut page.description); }
        } else if let Some(mut node) = crate::editor::property::inspector::target_node(editor) {
            description(&mut node.inspector.documentation);
        }
    }
    rule(ui, x, width, ink + 151.0);
    let theme = editor.project.theme.clone();
    let mut end = ink + 151.0;
    if let Some(node) = crate::editor::property::inspector::target_node(editor).as_deref_mut() {
        let owner = node.id;
        ink += 174.0;
        title(ui, x, ink, Some('\u{e060}'), &ff("Semantic Label"));
        note(ui, x, ink + 28.0, width, &t!("build-props-add-a-semantic-description"));
        if docs_label(ui, x, width, ink + 69.0, "Semantic Label", Some(t!("build-props-add-your-semantic-label-here").as_str()), owner, "semantic_label", VarType::String, &mut node.props.bindings, choices, true) {
            node.inspector.semantic_label.clear();
            node.props.bindings.remove("semantic_label");
        }
        let field = Rect::from_min_size(pos2(x, ink + 92.0), vec2(width, 32.0));
        docs_field(ui, field, Id::new(("semantic-label", owner)), &mut node.inspector.semantic_label, &t!("build-props-unset"));
        ink += 142.0;
        let fold_id = Id::new(("semantics_open", owner));
        let mut open = ui.data(|d| d.get_temp::<bool>(fold_id)).unwrap_or(false);
        let head = Rect::from_min_size(pos2(x, ink - 8.0), vec2(width, 28.0));
        title(ui, x, ink, None, &ff("Advanced Semantic Properties"));
        ui.painter().text(pos2(x + width - 8.0, ink + 5.5), Align2::CENTER_CENTER, if open { crate::studio::LUCIDE_CHEVRON_DOWN } else { crate::studio::LUCIDE_CHEVRON_RIGHT }.to_string(), fullapp_ui::lucide(14.0), color(ui, Role::FormTextMuted));
        let fold = ui.interact(head, Id::new(("semantics-fold", owner)), Sense::click());
        let fold_label = ff("Advanced Semantic Properties");
        fold.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::CollapsingHeader, true, &fold_label));
        if fold.clicked() { open = !open; }
        ui.data_mut(|d| d.insert_temp(fold_id, open));
        let mut last = ink + 12.0;
        if open {
            label_at(ui, x, ink + 30.0, &ff("Role"), color(ui, Role::FormTextMuted));
            let role_box = Rect::from_min_size(pos2(x, ink + 48.0), vec2(width, 32.0));
            let role = node.props.spec.entry("sem_role".into()).or_insert_with(|| "None".into());
            let at = SEMANTIC_ROLES.iter().position(|r| *r == role.as_str()).unwrap_or(0);
            let role_names: Vec<String> = SEMANTIC_ROLES.iter().map(|r| ff(r)).collect();
            let role_names: Vec<&str> = role_names.iter().map(String::as_str).collect();
            if let Some(i) = crate::editor::property::column_props::search_dropdown(ui, Id::new(("semantic-role", owner)), role_box, &role_names, at) { *role = SEMANTIC_ROLES[i].to_string(); }
            let mut y = ink + 100.0;
            let mut after_field = false;
            for (name, kind) in SEMANTIC_PROPERTIES {
                let key: &'static str = Box::leak(semantic_key(name).into_boxed_str());
                if *kind == 0 {
                    if after_field { y += 20.0; }
                    docs_label(ui, x, width, y, name.trim(), None, owner, key, VarType::Boolean, &mut node.props.bindings, choices, false);
                    let mut on = if *name == "Exclude Semantics" { node.inspector.exclude_semantics } else { node.props.spec.get(key).is_some_and(|v| v == "true") };
                    if crate::editor::property::column_props::switch(ui, Id::new(("semantic-switch", owner, key)), x + width, y + 4.5, &mut on).changed() {
                        if *name == "Exclude Semantics" { node.inspector.exclude_semantics = on; } else { node.props.spec.insert(key.into(), on.to_string()); }
                    }
                    y += 40.0;
                    after_field = false;
                } else {
                    if !after_field { y -= 7.0; } else { y += 20.0; }
                    let ty = if *kind == 2 { VarType::Integer } else { VarType::String };
                    docs_label(ui, x, width, y, name.trim(), None, owner, key, ty, &mut node.props.bindings, choices, false);
                    let w = if *kind == 2 { 159.0_f32.min(width) } else { width };
                    let rect = Rect::from_min_size(pos2(x, y + 19.0), vec2(w, 32.0));
                    let mut value = node.props.spec.get(key).cloned().unwrap_or_default();
                    if docs_field(ui, rect, Id::new(("semantic-field", owner, key)), &mut value, "").changed() { node.props.spec.insert(key.into(), value.clone()); }
                    y = rect.bottom();
                    after_field = true;
                }
            }
            let callbacks = if after_field { y + 20.0 } else { y - 6.0 };
            label_at(ui, x, callbacks, &ff("Action Callbacks"), color(ui, Role::FormTextMuted));
            let card = Rect::from_min_size(pos2(x, callbacks + 18.0), vec2(width, 52.0));
            ui.painter().rect(card, CornerRadius::same(10), Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::BuildPanelEdge)), StrokeKind::Inside);
            ui.painter().text(pos2(card.left() + 12.0, card.top() + 10.0), Align2::LEFT_TOP, t!("build-props-open-action-flow-editor"), bold(12.0), color(ui, Role::FormText));
            let configured = node.flows.iter().map(|f| f.actions.len()).sum::<usize>();
            let plural = if configured == 1 { "one" } else { "other" };
            ui.painter().text(pos2(card.left() + 12.0, card.top() + 29.0), Align2::LEFT_TOP, t!("build-props-actions-configured", count = configured.to_string(), plural = plural), FontId::proportional(12.0), color(ui, Role::FormTextMuted));
            last = card.bottom() + 6.0;
        }
        let sep = last + 22.0;
        rule(ui, x, width, sep);
        ink = sep + 23.0;
        title(ui, x, ink, None, &ff("Focus Configuration"));
        label_at(ui, x, ink + 41.0, &ff("Wrap in Focus Traversal Group"), color(ui, Role::FormTextMuted));
        crate::editor::property::column_props::switch(ui, Id::new(("focus-group", owner)), x + width, ink + 45.5, &mut node.inspector.focus_traversal_group);
        let order_ink = ink + 75.0;
        if docs_label(ui, x, width, order_ink, "Focus Traversal Order", Some(t!("build-props-focus-order-tip").as_str()), owner, "focus_order", VarType::Double, &mut node.props.bindings, choices, true) {
            node.inspector.focus_order = None;
            node.props.bindings.remove("focus_order");
        }
        let rect = Rect::from_min_size(pos2(x, order_ink + 23.0), vec2(width, 32.0));
        let key = Id::new(("focus-order-text", owner));
        let mut order: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| node.inspector.focus_order.map(|o| crate::render::shaders::dart_double(o as f64)).unwrap_or_default());
        let response = docs_field(ui, rect, Id::new(("focus-order", owner)), &mut order, "");
        if response.changed() { node.inspector.focus_order = order.trim().parse::<f32>().ok().filter(|v| v.is_finite()); }
        if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, order)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
        let mut bottom = rect.bottom();
        if crate::editor::property::inspector::allow_focus_border(node) {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(x, bottom + 6.0), vec2(width, 600.0))).layout(egui::Layout::top_down(egui::Align::Min)));
            crate::editor::property::inspector::focus_border_rows(&mut child, node, &theme, choices);
            bottom = child.min_rect().bottom();
        }
        end = bottom + 12.0;
        rule(ui, x, width, end);
    }
    if editor.selected.is_some() {
        let ink = end + 23.0;
        title(ui, x, ink, None, &t!("build-props-project-settings"));
        let r = label_at(ui, x, ink + 41.0, &ff("Add Warnings for Semantic Widgets"), color(ui, Role::FormTextMuted));
        let mut on = crate::core::project_setting::a11y::SEMANTIC_WARNINGS.on(&editor.project);
        let switch = crate::editor::property::column_props::switch(ui, Id::new("semantic-warnings"), x + width, ink + 45.5, &mut on);
        crate::editor::property::column_props::tip(ui, switch.id.with("tip"), switch.rect, switch.rect, &t!("build-props-warnings-tip"), 279.0, true);
        let _ = r;
        if switch.changed() { crate::core::project_setting::a11y::SEMANTIC_WARNINGS.set(editor.project.scope(), on); }
        end = ink + 70.0;
    }
    ui.allocate_exact_size(vec2(width, end + 20.0 - top), Sense::hover());
}

pub fn trigger_bar(ui: &mut Ui, id: Id, labels: [&str; 2], selected: usize) -> usize {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    let p = ui.painter().clone();
    p.rect(rect, CornerRadius::same(8), color(ui, Role::BuildPropsTriggerWell), Stroke::new(1.0, color(ui, Role::BuildPropsTriggerEdge)), StrokeKind::Inside);
    let w = (rect.width() - 6.0) / 2.0;
    let mut chosen = selected;
    for (i, label) in labels.iter().enumerate() {
        let label = ff(label);
        let cell = Rect::from_min_size(pos2(rect.left() + 3.0 + w * i as f32, rect.top() + 3.0), vec2(w, rect.height() - 6.0));
        let response = ui.interact(cell, id.with(i), Sense::click());
        let on = i == selected;
        if on { p.rect(cell, CornerRadius::same(6), color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::BuildPanelEdge)), StrokeKind::Inside); }
        p.text(cell.center(), Align2::CENTER_CENTER, &label, bold(12.0), if on || response.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
        response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, &label));
        if response.clicked() { chosen = i; }
    }
    chosen
}

pub fn accent_button(ui: &mut Ui, id: Id, glyph: char, label: &str, pressed: bool) -> egui::Response {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    let response = ui.interact(rect, id, Sense::click());
    let fill = color(ui, if pressed { Role::BuildPropsAccentPressed } else if response.hovered() { Role::FormAccentHover } else { Role::FormAccent });
    let white = color(ui, Role::AccentText);
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(8), fill);
    let galley = p.layout_no_wrap(label.to_string(), FontId::proportional(12.0), white);
    let total = galley.size().x + 16.0;
    let left = rect.center().x - total / 2.0;
    p.text(pos2(left + 5.0, rect.center().y), Align2::CENTER_CENTER, glyph.to_string(), fullapp_ui::lucide(13.0), white);
    p.galley(pos2(left + 16.0, rect.center().y - galley.size().y / 2.0), galley, white);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    response
}

pub fn no_animations(ui: &mut Ui) {
    let (card, _) = ui.allocate_exact_size(vec2(ui.available_width(), 155.0), Sense::hover());
    let p = ui.painter();
    p.rect(card, CornerRadius::same(10), Color32::TRANSPARENT, Stroke::new(1.0, color(ui, Role::BuildPropsCardLine)), StrokeKind::Inside);
    p.text(pos2(card.center().x, card.top() + 44.0), Align2::CENTER_CENTER, '\u{e13c}'.to_string(), fullapp_ui::lucide(21.0), color(ui, Role::FormTextMuted));
    p.text(pos2(card.center().x, card.top() + 70.0 - 3.0), Align2::CENTER_TOP, t!("build-props-no-animations-defined"), bold(12.0), color(ui, Role::FormText));
    let mut job = egui::text::LayoutJob::simple(t!("build-props-click-add-animation-above"), FontId::proportional(12.0), color(ui, Role::FormTextMuted), card.width() - 24.0);
    job.halign = egui::Align::Center;
    for s in &mut job.sections { s.format.line_height = Some(17.0); }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter().galley(pos2(card.center().x, card.top() + 91.0 - 4.0), galley, color(ui, Role::FormTextMuted));
}

#[cfg(test)]
mod tests {
    use crate::studio::{FlowApp, LeftTab, RightTab};
    use crate::gate::audit::ui_test::{click, frame, type_char};
    use crate::core::model::{Kind, Node, Project};
    use egui::Context;

    const SIZE: [f32; 2] = [1600.0, 1400.0];

    fn open(tab: RightTab) -> (Context, FlowApp, u64) {
        let ctx = Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Column tabs");
        let mut column = Node::new(Kind::Column);
        column.children.push(Node::new(Kind::Text));
        let id = column.id;
        project.pages[0].root.children.push(column);
        project.app_state.push(crate::core::model::Variable { is_list: true, ..crate::core::model::Variable::new("items", crate::core::model::VarType::String, "[\"a\"]") });
        app.open_project(project, None);
        app.left = LeftTab::Pages;
        app.selected = Some(id);
        app.right = tab;
        for _ in 0..4 { frame(&ctx, &mut app, SIZE, vec![]); }
        (ctx, app, id)
    }

    fn dynamic(app: &FlowApp, id: u64) -> Option<crate::editor::property::inspector::DynamicChildren> { app.project.pages[0].root.find(id).unwrap().inspector.dynamic.clone() }

    #[test]
    fn dynamic_children_saves_cancels_and_removes() {
        let (ctx, mut app, id) = open(RightTab::DynamicChildren);
        click(&ctx, &mut app, SIZE, "Generating Children from Variable");
        click(&ctx, &mut app, SIZE, "Save");
        assert!(dynamic(&app, id).is_none(), "nothing is saved without a list");
        click(&ctx, &mut app, SIZE, "UNSET");
        click(&ctx, &mut app, SIZE, "App State · items");
        click(&ctx, &mut app, SIZE, "Save");
        assert!(dynamic(&app, id).is_none(), "nothing is saved without a valid name");
        let output = frame(&ctx, &mut app, SIZE, vec![]);
        let label = output.shapes.iter().find_map(|s| match &s.shape { egui::Shape::Text(t) if t.galley.job.text == "Variable Name" => Some(t.pos), _ => None }).unwrap();
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, SIZE, label + egui::vec2(40.0, 33.0));
        for c in "row".chars() { type_char(&ctx, &mut app, SIZE, c); }
        click(&ctx, &mut app, SIZE, "Save");
        let saved = dynamic(&app, id).expect("saved");
        assert_eq!(saved.variable, "row");
        assert_eq!(saved.value.as_ref().map(|b| b.name.as_str()), Some("items"));
        let code = crate::export::codegen::widgets_page_file(&app.project, &app.project.pages[0]).text;
        assert!(code.contains("row"), "{code}");
        crate::gate::audit::ui_test::click_at(&ctx, &mut app, SIZE, label + egui::vec2(60.0, 33.0));
        type_char(&ctx, &mut app, SIZE, 's');
        click(&ctx, &mut app, SIZE, "Cancel");
        assert_eq!(dynamic(&app, id).unwrap().variable, "row");
        click(&ctx, &mut app, SIZE, "Remove");
        assert!(dynamic(&app, id).is_none());
    }

    #[test]
    fn documentation_role_list_sets_the_role() {
        let (ctx, mut app, id) = open(RightTab::Documentation);
        click(&ctx, &mut app, SIZE, "Advanced Semantic Properties");
        click(&ctx, &mut app, SIZE, "None");
        click(&ctx, &mut app, SIZE, "Navigation");
        let node = app.project.pages[0].root.find(id).unwrap();
        assert_eq!(node.props.spec.get("sem_role").map(String::as_str), Some("Navigation"));
    }
}
