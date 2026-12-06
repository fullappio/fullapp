pub use fullapp_build_core::editor::property::*;
pub use fullapp_build_core::editor::property::{default_name};
use crate::render::widget_icons::IconPaint;
use crate::studio::*;
use crate::editor::left::icon_combo;
use crate::core::model::*;
use crate::render::c32;
use egui::{vec2, Align2, Color32, CornerRadius, FontId, RichText, Sense, Stroke, StrokeKind, Ui};
use crate::editor::canvas::CanvasView;
use crate::studio::dialogs::Dialogs;
use crate::editor::Editor;
use crate::editor::data::schema::SchemaUi;
use crate::editor::tone::ff;
use crate::editor::property::widget_specs::text as spec_text;
use fullapp_i18n::t;
use fullapp_theme::Role;

pub fn panel(app: &mut FlowApp, ui: &mut Ui) {
    crate::editor::tone::set_light(ui.ctx(), app.dashboard.light);
    crate::editor::tone::region(ui, |ui| panel_body(app, ui))
}

fn panel_body(app: &mut FlowApp, ui: &mut Ui) {
    if ui.ctx().data_mut(|d| d.remove_temp::<bool>(egui::Id::new(crate::editor::property::icon_picker::OPEN_CUSTOM_ICONS))).unwrap_or(false) {
        app.left = LeftTab::Theme;
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("theme-open-custom-icons"), true));
    }
    if ui.ctx().data_mut(|d| d.remove_temp::<bool>(egui::Id::new(crate::editor::theme::widgets::OPEN_THEME_WIDGETS))).unwrap_or(false) { app.left = LeftTab::Theme; }
    let target_id = app.selected.or_else(|| app.root().map(|node| node.id));
    let app_bar = crate::editor::property::app_bar::selected(app, ui.ctx());
    let element_panel = crate::editor::left::page_elements::selected(app, ui.ctx());
    let scroll_id = ("object_inspector_scroll", target_id, app.right as u8, (app_bar, element_panel));
    {
        let page_id = match app.editing { Editing::Page(id) => Some(id), _ => None };
        if let Some(id) = page_id.filter(|_| app.selected.is_some()) { select_page_element(ui.ctx(), id, None); }
        let element = page_id.and_then(|id| page_element(ui.ctx(), id)).filter(|e| app.page().is_some_and(|pg| match e.as_str() {
            "AppBar" => pg.app_bar.is_some(), "Drawer" => pg.drawer, "End Drawer" => pg.end_drawer,
            "FloatingActionButton" => pg.fab.is_some(), _ => false }));
        let _ = element;
        if page_id.is_some() && app.selected.is_none() && !app_bar && element_panel.is_none() {
            crate::editor::property::page_panel::header_cards(app, ui);
        }
        egui::Frame::new().fill(fullapp_theme::color(ui, Role::SurfacePanel)).stroke(Stroke::NONE).corner_radius(CornerRadius::ZERO).inner_margin(egui::Margin { left: 17, right: 22, top: 8, bottom: 8 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let (field_fill, field_edge) = (fullapp_theme::color(ui, Role::FieldFill), fullapp_theme::color(ui, Role::FieldEdge));
            let v = ui.visuals_mut();
            v.extreme_bg_color = field_fill;
            v.widgets.inactive.bg_stroke = Stroke::new(1.0, field_edge);
            v.widgets.inactive.corner_radius = CornerRadius::same(8);
            v.widgets.hovered.corner_radius = CornerRadius::same(8);
            v.widgets.active.corner_radius = CornerRadius::same(8);
            if app.selected_node().is_none() {
                app.selected = None;
            }
            title_block(app, ui);
            let widget_head = app_bar || element_panel.is_some() || app.selected.is_some();
            let gap = |ui: &mut Ui, g: f32| ui.add_space(g - ui.spacing().item_spacing.y);
            if widget_head { gap(ui, 11.0); } else { ui.add_space(5.0); }
            tabs(app, ui);
            if app.right == RightTab::Properties {
                if widget_head { gap(ui, 8.0); } else { ui.add_space(2.0); }
                prop_search(ui, &mut app.prop_query);
            }
            ui.add_space(if !widget_head { 6.0 } else if app.right == RightTab::Properties { 3.0 } else { 2.0 });
            let mut scroll = egui::ScrollArea::vertical().id_salt(scroll_id).auto_shrink([false, false]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
            if let Some(offset) = ui.data(|d| d.get_temp::<f32>(egui::Id::new("audit_right_scroll"))) { scroll = scroll.vertical_scroll_offset(offset); }
            scroll.show(ui, |ui| {
            if app.right == RightTab::Properties { ui.add_space(if widget_head { -8.0 } else { -11.0 }); }
            let page_tab = !widget_head && app.right != RightTab::Properties && matches!(app.editing, Editing::Page(_));
            egui::Frame::new().inner_margin(egui::Margin { left: if page_tab { 2 } else { 0 }, ..Default::default() }).show(ui, |ui| {
            match app.right {
                RightTab::Properties => {
                    if app_bar {
                        crate::editor::property::app_bar::properties(app, ui);
                    } else if let Some(element) = element_panel {
                        crate::editor::left::page_elements::properties(app, ui, element);
                    } else if app.selected.is_some() {
                        widget_props(&mut app.schema, &mut app.canvas, &mut app.editor, ui);
                    } else if matches!(app.editing, Editing::Page(_)) {
                        crate::editor::property::page_panel::props(app, ui);
                    } else {
                        component_props(app, ui);
                    }
                }
                tab if element_panel.is_some() => crate::editor::left::page_elements::other_tab(app, ui, tab),
                RightTab::Actions if app_bar => crate::editor::property::app_bar::actions(app, ui),
                RightTab::Animations if app_bar => crate::editor::property::app_bar::animations(ui),
                RightTab::Actions => actions(app, ui),
                RightTab::BackendQuery => crate::editor::property::inspector::backend_panel(app, ui),
                RightTab::DynamicChildren => crate::editor::property::inspector::dynamic_panel(app, ui),
                RightTab::Animations => crate::editor::property::inspector::animations_panel(&mut app.canvas, &mut app.preview, &mut app.editor, ui),
                RightTab::LocalState => crate::editor::property::inspector::local_state_panel(app, ui),
                RightTab::Documentation => crate::editor::property::inspector::documentation_panel(app, ui),
                RightTab::Code => code_snippet(&mut app.dialogs, &mut app.editor, ui),
            }
            if widget_head && app.right == RightTab::Properties { ui.add_space(269.0); }
            });
            });
            if app.title_selected() { if let Some(bar) = app.page_mut().and_then(|p| p.app_bar.as_mut()) { crate::editor::property::app_bar_title::sync(bar); } }
        });
    }
}

fn document_draft(ui: &mut Ui, id: egui::Id, current: &str, width: f32, framed: bool) -> (String, bool) {
    let cached = ui.data_mut(|d| d.get_temp::<(String, String)>(id.with("draft")));
    let mut draft = cached.filter(|(source, _)| source == current).map(|(_, draft)| draft)
        .unwrap_or_else(|| current.into());
    let response = ui.add(egui::TextEdit::singleline(&mut draft).id(id).frame(framed).desired_width(width));
    let enter = response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    if enter { response.surrender_focus(); }
    ui.data_mut(|d| d.insert_temp(id.with("draft"), (current.to_owned(), draft.clone())));
    (draft, response.lost_focus() || enter)
}

pub(crate) fn shown_title(title: &str) -> String {
    let language = fullapp_i18n::language();
    if crate::LOCALE.has(language, &crate::editor::tone::ff_key(title)) { return ff(title); }
    match title.strip_suffix(" Properties") {
        Some(name) if !name.is_empty() => t!("build-property-named-properties", name = ff(name)),
        _ => ff(title),
    }
}

pub(crate) fn head_title(ui: &mut Ui, glyph: crate::render::widget_icons::WidgetIcon, kind: &str, id: Option<&str>) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 17.0), Sense::hover());
    let painter = ui.painter();
    glyph.paint(painter, egui::pos2(row.left() + 7.0, row.center().y), 14.0, fullapp_theme::color(ui, Role::Text));
    let text = painter.text(egui::pos2(row.left() + 21.0, row.center().y), Align2::LEFT_CENTER, kind, fullapp_ui::control::semibold(12.0), fullapp_theme::color(ui, Role::Text));
    let title = egui::Rect::from_min_max(row.min, egui::pos2(text.right(), row.bottom()));
    let Some(id) = id else { return };
    let tip_id = egui::Id::new("panel_head_id_tip");
    let label = t!("build-property-id", id = id);
    let galley = ui.painter().layout_no_wrap(label.clone(), FontId::proportional(11.5), fullapp_theme::color(ui.ctx(), Role::Text));
    let size = vec2(galley.size().x + 8.0 + 30.0, 26.0);
    let tip = egui::Rect::from_min_size(egui::pos2((title.center().x - size.x / 2.0).round(), title.bottom() + 7.0), size);
    let pointer = ui.ctx().pointer_hover_pos();
    let over = pointer.is_some_and(|p| title.contains(p) || (tip.expand(2.0).contains(p) || egui::Rect::from_min_max(title.left_bottom(), tip.right_top()).contains(p)));
    let shown = ui.ctx().data(|d| d.get_temp::<bool>(tip_id)).unwrap_or(false);
    let now = ui.input(|i| i.time);
    let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(tip_id.with("since"), || now));
    if !over { ui.ctx().data_mut(|d| { d.remove::<bool>(tip_id); d.remove::<f64>(tip_id.with("since")); }); return; }
    if !shown && pointer.is_some_and(|p| title.contains(p)) && now - since >= 0.5 { ui.ctx().data_mut(|d| d.insert_temp(tip_id, true)); }
    if !(shown || ui.ctx().data(|d| d.get_temp::<bool>(tip_id)).unwrap_or(false)) { ui.ctx().request_repaint(); return; }
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, tip_id));
    painter.rect(tip, 6, fullapp_theme::color(ui.ctx(), Role::FormSurface), Stroke::new(1.0, fullapp_theme::color(ui.ctx(), Role::BuildPropertyTipEdge)), StrokeKind::Inside);
    painter.galley(egui::pos2(tip.left() + 7.0, tip.center().y - galley.size().y / 2.0), galley, fullapp_theme::color(ui.ctx(), Role::Text));
    let copy = egui::Rect::from_center_size(egui::pos2(tip.right() - 15.0, tip.center().y), vec2(22.0, 22.0));
    let response = ui.interact(copy, tip_id.with("copy"), Sense::click());
    painter.text(copy.center(), Align2::CENTER_CENTER, LUCIDE_COPY.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui.ctx(), Role::Text));
    if response.clicked() { ui.ctx().copy_text(id.to_string()); }
}

pub(crate) fn prop_search(ui: &mut Ui, query: &mut String) -> egui::Response {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().rect(rect, 8, fullapp_theme::color(ui, Role::FieldFillDeep), Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPanelEdge)), StrokeKind::Inside);
    ui.painter().text(egui::pos2(rect.left() + 21.0, rect.center().y), Align2::CENTER_CENTER, fullapp_ui::control::icon::SEARCH.to_string(),
        FontId::new(13.5, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui, Role::TextMuted));
    let inner = egui::Rect::from_min_max(egui::pos2(rect.left() + 35.0, rect.top()), egui::pos2(rect.right() - 10.0, rect.bottom()));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.visuals_mut().override_text_color = Some(fullapp_theme::color(ui, Role::Text));
    child.style_mut().override_font_id = Some(FontId::proportional(12.0));
    let response = child.add(egui::TextEdit::singleline(query).id(egui::Id::new("prop_search")).frame(false).margin(egui::Margin::ZERO).desired_width(inner.width())
        .hint_text(RichText::new(t!("build-property-search-properties")).color(fullapp_theme::color(ui, Role::TextMuted))));
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("search_box_rect", "Search properties...")), rect));
    if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) { response.request_focus(); }
    if response.has_focus() { ui.painter().rect_stroke(rect, 8, Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPropertyFocusEdge)), StrokeKind::Inside); }
    response
}

pub(crate) fn name_field<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui, f32) -> R) -> R {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
    ui.painter().rect(rect, 8, fullapp_theme::color(ui, Role::FieldFillDeep), Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPanelEdge)), StrokeKind::Inside);
    let inner = rect.shrink2(vec2(6.0, 0.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.visuals_mut().override_text_color = Some(fullapp_theme::color(ui, Role::Text));
    child.style_mut().override_font_id = Some(FontId::proportional(12.0));
    add(&mut child, inner.width())
}

pub(crate) fn head_button(ui: &mut Ui, glyph: char, title: &str, hint: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(if hint.is_empty() && !title.is_empty() { 34.0 } else { 38.0 }, 32.0), Sense::click());
    let on = response.hovered() && ui.is_enabled();
    let center = rect.center() + vec2(if hint.is_empty() && !title.is_empty() { 4.0 } else { 4.0 }, 0.0);
    if on { ui.painter().rect_filled(egui::Rect::from_center_size(center, vec2(30.0, 31.0)), 6, fullapp_theme::color(ui, Role::BuildPropertyHeadHover)); }
    let (glyph, family, size) = if glyph == '\u{e242}' { ('\u{e915}', "flutterflow-icons", 15.0) } else { (glyph, "lucide-light", 14.0) };
    ui.painter().text(center, Align2::CENTER_CENTER, glyph.to_string(),
        FontId::new(size, egui::FontFamily::Name(family.into())), if !ui.is_enabled() { fullapp_theme::color(ui, Role::TextMuted).gamma_multiply(0.5) } else if on { fullapp_theme::color(ui, Role::Text) } else { fullapp_theme::color(ui, Role::TextMuted) });
    let tip = if hint.is_empty() { title } else { hint };
    panel_tip_wrapped(ui, response.id, rect.with_max_y(rect.bottom() - 4.0), response.hovered(), tip, 362.0, false);
    response
}

pub(crate) fn panel_tip_wrapped(ui: &Ui, id: egui::Id, target: egui::Rect, hovered: bool, text: &str, wrap: f32, above: bool) {
    if text.is_empty() || !hovered { return; }
    if ui.input(|i| i.pointer.time_since_last_movement()) < 0.5 { ui.ctx().request_repaint_after(std::time::Duration::from_millis(60)); return; }
    let mut job = egui::text::LayoutJob::simple(text.to_string(), FontId::proportional(TIP_SIZE), fullapp_theme::color(ui.ctx(), Role::Text), wrap);
    for section in &mut job.sections { section.format.line_height = Some(16.0); }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let size = vec2(galley.size().x + 16.0, galley.size().y + 12.0);
    let screen = ui.ctx().content_rect();
    let x = (target.center().x - size.x / 2.0).clamp(screen.left() + 4.0, screen.right() - 11.0 - size.x);
    let y = if above { target.top() - 8.0 - size.y } else { target.bottom() + 9.0 };
    let tip = egui::Rect::from_min_size(egui::pos2(x.round(), y.round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("panel_tip")));
    painter.rect(tip, 6, fullapp_theme::color(ui.ctx(), Role::FormSurface), Stroke::new(1.0, fullapp_theme::color(ui.ctx(), Role::BuildPropertyTipEdge)), StrokeKind::Inside);
    painter.galley(egui::pos2(tip.left() + 8.0, tip.top() + 6.0), galley, fullapp_theme::color(ui.ctx(), Role::Text));
}

pub(crate) fn panel_tip(ui: &Ui, response: &egui::Response, text: &str) {
    if text.is_empty() || !response.hovered() { return; }
    if ui.input(|i| i.pointer.time_since_last_movement()) < 0.5 { ui.ctx().request_repaint_after(std::time::Duration::from_millis(60)); return; }
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(TIP_SIZE), fullapp_theme::color(ui.ctx(), Role::Text));
    let size = vec2(galley.size().x + 16.0, 24.0);
    let screen = ui.ctx().content_rect();
    let x = (response.rect.center().x - size.x / 2.0).clamp(screen.left() + 4.0, screen.right() - 11.0 - size.x);
    let tip = egui::Rect::from_min_size(egui::pos2(x.round(), (response.rect.bottom() + 6.0).round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, response.id.with("panel_tip")));
    painter.rect(tip, 6, fullapp_theme::color(ui.ctx(), Role::FormSurface), Stroke::new(1.0, fullapp_theme::color(ui.ctx(), Role::BuildPropertyTipEdge)), StrokeKind::Inside);
    painter.galley(egui::pos2(tip.left() + 8.0, tip.center().y - galley.size().y / 2.0), galley, fullapp_theme::color(ui.ctx(), Role::Text));
}

