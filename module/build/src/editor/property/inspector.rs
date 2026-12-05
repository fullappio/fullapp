pub use fullapp_build_core::editor::property::inspector::*;
use crate::{studio::*, core::{bindings::{Choice, Input, Source}, model::*}};
use egui::{RichText, Ui};
use crate::core::project_setting as setting;
use std::collections::BTreeMap;
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::Role;
use crate::editor::canvas::CanvasView;
use crate::editor::Editor;
use crate::editor::preview::PreviewState;

pub fn tabs(editor: &Editor) -> Vec<(RightTab, &'static str, &'static str)> {
    let mut tabs = vec![(RightTab::Properties, "\u{e924}", "Properties"),
        (RightTab::Actions, "\u{e906}", "Actions")];
    if !editor.selected_node().is_some_and(|n| matches!(n.kind, Kind::GenUIChat | Kind::RichTextSpan | Kind::PaginatedDataTable)) { tabs.push((RightTab::BackendQuery, "\u{e902}", "Backend Query")); }
    if editor.selected_node().is_some_and(dynamic_configurable) {
        tabs.push((RightTab::DynamicChildren, "\u{e90d}", "Generate Dynamic Children"));
    }
    tabs.push((RightTab::Animations, "\u{e13c}", "Animations"));
    if editor.selected.is_none() { tabs.push((RightTab::LocalState, "\u{e938}", "State Management")); }
    else { tabs.push((RightTab::Documentation, "\u{e99f}", "Documentation & Accessibility")); }
    tabs
}

fn target(editor: &Editor) -> Option<&Node> { if editor.selected.is_some() { editor.selected_node() } else { editor.root() } }
fn target_mut(editor: &mut Editor) -> Option<crate::core::edit::Part<'_, Node>> { if editor.selected.is_some() { editor.selected_node_mut() } else { editor.root_part() } }
pub fn heading(ui: &mut Ui, text: &str, help: &str) {
    ui.label(RichText::new(text).strong().size(14.0));
    if !help.is_empty() { ui.label(RichText::new(help).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0)); }
    ui.add_space(8.0);
}
fn field(ui: &mut Ui, name: &str, add: impl FnOnce(&mut Ui)) {
    ui.vertical(|ui| { ui.label(RichText::new(name).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0)); add(ui); });
}
fn text(ui: &mut Ui, name: &str, value: &mut String) {
    field(ui, name, |ui| { ui.add(egui::TextEdit::singleline(value).desired_width(f32::INFINITY)); });
}
fn select(ui: &mut Ui, name: &str, value: &mut String, options: &[&str]) {
    select_with(ui, name, value, options, false);
}
fn select_named(ui: &mut Ui, name: &str, value: &mut String, options: &[&str]) {
    select_with(ui, name, value, options, true);
}
fn select_with(ui: &mut Ui, name: &str, value: &mut String, options: &[&str], named: bool) {
    let split = |o: &str| -> (String, String) { let (v, l) = match o.split_once('|') { Some((v, l)) => (v.to_string(), l.to_string()), None => (o.to_string(), o.to_string()) }; (v, if named { ff(&l) } else { l }) };
    let shown = options.iter().map(|o| split(o)).find(|(v, _)| v == value).map(|(_, l)| l).unwrap_or_else(|| if value.is_empty() { t!("build-property-select") } else { value.clone() });
    field(ui, name, |ui| { egui::ComboBox::from_id_salt(name).width(ui.available_width() - 8.0)
        .selected_text(shown).show_ui(ui, |ui| {
            for option in options { let (v, l) = split(option); ui.selectable_value(value, v, l); }
        }); });
}
pub(crate) fn toggle(ui: &mut Ui, text: &str, value: &mut bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(ff(text)).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { crate::editor::property::toggle(ui, value); });
    });
}
fn fold(ui: &mut Ui, name: &str, open: bool, add: impl FnOnce(&mut Ui)) {
    ui.add_space(6.0);
    egui::CollapsingHeader::new(RichText::new(ff(name)).strong()).id_salt(name).default_open(open).show(ui, add);
    ui.separator();
}

pub fn input_ui(ui: &mut Ui, label: &str, input: &mut Input, choices: &[Choice]) {
    input_ui_list(ui,label,input,choices,false);
}
pub fn input_ui_list(ui: &mut Ui, label: &str, input: &mut Input, choices: &[Choice], list: bool) {
    input_ui_list_named(ui, label, label, input, choices, list, "");
}
fn input_ui_list_named(ui: &mut Ui, key: &str, label: &str, input: &mut Input, choices: &[Choice], list: bool, hint: &str) {
    ui.push_id(key, |ui| {
        field(ui, label, |ui| {
            if let Some(binding) = input.variable.clone() {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(fullapp_theme::color(ui, Role::AccentHover), format!("{} · {}", binding.source.label(), binding.name));
                    if ui.small_button("×").on_hover_text(t!("build-property-remove-variable")).clicked() { input.variable = None; }
                });
            } else if input.ty == VarType::Boolean && !list {
                let mut value = input.value == "true";
                if toggle_response(ui, &mut value) { input.value = value.to_string(); }
            } else {
                let response = ui.add(egui::TextEdit::singleline(&mut input.value).hint_text(hint).desired_width(f32::INFINITY));
                ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new(("inspector_input_rect",key)),response.rect));
            }
            ui.menu_button(RichText::new(t!("build-property-set-from-variable")).color(fullapp_theme::color(ui, Role::AccentHover)).size(11.5), |ui| {
                let matching: Vec<_> = choices.iter().filter(|choice| choice.is_list == list && choice.available &&
                    (choice.ty == input.ty || matches!((choice.ty, input.ty), (VarType::Integer, VarType::Double)))).collect();
                if matching.is_empty() { ui.label(t!("build-property-no-compatible-variables-in-this-scope")); }
                for choice in matching {
                    if ui.button(format!("{} · {}", choice.binding.source.label(), choice.label)).clicked() {
                        input.variable = Some(Box::new(choice.binding.clone())); ui.close();
                    }
                }
            });
        });
    });
}

pub fn parameter_title(ui: &mut Ui, salt: &str, variable: &Variable, input: &mut Input, choices: &[Choice]) {
    let ty = if variable.ty == VarType::ImagePath { ff("Image Path") } else if variable.ty == VarType::Json { ff("Json") } else { ff(variable.ty.label()) };
    let ty = if variable.is_list { t!("build-property-list-of-type", kind = ty) } else { ty };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let mut job = egui::text::LayoutJob::default();
        let font = egui::FontId::proportional(12.5);
        job.append(&variable.name, 0.0, egui::TextFormat { font_id: font.clone(), color: fullapp_theme::color(ui, Role::TextMuted), ..Default::default() });
        job.append(&format!("  [{ty}]"), 0.0, egui::TextFormat { font_id: font.clone(), color: fullapp_theme::color(ui, Role::TextMuted), ..Default::default() });
        if variable.required { job.append(" *", 0.0, egui::TextFormat { font_id: font, color: fullapp_theme::color(ui, Role::BuildEditorRed), ..Default::default() }); }
        ui.label(job);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(22.0, 20.0), egui::Sense::hover());
        let response = ui.interact(rect, ui.id().with(("parameter_variable", salt)), egui::Sense::click());
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "\u{e986}", egui::FontId::new(15.0, egui::FontFamily::Name("flutterflow-icons".into())), fullapp_theme::color(ui, Role::Variable));
        let response = response.on_hover_text(t!("build-property-set-from-variable-lower"));
        egui::Popup::menu(&response).show(|ui| {
            let matching: Vec<_> = choices.iter().filter(|choice| choice.is_list == variable.is_list && choice.available &&
                (choice.ty == variable.ty || matches!((choice.ty, variable.ty), (VarType::Integer, VarType::Double)))).collect();
            if matching.is_empty() { ui.label(t!("build-property-no-compatible-variables-in-this-scope")); }
            for choice in matching {
                if ui.button(format!("{} · {}", choice.binding.source.label(), choice.label)).clicked() {
                    input.variable = Some(Box::new(choice.binding.clone())); ui.close();
                }
            }
        });
    });
}

pub fn component_parameter_ui(ui: &mut Ui, variable: &Variable, arguments: &mut BTreeMap<String, Input>, choices: &[Choice], imported: Option<&str>) {
    let mut input = arguments.get(&variable.name).cloned()
        .unwrap_or_else(|| Input::literal(variable.ty, imported.unwrap_or(&variable.default)));
    let before = input.clone();
    let literal_string = variable.ty == VarType::String && !variable.is_list && input.variable.is_none();
    let hint = if !literal_string { String::new() } else if arguments.contains_key(&variable.name) { t!("build-property-empty-string") } else { ff("Unset") };
    ui.push_id(("component_parameter", variable.name.as_str()), |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        parameter_title(ui, &variable.name, variable, &mut input, choices);
        if let Some(binding) = input.variable.clone() {
            let chip = crate::core::bindings::chip(ui, "value", crate::core::bindings::type_glyph(variable.ty, variable.is_list), &crate::core::bindings::describe(&binding), false);
            if chip.removed { input.variable = None; }
        } else if input.ty == VarType::Boolean && !variable.is_list {
            let mut value = input.value == "true";
            if toggle_response(ui, &mut value) { input.value = value.to_string(); }
        } else {
            let response = ui.add(egui::TextEdit::singleline(&mut input.value).hint_text(&hint).desired_width(f32::INFINITY).min_size(egui::vec2(0.0, 30.0)).vertical_align(egui::Align::Center));
            ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new(("inspector_input_rect",variable.name.as_str())),response.rect));
        }
    });
    if input != before { arguments.insert(variable.name.clone(), input); }
    if literal_string && arguments.contains_key(&variable.name) {
        let clear = ui.push_id(("component_parameter_clear", &variable.name), |ui| ui.small_button(t!("build-property-clear-value"))).inner;
        ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new(("component_parameter_clear_rect",variable.name.as_str())),clear.rect));
        if clear.clicked() { arguments.remove(&variable.name); }
    }
}
fn toggle_response(ui: &mut Ui, value: &mut bool) -> bool { crate::editor::property::toggle(ui, value).changed() }