fn title_block(editor: &mut Editor, ui: &mut Ui) {
    let app_bar = crate::editor::property::app_bar::selected(editor, ui.ctx());
    if let Some(element) = crate::editor::left::page_elements::selected(editor, ui.ctx()) { element_head(editor, ui, element); return; }
    if !app_bar && editor.selected.is_none() && matches!(editor.editing, Editing::Page(_)) { crate::editor::property::page_panel::head(editor, ui); return; }
    let (glyph, kind) = match editor.selected_node() {
        _ if app_bar => (crate::render::widget_icons::page_element("AppBar").unwrap_or(crate::render::widget_icons::PAGE), ff("AppBar")),
        Some(n) if matches!(n.kind, Kind::ComponentRef | Kind::CustomWidget) => (n.kind.icon(), default_name(&editor.project, n)),
        Some(n) if n.kind == Kind::SlidableListTile => (Kind::ListTile.icon(), ff("ListTile")),
        Some(n) => (n.kind.icon(), ff(n.kind.label())),
        None => match editor.editing {
            Editing::Page(_) => (crate::render::widget_icons::SCAFFOLD, ff("Scaffold")),
            Editing::Component(_) => (crate::render::widget_icons::COMPONENT, ff("Component")),
        },
    };
    let id_text = match editor.selected_node() {
        _ if app_bar => editor.page().map(crate::editor::property::app_bar::id_text),
        Some(n) => Some(format!("{}_{}", crate::export::project_yaml::type_name(n), crate::export::project_yaml::key(n.id))),
        None => match editor.editing { Editing::Page(id) => Some(format!("Scaffold_{}", crate::export::project_yaml::key(id))), Editing::Component(_) => None },
    };
    head_title(ui, glyph, &kind, id_text.as_deref());
    let widget_head = app_bar || editor.selected.is_some();
    if widget_head { ui.add_space(7.0 - ui.spacing().item_spacing.y); } else { ui.add_space(1.0); }
    let mut name_error = None;
    fullapp_ui::control::horizontal(ui, 32.0, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if app_bar {
            let w = (ui.available_width() - 2.0 * 38.0).max(80.0);
            let mut name = crate::editor::property::app_bar::current_name(editor);
            let r = name_field(ui, w, |ui, w| ui.add(egui::TextEdit::singleline(&mut name).frame(false).desired_width(w)));
            if r.changed() { crate::editor::property::app_bar::rename(editor, &name); }
            if head_button(ui, '\u{e242}', "", &t!("build-property-convert-to-reusable-custom-component")).clicked() {
                crate::editor::property::app_bar::convert_to_component(editor);
            }
            if head_button(ui, '\u{e207}', "", &t!("build-property-save-this-widget-block-as-a-template-that-you-can-reuse-acro")).clicked() {
                crate::editor::property::app_bar::save_as_template(editor);
            }
        } else if editor.selected.is_some() {
            let kind = editor.selected_node().map(|n| n.kind);
            let bare = matches!(kind, Some(Kind::Divider | Kind::Spacer | Kind::VerticalDivider | Kind::ComponentRef | Kind::CustomWidget | Kind::RichTextSpan));
            let themed = kind.is_some_and(crate::editor::theme::widgets::supports);
            let buttons = if bare { 0.0 } else if themed { 3.0 } else { 2.0 };
            let w = (ui.available_width() - buttons * 38.0).max(80.0);
            let default = editor.selected_node().map(|n| default_name(&editor.project, n)).unwrap_or_default();
            let mut name = editor.selected_node().map(|n| if n.name.is_empty() { default.clone() } else { n.name.clone() }).unwrap_or_default();
            let r = name_field(ui, w, |ui, w| ui.add(egui::TextEdit::singleline(&mut name).frame(false).desired_width(w)));
            if r.changed() {
                if let Some(n) = editor.selected_node_mut().as_deref_mut() {
                    n.name = if name == n.kind.label() || name == default { String::new() } else { name };
                }
            }
            if !bare && head_button(ui, '\u{e242}', "", &t!("build-property-convert-to-reusable-custom-component")).clicked() {
                editor.convert_to_component();
            }
            if !bare && head_button(ui, '\u{e207}', "", &t!("build-property-save-this-widget-block-as-a-template-that-you-can-reuse-acro")).clicked() {
                if let Some(node) = editor.selected_node().cloned() {
                    match crate::marketplace::save(&editor.project, crate::marketplace::ItemKind::Element, &node.display_name(), "", crate::marketplace::Content::Node(node.clone())) {
                        Ok(name) => editor.toast(t!("build-property-saved-template", name = name)),
                        Err(error) => editor.toast(error),
                    }
                }
            }
            if themed && !bare
                && head_button(ui, '\u{e59f}', "", &t!("build-property-save-this-widget-as-a-theme-widget-that-you-can-reuse-across")).clicked() {
                editor.save_selected_as_theme_widget();
            }
        } else {
            let w = (ui.available_width() - 2.0 * 34.0).max(80.0);
            let target = editor.editing;
            let (page, id) = match target { Editing::Page(id) => (true, id), Editing::Component(id) => (false, id) };
            let current = editor.editing_name();
            let field = egui::Id::new(("document_name", page, id));
            let (name, commit) = name_field(ui, w, |ui, w| document_draft(ui, field, &current, w, false));
            name_error = crate::core::document_names::rename_error(&editor.project, &name, target);
            if commit && name != current && name_error.is_none() {
                match target {
                    Editing::Page(id) => if let Some(pg) = editor.project.scope().pages.iter_mut().find(|p| p.id == id) {
                        if pg.route == route_for(&pg.name) { pg.route = route_for(&name); }
                        pg.name = name.clone();
                    },
                    Editing::Component(id) => if let Some(c) = editor.project.scope().components.iter_mut().find(|c| c.id == id) { c.name = name.clone(); },
                }
                ui.data_mut(|d| d.insert_temp(field.with("draft"), (name.clone(), name)));
            }
            match editor.editing {
                Editing::Page(id) => {
                    let pages = editor.project.pages.len();
                    if head_button(ui, LUCIDE_COPY, &t!("build-property-duplicate-page"), "").clicked() {
                        editor.duplicate_page(id);
                    }
                    if ui.add_enabled_ui(pages > 1, |ui| head_button(ui, LUCIDE_TRASH, &t!("build-property-delete-page"), "")).inner.clicked() {
                        editor.delete_page(id);
                    }
                }
                Editing::Component(_) => {}
            }
        }
    });
    if let Some(error) = name_error { ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorRed), error); }
    if editor.selected.is_none() && !app_bar {
        if let Some(pg) = editor.page_mut() {
            ui.add_space(4.0);
            ui.add(egui::TextEdit::singleline(&mut pg.description).hint_text(t!("build-property-describe-your-page-here")).desired_width(f32::INFINITY).min_size(vec2(0.0, 32.0)).vertical_align(egui::Align::Center));
        } else if let Editing::Component(id) = editor.editing {
            if let Some(c) = editor.project.scope().components.iter_mut().find(|c| c.id == id) {
                ui.add_space(4.0);
                ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut c.root.inspector.description).hint_text(t!("build-property-describe-your-component-here")).vertical_align(egui::Align::Center));
            }
        }
    }
}

fn element_head(editor: &mut Editor, ui: &mut Ui, element: &str) {
    let glyph = crate::render::widget_icons::page_element(element).unwrap_or(crate::render::widget_icons::PAGE);
    let id_text = editor.page().map(|p| format!("{}_{}", crate::editor::left::page_elements::label(element), crate::export::project_yaml::key(p.id)));
    head_title(ui, glyph, &ff(crate::editor::left::page_elements::label(element)), id_text.as_deref());
    ui.add_space(7.0 - ui.spacing().item_spacing.y);
    fullapp_ui::control::horizontal(ui, 32.0, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let mut name = editor.page().map(|p| crate::editor::left::page_elements::name(p, element)).unwrap_or_default();
        let w = ui.available_width();
        let r = name_field(ui, w, |ui, w| ui.add(egui::TextEdit::singleline(&mut name).frame(false).desired_width(w)));
        if r.changed() { crate::editor::left::page_elements::rename(editor, element, &name); }
    });
    ui.add_space(2.0);
}

fn tabs(editor: &mut Editor, ui: &mut Ui) {
    let items = if crate::editor::property::app_bar::selected(editor, ui.ctx()) { crate::editor::property::app_bar::tabs() }
        else if crate::editor::left::page_elements::selected(editor, ui.ctx()).is_some() { crate::editor::left::page_elements::tabs() } else { crate::editor::property::inspector::tabs(editor) };
    if editor.right != RightTab::Code && !items.iter().any(|(tab, _, _)| *tab == editor.right) {
        editor.right = RightTab::Properties;
    }
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 32.0), Sense::hover());
    ui.painter().rect(r, CornerRadius::same(8), fullapp_theme::color(ui, Role::BuildPropertyTabBar), Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPropertyTabBarEdge)), StrokeKind::Inside);
    let tw = w / items.len() as f32;
    for (i, (tab, g, tip)) in items.iter().enumerate() {
        let tr = egui::Rect::from_min_size(r.min + vec2(tw * i as f32, 0.0), vec2(tw, r.height())).shrink(3.0);
        let resp = ui.interact(tr, ui.id().with(("rtab", i)), Sense::click());
        let on = editor.right == *tab;
        if on {
            ui.painter().rect_filled(tr, CornerRadius::same(6), fullapp_theme::color(ui, Role::FormSurface));
        }
        let family = match tab { RightTab::Animations => "lucide-light", _ => "flutterflow-icons" };
        ui.painter().text(tr.center(), Align2::CENTER_CENTER, *g, FontId::new(if *tab == RightTab::Animations { 14.5 } else { 15.5 }, egui::FontFamily::Name(family.into())), if on { fullapp_theme::color(ui, Role::Text) } else { fullapp_theme::color(ui, Role::TextMuted) });
        let tip = ff(tip);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, &tip));
        if resp.on_hover_text(tip).clicked() {
            editor.right = *tab;
        }
    }
}

pub(crate) fn title_info(ui: &mut Ui, row: egui::Rect, hovered: bool, title_width: f32, info: &str) {
    if !hovered { return; }
    let r = egui::Rect::from_center_size(egui::pos2(row.left() + title_width + 12.0, row.center().y), vec2(16.0, 16.0));
    ui.painter().text(r.center(), Align2::CENTER_CENTER, '\u{e0f9}'.to_string(), FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui, Role::TextMuted));
    ui.interact(r, ui.make_persistent_id(("title-info", row.min.x as i32, row.min.y as i32)), Sense::hover()).on_hover_text(info);
}

pub(crate) fn sub_section(ui: &mut Ui, q: &str, title: &str) -> bool {
    if ui.data_mut(|d| d.remove_temp::<bool>(egui::Id::new("sub_section_first"))).unwrap_or(false) {
        ui.add_space(-2.0);
    } else {
        ui.add_space(2.0);
        ui.separator();
    }
    ui.add_space(4.0);
    let id = ui.make_persistent_id(("sub-sec", title));
    let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(!matches!(title, "X Axis Properties" | "Y Axis Properties" | "Child When Dragging" | "Feedback" | "Selected Text Style" | "Unselected Text Style"));
    let (resp, r, title_width) = section_head(ui, title, open);
    ui.data_mut(|d| d.insert_temp(egui::Id::new("sub_section_head"), (r, title_width)));
    let kind: String = ui.data(|d| d.get_temp(egui::Id::new("right_panel_kind"))).unwrap_or_default();
    if let Some(info) = section_info(&kind, title) { let hovered = ui.rect_contains_pointer(r); title_info(ui, r, hovered, title_width, info); }
    if resp.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(id, open)); }
    open || !q.is_empty()
}

pub(crate) fn section_head(ui: &mut Ui, title: &str, open: bool) -> (egui::Response, egui::Rect, f32) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
    let kind: String = ui.data(|d| d.get_temp(egui::Id::new("right_panel_kind"))).unwrap_or_default();
    let plain = serde_json::from_value::<Kind>(serde_json::Value::String(kind)).ok().and_then(crate::widget::spec).is_some_and(|s| s.plain_icon_titles);
    let grey = (title.ends_with("Icon Properties") && !plain) || title == "Start Button Icon";
    let shown = shown_title(title);
    let galley = if grey {
        ui.painter().text(rect.left_center(), Align2::LEFT_CENTER, &shown, fullapp_ui::control::semibold(SECTION_TITLE), fullapp_theme::color(ui, Role::TextMuted))
    } else {
        ui.painter().text(rect.left_center(), Align2::LEFT_CENTER, &shown, FontId::new(SECTION_TITLE, crate::render::bold_family()), fullapp_theme::color(ui, Role::Text))
    };
    if matches!(title, "Expandable Properties" | "Divider Properties" | "VerticalDivider Properties" | "Spacer Properties" | "Blur Properties" | "Transform Properties" | "Conditional Builder Properties") { return (response, rect, galley.width()); }
    let chevron = if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT };
    ui.painter().text(rect.right_center() - vec2(8.0, 0.0), Align2::CENTER_CENTER, chevron.to_string(), FontId::new(13.5, egui::FontFamily::Name("lucide-light".into())), if response.hovered() { fullapp_theme::color(ui, Role::Text) } else { fullapp_theme::color(ui, Role::TextMuted) });
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::CollapsingHeader, true, open, &shown));
    (response, rect, galley.width())
}

pub(crate) fn toggle_row(ui: &mut Ui, label: &str, on: &mut bool) -> egui::Response {
    let (row, label_response) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
    let text = ui.painter().text(row.left_center(), Align2::LEFT_CENTER, ff(label), FontId::proportional(ROW_LABEL), fullapp_theme::color(ui, Role::TextMuted));
    let tip = match label { "Conditional" => t!("build-property-conditional-visibility-tip"), _ => String::new() };
    panel_tip_wrapped(ui, label_response.id, text, ui.rect_contains_pointer(text), &tip, 270.0, true);
    let mut response = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::right_to_left(egui::Align::Center))).scope(|ui| toggle(ui, on)).inner;
    if label_response.clicked() { *on = !*on; response.mark_changed(); }
    response
}

pub(crate) fn section(ui: &mut Ui, q: &str, title: &str, labels: &str, add: impl FnOnce(&mut Ui)) {
    property_section(ui, q, title, labels, add)
}

pub(crate) fn property_section(ui: &mut Ui, q: &str, title: &str, labels: &str, add: impl FnOnce(&mut Ui)) {
    if let Some(name) = title.strip_prefix('\0') {
        if !matches_query(q, name) && !matches_query(q, labels) && !matches_query(q, &shown_title(name)) { return; }
        ui.add_space(6.0);
        ui.spacing_mut().item_spacing.y = 6.0;
        if name == "AudioPlayer Properties" { ui.data_mut(|d| d.insert_temp(egui::Id::new("sub_section_first"), true)); }
        add(ui);
        ui.data_mut(|d| d.remove::<bool>(egui::Id::new("sub_section_first")));
        if name == "AudioPlayer Properties" { return; }
        if name == "Chart Properties" { ui.add_space(14.0); return; }
        if matches!(name, "Markdown Properties" | "Tooltip Properties") {
            ui.add_space(4.0);
            let spacing = ui.spacing().item_spacing.y;
            ui.spacing_mut().item_spacing.y = 0.0;
            section_rule(ui);
            ui.spacing_mut().item_spacing.y = spacing;
            return;
        }
        if matches!(name, "RichText Properties" | "ToggleIcon Properties") {
            ui.add_space(5.0);
            section_rule(ui);
            if name == "RichText Properties" { ui.add_space(-4.0); }
            return;
        }
        ui.add_space(2.0);
        ui.separator();
        return;
    }
    if !matches_query(q, title) && !matches_query(q, labels) && !matches_query(q, &shown_title(title)) {
        return;
    }
    let saved = ui.spacing().item_spacing.y;
    ui.spacing_mut().item_spacing.y = 0.0;
    let panel_kind: String = ui.data(|d| d.get_temp(egui::Id::new("right_panel_kind"))).unwrap_or_default();
    let lower = match (panel_kind.as_str(), title) { ("Chart", "X Axis Properties" | "Y Axis Properties") => 3.0, ("Draggable", "Child When Dragging" | "Feedback") => 5.0, _ => 0.0 };
    ui.add_space(if title == "Expandable Properties" { 6.0 } else { 14.0 + lower });
    let id = ui.make_persistent_id(("sec", title));
    let keep_collapsed = ui.data(|d| d.get_temp::<bool>(egui::Id::new("keep_common_properties_collapsed")).unwrap_or(false));
    let folded = (matches!(title, "Additional Flutter Properties" | "Value Key" | "Empty List Widget" | "Platform") || labels == "prefix icon" || labels.starts_with("folded ")) && q.is_empty();
    let mut open = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(!folded && !(keep_collapsed && matches!(title, "Visibility" | "Padding" | "Alignment"))));
    let (resp, r, title_width) = section_head(ui, title, open);
    if matches!(title, "Define Options" | "Define Options Values") { ui.data_mut(|d| d.insert_temp(egui::Id::new("define_options_head"), (r, title_width))); }
    ui.data_mut(|d| d.insert_temp(egui::Id::new("section_head"), (r, title_width)));
    let kind: String = ui.data(|d| d.get_temp(egui::Id::new("right_panel_kind"))).unwrap_or_default();
    if resp.clicked() && title != "Expandable Properties" { open = !open; ui.data_mut(|d| d.insert_temp(id, open)); }
    if open || !q.is_empty() {
        let top = ui.cursor().top();
        ui.add_space(6.0);
        ui.spacing_mut().item_spacing.y = 6.0;
        add(ui);
        if ui.spacing().item_spacing.y == 0.0 {
            let _ = top;
        } else {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(5.0);
        }
    } else {
        ui.add_space(if (panel_kind.as_str(), title) == ("Draggable", "Child When Dragging") { 21.0 } else { 14.0 });
    }
    if let Some(info) = section_info(&kind, title) {
        let area = egui::Rect::from_min_max(r.min, egui::pos2(r.right(), ui.cursor().top()));
        let hovered = ui.rect_contains_pointer(area) && !crate::editor::property::column_props::search_dropdown_open(ui.ctx());
        title_info(ui, r, hovered, title_width, info);
    }
    let last = matches!((kind.as_str(), title), ("SwipeableStack", "SwipeableStack Properties") | ("PaginatedDataTable", "Style Properties")
        | ("VideoPlayer", "Video Player") | ("YoutubePlayer", "YouTube Player") | ("WebView", "WebView") | ("Calendar", "Calendar"));
    if title != "Additional Flutter Properties" && !last { section_rule(ui); }
    ui.spacing_mut().item_spacing.y = saved;
}

pub(crate) fn section_rule(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline((rect.left() - 12.0)..=(rect.right() + 12.0), rect.center().y, Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPropertySectionRule)));
}

pub(crate) fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.vertical(|ui| {
        ui.label(RichText::new(ff(label)).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
        ui.horizontal_wrapped(add);
    });
}

pub fn color_field(ui: &mut Ui, id: impl std::hash::Hash, c: &mut ColorRef, theme: &Theme, allow_none: bool) {
    let sample_id = ui.make_persistent_id(&id);
    let shown = match c {
        ColorRef::Theme(n) => n.clone(),
        ColorRef::Custom(v) => format!("#{:02X}{:02X}{:02X}", v[0], v[1], v[2]),
        ColorRef::None => ff("None"),
    };
    let swatch = match c {
        ColorRef::Theme(n) => c32(theme.color(n, false)),
        ColorRef::Custom(v) => c32(*v),
        ColorRef::None => Color32::TRANSPARENT,
    };
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
        ui.painter().rect(r, CornerRadius::same(4), swatch, Stroke::new(1.0, fullapp_theme::color(ui, Role::Line)), StrokeKind::Inside);
        let selector_width = (ui.available_width() - 112.0).max(60.0);
        ui.allocate_ui_with_layout(vec2(selector_width, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_width(selector_width);
        egui::ComboBox::from_id_salt(id).width(selector_width)
            .wrap_mode(egui::TextWrapMode::Truncate).selected_text(shown).show_ui(ui, |ui| {
            if allow_none && ui.selectable_label(*c == ColorRef::None, ff("None")).clicked() {
                *c = ColorRef::None;
            }
            for tc in &theme.colors {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                    ui.painter().rect_filled(r, CornerRadius::same(3), c32(tc.light));
                    if ui.selectable_label(*c == ColorRef::Theme(tc.name.clone()), &tc.name).clicked() {
                        *c = ColorRef::Theme(tc.name.clone());
                    }
                });
            }
        });
        });
        let mut col = swatch;
        if egui::color_picker::color_edit_button_srgba(ui, &mut col, egui::color_picker::Alpha::OnlyBlend).on_hover_text(t!("build-property-custom-color")).changed() {
            *c = ColorRef::Custom(col.to_srgba_unmultiplied());
        }
        let current = match c { ColorRef::Custom(value) => *value, _ => swatch.to_srgba_unmultiplied() };
        if let Some(value) = fullapp_platform::color_sampler::button(ui, sample_id, current) {
            *c = ColorRef::Custom(value);
        }
    });
}

pub(crate) fn style_combo(ui: &mut Ui, id: impl std::hash::Hash, v: &mut String, theme: &Theme) {
    let summary = |name: &str| theme.styles.iter().find(|s| s.name == name)
        .map(|s| format!("{}, {:.1}px", if s.bold { ff("Semi Bold") } else { ff("Normal") }, s.size)).unwrap_or_default();
    let swatch = |name: &str| c32(theme.color(if name.starts_with("Label") { "Secondary Text" } else { "Primary Text" }, false));
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    let painter = ui.painter();
    painter.rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, fullapp_theme::color(ui, Role::PanelFieldEdge)), StrokeKind::Inside);
    let sw = egui::Rect::from_center_size(rect.left_center() + vec2(16.0, 0.0), vec2(12.0, 12.0));
    painter.rect(sw, 3, swatch(v), Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPropertySwatchEdge)), StrokeKind::Inside);
    painter.text(rect.left_center() + vec2(30.0, 0.0), Align2::LEFT_CENTER, v.as_str(), FontId::new(12.0, crate::render::bold_family()), fullapp_theme::color(ui, Role::Text));
    painter.text(rect.right_center() - vec2(30.0, 0.0), Align2::RIGHT_CENTER, summary(v), FontId::proportional(11.0), fullapp_theme::color(ui, Role::TextMuted));
    painter.text(rect.right_center() - vec2(14.0, 0.0), Align2::CENTER_CENTER, LUCIDE_CHEVRON_DOWN.to_string(), FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui, Role::TextMuted));
    let _ = ui.make_persistent_id(id);
    egui::Popup::menu(&response).width(rect.width()).show(|ui| {
        for s in &theme.styles {
            let chosen = *v == s.name;
            let (r, row) = ui.allocate_exact_size(vec2(rect.width() - 12.0, 28.0), Sense::click());
            if chosen || row.hovered() { ui.painter().rect_filled(r, 6, fullapp_theme::color(ui, Role::SurfaceRaised)); }
            let sw = egui::Rect::from_center_size(r.left_center() + vec2(12.0, 0.0), vec2(12.0, 12.0));
            ui.painter().rect(sw, 3, swatch(&s.name), Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPropertySwatchEdge)), StrokeKind::Inside);
            ui.painter().text(r.left_center() + vec2(26.0, 0.0), Align2::LEFT_CENTER, &s.name, FontId::new(12.0, crate::render::bold_family()), fullapp_theme::color(ui, Role::Text));
            ui.painter().text(r.right_center() - vec2(8.0, 0.0), Align2::RIGHT_CENTER, summary(&s.name), FontId::proportional(11.0), fullapp_theme::color(ui, Role::TextMuted));
            if row.clicked() { *v = s.name.clone(); ui.close(); }
        }
    });
}

pub(crate) fn size_cell(ui: &mut Ui, salt: impl std::hash::Hash + Copy, label: &str, value: &mut Option<f32>, percent: &mut bool, binding: impl FnOnce(&mut Ui)) -> bool {
    size_cell_with(ui, salt, label, value, percent, binding, true)
}

fn size_cell_with(ui: &mut Ui, salt: impl std::hash::Hash + Copy, label: &str, value: &mut Option<f32>, percent: &mut bool, binding: impl FnOnce(&mut Ui), infinity: bool) -> bool {
    let mut changed = false;
    let top = ui.cursor().min;
    let width = ui.available_width();
    ui.horizontal(|ui| {
        ui.label(RichText::new(ff(label)).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
        binding(ui);
    });
    let units = !ui.data(|d| d.get_temp::<bool>(egui::Id::new("size_cell_no_units"))).unwrap_or(false);
    let seg = egui::Rect::from_min_size(egui::pos2(top.x + width - 52.0, top.y), vec2(52.0, 21.0));
    if units { ui.painter().rect_filled(seg, 6, fullapp_theme::color(ui, Role::SurfaceRaised)); }
    for (i, (text, pct)) in [("PX", false), ("%", true)].into_iter().enumerate().filter(|_| units) {
        let r = egui::Rect::from_min_size(seg.min + vec2(2.0 + i as f32 * 24.0, 2.0), vec2(24.0, 17.0));
        let on = *percent == pct;
        if on { ui.painter().rect_filled(r, 4, fullapp_theme::color(ui, Role::BuildPropertyUnitOn)); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, text, FontId::new(10.5, crate::render::bold_family()), if on { fullapp_theme::color(ui, Role::Text) } else { fullapp_theme::color(ui, Role::TextMuted) });
        if ui.interact(r, ui.make_persistent_id((salt, "unit", i)), Sense::click()).clicked() && *percent != pct { *percent = pct; changed = true; }
    }
    let edit_key = ui.make_persistent_id((salt, "size-text"));
    let shown = match value { Some(v) if v.is_infinite() => "inf".to_string(), Some(v) => crate::render::shaders::dart_double(*v as f64), None => String::new() };
    let mut text: String = ui.data(|d| d.get_temp(edit_key)).unwrap_or(shown);
    egui::Frame::new().stroke(Stroke::new(1.0, fullapp_theme::color(ui, Role::Line))).corner_radius(8).inner_margin(egui::Margin { left: 8, right: 4, top: 0, bottom: 0 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let response = ui.add_sized([ui.available_width() - if infinity { 26.0 } else { 4.0 }, 30.0], egui::TextEdit::singleline(&mut text).frame(false).vertical_align(egui::Align::Center));
            if response.changed() {
                let t = text.trim();
                if t.is_empty() { *value = None; changed = true; }
                else if let Ok(v) = t.parse::<f32>() { if v.is_finite() { *value = Some(v); changed = true; } }
            }
            if response.has_focus() { ui.data_mut(|d| d.insert_temp(edit_key, text.clone())); } else { ui.data_mut(|d| d.remove::<String>(edit_key)); }
            let infinite = value.is_some_and(|v| v.is_infinite());
            let wide = label == "Width";
            if infinity && ui.add(egui::Button::new(RichText::new("∞").size(15.0).color(if infinite { fullapp_theme::color(ui, Role::Text) } else { fullapp_theme::color(ui, Role::TextMuted) })).frame(false))
                .on_hover_text(if wide { t!("build-property-set-to-infinity-fill-the-available-width") } else { t!("build-property-set-to-infinity-fill-the-available-height") }).clicked() {
                *value = if infinite { None } else { Some(f32::INFINITY) };
                changed = true;
            }
        });
    });
    changed
}

pub(crate) fn size_pair(ui: &mut Ui, k: Kind, id: u64, p: &mut WidgetProps, bindings: &mut crate::core::bindings::Bindings, choices: &[crate::core::bindings::Choice]) {
    ui.columns(2, |cols| {
        for (col, (label, key)) in [("Width", "width"), ("Height", "height")].into_iter().enumerate() {
            let ui = &mut cols[col];
            let (mode, v) = if col == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
            let mut value = match mode { SizeMode::Auto => None, SizeMode::Fixed => Some(v), SizeMode::Fill => Some(f32::INFINITY) };
            let unit_key = format!("{key}_unit");
            let mut percent = p.spec.get(&unit_key).is_some_and(|u| u == "%");
            let custom = k == Kind::CustomWidget;
            let button = |ui: &mut Ui| if custom {
                ui.add_space(-4.0);
                ui.label(RichText::new("*").color(fullapp_theme::color(ui, Role::BuildEditorRed)).size(12.5));
            } else if let Some((bkey, expected)) = crate::core::bindings::field(k, label) {
                crate::core::bindings::variable_button(ui, label, id, bkey, expected, bindings, choices);
            };
            if size_cell_with(ui, ("size-pair", id, key), label, &mut value, &mut percent, button, k != Kind::WebView && !custom) {
                let (m, val) = match value { None => (SizeMode::Auto, v), Some(x) if x.is_infinite() => (SizeMode::Fill, v), Some(x) => (SizeMode::Fixed, x) };
                if col == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
                if percent { p.spec.insert(unit_key, "%".into()); } else { p.spec.remove(&unit_key); }
            }
        }
    });
}

pub(crate) fn padding_editor(ui: &mut Ui, p: &mut [f32; 4], tokens: &[(String, f32)]) {
    padding_editor_labeled(ui, None, p, tokens);
}

pub(crate) fn padding_editor_labeled(ui: &mut Ui, label: Option<&str>, p: &mut [f32; 4], tokens: &[(String, f32)]) {
    let lucide = |size: f32| FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    let mode_id = ui.make_persistent_id(("padding-mode", label.unwrap_or("")));
    let mut each = ui.data(|d| d.get_temp::<bool>(mode_id)).unwrap_or(true);
    ui.horizontal(|ui| {
        if let Some(label) = label {
            ui.allocate_ui_with_layout(vec2(76.0, 34.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.label(RichText::new(label).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
            });
        }
        egui::Frame::new().fill(fullapp_theme::color(ui, Role::SurfaceRaised)).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (glyph, tip, value) in [(LUCIDE_SCAN, t!("build-property-independent-padding"), true), (LUCIDE_SQUARE, t!("build-property-uniform-padding"), false)] {
                let on = each == value;
                let (r, resp) = ui.allocate_exact_size(vec2(36.0, 24.0), Sense::click());
                if on { ui.painter().rect_filled(r, 5, fullapp_theme::color(ui, Role::BuildPropertySegmentOn)); }
                ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), if on { fullapp_theme::color(ui, Role::Text) } else { fullapp_theme::color(ui, Role::TextMuted) });
                if resp.on_hover_text(tip).clicked() { each = value; }
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(lucide_text('\u{e148}', 13.0).color(fullapp_theme::color(ui, Role::TextMuted))).frame(false)).on_hover_text(t!("build-property-reset-padding")).clicked() { *p = [0.0; 4]; }
            let hexagon = ui.add(egui::Button::new(lucide_text('\u{e0f3}', 13.0).color(fullapp_theme::color(ui, Role::TextMuted))).frame(false)).on_hover_text(t!("build-property-set-from-spacing-design-token"));
            if label.is_some() && p.iter().any(|v| *v != 0.0) { ui.add(egui::Button::new(lucide_text('\u{e09e}', 13.0).color(fullapp_theme::color(ui, Role::TextMuted))).frame(false)).on_hover_text(t!("copy")); }
            egui::Popup::menu(&hexagon).show(|ui| {
                ui.label(RichText::new(ff("Spacing")).strong());
                for (name, value) in tokens {
                    if ui.button(format!("{name} · {value}")).clicked() { *p = [*value; 4]; ui.close(); }
                }
            });
        });
    });
    ui.data_mut(|d| d.insert_temp(mode_id, each));
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 127.0), Sense::hover());
    ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, fullapp_theme::color(ui, Role::PanelFieldEdge)), StrokeKind::Inside);
    for (a, b) in [(rect.center_top() + vec2(-6.0, 6.0), rect.center_top() + vec2(6.0, 6.0)), (rect.center_bottom() + vec2(-6.0, -6.0), rect.center_bottom() + vec2(6.0, -6.0))] {
        ui.painter().line_segment([a, b], Stroke::new(2.0, fullapp_theme::color(ui, Role::TextMuted)));
    }
    for (a, b) in [(rect.left_center() + vec2(6.0, -6.0), rect.left_center() + vec2(6.0, 6.0)), (rect.right_center() + vec2(-6.0, -6.0), rect.right_center() + vec2(-6.0, 6.0))] {
        ui.painter().line_segment([a, b], Stroke::new(2.0, fullapp_theme::color(ui, Role::TextMuted)));
    }
    let cell = |ui: &mut Ui, center: egui::Pos2, value: &mut f32, hint: &str, salt: &str| -> bool {
        let r = egui::Rect::from_center_size(center, vec2(56.0, 24.0));
        let id = ui.make_persistent_id(("padding-cell", salt));
        let mut text: String = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| if *value == 0.0 { String::new() } else { crate::render::shaders::dart_double(*value as f64) });
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).id_salt(("padding-cell-ui", salt)));
        let resp = child.add_sized(r.size(), egui::TextEdit::singleline(&mut text).hint_text(RichText::new(hint).strong()).horizontal_align(egui::Align::Center).frame(false));
        let mut changed = false;
        if resp.changed() { *value = text.trim().parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 999.0)).unwrap_or(0.0); changed = true; }
        if resp.has_focus() { ui.data_mut(|d| d.insert_temp(id, text)); } else { ui.data_mut(|d| d.remove::<String>(id)); }
        changed
    };
    if each {
        let [l, t, r, b] = p;
        cell(ui, rect.center_top() + vec2(0.0, 30.0), t, "T", "t");
        cell(ui, rect.left_center() + vec2(36.0, 0.0), l, "L", "l");
        cell(ui, rect.right_center() - vec2(36.0, 0.0), r, "R", "r");
        cell(ui, rect.center_bottom() - vec2(0.0, 30.0), b, "B", "b");
    } else {
        let mut all = p[0];
        if cell(ui, rect.center(), &mut all, &t!("build-property-all"), "all") { *p = [all; 4]; }
    }
}

pub(crate) fn dropdown<R>(ui: &mut Ui, text: &str, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    fullapp_ui::dropdown(ui, text, add)
}