pub fn scoped_choices(editor: &Editor) -> Vec<Choice> {
    let mut choices = crate::core::bindings::choices(&editor.project, editor.page());
    if let Editing::Component(id) = editor.editing {
        if let Some(component) = editor.project.component(id) {
            for (source, variables) in [(Source::ComponentParameter, &component.root.inspector.component_parameters),
                (Source::ComponentState, &component.root.inspector.component_state)] {
                choices.extend(variables.iter().filter(|variable| variable.ty != VarType::ChildWidget).map(|variable| {
                    let mut choice = Choice::new(source, &variable.name, variable.ty);
                    choice.is_list = variable.is_list; choice.binding.page = Some(id); choice
                }));
            }
        }
    }
    if let Some(root) = editor.root() {
        let selected = editor.selected.unwrap_or(root.id);
        fn ancestors<'a>(node: &'a Node, selected: u64, path: &mut Vec<&'a Node>) -> bool {
            path.push(node);
            if node.id == selected { return true; }
            for child in &node.children { if ancestors(child, selected, path) { return true; } }
            path.pop(); false
        }
        let mut path = vec![];
        ancestors(root, selected, &mut path);
        for node in path {
            if let Some(query) = &node.inspector.backend {
                let mut choice = Choice::new(Source::BackendQuery, format!("query{}", node.id), VarType::DataType);
                choice.binding.page = Some(node.id); choice.label = format!("{} · {}", node.display_name(), query.source);
                choice.is_list = !query.single && query.kind != QueryKind::Document;
                choices.push(choice);
            }
            if node.id != selected {
                if crate::core::model::data_table_columns_dynamic(node) {
                    let mut choice = Choice::new(Source::WidgetState, format!("{} Dynamic Column Index", node.display_name()), VarType::Integer);
                    choice.binding.ty = Some(VarType::Integer);
                    choice.binding.name = format!("{}:_DynamicColumnIndex_", node.id);
                    choice.binding.page = Some(node.id);
                    choices.push(choice);
                }
                if let Some(dynamic) = &node.inspector.dynamic {
                    let item_type=dynamic.value.as_ref().and_then(|b|choices.iter().find(|c|c.binding.source==b.source&&c.binding.name==b.name).map(|c|c.ty)).unwrap_or(VarType::String);
                    let mut choice = Choice::new(Source::DynamicItem, &dynamic.variable, item_type);
                    choice.binding.page = Some(node.id); choices.push(choice);
                    let mut index = Choice::new(Source::DynamicItem, format!("{}Index", dynamic.variable), VarType::Integer);
                    index.binding.page = Some(node.id); choices.push(index);
                    if let Some(binding) = &dynamic.value {
                        if binding.source == Source::BackendQuery {
                            if let Some(query) = root.find(binding.page.unwrap_or(0)).and_then(|node| node.inspector.backend.as_ref()) {
                                for variable in query_fields(&editor.project, query) {
                                    let mut choice = Choice::new(Source::DynamicItem, format!("{}.{}", dynamic.variable, variable.name), variable.ty);
                                    choice.binding.page = Some(node.id); choices.push(choice);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    choices
}

pub fn query_window_audit(ctx: &egui::Context, kind: Option<usize>) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("backend_query_window"), QueryWindow { open: true, kind, source: String::new(), menu: kind.is_none() }));
}

fn query_illustration(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 160.0), egui::Sense::hover());
    let p = ui.painter();
    let frame = egui::Rect::from_center_size(rect.center(), egui::vec2(250.0, 160.0));
    p.rect(frame, 6, fullapp_theme::color(ui, Role::BuildPropertyQueryArtFrame), egui::Stroke::NONE, egui::StrokeKind::Inside);
    for i in 0..3 { p.circle_filled(frame.left_top() + egui::vec2(10.0 + i as f32 * 7.0, 8.0), 2.0, fullapp_theme::color(ui, Role::BuildPropertyQueryArtDot)); }
    let inner = egui::Rect::from_min_max(frame.left_top() + egui::vec2(8.0, 18.0), frame.right_bottom() - egui::vec2(8.0, 8.0));
    p.rect_filled(inner, 4, fullapp_theme::color(ui, Role::BuildPropertyQueryArtInner));
    let green = fullapp_theme::color(ui, Role::BuildPropertyQueryArtGreen);
    for (k, y) in [(0, inner.top() + 26.0), (1, inner.bottom() - 30.0)] {
        let c = egui::pos2(inner.left() + 34.0, y);
        for (dx, dy) in [(0.0, -7.0), (-7.0, 5.0), (7.0, 5.0)] {
            let hex: Vec<egui::Pos2> = (0..6).map(|j| { let a = std::f32::consts::FRAC_PI_3 * j as f32 + std::f32::consts::FRAC_PI_6; c + egui::vec2(dx + 6.0 * a.cos(), dy + 6.0 * a.sin()) }).collect();
            p.add(egui::Shape::closed_line(hex, egui::Stroke::new(1.6, green)));
        }
        let start = c + egui::vec2(22.0, 0.0);
        p.circle_stroke(start, 4.0, egui::Stroke::new(1.4, fullapp_theme::color(ui, Role::BuildPropertyQueryArtLine)));
        let end = egui::pos2(inner.left() + 145.0, inner.center().y + if k == 0 { -14.0 } else { 6.0 });
        let mid = egui::pos2((start.x + end.x) / 2.0, if k == 0 { start.y } else { start.y });
        let pts: Vec<egui::Pos2> = (0..=16).map(|i| { let s = i as f32 / 16.0; let a = start.lerp(mid, s); let b = mid.lerp(end, s); a.lerp(b, s) }).collect();
        p.add(egui::Shape::line(pts, egui::Stroke::new(1.4, fullapp_theme::color(ui, Role::BuildPropertyQueryArtLine))));
        p.add(egui::Shape::convex_polygon(vec![end, end + egui::vec2(-7.0, -4.0), end + egui::vec2(-7.0, 4.0)], fullapp_theme::color(ui, Role::BuildPropertyQueryArtLine), egui::Stroke::NONE));
        for (j, w) in [52.0, 40.0, 46.0].iter().enumerate() {
            p.rect_filled(egui::Rect::from_min_size(egui::pos2(inner.left() + 14.0, y + 22.0 + j as f32 * 7.0), egui::vec2(*w, 3.0)), 1, fullapp_theme::color(ui, Role::BuildPropertyBlocksArtLine));
        }
    }
    let logo = egui::pos2(inner.right() - 50.0, inner.top() + 36.0);
    let purple = fullapp_theme::color(ui, Role::BuildPropertyQueryArtPurple);
    for (dx, dy) in [(0.0, 0.0), (-6.0, 10.0), (-12.0, 20.0)] {
        let o = logo + egui::vec2(dx, dy);
        p.add(egui::Shape::closed_line(vec![o, o + egui::vec2(18.0, 0.0), o + egui::vec2(12.0, 8.0), o + egui::vec2(-6.0, 8.0)], egui::Stroke::new(1.8, purple)));
    }
    for j in 0..4 { p.rect_filled(egui::Rect::from_min_size(egui::pos2(inner.right() - 70.0, inner.center().y + 10.0 + j as f32 * 7.0), egui::vec2(56.0 - (j % 2) as f32 * 12.0, 3.0)), 1, fullapp_theme::color(ui, Role::BuildPropertyBlocksArtLine)); }
}

fn query_menu(ui: &mut Ui, items: &[&str], selected: Option<usize>) -> Option<usize> {
    let mut picked = None;
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(2.0);
    for (i, label) in items.iter().enumerate() {
        let (row, hit) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), egui::Sense::click());
        if hit.hovered() || selected == Some(i) { ui.painter().rect_filled(row.shrink2(egui::vec2(4.0, 1.0)), 6, fullapp_theme::color(ui, Role::BuildPropertyMenuHover)); }
        ui.painter().text(row.left_center() + egui::vec2(17.0, 0.0), egui::Align2::LEFT_CENTER, *label, egui::FontId::proportional(12.0), fullapp_theme::color(ui, Role::Text));
        if hit.clicked() { picked = Some(i); }
    }
    ui.add_space(4.0);
    picked
}

fn query_dropdown(ui: &mut Ui, shown: &str, placeholder: bool, focused: bool, open: bool, items: &[&str], selected: Option<usize>) -> Option<usize> {
    let (row, hit) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 31.0), egui::Sense::click());
    let menu_open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&hit)) || open;
    let focused = focused || menu_open;
    crate::editor::property::text_panel::frame(ui, row, egui::Color32::TRANSPARENT, focused);
    let g = ui.painter().text(row.left_center() + egui::vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, shown, egui::FontId::proportional(12.0), if placeholder { fullapp_theme::color(ui, Role::TextMuted) } else { fullapp_theme::color(ui, Role::Text) });
    if menu_open { ui.painter().vline(g.right() + 0.5, (row.center().y - 8.0)..=(row.center().y + 8.0), egui::Stroke::new(1.0, fullapp_theme::color(ui, Role::Text))); }
    ui.painter().text(row.right_center() - egui::vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, "\u{e06d}", egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui, Role::TextMuted));
    let menu_id = egui::Popup::default_response_id(&hit);
    if open { egui::Popup::open_id(ui.ctx(), menu_id); }
    let frame = egui::Frame::new().fill(fullapp_theme::color(ui.ctx(), Role::BuildPropertyMenuFill)).stroke(egui::Stroke::new(1.0, fullapp_theme::color(ui.ctx(), Role::PanelFieldEdge))).corner_radius(6);
    egui::Popup::menu(&hit).width(row.width()).gap(8.0).frame(frame).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| { let picked = query_menu(ui, items, selected); if picked.is_some() { ui.close(); } picked }).and_then(|r| r.inner)
}

fn query_window(editor: &mut Editor, ui: &mut Ui, anchor: egui::Rect) -> Option<BackendQuery> {
    let id = egui::Id::new("backend_query_window");
    let mut w: QueryWindow = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    if !w.open { return None; }
    let kinds = window_kinds(&editor.project);
    let mut confirmed = None;
    let pos = egui::pos2((anchor.left() - 315.0).max(8.0), (anchor.top() - 49.0).max(8.0));
    let menu_open = std::mem::take(&mut w.menu);
    egui::Area::new(egui::Id::new("backend_query_area")).order(egui::Order::Foreground).fixed_pos(pos).show(ui.ctx(), |ui| {
        let frame = egui::Frame::new().fill(fullapp_theme::color(ui, Role::BuildPropertyQueryWindow)).stroke(egui::Stroke::new(1.0, fullapp_theme::color(ui, Role::PanelFieldEdge)))
            .corner_radius(10).shadow(ui.style().visuals.popup_shadow).inner_margin(egui::Margin { left: 17, right: 11, top: 14, bottom: 13 });
        frame.show(ui, |ui| {
            ui.set_width(281.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            let top = ui.cursor().min.y;
            let (left, right) = (ui.max_rect().left() - 17.0, ui.max_rect().right() + 11.0);
            ui.horizontal(|ui| {
                ui.set_height(20.0);
                ui.label(RichText::new(ff("Backend Query")).font(fullapp_ui::control::bold(14.0)).color(fullapp_theme::color(ui, Role::Text)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(4.0);
                    if ui.add(egui::Button::new(RichText::new("\u{e1b2}").family(egui::FontFamily::Name("lucide-light".into())).size(14.0).color(fullapp_theme::color(ui, Role::TextMuted))).frame(false)).clicked() { w.open = false; }
                });
            });
            ui.add_space(10.0);
            let label_names: Vec<String> = kinds.iter().map(|k| ff(k.0)).collect();
            let labels: Vec<&str> = label_names.iter().map(String::as_str).collect();
            let shown = ff(w.kind.and_then(|i| kinds.get(i)).map(|k| k.0).unwrap_or(""));
            if let Some(i) = query_dropdown(ui, &shown, false, false, menu_open, &labels, w.kind) { w.kind = Some(i); w.source.clear(); }
            let mut ready = false;
            ui.add_space(12.0);
            let y = ui.cursor().min.y;
            ui.painter().hline(left..=right, y, egui::Stroke::new(1.0, fullapp_theme::color(ui, Role::PanelFieldEdge)));
            if let Some((_, kind)) = w.kind.and_then(|i| kinds.get(i)).copied() {
                let sources = kind.map(|k| query_sources(&editor.project, k)).unwrap_or_default();
                if sources.is_empty() {
                    ui.add_space(38.0);
                    query_illustration(ui);
                    let (title, text) = match kind {
                        Some(QueryKind::Collection | QueryKind::Document) => (t!("build-property-no-collections-added"), t!("build-property-go-to-the-firestore-tab-on-the-left-to-create-your-first-fir")),
                        Some(QueryKind::Api) => (t!("build-property-no-api-calls-defined"), t!("build-property-go-to-the-api-tab-on-the-left-to-create-your-first-api-call")),
                        Some(QueryKind::Sqlite) => (t!("build-property-no-sqlite-queries-defined"), t!("build-property-go-to-the-sqlite-settings-page-on-the-left-to-create-your-fi")),
                        Some(QueryKind::Algolia) => (t!("build-property-no-algolia-indexed-collections-configured"), t!("build-property-learn-more-about-using-algolia-in-your-project-in-the-algoli")),
                        Some(QueryKind::Supabase) => (t!("build-property-no-tables-imported"), t!("build-property-import-your-tables-in-supabase-settings-first")),
                        Some(QueryKind::Appwrite) => (t!("build-property-no-appwrite-collections"), t!("build-property-import-your-appwrite-collections-first")),
                        None => (t!("build-property-no-custom-classes"), t!("build-property-define-a-custom-class-with-a-method-that-returns-future-t-or")),
                    };
                    ui.vertical_centered(|ui| {
                        ui.add_space(32.0);
                        ui.label(RichText::new(title).font(fullapp_ui::control::bold(14.0)).color(fullapp_theme::color(ui, Role::Text)));
                        ui.add_space(10.0);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.add(egui::Label::new(RichText::new(text).size(13.0).color(fullapp_theme::color(ui, Role::TextMuted)).line_height(Some(19.0))).wrap());
                    });
                    ready = kind == Some(QueryKind::Sqlite);
                } else if let Some(kind) = kind {
                    ui.add_space(16.0);
                    let label = match kind { QueryKind::Api => "API Call Name", QueryKind::Supabase => "Table", QueryKind::Sqlite => "Query Name", QueryKind::Algolia => "Index", _ => "Collection" };
                    ui.label(RichText::new(ff(label)).size(12.5).color(fullapp_theme::color(ui, Role::TextMuted)));
                    ui.add_space(6.0);
                    let items: Vec<&str> = sources.iter().map(|s| s.as_str()).collect();
                    let selected = sources.iter().position(|s| *s == w.source);
                    let shown = if w.source.is_empty() { t!("build-property-select") } else { w.source.clone() };
                    if let Some(i) = query_dropdown(ui, &shown, w.source.is_empty(), false, false, &items, selected) { w.source = sources[i].clone(); }
                    ready = !w.source.is_empty();
                }
            }
            let rest = (599.0 - 14.0 - 59.0 - (ui.cursor().min.y - top)).max(0.0);
            ui.add_space(rest);
            let y = ui.cursor().min.y;
            ui.painter().hline(left..=right, y, egui::Stroke::new(1.0, fullapp_theme::color(ui, Role::PanelFieldEdge)));
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 9.0;
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(5.0);
                    let confirm = egui::Button::new(RichText::new(t!("build-property-confirm")).size(13.5).color(if ready { fullapp_theme::color(ui, Role::AccentText) } else { fullapp_theme::color(ui, Role::BuildPropertyConfirmDisabledText) }))
                        .fill(if ready { fullapp_theme::color(ui, Role::Accent) } else { fullapp_theme::color(ui, Role::BuildPropertyConfirmDisabled) }).corner_radius(6).min_size(egui::vec2(81.0, 32.0));
                    if ui.add(confirm).clicked() && ready {
                        if let Some((_, Some(kind))) = w.kind.and_then(|i| kinds.get(i)).copied() {
                            confirmed = Some(BackendQuery { kind, source: w.source.clone(), ..Default::default() });
                        }
                        w.open = false;
                    }
                    if ui.add(egui::Button::new(RichText::new(t!("cancel")).size(13.5).color(fullapp_theme::color(ui, Role::Text))).fill(egui::Color32::TRANSPARENT).corner_radius(6).min_size(egui::vec2(75.0, 32.0)).stroke(egui::Stroke::new(1.0, fullapp_theme::color(ui, Role::PanelFieldEdge)))).clicked() { w.open = false; }
                });
            });
        });
    });
    ui.data_mut(|d| d.insert_temp(id, w));
    confirmed
}