pub(crate) fn switch_line(ui: &mut Ui, label: &str, bold: bool, value: &mut bool) -> egui::Response {
    fullapp_ui::control::horizontal(ui, 34.0, |ui| {
        let label = ff(label);
        let text = if bold { RichText::new(label).font(FontId::new(12.0, crate::render::bold_family())).color(fullapp_theme::color(ui, Role::Text)) } else { RichText::new(label).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0) };
        ui.label(text);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| toggle(ui, value)).inner
    }).inner
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn text_block(ui: &mut Ui, k: Kind, id: u64, p: &mut WidgetProps, theme: &Theme, bindings: &mut crate::core::bindings::Bindings, choices: &[crate::core::bindings::Choice], heading: Option<&str>) {
    if let Some(h) = heading {
        if !sub_section(ui, "", h) { return; }
    }
    crate::core::bindings::row(ui, "Theme Text Style", k, id, bindings, choices, |ui| style_combo(ui, ("tb-style", id), p.style_mut(), theme));
    let style_bold = theme.styles.iter().find(|s| s.name == *p.style()).is_some_and(|s| s.bold);
    let (bold, mut italic, mut underline) = (p.bold(), p.italic(), p.underline());
    let b = p.button_mut();
    ui.label(RichText::new(ff("Font Family")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
    let family = if b.font_family.is_empty() { ff("Primary Family") } else { b.font_family.clone() };
    dropdown(ui, &family, |ui| {
        if ui.selectable_label(b.font_family.is_empty(), ff("Primary Family")).clicked() { b.font_family.clear(); ui.close(); }
        for name in crate::editor::left::FONTS { if ui.selectable_label(b.font_family == *name, *name).clicked() { b.font_family = name.to_string(); ui.close(); } }
    });
    let shown = if bold { 600 } else if b.font_weight == 0 { if style_bold { 600 } else { 400 } } else { b.font_weight };
    let no_styling = matches!(k, Kind::AudioPlayer | Kind::Badge | Kind::CheckboxGroup | Kind::CountController | Kind::CreditCardForm | Kind::LanguageSelector | Kind::PlacePicker | Kind::RadioButton);
    let mut weight = shown;
    let weight_menu = |ui: &mut Ui, weight: &mut u16| {
        ui.label(RichText::new(ff("Font Weight")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
        dropdown(ui, &font_weight_label(*weight), |ui| {
            for w in [100u16, 200, 300, 400, 500, 600, 700, 800, 900] { if ui.selectable_value(weight, w, font_weight_label(w)).clicked() { ui.close(); } }
        });
    };
    if no_styling {
        weight_menu(ui, &mut weight);
    } else {
        ui.columns(2, |cols| {
            weight_menu(&mut cols[0], &mut weight);
            let muted = fullapp_theme::color(&cols[1], Role::TextMuted);
            cols[1].label(RichText::new(ff("Styling")).color(muted).size(12.5));
            egui::Frame::new().fill(fullapp_theme::color(&cols[1], Role::SurfaceRaised)).corner_radius(7).inner_margin(egui::Margin::same(2)).show(&mut cols[1], |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.horizontal(|ui| {
                    for (glyph, tip, value) in [('\u{e0fb}', ff("Italic"), &mut italic), ('\u{e19a}', ff("Underline"), &mut underline), ('\u{e177}', ff("Strikethrough"), &mut b.strikethrough)] {
                        let on = *value;
                        let (r, resp) = ui.allocate_exact_size(vec2(32.0, 26.0), Sense::click());
                        if on { ui.painter().rect_filled(r, 5, fullapp_theme::color(ui, Role::BuildPropertySegmentOn)); }
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if on { fullapp_theme::color(ui, Role::Text) } else { fullapp_theme::color(ui, Role::TextMuted) });
                        if resp.on_hover_text(tip).clicked() { *value = !on; }
                    }
                });
            });
        });
    }
    let unbold = weight != shown;
    if unbold { b.font_weight = weight; }
    if unbold && bold { *p.bold_mut() = false; }
    if italic != p.italic() { *p.italic_mut() = italic; }
    if underline != p.underline() { *p.underline_mut() = underline; }
    let style_size = theme.styles.iter().find(|s| s.name == *p.style()).map(|s| s.size).unwrap_or(14.0);
    let mut text_color = (k == Kind::ProgressBar).then(|| crate::editor::property::widget_specs::decode_color(p.spec.get("text_color").map(String::as_str).unwrap_or("")));
    let (mut font_size_v, mut color_v) = (p.font_size(), p.color().clone());
    let (font_size, color) = (&mut font_size_v, &mut color_v);
    ui.columns(2, |cols| {
        crate::core::bindings::row_keyed(&mut cols[0], "Font Size", id, "font_size", VarType::Double, bindings, choices, |ui| {
            let mut shown = if *font_size > 0.0 { *font_size } else { style_size };
            if number_box(ui, ("tb-size", id), &mut shown) && shown != style_size { *font_size = shown; }
        });
        match text_color.as_mut() {
            Some(text_color) => crate::core::bindings::row_keyed(&mut cols[1], "Text Color", id, "text_color", VarType::Color, bindings, choices, |ui| color_chip(ui, ("tb-color", id), text_color, theme, ColorRef::None)),
            None => crate::core::bindings::row(&mut cols[1], "Text Color", k, id, bindings, choices, |ui| color_chip(ui, ("tb-color", id), color, theme, ColorRef::None)),
        }
    });
    if font_size_v != p.font_size() { *p.font_size_mut() = font_size_v; }
    if color_v != *p.color() { *p.color_mut() = color_v; }
    if let Some(c) = text_color {
        let stored = crate::editor::property::widget_specs::encode_color(&c);
        if p.spec.get("text_color").map(String::as_str).unwrap_or("") != stored {
            if stored.is_empty() { p.spec.remove("text_color"); } else { p.spec.insert("text_color".into(), stored); }
        }
    }
    let b = p.button_mut();
    ui.columns(2, |cols| {
        crate::core::bindings::row_keyed(&mut cols[0], "Line Height", id, "line_height", VarType::Double, bindings, choices, |ui| { number_box(ui, ("tb-line", id), &mut b.line_height); });
        crate::core::bindings::row_keyed(&mut cols[1], "Letter Spacing", id, "letter_spacing", VarType::Double, bindings, choices, |ui| { number_box(ui, ("tb-spacing", id), &mut b.letter_spacing); });
    });
    let align_ui = |ui: &mut Ui, align: &mut TextAlignment| {
        ui.label(RichText::new(ff("Text Align")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
        ui.allocate_ui(vec2(132.0, 32.0), |ui| {
            let aligns = [(TextAlignment::Start, '\u{e185}', "Left"), (TextAlignment::Center, '\u{e182}', "Center"), (TextAlignment::End, '\u{e183}', "Right"), (TextAlignment::Justify, '\u{e184}', "Justify")];
            let options: Vec<(char, &str)> = aligns.iter().map(|(_, g, t)| (*g, *t)).collect();
            let at = aligns.iter().position(|(a, _, _)| *a == *align).unwrap_or(0);
            if let Some(i) = seg_bar(ui, ("tb-align", id), &options, at) { *align = aligns[i].0; }
        });
    };
    if k == Kind::PlacePicker {
        let mut align = p.text_align();
        let spec = &mut p.spec;
        ui.columns(2, |cols| {
            align_ui(&mut cols[0], &mut align);
            crate::core::bindings::row_keyed(&mut cols[1], "Max Lines", id, "max_lines", VarType::Integer, bindings, choices, |ui| {
                let mut v = spec.get("max_lines").and_then(|v| v.trim().parse::<f32>().ok());
                let before = v;
                optional_box(ui, ("tb-max-lines", id), &mut v);
                if v != before { spec.insert("max_lines".into(), v.map(|v| (v.max(0.0).round() as i64).to_string()).unwrap_or_default()); }
            });
        });
        if align != p.text_align() { *p.text_align_mut() = align; }
    } else {
        align_ui(ui, p.text_align_mut());
    }
    ui.add_space(8.0);
    ui.label(RichText::new(ff("Shadows")).font(FontId::new(12.0, crate::render::bold_family())).color(fullapp_theme::color(ui, Role::Text)));
    let b = p.button_mut();
    let mut remove = None;
    for (i, shadow) in b.text_shadows.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            for (j, label) in ["x", "y", "blur"].iter().enumerate() {
                ui.label(RichText::new(*label).color(fullapp_theme::color(ui, Role::TextMuted)).size(11.0));
                ui.add(egui::DragValue::new(&mut shadow[j]).range(if j == 2 { 0.0..=100.0 } else { -50.0..=50.0 }));
            }
            if ui.small_button("×").clicked() { remove = Some(i); }
        });
    }
    if let Some(i) = remove { b.text_shadows.remove(i); }
    if fullapp_ui::control::add_animated(ui, &t!("build-property-add-shadow"), true).clicked() { b.text_shadows.push([2.0, 2.0, 4.0]); }
    ui.add_space(8.0);
    ui.label(RichText::new(ff("Text Overflow Replacement")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
    let shown = ff(p.text_overflow().map(|m| m.label()).unwrap_or("Unspecified"));
    dropdown(ui, &shown, |ui| {
        if ui.selectable_label(p.text_overflow().is_none(), ff("Unspecified")).clicked() { *p.text_overflow_mut() = None; ui.close(); }
        for mode in TextOverflowMode::ALL { if ui.selectable_label(p.text_overflow() == Some(mode), ff(mode.label())).clicked() { *p.text_overflow_mut() = Some(mode); ui.close(); } }
    });
}

#[allow(clippy::too_many_arguments)]
fn marker_variable_menu(ui: &mut Ui, k: Kind, key: &str, p: &mut WidgetProps, choices: &[crate::core::bindings::Choice]) {
    let want = if spec_text(p, k, "marker_type") == "Data Type" { VarType::DataType } else { VarType::LatLng };
    if spec_text(p, k, "marker_type") == "Document" { return; }
    let list = spec_text(p, k, "markers") == "Multiple";
    let names: Vec<String> = choices.iter()
        .filter(|c| c.binding.source == crate::core::bindings::Source::AppState && c.ty == want && c.is_list == list)
        .map(|c| c.binding.name.clone()).collect();
    ui.menu_button(RichText::new(t!("build-property-set-from-variable")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0), |ui| {
        if names.is_empty() {
            ui.label(RichText::new(t!("build-property-no-matching-app-state-variables")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0));
        }
        for name in names {
            if ui.button(&name).clicked() { p.spec.insert(key.into(), name); ui.close(); }
        }
    });
}

pub(crate) fn spec_ui(ui: &mut Ui, k: Kind, id: u64, p: &mut WidgetProps, theme: &Theme, bindings: &mut crate::core::bindings::Bindings, choices: &[crate::core::bindings::Choice],
    custom_icons: &[String], tokens: &[(String, f32)], range: std::ops::Range<usize>) {
    let rows = crate::editor::property::widget_specs::rows(k);
    let end = range.end.min(rows.len());
    let mut i = range.start;
    let mut folded = false;
    while i < end {
        let row = &rows[i];
        if matches!(row.f, crate::editor::property::widget_specs::F::Head) {
            folded = !sub_section(ui, "", row.label);
            if !row.key.is_empty() {
                if let Some((r, w)) = ui.data(|d| d.get_temp::<(egui::Rect, f32)>(egui::Id::new("sub_section_head"))) {
                    let at = egui::Rect::from_min_size(egui::pos2(r.left() + w + 4.0, r.top() + 1.0), vec2(22.0, r.height() - 2.0));
                    crate::core::bindings::variable_button_at(ui, at, row.label, id, row.key, VarType::String, bindings, choices);
                }
            }
            i += 1;
            continue;
        }
        if folded || !crate::editor::property::widget_specs::visible(p, k, row) { i += 1; continue; }
        if row.half {
            let per = row.cols.max(2) as usize;
            let mut run = vec![row];
            while run.len() < per {
                match rows.get(i + run.len()).filter(|n| i + run.len() < end && n.half && n.cols == row.cols && crate::editor::property::widget_specs::visible(p, k, n)) {
                    Some(n) => run.push(n),
                    None => break,
                }
            }
            ui.columns(per, |cols| {
                for (c, r) in cols.iter_mut().zip(&run) { spec_cell(c, k, id, p, theme, bindings, choices, custom_icons, tokens, r); }
            });
            i += run.len();
            continue;
        }
        spec_cell(ui, k, id, p, theme, bindings, choices, custom_icons, tokens, row);
        i += 1;
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn spec_cell(ui: &mut Ui, k: Kind, id: u64, p: &mut WidgetProps, theme: &Theme, bindings: &mut crate::core::bindings::Bindings, choices: &[crate::core::bindings::Choice],
    custom_icons: &[String], tokens: &[(String, f32)], row: &crate::editor::property::widget_specs::R) {
    use crate::editor::property::widget_specs::{self as ws, F};
    let key = row.key;
    let chart_source = crate::widget::chart::is_data_source(k, key);
    let bindable = !matches!(row.f, F::Head) && ws::bindable(k, row);
    let expected = match row.f { F::Int(_) => VarType::Integer, F::Color(_) => VarType::Color, F::Text(_) | F::Long(_) | F::Path(_) | F::Icon(_) => VarType::String, F::Switch(_) | F::Check(_) => VarType::Boolean, _ => VarType::Double };
    if bindable && bindings.contains_key(key) {
        crate::core::bindings::row_keyed(ui, row.label, id, key, expected, bindings, choices, |_| {});
        return;
    }
    let tip = ws::tip(k, key);
    let label = |ui: &mut Ui, bindings: &mut crate::core::bindings::Bindings| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let shown = ui.label(RichText::new(ff(row.label)).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
            if let Some(tip) = tip { shown.on_hover_text(tip); }
            if bindable { crate::core::bindings::variable_button(ui, row.label, id, key, expected, bindings, choices); }
        });
    };
    let salt = ("spec", id, key);
    match row.f {
        F::Head => {
            ui.add_space(6.0);
            ui.label(RichText::new(ff(row.label)).font(FontId::new(12.0, crate::render::bold_family())).color(fullapp_theme::color(ui, Role::Text)));
        }
        F::Note => { ui.label(RichText::new(ff(row.label)).color(fullapp_theme::color(ui, Role::TextMuted)).size(11.0)); }
        F::Switch(_) if k == Kind::Barcode && key == "show_text" && spec_text(p, k, "dims") == "2D Barcode" => {
            let mut v = ws::on(p, k, key);
            ui.add_enabled_ui(false, |ui| switch_line(ui, row.label, false, &mut v));
        }
        F::Switch(_) => {
            let mut v = ws::on(p, k, key);
            if bindable {
                let before = v;
                crate::core::bindings::row_inline(ui, row.label, id, key, VarType::Boolean, bindings, choices, |ui| { toggle(ui, &mut v); });
                if v != before { p.spec.insert(key.into(), v.to_string()); }
            } else if switch_line(ui, row.label, false, &mut v).changed() { p.spec.insert(key.into(), v.to_string()); }
        }
        F::Num(_) if matches!(row.label, "Width" | "Height") && matches!(key, "w" | "h") => {
            let raw = ws::raw(p, k, key);
            let mut value = raw.trim().parse::<f32>().ok();
            let unit_key = format!("{key}_unit");
            let mut percent = p.spec.get(&unit_key).is_some_and(|u| u == "%");
            if size_cell_with(ui, salt, row.label, &mut value, &mut percent, |ui| crate::core::bindings::variable_button(ui, row.label, id, key, VarType::Double, bindings, choices), k != Kind::LottieAnimation) {
                p.spec.insert(key.into(), match value { Some(v) if v.is_infinite() => "inf".into(), Some(v) => v.to_string(), None => String::new() });
                if percent { p.spec.insert(unit_key, "%".into()); } else { p.spec.remove(&unit_key); }
            }
        }
        F::Num(_) if row.label == "Border Radius" && k == Kind::PlacePicker => {
            let mut radius = Some([ws::num(p, k, key); 4]);
            corner_radius_editor(ui, ("pp-radius", id), &mut radius);
            let v = radius.map(|r| r[0]).unwrap_or(0.0);
            if v != ws::num(p, k, key) { p.spec.insert(key.into(), v.to_string()); }
        }
        F::Num(_) | F::Int(_) | F::Dec(_) => {
            label(ui, bindings);
            let raw = ws::raw(p, k, key);
            let decimal = matches!(row.f, F::Num(_));
            let shown = if !decimal || raw.contains(['.', 'e', 'E']) || raw.trim().is_empty() { raw.clone() } else { format!("{raw}.0") };
            let edit_key = ui.make_persistent_id(("spec-num", id, key));
            let mut text: String = ui.data(|d| d.get_temp(edit_key)).unwrap_or(shown);
            let response = ui.add_sized([ui.available_width().min(140.0), 30.0], egui::TextEdit::singleline(&mut text).vertical_align(egui::Align::Center).id_salt(salt));
            if response.changed() {
                if let Ok(v) = text.trim().parse::<f32>() { if v.is_finite() { p.spec.insert(key.into(), text.trim().to_string()); } }
            }
            if response.has_focus() { ui.data_mut(|d| d.insert_temp(edit_key, text)); } else { ui.data_mut(|d| d.remove::<String>(edit_key)); }
        }
        F::Opt => {
            label(ui, bindings);
            let mut v = ws::opt(p, k, key);
            let before = v;
            if ws::plain_half(k, key) {
                let w = (ui.available_width() - 12.0) / 2.0;
                ui.allocate_ui(vec2(w, 34.0), |ui| optional_box(ui, salt, &mut v));
            } else {
                optional_box(ui, salt, &mut v);
            }
            if v != before { p.spec.insert(key.into(), v.map(|v| v.to_string()).unwrap_or_default()); }
        }
        F::Text(_) if chart_source => crate::widget::ui::chart::data_source(ui, p, bindings, choices, row, salt),
        F::Text(_) => {
            label(ui, bindings);
            let mut s = ws::text(p, k, key);
            let marker = k == Kind::GoogleMap && key.starts_with("marker_");
            let hint = if matches!(key, "initial" | "booked") || marker || (k == Kind::Draggable && key == "value") { ff("Unset") } else { String::new() };
            let hint = if marker { RichText::new(hint).color(fullapp_theme::color(ui, Role::BuildPropertyMarkerUnset)) } else { RichText::new(hint) };
            if ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut s).hint_text(hint).vertical_align(egui::Align::Center).id_salt(salt)).changed() {
                p.spec.insert(key.into(), s);
            }
            if marker { marker_variable_menu(ui, k, key, p, choices); }
        }
        F::Long(_) => {
            label(ui, bindings);
            let mut s = ws::text(p, k, key);
            let hint = if k == Kind::GoogleMap && key.starts_with("marker_") { RichText::new(ff("Unset")).color(fullapp_theme::color(ui, Role::BuildPropertyMarkerUnset)) } else { RichText::new("") };
            if ui.add(egui::TextEdit::multiline(&mut s).hint_text(hint).desired_rows(4).desired_width(f32::INFINITY).code_editor().id_salt(salt)).changed() {
                p.spec.insert(key.into(), s);
            }
            if k == Kind::GoogleMap && key.starts_with("marker_") { marker_variable_menu(ui, k, key, p, choices); }
        }
        F::Path(_) => {
            label(ui, bindings);
            let mut s = ws::text(p, k, key);
            if ui.add(egui::TextEdit::multiline(&mut s).desired_rows(1).desired_width(f32::INFINITY).id_salt(salt)).changed() {
                p.spec.insert(key.into(), s.replace(['\n', '\r'], ""));
            }
        }
        F::Fit(_) => {
            label(ui, bindings);
            let current = ws::text(p, k, key);
            let at = ws::FIT_ICONS.iter().position(|(_, l)| *l == current).unwrap_or(2);
            ui.allocate_ui(vec2(214.0, 32.0), |ui| {
                if let Some(i) = seg_bar(ui, salt, ws::FIT_ICONS, at) { p.spec.insert(key.into(), ws::FIT_ICONS[i].1.to_string()); }
            });
        }
        F::Check(_) => {
            label(ui, bindings);
            let mut v = ws::on(p, k, key);
            if square_check(ui, &mut v, &ff(row.label), Role::Text).changed() { p.spec.insert(key.into(), v.to_string()); }
        }
        F::RiveArtboard(_) => {
            label(ui, bindings);
            let current = ws::text(p, k, key);
            let state = crate::render::rive::file::contents(ui.ctx(), &spec_text(p, k, "path"));
            dropdown(ui, &current, |ui| match &state {
                crate::render::rive::file::State::Ready(boards) => for board in boards.iter() {
                    if ui.selectable_label(current == board.name, &board.name).clicked() { p.spec.insert(key.into(), board.name.clone()); ui.close(); }
                },
                crate::render::rive::file::State::Loading => { ui.label(RichText::new(t!("build-property-loading-artboards")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0)); }
                crate::render::rive::file::State::Error(e) => { ui.label(RichText::new(e).color(fullapp_theme::color(ui, Role::BuildEditorRed)).size(12.0)); }
            });
        }
        F::RiveAnimations(_) => {
            if !sub_section(ui, "", row.label) { return; }
            let state = crate::render::rive::file::contents(ui.ctx(), &spec_text(p, k, "path"));
            let mut chosen: Vec<String> = ws::text(p, k, key).split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            let mut changed = false;
            match &state {
                crate::render::rive::file::State::Ready(boards) => {
                    let board = spec_text(p, k, "artboard");
                    let names = boards.iter().find(|b| b.name == board).or(boards.first()).map(|b| b.animations.clone()).unwrap_or_default();
                    if names.is_empty() { ui.label(RichText::new(t!("build-property-no-animations-in-this-artboard")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0)); }
                    for name in names {
                        let mut on = chosen.contains(&name);
                        ui.add_space(2.0);
                        if square_check(ui, &mut on, &name, Role::TextMuted).changed() {
                            if on { chosen.push(name); } else { chosen.retain(|c| *c != name); }
                            changed = true;
                        }
                    }
                }
                crate::render::rive::file::State::Loading => { ui.label(RichText::new(t!("build-property-loading-animations")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0)); }
                crate::render::rive::file::State::Error(e) => { ui.label(RichText::new(e).color(fullapp_theme::color(ui, Role::BuildEditorRed)).size(12.0)); }
            }
            if changed { p.spec.insert(key.into(), chosen.join(", ")); }
            ui.add_space(6.0);
            let playing = ws::on(p, k, "preview");
            if accent_wide(ui, None, &t!("build-property-preview-animations")).on_hover_text(if playing { t!("build-property-stop-the-preview") } else { t!("build-property-play-the-chosen-animations-on-the-canvas") }).clicked() {
                p.spec.insert("preview".into(), (!playing).to_string());
            }
        }
        F::Shadows => {
            ui.add_space(4.0);
            ui.label(RichText::new(ff(row.label)).font(FontId::new(12.0, crate::render::bold_family())).color(fullapp_theme::color(ui, Role::Text)));
            let mut shadows: Vec<[f32; 3]> = ws::text(p, k, key).split(';').filter_map(|s| {
                let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                (v.len() == 3).then(|| [v[0], v[1], v[2]])
            }).collect();
            let before = shadows.clone();
            let mut remove = None;
            for (i, s) in shadows.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    for (j, name) in ["x", "y", "blur"].into_iter().enumerate() {
                        ui.label(RichText::new(name).color(fullapp_theme::color(ui, Role::TextMuted)).size(11.0));
                        ui.add(egui::DragValue::new(&mut s[j]).range(if j == 2 { 0.0..=100.0 } else { -50.0..=50.0 }));
                    }
                    if ui.small_button("×").clicked() { remove = Some(i); }
                });
            }
            if let Some(i) = remove { shadows.remove(i); }
            if fullapp_ui::control::outlined_button(ui, Some('\u{e13d}'), &t!("build-property-add-shadow"), 30.0).clicked() { shadows.push([2.0, 2.0, 4.0]); }
            if shadows != before {
                p.spec.insert(key.into(), shadows.iter().map(|s| format!("{},{},{}", s[0], s[1], s[2])).collect::<Vec<_>>().join(";"));
            }
        }
        F::Choice(options, _) => {
            label(ui, bindings);
            let current = ws::text(p, k, key);
            dropdown(ui, &ff(&current), |ui| {
                for o in options {
                    if ui.selectable_label(current == *o, ff(o)).clicked() { p.spec.insert(key.into(), o.to_string()); ui.close(); }
                }
            });
        }
        F::Seg(options, _) => {
            label(ui, bindings);
            let current = ws::text(p, k, key);
            let at = options.iter().position(|(_, l)| *l == current).unwrap_or(0);
            if let Some(i) = seg_bar(ui, salt, options, at) { p.spec.insert(key.into(), options[i].1.to_string()); }
        }
        F::Color(_) => {
            label(ui, bindings);
            let mut c = ws::color(p, k, key);
            let before = c.clone();
            color_chip(ui, salt, &mut c, theme, ColorRef::None);
            if c != before { p.spec.insert(key.into(), ws::encode_color(&c)); }
        }
        F::Style(_) => {
            label(ui, bindings);
            let mut s = ws::text(p, k, key);
            let before = s.clone();
            style_combo(ui, salt, &mut s, theme);
            if s != before { p.spec.insert(key.into(), s); }
        }
        F::Icon(_) if row.label.is_empty() => {
            let mut s = ws::text(p, k, key);
            if crate::editor::property::icon_picker::button_clearable(ui, salt, &mut s, custom_icons) { p.spec.insert(key.into(), s); }
        }
        F::Icon(_) => {
            label(ui, bindings);
            let mut s = ws::text(p, k, key);
            if crate::editor::property::icon_picker::button(ui, salt, &mut s, custom_icons) { p.spec.insert(key.into(), s); }
        }
        F::Pad(..) => {
            let mut v = ws::pad(p, k, key);
            let before = v;
            let two_lines = ff(row.label).replacen(" Padding", "\nPadding", 1);
            padding_editor_labeled(ui, Some(&two_lines), &mut v, tokens);
            if v != before { p.spec.insert(key.into(), format!("{},{},{},{}", v[0], v[1], v[2], v[3])); }
        }
        F::Size => size_pair(ui, k, id, p, bindings, choices),
        F::TextBlock => text_block(ui, k, id, p, theme, bindings, choices, if row.label.is_empty() { None } else { Some(row.label) }),
        F::MainText if k == Kind::PlacePicker => {
            let top = ui.cursor().min;
            let width = ui.available_width();
            ui.label(RichText::new(ff(row.label)).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
            ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(p.text_mut()).vertical_align(egui::Align::Center).id_salt(salt));
            let r = egui::Rect::from_min_size(egui::pos2(top.x + width - 22.0, top.y), vec2(22.0, 21.0));
            ui.painter().text(r.center(), Align2::CENTER_CENTER, '\u{e67b}'.to_string(), FontId::new(15.0, egui::FontFamily::Name("material".into())), fullapp_theme::color(ui, Role::TextMuted));
            ui.interact(r, ui.make_persistent_id(("translate", id, "text")), Sense::hover()).on_hover_text(t!("build-property-translate"));
        }
        F::MainText => {
            crate::core::bindings::row(ui, row.label, k, id, bindings, choices, |ui| {
                ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(p.text_mut()).vertical_align(egui::Align::Center));
            });
        }
    }
}

pub(crate) fn seg_bar(ui: &mut Ui, id: impl std::hash::Hash, options: &[(char, &str)], selected: usize) -> Option<usize> {
    let tips: Vec<String> = options.iter().map(|(_, tip)| ff(tip)).collect();
    let options: Vec<_> = options.iter().zip(&tips).map(|((glyph, _), tip)| (*glyph, fullapp_ui::lucide(14.0), tip.as_str())).collect();
    fullapp_ui::segmented_icons(ui, id, &options, selected)
}

pub(crate) fn field_choice(ui: &mut Ui, id: impl std::hash::Hash, fields: &mut crate::widget::field::FieldsMut<'_>, key: &str, label: &str, default: &str, options: &[(&str, &str)]) {
    ui.label(RichText::new(ff(label)).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
    let current = fields.get(key).map(|i| i.value.clone()).unwrap_or_else(|| default.into());
    let shown = ff(options.iter().find(|(v, _)| *v == current).map(|(_, l)| *l).unwrap_or(current.as_str()));
    let _ = ui.make_persistent_id(id);
    dropdown(ui, &shown, |ui| {
        for (value, text) in options {
            if ui.selectable_label(current == *value, ff(text)).clicked() {
                fields.insert(key, crate::core::bindings::Input::literal(VarType::String, *value));
                ui.close();
            }
        }
    });
}

pub(crate) fn value_box(ui: &mut Ui, id: impl std::hash::Hash, value: &mut f32) -> bool {
    let key = ui.make_persistent_id(("value-box", id));
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| crate::render::shaders::dart_double(*value as f64));
    let response = ui.add_sized([ui.available_width().min(160.0), 30.0], egui::TextEdit::singleline(&mut text).vertical_align(egui::Align::Center));
    let mut changed = false;
    if response.changed() {
        if let Ok(v) = text.trim().parse::<f32>() { if v.is_finite() { *value = v; changed = true; } }
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    changed
}

pub(crate) fn number_box<T: egui::emath::Numeric + std::str::FromStr + PartialEq + Default + std::fmt::Display>(ui: &mut Ui, id: impl std::hash::Hash, value: &mut T) -> bool {
    let key = ui.make_persistent_id(("number-box", id));
    let shown = |v: &T| { let s = v.to_string(); if std::any::type_name::<T>().starts_with('f') && !s.contains(['.', 'e', 'i', 'N']) { format!("{s}.0") } else { s } };
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| if *value == T::default() { String::new() } else { shown(value) });
    let response = ui.add_sized([ui.available_width().min(160.0), 30.0], egui::TextEdit::singleline(&mut text).vertical_align(egui::Align::Center));
    let mut changed = false;
    if response.changed() {
        text = number_text(&text);
        let parsed = text.trim().parse::<T>().ok().filter(|v| { let s = v.to_string(); !s.contains("inf") && !s.contains("NaN") });
        *value = if text.trim().is_empty() || text.trim() == "-" { T::default() } else { parsed.unwrap_or(*value) };
        changed = true;
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    changed
}

pub(crate) fn options_editor(ui: &mut Ui, opts: &mut Vec<String>) {
    let mut del = None;
    for (i, o) in opts.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(o).desired_width(ui.available_width() - 34.0));
            if ui.small_button("✕").clicked() {
                del = Some(i);
            }
        });
    }
    if let Some(i) = del {
        opts.remove(i);
    }
    if ui.small_button(t!("build-property-add-option")).clicked() {
        opts.push(format!("Option {}", opts.len() + 1));
    }
}

pub(crate) fn align_grid_keyed(ui: &mut Ui, key: &'static str, a: &mut Align9) {
    let (mut x, mut y) = (a.x as f32, a.y as f32);
    if align_grid_values(ui, key, &mut x, &mut y) {
        *a = Align9 { x: x.round().clamp(-1.0, 1.0) as i8, y: y.round().clamp(-1.0, 1.0) as i8 };
    }
}

fn align_grid_values(ui: &mut Ui, key: &'static str, x: &mut f32, y: &mut f32) -> bool {
    let a_center = *x == 0.0 && *y == 0.0;
    let mut changed = false;
    ui.horizontal_top(|ui| {
        let grid = 95.0;
        ui.vertical(|ui| {
            ui.set_width(ui.available_width() - grid - 12.0);
            for (axis, value) in [("X", &mut *x), ("Y", &mut *y)] {
                fullapp_ui::control::horizontal(ui, 16.0, |ui| {
                    ui.label(RichText::new(axis).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
                    ui.label(lucide_text('\u{e986}', 12.0).family(egui::FontFamily::Name("flutterflow-icons".into())).color(fullapp_theme::color(ui, Role::BuildPropertyVariableIcon)));
                });
                let mut text = if a_center { String::new() } else { format!("{:.1}", *value) };
                if ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut text).vertical_align(egui::Align::Center)).changed() {
                    if let Ok(v) = text.trim().parse::<f32>() { *value = v.clamp(-1.0, 1.0); changed = true; }
                }
                ui.add_space(3.0);
            }
        });
        ui.vertical(|ui| {
            let (reset, response) = ui.allocate_exact_size(vec2(ui.available_width(), 16.0), Sense::click());
            let hovered = response.hovered();
            ui.painter().text(reset.right_center() - vec2(10.0, 0.0), Align2::CENTER_CENTER, '\u{e148}'.to_string(),
                FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), if hovered { fullapp_theme::color(ui, Role::Text) } else { fullapp_theme::color(ui, Role::TextMuted) });
            if response.on_hover_text(t!("build-property-reset-alignment")).clicked() { (*x, *y) = (0.0, 0.0); changed = true; }
            let (r, _) = ui.allocate_exact_size(vec2(grid, grid), Sense::hover());
            ui.painter().rect_filled(r, 8, fullapp_theme::color(ui, Role::SurfaceRaised));
            for dy in -1i8..=1 {
                for dx in -1i8..=1 {
                    let c = r.center() + vec2(dx as f32 * 29.0, dy as f32 * 29.0);
                    let hit = egui::Rect::from_center_size(c, vec2(26.0, 26.0));
                    let resp = ui.interact(hit, ui.id().with((key, dx, dy)), Sense::click());
                    let on = *x == dx as f32 && *y == dy as f32 && !(dx == 0 && dy == 0);
                    if on { ui.painter().circle_filled(c, 4.5, fullapp_theme::color(ui, Role::AccentHover)); } else { ui.painter().circle_filled(c, 2.0, if resp.hovered() { fullapp_theme::color(ui, Role::Text) } else { fullapp_theme::color(ui, Role::TextMuted) }); }
                    if resp.clicked() { (*x, *y) = (dx as f32, dy as f32); changed = true; }
                }
            }
        });
    });
    changed
}

pub(crate) fn corner_radius_editor(ui: &mut Ui, salt: (&str, u64), radius: &mut Option<[f32; 4]>) {
    corner_radius_editor_bound(ui, salt, radius, None);
}

pub(crate) fn radius_rows(ui: &mut Ui, salt: (&str, u64), id: u64, p: &mut WidgetProps, bindings: &mut crate::core::bindings::Bindings, choices: &[crate::core::bindings::Choice]) {
    let corners = p.spec.get("radii").and_then(|s| {
        let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        (v.len() == 4).then(|| [v[0], v[1], v[2], v[3]])
    });
    let mut radius = corners.or_else(|| (p.radius() > 0.0).then_some([p.radius(); 4]));
    let before = radius;
    corner_radius_editor_bound(ui, salt, &mut radius, Some((id, bindings, choices)));
    if radius != before {
        match radius {
            Some(r) if r.iter().all(|v| *v == r[0]) => { *p.radius_mut() = r[0]; p.spec.remove("radii"); }
            Some(r) => { *p.radius_mut() = r.iter().copied().fold(0.0, f32::max); p.spec.insert("radii".into(), format!("{},{},{},{}", r[0], r[1], r[2], r[3])); }
            None => { *p.radius_mut() = 0.0; p.spec.remove("radii"); }
        }
    }
}

pub(crate) fn corner_radius_editor_bound(ui: &mut Ui, salt: (&str, u64), radius: &mut Option<[f32; 4]>,
    mut bound: Option<(u64, &mut crate::core::bindings::Bindings, &[crate::core::bindings::Choice])>) {
    let lucide = |size: f32| FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    let mode_id = ui.make_persistent_id((salt, "locked"));
    let mut locked = ui.data(|d| d.get_temp::<bool>(mode_id)).unwrap_or(radius.map(|r| r.iter().all(|v| *v == r[0])).unwrap_or(false));
    ui.horizontal(|ui| {
        let label_w = (ui.available_width() / 2.0 - ui.spacing().item_spacing.x + 1.0).max(90.0);
        ui.allocate_ui_with_layout(vec2(label_w, 28.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.label(RichText::new(ff("Border Radius")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
        });
        egui::Frame::new().fill(fullapp_theme::color(ui, Role::SurfaceRaised)).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (glyph, tip, value) in [('\u{e10c}', t!("build-property-each-corner"), false), ('\u{e10b}', t!("build-property-all-corners"), true)] {
                let on = locked == value;
                let (r, resp) = ui.allocate_exact_size(vec2(36.0, 24.0), Sense::click());
                if on { ui.painter().rect_filled(r, 5, fullapp_theme::color(ui, Role::BuildPropertySegmentOn)); }
                ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), if on { fullapp_theme::color(ui, Role::Text) } else { fullapp_theme::color(ui, Role::TextMuted) });
                if resp.on_hover_text(tip).clicked() { locked = value; }
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(lucide_text('\u{e148}', 13.0).color(fullapp_theme::color(ui, Role::TextMuted))).frame(false)).on_hover_text(t!("build-property-reset-border-radius")).clicked() { *radius = None; }
            ui.add(egui::Button::new(lucide_text('\u{e0f3}', 13.0).color(fullapp_theme::color(ui, Role::TextMuted))).frame(false)).on_hover_text(t!("build-property-set-from-radius-design-token"));
            ui.add(egui::Button::new(lucide_text('\u{e09e}', 13.0).color(fullapp_theme::color(ui, Role::TextMuted))).frame(false)).on_hover_text(t!("copy"));
        });
    });
    ui.data_mut(|d| d.insert_temp(mode_id, locked));
    if locked {
        ui.horizontal(|ui| {
            let mut all = radius.map(|r| r[0]).unwrap_or(0.0);
            ui.spacing_mut().slider_width = (ui.available_width() - 110.0).max(60.0);
            ui.visuals_mut().selection.bg_fill = fullapp_theme::color(ui, Role::Accent);
            if crate::editor::property::opacity::value_slider(ui, &mut all, 24.0, "Border Radius").changed() { *radius = Some([all; 4]); }
            let mut v = radius.map(|r| r[0]).unwrap_or(0.0);
            let top = ui.cursor().min;
            let w = ui.available_width().min(140.0);
            if value_box(ui, (salt, "all"), &mut v) { *radius = Some([v; 4]); }
            if let Some((id, bindings, choices)) = bound.as_mut() {
                let at = egui::Rect::from_min_size(egui::pos2(top.x + w - 26.0, top.y + 4.0), vec2(22.0, 22.0));
                crate::core::bindings::variable_button_at(ui, at, "Border Radius", *id, "radius", VarType::Double, bindings, choices);
            }
        });
    } else {
        let mut r = radius.unwrap_or([0.0; 4]);
        let before = r;
        ui.columns(3, |cols| {
            for (col, slots) in [(0usize, [0usize, 2]), (2, [1, 3])] {
                for slot in slots {
                    let ui = &mut cols[col];
                    let top = ui.cursor().min;
                    let w = ui.available_width();
                    match bound.as_mut() {
                        Some((id, bindings, choices)) if bindings.contains_key(RADIUS_KEYS[slot]) => {
                            let name = bindings.get(RADIUS_KEYS[slot]).map(|b| b.name.clone()).unwrap_or_default();
                            let (rect, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
                            ui.painter().rect_stroke(rect, 8, Stroke::new(1.0, fullapp_theme::color(ui, Role::Line)), StrokeKind::Inside);
                            ui.painter().with_clip_rect(rect.shrink(4.0)).text(rect.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, name, FontId::proportional(12.0), fullapp_theme::color(ui, Role::AccentHover));
                            let x = egui::Rect::from_min_size(egui::pos2(rect.right() - 46.0, rect.top() + 4.0), vec2(20.0, 22.0));
                            ui.painter().text(x.center(), Align2::CENTER_CENTER, LUCIDE_X.to_string(), lucide(12.0), fullapp_theme::color(ui, Role::TextMuted));
                            if ui.interact(x, ui.make_persistent_id((salt, "unbind", slot)), Sense::click()).on_hover_text(t!("build-property-remove-variable")).clicked() { bindings.remove(RADIUS_KEYS[slot]); }
                            let at = egui::Rect::from_min_size(egui::pos2(rect.right() - 26.0, rect.top() + 4.0), vec2(22.0, 22.0));
                            crate::core::bindings::variable_button_at(ui, at, "Border Radius", *id, RADIUS_KEYS[slot], VarType::Double, bindings, choices);
                        }
                        Some((id, bindings, choices)) => {
                            let mut v = (r[slot] > 0.0).then_some(r[slot]);
                            optional_box(ui, (salt, "corner", slot), &mut v);
                            r[slot] = v.unwrap_or(0.0);
                            let at = egui::Rect::from_min_size(egui::pos2(top.x + w - 26.0, top.y + 4.0), vec2(22.0, 22.0));
                            crate::core::bindings::variable_button_at(ui, at, "Border Radius", *id, RADIUS_KEYS[slot], VarType::Double, bindings, choices);
                        }
                        None => {
                            let mut v = (r[slot] > 0.0).then_some(r[slot]);
                            optional_box(ui, (salt, "corner", slot), &mut v);
                            r[slot] = v.unwrap_or(0.0);
                        }
                    }
                }
            }
            let (rect, _) = cols[1].allocate_exact_size(vec2(cols[1].available_width(), 64.0), Sense::hover());
            let b = egui::Rect::from_center_size(rect.center(), vec2(44.0, 44.0));
            let stroke = Stroke::new(1.5, fullapp_theme::color(&cols[1], Role::TextMuted));
            for (corner, dx, dy) in [(b.left_top(), 1.0, 1.0), (b.right_top(), -1.0, 1.0), (b.left_bottom(), 1.0, -1.0), (b.right_bottom(), -1.0, -1.0)] {
                cols[1].painter().line_segment([corner, corner + vec2(12.0 * dx, 0.0)], stroke);
                cols[1].painter().line_segment([corner, corner + vec2(0.0, 12.0 * dy)], stroke);
            }
        });
        if r != before { *radius = Some(r); }
    }
}

pub(crate) fn optional_box(ui: &mut Ui, id: impl std::hash::Hash, value: &mut Option<f32>) {
    let key = ui.make_persistent_id(("optional-box", id));
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| value.map(|v| crate::render::shaders::dart_double(v as f64)).unwrap_or_default());
    let response = ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut text).vertical_align(egui::Align::Center));
    if response.changed() {
        *value = text.trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v >= 0.0);
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
}