pub fn backend_panel(editor: &mut Editor, ui: &mut Ui) {
    let project = editor.project.clone();
    let choices = scoped_choices(editor);
    let clipboard = egui::Id::new("backend_query_clipboard");
    let has_query = target(editor).is_some_and(|n| n.inspector.backend.is_some());
    if !has_query {
        if editor.selected.is_some() { ui.add_space(4.0); }
        let add = crate::editor::property::page_tabs::accent(ui, "add-query", Some(('\u{e0ad}', "lucide-light")), &t!("build-property-add-query"));
        if add.clicked() { ui.data_mut(|d| d.insert_temp(egui::Id::new("backend_query_window"), QueryWindow { open: true, menu: false, ..Default::default() })); }
        if let Some(query) = query_window(editor, ui, add.rect) {
            if let Some(mut node) = target_mut(editor) { node.inspector.backend = Some(query); }
        }
        if let Some(query) = ui.ctx().data(|data| data.get_temp::<BackendQuery>(clipboard)) {
            if ui.button(t!("build-property-paste-backend-query")).clicked() {
                if let Some(mut node) = target_mut(editor) { node.inspector.backend = Some(query); }
            }
        }
        return;
    }
    let mut remove = false;
    let mut move_up = false;
    let can_move = editor.selected.and_then(|id| editor.root().and_then(|root| root.parent_of(id)))
        .and_then(|(id, _)| editor.root().and_then(|root| root.find(id)))
        .is_some_and(|parent| parent.inspector.backend.is_none());
    let Some(mut node_part) = target_mut(editor) else { return };
    let node = &mut *node_part;
    let query = node.inspector.backend.as_mut().unwrap();
    ui.horizontal_wrapped(|ui| {
        if ui.button(t!("build-property-copy-query")).clicked() { ui.ctx().data_mut(|data| data.insert_temp(clipboard, query.clone())); }
        if ui.add_enabled(can_move, egui::Button::new(t!("build-property-move-to-parent"))).clicked() { move_up = true; }
        if ui.button(t!("build-property-remove-query")).clicked() { remove = true; }
    });
    field(ui, &ff("Query Type"), |ui| {
        let before = query.kind;
        egui::ComboBox::from_id_salt("backend_query_type").width(ui.available_width() - 8.0)
            .selected_text(ff(query.kind.label())).show_ui(ui, |ui| {
                for kind in QueryKind::ALL { ui.selectable_value(&mut query.kind, kind, ff(kind.label())); }
            });
        if before != query.kind { *query = BackendQuery { kind: query.kind, ..Default::default() }; }
    });
    let sources = query_sources(&project, query.kind);
    let source_label = match query.kind { QueryKind::Api => "API Call Name", QueryKind::Supabase => "Table", QueryKind::Sqlite => "Query Name", _ => "Collection" };
    let before = query.source.clone();
    select(ui, &ff(source_label), &mut query.source, &sources.iter().map(String::as_str).collect::<Vec<_>>());
    if before != query.source { query.filters.clear(); query.orders.clear(); query.arguments.clear(); }
    if sources.is_empty() { ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorYellow), match query.kind {
        QueryKind::Api => t!("build-property-add-an-api-call-in-api-calls-first"), QueryKind::Supabase => t!("build-property-import-your-tables-in-supabase-settings-first"),
        QueryKind::Appwrite => t!("build-property-import-your-appwrite-collections-first"),
        QueryKind::Sqlite => t!("build-property-add-a-read-query-in-sqlite-settings-first"), _ => t!("build-property-create-a-collection-in-firestore-first"),
    }); }
    if matches!(query.kind, QueryKind::Collection | QueryKind::Supabase | QueryKind::Appwrite) {
        field(ui, &ff("Query Result"), |ui| {
            egui::ComboBox::from_id_salt("backend_result").selected_text(if query.single {
                if query.kind == QueryKind::Supabase { ff("Single Row") } else { ff("Single Document") }
            } else if query.kind == QueryKind::Supabase { ff("List of Rows") } else { ff("List of Documents") }).show_ui(ui, |ui| {
                ui.selectable_value(&mut query.single, false, if query.kind == QueryKind::Supabase { ff("List of Rows") } else { ff("List of Documents") });
                ui.selectable_value(&mut query.single, true, if query.kind == QueryKind::Supabase { ff("Single Row") } else { ff("Single Document") });
            });
        });
        if !query.single { field(ui, &ff("Limit (0 = no limit)"), |ui| { ui.add(egui::DragValue::new(&mut query.limit).range(0..=100000)); }); }
        let fields = query_fields(&project, query);
        fold(ui, "Filters", true, |ui| {
            if query.kind == QueryKind::Collection {
                ui.horizontal(|ui| { ui.selectable_value(&mut query.filter_any, false, "AND"); ui.selectable_value(&mut query.filter_any, true, "OR"); });
            }
            let mut remove = None;
            for (i, filter) in query.filters.iter_mut().enumerate() {
                ui.push_id(("filter", i), |ui| {
                    ui.horizontal(|ui| { ui.strong(t!("build-property-filter-n", number = (i + 1).to_string())); if ui.small_button("×").clicked() { remove = Some(i); } });
                    let before = filter.field.clone();
                    select(ui, &ff("Field"), &mut filter.field, &fields.iter().map(|v| v.name.as_str()).collect::<Vec<_>>());
                    if before != filter.field { if let Some(variable) = fields.iter().find(|v| v.name == filter.field) {
                        filter.value = Input::literal(variable.ty, "");
                    } }
                    let mut relations = vec!["Equal To", "Not Equal To", "Less Than", "Less Than Or Equal To", "Greater Than", "Greater Than Or Equal To", "In", "Not In"];
                    if query.kind == QueryKind::Collection { relations.extend(["Array Contains", "Array Contains Any"]); }
                    else if query.kind == QueryKind::Appwrite { relations.extend(["Contains", "Not Contains", "Starts With", "Ends With", "Search (Full-Text)", "Is Null", "Is Not Null"]); }
                    else { relations.extend(["Is", "Like", "ILike", "Contains", "Search (Full-Text)"]); }
                    select_named(ui, &ff("Relation"), &mut filter.relation, &relations);
                    if query.kind == QueryKind::Supabase && filter.relation == "Search (Full-Text)" {
                        select_named(ui, &ff("Search Type"), &mut filter.search_type, &["Websearch", "All Words", "Phrase", "Raw tsquery"]);
                        text(ui, &ff("Language"), &mut filter.language);
                    }
                    let list = ["In", "Not In", "Array Contains Any"].contains(&filter.relation.as_str())
                        || (query.kind == QueryKind::Supabase && filter.relation == "Contains");
                    if !matches!(filter.relation.as_str(), "Is Null" | "Is Not Null") {
                        input_ui_list(ui, &ff("Value"), &mut filter.value, &choices, list);
                    }
                    ui.separator();
                });
            }
            if let Some(index) = remove { query.filters.remove(index); }
            if ui.button(t!("build-property-add-filter")).clicked() { query.filters.push(QueryFilter::default()); }
        });
        fold(ui, "Ordering", true, |ui| {
            let mut remove = None;
            for (i, order) in query.orders.iter_mut().enumerate() {
                ui.push_id(("order", i), |ui| {
                    select(ui, &ff("Order By"), &mut order.field, &fields.iter().map(|v| v.name.as_str()).collect::<Vec<_>>());
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut order.descending, false, ff("Increasing"));
                        ui.selectable_value(&mut order.descending, true, ff("Decreasing"));
                        if ui.small_button("×").clicked() { remove = Some(i); }
                    });
                });
            }
            if let Some(index) = remove { query.orders.remove(index); }
            if ui.button(t!("build-property-add-order")).clicked() { query.orders.push(QueryOrder::default()); }
        });
        if query.kind == QueryKind::Collection {
            toggle(ui, "Single Time Query", &mut query.single_time);
            toggle(ui, "Hide Widget If No Match", &mut query.hide_if_empty);
            toggle(ui, "Ignore Empty Filter Values", &mut query.ignore_empty);
            toggle(ui, "Filter on Null Values", &mut query.filter_null);
        } else if query.kind == QueryKind::Appwrite {
            toggle(ui, "Hide Widget If No Match", &mut query.hide_if_empty);
            toggle(ui, "Ignore Empty Filter Values", &mut query.ignore_empty);
        }
        if !query.single {
            toggle(ui, "Enable Infinite Scroll", &mut query.infinite_scroll);
            if query.infinite_scroll {
                let mut page_size=query.effective_page_size();
                field(ui, &ff("Page Size"), |ui| { if ui.add(egui::DragValue::new(&mut page_size).range(1..=1000)).changed() { query.page_size=page_size; } });
            }
            if query.kind==QueryKind::Supabase || (query.kind==QueryKind::Collection && query.infinite_scroll) {
                toggle(ui,"Listen For Changes",&mut query.listen_for_changes);
                if query.kind==QueryKind::Collection {
                    ui.label(RichText::new(t!("build-property-keep-loaded-documents-up-to-date-new-or-deleted-items-do-not")).size(11.0).color(fullapp_theme::color(ui, Role::TextMuted)));
                }
            }
        }
    }
    if query.kind == QueryKind::Document { input_ui(ui, &ff("Document Reference"), &mut query.reference, &choices); toggle(ui, "Single Time Query", &mut query.single_time); }
    if query.kind == QueryKind::Algolia { input_ui(ui, &ff("Search Term"), &mut query.search, &choices); field(ui, &ff("Max Results"), |ui| { ui.add(egui::DragValue::new(&mut query.limit).range(0..=10000)); }); }
    if query.kind == QueryKind::Api {
        if let Some(call) = project.api_calls.iter().find(|call| call.name == query.source) {
            fold(ui, "Variables", true, |ui| {
                for variable in &call.variables {
                    let input = query.arguments.entry(variable.name.clone()).or_insert_with(|| Input::literal(variable.ty, &variable.default));
                    input_ui_list(ui, &variable.name, input, &choices, variable.is_list);
                }
                if call.variables.is_empty() { ui.label(RichText::new(t!("build-property-this-api-call-has-no-variables")).color(fullapp_theme::color(ui, Role::TextMuted))); }
            });
        }
    }
    if query.kind == QueryKind::Sqlite {
        let queries: Vec<crate::setting::integration::sqlite::SqlQuery> = setting::sqlite::READ_QUERIES.load(&project);
        if let Some(sql) = queries.iter().find(|sql| sql.name == query.source) {
            fold(ui, "Variables", true, |ui| {
                for variable in &sql.variables {
                    if let Some(name) = variable.first() {
                        let ty = match variable.get(1).map(String::as_str) { Some("Integer") => VarType::Integer, Some("Double") => VarType::Double, Some("Boolean") => VarType::Boolean, _ => VarType::String };
                        input_ui(ui, name, query.arguments.entry(name.clone()).or_insert_with(|| Input::literal(ty, "")), &choices);
                    }
                }
            });
        }
    }
    fold(ui, "Backend Query Loading Widget", false, |ui| query_widget_ui(ui, &mut query.loading, &project));
    if !query.single && query.kind != QueryKind::Document {
        toggle(ui, "Show Empty List Widget", &mut query.show_empty);
        if query.show_empty { fold(ui, "Empty List Widget", true, |ui| query_widget_ui(ui, &mut query.empty, &project)); }
    }
    fold(ui, "Query Cache Settings", false, |ui| {
        toggle(ui, "Enable Query Caching", &mut query.cache.enabled);
        if query.cache.enabled {
            select_named(ui, &ff("Scope"), &mut query.cache.scope, &["App Level", "Page Level"]);
            text(ui, &ff("Query Name"), &mut query.cache.name);
            input_ui(ui, &ff("Unique Key"), &mut query.cache.unique_key, &choices);
            input_ui(ui, &ff("Should Override Cache"), &mut query.cache.override_cache, &choices);
        }
    });
    for issue in query_errors(&project, query) { ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorYellow), issue); }
    ui.hyperlink_to(t!("build-property-backend-query-documentation"), "https://docs.flutterflow.io/resources/backend-query/");
    if remove { node.inspector.backend = None; }
    if move_up {
        let old_id=node.id;
        let query = node.inspector.backend.take();
        drop(node_part);
        let parent = editor.selected.and_then(|id| editor.root().and_then(|root| root.parent_of(id))).map(|(id, _)| id);
        if let Some(parent) = parent {
            if let Some(root)=editor.root_mut(){
                if let Some(node)=root.find_mut(parent){node.inspector.backend=query;}
                root.walk_mut(&mut |node| {
                    for binding in node.props.bindings.values_mut(){if binding.source==Source::BackendQuery&&binding.page==Some(old_id){binding.page=Some(parent);binding.name=format!("query{parent}");}}
                    if let Some(value)=node.inspector.dynamic.as_mut().and_then(|d|d.value.as_mut()){if value.source==Source::BackendQuery&&value.page==Some(old_id){value.page=Some(parent);value.name=format!("query{parent}");}}
                });
            }
        }
    }
}