fn widget_props(schema: &mut SchemaUi, canvas: &mut CanvasView, editor: &mut Editor, ui: &mut Ui) {
    match editor.selected_node().map(|n| n.kind) {
        Some(Kind::ChildSlot) => return crate::widget::ui::child_slot::panel(editor, ui),
        Some(Kind::SlidableActionWidget) => return crate::widget::ui::slidable_list_tile::action_panel(editor, ui),
        Some(Kind::RichTextSpan) => return crate::widget::ui::rich_text::span_panel(editor, ui),
        Some(Kind::Tab) => return crate::widget::ui::tab_bar::tab_panel(editor, ui),
        Some(Kind::DataTableHeader) => return crate::widget::ui::data_table::header_panel(editor, ui),
        Some(Kind::RichText) => crate::widget::ui::rich_text::spans_editor(editor, ui),
        Some(Kind::TabBar) => crate::widget::ui::tab_bar::active_tab(editor, ui),
        _ => {}
    }
    let theme = editor.project.theme.clone();
    let mut binding_choices = crate::editor::property::inspector::scoped_choices(editor);
    if editor.page().is_none() {
        crate::editor::data::variable_sources::extend_widget_choices(editor.root(), &mut binding_choices);
    }
    let vars: Vec<(String, VarType)> = editor.project.app_state.iter().chain(editor.project.constants.iter())
        .chain(editor.page().into_iter().flat_map(|page| page.state.iter()))
        .filter(|v| !v.is_list).map(|v| (v.name.clone(), v.ty))
        .chain(editor.project.env_values.iter().filter(|v|!v.private).map(|v|(format!("env.{}",v.name),v.ty))).collect();
    let editing_component = match editor.editing { Editing::Component(id) => Some(id), _ => None };
    let comps: Vec<(u64, String)> = editor.project.components.iter()
        .filter(|c| editing_component.is_none_or(|e| c.id != e && !crate::core::model::reaches_component(&editor.project, &c.root, e)))
        .map(|c| (c.id, c.name.clone())).collect();
    let component_definitions = editor.project.components.clone();
    let spacing_tokens: Vec<(String, f32)> = crate::editor::theme::token_rows(&editor.project, &crate::core::project_setting::theme::SPACING).into_iter()
        .filter_map(|r| Some((r.first()?.clone(), r.get(1)?.parse::<f32>().ok()?))).collect();
    let parent_kind = editor
        .selected
        .and_then(|id| editor.root().and_then(|r| r.parent_of(id)))
        .and_then(|(p, _)| editor.root().and_then(|r| r.find(p)))
        .map(|n| n.kind);
    let sources = editor.project.custom_code.clone();
    let custom_icons = crate::editor::property::icon_picker::custom_icons(&editor.project);
    let mut open_custom = None;
    let mut open_custom_flow = None;
    let q = editor.prop_query.clone();
    let editing_component = matches!(editor.editing, Editing::Component(_));
    let assets = editor.project.assets.clone();
    let breakpoints = editor.project.theme.breakpoints;
    let viewport_width = crate::editor::canvas::screen::device_size(&canvas.current_device(), canvas.landscape).x;
    let media_directory = crate::render::media::storage_dir(editor.path.as_deref());
    let mut imported_image = None;
    let mut image_error = None;
    let index_host = editor.selected.and_then(|list| crate::action::index_scroll_host(&editor.project, list));
    let list_name = editor.selected_node().map(|n| n.display_name()).unwrap_or_default();
    let Some(mut n_part) = editor.selected_node_mut() else { return };
    let n = &mut *n_part;
    ui.data_mut(|d| d.insert_temp(egui::Id::new("right_panel_kind"), n.kind.label().to_string()));
    ui.data_mut(|d| d.insert_temp(egui::Id::new("right_panel_parent"), parent_kind.map(|k| k.label().to_string()).unwrap_or_default()));
    crate::editor::theme::widgets::selector(ui, &theme.widgets, n);
    let id = n.id;
    let k = n.kind;
    let mut layout_undone = false;
    let paginated = n.inspector.backend.as_ref().is_some_and(|q| q.infinite_scroll);
    let mut bindings = n.props.bindings.clone();
    macro_rules! property_row {
        ($ui:expr, $label:expr, $add:expr) => {
            crate::core::bindings::row($ui, $label, k, id, &mut bindings, &binding_choices, $add)
        };
    }
    let p = &mut n.props;

    if k == Kind::Text && matches_query(&q, "Text Properties text") {
        crate::editor::property::text_panel::text_row(ui, id, p, &mut bindings, &binding_choices);
        if crate::editor::code::custom::decode(p.text()).is_some() {
            let var_names: Vec<_> = vars.iter().map(|(n, _)| n.clone()).collect();
            if let Some(idx) = crate::editor::code::custom::function_value_ui(ui, p.text_mut(), &sources, &var_names) { open_custom = Some(idx); }
        }
    }

    if matches!(k, Kind::Carousel | Kind::PageView | Kind::SwipeableStack) && matches_query(&q, "Active Page") {
        crate::widget::ui::page_view::active_page(ui, n);
    }
    let p = &mut n.props;
    property_section(ui, &q, "Visibility", "opacity animated hidden conditional responsive mobile tablet desktop", |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let cond_id = ui.make_persistent_id(("conditional-visibility", id));
        let _ = cond_id;
        let mut conditional = !p.visible_if.is_empty() || bindings.contains_key("visible") || p.spec.contains_key("conditional_visibility");
        if toggle_row(ui, "Conditional", &mut conditional).changed() {
            if conditional { p.spec.insert("conditional_visibility".into(), "1".into()); p.show_in_builder = true; }
            else { p.visible_if.clear(); bindings.remove("visible"); p.spec.remove("conditional_visibility"); }
        }
        if conditional {
            ui.add_space(8.0);
            if let Some(condition) = bindings.get("visible").cloned() {
                let chip = crate::core::bindings::chip(ui, ("visible", id), crate::core::bindings::type_glyph(VarType::Boolean, false), &crate::core::bindings::describe(&condition), false);
                if chip.removed { bindings.remove("visible"); }
            } else {
                let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
                ui.painter().rect_stroke(rect, 8, Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPropertyVariableEdge)), StrokeKind::Inside);
                ui.painter().text(rect.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, ff("Unset"), FontId::proportional(12.0), fullapp_theme::color(ui, Role::BuildPanelUnset));
                response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, t!("build-property-set-from-variable-conditional")));
                crate::editor::property::page_panel::variable_popup(ui, &response, rect.left_center(), ui.make_persistent_id(("visible_variable", id)), VarType::Boolean, "visible", &mut bindings, &binding_choices);
            }
            ui.add_space(9.0);
            let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
            ui.new_child(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::left_to_right(egui::Align::Center))).scope(|ui| {
                square_check(ui, &mut p.show_in_builder, &ff("Show in UI Builder"), Role::TextMuted);
            });
            ui.add_space(-1.0);
        }
        if !p.visible { property_row!(ui, "Visible", |ui| { ui.checkbox(&mut p.visible, ff("Visible")); }); }
        ui.add_space(9.0);
        crate::export::responsive::visibility_ui(ui, &mut p.responsive_visibility, breakpoints, viewport_width);
        if k != Kind::Spacer { ui.add_space(10.0); crate::editor::property::opacity::ui(ui, &mut p.opacity, &binding_choices); }
        ui.add_space(9.0);
    });
    if matches!(k, Kind::Switch | Kind::SwitchListTile | Kind::Slider) {
        property_section(ui, &q, "Platform", "platform type adaptive android", |ui| {
            let f = p.form_mut();
            crate::editor::property::form_kit::body(ui, crate::editor::property::form_kit::FIRST + crate::editor::property::form_kit::UNDER + crate::editor::property::form_kit::FIELD + crate::editor::property::form_kit::END_FIELD, |ui, x, w, top| {
                let ink = top + crate::editor::property::form_kit::FIRST;
                crate::editor::property::form_kit::label(ui, x, ink, &ff("Platform Type"));
                let current = usize::from(f.platform_android);
                let platforms = [ff("Adaptive"), ff("Android")];
                if let Some(i) = crate::editor::property::form_kit::select(ui, crate::editor::property::form_kit::field(x, ink, w), egui::Id::new(("platform-type", id)), &platforms[current], &[platforms[0].as_str(), platforms[1].as_str()], Some(current), 2) { f.platform_android = i == 1; }
            });
        });
    }
    let bare_layout = matches!(k, Kind::Divider | Kind::VerticalDivider | Kind::Spacer);
    if !bare_layout && matches!(parent_kind, Some(Kind::Row) | Some(Kind::Column) | Some(Kind::Flex)) && k != Kind::Spacer && matches_query(&q, "Expansion flex expanded flexible") {
        let vertical = parent_kind != Some(Kind::Row);
        let axis = if vertical { t!("build-property-axis-vertical") } else { t!("build-property-axis-horizontal") };
        let saved_spacing = ui.spacing().item_spacing.y;
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add_space(11.0);
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        let title = ui.painter().text(egui::pos2(row.left(), row.center().y), Align2::LEFT_CENTER, ff("Expansion"), FontId::new(SECTION_TITLE, crate::render::bold_family()), fullapp_theme::color(ui, Role::Text));
        let bar = egui::Rect::from_min_size(egui::pos2(row.right() - 94.0, row.top()), vec2(94.0, 32.0));
        ui.painter().rect_filled(bar, 8, fullapp_theme::color(ui, Role::BuildPropertyModeBar));
        let mode = if p.flex == 0 { 0 } else if p.flexible { 1 } else { 2 };
        let glyphs = if vertical { ['\u{e43c}', '\u{e43e}', '\u{e1c7}'] } else { ['\u{e43b}', '\u{e43d}', '\u{e1c6}'] };
        let tips = [t!("build-property-expansion-default", axis = axis.clone()), t!("build-property-expansion-flexible", axis = axis.clone()), t!("build-property-expansion-expanded", axis = axis.clone())];
        for i in 0..3 {
            let cell = egui::Rect::from_min_size(egui::pos2(bar.left() + 3.0 + 29.0 * i as f32, bar.top() + 3.0), vec2(28.0, 26.0));
            let resp = ui.interact(cell, ui.make_persistent_id(("expansion-mode", id, i)), Sense::click());
            if mode == i { ui.painter().rect_filled(cell, 6, fullapp_theme::color(ui, Role::FormSurface)); }
            ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyphs[i].to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if mode == i || resp.hovered() { fullapp_theme::color(ui, Role::Text) } else { fullapp_theme::color(ui, Role::TextMuted) });
            if resp.on_hover_text(&tips[i]).clicked() {
                match i { 0 => { p.flex = 0; p.flexible = false; } 1 => { p.flex = p.flex.max(1); p.flexible = true; } _ => { p.flex = p.flex.max(1); p.flexible = false; } }
            }
        }
        let flex_box = egui::Rect::from_min_size(egui::pos2(bar.left() - 64.0, row.top()), vec2(56.0, 32.0));
        ui.painter().rect_stroke(flex_box, 8, Stroke::new(1.0, if p.flex > 0 { fullapp_theme::color(ui, Role::BuildPanelEdge) } else { fullapp_theme::color(ui, Role::BuildPropertyFlexEdgeOff) }), StrokeKind::Inside);
        let key = ui.make_persistent_id(("expansion-flex", id));
        let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| if p.flex > 1 { p.flex.to_string() } else { String::new() });
        let inner = egui::Rect::from_min_max(egui::pos2(flex_box.left() + 10.0, flex_box.top() + 1.0), egui::pos2(flex_box.right() - 4.0, flex_box.bottom() - 1.0));
        let response = ui.put(inner, egui::TextEdit::singleline(&mut text).frame(false).interactive(p.flex > 0).font(FontId::proportional(13.0)).text_color(fullapp_theme::color(ui, Role::Text)).margin(egui::Margin::ZERO)
            .vertical_align(egui::Align::Center).hint_text(RichText::new(ff("Flex")).size(13.0).color(fullapp_theme::color(ui, Role::TextMuted))));
        let response = if p.flex > 0 { response } else { response.on_hover_text(t!("build-property-flex-disabled")) };
        if response.changed() { if let Ok(v) = text.trim().parse::<u32>() { if (1..=99).contains(&v) { p.flex = v as _; } } }
        if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
        title_info(ui, row, ui.rect_contains_pointer(row), title.width(), &t!("build-property-flex-info"));
        ui.add_space(10.0);
        section_rule(ui);
        ui.spacing_mut().item_spacing.y = saved_spacing;
    }
    if !bare_layout {
    property_section(ui, &q, "Padding", "padding spacing", |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        if k == Kind::Button {
            let before = outer_padding(p);
            let mut outer = before;
            crate::editor::property::common_props::padding(ui, id, &mut outer, &spacing_tokens);
            if outer != before {
                if outer == [0.0; 4] { p.spec.remove("outer_padding"); } else { p.spec.insert("outer_padding".into(), outer.map(|v| v.to_string()).join(",")); }
            }
        } else {
            crate::editor::property::common_props::padding(ui, id, &mut p.padding, &spacing_tokens);
        }
    });
    property_section(ui, &q, "Alignment", "alignment position padding & alignment", |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut value = crate::editor::property::common_props::align_self(p);
        crate::editor::property::common_props::alignment(ui, id, &mut value);
        crate::editor::property::common_props::set_align_self(p, value);
    });
    property_section(ui, &q, "Value Key", "testing key identifier", |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        crate::editor::property::common_props::value_key(ui, id, &mut n.inspector.testing_key);
    });
    }
    if matches!(k, Kind::ListTile | Kind::SlidableListTile) {
        p.bindings = bindings.clone();
        crate::widget::ui::slidable_list_tile::slidable_properties(ui, &q, n);
        bindings = n.props.bindings.clone();
    }
    let p = &mut n.props;
    let k = n.kind;

    if k == Kind::ListView && n.inspector.dynamic.is_some() {
        let mut ctx = crate::widget::ui::panel::PanelCtx { kind: k, id, props: p, theme: &theme, bindings: &mut bindings, choices: &binding_choices, assets: &assets,
            custom_icons: &custom_icons, spacing_tokens: &spacing_tokens, children: &n.children, undone: false,
            media_directory: &media_directory, imported: None, testing_key: &mut n.inspector.testing_key, query: &q,
            components: &comps, paginated, index_host: index_host.as_deref(), name: &list_name, columns: None, select_parent: false, vars: &vars,
            custom_code: &sources, component_definitions: &component_definitions, component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None, flows: &n.flows };
        crate::widget::ui::panel::draw_sections(ui, &q, &crate::widget::ui::list_view::EMPTY, &mut ctx);
    }

    if k == Kind::TextField {
        let mut ctx = crate::widget::ui::panel::PanelCtx { kind: k, id, props: p, theme: &theme, bindings: &mut bindings, choices: &binding_choices, assets: &assets,
            custom_icons: &custom_icons, spacing_tokens: &spacing_tokens, children: &n.children, undone: false,
            media_directory: &media_directory, imported: None, testing_key: &mut n.inspector.testing_key, query: &q,
            components: &comps, paginated, index_host: index_host.as_deref(), name: &list_name, columns: None, select_parent: false, vars: &vars,
            custom_code: &sources, component_definitions: &component_definitions, component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None, flows: &n.flows };
        crate::widget::ui::panel::draw_sections(ui, &q, &crate::widget::ui::text_field::LEAD, &mut ctx);
    }
    let title = if matches!(k, Kind::RichText | Kind::Markdown | Kind::Chart | Kind::ToggleIcon | Kind::AudioPlayer | Kind::Tooltip | Kind::Form | Kind::CreditCardForm) { format!("\0{} Properties", k.label()) } else if let Some(t) = crate::editor::property::widget_specs::title(k) { t.to_string() } else if k == Kind::DropDown && p.spec.get("option_labels").is_some_and(|v| v == "true") { "Define Options Values".to_string() } else if matches!(k, Kind::ChoiceChips | Kind::DropDown | Kind::RadioButton | Kind::CheckboxGroup) { "Define Options".to_string() } else if k == Kind::GridView { "GridView Properties".to_string() } else if k == Kind::Tooltip { "Tooltip Properties".to_string() } else if k == Kind::RatingBar { "Rating Bar Properties".to_string() } else if k == Kind::CountController { "Count Controller Properties".to_string() } else if k == Kind::CheckboxListTile { "Checkbox List Tile Properties".to_string() } else if k == Kind::SwitchListTile { "Switch List Tile Properties".to_string() } else if matches!(k, Kind::ListTile | Kind::SlidableListTile) { "Style Properties".to_string() } else if k == Kind::IconButton { "Button Default Style".to_string() } else if k == Kind::ProgressBar { "Progress Bar Properties".to_string() } else if k == Kind::Image || k == Kind::CircleImage { "Image".to_string() } else if k == Kind::Signature { "Signature".to_string() } else if k == Kind::Button { "Button Text".to_string() } else if k == Kind::TextField { "Text Field Properties".to_string() } else if k == Kind::PageView { "Page View Properties".to_string() } else if matches!(k, Kind::RichText | Kind::Markdown | Kind::Chart) { format!("\0{} Properties", k.label()) } else if k == Kind::ConditionalBuilder { "Conditional Builder Properties".to_string() } else if k == Kind::AspectRatio { "Aspect Ratio".to_string() } else if k == Kind::Timer { "Timer".to_string() } else { format!("{} Properties", k.label()) };
    let words = if k == Kind::CustomWidget { "width height size enforce parameters callbacks text style color icon value options" } else { "text style color icon value options" };
    if !matches!(k, Kind::TabBar | Kind::PaginatedDataTable) { property_section(ui, &q, &title, words, |ui| match k {
        Kind::Text | Kind::Divider | Kind::VerticalDivider | Kind::Spacer | Kind::Wrap | Kind::Stack | Kind::Container | Kind::Row | Kind::Column | Kind::Flex
        | Kind::Icon | Kind::IconButton | Kind::ToggleIcon | Kind::Badge | Kind::Image | Kind::CircleImage | Kind::Button | Kind::Card | Kind::RichText
        | Kind::Checkbox | Kind::CheckboxListTile | Kind::Switch | Kind::SwitchListTile | Kind::DropDown | Kind::RadioButton | Kind::ChoiceChips | Kind::CheckboxGroup | Kind::TextField
        | Kind::Slider | Kind::RatingBar | Kind::CountController | Kind::PinCode | Kind::CreditCardForm | Kind::Signature | Kind::ListTile | Kind::SlidableListTile | Kind::ListView
        | Kind::GridView | Kind::StaggeredView | Kind::DataTable | Kind::PageView | Kind::Carousel | Kind::Expandable | Kind::StickyHeader
        | Kind::ProgressBar | Kind::Timer | Kind::Tooltip | Kind::AspectRatio | Kind::Blur | Kind::Transform
        | Kind::Form | Kind::ConditionalBuilder | Kind::MouseRegion | Kind::Draggable | Kind::DragTarget | Kind::SwipeableStack | Kind::FlippableCard
        | Kind::Markdown | Kind::HtmlView | Kind::Barcode | Kind::LottieAnimation | Kind::RiveAnimation
        | Kind::VideoPlayer | Kind::AudioPlayer | Kind::YoutubePlayer | Kind::MediaDisplay | Kind::WebView | Kind::PdfViewer
        | Kind::GoogleMap | Kind::StaticMap | Kind::PlacePicker | Kind::LanguageSelector | Kind::Calendar | Kind::Chart
        | Kind::MuxBroadcast | Kind::AdBanner | Kind::ChatPage | Kind::GenUIChat | Kind::NativePaywall | Kind::ChatPreview | Kind::ShaderWrapper | Kind::ShaderFill
        | Kind::CustomWidget | Kind::ComponentRef | Kind::PlaceholderWidget => {
            if let Some(spec) = crate::widget::spec(k).map(|s| crate::widget::ui::ui(s.kind)) {
                let mut ctx = crate::widget::ui::panel::PanelCtx { kind: k, id, props: p, theme: &theme, bindings: &mut bindings, choices: &binding_choices, assets: &assets,
                    custom_icons: &custom_icons, spacing_tokens: &spacing_tokens, children: &n.children, undone: false,
                    media_directory: &media_directory, imported: None, testing_key: &mut n.inspector.testing_key, query: &q,
            components: &comps, paginated, index_host: index_host.as_deref(), name: &list_name, columns: None, select_parent: false, vars: &vars,
            custom_code: &sources, component_definitions: &component_definitions, component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None, flows: &n.flows };
                crate::widget::ui::panel::draw(ui, spec.panel, &mut ctx);
                layout_undone |= ctx.undone;
                match ctx.imported {
                    Some(Ok(source)) => imported_image = Some(source),
                    Some(Err(e)) => image_error = Some(e),
                    None => {}
                }
                if ctx.open_custom.is_some() { open_custom = ctx.open_custom; }
                if let Some(trigger) = ctx.open_flow { open_custom_flow = Some((id, trigger)); }
            }
        }
        _ => {}
    }); }

    let mut table_columns = None;
    if let Some(spec) = Some(crate::widget::ui::ui(k)).filter(|s| !s.sections.is_empty()) {
        let mut ctx = crate::widget::ui::panel::PanelCtx { kind: k, id, props: p, theme: &theme, bindings: &mut bindings, choices: &binding_choices, assets: &assets,
            custom_icons: &custom_icons, spacing_tokens: &spacing_tokens, children: &n.children, undone: false,
            media_directory: &media_directory, imported: None, testing_key: &mut n.inspector.testing_key, query: &q,
            components: &comps, paginated, index_host: index_host.as_deref(), name: &list_name, columns: None, select_parent: false, vars: &vars,
            custom_code: &sources, component_definitions: &component_definitions, component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None, flows: &n.flows };
        crate::widget::ui::panel::draw_sections(ui, &q, spec.sections, &mut ctx);
        layout_undone |= ctx.undone;
        table_columns = ctx.columns;
    }
    if let Some(count) = table_columns {
        crate::widget::data_table::resize_table_columns(n, count);
    }
    let p = &mut n.props;
    let _ = editing_component;
    p.bindings = bindings;
    if k == Kind::ConditionalBuilder {
        crate::widget::conditional_builder::fit_branches(n);
    }
    if !matches!(k, Kind::Row | Kind::Column | Kind::Flex | Kind::ListView | Kind::Text | Kind::Image | Kind::CircleImage | Kind::GridView | Kind::Stack) && matches_query(&q,"Additional Properties keyboard input scroll axis overflow") {crate::editor::property::inspector::advanced_ui(ui,&q,n,&binding_choices);}
    let no_flutter_properties = matches!(n.kind, Kind::StaticMap | Kind::GoogleMap | Kind::AdBanner | Kind::MediaDisplay | Kind::PdfViewer | Kind::Button | Kind::IconButton | Kind::VideoPlayer | Kind::YoutubePlayer | Kind::WebView | Kind::AudioPlayer);
    if !no_flutter_properties && matches_query(&q, "Additional Flutter Properties") { crate::editor::property::inspector::additional_ui(ui, &q, n); }
    if n.kind == Kind::Button && q.is_empty() { ui.add_space(12.0); }
    drop(n_part);
    if let Some(source) = imported_image { if !editor.project.assets.contains(&source) { editor.project.scope().assets.push(source); } }
    if let Some(error) = image_error { editor.toast(error); }
    if layout_undone {
        editor.toast(format!("{}\n{}\n\n{}", crate::studio::UNDONE_TITLE, crate::studio::UNDONE_BODY, t!("build-property-could-not-be-rendered", name = ff(k.label()))));
        editor.selected = None;
    }
    if let Some((id, trigger)) = open_custom_flow {
        editor.flow_editor = Some(crate::action::FlowEditor::new(crate::action::FlowTarget::Widget(id), trigger));
        editor.right = RightTab::Actions;
    }
    if let Some(idx) = open_custom {
        schema.code_return = None;
        schema.code_sel = idx;
        schema.code_tab = 0;
        editor.left = LeftTab::CustomCode;
    }

}