fn query_widget_ui(ui: &mut Ui, widget: &mut QueryWidget, project: &Project) {
    select_named(ui, &ff("Loading Widget Type"), &mut widget.kind, &["Default", "Image", "Component"]);
    if widget.kind == "Default" { return; }
    toggle(ui, "View in UI Builder", &mut widget.view_in_builder);
    if widget.kind == "Image" {
        select_named(ui, &ff("Image Type"), &mut widget.image_type, &["Network", "Asset"]);
        if widget.image_type == "Asset" { select(ui, &ff("Image"), &mut widget.image, &project.assets.iter().map(String::as_str).collect::<Vec<_>>()); }
        else { text(ui, &ff("Image URL"), &mut widget.image); }
    } else {
        field(ui, &ff("Component"), |ui| {
            let selected = project.component(widget.component).map(|c| c.name.clone()).unwrap_or_else(|| t!("build-property-select-component"));
            egui::ComboBox::from_id_salt("query_widget_component").selected_text(selected).show_ui(ui, |ui| {
                for component in &project.components { ui.selectable_value(&mut widget.component, component.id, &component.name); }
            });
        });
    }
    field(ui, &ff("Width"), |ui| { ui.add(egui::DragValue::new(&mut widget.width).range(1.0..=4000.0).suffix(" px")); });
    field(ui, &ff("Padding"), |ui| { ui.add(egui::DragValue::new(&mut widget.padding).range(0.0..=200.0).suffix(" px")); });
    toggle(ui, "Center Image", &mut widget.center);
}

pub fn dynamic_panel(editor: &mut Editor, ui: &mut Ui) {
    let Some(node) = editor.selected_node().filter(|node| dynamic_configurable(node)) else { return };
    let id = node.id;
    ui.push_id(("dynamic_children", id), |ui| dynamic_settings(editor, ui));
}

fn dynamic_settings(editor: &mut Editor, ui: &mut Ui) {
    let choices = scoped_choices(editor);
    let Some(mut node_part) = editor.selected_node_mut() else { return };
    let node = &mut *node_part;
    if !dynamic_configurable(node) { return; }
    crate::editor::property::column_tabs::dynamic_children(ui, node, &choices);
}

fn state_draft_id() -> egui::Id { egui::Id::new("local_state_draft") }

pub fn local_state_audit(editor: &mut Editor, ctx: &egui::Context, name: &str) {
    let Some(page) = editor.page_mut() else { return };
    let owner = page.id;
    let field = |name: &str, ty: Option<VarType>, list: bool, open: bool, list_open: bool, default: &str| {
        let mut var = Variable::new(name, ty.unwrap_or(VarType::String), default);
        var.is_list = list;
        DraftField { var, typed: ty.is_some(), open, list_open }
    };
    let mut draft = StateDraft { owner, fields: vec![], type_menu: None, focus: None };
    match name {
        "R-page-state-draft" => { draft.fields.push(field("", None, false, true, false, "")); draft.focus = Some(0); }
        "R-page-state-type" => { draft.fields.push(field("", None, false, true, false, "")); draft.type_menu = Some(0); }
        "R-page-state-string" => draft.fields.push(field("parityTest", Some(VarType::String), false, true, false, "")),
        "R-page-state-list" => draft.fields.push(field("parityTest", Some(VarType::String), true, true, true, "[\"Hello World\"]")),
        "R-page-state-field" | "R-page-state-expanded" => {
            let mut var = Variable::new("parityTest", VarType::String, "[\"Hello World\"]");
            var.is_list = true;
            page.state = vec![var.clone()];
            draft.fields.push(DraftField { var, typed: true, open: name == "R-page-state-expanded", list_open: false });
        }
        _ => return,
    }
    ctx.data_mut(|d| d.insert_temp(state_draft_id(), draft));
}

fn lucide(glyph: char, size: f32, color: egui::Color32) -> RichText {
    RichText::new(glyph.to_string()).family(egui::FontFamily::Name("lucide-light".into())).size(size).color(color)
}

fn glyph_button(ui: &mut Ui, glyph: char, tip: &str) -> egui::Response {
    ui.add(egui::Button::new(lucide(glyph, 14.0, fullapp_theme::color(ui, Role::TextMuted))).frame(false)).on_hover_text(tip)
}

pub fn local_state_panel(editor: &mut Editor, ui: &mut Ui) {
    let component = matches!(editor.editing, Editing::Component(_));
    ui.add_space(5.0);
    ui.label(RichText::new(if component { t!("build-property-local-component-state-variables") } else { t!("build-property-local-page-state-variables") }).font(fullapp_ui::control::bold(13.5)).color(fullapp_theme::color(ui, Role::Text)));
    ui.add_space(4.0);
    fullapp_ui::control::toasts(ui.ctx());
    let mut types = crate::editor::data::values::type_names(&editor.project);
    types.extend(crate::editor::data::custom_classes::classes(&editor.project).into_iter().filter(|c| !c.is_enum).map(|c| format!("class:{}", c.name)));
    let owner = if component { editor.root_mut().map(|r| r.id).unwrap_or(0) } else { editor.page_mut().map(|p| p.id).unwrap_or(0) };
    let state = if component { &mut editor.root_mut().unwrap().inspector.component_state } else { &mut editor.page_mut().unwrap().state };
    let committed: Vec<DraftField> = state.iter().map(|v| DraftField { var: v.clone(), typed: true, open: false, list_open: false }).collect();
    let mut draft: StateDraft = ui.data(|d| d.get_temp(state_draft_id())).filter(|d: &StateDraft| d.owner == owner).unwrap_or(StateDraft { owner, fields: committed.clone(), type_menu: None, focus: None });
    let dirty = draft.fields.iter().map(|f| (&f.var, f.typed)).ne(committed.iter().map(|f| (&f.var, f.typed)));
    if draft.fields.is_empty() {
        ui.add_space(7.0);
        ui.add(egui::Label::new(RichText::new(if component { t!("build-property-no-state-variables-yet-add-a-field-to-store-values-in-this-c") } else { t!("build-property-no-state-variables-yet-add-a-field-to-store-values-on-this-p") }).size(12.5).color(fullapp_theme::color(ui, Role::TextMuted)).line_height(Some(18.0))).wrap());
        ui.add_space(4.0);
    }
    let names: Vec<String> = draft.fields.iter().map(|f| f.var.name.clone()).collect();
    let mut remove = None;
    let type_menu = draft.type_menu.take();
    let focus = draft.focus.take();
    for (i, field) in draft.fields.iter_mut().enumerate() {
        ui.push_id(("state_field", i), |ui| {
            egui::Frame::new().stroke(egui::Stroke::new(1.0, fullapp_theme::color(ui, Role::PanelFieldEdge))).corner_radius(10).show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if field.open {
                            ui.label(RichText::new(ff("State Field")).font(fullapp_ui::control::bold(13.0)).color(fullapp_theme::color(ui, Role::Text)));
                        } else {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.label(RichText::new(&field.var.name).font(fullapp_ui::control::bold(13.0)).color(fullapp_theme::color(ui, Role::Text)));
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    ui.label(lucide(field.var.ty.state_icon(), 12.0, fullapp_theme::color(ui, Role::TextMuted)));
                                    ui.label(RichText::new(state_type_label(&field.var)).size(12.0).color(fullapp_theme::color(ui, Role::TextMuted)));
                                });
                            });
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if glyph_button(ui, if field.open { '\u{e06d}' } else { '\u{e06f}' }, &if field.open { t!("build-property-collapse") } else { t!("build-property-expand") }).clicked() { field.open = !field.open; }
                            if glyph_button(ui, '\u{e18e}', &t!("delete")).clicked() { remove = Some(i); }
                        });
                    });
                });
                if !field.open { return; }
                let rule = ui.min_rect().bottom();
                ui.painter().hline(ui.min_rect().x_range(), rule, egui::Stroke::new(1.0, fullapp_theme::color(ui, Role::PanelFieldEdge)));
                egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 12, top: 10, bottom: 14 }).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    ui.label(RichText::new(ff("Field Name")).size(12.5).color(fullapp_theme::color(ui, Role::TextMuted)));
                    let name_edit = ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut field.var.name).vertical_align(egui::Align::Center));
                    if focus == Some(i) { name_edit.request_focus(); }
                    ui.add_space(8.0);
                    ui.label(RichText::new(ff("Description")).size(12.5).color(fullapp_theme::color(ui, Role::TextMuted)));
                    ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut field.var.description).vertical_align(egui::Align::Center));
                    ui.add_space(8.0);
                    ui.label(RichText::new(ff("Type")).size(12.5).color(fullapp_theme::color(ui, Role::TextMuted)));
                    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::click());
                    ui.painter().rect_stroke(rect, 8, egui::Stroke::new(1.0, fullapp_theme::color(ui, Role::PanelFieldEdge)), egui::StrokeKind::Inside);
                    if field.typed {
                        ui.painter().text(rect.left_center() + egui::vec2(16.0, 0.0), egui::Align2::CENTER_CENTER, field.var.ty.state_icon().to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui, Role::Text));
                        ui.painter().text(rect.left_center() + egui::vec2(32.0, 0.0), egui::Align2::LEFT_CENTER, ff(field.var.ty.label()), egui::FontId::proportional(13.0), fullapp_theme::color(ui, Role::Text));
                    } else {
                        ui.painter().text(rect.left_center() + egui::vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, t!("build-property-select-type"), egui::FontId::proportional(13.0), fullapp_theme::color(ui, Role::TextMuted));
                    }
                    ui.painter().text(rect.right_center() - egui::vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, "\u{e06d}", egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui, Role::TextMuted));
                    let popup_id = egui::Popup::default_response_id(&response);
                    if type_menu == Some(i) { egui::Popup::open_id(ui.ctx(), popup_id); }
                    egui::Popup::menu(&response).width(rect.width()).gap(7.0).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            for (ty, glyph) in VarType::STATE_TYPES {
                                let (row, hit) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::click());
                                if hit.hovered() || (field.typed && field.var.ty == ty) { ui.painter().rect_filled(row, 6, fullapp_theme::color(ui, Role::SurfaceRaised)); }
                                ui.painter().text(row.left_center() + egui::vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, glyph.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui, Role::TextMuted));
                                ui.painter().text(row.left_center() + egui::vec2(32.0, 0.0), egui::Align2::LEFT_CENTER, ff(ty.label()), egui::FontId::proportional(13.0), fullapp_theme::color(ui, Role::Text));
                                if hit.clicked() {
                                    if !field.typed || field.var.ty != ty { field.var.default.clear(); }
                                    field.var.ty = ty; field.typed = true; ui.close();
                                }
                            }
                        });
                    });
                    if matches!(field.var.ty, VarType::DataType | VarType::Enum) && field.typed {
                        let is_enum = field.var.ty == VarType::Enum;
                        select(ui, &if is_enum { ff("Enum") } else { ff("Data Type Name") }, &mut field.var.data_type,
                            &types.iter().filter(|name| name.starts_with("enum:") == is_enum && !name.starts_with("class:")).map(|name| name.trim_start_matches("enum:")).collect::<Vec<_>>());
                    }
                    if field.var.ty == VarType::CustomClass && field.typed {
                        select(ui, &ff("Class"), &mut field.var.data_type, &types.iter().filter_map(|name| name.strip_prefix("class:")).collect::<Vec<_>>());
                    }
                    ui.columns(2, |cols| {
                        let before = field.var.is_list;
                        crate::editor::property::square_check(&mut cols[0], &mut field.var.is_list, &ff("Is List"), Role::TextMuted);
                        if field.var.is_list != before { field.var.default.clear(); }
                        if field.typed && !field.var.is_list {
                            let mut nullable = !field.var.required;
                            if crate::editor::property::square_check(&mut cols[1], &mut nullable, &ff("Nullable"), Role::TextMuted).changed() { field.var.required = !nullable; }
                        }
                    });
                    if !field.typed { return; }
                    ui.add_space(4.0);
                    let required = field.var.required && !field.var.is_list;
                    ui.add_space(12.0);
                    ui.label(RichText::new(if required { ff("Initial Field Value (Required)") } else { ff("Initial Field Value (Optional)") }).size(12.5).color(fullapp_theme::color(ui, Role::TextMuted)));
                    let icon = field.var.ty.state_icon();
                    if field.var.is_list {
                        let (row, hit) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::click());
                        ui.painter().rect_stroke(row, 8, egui::Stroke::new(1.0, fullapp_theme::color(ui, Role::PanelFieldEdge)), egui::StrokeKind::Inside);
                        ui.painter().text(row.left_center() + egui::vec2(16.0, 0.0), egui::Align2::CENTER_CENTER, "\u{e106}", egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui, Role::TextMuted));
                        ui.painter().text(row.left_center() + egui::vec2(32.0, 0.0), egui::Align2::LEFT_CENTER, state_type_label(&field.var), egui::FontId::proportional(13.0), fullapp_theme::color(ui, Role::Text));
                        ui.painter().text(row.right_center() - egui::vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, if field.list_open { "\u{e06d}" } else { "\u{e06f}" }, egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui, Role::TextMuted));
                        if hit.clicked() { field.list_open = !field.list_open; }
                        if field.list_open {
                            ui.add_space(4.0);
                            let mut items: Vec<String> = serde_json::from_str::<Vec<serde_json::Value>>(&field.var.default).unwrap_or_default().into_iter()
                                .map(|v| v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string())).collect();
                            let before = items.clone();
                            let mut drop = None;
                            for (n, item) in items.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    ui.add_space(12.0);
                                    ui.label(RichText::new((n + 1).to_string()).size(12.5).color(fullapp_theme::color(ui, Role::TextMuted)));
                                    ui.add_space(8.0);
                                    egui::Frame::new().stroke(egui::Stroke::new(1.0, fullapp_theme::color(ui, Role::PanelFieldEdge))).corner_radius(8).inner_margin(egui::Margin::symmetric(8, 0)).show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(lucide(icon, 13.0, fullapp_theme::color(ui, Role::TextMuted)));
                                            ui.add_sized([ui.available_width() - 34.0, 30.0], egui::TextEdit::singleline(item).frame(false).vertical_align(egui::Align::Center));
                                        });
                                    });
                                    if glyph_button(ui, '\u{e18e}', &t!("build-property-delete-item")).clicked() { drop = Some(n); }
                                });
                            }
                            if let Some(n) = drop { items.remove(n); }
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                ui.add_space(24.0);
                                if ui.add(egui::Button::new(RichText::new(t!("build-property-add-item")).size(13.0).color(fullapp_theme::color(ui, Role::Text))).frame(false)).clicked() {
                                    items.push(match field.var.ty { VarType::String => "Hello World".into(), VarType::Integer | VarType::Double => "0".into(), VarType::Boolean => "false".into(), _ => String::new() });
                                }
                            });
                            if items != before { field.var.default = serde_json::to_string(&items).unwrap_or_default(); }
                            ui.add_space(8.0);
                        }
                    } else {
                        egui::Frame::new().stroke(egui::Stroke::new(1.0, fullapp_theme::color(ui, Role::PanelFieldEdge))).corner_radius(8).inner_margin(egui::Margin::symmetric(10, 0)).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(lucide(icon, 13.0, fullapp_theme::color(ui, Role::TextMuted)));
                                ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut field.var.default).frame(false).hint_text(ff(field.var.ty.label())).vertical_align(egui::Align::Center));
                            });
                        });
                    }
                    if !field.var.name.is_empty() && !valid_identifier(&field.var.name) { ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorYellow), t!("build-property-enter-a-valid-field-name")); }
                    if names.iter().filter(|name| **name == field.var.name).count() > 1 { ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorYellow), t!("build-property-this-field-name-is-already-in-use")); }
                });
            });
            ui.add_space(4.0);
        });
    }
    if let Some(i) = remove { draft.fields.remove(i); }
    if crate::editor::property::page_tabs::accent(ui, "add-state-field", Some(('\u{e13d}', "lucide-light")), &t!("build-property-add-field")).clicked() {
        draft.fields.push(DraftField { var: Variable::new("", VarType::String, ""), typed: false, open: true, list_open: false });
        draft.focus = Some(draft.fields.len() - 1);
    }
    if dirty {
        ui.add_space(10.0);
        let mut confirm = false; let mut cancel = false;
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let confirm_id = "state-confirm";
                confirm = crate::editor::property::page_tabs::button(ui, confirm_id, &t!("build-property-confirm"), true, 81.0).clicked();
                ui.add_space(8.0);
                let cancel_id = "state-cancel";
                cancel = crate::editor::property::page_tabs::button(ui, cancel_id, &t!("cancel"), false, 76.0).clicked();
            });
        });
        let valid = draft.fields.iter().all(|f| f.typed && valid_identifier(&f.var.name))
            && draft.fields.iter().all(|f| draft.fields.iter().filter(|g| g.var.name == f.var.name).count() == 1);
        if confirm && !valid { fullapp_ui::control::show_toast_kind(ui.ctx(), &t!("build-property-current-state-variable-fields-not-properly-set"), true); }
        if confirm && valid {
            *state = draft.fields.iter().map(|f| f.var.clone()).collect();
            for f in &mut draft.fields { f.open = false; }
        }
        if cancel { draft.fields = committed; }
    }
    ui.data_mut(|d| d.insert_temp(state_draft_id(), draft));
}

pub fn variables_ui(ui: &mut Ui, variables: &mut Vec<Variable>, types: &[String], base: &str) {
    variables_ui_with(ui, variables, types, base, false);
}

pub fn variables_ui_with(ui: &mut Ui, variables: &mut Vec<Variable>, types: &[String], base: &str, child_widget: bool) {
    let names: Vec<_> = variables.iter().map(|v| v.name.clone()).collect();
    let mut remove = None;
    for (i, variable) in variables.iter_mut().enumerate() {
        ui.push_id(i, |ui| {
            crate::studio::card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t!("build-property-field-n", number = (i + 1).to_string())).color(fullapp_theme::color(ui, Role::TextMuted)));
                    if ui.small_button(t!("delete")).clicked() { remove = Some(i); }
                });
                text(ui, &ff("Field Name"), &mut variable.name);
                field(ui, &ff("Data Type"), |ui| {
                    egui::ComboBox::from_id_salt("local_field_type").selected_text(ff(variable.ty.label())).show_ui(ui, |ui| {
                        for ty in VarType::ALL { ui.selectable_value(&mut variable.ty, ty, ff(ty.label())); }
                        if child_widget { ui.selectable_value(&mut variable.ty, VarType::ChildWidget, ff(VarType::ChildWidget.label())); }
                    });
                });
                if matches!(variable.ty, VarType::DataType | VarType::Enum) {
                    let is_enum = variable.ty == VarType::Enum;
                    select(ui, &if is_enum { ff("Enum") } else { ff("Data Type Name") }, &mut variable.data_type,
                        &types.iter().filter(|name| name.starts_with("enum:") == is_enum && !name.starts_with("class:")).map(|name| name.trim_start_matches("enum:")).collect::<Vec<_>>());
                }
                if variable.ty == VarType::CustomClass {
                    select(ui, &ff("Class"), &mut variable.data_type,
                        &types.iter().filter_map(|name| name.strip_prefix("class:")).collect::<Vec<_>>());
                }
                if variable.ty == VarType::ChildWidget {
                    variable.is_list = false;
                    return;
                }
                toggle(ui, "Is List", &mut variable.is_list);
                if variable.ty == VarType::Boolean && !variable.is_list {
                    let mut value = variable.default == "true";
                    if toggle_response(ui, &mut value) { variable.default = value.to_string(); }
                    ui.label(RichText::new(ff("Default Value")).size(11.5).color(fullapp_theme::color(ui, Role::TextMuted)));
                } else { text(ui, &if variable.is_list { ff("Default Value (JSON list)") } else { ff("Default Value") }, &mut variable.default); }
                if variable.is_list && !variable.default.is_empty() && serde_json::from_str::<Vec<serde_json::Value>>(&variable.default).is_err() {
                    ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorYellow), t!("build-property-enter-a-json-list"));
                }
                if !valid_identifier(&variable.name) { ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorYellow), t!("build-property-enter-a-valid-field-name")); }
                if names.iter().filter(|name| **name == variable.name).count() > 1 { ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorYellow), t!("build-property-this-field-name-is-already-in-use")); }
            });
        });
    }
    if let Some(index) = remove { variables.remove(index); }
    if ui.button(t!("build-property-plus-add-field")).clicked() {
        let index = (1..).find(|i| !names.contains(&format!("{base}{i}"))).unwrap();
        variables.push(Variable::new(&format!("{base}{index}"), VarType::String, ""));
    }
}

fn docs_label(ui: &mut Ui, row: egui::Rect, text: &str, info: Option<&str>, owner: u64, key: &'static str, ty: VarType, bindings: &mut crate::core::bindings::Bindings, choices: &[Choice]) {
    let t = ui.painter().text(row.left_center(), egui::Align2::LEFT_CENTER, ff(text), egui::FontId::proportional(13.0), fullapp_theme::color(ui, Role::BuildPropertyDocsLabel));
    let mut x = t.right() + 6.0;
    if let Some(info) = info {
        let r = egui::Rect::from_center_size(egui::pos2(x + 7.0, row.center().y), egui::vec2(14.0, 14.0));
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "\u{e0f9}", egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui, Role::TextMuted));
        ui.interact(r, ui.id().with(("docs-info", text)), egui::Sense::hover()).on_hover_text(info);
        x += 20.0;
    }
    crate::core::bindings::variable_button_at(ui, egui::Rect::from_min_size(egui::pos2(x - 2.0, row.center().y - 11.0), egui::vec2(20.0, 22.0)), text, owner, key, ty, bindings, choices);
}

pub fn documentation_panel(editor: &mut Editor, ui: &mut Ui) {
    let choices = scoped_choices(editor);
    crate::editor::property::column_tabs::documentation(editor, ui, &choices);
}