pub fn page_element(ctx: &egui::Context, page: u64) -> Option<String> {
    ctx.data_mut(|d| d.get_temp::<String>(egui::Id::new(("page_element", page))))
}

pub fn select_page_element(ctx: &egui::Context, page: u64, element: Option<&str>) {
    ctx.data_mut(|d| match element {
        Some(e) => d.insert_temp(egui::Id::new(("page_element", page)), e.to_string()),
        None => d.remove::<String>(egui::Id::new(("page_element", page))),
    });
}

pub(crate) fn square_check(ui: &mut Ui, on: &mut bool, text: &str, role: Role) -> egui::Response {
    let color = fullapp_theme::color(ui, role);
    let font = FontId::proportional(12.5);
    let text_w = ui.painter().layout_no_wrap(text.to_string(), font.clone(), color).size().x;
    let (rect, mut response) = ui.allocate_exact_size(vec2(26.0 + text_w, 24.0), Sense::click());
    if response.clicked() { *on = !*on; response.mark_changed(); }
    let square = egui::Rect::from_center_size(egui::pos2(rect.left() + 8.0, rect.center().y), vec2(16.0, 16.0));
    let painter = ui.painter();
    if *on {
        painter.rect_filled(square, 3, fullapp_theme::color(ui, Role::Accent));
        painter.text(square.center(), Align2::CENTER_CENTER, '\u{e06c}', FontId::new(12.0, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui, Role::AccentText));
    } else {
        painter.rect_stroke(square.shrink(0.75), 3, Stroke::new(1.5, if response.hovered() { fullapp_theme::color(ui, Role::TextMuted) } else { fullapp_theme::color(ui, Role::BuildPropertyCheckEdge) }), egui::StrokeKind::Inside);
    }
    painter.text(egui::pos2(rect.left() + 24.0, rect.center().y), Align2::LEFT_CENTER, text, font, color);
    response
}

pub(crate) fn lucide_text(glyph: char, size: f32) -> RichText {
    RichText::new(glyph.to_string()).font(FontId::new(size, egui::FontFamily::Name("lucide-light".into())))
}

pub fn page_element_props(editor: &mut Editor, ui: &mut Ui, element: &str) {
    let Some(pg) = editor.page_mut() else { return };
    match element {
        "FloatingActionButton" => if let Some(icon) = pg.fab.as_mut() {
            row(ui, "Icon", |ui| icon_combo(ui, "fabico", icon));
        },
        _ => {}
    }
}

pub(crate) fn color_chip(ui: &mut Ui, id: impl std::hash::Hash, c: &mut ColorRef, theme: &Theme, default: ColorRef) {
    let shown = match c {
        ColorRef::Theme(n) => n.clone(),
        ColorRef::Custom([255, 255, 255, 255]) => ff("White"),
        ColorRef::Custom([0, 0, 0, 255]) => ff("Black"),
        ColorRef::Custom([_, _, _, 0]) => ff("Transparent"),
        ColorRef::Custom([r, g, b, a]) if *a != 255 => format!("#{a:02X}{r:02X}{g:02X}{b:02X}"),
        ColorRef::Custom(v) if ui.data(|d| d.get_temp::<bool>(egui::Id::new("color_chip_lower"))).unwrap_or(false) => format!("#{:02x}{:02x}{:02x}", v[0], v[1], v[2]),
        ColorRef::Custom(v) => format!("#{:02X}{:02X}{:02X}", v[0], v[1], v[2]),
        ColorRef::None => ff("Unset"),
    };
    let unset = *c == ColorRef::None;
    let inherited = default != ColorRef::None && *c == default && ui.data(|d| d.get_temp::<bool>(egui::Id::new("color_chip_inherit"))).unwrap_or(false);
    let swatch = match c {
        ColorRef::Theme(n) => c32(theme.color(n, false)),
        ColorRef::Custom(v) => c32(*v),
        ColorRef::None => Color32::TRANSPARENT,
    };
    let popup_id = ui.make_persistent_id(("color_chip", &id));
    let wide = ui.data(|d| d.get_temp::<bool>(egui::Id::new("color_chip_wide"))).unwrap_or(false);
    let (r, resp) = ui.allocate_exact_size(vec2(if wide { ui.available_width() } else { ui.available_width().min(160.0) }, 30.0), Sense::click());
    ui.painter().rect(r, CornerRadius::same(8), Color32::TRANSPARENT, Stroke::new(1.0, if resp.hovered() { fullapp_theme::color(ui, Role::Accent) } else { fullapp_theme::color(ui, Role::PanelFieldEdge) }), StrokeKind::Inside);
    if !unset { panel_tip(ui, &resp, &format!("#{:02X}{:02X}{:02X}", swatch.r(), swatch.g(), swatch.b())); }
    let sw = egui::Rect::from_center_size(r.left_center() + vec2(17.0, 0.0), vec2(15.0, 15.0));
    ui.painter().rect(sw, CornerRadius::same(4), swatch, Stroke::new(1.0, fullapp_theme::color(ui, Role::Line)), StrokeKind::Inside);
    let room = r.width() - 33.0 - if unset || inherited { 8.0 } else { 26.0 };
    let mut label = shown.clone();
    let font = fullapp_ui::control::semibold(13.0);
    while label.chars().count() > 1 && ui.painter().layout_no_wrap(format!("{label}…"), font.clone(), fullapp_theme::color(ui, Role::Text)).size().x > room { label.pop(); }
    if label != shown { label = format!("{}…", label.trim_end()); }
    ui.painter().text(r.left_center() + vec2(33.0, 0.0), Align2::LEFT_CENTER, &label, font, if unset { fullapp_theme::color(ui, Role::TextMuted) } else { fullapp_theme::color(ui, Role::Text) });
    let x = egui::Rect::from_center_size(r.right_center() - vec2(15.0, 0.0), vec2(20.0, 20.0));
    if !unset && !inherited { ui.painter().text(x.center(), Align2::CENTER_CENTER, LUCIDE_X.to_string(), FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui, Role::TextMuted)); }
    let resp = resp.on_hover_text(&shown);
    let on_x = !unset && !inherited && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| x.contains(p));
    if resp.clicked() && on_x {
        *c = default;
    } else if resp.clicked() {
        egui::Popup::toggle_id(ui.ctx(), popup_id);
    }
    egui::Popup::from_response(&resp).id(popup_id).open_memory(None).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_min_width(220.0);
        for tc in &theme.colors {
            ui.horizontal(|ui| {
                let (sr, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                ui.painter().rect_filled(sr, CornerRadius::same(3), c32(tc.light));
                if ui.selectable_label(*c == ColorRef::Theme(tc.name.clone()), &tc.name).clicked() {
                    *c = ColorRef::Theme(tc.name.clone());
                }
            });
        }
        ui.separator();
        let mut col = swatch;
        if egui::color_picker::color_edit_button_srgba(ui, &mut col, egui::color_picker::Alpha::OnlyBlend).on_hover_text(t!("build-property-custom-color")).changed() {
            *c = ColorRef::Custom(col.to_srgba_unmultiplied());
        }
    });
}

#[cfg(test)]
fn page_toggle(ui: &mut Ui, label: &str, on: &mut bool) -> egui::Response {
    ui.horizontal(|ui| {
        ui.set_min_height(32.0);
        let width = (ui.available_width() - 34.0 - ui.spacing().item_spacing.x).max(1.0);
        let text = ui.allocate_ui_with_layout(vec2(width, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_width(width);
            ui.add(egui::Label::new(RichText::new(label).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5)).wrap().sense(Sense::click()))
        }).inner;
        if text.clicked() { *on = !*on; }
        let mut response = toggle(ui, on).union(text.clone());
        if text.clicked() { response.mark_changed(); }
        response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, label));
        response
    }).inner
}

#[cfg(test)]
mod scaffold_tests {
    use super::*;

    #[test]
    fn a_number_field_takes_what_flutterflows_takes() {
        let typed = |keys: &str| keys.chars().fold(String::new(), |text, c| number_text(&format!("{text}{c}")));
        assert_eq!(typed("1e40"), "140");
        assert_eq!(typed("inf"), "");
        assert_eq!(typed("NaN"), "");
        assert_eq!(typed("-1"), "-1");
        assert_eq!(number_text("1.2.3"), "1.2");
        assert_eq!(number_text("1e40"), "1");
    }

    #[test]
    fn color_selector_fits_the_inspector_with_original_fonts() {
        for width in [260.0, 278.0, 306.0] {
            let ctx = egui::Context::default();
            crate::setup_style(&ctx);
            let mut color = ColorRef::theme("Primary Background");
            let mut bounds = (0.0_f32, 0.0_f32);
            let _ = ctx.run(egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 100.0))),
                ..Default::default()
            }, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let right = ui.max_rect().right();
                    color_field(ui, "original-font-layout", &mut color, &Theme::default(), false);
                    bounds = (ui.min_rect().right(), right);
                });
            });
            assert!(bounds.0 <= bounds.1 + 1.0, "Color selector overflows at {width}: {bounds:?}");
        }
    }
    use crate::gate::audit::ui_test::click;

    #[test]
    fn page_scaffold_controls_edit_persisted_options_at_both_editor_sizes() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::for_test_sample(&ctx);
            app.selected = None;
            app.prop_query = "Scaffold".into();
            click(&ctx, &mut app, size, "Exclude Background Dismiss from Accessibility");
            click(&ctx, &mut app, size, "Disable Android Back Button");
            if size[1] < 800.0 {
                crate::gate::audit::ui_test::frame(&ctx, &mut app, size, vec![
                    egui::Event::PointerMoved(egui::pos2(size[0] - 100.0, size[1] - 100.0)),
                    egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -130.0), modifiers: egui::Modifiers::NONE },
                ]);
            }
            click(&ctx, &mut app, size, "Disable Resize To Avoid Bottom Inset");
            let page = app.page().unwrap();
            assert!(page.exclude_background_dismiss_from_accessibility);
            assert!(page.disable_android_back_button);
            assert!(page.disable_resize_to_avoid_bottom_inset);
            let saved = serde_json::to_string(&app.project).unwrap();
            let restored: Project = serde_json::from_str(&saved).unwrap();
            assert_eq!(restored.pages, app.project.pages);
            click(&ctx, &mut app, size, "Disable Android Back Button");
            assert!(!app.page().unwrap().disable_android_back_button);
        }
    }

    #[test]
    fn independent_safe_area_controls_apply_original_mode_and_edge_rules() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::for_test_sample(&ctx);
            app.selected = None;
            app.prop_query = "Scaffold".into();
            click(&ctx, &mut app, size, "\u{e257}");
            assert_eq!(app.page().unwrap().safe_area_edges, Some(SafeAreaEdges::all(true)));
            app.page_mut().unwrap().safe_area_edges = Some(SafeAreaEdges { left: true, top: false, right: false, bottom: true });
            let saved = serde_json::to_string(&app.project).unwrap();
            let restored: Project = serde_json::from_str(&saved).unwrap();
            assert_eq!(restored.pages, app.project.pages);
            click(&ctx, &mut app, size, "Safe Area");
            assert_eq!(app.page().unwrap().safe_area_edges, Some(SafeAreaEdges::all(false)));
            click(&ctx, &mut app, size, "\u{e167}");
            assert_eq!(app.page().unwrap().safe_area_edges, None);
            assert!(app.page().unwrap().safe_area);
        }
    }

    #[test]
    fn scaffold_control_columns_align_and_color_picker_fits() {
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let mut on = false;
        let mut rights = vec![];
        let mut color = ColorRef::theme("Primary Background");
        let mut color_bounds = (0.0_f32, 0.0_f32);
        let _ = ctx.run(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(306.0, 400.0))), ..Default::default() }, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                for label in ["Safe Area", "Exclude Background Dismiss from Accessibility", "Disable Android Back Button"] {
                    rights.push(page_toggle(ui, label, &mut on).rect.right());
                }
                ui.scope(|ui| {
                    let right = ui.max_rect().right();
                    color_field(ui, "scaffold-color-layout", &mut color, &Theme::default(), false);
                    color_bounds = (ui.min_rect().right(), right);
                });
            });
        });
        assert!(rights.iter().all(|right| (right - rights[0]).abs() < 1.0), "Misaligned switches: {rights:?}");
        assert!(color_bounds.0 <= color_bounds.1 + 1.0, "Color field overflows: {color_bounds:?}");
    }
}

fn component_props(editor: &mut Editor, ui: &mut Ui) {
    let types = crate::editor::data::values::type_names(&editor.project);
    crate::editor::property::inspector::heading(ui, &t!("build-property-component-parameters"), &t!("build-property-inputs-supplied-by-each-component-instance"));
    let classes: Vec<(String, String)> = crate::editor::data::custom_classes::classes(&editor.project).into_iter().filter(|c| !c.is_enum).map(|c| (c.import, c.name)).collect();
    if let Some(root) = editor.root_mut() {
        component_parameters_editor(ui, root.id, &mut root.inspector.component_parameters, &types, &classes);
    }
    if crate::widget::child_slot::child_slots_missing(&editor.project) {
        crate::widget::child_slot::sync_child_slots(editor.project.scope());
    }
    ui.add_space(8.0);
    if ui.button(t!("build-property-edit-component-state")).clicked() { editor.right = RightTab::LocalState; }
    ui.add_space(6.0);
    if ui.button(t!("build-property-back-to-pages")).clicked() {
        editor.editing = Editing::Page(editor.project.initial_page);
        editor.selected = None;
    }
}

fn component_parameters_editor(ui: &mut Ui, component: u64, saved: &mut Vec<crate::core::model::Variable>, types: &[String], classes: &[(String, String)]) {
    use crate::core::model::{Variable, VarType};
    let draft_id = egui::Id::new(("component-parameter-draft", component));
    let mut draft: Vec<Variable> = ui.data(|d| d.get_temp(draft_id)).unwrap_or_else(|| saved.clone());
    let names: Vec<String> = draft.iter().map(|v| v.name.clone()).collect();
    let mut remove = None;
    for (i, v) in draft.iter_mut().enumerate() {
        ui.push_id(("component-parameter", i), |ui| {
            egui::Frame::new().fill(fullapp_theme::color(ui, Role::SurfaceRaised)).stroke(Stroke::new(1.0, fullapp_theme::color(ui, Role::Line))).corner_radius(8).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let title = if v.ty == VarType::ChildWidget { t!("build-property-child-widget-n", number = (i + 1).to_string()) } else { t!("build-property-parameter-n", number = (i + 1).to_string()) };
                    ui.label(RichText::new(title).font(FontId::new(13.0, crate::render::bold_family())).color(fullapp_theme::color(ui, Role::Text)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(lucide_text(LUCIDE_TRASH, 13.0).color(fullapp_theme::color(ui, Role::TextMuted))).frame(false)).on_hover_text(t!("delete")).clicked() { remove = Some(i); }
                    });
                });
                ui.label(RichText::new(ff("Parameter Name")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
                ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut v.name).vertical_align(egui::Align::Center));
                ui.label(RichText::new(ff("Description")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
                ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut v.description).vertical_align(egui::Align::Center));
                ui.label(RichText::new(ff("Type")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
                let shown = ff(v.ty.label());
                dropdown(ui, &shown, |ui| {
                    for ty in VarType::ALL.into_iter().chain([VarType::ChildWidget, VarType::Action]) {
                        if ui.selectable_label(v.ty == ty, ff(ty.label())).clicked() { v.ty = ty; ui.close(); }
                    }
                });
                if matches!(v.ty, VarType::DataType | VarType::Enum) {
                    let is_enum = v.ty == VarType::Enum;
                    let options: Vec<&str> = types.iter().filter(|n| n.starts_with("enum:") == is_enum).map(|n| n.trim_start_matches("enum:")).collect();
                    ui.label(RichText::new(if is_enum { ff("Enum") } else { ff("Data Type Name") }).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
                    let current = v.data_type.clone();
                    dropdown(ui, &if current.is_empty() { t!("build-property-select") } else { current.clone() }, |ui| {
                        for name in &options { if ui.selectable_label(current == *name, *name).clicked() { v.data_type = name.to_string(); ui.close(); } }
                    });
                }
                ui.horizontal(|ui| {
                    if matches!(v.ty, VarType::ChildWidget | VarType::Action) { v.is_list = false; } else { ui.checkbox(&mut v.is_list, RichText::new(ff("Is List")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5)); }
                    ui.checkbox(&mut v.required, RichText::new(ff("Required")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
                });
                if v.ty == VarType::Action {
                    let mut remove_arg = None;
                    for (j, a) in v.action_args.iter_mut().enumerate() {
                        ui.push_id(("action-arg", j), |ui| {
                            egui::Frame::new().stroke(Stroke::new(1.0, fullapp_theme::color(ui, Role::Line))).corner_radius(8).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(t!("build-property-action-parameter-n", number = (j + 1).to_string())).font(FontId::new(12.5, crate::render::bold_family())).color(fullapp_theme::color(ui, Role::Text)));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.add(egui::Button::new(lucide_text(LUCIDE_TRASH, 12.0).color(fullapp_theme::color(ui, Role::TextMuted))).frame(false)).clicked() { remove_arg = Some(j); }
                                    });
                                });
                                ui.label(RichText::new(ff("Parameter Name")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0));
                                ui.add_sized([ui.available_width(), 28.0], egui::TextEdit::singleline(&mut a.name).vertical_align(egui::Align::Center));
                                ui.label(RichText::new(ff("Description")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0));
                                ui.add_sized([ui.available_width(), 28.0], egui::TextEdit::singleline(&mut a.description).vertical_align(egui::Align::Center));
                                ui.label(RichText::new(ff("Type")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0));
                                let shown = ff(a.ty.label());
                                dropdown(ui, &shown, |ui| {
                                    for ty in VarType::ALL { if ui.selectable_label(a.ty == ty, ff(ty.label())).clicked() { a.ty = ty; ui.close(); } }
                                });
                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut a.is_list, RichText::new(ff("Is List")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0));
                                    let mut nullable = !a.required;
                                    if ui.checkbox(&mut nullable, RichText::new(ff("Nullable")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0)).changed() { a.required = !nullable; }
                                });
                            });
                        });
                    }
                    if let Some(j) = remove_arg { v.action_args.remove(j); }
                    if fullapp_ui::control::add_animated(ui, &t!("build-property-add-parameter"), true).clicked() {
                        let mut a = Variable::new("", VarType::Integer, "");
                        a.required = false;
                        v.action_args.push(a);
                    }
                }
                if v.ty == VarType::CustomClass { custom_class_menus(ui, &mut v.data_type, classes); }
                if v.ty != VarType::ChildWidget && !v.required {
                    ui.label(RichText::new(if v.is_list { ff("Default Value (JSON list)") } else { ff("Default Value") }).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
                    ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut v.default).vertical_align(egui::Align::Center));
                }
                if !crate::editor::property::inspector::valid_identifier(&v.name) { ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorYellow), t!("build-property-enter-a-valid-parameter-name")); }
                if names.iter().filter(|n| **n == v.name).count() > 1 { ui.colored_label(fullapp_theme::color(ui, Role::BuildEditorYellow), t!("build-property-this-parameter-name-is-already-in-use")); }
            });
        });
        ui.add_space(6.0);
    }
    if let Some(i) = remove { draft.remove(i); }
    if fullapp_ui::control::add_animated(ui, &t!("build-property-add-parameter"), true).clicked() {
        let mut v = Variable::new("", VarType::String, "");
        v.name = (1..).map(|i| format!("parameter{i}")).find(|n| !names.contains(n)).unwrap_or_default();
        draft.push(v);
    }
    let mut keep = true;
    if draft != *saved {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new(t!("save")).color(fullapp_theme::color(ui, Role::AccentText)).strong()).fill(fullapp_theme::color(ui, Role::Accent)).min_size(vec2(70.0, 30.0))).clicked() {
                    *saved = draft.clone();
                    keep = false;
                }
                if ui.add(egui::Button::new(RichText::new(t!("build-property-discard")).color(fullapp_theme::color(ui, Role::Text))).min_size(vec2(80.0, 30.0))).clicked() { keep = false; }
            });
        });
    }
    if keep && draft != *saved { ui.data_mut(|d| d.insert_temp(draft_id, draft)); } else { ui.data_mut(|d| d.remove::<Vec<Variable>>(draft_id)); }
}