pub(crate) fn focus_border_rows(ui: &mut Ui, node: &mut Node, theme: &Theme, choices: &[Choice]) {
    let id = node.id;
    ui.spacing_mut().item_spacing.y = 0.0;
                let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), egui::Sense::hover());
                docs_label(ui, row, "Exclude Focus", None, id, "exclude_focus", VarType::Boolean, &mut node.props.bindings, &choices);
                let switch = egui::Rect::from_center_size(egui::pos2(row.right() - 17.0, row.center().y), egui::vec2(34.0, 20.0));
                crate::editor::property::toggle(&mut ui.new_child(egui::UiBuilder::new().max_rect(switch)), &mut node.inspector.exclude_focus)
                    .on_hover_text(t!("build-property-exclude-focus-tip"));
                let password = password_icon_focusable(node);
                let is_radio = node.kind == Kind::RadioButton;
                let focus = node.inspector.focus_border.get_or_insert_with(FocusBorder::default);
                let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), egui::Sense::hover());
                let t = ui.painter().text(row.left_center(), egui::Align2::LEFT_CENTER, if password { ff("Show Border on Focus (Password Visibility Icon)") } else { ff("Show Border on Focus") }, egui::FontId::proportional(13.0), fullapp_theme::color(ui, Role::BuildPropertyDocsLabel));
                ui.interact(t, ui.id().with("focus-border-tip"), egui::Sense::hover()).on_hover_text(if password {
                    t!("build-property-focus-border-password-tip")
                } else {
                    t!("build-property-focus-border-tip")
                });
                let switch = egui::Rect::from_center_size(egui::pos2(row.right() - 17.0, row.center().y), egui::vec2(34.0, 20.0));
                crate::editor::property::toggle(&mut ui.new_child(egui::UiBuilder::new().max_rect(switch)), &mut focus.show);
                if focus.show && is_radio {
                    ui.horizontal(|ui| {
                        ui.label(ff("Add border to text"));
                        crate::editor::property::toggle(ui, &mut focus.border_text).on_hover_text(t!("build-property-focus-border-text-tip"));
                    });
                }
                if focus.show {
                    ui.horizontal(|ui| {
                        ui.label(ff("Border Width"));
                        let mut set = focus.width.is_some();
                        if ui.checkbox(&mut set, "").changed() { focus.width = set.then_some(1.0); }
                        if let Some(w) = focus.width.as_mut() { ui.add(egui::DragValue::new(w).range(0.0..=20.0)); }
                    }).response.on_hover_text(t!("build-property-focus-border-width-tip"));
                    ui.horizontal(|ui| {
                        ui.label(ff("Border Color"));
                        crate::editor::property::color_field(ui, ("focus-border-color", id), &mut focus.color, &theme, true);
                    }).response.on_hover_text(t!("build-property-focus-border-color-tip"));
                    ui.horizontal(|ui| { ui.label(ff("Border Radius")); ui.add(egui::DragValue::new(&mut focus.radius).range(0.0..=200.0)); });
                    ui.horizontal(|ui| {
                        ui.label(ff("Border Style"));
                        let before = focus.style;
                        egui::ComboBox::from_id_salt(("focus-border-style", id)).selected_text(ff(focus.style.label())).show_ui(ui, |ui| {
                            for style in FocusBorderStyle::ALL { ui.selectable_value(&mut focus.style, style, ff(style.label())); }
                        }).response.on_hover_text(t!("build-property-focus-border-style-tip"));
                        if focus.style != before && focus.style.styled() {
                            focus.dash_length.get_or_insert(FOCUS_DASH_LENGTH);
                            focus.dash_gap.get_or_insert(FOCUS_DASH_GAP);
                        }
                    });
                    if focus.style.styled() {
                        if focus.style != FocusBorderStyle::Dotted {
                            if let Some(v) = focus.dash_length.as_mut() {
                                ui.horizontal(|ui| { ui.label(ff("Dash Length")); ui.add(egui::DragValue::new(v).range(0.0..=100.0)); })
                                    .response.on_hover_text(t!("build-property-focus-dash-length-tip"));
                            }
                        }
                        if let Some(v) = focus.dash_gap.as_mut() {
                            let label = if focus.style == FocusBorderStyle::Dotted { ff("Dot Spacing") } else { ff("Dash Gap") };
                            ui.horizontal(|ui| { ui.label(label); ui.add(egui::DragValue::new(v).range(0.0..=100.0)); })
                                .response.on_hover_text(t!("build-property-focus-dash-gap-tip"));
                        }
                    }
                    ui.horizontal(|ui| { ui.label(ff("Padding")); ui.add(egui::DragValue::new(&mut focus.padding).range(0.0..=200.0)); });
                }
}

pub(crate) fn target_node(editor: &mut Editor) -> Option<crate::core::edit::Part<'_, Node>> { target_mut(editor) }
pub fn advanced_ui(ui:&mut Ui,q:&str,node:&mut Node,choices:&[Choice]) {
    let fields=advanced_fields(node.kind);if fields.is_empty(){return;}
    if node.kind==Kind::TextField { return; }
    crate::editor::property::property_section(ui,q,"Additional Properties","keyboard input scroll axis overflow",|ui| {
        for f in fields {
            let (key,label,ty,default,options)=(f.key,f.label,f.ty,f.default,f.options);
            if key=="autofillHints" && !crate::widget::field::of(node).get("autocomplete").is_some_and(|i| i.value=="true") { ui.add_enabled_ui(false, |ui| select(ui,&ff(label),&mut String::new(),options)); continue; }
            if ty==crate::core::model::VarType::Boolean && options.is_empty() {
                let mut on = crate::widget::field::of(node).get(key).map(|i| i.value=="true").unwrap_or(default=="true");
                let before = on;
                toggle(ui,label,&mut on);
                if on!=before { crate::widget::field::write(&mut node.props, key, Input::literal(crate::core::model::VarType::Boolean,if on {"true"} else {"false"})); }
                continue;
            }
            ui.push_id(key,|ui| {
                let mut input=crate::widget::field::of(node).get(key).unwrap_or_else(||Input::literal(ty,default));
                let before=input.clone();
                if !options.is_empty(){select(ui,&ff(label),&mut input.value,options);}else{input_ui(ui,&ff(label),&mut input,choices);}
                if input!=before{crate::widget::field::write(&mut node.props, key, input);}
            });
        }
    });
}

pub fn additional_ui(ui: &mut Ui, q: &str, node: &mut Node) {
    if !additional_supported(node.kind) && node.inspector.additional_properties.is_empty() { return; }
    crate::editor::property::property_section(ui, q, "Additional Flutter Properties", "flutter", |ui| {
        use egui::{vec2, Color32, FontId, Stroke};
        const PITCH: f32 = 17.5;
        const GUTTER: f32 = 36.0;
        let mono = FontId::monospace(12.0);
        let grey = fullapp_theme::color(ui, Role::BuildPropertyCodeGrey);
        let lines = node.inspector.additional_properties.split('\n').count().max(1);
        egui::Frame::new().fill(fullapp_theme::color(ui, Role::BuildPropertyCodeFill)).stroke(Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPropertyCodeEdge)))
            .corner_radius(8).inner_margin(egui::Margin { left: 0, right: 0, top: 5, bottom: 5 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            let line = |ui: &mut Ui, text: &str, colour: Color32, indent: f32| {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), PITCH), egui::Sense::hover());
                ui.painter().text(r.left_center() + vec2(GUTTER + indent, 0.0), egui::Align2::LEFT_CENTER, text, mono.clone(), colour);
                r
            };
            let dart_type = fullapp_theme::color(ui, Role::BuildPropertyCodeType);
            line(ui, &format!("{}(", node.kind.dart_name()), dart_type, 0.0);
            let dots = line(ui, "...", grey, 14.0);
            let band = ui.painter().add(egui::Shape::Noop);
            let numbers = ui.painter().add(egui::Shape::Noop);
            let edit = ui.horizontal(|ui| {
                ui.add_space(GUTTER + 12.0);
                ui.add(egui::TextEdit::multiline(&mut node.inspector.additional_properties).frame(false).font(mono.clone())
                    .margin(egui::Margin::ZERO).desired_rows(lines).desired_width(f32::INFINITY))
            }).inner;
            let rows = egui::Rect::from_min_max(egui::pos2(dots.left() + GUTTER - 2.0, edit.rect.top()), egui::pos2(dots.right(), edit.rect.top() + PITCH * lines as f32));
            ui.painter().set(band, egui::Shape::rect_filled(rows, 0, fullapp_theme::color(ui, Role::BuildPropertyCodeBand)));
            let mut digits = vec![];
            for i in 0..lines {
                let y = rows.top() + PITCH * (i as f32 + 0.5);
                digits.push(ui.ctx().fonts_mut(|f| egui::Shape::text(f, egui::pos2(dots.left() + GUTTER - 10.0, y), egui::Align2::RIGHT_CENTER, (i + 1).to_string(), mono.clone(), fullapp_theme::color(ui, Role::BuildPropertyCodeDigits))));
            }
            ui.painter().set(numbers, egui::Shape::Vec(digits));
            ui.painter().line_segment([egui::pos2(dots.left() + GUTTER + 2.0, dots.top() + 2.0), egui::pos2(dots.left() + GUTTER + 2.0, rows.bottom())], Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPropertyCodeGutter)));
            line(ui, ")", grey, 0.0);
        });
        for error in additional_errors(node.kind, &node.inspector.additional_properties) { ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorRed), error); }
        ui.add_space(4.0);
        ui.label(RichText::new(t!("build-property-additional-properties-help")).color(fullapp_theme::color(ui, Role::TextMuted)).size(11.5));
    });
}

pub fn list_values(dynamic: &DynamicChildren, project: &Project, runtime: &crate::render::Runtime) -> Option<Vec<serde_json::Value>> {
    let binding = dynamic.value.as_ref()?;
    let value = crate::editor::data::variable_sources::evaluate(binding, Some(project), runtime, egui::Vec2::ZERO, false).or_else(|| {
        let vars: Vec<&Variable> = match binding.source {
            Source::PageState | Source::PageParameter => project.pages.iter().filter(|p| binding.page.is_none_or(|id| p.id == id))
                .flat_map(|p| if binding.source == Source::PageState { &p.state } else { &p.params }).collect(),
            Source::ComponentState | Source::ComponentParameter => project.components.iter().filter(|c| binding.page.is_none_or(|id| c.id == id))
                .flat_map(|c| if binding.source == Source::ComponentState { &c.root.inspector.component_state } else { &c.root.inspector.component_parameters }).collect(),
            _ => vec![],
        };
        vars.iter().find(|v| v.name == binding.name).map(|v| v.default.clone())
            .or_else(|| (binding.source == Source::BackendQuery).then(String::new))
    })?;
    if value.trim().is_empty() { return Some(vec![]); }
    let mut json: serde_json::Value = serde_json::from_str(&value).ok()?;
    if binding.source == Source::BackendQuery {
        let path = binding.args.get("path").map(|arg| arg.value.as_str()).unwrap_or("$");
        for key in path.trim_start_matches('$').trim_start_matches('.').split('.').filter(|s| !s.is_empty()) {
            json = json.get(key)?.clone();
        }
    }
    let mut values = json.as_array()?.clone();
    if dynamic.max_items > 0 { values.truncate(dynamic.max_items as usize); }
    Some(values)
}

pub fn expand_dynamic(node: &Node, project: &Project, runtime: &crate::render::Runtime) -> Option<Node> {
    let dynamic = node.inspector.dynamic.as_ref()?;
    if !dynamic_supported(node.kind) || dynamic_name_error(&dynamic.variable).is_some() { return None; }
    if node.kind == Kind::PaginatedDataTable { return None; }
    let values = list_values(dynamic, project, runtime)?;
    let template = node.children.first()?;
    let mut expanded = node.clone();
    expanded.inspector.dynamic = None;
    expanded.children = values.iter().take(1000).enumerate().map(|(index, value)| bind_item(template, node.id, &dynamic.variable, index, value)).collect();
    Some(expanded)
}

pub fn animations_panel(canvas: &mut CanvasView, preview: &mut PreviewState, editor: &mut Editor, ui: &mut Ui) {
    if editor.selected.is_none() {
        let text = if matches!(editor.editing, Editing::Component(_)) { t!("build-property-animations-not-allowed-for-component") } else { t!("build-property-animations-not-allowed-for-scaffold") };
        crate::editor::property::page_tabs::banner(ui, &text);
        return;
    }
    crate::editor::property::animation::panel(canvas, preview, editor, ui);
}