pub(crate) fn custom_class_menus(ui: &mut Ui, class: &mut String, classes: &[(String, String)]) {
    let source_id = ui.make_persistent_id("custom-class-source");
    let current_source = classes.iter().find(|(_, name)| name == class).map(|(s, _)| s.clone());
    let mut source: Option<String> = ui.data(|d| d.get_temp(source_id)).or(current_source);
    let mut sources: Vec<&String> = classes.iter().map(|(s, _)| s).collect();
    sources.dedup();
    let file = |s: &str| s.rsplit('/').next().unwrap_or(s).to_string();
    ui.label(RichText::new(ff("Source")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
    let shown = source.as_deref().map(file).unwrap_or_else(|| t!("build-property-select"));
    dropdown(ui, &shown, |ui| {
        if sources.is_empty() { ui.label(RichText::new(t!("build-property-no-custom-classes-in-this-project-s-code")).color(fullapp_theme::color(ui, Role::TextMuted))); }
        for s in &sources { if ui.selectable_label(source.as_deref() == Some(s.as_str()), file(s)).clicked() { source = Some((*s).clone()); ui.close(); } }
    });
    ui.data_mut(|d| if let Some(s) = &source { d.insert_temp(source_id, s.clone()); });
    ui.label(RichText::new(ff("Class")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.5));
    let shown_class = if class.is_empty() { t!("build-property-select") } else { class.clone() };
    dropdown(ui, &shown_class, |ui| {
        for (s, name) in classes {
            if source.as_deref().is_some_and(|src| src != s) { continue; }
            if ui.selectable_label(class == name, name.as_str()).clicked() { *class = name.clone(); ui.close(); }
        }
    });
}

pub fn toggle(ui: &mut Ui, on: &mut bool) -> egui::Response {
    let accent = fullapp_theme::color(ui, Role::Accent);
    toggle_with_color(ui, on, accent)
}

pub fn toggle_with_color(ui: &mut Ui, on: &mut bool, on_color: Color32) -> egui::Response {
    fullapp_ui::toggle_with_color(ui, on, on_color)
}

pub(crate) fn action_blocks_view(editor: &mut Editor, ui: &mut Ui) {
    use crate::action::{FlowEditor, FlowTarget};
    let dialog_id = egui::Id::new("new_action_block_dialog");
    let scope_id = egui::Id::new("action_block_scope_page");
    let mut page_level = ui.data(|d| d.get_temp::<bool>(scope_id)).unwrap_or(false);
    ui.label(RichText::new(ff("Scope")).color(fullapp_theme::color(ui, Role::TextMuted)).size(13.0));
    ui.add_space(6.0);
    let (scope_box, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    let list_id = egui::Id::new("action_block_scope_list");
    let dark = fullapp_theme::color(ui, Role::FieldFillDeep);
    let scope_names = [ff("App Level"), ff("Page Level")];
    crate::editor::property::text_panel::select(ui, scope_box, list_id, dark, &scope_names[usize::from(page_level)]);
    if let Some(i) = crate::editor::property::text_panel::list(ui, list_id, scope_box, scope_box.width(), &scope_names, Some(usize::from(page_level)), 2) { page_level = i == 1; }
    ui.data_mut(|d| d.insert_temp(scope_id, page_level));
    let page = if page_level { Some(match editor.editing { Editing::Page(id) | Editing::Component(id) => id }) } else { None };
    ui.add_space(11.0);
    ui.label(RichText::new(ff("Action Blocks")).color(fullapp_theme::color(ui, Role::TextMuted)).size(13.0));
    ui.add_space(6.0);
    let mut open = None;
    let blocks: Vec<&crate::core::model::ActionBlock> = editor.project.action_blocks.iter().filter(|b| b.page == page).collect();
    if blocks.is_empty() {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 166.0), Sense::hover());
        let p = ui.painter();
        let top = egui::Rect::from_min_size(egui::pos2(rect.center().x - 85.0, rect.top() + 4.0), vec2(170.0, 36.0));
        p.rect(top, 6, fullapp_theme::color(ui, Role::BuildPropertyBlocksArtFill), Stroke::new(1.5, fullapp_theme::color(ui, Role::Accent)), StrokeKind::Inside);
        p.text(top.left_center() + vec2(22.0, 0.0), Align2::CENTER_CENTER, "\u{e15c}", FontId::new(17.0, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui, Role::Text));
        p.rect_filled(egui::Rect::from_min_size(top.left_center() + vec2(42.0, -6.0), vec2(74.0, 12.0)), 6, fullapp_theme::color(ui, Role::Text));
        let list = egui::Rect::from_min_size(egui::pos2(rect.center().x - 22.0, top.bottom() + 10.0), vec2(112.0, 90.0));
        p.rect(list, 6, fullapp_theme::color(ui, Role::BuildPropertyBlocksArtList), Stroke::new(1.0, fullapp_theme::color(ui, Role::Line)), StrokeKind::Inside);
        let badge = egui::Rect::from_min_size(list.left_top() + vec2(6.0, 6.0), vec2(22.0, 22.0));
        p.rect(badge, 4, fullapp_theme::color(ui, Role::BuildPropertyBlocksArtBadge), Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildPropertyBlocksArtBadgeEdge)), StrokeKind::Inside);
        p.text(badge.center(), Align2::CENTER_CENTER, "\u{e906}", FontId::new(12.0, egui::FontFamily::Name("flutterflow-icons".into())), fullapp_theme::color(ui, Role::Text));
        for i in 0..4 { p.rect_filled(egui::Rect::from_min_size(list.left_top() + vec2(36.0, 8.0 + i as f32 * 20.0), vec2(68.0, 11.0)), 5, fullapp_theme::color(ui, Role::BuildPropertyBlocksArtLine)); }
        let x = top.left() + 6.0;
        p.line_segment([egui::pos2(x, top.bottom()), egui::pos2(x, list.top() + 52.0)], Stroke::new(2.0, fullapp_theme::color(ui, Role::Accent)));
        p.line_segment([egui::pos2(x, list.top() + 52.0), egui::pos2(list.left(), list.top() + 52.0)], Stroke::new(2.0, fullapp_theme::color(ui, Role::Accent)));
        p.circle_filled(egui::pos2(list.left(), list.top() + 52.0), 4.0, fullapp_theme::color(ui, Role::Accent));
        ui.vertical_centered(|ui| {
            ui.add_space(4.0);
            ui.label(RichText::new(t!("build-property-no-action-blocks")).font(FontId::new(13.5, crate::render::bold_family())).color(fullapp_theme::color(ui, Role::Text)));
            ui.add_space(6.0);
            ui.label(RichText::new(t!("build-property-create-action-blocks-help")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0).line_height(Some(14.0)));
        });
    } else {
        for b in blocks {
            let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
            if response.hovered() { ui.painter().rect_filled(rect, 8, fullapp_theme::color(ui, Role::SurfaceRaised)); }
            ui.painter().text(rect.left_center() + vec2(10.0, 0.0), Align2::CENTER_CENTER, '\u{e906}', FontId::new(14.0, egui::FontFamily::Name("flutterflow-icons".into())), fullapp_theme::color(ui, Role::TextMuted));
            ui.painter().text(rect.left_center() + vec2(28.0, 0.0), Align2::LEFT_CENTER, &b.name, FontId::proportional(13.0), fullapp_theme::color(ui, Role::Text));
            ui.painter().text(rect.right_center() - vec2(10.0, 0.0), Align2::CENTER_CENTER, '\u{e06f}', FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui, Role::TextMuted));
            let response = if b.description.is_empty() { response } else { response.on_hover_text(&b.description) };
            if response.clicked() { open = Some(b.id); }
        }
    }
    ui.add_space(24.0);
    if crate::editor::property::page_tabs::accent(ui, "create-action-block", Some(('\u{e13d}', "lucide-light")), &t!("build-property-create-action-block")).clicked() {
        ui.data_mut(|d| d.insert_temp(dialog_id, (true, String::new(), String::new())));
    }
    let (shown, mut name, mut description) = ui.data(|d| d.get_temp::<(bool, String, String)>(dialog_id)).unwrap_or_default();
    if shown {
        let mut keep = true;
        egui::Modal::new(egui::Id::new("new_action_block_modal")).show(ui.ctx(), |ui| {
            ui.set_width(350.0);
            ui.label(RichText::new(t!("build-property-new-action-block")).strong().color(fullapp_theme::color(ui, Role::Text)).size(14.0));
            ui.add_space(8.0);
            let r = ui.add(egui::TextEdit::singleline(&mut name).hint_text(t!("build-property-action-block-name")).desired_width(f32::INFINITY));
            let focused_once = egui::Id::new("new_action_block_focused");
            if !ui.data(|d| d.get_temp::<bool>(focused_once).unwrap_or(false)) {
                r.request_focus();
                ui.data_mut(|d| d.insert_temp(focused_once, true));
            }
            ui.add_space(6.0);
            ui.add(egui::TextEdit::multiline(&mut description).hint_text(t!("build-property-description-optional")).desired_rows(3).desired_width(f32::INFINITY));
            ui.add_space(10.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let ready = !name.trim().is_empty();
                if ui.add_enabled(ready, egui::Button::new(RichText::new(t!("build-property-create")).color(fullapp_theme::color(ui, Role::AccentText))).fill(fullapp_theme::color(ui, Role::Accent))).clicked() {
                    let base = crate::action::ident(name.trim());
                    let mut unique = base.clone();
                    let mut n = 1;
                    while editor.project.action_blocks.iter().any(|b| b.name == unique) { n += 1; unique = format!("{base}{n}"); }
                    let id = crate::core::model::new_id();
                    editor.project.scope().action_blocks.push(crate::core::model::ActionBlock { id, name: unique, description: description.trim().to_string(), page, ..Default::default() });
                    open = Some(id);
                    keep = false;
                }
                if ui.button(t!("cancel")).clicked() { keep = false; }
            });
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) { keep = false; }
        });
        ui.data_mut(|d| if keep { d.insert_temp(dialog_id, (true, name, description)); } else { d.remove::<(bool, String, String)>(dialog_id); d.remove::<bool>(egui::Id::new("new_action_block_focused")); });
    }
    if let Some(id) = open {
        editor.flow_editor = Some(FlowEditor::new(FlowTarget::Block(id), Trigger::OnTap));
    }
}

pub(crate) fn accent_wide(ui: &mut Ui, glyph: Option<(char, &str)>, label: &str) -> egui::Response {
    fullapp_ui::accent_button(ui, glyph.map(|(g, family)| (g, egui::FontFamily::Name(family.into()))), label)
}

fn actions(editor: &mut Editor, ui: &mut Ui) {
    use crate::action::{FlowEditor, FlowTarget};
    let switch_id = egui::Id::new("actions_tab_blocks");
    let blocks = ui.data(|d| d.get_temp::<bool>(switch_id)).unwrap_or(false);
    ui.spacing_mut().item_spacing.y = 0.0;
    if editor.selected.is_some() { ui.add_space(4.0); }
    let blocks = crate::editor::property::page_tabs::seg(ui, "actions-blocks", [(Some(('\u{e906}', "flutterflow-icons")), ff("Actions").as_str()), (Some(('\u{e914}', "flutterflow-icons")), ff("Action Blocks").as_str())], usize::from(blocks)) == 1;
    ui.data_mut(|d| d.insert_temp(switch_id, blocks));
    ui.add_space(18.0);
    if blocks {
        action_blocks_view(editor, ui);
        return;
    }
    let open_card = |ui: &mut Ui| -> bool {
        let r = egui::Frame::new().stroke(Stroke::new(1.0, fullapp_theme::color(ui, Role::Line))).corner_radius(10).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t!("build-property-open-action-flow-editor")).font(FontId::new(13.0, crate::render::bold_family())).color(fullapp_theme::color(ui, Role::Text)));
            ui.label(RichText::new(t!("build-property-multiple-actions-conditions-and-loops")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0));
        }).response;
        ui.painter().text(r.rect.right_top() + vec2(-14.0, 16.0), Align2::CENTER_CENTER, '\u{e0e7}'.to_string(), FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), fullapp_theme::color(ui, Role::TextMuted));
        ui.interact(r.rect, ui.id().with("open-action-flow"), Sense::click()).on_hover_text(t!("build-property-open-action-flow-editor")).clicked()
    };
    let project = editor.project.clone();
    if editor.selected.is_none() {
        let Some(pg) = editor.page() else {
            ui.label(RichText::new(t!("build-property-select-a-widget-to-give-it-actions")).color(fullapp_theme::color(ui, Role::TextMuted)));
            return;
        };
        let pid = pg.id;
        let mut triggers = vec![(Trigger::OnTap, "On Page Load", true), (crate::action::PAGE_DISPOSE, "On Dispose", true), (Trigger::OnLongPress, "On Phone Shake", false)];
        let root = &pg.root;
        for f in &root.flows { if let Trigger::OnShortcut(_) = f.trigger { triggers.push((f.trigger, f.trigger.label(), true)); } }
        let more = Trigger::OnShortcut(crate::action::shortcuts::next(root));
        triggers.push((more, more.label(), true));
        if let Some(t) = crate::action::define_action_panel(editor, ui, FlowTarget::PageLoad(pid), &triggers) { editor.flow_editor = Some(FlowEditor::new(FlowTarget::PageLoad(pid), t)); }
        if let Some(page) = editor.project.scope().pages.iter_mut().find(|p| p.id == pid) { crate::action::shortcuts::editor(ui, &mut page.root); }
        let _ = (&open_card, &project);
    } else {
        let Some(n) = editor.selected_node().cloned() else { return };
        let triggers = crate::editor::property::inspector::triggers(&n);
        if triggers.is_empty(){ui.label(RichText::new(t!("build-property-this-widget-has-no-action-triggers")).color(fullapp_theme::color(ui, Role::TextMuted)));return;}
        let triggers: Vec<(Trigger, &'static str, bool)> = triggers.into_iter().map(|t| (t, t.label(), true)).collect();
        if let Some(trigger) = crate::action::define_action_panel(editor, ui, FlowTarget::Widget(n.id), &triggers) { editor.flow_editor = Some(FlowEditor::new(FlowTarget::Widget(n.id), trigger)); }
        if let Some(node) = editor.find_widget_mut(n.id).as_deref_mut() { crate::action::shortcuts::editor(ui, node); }
    }
}

fn code_snippet(dialogs: &mut Dialogs, editor: &mut Editor, ui: &mut Ui) {
    let text = editor.generated_screen();
    ui.horizontal(|ui| {
        ui.label(RichText::new(t!("build-property-generated-code-for-this-screen")).color(fullapp_theme::color(ui, Role::TextMuted)).size(12.0));
        if ui.small_button(t!("copy")).clicked() {
            ui.ctx().copy_text(text.to_string());
        }
        if ui.small_button(t!("open")).clicked() {
            dialogs.code_open = true;
        }
    });
    egui::ScrollArea::both().max_height(520.0).show(ui, |ui| {
        ui.add(egui::Label::new(RichText::new(text.as_str()).monospace().size(11.0).color(fullapp_theme::color(ui, Role::Text))).extend());
    });
}

#[cfg(test)]
mod action_blocks_tab {
    use super::*;
    use crate::gate::audit::ui_test::{click, frame};

    fn labels(output: &egui::FullOutput) -> Vec<String> {
        fn texts(s: &egui::Shape, v: &mut Vec<String>) { match s { egui::Shape::Text(t) => v.push(t.galley.job.text.clone()), egui::Shape::Vec(ss) => for s in ss { texts(s, v) }, _ => {} } }
        let mut v = vec![];
        for s in &output.shapes { texts(&s.shape, &mut v); }
        v
    }

    #[test]
    fn action_blocks_tab_creates_and_opens_a_block() {
        let ctx = egui::Context::default();
        let size = [1500.0, 1000.0];
        let mut app = FlowApp::for_test(&ctx, Project::blank("Blocks"));
        app.right = RightTab::Actions;
        click(&ctx, &mut app, size, "Action Blocks");
        let shown = labels(&frame(&ctx, &mut app, size, vec![]));
        for text in ["Scope", "App Level", "No Action Blocks", "Create action blocks to easily use\nacross your application.", "Create Action Block"] {
            assert!(shown.iter().any(|l| l == text), "missing {text:?} in {shown:?}");
        }
        click(&ctx, &mut app, size, "Create Action Block");
        let shown = labels(&frame(&ctx, &mut app, size, vec![]));
        for text in ["New action block", "Action block name", "Description (optional)", "Cancel", "Create"] {
            assert!(shown.iter().any(|l| l == text), "missing {text:?} in {shown:?}");
        }
        frame(&ctx, &mut app, size, vec![egui::Event::Text("refresh cart".into())]);
        click(&ctx, &mut app, size, "Create");
        assert_eq!(app.project.action_blocks.len(), 1);
        let id = app.project.action_blocks[0].id;
        assert_eq!(app.project.action_blocks[0].name, crate::action::ident("refresh cart"));
        assert!(matches!(app.flow_editor.as_ref().map(|e| e.target), Some(crate::action::FlowTarget::Block(b)) if b == id));
    }
}

pub mod content_props;
pub mod animation;
pub mod app_bar;
pub mod app_bar_title;
pub mod column_props;
pub mod column_tabs;
pub mod common_props;
pub mod form_kit;
pub mod form_validation;
pub mod icon_picker;
pub mod inspector;
pub mod layout_props;
pub mod opacity;
pub mod page_panel;
pub mod page_tabs;
pub mod text_panel;