pub fn animation_number(animation: &Animation, key: &str, default: f32, project: &Project, runtime: &crate::render::Runtime) -> f32 {
    animation.settings.values.get(key).and_then(|input| input.variable.as_ref().and_then(|b|
        crate::editor::data::variable_sources::evaluate(b, Some(project), runtime, egui::Vec2::ZERO, false)).or_else(|| Some(input.value.clone())))
        .and_then(|v| v.parse::<f32>().ok()).filter(|value| value.is_finite()).unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_appwrite_collection_offers_the_appwrite_query_kind() {
        let mut p = Project::blank("Appwrite query");
        p.data_types.push(crate::core::model::DataType { name: "todos".into(), fields: vec![crate::core::model::Variable::new("title", VarType::String, "")], folder: "Appwrite".into() });
        let kinds = window_kinds(&p);
        assert!(kinds.iter().any(|(name, kind)| *name == "Appwrite Query" && *kind == Some(QueryKind::Appwrite)), "{kinds:?}");
        assert_eq!(query_sources(&p, QueryKind::Appwrite), vec!["todos"]);
        let query = BackendQuery { kind: QueryKind::Appwrite, source: "todos".into(), ..Default::default() };
        assert_eq!(query_fields(&p, &query).iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), vec!["title"]);
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        app.project.setup().data_types.push(crate::core::model::DataType { name: "todos".into(), fields: vec![crate::core::model::Variable::new("title", VarType::String, "")], folder: "Appwrite".into() });
        app.right = RightTab::BackendQuery;
        app.selected_node_mut().unwrap().inspector.backend = Some(query);
        let output = frame(&ctx, &mut app, vec![]);
        let texts: Vec<String> = output.shapes.iter().filter_map(|s| if let egui::Shape::Text(t) = &s.shape { Some(t.galley.job.text.clone()) } else { None }).collect();
        for expected in ["List of Documents", "Limit (0 = no limit)", "Filters", "Ordering"] {
            assert!(texts.iter().any(|t| t == expected), "Missing {expected} in {texts:?}");
        }
    }

    #[test]
    fn recovered_effects_export_their_units_and_keep_saved_units() {
        let mut node=Node::new(Kind::Text);
        node.animations=vec![new_animation(Effect::Shake,AnimTrigger::OnPageLoad),new_animation(Effect::Tint,AnimTrigger::OnPageLoad),new_animation(Effect::Flip,AnimTrigger::OnPageLoad)];
        let code=crate::editor::property::inspector_export::animation_groups(&node,&Project::blank("Verified animations"));
        assert!(code.contains("'duration': 1000.0"));
        assert!(code.contains("'hz': 10.0"));assert!(code.contains("'color': Colors.black"));
        assert!(code.contains("'end': 100.0"));assert!(code.contains("'begin': 1.0, 'end': 2.0"));
        let mut complete=node.clone();complete.animations=Effect::ALL.into_iter().map(|effect|new_animation(effect,AnimTrigger::OnPageLoad)).collect();
        std::fs::write(crate::repo::root().join("target/inspector-deep-effects.txt"),crate::editor::property::inspector_export::animation_groups(&complete,&Project::blank("Effects probe"))).unwrap();
        let mut legacy:Animation=serde_json::from_str(r#"{"trigger":"OnPageLoad","effect":"Tint","delay_ms":0,"duration_ms":600,"settings":{"curve":"Linear","values":{}}}"#).unwrap();
        assert!(!legacy.settings.original_units);assert_eq!(animation_fields_for(&legacy)[1].2,1.0);
        legacy.effect=Effect::Flip;assert!(animation_fields_for(&legacy).iter().any(|f|f.0=="beginX"));
        let ctx=egui::Context::default();let mut app=app(&ctx);
        app.selected_node_mut().unwrap().animations=node.animations;
        app.right=RightTab::Animations;let _=frame(&ctx,&mut app,vec![]);
        assert_eq!(app.selected_node().unwrap().animations[0].duration_ms,1000);
    }
    #[test]
    fn paginated_query_paint_preserves_the_listening_choice_and_size_fallback() {
        let ctx=egui::Context::default();let mut app=app(&ctx);app.right=RightTab::BackendQuery;
        app.selected_node_mut().unwrap().inspector.backend=Some(BackendQuery{infinite_scroll:true,page_size:0,listen_for_changes:false,..Default::default()});
        let _=frame(&ctx,&mut app,vec![]);
        let q=app.selected_node().unwrap().inspector.backend.as_ref().unwrap();
        assert!(!q.listen_for_changes);assert_eq!(q.page_size,0);assert_eq!(q.effective_page_size(),25);
        let code=crate::export::codegen::page_file(&app.project,&app.project.pages[0]).text;
        assert!(code.contains("pageSize: 25"));
    }
    #[test]
    fn native_curve_samples_are_available_for_comparison_with_flutter() {
        assert!((curve("Ease In",0.5)-0.31640625).abs()<0.00001);
        assert!((curve("Ease Out",0.5)-0.68359375).abs()<0.00001);
        assert!((curve("Ease In Out",0.25)-0.1291619).abs()<0.001);
        let values:Vec<_>=ANIMATION_CURVES.iter().map(|name|serde_json::json!({"curve":name,"samples":(0..=100).map(|i|curve(name,i as f32/100.0)).collect::<Vec<_>>()})).collect();
        std::fs::write(crate::repo::root().join("target/inspector-deep-curves.json"),serde_json::to_string(&values).unwrap()).unwrap();
    }
    fn app(ctx:&egui::Context)->FlowApp {
        let mut app=FlowApp::for_test_sample(ctx);
        crate::gate::audit::setup_object_inspector(&mut app,"Object-Properties");app
    }
    fn frame(ctx:&egui::Context,app:&mut FlowApp,events:Vec<egui::Event>)->egui::FullOutput {
        ctx.run(egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(360.0,1000.0))),events,..Default::default()},|ctx| {
            egui::CentralPanel::default().show(ctx,|ui|crate::editor::property::panel(app,ui));
        })
    }
    fn click(ctx:&egui::Context,app:&mut FlowApp,label:&str) {
        let mut position=None;
        for _ in 0..3 {
            let output=frame(ctx,app,vec![]);
            position=output.shapes.iter().rev().find_map(|shape|match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text==label && shape.clip_rect.contains(text.pos+text.galley.size()/2.0)=>Some(text.pos+text.galley.size()/2.0),_=>None,
            });
        }
        let pos=position.unwrap_or_else(||{let o=frame(ctx,app,vec![]);let t:Vec<String>=o.shapes.iter().filter_map(|s|match &s.shape{egui::Shape::Text(t)=>Some(format!("{}@{:?}",t.galley.job.text,t.pos)),_=>None}).collect();panic!("Missing visible control: {label} in {t:?}")});
        for pressed in [true,false]{let _=frame(ctx,app,vec![egui::Event::PointerMoved(pos),egui::Event::PointerButton{pos,button:egui::PointerButton::Primary,pressed,modifiers:egui::Modifiers::NONE}]);}
    }
    #[test]
    fn context_tabs_and_triggers_follow_the_selected_type() {
        let ctx=egui::Context::default();let mut app=app(&ctx);
        assert!(tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::BackendQuery));
        assert!(!tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::DynamicChildren||*tab==RightTab::LocalState));
        app.selected=Some(app.project.pages[0].root.children[1].id);
        assert!(tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::DynamicChildren));
        app.selected=None;
        assert!(tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::LocalState));
        assert!(tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::Animations));
        assert!(!tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::Documentation));
        assert_eq!(triggers(&Node::new(Kind::TextField)),vec![Trigger::OnChanged,Trigger::OnSubmit,Trigger::OnFocusChange]);
        assert_eq!(triggers(&Node::new(Kind::Checkbox)),vec![Trigger::OnToggledOn,Trigger::OnToggledOff]);
        assert!(triggers(&Node::new(Kind::Spacer)).is_empty());
    }
    #[test]
    fn dynamic_children_properties_follow_selection_and_keep_each_widgets_settings() {
        let ctx=egui::Context::default();let mut app=app(&ctx);
        app.prop_query.clear();
        let visible = |output:&egui::FullOutput,label:&str| output.shapes.iter().any(|shape|
            matches!(&shape.shape,egui::Shape::Text(text) if text.galley.job.text==label
                && shape.clip_rect.contains(text.pos+text.galley.size()/2.0)));
        let original=app.project.clone();
        assert!(!visible(&frame(&ctx,&mut app,vec![]),"Generate Dynamic Children"));
        let configured=app.project.pages[0].root.children[1].id;
        app.selected=Some(configured);
        app.right=RightTab::DynamicChildren;
        for _ in 0..3 {let _=frame(&ctx,&mut app,vec![]);}
        assert!(visible(&frame(&ctx,&mut app,vec![]),"Variable Name"),
            "Selecting a compatible widget must reveal its Dynamic Children settings in its tab");
        assert_eq!(app.project,original,"Selection must not change the project");

        let mut second=Node::new(Kind::ListView);second.name="SecondList".into();
        let second_id=second.id;app.project.setup().pages[0].root.children.push(second);
        app.selected=Some(second_id);
        assert!(visible(&frame(&ctx,&mut app,vec![]),"Generating Children from Variable"));
        assert!(app.selected_node().unwrap().inspector.dynamic.is_none());
        assert_eq!(app.root().unwrap().find(configured).unwrap().inspector.dynamic,
            original.pages[0].root.children[1].inspector.dynamic);
        app.selected=Some(configured);
        assert_eq!(app.selected_node().unwrap().inspector.dynamic.as_ref().unwrap().variable,"category");
        app.right=RightTab::DynamicChildren;
        app.selected=Some(app.project.pages[0].root.children[0].id);
        let output=frame(&ctx,&mut app,vec![]);
        assert!(app.right==RightTab::Properties);
        assert!(!visible(&output,"Generate Dynamic Children"));
        assert!(!visible(&output,"Variable Name"));
        app.selected=None;
        assert!(!visible(&frame(&ctx,&mut app,vec![]),"Generate Dynamic Children"));
        assert!(app.root().unwrap().find(configured).unwrap().inspector.dynamic.is_some());
    }
    #[test]
    fn dynamic_children_controls_are_limited_to_supported_selections() {
        let ctx=egui::Context::default();let mut app=app(&ctx);app.prop_query.clear();
        for kind in crate::core::model::PALETTE.iter().flat_map(|category|category.kinds.iter()).copied()
            .chain([Kind::ComponentRef,Kind::CustomWidget,Kind::DataTable]) {
            let supported=matches!(kind,Kind::Column|Kind::Row|Kind::Flex|Kind::Stack|Kind::ListView|Kind::GridView|
                Kind::PageView|Kind::Wrap|Kind::StaggeredView|Kind::Carousel|Kind::SwipeableStack|Kind::PaginatedDataTable|
                Kind::StickyHeader);
            let node=Node::new(kind);let id=node.id;
            app.project.setup().pages[0].root.children=vec![node];app.selected=Some(id);
            app.right=RightTab::DynamicChildren;
            let output=frame(&ctx,&mut app,vec![]);
            let has_controls=output.shapes.iter().any(|shape|
                matches!(&shape.shape,egui::Shape::Text(text) if text.galley.job.text=="Generating Children from Variable"));
            if kind != Kind::PaginatedDataTable { assert_eq!(has_controls,supported,"{}",kind.label()); }
            assert_eq!(tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::DynamicChildren),supported);
            let output=ctx.run(Default::default(),|ctx|{
                egui::CentralPanel::default().show(ctx,|ui|dynamic_panel(&mut app,ui));
            });
            assert_eq!(output.shapes.iter().any(|shape|
                matches!(&shape.shape,egui::Shape::Text(text) if text.galley.job.text=="Generating Children from Variable")),supported);
        }
        app.selected=None;
        let output=ctx.run(Default::default(),|ctx|{
            egui::CentralPanel::default().show(ctx,|ui|dynamic_panel(&mut app,ui));
        });
        assert!(output.shapes.is_empty()||!output.shapes.iter().any(|shape|matches!(&shape.shape,egui::Shape::Text(_))));
    }
    #[test]
    fn original_list_query_predicate_updates_both_inspectors_without_erasing_saved_generator() {
        let ctx=egui::Context::default();let mut app=app(&ctx);app.prop_query.clear();
        app.selected=Some(app.project.pages[0].root.children[1].id);
        let generator=app.selected_node().unwrap().inspector.dynamic.clone();
        for (kind,single,expected) in [(QueryKind::Collection,false,false),(QueryKind::Collection,true,true),
            (QueryKind::Supabase,false,false),(QueryKind::Supabase,true,true),
            (QueryKind::Appwrite,false,false),(QueryKind::Appwrite,true,true),(QueryKind::Algolia,false,false),
            (QueryKind::Sqlite,false,false),(QueryKind::Document,false,true),(QueryKind::Api,false,true)] {
            app.selected_node_mut().unwrap().inspector.backend=Some(BackendQuery{kind,single,..Default::default()});
            app.right=RightTab::DynamicChildren;
            for _ in 0..3 {let _=frame(&ctx,&mut app,vec![]);}
            let output=frame(&ctx,&mut app,vec![]);
            let visible=output.shapes.iter().any(|shape|matches!(&shape.shape,egui::Shape::Text(text)
                if text.galley.job.text=="Variable Name"&&shape.clip_rect.contains(text.pos+text.galley.size()/2.0)));
            assert_eq!(visible,expected,"{kind:?}, single={single}");
            assert_eq!(tabs(&app).iter().any(|(tab,_,_)|*tab==RightTab::DynamicChildren),expected);
            assert_eq!(app.selected_node().unwrap().inspector.dynamic,generator);
        }
    }
    #[test]
    fn original_signed_maximum_drives_real_input_preview_export_and_legacy_projects() {
        let ctx=egui::Context::default();let mut app=app(&ctx);app.prop_query.clear();
        app.selected=Some(app.project.pages[0].root.children[1].id);
        app.right=RightTab::DynamicChildren;
        for _ in 0..3 {let _=frame(&ctx,&mut app,vec![]);}
        let id=egui::Id::new(("dynamic_max_items",app.selected.unwrap()));
        let position=ctx.read_response(id).unwrap().rect.center();
        for pressed in [true,false] {let _=frame(&ctx,&mut app,vec![egui::Event::PointerMoved(position),
            egui::Event::PointerButton{pos:position,button:egui::PointerButton::Primary,pressed,modifiers:Default::default()}]);}
        for value in ["-","7"] {let _=frame(&ctx,&mut app,vec![egui::Event::Text(value.into())]);}
        click(&ctx,&mut app,"Save");
        assert_eq!(app.selected_node().unwrap().inspector.dynamic.as_ref().unwrap().max_items,-7);
        let runtime=crate::render::Runtime::from_project(&app.project);
        for (text,limit,count) in [("",0,3),("not a number",0,3),("-7",-7,3),("0",0,3),
            ("2",2,2),("100001",100001,3),("9223372036854775807",i64::MAX,3)] {
            app.selected_node_mut().unwrap().inspector.dynamic.as_mut().unwrap().set_max_items_text(text);
            let node=app.selected_node().unwrap();
            let dynamic=node.inspector.dynamic.as_ref().unwrap();
            assert_eq!(dynamic.max_items,limit);
            assert_eq!(expand_dynamic(node,&app.project,&runtime).unwrap().children.len(),count);
            let code=crate::export::codegen::page_file(&app.project,&app.project.pages[0]).text;
            assert_eq!(code.contains(&format!(".take({limit}).toList()")),limit>0);
            let restored:Project=serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
            assert_eq!(restored,app.project);
        }
        assert_eq!(DynamicChildren::default().variable,"");
        let legacy:DynamicChildren=serde_json::from_str(r#"{"variable":"legacyItem","max_items":4294967295}"#).unwrap();
        assert_eq!(legacy.max_items,4294967295);
        assert_eq!(serde_json::from_str::<DynamicChildren>(r#"{}"#).unwrap().max_items_text(),"");
        for name in ["a","a__b","_ab","ab_","class","CLASS","LatLng","parentReference"] {
            assert!(dynamic_name_error(name).is_some(),"{name}");
        }
        for name in ["item","productName","item_2"] {assert!(dynamic_name_error(name).is_none(),"{name}");}
    }
    #[test]
    fn pointer_actions_add_copy_paste_remove_queries_and_local_fields() {
        let ctx=egui::Context::default();let mut app=app(&ctx);
        click(&ctx,&mut app,"\u{e902}");assert!(app.right==RightTab::BackendQuery);
        if !app.project.api_calls.iter().any(|c|c.name=="getItems") { app.project.setup().api_calls.push(crate::editor::data::schema::ApiCall { name: "getItems".into(), ..Default::default() }); }
        click(&ctx,&mut app,"Add Query");assert!(app.selected_node().unwrap().inspector.backend.is_none());
        click(&ctx,&mut app,"\u{e06d}");click(&ctx,&mut app,"API Call");click(&ctx,&mut app,"Select…");click(&ctx,&mut app,"getItems");click(&ctx,&mut app,"Confirm");
        assert!(app.selected_node().unwrap().inspector.backend.is_some());
        click(&ctx,&mut app,"Copy Query");click(&ctx,&mut app,"Remove Query");
        assert!(app.selected_node().unwrap().inspector.backend.is_none());
        click(&ctx,&mut app,"Paste Backend Query");assert!(app.selected_node().unwrap().inspector.backend.is_some());
        app.selected=None;app.right=RightTab::LocalState;let count=app.page().unwrap().state.len();
        click(&ctx,&mut app,"Add Field");assert_eq!(app.page().unwrap().state.len(),count);
        let _=frame(&ctx,&mut app,vec![]);
        let _=frame(&ctx,&mut app,vec![egui::Event::Text("parityTest".into())]);
        click(&ctx,&mut app,"Select type");click(&ctx,&mut app,"String");
        click(&ctx,&mut app,"Confirm");
        assert_eq!(app.page().unwrap().state.len(),count+1);
        assert_eq!(app.page().unwrap().state.last().unwrap().name,"parityTest");
    }
    #[test]
    fn saved_projects_roundtrip_and_old_projects_get_empty_new_panels() {
        let mut project=crate::gate::audit::object_project();
        let node=&mut project.pages[0].root.children[0];
        node.inspector.documentation="A documented title".into();node.inspector.semantic_label="Category title".into();
        node.inspector.backend=Some(BackendQuery{kind:QueryKind::Api,source:"GetProducts".into(),..Default::default()});
        node.animations.push(Animation{trigger:AnimTrigger::OnPageLoad,effect:Effect::Fade,delay_ms:25,duration_ms:700,settings:Default::default()});
        let serialized=serde_json::to_string(&project).unwrap();
        assert_eq!(project,serde_json::from_str::<Project>(&serialized).unwrap());
        let mut old=serde_json::to_value(Node::new(Kind::Text)).unwrap();old.as_object_mut().unwrap().remove("inspector");
        let old:Node=serde_json::from_value(old).unwrap();assert_eq!(old.inspector,Inspector::default());
        let old:Animation=serde_json::from_str(r#"{"trigger":"OnPageLoad","effect":"Fade","delay_ms":0,"duration_ms":600}"#).unwrap();assert_eq!(old.settings,AnimationSettings::default());
    }
    #[test]
    fn dynamic_children_expand_real_list_values_respect_limits_and_remap_on_duplicate() {
        let project=crate::gate::audit::object_project();let original=&project.pages[0].root.children[1];
        let runtime=crate::render::Runtime::from_project(&project);
        let mut limited=original.clone();limited.inspector.dynamic.as_mut().unwrap().max_items=2;
        let expanded=expand_dynamic(&limited,&project,&runtime).unwrap();assert_eq!(expanded.children.len(),2);
        assert_eq!(crate::core::bindings::resolve_in(&expanded.children[0].props,Some(&project),&runtime,egui::Vec2::ZERO,false).text(),"Design");
        assert_eq!(crate::core::bindings::resolve_in(&expanded.children[1].props,Some(&project),&runtime,egui::Vec2::ZERO,false).text(),"Build");
        let duplicate=original.cloned_fresh();assert_ne!(duplicate.id,original.id);
        assert_eq!(duplicate.children[0].props.bindings["text"].page,Some(duplicate.id));
        let mut runtime=runtime;runtime.app_state.insert("categories".into(),"[]".into());
        assert!(expand_dynamic(original,&project,&runtime).unwrap().children.is_empty());
    }
    #[test]
    fn additional_arguments_preserve_positional_parameters_and_reject_managed_fields() {
        let result=insert_additional("Text('Hello (world)', style: a),",Kind::Text,"softWrap: false,");
        assert!(result.starts_with("Text('Hello (world)', style: a,"));assert!(result.contains("softWrap: false,"));
        assert!(additional_errors(Kind::Text,"softWrap: false,").is_empty());
        assert!(!additional_errors(Kind::Text,"child: Text('bad'),").is_empty());
        assert!(!additional_errors(Kind::Text,"softWrap: true,\nsoftWrap: false,").is_empty());
        assert!(!additional_supported(Kind::Button));
        let list=insert_additional("ListView(\n  padding: EdgeInsets.zero,\n  children: [Text('a, (b'), Container(width: 1)].divide(x),\n),",Kind::ListView,"primary: true,");
        assert_eq!(list,"ListView(\n  padding: EdgeInsets.zero,\n  primary: true,\n  children: [Text('a, (b'), Container(width: 1)].divide(x),\n),");
        let builder=insert_additional("ListView.builder(itemBuilder: (context, i) => Text(i), itemCount: 2)",Kind::ListView,"primary: true,");
        assert!(builder.ends_with("itemCount: 2,\nprimary: true,\n)"),"{builder}");
    }
    #[test]
    fn export_fixture_exercises_dynamic_data_components_queries_effects_and_callbacks() {
        use crate::core::bindings::{Binding, Source};
        let mut project=crate::gate::audit::object_project();setting::supabase::ENABLED.set(&mut project, false);
        let title=&mut project.pages[0].root.children[0];
        title.inspector.documentation="Category chooser".into();title.inspector.semantic_label="Explore categories".into();title.inspector.testing_key="categoryTitle".into();title.inspector.additional_properties="softWrap: false,".into();
        title.animations.push(Animation{trigger:AnimTrigger::OnPageLoad,effect:Effect::Fade,delay_ms:0,duration_ms:600,settings:Default::default()});
        project.api_calls[0].url="http://127.0.0.1:50439/products".into();
        let mut products=Node::new(Kind::Column).kids(vec![Node::new(Kind::Text)]);
        products.inspector.backend=Some(BackendQuery{kind:QueryKind::Api,source:"GetProducts".into(),..Default::default()});
        let mut value=Binding::new(Source::BackendQuery,format!("query{}",products.id));value.page=Some(products.id);
        products.inspector.dynamic=Some(DynamicChildren{variable:"product".into(),value:Some(value),max_items:2});
        let mut item=Binding::new(Source::DynamicItem,"product.name");item.page=Some(products.id);item.ty=Some(VarType::String);
        products.children[0].props.bindings.insert("text".into(),item);project.pages[0].root.children.push(products);
        let mut input=Node::new(Kind::TextField);*input.props.label_mut()="Your name".into();
        crate::widget::field::write(&mut input.props, "keyboardType", Input::literal(VarType::String,"emailAddress"));
        crate::widget::field::write(&mut input.props, "autofocus", Input::literal(VarType::Boolean,"false"));
        crate::widget::field::write(&mut input.props, "maxLength", Input::literal(VarType::Integer,"120"));
        input.flows.push(ActionFlow{trigger:Trigger::OnSubmit,actions:vec![Action::ShowSnackBar{message:"Submitted".into(),millis:4000}]});
        project.pages[0].root.children.push(input);
        let mut component_binding=Binding::new(Source::ComponentParameter,"title");component_binding.page=Some(project.components[0].id);component_binding.ty=Some(VarType::String);
        project.components[0].root.children[0].props.bindings.insert("text".into(),component_binding);
        let mut instance=Node::new(Kind::ComponentRef);*instance.props.component_mut()=project.components[0].id;
        instance.inspector.component_arguments.insert("title".into(),Input::literal(VarType::String,"Reusable product card"));project.pages[0].root.children.push(instance);
        let code=crate::export::codegen::page_file(&project,&project.pages[0]).text;
        for expected in ["BackendQuery(","FullAnimatedWidget(","List<Widget>.generate","categoryIndex","ValueKey('categoryTitle')","Semantics(label:","softWrap: false,","onFieldSubmitted:","keyboardType: TextInputType.emailAddress","maxLength: 120","ProductCard(title: 'Reusable product card')"] {assert!(code.contains(expected),"Missing {expected}");}
        let directory=crate::repo::root().join("target/inspector-runtime-check");
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("project.json"),serde_json::to_string_pretty(&project).unwrap()).unwrap();
        crate::export::codegen::export(&project,&directory).unwrap();
        let mut complete=project;
        setting::supabase::ENABLED.set(&mut complete, true);
        for kind in QueryKind::ALL {
            let mut page=Page::new(&format!("Query{:?}",kind));
            page.root.inspector.backend=Some(BackendQuery{kind,source:if matches!(kind,QueryKind::Api|QueryKind::Sqlite){"GetProducts".into()}else{"products".into()},..Default::default()});
            page.root.children=vec![Node::new(Kind::Text)];complete.pages.push(page);
        }
        for effect in Effect::ALL {let mut node=Node::new(Kind::Text);*node.props.text_mut()=effect.label().into();node.animations.push(new_animation(effect,AnimTrigger::OnPageLoad));complete.pages.last_mut().unwrap().root.children.push(node);}
        let directory=crate::repo::root().join("target/inspector-all-branches-check");
        std::fs::create_dir_all(&directory).unwrap();
        crate::export::codegen::write_generated(&directory,&crate::export::codegen::all_files(&complete)).unwrap();
    }
}
