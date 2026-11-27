//! Right side: page settings and the properties, actions and animations of the selected widget.

use crate::action::ActionTitle;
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

pub fn panel(app: &mut FlowApp, ui: &mut Ui) {
    // The icon picker's Custom tab: "Add icons" opens the Theme panel's custom icons.
    if ui.ctx().data_mut(|d| d.remove_temp::<bool>(egui::Id::new(crate::editor::property::icon_picker::OPEN_CUSTOM_ICONS))).unwrap_or(false) {
        app.left = LeftTab::Theme;
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("theme-open-custom-icons"), true));
    }
    // Widget Styling › + Create Widget Style: the Theme panel (crate::editor::theme::widgets::styles_popup).
    if ui.ctx().data_mut(|d| d.remove_temp::<bool>(egui::Id::new(crate::editor::theme::widgets::OPEN_THEME_WIDGETS))).unwrap_or(false) { app.left = LeftTab::Theme; }
    let target_id = app.selected.or_else(|| app.root().map(|node| node.id));
    // The head (name, tabs, search) stays put and only the properties scroll under it, as the
    // original (right/live/*: the head is the same on every scrolled capture).
    // The page's AppBar has the panel of a widget (crate::editor::property::app_bar).
    let app_bar = crate::editor::property::app_bar::selected(app, ui.ctx());
    // The FAB, the Drawer and the EndDrawer have a widget's panel too (crate::editor::left::page_elements).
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
        egui::Frame::new().fill(crate::editor::left::CARD_FILL).stroke(Stroke::new(1.0, crate::editor::left::CARD_EDGE)).corner_radius(12).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Fields in this panel: its own colour with a thin edge (i-0.png).
            let v = ui.visuals_mut();
            v.extreme_bg_color = Color32::from_rgb(0x16, 0x19, 0x1D);
            v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x33, 0x3C, 0x43));
            v.widgets.inactive.corner_radius = CornerRadius::same(8);
            v.widgets.hovered.corner_radius = CornerRadius::same(8);
            v.widgets.active.corner_radius = CornerRadius::same(8);
            if app.selected_node().is_none() {
                app.selected = None;
            }
            title_block(app, ui);
            // A widget's head (03-column/01-panneau-haut): name field 82–114, tabs 125–157, search 165–197.
            let widget_head = app_bar || element_panel.is_some() || app.selected.is_some();
            let gap = |ui: &mut Ui, g: f32| ui.add_space(g - ui.spacing().item_spacing.y);
            if widget_head { gap(ui, 11.0); } else { ui.add_space(5.0); }
            tabs(app, ui);
            if app.right == RightTab::Properties {
                if widget_head { gap(ui, 8.0); } else { ui.add_space(2.0); }
                prop_search(ui, &mut app.prop_query);
            }
            // Another tab's content starts 13 under the tabs (05-text/41…44: « Actions | Action Blocks » at 169).
            ui.add_space(if !widget_head { 6.0 } else if app.right == RightTab::Properties { 3.0 } else { 2.0 });
            // No scroll bar: the original's list scrolls without one (03-column/02-panneau-milieu).
            let mut scroll = egui::ScrollArea::vertical().id_salt(scroll_id).auto_shrink([false, false]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
            // Audit states scrolled like the original's captures (orig/07-properties).
            if let Some(offset) = ui.data(|d| d.get_temp::<f32>(egui::Id::new("audit_right_scroll"))) { scroll = scroll.vertical_scroll_offset(offset); }
            scroll.show(ui, |ui| {
            // The first section's head 15 under the search (its 14 above the head are the section's).
            // (The page's head leaves 3 more under its search: 01-page/01-panneau-haut, Visibility's cap at 384.)
            if app.right == RightTab::Properties { ui.add_space(if widget_head { -8.0 } else { -11.0 }); }
            // The page's other tabs sit 2 further in (02-onglets-page/01-onglet-actions: their content at 1303).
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
            // A widget's properties scroll on until 269 lie empty under the last section (03-column/04-panneau-bas:
            // Additional Flutter Properties' line at 674, the list's foot at 953).
            if widget_head && app.right == RightTab::Properties { ui.add_space(269.0); }
            });
            });
            // The app bar's title Text edited: the bar's older title fields follow it (crate::editor::property::app_bar_title).
            if app.title_selected() { if let Some(bar) = app.page_mut().and_then(|p| p.app_bar.as_mut()) { crate::editor::property::app_bar_title::sync(bar); } }
        });
    }
}

// Keep incomplete/invalid edits in the field, never in the saved project.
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

/// The head's fields: #121415 edged #2E333A, 8 round (03-column/01-panneau-haut).
pub(crate) const HEAD_FIELD_FILL: Color32 = Color32::from_rgb(0x12, 0x14, 0x15);
pub(crate) const HEAD_FIELD_EDGE: Color32 = Color32::from_rgb(0x2E, 0x33, 0x3A);
/// A head button's hover, a tooltip's edge (03-column/42-hover-style-theme, 40-hover-titre-type).
const HEAD_HOVER: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
const TIP_EDGE: Color32 = Color32::from_rgb(0x28, 0x2C, 0x32);

/// The panel's title: the kind's icon and its name in SemiBold 13 on a 17-high row, the name 21 in; hovered, the
/// widget's ID under it with a copy button (03-column/40-hover-titre-type: « ID: Column_s09a3sa0 », centred under the
/// title 7 below it).
pub(crate) fn head_title(ui: &mut Ui, glyph: crate::render::widget_icons::WidgetIcon, kind: &str, id: Option<&str>) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 17.0), Sense::hover());
    let painter = ui.painter();
    glyph.paint(painter, egui::pos2(row.left() + 7.0, row.center().y), 14.0, TEXT);
    let text = painter.text(egui::pos2(row.left() + 21.0, row.center().y), Align2::LEFT_CENTER, kind, fullapp_ui::control::semibold(13.0), TEXT);
    let title = egui::Rect::from_min_max(row.min, egui::pos2(text.right(), row.bottom()));
    let Some(id) = id else { return };
    let tip_id = egui::Id::new("panel_head_id_tip");
    let label = format!("ID: {id}");
    let galley = ui.painter().layout_no_wrap(label.clone(), FontId::proportional(13.0), TEXT);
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
    painter.rect(tip, 6, crate::editor::left::CARD_FILL, Stroke::new(1.0, TIP_EDGE), StrokeKind::Inside);
    painter.galley(egui::pos2(tip.left() + 7.0, tip.center().y - galley.size().y / 2.0), galley, TEXT);
    let copy = egui::Rect::from_center_size(egui::pos2(tip.right() - 15.0, tip.center().y), vec2(22.0, 22.0));
    let response = ui.interact(copy, tip_id.with("copy"), Sense::click());
    painter.text(copy.center(), Align2::CENTER_CENTER, LUCIDE_COPY.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), TEXT);
    if response.clicked() { ui.ctx().copy_text(id.to_string()); }
}

/// « Search properties... »: 32 high, #121415 edged #2E333A, Lucide's magnifier 21 in, the text 35 in, 14
/// (03-column/01-panneau-haut). Its filtering is the panel's (`prop_query`).
pub(crate) fn prop_search(ui: &mut Ui, query: &mut String) -> egui::Response {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().rect(rect, 8, HEAD_FIELD_FILL, Stroke::new(1.0, HEAD_FIELD_EDGE), StrokeKind::Inside);
    ui.painter().text(egui::pos2(rect.left() + 21.0, rect.center().y), Align2::CENTER_CENTER, fullapp_ui::control::icon::SEARCH.to_string(),
        FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
    let inner = egui::Rect::from_min_max(egui::pos2(rect.left() + 35.0, rect.top()), egui::pos2(rect.right() - 10.0, rect.bottom()));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.visuals_mut().override_text_color = Some(TEXT);
    child.style_mut().override_font_id = Some(FontId::proportional(14.0));
    let response = child.add(egui::TextEdit::singleline(query).id(egui::Id::new("prop_search")).frame(false).margin(egui::Margin::ZERO).desired_width(inner.width())
        .hint_text(RichText::new("Search properties...").color(MUTED)));
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("search_box_rect", "Search properties...")), rect));
    // Escape keeps the search and its focus (01-page/97-recherche-echap).
    if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) { response.request_focus(); }
    // Focused, the accent edge (93-recherche-focus).
    if response.has_focus() { ui.painter().rect_stroke(rect, 8, Stroke::new(1.0, crate::editor::property::page_panel::FOCUS_EDGE), StrokeKind::Inside); }
    response
}

/// The bordered 32-high name field of the panel's head, its text 10 in (03-column/01-panneau-haut: « Column » at 1311).
pub(crate) fn name_field<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui, f32) -> R) -> R {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
    ui.painter().rect(rect, 8, HEAD_FIELD_FILL, Stroke::new(1.0, HEAD_FIELD_EDGE), StrokeKind::Inside);
    // The text edit's own 4-point margin makes the 10.
    let inner = rect.shrink2(vec2(6.0, 0.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.visuals_mut().override_text_color = Some(TEXT);
    child.style_mut().override_font_id = Some(FontId::proportional(13.0));
    add(&mut child, inner.width())
}

/// A head button, 38 wide, its glyph 4 right of its centre (◇ at 1523 after a field ending at 1500), a 30 × 31 hover
/// behind it, and its tooltip under it: the hint, else the title; none when both are empty.
pub(crate) fn head_button(ui: &mut Ui, glyph: char, title: &str, hint: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(if hint.is_empty() && !title.is_empty() { 34.0 } else { 38.0 }, 32.0), Sense::click());
    let on = response.hovered() && ui.is_enabled();
    let center = rect.center() + vec2(if hint.is_empty() && !title.is_empty() { 4.0 } else { 4.0 }, 0.0);
    if on { ui.painter().rect_filled(egui::Rect::from_center_size(center, vec2(30.0, 31.0)), 6, HEAD_HOVER); }
    // The original's ◇ is its own gem (FlutterFlow icons e915).
    let (glyph, family, size) = if glyph == '\u{e242}' { ('\u{e915}', "flutterflow-icons", 17.0) } else { (glyph, "lucide-light", 16.0) };
    ui.painter().text(center, Align2::CENTER_CENTER, glyph.to_string(),
        FontId::new(size, egui::FontFamily::Name(family.into())), if !ui.is_enabled() { MUTED.gamma_multiply(0.5) } else if on { TEXT } else { MUTED });
    // Wrapped at 362, 5 under the button, kept inside the window (03-column/43: « Save this widget block as a template that
    // you can reuse across / projects. »).
    let tip = if hint.is_empty() { title } else { hint };
    panel_tip_wrapped(ui, response.id, rect.with_max_y(rect.bottom() - 4.0), response.hovered(), tip, 362.0, false);
    response
}

/// The tooltips' text size (03-column/49-hover-onglet-6: « Documentation & Accessibility » 172 wide).
const TIP_SIZE: f32 = 12.0;

/// A wrapped tooltip of the panel (lines 16 apart, wrapped at `wrap`), centred on `target`, under it (9 below) or above
/// it (8 above) (03-column/50-hover-conditional, 52-hover-responsive-1), kept 11 inside the window's right edge.
pub(crate) fn panel_tip_wrapped(ui: &Ui, id: egui::Id, target: egui::Rect, hovered: bool, text: &str, wrap: f32, above: bool) {
    if text.is_empty() || !hovered { return; }
    if ui.input(|i| i.pointer.time_since_last_movement()) < 0.5 { ui.ctx().request_repaint_after(std::time::Duration::from_millis(60)); return; }
    let mut job = egui::text::LayoutJob::simple(text.to_string(), FontId::proportional(TIP_SIZE), TEXT, wrap);
    for section in &mut job.sections { section.format.line_height = Some(16.0); }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let size = vec2(galley.size().x + 16.0, galley.size().y + 12.0);
    let screen = ui.ctx().content_rect();
    let x = (target.center().x - size.x / 2.0).clamp(screen.left() + 4.0, screen.right() - 11.0 - size.x);
    let y = if above { target.top() - 8.0 - size.y } else { target.bottom() + 9.0 };
    let tip = egui::Rect::from_min_size(egui::pos2(x.round(), y.round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, id.with("panel_tip")));
    painter.rect(tip, 6, crate::editor::left::CARD_FILL, Stroke::new(1.0, TIP_EDGE), StrokeKind::Inside);
    painter.galley(egui::pos2(tip.left() + 8.0, tip.top() + 6.0), galley, TEXT);
}

/// A tooltip of the panel: under its target 6 below, centred, kept 11 inside the window's right edge, 13 white text
/// (03-column/42-hover-style-theme, 44…49-hover-onglet-*).
pub(crate) fn panel_tip(ui: &Ui, response: &egui::Response, text: &str) {
    if text.is_empty() || !response.hovered() { return; }
    if ui.input(|i| i.pointer.time_since_last_movement()) < 0.5 { ui.ctx().request_repaint_after(std::time::Duration::from_millis(60)); return; }
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(TIP_SIZE), TEXT);
    let size = vec2(galley.size().x + 16.0, 24.0);
    let screen = ui.ctx().content_rect();
    let x = (response.rect.center().x - size.x / 2.0).clamp(screen.left() + 4.0, screen.right() - 11.0 - size.x);
    let tip = egui::Rect::from_min_size(egui::pos2(x.round(), (response.rect.bottom() + 6.0).round()), size);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, response.id.with("panel_tip")));
    painter.rect(tip, 6, crate::editor::left::CARD_FILL, Stroke::new(1.0, TIP_EDGE), StrokeKind::Inside);
    painter.galley(egui::pos2(tip.left() + 8.0, tip.center().y - galley.size().y / 2.0), galley, TEXT);
}

/// The name an instance goes by while it has none of its own: its component's (CardMediaList), its custom widget's
/// (CameraRecord), as FlutterFlow's panel heads it (04-, 05-…-rightpanel.png); else its kind's.
fn default_name(project: &Project, n: &Node) -> String {
    match n.kind {
        Kind::ComponentRef => project.component(n.props.component()).map(|c| c.name.clone()).unwrap_or_else(|| n.kind.label().to_string()),
        Kind::CustomWidget if !n.props.custom_name().is_empty() => n.props.custom_name().clone(),
        // A slidable ListTile is still « ListTile » (31-slidablelisttile/01-ajout), a PaginatedDataTable « DataTable »
        // (21-datatable/01-ajout).
        _ => crate::core::model::default_name(n.kind).to_string(),
    }
}

fn title_block(editor: &mut Editor, ui: &mut Ui) {
    let app_bar = crate::editor::property::app_bar::selected(editor, ui.ctx());
    if let Some(element) = crate::editor::left::page_elements::selected(editor, ui.ctx()) { element_head(editor, ui, element); return; }
    // The page's head (its Scaffold): crate::editor::property::page_panel.
    if !app_bar && editor.selected.is_none() && matches!(editor.editing, Editing::Page(_)) { crate::editor::property::page_panel::head(editor, ui); return; }
    let (glyph, kind) = match editor.selected_node() {
        _ if app_bar => (crate::render::widget_icons::page_element("AppBar").unwrap_or(crate::render::widget_icons::PAGE), "AppBar".to_string()),
        Some(n) if matches!(n.kind, Kind::ComponentRef | Kind::CustomWidget) => (n.kind.icon(), default_name(&editor.project, n)),
        // A slidable ListTile's head is ListTile's (31-slidablelisttile/01-ajout).
        Some(n) if n.kind == Kind::SlidableListTile => (Kind::ListTile.icon(), "ListTile".to_string()),
        Some(n) => (n.kind.icon(), n.kind.label().to_string()),
        None => match editor.editing {
            Editing::Page(_) => (crate::render::widget_icons::SCAFFOLD, "Scaffold".to_string()),
            Editing::Component(_) => (crate::render::widget_icons::COMPONENT, "Component".to_string()),
        },
    };
    // The original's ID tooltip on the title (03-column/40-hover-titre-type: « ID: Column_s09a3sa0 »).
    let id_text = match editor.selected_node() {
        _ if app_bar => editor.page().map(crate::editor::property::app_bar::id_text),
        Some(n) => Some(format!("{}_{}", crate::export::project_yaml::type_name(n), crate::export::project_yaml::key(n.id))),
        None => match editor.editing { Editing::Page(id) => Some(format!("Scaffold_{}", crate::export::project_yaml::key(id))), Editing::Component(_) => None },
    };
    head_title(ui, glyph, &kind, id_text.as_deref());
    // The name field 24 under the title's top on a widget (field 82–114 under a title row from 58).
    let widget_head = app_bar || editor.selected.is_some();
    if widget_head { ui.add_space(7.0 - ui.spacing().item_spacing.y); } else { ui.add_space(1.0); }
    let mut name_error = None;
    fullapp_ui::control::horizontal(ui, 32.0, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if app_bar {
            // The AppBar's head as a widget's: its name, ◇ and the layout button (04…06-hover-*).
            let w = (ui.available_width() - 2.0 * 38.0).max(80.0);
            let mut name = crate::editor::property::app_bar::current_name(editor);
            let r = name_field(ui, w, |ui, w| ui.add(egui::TextEdit::singleline(&mut name).frame(false).desired_width(w)));
            if r.changed() { crate::editor::property::app_bar::rename(editor, &name); }
            if head_button(ui, '\u{e242}', "", "Convert to reusable custom component.").clicked() {
                crate::editor::property::app_bar::convert_to_component(editor);
            }
            // The AppBar's layout button has its tooltip (06-hover-icone-mise-en-page), the Column's none.
            if head_button(ui, '\u{e207}', "", "Save this widget block as a template that you can reuse across projects.").clicked() {
                crate::editor::property::app_bar::save_as_template(editor);
            }
        } else if editor.selected.is_some() {
            // [name] gem · layout-template · swatch-book, 38 apart (i-0.png); two buttons on widgets
            // without theme widgets, none on Divider, Spacer, VerticalDivider (head_buttons.json).
            let kind = editor.selected_node().map(|n| n.kind);
            // A component's or a custom widget's instance has no buttons (04-, 05-…-rightpanel.png).
            // A RichTextSpan neither (24-richtext/08: its name over the whole width).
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
            if !bare && head_button(ui, '\u{e242}', "", "Convert to reusable custom component.").clicked() {
                editor.convert_to_component();
            }
            if !bare && head_button(ui, '\u{e207}', "", "Save this widget block as a template that you can reuse across projects.").clicked() {
                if let Some(node) = editor.selected_node().cloned() {
                    match crate::marketplace::save(&editor.project, crate::marketplace::ItemKind::Element, &node.display_name(), "", crate::marketplace::Content::Node(node.clone())) {
                        Ok(name) => editor.toast(format!("Saved template {name}")),
                        Err(error) => editor.toast(error),
                    }
                }
            }
            if themed && !bare
                && head_button(ui, '\u{e59f}', "", "Save this widget as a theme widget that you can reuse across projects.").clicked() {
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
                    if head_button(ui, LUCIDE_COPY, "Duplicate page", "").clicked() {
                        editor.duplicate_page(id);
                    }
                    if ui.add_enabled_ui(pages > 1, |ui| head_button(ui, LUCIDE_TRASH, "Delete page", "")).inner.clicked() {
                        editor.delete_page(id);
                    }
                }
                Editing::Component(_) => {}
            }
        }
    });
    if let Some(error) = name_error { ui.colored_label(RED, error); }
    if editor.selected.is_none() && !app_bar {
        if let Some(pg) = editor.page_mut() {
            ui.add_space(4.0);
            ui.add(egui::TextEdit::singleline(&mut pg.description).hint_text("Describe your page here...").desired_width(f32::INFINITY).min_size(vec2(0.0, 32.0)).vertical_align(egui::Align::Center));
        } else if let Editing::Component(id) = editor.editing {
            // The component's description (component/comp-0.png).
            if let Some(c) = editor.project.scope().components.iter_mut().find(|c| c.id == id) {
                ui.add_space(4.0);
                ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut c.root.inspector.description).hint_text("Describe your component here...").vertical_align(egui::Align::Center));
            }
        }
    }
}

/// The head of the FAB's or a drawer's panel (66-fab/01-ajout): its glyph and name, its name field across the card (no
/// ◇ nor layout button).
fn element_head(editor: &mut Editor, ui: &mut Ui, element: &str) {
    let glyph = crate::render::widget_icons::page_element(element).unwrap_or(crate::render::widget_icons::PAGE);
    let id_text = editor.page().map(|p| format!("{}_{}", crate::editor::left::page_elements::label(element), crate::export::project_yaml::key(p.id)));
    head_title(ui, glyph, crate::editor::left::page_elements::label(element), id_text.as_deref());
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

const TAB_BAR_FILL: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
const TAB_BAR_EDGE: Color32 = Color32::from_rgb(0x23, 0x27, 0x2D);

fn tabs(editor: &mut Editor, ui: &mut Ui) {
    let items = if crate::editor::property::app_bar::selected(editor, ui.ctx()) { crate::editor::property::app_bar::tabs() }
        else if crate::editor::left::page_elements::selected(editor, ui.ctx()).is_some() { crate::editor::left::page_elements::tabs() } else { crate::editor::property::inspector::tabs(editor) };
    if editor.right != RightTab::Code && !items.iter().any(|(tab, _, _)| *tab == editor.right) {
        editor.right = RightTab::Properties;
    }
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 32.0), Sense::hover());
    // The bar: #1B1E22 edged #23272D; the open tab in the card's colour, without an edge (03-column/01-panneau-haut).
    ui.painter().rect(r, CornerRadius::same(8), TAB_BAR_FILL, Stroke::new(1.0, TAB_BAR_EDGE), StrokeKind::Inside);
    let tw = w / items.len() as f32;
    for (i, (tab, g, tip)) in items.iter().enumerate() {
        let tr = egui::Rect::from_min_size(r.min + vec2(tw * i as f32, 0.0), vec2(tw, r.height())).shrink(3.0);
        let resp = ui.interact(tr, ui.id().with(("rtab", i)), Sense::click());
        let on = editor.right == *tab;
        if on {
            ui.painter().rect_filled(tr, CornerRadius::same(6), crate::editor::left::CARD_FILL);
        }
        let family = match tab { RightTab::Animations => "lucide-light", _ => "flutterflow-icons" };
        ui.painter().text(tr.center(), Align2::CENTER_CENTER, *g, FontId::new(if *tab == RightTab::Animations { 16.0 } else { 18.0 }, egui::FontFamily::Name(family.into())), if on { TEXT } else { MUTED });
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, *tip));
        if resp.on_hover_text(*tip).clicked() {
            editor.right = *tab;
        }
    }
}

// ---------------------------------------------------------------- property helpers

pub(crate) fn matches_query(q: &str, title: &str) -> bool {
    q.is_empty() || title.to_lowercase().contains(&q.to_lowercase())
}

/// The description a section title shows in its ⓘ (App strings; right/hover/i-*). Kind-specific first.
pub(crate) fn section_info(kind: &str, title: &str) -> Option<&'static str> {
    if kind == "AppBar" { return crate::editor::property::app_bar::section_info(title); }
    Some(match (kind, title) {
        (_, "Padding") => "Sets the padding of this Widget.\nYou can set the (Left, Top, Right, Bottom) values\nindependently, or at the same time.",
        (_, "Alignment") => "Where to position this widget within its parent.",
        // The page's (01-page/42-, 43-, 04-hover-info-*).
        (_, "Page (Scaffold) Properties") => "Basic properties for the default scaffold of the page.",
        (_, "Nav Bar Item Properties") => "Properties of the Nav Bar item for this page.",
        (_, "Additional Flutter Properties") => crate::editor::property::page_panel::TIP_FLUTTER,
        ("Text", "Text Properties") => "Appearance properties for this text.",
        (_, "Value Key") => "A key that uniquely identifies this widget. This is primarily used for testing but will be present in the generated application code.",
        ("ListTile" | "SlidableListTile", "Slidable Properties") => "Toggle whether this ListTile is slidable and add slidable actions.",
        ("ListTile" | "SlidableListTile", "Style Properties") => "Appearance properties for this ListTile.",
        (_, "Carousel Properties") => "Appearance and behavior properties for this carousel.",
        (_, "PageView Properties" | "Page View Properties") => "Appearance and behavior properties for this PageView.",
        (_, "Expandable Properties") => "Appearance and behavior properties for this Expandable widget. This widget consists of a Header, Collapsed version, and Expanded version. You can edit each of these widgets as you please and toggle whether you are currently editing the collapsed or expanded section.",
        ("CountController", "Container Properties") => "Appearance properties for the CountController container.",
        ("CountController", _) if title.starts_with("Count") => "Appearance properties for this CountController.",
        ("AudioPlayer", "Audio Player") => "Appearance properties for this Audio Player.",
        ("DropDown", "DropDown Properties") => "Appearance properties for this Dropdown.",
        ("DropDown", "DropDown Search") => "Search properties for this DropDown.",
        ("DropDown", "DropDown Multi Select") => "Multi select properties for this DropDown.",
        ("Container", "Container Properties") => "Appearance properties for this container.",
        ("Card", "Card Properties") => "Layout properties for this card.",
        ("ListView", "ListView Properties") => "Layout properties for this ListView.",
        ("Column", "Column Properties") => "Layout properties for this column.",
        ("Row", "Row Properties") => "Layout properties for this row.",
        ("Flex", "Flex Properties") => "Layout properties for this flex widget.",
        ("GridView", "GridView Properties") => "Layout properties for this grid view.",
        ("StaggeredView", "StaggeredView Properties") => "Layout properties for this staggered view.",
        ("SwipeableStack", "SwipeableStack Properties") => "Layout properties for this swipeable stack.",
        ("Wrap", "Wrap Properties") => "Layout properties for this wrap.",
        ("Image", "Image") => "Image source and layout properties for this image.",
        ("CircleImage", "Image") => "Path and layout properties for this image.",
        ("VideoPlayer", "Video Player") => "Video source and layout properties for this video player.",
        ("Button", "Button Default Style") => "Style and dimension properties for this button.",
        ("Form", _) if title.starts_with("Form") => "Validation properties for this form.",
        ("SlidableActionWidget", _) => "Appearance properties for this Slidable Action Widget.",
        ("Draggable", "Child When Dragging") => "A component to display in the position of the draggable widget when it is being dragged.",
        ("Draggable", "Feedback") => "A component that appears and moves with the cursor while the item is being dragged. By default, this will show the same widget as the child.",
        _ => return None,
    })
}

/// ⓘ after a title while its row is hovered, with the description as its tooltip.
pub(crate) fn title_info(ui: &mut Ui, row: egui::Rect, hovered: bool, title_width: f32, info: &str) {
    if !hovered { return; }
    let r = egui::Rect::from_center_size(egui::pos2(row.left() + title_width + 12.0, row.center().y), vec2(16.0, 16.0));
    ui.painter().text(r.center(), Align2::CENTER_CENTER, '\u{e0f9}'.to_string(), FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
    ui.interact(r, ui.make_persistent_id(("title-info", row.min.x as i32, row.min.y as i32)), Sense::hover()).on_hover_text(info);
}

/// A section head inside a section body (the original's sub-sections such as "DropDown Search",
/// "Chart Properties", "Icon Properties": right/strips): separator, bold title, ⓘ, chevron. Returns
/// whether it is open; a search keeps it open.
pub(crate) fn sub_section(ui: &mut Ui, q: &str, title: &str) -> bool {
    // A head that opens a headless block sits right under the previous section's line.
    if ui.data_mut(|d| d.remove_temp::<bool>(egui::Id::new("sub_section_first"))).unwrap_or(false) {
        ui.add_space(-2.0);
    } else {
        ui.add_space(2.0);
        ui.separator();
    }
    ui.add_space(4.0);
    let id = ui.make_persistent_id(("sub-sec", title));
    // The chart's axis sections start folded (right/strips/chart).
    // ... and so do the chips' label styles (right/strips/choicechips).
    let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(!matches!(title, "X Axis Properties" | "Y Axis Properties" | "Child When Dragging" | "Feedback" | "Selected Text Style" | "Unselected Text Style"));
    let (resp, r, title_width) = section_head(ui, title, open);
    // Where the title ends, for a ⚙ beside it (spec_ui's head_var rows).
    ui.data_mut(|d| d.insert_temp(egui::Id::new("sub_section_head"), (r, title_width)));
    let kind: String = ui.data(|d| d.get_temp(egui::Id::new("right_panel_kind"))).unwrap_or_default();
    if let Some(info) = section_info(&kind, title) { let hovered = ui.rect_contains_pointer(r); title_info(ui, r, hovered, title_width, info); }
    if resp.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(id, open)); }
    open || !q.is_empty()
}

/// A section's head: its title in Inter Bold 13 and the chevron (down open, right folded) at the content's right, on
/// a 24-high row (03-column/01-panneau-haut: « Visibility », « Padding »…).
pub(crate) fn section_head(ui: &mut Ui, title: &str, open: bool) -> (egui::Response, egui::Rect, f32) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
    // The icon sections' titles are FlutterFlow's grey, semibold (27-icon/03, 28-button/06: « Icon Properties »).
    // Mux's « Start Button Icon ⚙ » too (54-muxbroadcast/05); not the Expandable's nor the TextField's panels.
    let kind: String = ui.data(|d| d.get_temp(egui::Id::new("right_panel_kind"))).unwrap_or_default();
    let plain = serde_json::from_value::<Kind>(serde_json::Value::String(kind)).ok().and_then(crate::widget::spec).is_some_and(|s| s.plain_icon_titles);
    let grey = (title.ends_with("Icon Properties") && !plain) || title == "Start Button Icon";
    let galley = if grey {
        ui.painter().text(rect.left_center(), Align2::LEFT_CENTER, title, fullapp_ui::control::semibold(SECTION_TITLE), MUTED)
    } else {
        ui.painter().text(rect.left_center(), Align2::LEFT_CENTER, title, FontId::new(SECTION_TITLE, crate::render::bold_family()), TEXT)
    };
    // Expandable Properties doesn't fold (widgets/flutterflow/15-expandable/03: no chevron).
    // Nor do the Divider's, the VerticalDivider's and the Spacer's (widgets/flutterflow/09-spacer, 10-divider, 11-…).
    // Nor do Blur Properties and Transform Properties (widgets/flutterflow/42-blur, 46-transform).
    // Nor Conditional Builder Properties (59-conditionalbuilder/02).
    if matches!(title, "Expandable Properties" | "Divider Properties" | "VerticalDivider Properties" | "Spacer Properties" | "Blur Properties" | "Transform Properties" | "Conditional Builder Properties") { return (response, rect, galley.width()); }
    let chevron = if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT };
    // The chevron lights up while the head is hovered (03-column/66-hover-value-key).
    ui.painter().text(rect.right_center() - vec2(8.0, 0.0), Align2::CENTER_CENTER, chevron.to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), if response.hovered() { TEXT } else { MUTED });
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::CollapsingHeader, true, open, title));
    (response, rect, galley.width())
}
/// « Unset » in red (03-column/67-conditional-on).
pub(crate) const UNSET_RED: Color32 = Color32::from_rgb(0xCB, 0x4D, 0x3B);

/// A label on the left and the switch at the content's right, on a 24-high row (Visibility › Conditional).
pub(crate) fn toggle_row(ui: &mut Ui, label: &str, on: &mut bool) -> egui::Response {
    let (row, label_response) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
    let text = ui.painter().text(row.left_center(), Align2::LEFT_CENTER, label, FontId::proportional(ROW_LABEL), MUTED);
    // The label's tooltip above it (03-column/50-hover-conditional).
    let tip = match label { "Conditional" => "Set when this widget is visible from a variable.\n\nYou will also be able to toggle this widgets visibility in the UI builder.", _ => "" };
    panel_tip_wrapped(ui, label_response.id, text, ui.rect_contains_pointer(text), tip, 270.0, true);
    let mut response = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::right_to_left(egui::Align::Center))).scope(|ui| toggle(ui, on)).inner;
    if label_response.clicked() { *on = !*on; response.mark_changed(); }
    response
}

/// A section title's size; a row label's (« Conditional », « Opacity »).
pub(crate) const SECTION_TITLE: f32 = 13.0;
pub(crate) const ROW_LABEL: f32 = 13.0;

pub(crate) fn section(ui: &mut Ui, q: &str, title: &str, labels: &str, add: impl FnOnce(&mut Ui)) {
    if let Some(name) = title.strip_prefix('\0') {
        // A block without a head: its rows follow Value Key directly (RichText, Markdown).
        if !matches_query(q, name) && !matches_query(q, labels) { return; }
        ui.add_space(6.0);
        ui.spacing_mut().item_spacing.y = 6.0;
        // Only the audio player's block opens with a head ("Audio Options").
        if name == "AudioPlayer Properties" { ui.data_mut(|d| d.insert_temp(egui::Id::new("sub_section_first"), true)); }
        add(ui);
        ui.data_mut(|d| d.remove::<bool>(egui::Id::new("sub_section_first")));
        // The audio player's sections end the panel (36-audioplayer/07-panneau-bas: no rule under them).
        if name == "AudioPlayer Properties" { return; }
        // The Chart's rows end without a rule (53-chart/03: Chart Properties under Add Data); the Markdown's and the
        // Tooltip's with the sections' rule, the next title's cap 21 under it (61-markdown/02, 58-tooltip/06).
        if name == "Chart Properties" { ui.add_space(14.0); return; }
        if matches!(name, "Markdown Properties" | "Tooltip Properties") {
            ui.add_space(4.0);
            let spacing = ui.spacing().item_spacing.y;
            ui.spacing_mut().item_spacing.y = 0.0;
            section_rule(ui);
            ui.spacing_mut().item_spacing.y = spacing;
            return;
        }
        // RichText's and ToggleIcon's rule is the sections' (24-richtext/05, 35-toggleicon/04: #21252A at 622).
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
    if !matches_query(q, title) && !matches_query(q, labels) {
        return;
    }
    // The section's frame (03-column/01-panneau-haut): its head 14 under the previous rule (24 high, the title's
    // cap 21 under the rule), the body, then a rule across the card; folded, the rule 15 under the head. Nothing after
    // the last section, Additional Flutter Properties (05-text/05-panneau-bas). A body that sets the item spacing to
    // 0 places its rows itself, its own margin under it included (crate::editor::property::common_props); another gets 6 between its
    // rows, 6 above them and 11 under them. The item spacing is the caller's again after the section.
    let saved = ui.spacing().item_spacing.y;
    ui.spacing_mut().item_spacing.y = 0.0;
    // Expandable Properties' head, without its chevron, sits 8 higher (widgets/flutterflow/15-expandable/02).
    // A chart's axis sections sit 3 lower (53-chart/05: their titles 57 apart), a Draggable's Child When Dragging and
    // Feedback 5 (62-draggable/02).
    let panel_kind: String = ui.data(|d| d.get_temp(egui::Id::new("right_panel_kind"))).unwrap_or_default();
    let lower = match (panel_kind.as_str(), title) { ("Chart", "X Axis Properties" | "Y Axis Properties") => 3.0, ("Draggable", "Child When Dragging" | "Feedback") => 5.0, _ => 0.0 };
    ui.add_space(if title == "Expandable Properties" { 6.0 } else { 14.0 + lower });
    let id = ui.make_persistent_id(("sec", title));
    // Canvas Settings › Keep Common Properties Collapsed (0x1e70fac): Visibility, Padding and
    // Alignment start folded.
    let keep_collapsed = ui.data(|d| d.get_temp::<bool>(egui::Id::new("keep_common_properties_collapsed")).unwrap_or(false));
    // "Additional Flutter Properties" and "Value Key" start folded on the live captures.
    // "Additional Properties" opens with the TextField's settings showing (right/strips/textfield).
    // "Platform" too (right/live/switchlisttile-0: folded under Opacity).
    let folded = (matches!(title, "Additional Flutter Properties" | "Value Key" | "Empty List Widget" | "Platform") || labels == "prefix icon" || labels.starts_with("folded ")) && q.is_empty();
    let mut open = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(!folded && !(keep_collapsed && matches!(title, "Visibility" | "Padding" | "Alignment"))));
    let (resp, r, title_width) = section_head(ui, title, open);
    // The body puts the options' ⚙ beside this title (options_from_variable), or another ⚙
    // (title_variable_button).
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
            // A body placing its rows itself: no 6 above it (it was only added for the others).
            let _ = top;
        } else {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(5.0);
        }
    } else {
        // Folded: the rule 31 under the title's cap, two folded titles 53 apart (54-muxbroadcast/05); a Draggable's
        // Child When Dragging 7 more (62-draggable/02).
        ui.add_space(if (panel_kind.as_str(), title) == ("Draggable", "Child When Dragging") { 21.0 } else { 14.0 });
    }
    // ⓘ after the title while the pointer is anywhere in the section (03-column/56…59: « Padding ⓘ »).
    if let Some(info) = section_info(&kind, title) {
        let area = egui::Rect::from_min_max(r.min, egui::pos2(r.right(), ui.cursor().top()));
        // Not while a searchable list covers the panel (widgets/flutterflow/07-listview/11, 08-gridview/07).
        let hovered = ui.rect_contains_pointer(area) && !crate::editor::property::column_props::search_dropdown_open(ui.ctx());
        title_info(ui, r, hovered, title_width, info);
    }
    // The last section of a panel without Additional Flutter Properties has no rule either (widgets/flutterflow/
    // 20-swipeablestack/04, 21-datatable/06).
    // Nor after Video Player, YouTube Player, WebView and Calendar (32-videoplayer/04, 33-youtubeplayer/03, 37-webview/03,
    // 34-calendar/05).
    let last = matches!((kind.as_str(), title), ("SwipeableStack", "SwipeableStack Properties") | ("PaginatedDataTable", "Style Properties")
        | ("VideoPlayer", "Video Player") | ("YoutubePlayer", "YouTube Player") | ("WebView", "WebView") | ("Calendar", "Calendar"));
    if title != "Additional Flutter Properties" && !last { section_rule(ui); }
    ui.spacing_mut().item_spacing.y = saved;
}

/// The rule between two sections: 1 high, #21252A, across the whole card (12 beyond the content on each side).
pub(crate) fn section_rule(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline((rect.left() - 12.0)..=(rect.right() + 12.0), rect.center().y, Stroke::new(1.0, SECTION_RULE));
}
pub(crate) const SECTION_RULE: Color32 = Color32::from_rgb(0x21, 0x25, 0x2A);

pub(crate) fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.vertical(|ui| {
        ui.label(RichText::new(label).color(MUTED).size(12.5));
        ui.horizontal_wrapped(add);
    });
}

pub fn color_field(ui: &mut Ui, id: impl std::hash::Hash, c: &mut ColorRef, theme: &Theme, allow_none: bool) {
    let sample_id = ui.make_persistent_id(&id);
    let shown = match c {
        ColorRef::Theme(n) => n.clone(),
        ColorRef::Custom(v) => format!("#{:02X}{:02X}{:02X}", v[0], v[1], v[2]),
        ColorRef::None => "None".into(),
    };
    let swatch = match c {
        ColorRef::Theme(n) => c32(theme.color(n, false)),
        ColorRef::Custom(v) => c32(*v),
        ColorRef::None => Color32::TRANSPARENT,
    };
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
        ui.painter().rect(r, CornerRadius::same(4), swatch, Stroke::new(1.0, BORDER), StrokeKind::Inside);
        let selector_width = (ui.available_width() - 112.0).max(60.0);
        // ComboBox::width is a minimum. Bound its layout so the original
        // Inter face truncates a long token instead of widening the inspector.
        ui.allocate_ui_with_layout(vec2(selector_width, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_width(selector_width);
        egui::ComboBox::from_id_salt(id).width(selector_width)
            .wrap_mode(egui::TextWrapMode::Truncate).selected_text(shown).show_ui(ui, |ui| {
            if allow_none && ui.selectable_label(*c == ColorRef::None, "None").clicked() {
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
        if egui::color_picker::color_edit_button_srgba(ui, &mut col, egui::color_picker::Alpha::OnlyBlend).on_hover_text("Custom color").changed() {
            *c = ColorRef::Custom(col.to_srgba_unmultiplied());
        }
        let current = match c { ColorRef::Custom(value) => *value, _ => swatch.to_srgba_unmultiplied() };
        if let Some(value) = fullapp_platform::color_sampler::button(ui, sample_id, current) {
            *c = ColorRef::Custom(value);
        }
    });
}

/// "▢ Title Large      Semi Bold, 20.0px ⌄": the style's text colour as a swatch, its name, its
/// weight and size (right/strips/listtile, text).
pub(crate) fn style_combo(ui: &mut Ui, id: impl std::hash::Hash, v: &mut String, theme: &Theme) {
    let summary = |name: &str| theme.styles.iter().find(|s| s.name == name)
        .map(|s| format!("{}, {:.1}px", if s.bold { "Semi Bold" } else { "Normal" }, s.size)).unwrap_or_default();
    let swatch = |name: &str| c32(theme.color(if name.starts_with("Label") { "Secondary Text" } else { "Primary Text" }, false));
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    let painter = ui.painter();
    painter.rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, fullapp_ui::control::EDITOR_FIELD_BORDER), StrokeKind::Inside);
    let sw = egui::Rect::from_center_size(rect.left_center() + vec2(16.0, 0.0), vec2(12.0, 12.0));
    painter.rect(sw, 3, swatch(v), Stroke::new(1.0, Color32::from_gray(90)), StrokeKind::Inside);
    painter.text(rect.left_center() + vec2(30.0, 0.0), Align2::LEFT_CENTER, v.as_str(), FontId::new(13.0, crate::render::bold_family()), TEXT);
    painter.text(rect.right_center() - vec2(30.0, 0.0), Align2::RIGHT_CENTER, summary(v), FontId::proportional(11.5), MUTED);
    painter.text(rect.right_center() - vec2(14.0, 0.0), Align2::CENTER_CENTER, LUCIDE_CHEVRON_DOWN.to_string(), FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
    let _ = ui.make_persistent_id(id);
    egui::Popup::menu(&response).width(rect.width()).show(|ui| {
        for s in &theme.styles {
            let chosen = *v == s.name;
            let (r, row) = ui.allocate_exact_size(vec2(rect.width() - 12.0, 28.0), Sense::click());
            if chosen || row.hovered() { ui.painter().rect_filled(r, 6, PANEL2); }
            let sw = egui::Rect::from_center_size(r.left_center() + vec2(12.0, 0.0), vec2(12.0, 12.0));
            ui.painter().rect(sw, 3, swatch(&s.name), Stroke::new(1.0, Color32::from_gray(90)), StrokeKind::Inside);
            ui.painter().text(r.left_center() + vec2(26.0, 0.0), Align2::LEFT_CENTER, &s.name, FontId::new(12.5, crate::render::bold_family()), TEXT);
            ui.painter().text(r.right_center() - vec2(8.0, 0.0), Align2::RIGHT_CENTER, summary(&s.name), FontId::proportional(11.0), MUTED);
            if row.clicked() { *v = s.name.clone(); ui.close(); }
        }
    });
}

pub(crate) fn size_mode(ui: &mut Ui, id: &str, mode: &mut SizeMode, v: &mut f32) {
    ui.horizontal(|ui| {
        for (m, t) in [(SizeMode::Auto, "Auto"), (SizeMode::Fixed, "px"), (SizeMode::Fill, "∞ Fill")] {
            if ui.selectable_label(*mode == m, t).clicked() {
                *mode = m;
            }
        }
        if *mode == SizeMode::Fixed {
            ui.add(egui::DragValue::new(v).range(0.0..=2000.0).speed(1.0).suffix(" px"));
        }
        let _ = id;
    });
}

/// One side of the original's size pair: "Width ⚙" with a PX | % switch on the label row, then a
/// box with the value and ∞ (right/strips/image, stack, carousel). `value` is None while unset.
pub(crate) fn size_cell(ui: &mut Ui, salt: impl std::hash::Hash + Copy, label: &str, value: &mut Option<f32>, percent: &mut bool, binding: impl FnOnce(&mut Ui)) -> bool {
    size_cell_with(ui, salt, label, value, percent, binding, true)
}

/// size_cell without PX | % (a Slider's Width: right/strips/slider, crate::widget::slider).
pub(crate) fn size_cell_plain(ui: &mut Ui, salt: impl std::hash::Hash + Copy, label: &str, value: &mut Option<f32>, binding: impl FnOnce(&mut Ui)) -> bool {
    let mut percent = false;
    ui.data_mut(|d| d.insert_temp(egui::Id::new("size_cell_no_units"), true));
    let changed = size_cell_with(ui, salt, label, value, &mut percent, binding, true);
    ui.data_mut(|d| d.remove::<bool>(egui::Id::new("size_cell_no_units")));
    changed
}

/// size_cell, with or without the ∞ button (a Lottie's size has none: right/strips/lottieanimation).
fn size_cell_with(ui: &mut Ui, salt: impl std::hash::Hash + Copy, label: &str, value: &mut Option<f32>, percent: &mut bool, binding: impl FnOnce(&mut Ui), infinity: bool) -> bool {
    let mut changed = false;
    let top = ui.cursor().min;
    let width = ui.available_width();
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(MUTED).size(12.5));
        binding(ui);
    });
    // PX | % at the right of the label row (none for size_cell_plain).
    let units = !ui.data(|d| d.get_temp::<bool>(egui::Id::new("size_cell_no_units"))).unwrap_or(false);
    let seg = egui::Rect::from_min_size(egui::pos2(top.x + width - 52.0, top.y), vec2(52.0, 21.0));
    if units { ui.painter().rect_filled(seg, 6, PANEL2); }
    for (i, (text, pct)) in [("PX", false), ("%", true)].into_iter().enumerate().filter(|_| units) {
        let r = egui::Rect::from_min_size(seg.min + vec2(2.0 + i as f32 * 24.0, 2.0), vec2(24.0, 17.0));
        let on = *percent == pct;
        if on { ui.painter().rect_filled(r, 4, Color32::from_rgb(0x2C, 0x2E, 0x34)); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, text, FontId::new(10.5, crate::render::bold_family()), if on { TEXT } else { MUTED });
        if ui.interact(r, ui.make_persistent_id((salt, "unit", i)), Sense::click()).clicked() && *percent != pct { *percent = pct; changed = true; }
    }
    let edit_key = ui.make_persistent_id((salt, "size-text"));
    let shown = match value { Some(v) if v.is_infinite() => "inf".to_string(), Some(v) => crate::render::shaders::dart_double(*v as f64), None => String::new() };
    let mut text: String = ui.data(|d| d.get_temp(edit_key)).unwrap_or(shown);
    egui::Frame::new().stroke(Stroke::new(1.0, BORDER)).corner_radius(8).inner_margin(egui::Margin { left: 8, right: 4, top: 0, bottom: 0 }).show(ui, |ui| {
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
            if infinity && ui.add(egui::Button::new(RichText::new("∞").size(15.0).color(if infinite { TEXT } else { MUTED })).frame(false))
                .on_hover_text(if label == "Width" { "Set to infinity (fill the available width)" } else { "Set to infinity (fill the available height)" }).clicked() {
                *value = if infinite { None } else { Some(f32::INFINITY) };
                changed = true;
            }
        });
    });
    changed
}

/// The widget's own Width and Height as the original's pair (two half columns).
pub(crate) fn size_pair(ui: &mut Ui, k: Kind, id: u64, p: &mut WidgetProps, bindings: &mut crate::core::bindings::Bindings, choices: &[crate::core::bindings::Choice]) {
    ui.columns(2, |cols| {
        for (col, (label, key)) in [("Width", "width"), ("Height", "height")].into_iter().enumerate() {
            let ui = &mut cols[col];
            let (mode, v) = if col == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
            let mut value = match mode { SizeMode::Auto => None, SizeMode::Fixed => Some(v), SizeMode::Fill => Some(f32::INFINITY) };
            let unit_key = format!("{key}_unit");
            let mut percent = p.spec.get(&unit_key).is_some_and(|u| u == "%");
            // A custom widget's size is required, without a variable nor ∞ (05-…-camerarecord: « Width * »).
            let custom = k == Kind::CustomWidget;
            let button = |ui: &mut Ui| if custom {
                ui.add_space(-4.0);
                ui.label(RichText::new("*").color(RED).size(12.5));
            } else if let Some((bkey, expected)) = crate::core::bindings::field(k, label) {
                crate::core::bindings::variable_button(ui, label, id, bkey, expected, bindings, choices);
            };
            // A WebView's size has no ∞ (right/strips/webview).
            if size_cell_with(ui, ("size-pair", id, key), label, &mut value, &mut percent, button, k != Kind::WebView && !custom) {
                let (m, val) = match value { None => (SizeMode::Auto, v), Some(x) if x.is_infinite() => (SizeMode::Fill, v), Some(x) => (SizeMode::Fixed, x) };
                if col == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
                if percent { p.spec.insert(unit_key, "%".into()); } else { p.spec.remove(&unit_key); }
            }
        }
    });
}

/// Padding as the live capture: [all sides | each side] toggle, the spacing-token hexagon and
/// reset on the right, then a box with T / L / R / B fields (one centre field for all sides).
pub(crate) fn padding_editor(ui: &mut Ui, p: &mut [f32; 4], tokens: &[(String, f32)]) {
    padding_editor_labeled(ui, None, p, tokens);
}

/// The padding editor with its label on the switch row ("Content Padding" of the list tiles, Button's Button and
/// Icon Padding).
pub(crate) fn padding_editor_labeled(ui: &mut Ui, label: Option<&str>, p: &mut [f32; 4], tokens: &[(String, f32)]) {
    let lucide = |size: f32| FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    let mode_id = ui.make_persistent_id(("padding-mode", label.unwrap_or("")));
    // Each side by default, as the capture.
    let mut each = ui.data(|d| d.get_temp::<bool>(mode_id)).unwrap_or(true);
    ui.horizontal(|ui| {
        if let Some(label) = label {
            // The label column: the switch 69 after the content's left (04-appbar/29-flexible-space-on: 1370).
            ui.allocate_ui_with_layout(vec2(76.0, 34.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.label(RichText::new(label).color(MUTED).size(12.5));
            });
        }
        egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (glyph, tip, value) in [(LUCIDE_SCAN, "Independent Padding", true), (LUCIDE_SQUARE, "Uniform Padding", false)] {
                let on = each == value;
                let (r, resp) = ui.allocate_exact_size(vec2(36.0, 24.0), Sense::click());
                if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x14, 0x15, 0x18)); }
                ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), if on { TEXT } else { MUTED });
                if resp.on_hover_text(tip).clicked() { each = value; }
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(lucide_text('\u{e148}', 13.0).color(MUTED)).frame(false)).on_hover_text("Reset Padding").clicked() { *p = [0.0; 4]; }
            let hexagon = ui.add(egui::Button::new(lucide_text('\u{e0f3}', 13.0).color(MUTED)).frame(false)).on_hover_text("Set from spacing design token");
            // The copy button only once a side is set (04-appbar/29-flexible-space-on: the token and the reset alone).
            if label.is_some() && p.iter().any(|v| *v != 0.0) { ui.add(egui::Button::new(lucide_text('\u{e09e}', 13.0).color(MUTED)).frame(false)).on_hover_text("Copy"); }
            egui::Popup::menu(&hexagon).show(|ui| {
                ui.label(RichText::new("Spacing").strong());
                for (name, value) in tokens {
                    if ui.button(format!("{name} · {value}")).clicked() { *p = [*value; 4]; ui.close(); }
                }
            });
        });
    });
    ui.data_mut(|d| d.insert_temp(mode_id, each));
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 127.0), Sense::hover());
    ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, fullapp_ui::control::EDITOR_FIELD_BORDER), StrokeKind::Inside);
    for (a, b) in [(rect.center_top() + vec2(-6.0, 6.0), rect.center_top() + vec2(6.0, 6.0)), (rect.center_bottom() + vec2(-6.0, -6.0), rect.center_bottom() + vec2(6.0, -6.0))] {
        ui.painter().line_segment([a, b], Stroke::new(2.0, MUTED));
    }
    for (a, b) in [(rect.left_center() + vec2(6.0, -6.0), rect.left_center() + vec2(6.0, 6.0)), (rect.right_center() + vec2(-6.0, -6.0), rect.right_center() + vec2(-6.0, 6.0))] {
        ui.painter().line_segment([a, b], Stroke::new(2.0, MUTED));
    }
    let mut cell = |ui: &mut Ui, center: egui::Pos2, value: &mut f32, hint: &str, salt: &str| -> bool {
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
        if cell(ui, rect.center(), &mut all, "All", "all") { *p = [all; 4]; }
    }
}

/// "Text ⚙ … 文A" and its field (list tiles' Title and Subtitle, right/strips/listtile; Button's text).
pub(crate) fn text_with_translate(ui: &mut Ui, id: u64, key: &'static str, bindings: &mut crate::core::bindings::Bindings, choices: &[crate::core::bindings::Choice], text: &mut String) {
    let top = ui.cursor().min;
    let width = ui.available_width();
    crate::core::bindings::row_keyed(ui, "Text", id, key, crate::core::model::VarType::String, bindings, choices, |ui| {
        ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(text).vertical_align(egui::Align::Center).id_salt(("lt-text", id, key)));
    });
    let r = egui::Rect::from_min_size(egui::pos2(top.x + width - 22.0, top.y), vec2(22.0, 21.0));
    ui.painter().text(r.center(), Align2::CENTER_CENTER, '\u{e67b}'.to_string(), FontId::new(15.0, egui::FontFamily::Name("material".into())), MUTED);
    ui.interact(r, ui.make_persistent_id(("translate", id, key)), Sense::hover()).on_hover_text("Translate");
}

/// "+ Add Animated …" for values this editor doesn't animate (outlined, disabled).
fn animated_placeholder(ui: &mut Ui, label: &str) {
    fullapp_ui::control::add_animated(ui, label, false).on_hover_text("Only values set from variables can be animated");
}

/// The right panel's dropdown: full width, 32 high, the field edge, the value and a chevron;
/// the choices open under it.
pub(crate) fn dropdown<R>(ui: &mut Ui, text: &str, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    fullapp_ui::dropdown(ui, text, add)
}

/// A label on the left and a switch on the right, on one row 40 apart (the captures' Auto Size,
/// Selectable, Shrink Wrap…).
pub(crate) fn switch_line(ui: &mut Ui, label: &str, bold: bool, value: &mut bool) -> egui::Response {
    fullapp_ui::control::horizontal(ui, 34.0, |ui| {
        let text = if bold { RichText::new(label).font(FontId::new(13.5, crate::render::bold_family())).color(TEXT) } else { RichText::new(label).color(MUTED).size(12.5) };
        ui.label(text);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| toggle(ui, value)).inner
    }).inner
}

/// The text block many widgets share (captures: Badge, Timer, CountController, ProgressBar,
/// DropDown, RadioButton, list tiles): Theme Text Style, Font Family, Font Weight | Styling, Font
/// Size | Text Color, Line Height | Letter Spacing, Text Align, Shadows, Text Overflow Replacement.
#[allow(clippy::too_many_arguments)]
pub(crate) fn text_block(ui: &mut Ui, k: Kind, id: u64, p: &mut WidgetProps, theme: &Theme, bindings: &mut crate::core::bindings::Bindings, choices: &[crate::core::bindings::Choice], heading: Option<&str>) {
    // The heading is a section of its own in the original ("DropDown Text Style", "Radio Button
    // Text Style": right/strips/dropdown, radiobutton).
    if let Some(h) = heading {
        if !sub_section(ui, "", h) { return; }
    }
    crate::core::bindings::row(ui, "Theme Text Style", k, id, bindings, choices, |ui| style_combo(ui, ("tb-style", id), p.style_mut(), theme));
    // Italic, Underline and Bold are edited as copies next to the Button group's settings, then written back.
    let style_bold = theme.styles.iter().find(|s| s.name == *p.style()).is_some_and(|s| s.bold);
    let (bold, mut italic, mut underline) = (p.bold(), p.italic(), p.underline());
    let b = p.button_mut();
    ui.label(RichText::new("Font Family").color(MUTED).size(12.5));
    let family = if b.font_family.is_empty() { "Primary Family".to_string() } else { b.font_family.clone() };
    dropdown(ui, &family, |ui| {
        if ui.selectable_label(b.font_family.is_empty(), "Primary Family").clicked() { b.font_family.clear(); ui.close(); }
        for name in crate::editor::left::FONTS { if ui.selectable_label(b.font_family == *name, *name).clicked() { b.font_family = name.to_string(); ui.close(); } }
    });
    // The weight shown follows the theme style until it's set (right/strips: Badge, Timer, ProgressBar
    // read "600 - Semi Bold" with Title Small); these widgets show no Styling and a full-width
    // weight (right/strips: AudioPlayer, Badge, CheckboxGroup, CountController, CreditCardForm,
    // LanguageSelector, PlacePicker, RadioButton).
    let shown = if bold { 600 } else if b.font_weight == 0 { if style_bold { 600 } else { 400 } } else { b.font_weight };
    let no_styling = matches!(k, Kind::AudioPlayer | Kind::Badge | Kind::CheckboxGroup | Kind::CountController | Kind::CreditCardForm | Kind::LanguageSelector | Kind::PlacePicker | Kind::RadioButton);
    let mut weight = shown;
    let weight_menu = |ui: &mut Ui, weight: &mut u16| {
        ui.label(RichText::new("Font Weight").color(MUTED).size(12.5));
        dropdown(ui, &font_weight_label(*weight), |ui| {
            for w in [100u16, 200, 300, 400, 500, 600, 700, 800, 900] { if ui.selectable_value(weight, w, font_weight_label(w)).clicked() { ui.close(); } }
        });
    };
    if no_styling {
        weight_menu(ui, &mut weight);
    } else {
        ui.columns(2, |cols| {
            weight_menu(&mut cols[0], &mut weight);
            cols[1].label(RichText::new("Styling").color(MUTED).size(12.5));
            egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(&mut cols[1], |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.horizontal(|ui| {
                    for (glyph, tip, value) in [('\u{e0fb}', "Italic", &mut italic), ('\u{e19a}', "Underline", &mut underline), ('\u{e177}', "Strikethrough", &mut b.strikethrough)] {
                        let on = *value;
                        let (r, resp) = ui.allocate_exact_size(vec2(32.0, 26.0), Sense::click());
                        if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x14, 0x15, 0x18)); }
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if on { TEXT } else { MUTED });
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
    // Font Size, Line Height and Letter Spacing carry ⚙ (right/strips/audioplayer, placepicker).
    // An unset size shows the theme style's (right/strips/audioplayer "20.0", placepicker "16.0").
    let style_size = theme.styles.iter().find(|s| s.name == *p.style()).map(|s| s.size).unwrap_or(14.0);
    // A ProgressBar's `color` is its Progress Color: its text's colour is its own (spec "text_color", ⚙ "text_color").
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
        ui.label(RichText::new("Text Align").color(MUTED).size(12.5));
        ui.allocate_ui(vec2(132.0, 32.0), |ui| {
            let aligns = [(TextAlignment::Start, '\u{e185}', "Left"), (TextAlignment::Center, '\u{e182}', "Center"), (TextAlignment::End, '\u{e183}', "Right"), (TextAlignment::Justify, '\u{e184}', "Justify")];
            let options: Vec<(char, &str)> = aligns.iter().map(|(_, g, t)| (*g, *t)).collect();
            let at = aligns.iter().position(|(a, _, _)| *a == *align).unwrap_or(0);
            if let Some(i) = seg_bar(ui, ("tb-align", id), &options, at) { *align = aligns[i].0; }
        });
    };
    if k == Kind::PlacePicker {
        // Text Align | Max Lines ⚙ on one line (right/strips/placepicker).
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
    ui.label(RichText::new("Shadows").font(FontId::new(13.0, crate::render::bold_family())).color(TEXT));
    let b = p.button_mut();
    let mut remove = None;
    for (i, shadow) in b.text_shadows.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            for (j, label) in ["x", "y", "blur"].iter().enumerate() {
                ui.label(RichText::new(*label).color(MUTED).size(11.0));
                ui.add(egui::DragValue::new(&mut shadow[j]).range(if j == 2 { 0.0..=100.0 } else { -50.0..=50.0 }));
            }
            if ui.small_button("×").clicked() { remove = Some(i); }
        });
    }
    if let Some(i) = remove { b.text_shadows.remove(i); }
    if fullapp_ui::control::add_animated(ui, "Add Shadow", true).clicked() { b.text_shadows.push([2.0, 2.0, 4.0]); }
    ui.add_space(8.0);
    ui.label(RichText::new("Text Overflow Replacement").color(MUTED).size(12.5));
    let shown = p.text_overflow().map(|m| m.label()).unwrap_or("Unspecified");
    dropdown(ui, shown, |ui| {
        if ui.selectable_label(p.text_overflow().is_none(), "Unspecified").clicked() { *p.text_overflow_mut() = None; ui.close(); }
        for mode in TextOverflowMode::ALL { if ui.selectable_label(p.text_overflow() == Some(mode), mode.label()).clicked() { *p.text_overflow_mut() = Some(mode); ui.close(); } }
    });
}

/// The specialised widgets' settings (widget_specs.rs) between rows `from` and `to`, in the
/// captures' order: half rows side by side, rows hidden by their `when`.
#[allow(clippy::too_many_arguments)]
/// "Set from Variable" for a Google Map marker source: app state variables of the marker type
/// (LatLng or a data type), lists for Multiple.
fn marker_variable_menu(ui: &mut Ui, k: Kind, key: &str, p: &mut WidgetProps, choices: &[crate::core::bindings::Choice]) {
    use crate::editor::property::widget_specs as ws;
    let want = if ws::text(p, k, "marker_type") == "Data Type" { VarType::DataType } else { VarType::LatLng };
    if ws::text(p, k, "marker_type") == "Document" { return; }
    let list = ws::text(p, k, "markers") == "Multiple";
    let names: Vec<String> = choices.iter()
        .filter(|c| c.binding.source == crate::core::bindings::Source::AppState && c.ty == want && c.is_list == list)
        .map(|c| c.binding.name.clone()).collect();
    ui.menu_button(RichText::new("Set from Variable").color(MUTED).size(12.0), |ui| {
        if names.is_empty() {
            ui.label(RichText::new("No matching app state variables").color(MUTED).size(12.0));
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
            // A head with a key carries ⚙ beside its title ("Icon ⚙": right/strips/placepicker).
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
            // A run of side-by-side rows: two per line, or four for quarter rows.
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
    // ⚙ beside numbers, colours, texts and icons, and the switches the original marks (ws::bindable); a bound row
    // shows its variable instead of its control.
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
            let shown = ui.label(RichText::new(row.label).color(MUTED).size(12.5));
            if let Some(tip) = tip { shown.on_hover_text(tip); }
            if bindable { crate::core::bindings::variable_button(ui, row.label, id, key, expected, bindings, choices); }
        });
    };
    let salt = ("spec", id, key);
    match row.f {
        F::Head => {
            ui.add_space(6.0);
            ui.label(RichText::new(row.label).font(FontId::new(13.5, crate::render::bold_family())).color(TEXT));
        }
        F::Note => { ui.label(RichText::new(row.label).color(MUTED).size(11.5)); }
        F::Switch(_) if k == Kind::Barcode && key == "show_text" && ws::text(p, k, "dims") == "2D Barcode" => {
            // A 2D code always draws its text: the switch shows on and greyed (right/strips/barcode).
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
            // The lock / slider / value editor as the original's buttons (right/strips/placepicker).
            let mut radius = Some([ws::num(p, k, key); 4]);
            corner_radius_editor(ui, ("pp-radius", id), &mut radius);
            let v = radius.map(|r| r[0]).unwrap_or(0.0);
            if v != ws::num(p, k, key) { p.spec.insert(key.into(), v.to_string()); }
        }
        F::Num(_) | F::Int(_) | F::Dec(_) => {
            // Shown as typed (no float noise); decimals with ".0" on whole values, as the captures.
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
                // Half the panel wide (right/strips/lottieanimation, videoplayer).
                let w = (ui.available_width() - 12.0) / 2.0;
                ui.allocate_ui(vec2(w, 34.0), |ui| optional_box(ui, salt, &mut v));
            } else {
                optional_box(ui, salt, &mut v);
            }
            if v != before { p.spec.insert(key.into(), v.map(|v| v.to_string()).unwrap_or_default()); }
        }
        // A chart series' Data Source (crate::widget::chart).
        F::Text(_) if chart_source => crate::widget::ui::chart::data_source(ui, p, bindings, choices, row, salt),
        F::Text(_) => {
            label(ui, bindings);
            let mut s = ws::text(p, k, key);
            let marker = k == Kind::GoogleMap && key.starts_with("marker_");
            let hint = if matches!(key, "initial" | "booked") || marker || (k == Kind::Draggable && key == "value") { "Unset" } else { "" };
            // Marker sources: "Unset" in the error colour while empty.
            let hint = if marker { RichText::new(hint).color(Color32::from_rgb(0xFF, 0x59, 0x63)) } else { RichText::new(hint) };
            if ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut s).hint_text(hint).vertical_align(egui::Align::Center).id_salt(salt)).changed() {
                p.spec.insert(key.into(), s);
            }
            if marker { marker_variable_menu(ui, k, key, p, choices); }
        }
        F::Long(_) => {
            label(ui, bindings);
            let mut s = ws::text(p, k, key);
            let hint = if k == Kind::GoogleMap && key.starts_with("marker_") { RichText::new("Unset").color(Color32::from_rgb(0xFF, 0x59, 0x63)) } else { RichText::new("") };
            if ui.add(egui::TextEdit::multiline(&mut s).hint_text(hint).desired_rows(4).desired_width(f32::INFINITY).code_editor().id_salt(salt)).changed() {
                p.spec.insert(key.into(), s);
            }
            if k == Kind::GoogleMap && key.starts_with("marker_") { marker_variable_menu(ui, k, key, p, choices); }
        }
        F::Path(_) => {
            // Wraps onto as many lines as the path needs (right/strips/videoplayer).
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
            // The label (with ⚙), then a checkbox repeating it (right/strips/lottieanimation).
            label(ui, bindings);
            let mut v = ws::on(p, k, key);
            if square_check(ui, &mut v, row.label, TEXT).changed() { p.spec.insert(key.into(), v.to_string()); }
        }
        F::RiveArtboard(_) => {
            label(ui, bindings);
            let current = ws::text(p, k, key);
            let state = crate::render::rive::file::contents(ui.ctx(), &ws::text(p, k, "path"));
            dropdown(ui, &current, |ui| match &state {
                crate::render::rive::file::State::Ready(boards) => for board in boards.iter() {
                    if ui.selectable_label(current == board.name, &board.name).clicked() { p.spec.insert(key.into(), board.name.clone()); ui.close(); }
                },
                crate::render::rive::file::State::Loading => { ui.label(RichText::new("Loading artboards…").color(MUTED).size(12.0)); }
                crate::render::rive::file::State::Error(e) => { ui.label(RichText::new(e).color(RED).size(12.0)); }
            });
        }
        F::RiveAnimations(_) => {
            // right/strips/riveanimation: one checkbox per animation of the artboard, read from
            // the file, then the purple "Preview Animations" (plays them on the canvas), under
            // their own foldable "Animations".
            if !sub_section(ui, "", row.label) { return; }
            let state = crate::render::rive::file::contents(ui.ctx(), &ws::text(p, k, "path"));
            let mut chosen: Vec<String> = ws::text(p, k, key).split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            let mut changed = false;
            match &state {
                crate::render::rive::file::State::Ready(boards) => {
                    let board = ws::text(p, k, "artboard");
                    let names = boards.iter().find(|b| b.name == board).or(boards.first()).map(|b| b.animations.clone()).unwrap_or_default();
                    if names.is_empty() { ui.label(RichText::new("No animations in this artboard.").color(MUTED).size(12.0)); }
                    for name in names {
                        let mut on = chosen.contains(&name);
                        ui.add_space(2.0);
                        if square_check(ui, &mut on, &name, MUTED).changed() {
                            if on { chosen.push(name); } else { chosen.retain(|c| *c != name); }
                            changed = true;
                        }
                    }
                }
                crate::render::rive::file::State::Loading => { ui.label(RichText::new("Loading animations…").color(MUTED).size(12.0)); }
                crate::render::rive::file::State::Error(e) => { ui.label(RichText::new(e).color(RED).size(12.0)); }
            }
            if changed { p.spec.insert(key.into(), chosen.join(", ")); }
            ui.add_space(6.0);
            let playing = ws::on(p, k, "preview");
            if accent_wide(ui, None, "Preview Animations").on_hover_text(if playing { "Stop the preview" } else { "Play the chosen animations on the canvas" }).clicked() {
                p.spec.insert("preview".into(), (!playing).to_string());
            }
        }
        F::Shadows => {
            // Bold "Shadows", each shadow's x / y / blur with ×, then "+ Add Shadow".
            ui.add_space(4.0);
            ui.label(RichText::new(row.label).font(FontId::new(13.0, crate::render::bold_family())).color(TEXT));
            let mut shadows: Vec<[f32; 3]> = ws::text(p, k, key).split(';').filter_map(|s| {
                let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                (v.len() == 3).then(|| [v[0], v[1], v[2]])
            }).collect();
            let before = shadows.clone();
            let mut remove = None;
            for (i, s) in shadows.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    for (j, name) in ["x", "y", "blur"].into_iter().enumerate() {
                        ui.label(RichText::new(name).color(MUTED).size(11.0));
                        ui.add(egui::DragValue::new(&mut s[j]).range(if j == 2 { 0.0..=100.0 } else { -50.0..=50.0 }));
                    }
                    if ui.small_button("×").clicked() { remove = Some(i); }
                });
            }
            if let Some(i) = remove { shadows.remove(i); }
            if fullapp_ui::control::outlined_button(ui, Some('\u{e13d}'), "Add Shadow", 30.0).clicked() { shadows.push([2.0, 2.0, 4.0]); }
            if shadows != before {
                p.spec.insert(key.into(), shadows.iter().map(|s| format!("{},{},{}", s[0], s[1], s[2])).collect::<Vec<_>>().join(";"));
            }
        }
        F::Choice(options, _) => {
            label(ui, bindings);
            let current = ws::text(p, k, key);
            dropdown(ui, &current, |ui| {
                for o in options {
                    if ui.selectable_label(current == *o, *o).clicked() { p.spec.insert(key.into(), o.to_string()); ui.close(); }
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
            // Under its head: the picker with × (right/strips/placepicker "Place ×").
            let mut s = ws::text(p, k, key);
            if crate::editor::property::icon_picker::button_clearable(ui, salt, &mut s, custom_icons) { p.spec.insert(key.into(), s); }
        }
        F::Icon(_) => {
            label(ui, bindings);
            let mut s = ws::text(p, k, key);
            if crate::editor::property::icon_picker::button(ui, salt, &mut s, custom_icons) { p.spec.insert(key.into(), s); }
        }
        F::Pad(..) => {
            // "Item\nPadding" beside its switch, as the original (right/strips/checkboxgroup).
            let mut v = ws::pad(p, k, key);
            let before = v;
            let two_lines = row.label.replacen(" Padding", "\nPadding", 1);
            padding_editor_labeled(ui, Some(&two_lines), &mut v, tokens);
            if v != before { p.spec.insert(key.into(), format!("{},{},{},{}", v[0], v[1], v[2], v[3])); }
        }
        F::Size => size_pair(ui, k, id, p, bindings, choices),
        F::TextBlock => text_block(ui, k, id, p, theme, bindings, choices, if row.label.is_empty() { None } else { Some(row.label) }),
        F::MainText if k == Kind::PlacePicker => {
            // "Text … 文A" without ⚙ (right/strips/placepicker).
            let top = ui.cursor().min;
            let width = ui.available_width();
            ui.label(RichText::new(row.label).color(MUTED).size(12.5));
            ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(p.text_mut()).vertical_align(egui::Align::Center).id_salt(salt));
            let r = egui::Rect::from_min_size(egui::pos2(top.x + width - 22.0, top.y), vec2(22.0, 21.0));
            ui.painter().text(r.center(), Align2::CENTER_CENTER, '\u{e67b}'.to_string(), FontId::new(15.0, egui::FontFamily::Name("material".into())), MUTED);
            ui.interact(r, ui.make_persistent_id(("translate", id, "text")), Sense::hover()).on_hover_text("Translate");
        }
        F::MainText => {
            crate::core::bindings::row(ui, row.label, k, id, bindings, choices, |ui| {
                ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(p.text_mut()).vertical_align(egui::Align::Center));
            });
        }
    }
}

/// A full-width segmented control (Main Axis Size, the alignments, Scrollable on the captures):
/// 32 high, filled #1C2026 with an edge, the chosen segment darker (#111215) with its own edge.
pub(crate) fn seg_bar(ui: &mut Ui, id: impl std::hash::Hash, options: &[(char, &str)], selected: usize) -> Option<usize> {
    let options: Vec<_> = options.iter().map(|(glyph, tip)| (*glyph, fullapp_ui::lucide(14.0), *tip)).collect();
    fullapp_ui::segmented_icons(ui, id, &options, selected)
}

/// A switch for a widget field kept in the node's widget fields (ListView's Shrink Wrap…).
/// field_switch with ⚙: the variable is kept in the field's Input (right/strips/gridview).
pub(crate) fn field_switch_bound(ui: &mut Ui, id: u64, fields: &mut crate::widget::field::FieldsMut<'_>, key: &'static str, label: &str, default: bool, choices: &[crate::core::bindings::Choice]) {
    let mut held: crate::core::bindings::Bindings = fields.get(key).and_then(|i| i.variable).map(|b| [(key.to_string(), *b)].into_iter().collect()).unwrap_or_default();
    let mut on = fields.get(key).map(|i| i.value == "true").unwrap_or(default);
    let before = on;
    crate::core::bindings::row_inline(ui, label, id, key, VarType::Boolean, &mut held, choices, |ui| { toggle(ui, &mut on); });
    let variable = held.remove(key).map(Box::new);
    if on != before || fields.get(key).and_then(|i| i.variable.clone()) != variable {
        let mut input = crate::core::bindings::Input::literal(VarType::Boolean, if on { "true" } else { "false" });
        input.variable = variable;
        fields.insert(key, input);
    }
}

pub(crate) fn field_switch(ui: &mut Ui, fields: &mut crate::widget::field::FieldsMut<'_>, key: &str, label: &str, default: bool) {
    let mut on = fields.get(key).map(|i| i.value == "true").unwrap_or(default);
    if switch_line(ui, label, false, &mut on).changed() {
        fields.insert(key, crate::core::bindings::Input::literal(VarType::Boolean, if on { "true" } else { "false" }));
    }
}

/// A full-width dropdown for a widget field: options are (value, label).
pub(crate) fn field_choice(ui: &mut Ui, id: impl std::hash::Hash, fields: &mut crate::widget::field::FieldsMut<'_>, key: &str, label: &str, default: &str, options: &[(&str, &str)]) {
    ui.label(RichText::new(label).color(MUTED).size(12.5));
    let current = fields.get(key).map(|i| i.value.clone()).unwrap_or_else(|| default.into());
    let shown = options.iter().find(|(v, _)| *v == current).map(|(_, l)| *l).unwrap_or(current.as_str()).to_string();
    let _ = ui.make_persistent_id(id);
    dropdown(ui, &shown, |ui| {
        for (value, text) in options {
            if ui.selectable_label(current == *value, *text).clicked() {
                fields.insert(key, crate::core::bindings::Input::literal(VarType::String, *value));
                ui.close();
            }
        }
    });
}

/// A number in a 30-high outlined box that shows 0 too ("0.0" on the captures).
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

/// A number in a 30-high outlined box, empty while it's 0 (unset).
pub(crate) fn number_box<T: egui::emath::Numeric + std::str::FromStr + PartialEq + Default + std::fmt::Display>(ui: &mut Ui, id: impl std::hash::Hash, value: &mut T) -> bool {
    let key = ui.make_persistent_id(("number-box", id));
    let shown = |v: &T| { let s = v.to_string(); if std::any::type_name::<T>().starts_with('f') && !s.contains(['.', 'e', 'i', 'N']) { format!("{s}.0") } else { s } };
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| if *value == T::default() { String::new() } else { shown(value) });
    let response = ui.add_sized([ui.available_width().min(160.0), 30.0], egui::TextEdit::singleline(&mut text).vertical_align(egui::Align::Center));
    let mut changed = false;
    if response.changed() {
        // As FlutterFlow's number fields (seen in FlutterFlow 7.2.41, shots/chasse-bugs/ff/C2): only digits and one
        // `.` are taken while typing (`1e40` reads 140, `inf` and `NaN` nothing, which keeps the value); a leading `-`
        // stays for the fields that take negative values. `inf`, `NaN` or `1e40` were read as infinite here, and a
        // project saved with one no longer opened.
        text = number_text(&text);
        let parsed = text.trim().parse::<T>().ok().filter(|v| { let s = v.to_string(); !s.contains("inf") && !s.contains("NaN") });
        *value = if text.trim().is_empty() || text.trim() == "-" { T::default() } else { parsed.unwrap_or(*value) };
        changed = true;
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    changed
}

/// What a number field keeps of its text, at each change: its longest start that is a number being typed (a `-`,
/// digits, one `.`, digits), as FlutterFlow's fields filter (typed one key at a time, `1e40` gives 140; pasted whole,
/// `1.2.3` gives 1.2).
pub(crate) fn number_text(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        let ok = c.is_ascii_digit() || (c == '.' && !out.contains('.')) || (c == '-' && out.is_empty());
        if !ok { break; }
        out.push(c);
    }
    out
}

pub(crate) fn font_weight_label(weight: u16) -> String {
    let name = match weight { 100 => "Thin", 200 => "Extra Light", 300 => "Light", 400 => "Normal", 500 => "Medium", 600 => "Semi Bold", 700 => "Bold", 800 => "Extra Bold", 900 => "Black", _ => "Normal" };
    format!("{weight} - {name}")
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
    if ui.small_button("+ Add option").clicked() {
        opts.push(format!("Option {}", opts.len() + 1));
    }
}

/// A Button's padding around it (spec "outer_padding", "start,top,end,bottom"); none while unset or unreadable.
pub(crate) fn outer_padding(p: &WidgetProps) -> [f32; 4] {
    let v: Vec<f32> = p.spec.get("outer_padding").map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default();
    if v.len() == 4 { [v[0], v[1], v[2], v[3]] } else { [0.0; 4] }
}

/// Alignment as the live capture: X and Y fields on the left, reset, and a 3×3 dot grid.
pub(crate) fn align_grid(ui: &mut Ui, a: &mut Align9) {
    align_grid_keyed(ui, "align-dot", a);
}

/// `align_grid` whose dots take their ids from `key`: a widget's own grid (Child Alignment…) drawn in the same panel
/// as the common Alignment one.
pub(crate) fn align_grid_keyed(ui: &mut Ui, key: &'static str, a: &mut Align9) {
    let (mut x, mut y) = (a.x as f32, a.y as f32);
    if align_grid_values(ui, key, &mut x, &mut y) {
        *a = Align9 { x: x.round().clamp(-1.0, 1.0) as i8, y: y.round().clamp(-1.0, 1.0) as i8 };
    }
}

/// The common Alignment section: where the widget sits in its parent ("align_self", the Align around it), unset at
/// the centre.
pub(crate) fn align_self_grid(ui: &mut Ui, p: &mut WidgetProps) {
    let (mut x, mut y) = p.spec.get("align_self").and_then(|v| v.split_once(','))
        .and_then(|(x, y)| Some((x.trim().parse::<f32>().ok()?, y.trim().parse::<f32>().ok()?))).unwrap_or((0.0, 0.0));
    if align_grid_values(ui, "align-dot", &mut x, &mut y) {
        if x == 0.0 && y == 0.0 { p.spec.remove("align_self"); } else { p.spec.insert("align_self".into(), format!("{x},{y}")); }
    }
}

/// The X and Y fields, reset and dots on `x` / `y` (-1..1); true when they changed.
fn align_grid_values(ui: &mut Ui, key: &'static str, x: &mut f32, y: &mut f32) -> bool {
    let a_center = *x == 0.0 && *y == 0.0;
    let mut changed = false;
    ui.horizontal_top(|ui| {
        let grid = 95.0;
        ui.vertical(|ui| {
            ui.set_width(ui.available_width() - grid - 12.0);
            for (axis, value) in [("X", &mut *x), ("Y", &mut *y)] {
                fullapp_ui::control::horizontal(ui, 16.0, |ui| {
                    ui.label(RichText::new(axis).color(MUTED).size(12.5));
                    ui.label(lucide_text('\u{e986}', 12.0).family(egui::FontFamily::Name("flutterflow-icons".into())).color(Color32::from_rgb(0xF0, 0x9A, 0x6A)));
                });
                // Centre shows as unset, as the capture's empty fields.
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
                FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), if hovered { TEXT } else { MUTED });
            if response.on_hover_text("Reset Alignment").clicked() { (*x, *y) = (0.0, 0.0); changed = true; }
            let (r, _) = ui.allocate_exact_size(vec2(grid, grid), Sense::hover());
            ui.painter().rect_filled(r, 8, PANEL2);
            for dy in -1i8..=1 {
                for dx in -1i8..=1 {
                    let c = r.center() + vec2(dx as f32 * 29.0, dy as f32 * 29.0);
                    let hit = egui::Rect::from_center_size(c, vec2(26.0, 26.0));
                    let resp = ui.interact(hit, ui.id().with((key, dx, dy)), Sense::click());
                    let on = *x == dx as f32 && *y == dy as f32 && !(dx == 0 && dy == 0);
                    if on { ui.painter().circle_filled(c, 4.5, ACCENT_HI); } else { ui.painter().circle_filled(c, 2.0, if resp.hovered() { TEXT } else { MUTED }); }
                    if resp.clicked() { (*x, *y) = (dx as f32, dy as f32); changed = true; }
                }
            }
        });
    });
    changed
}

// ---------------------------------------------------------------- widget properties

/// A full text style (the list tiles' Title and Subtitle on round13/swlt): Theme Text Style, Font
/// Family, Font Weight | Styling, Font Size | Text Color, Line Height | Letter Spacing, Text Align,
/// Shadows and Text Overflow Replacement; empty values show the theme style's.
/// The variable keys of a list tile's Title / Subtitle look: font size, colour, line height, spacing.
pub(crate) use crate::widget::code::look_keys;

/// A list tile's Title (`text_key` "text") or Subtitle ("label"): Text ⚙ 文A, then its full text look whose size,
/// colour and spacing carry ⚙ (right/strips/listtile, switchlisttile).
pub(crate) fn list_tile_text(ui: &mut Ui, id: u64, text_key: &'static str, p: &mut WidgetProps, theme: &Theme, bindings: &mut crate::core::bindings::Bindings, choices: &[crate::core::bindings::Choice]) {
    let title = text_key == "text";
    text_with_translate(ui, id, text_key, bindings, choices, if title { p.text_mut() } else { p.label_mut() });
    let look = if title { &mut p.list_tile_mut().title } else { &mut p.list_tile_mut().subtitle };
    text_look_block_bound(ui, ("lt-look", id, text_key), look, theme, Some((bindings, choices)));
}

pub(crate) fn text_look_block(ui: &mut Ui, salt: (&str, u64, &str), look: &mut crate::core::model::TextLook, theme: &Theme) {
    text_look_block_bound(ui, salt, look, theme, None);
}

/// The text look, its Font Size, Text Color, Line Height and Letter Spacing settable from a variable.
fn text_look_block_bound(ui: &mut Ui, salt: (&str, u64, &str), look: &mut crate::core::model::TextLook, theme: &Theme,
    mut bound: Option<(&mut crate::core::bindings::Bindings, &[crate::core::bindings::Choice])>) {
    let def = theme.styles.iter().find(|s| s.name == look.style).cloned();
    ui.label(RichText::new("Theme Text Style").color(MUTED).size(12.5));
    style_combo(ui, (salt, "style"), &mut look.style, theme);
    ui.label(RichText::new("Font Family").color(MUTED).size(12.5));
    let style_family = if def.as_ref().map(|d| d.heading_font).unwrap_or(false) { "Primary Family" } else { "Secondary Family" };
    let shown = if look.family.is_empty() { style_family.to_string() } else { look.family.clone() };
    dropdown(ui, &shown, |ui| {
        for name in ["Primary Family", "Secondary Family"] {
            if ui.selectable_label(look.family.is_empty() && name == style_family, name).clicked() {
                look.family = if name == style_family { String::new() } else { name.to_string() };
                ui.close();
            }
        }
        for name in crate::editor::left::FONTS { if ui.selectable_label(look.family == *name, *name).clicked() { look.family = name.to_string(); ui.close(); } }
    });
    ui.columns(2, |cols| {
        cols[0].label(RichText::new("Font Weight").color(MUTED).size(12.5));
        let shown = if look.weight == 0 { if def.as_ref().map(|d| d.bold).unwrap_or(false) { 600 } else { 400 } } else { look.weight };
        let mut weight = shown;
        dropdown(&mut cols[0], &font_weight_label(shown), |ui| {
            for w in [100u16, 200, 300, 400, 500, 600, 700, 800, 900] { if ui.selectable_value(&mut weight, w, font_weight_label(w)).clicked() { ui.close(); } }
        });
        if weight != shown { look.weight = weight; }
        cols[1].label(RichText::new("Styling").color(MUTED).size(12.5));
        // I U S in one dark group (right/strips/listtile).
        egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(&mut cols[1], |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.horizontal(|ui| {
                for (glyph, tip, value) in [('\u{e0fb}', "Italic", &mut look.italic), ('\u{e19a}', "Underline", &mut look.underline), ('\u{e177}', "Strikethrough", &mut look.strike)] {
                    let on = *value;
                    let (r, resp) = ui.allocate_exact_size(vec2(32.0, 26.0), Sense::click());
                    if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x14, 0x15, 0x18)); }
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if on { TEXT } else { MUTED });
                    if resp.on_hover_text(tip).clicked() { *value = !on; }
                }
            });
        });
    });
    let keys = look_keys(salt.2);
    let style_colour = ColorRef::theme(if look.style.starts_with("Label") { "Secondary Text" } else { "Primary Text" });
    let mut cell = |ui: &mut Ui, label: &str, i: usize, expected: VarType, add: &mut dyn FnMut(&mut Ui)| {
        match bound.as_mut() {
            Some((b, c)) => crate::core::bindings::row_keyed(ui, label, salt.1, keys[i], expected, b, c, |ui| add(ui)),
            None => { ui.label(RichText::new(label).color(MUTED).size(12.5)); add(ui); }
        }
    };
    ui.columns(2, |cols| {
        let mut size = if look.size > 0.0 { look.size } else { def.as_ref().map(|d| d.size).unwrap_or(14.0) };
        cell(&mut cols[0], "Font Size", 0, VarType::Double, &mut |ui| { if value_box(ui, (salt, "size"), &mut size) { look.size = size; } });
        let mut colour = if look.color == ColorRef::None { style_colour.clone() } else { look.color.clone() };
        cell(&mut cols[1], "Text Color", 1, VarType::Color, &mut |ui| {
            ui.data_mut(|d| d.insert_temp(egui::Id::new("color_chip_inherit"), true));
            color_chip(ui, (salt, "color"), &mut colour, theme, style_colour.clone());
            ui.data_mut(|d| d.remove::<bool>(egui::Id::new("color_chip_inherit")));
        });
        if colour != look.color && !(look.color == ColorRef::None && colour == style_colour) { look.color = colour; }
    });
    ui.columns(2, |cols| {
        cell(&mut cols[0], "Line Height", 2, VarType::Double, &mut |ui| { number_box(ui, (salt, "line"), &mut look.line_height); });
        cell(&mut cols[1], "Letter Spacing", 3, VarType::Double, &mut |ui| { number_box(ui, (salt, "spacing"), &mut look.letter_spacing); });
    });
    ui.label(RichText::new("Text Align").color(MUTED).size(12.5));
    ui.allocate_ui(vec2(132.0, 32.0), |ui| {
        let aligns = [(TextAlignment::Start, '\u{e185}', "Left"), (TextAlignment::Center, '\u{e182}', "Center"), (TextAlignment::End, '\u{e183}', "Right"), (TextAlignment::Justify, '\u{e184}', "Justify")];
        let options: Vec<(char, &str)> = aligns.iter().map(|(_, g, t)| (*g, *t)).collect();
        let at = aligns.iter().position(|(a, _, _)| *a == look.align).unwrap_or(0);
        if let Some(i) = seg_bar(ui, (salt, "align"), &options, at) { look.align = aligns[i].0; }
    });
    ui.add_space(8.0);
    ui.label(RichText::new("Shadows").font(FontId::new(13.0, crate::render::bold_family())).color(TEXT));
    let mut remove = None;
    for (i, shadow) in look.shadows.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            for (j, label) in ["x", "y", "blur"].iter().enumerate() {
                ui.label(RichText::new(*label).color(MUTED).size(11.0));
                ui.add(egui::DragValue::new(&mut shadow[j]).range(if j == 2 { 0.0..=100.0 } else { -50.0..=50.0 }));
            }
            if ui.small_button("×").clicked() { remove = Some(i); }
        });
    }
    if let Some(i) = remove { look.shadows.remove(i); }
    if fullapp_ui::control::add_animated(ui, "Add Shadow", true).clicked() { look.shadows.push([2.0, 2.0, 4.0]); }
    ui.add_space(8.0);
    ui.label(RichText::new("Text Overflow Replacement").color(MUTED).size(12.5));
    let shown = look.overflow.map(|m| m.label()).unwrap_or("Unspecified");
    dropdown(ui, shown, |ui| {
        if ui.selectable_label(look.overflow.is_none(), "Unspecified").clicked() { look.overflow = None; ui.close(); }
        for mode in TextOverflowMode::ALL { if ui.selectable_label(look.overflow == Some(mode), mode.label()).clicked() { look.overflow = Some(mode); ui.close(); } }
    });
}

/// "Border Radius" as round13/swlt (unlocked: four corner boxes around a corner mark) and
/// right/checkboxlisttile (locked: one slider and its value). None leaves Flutter's default.
pub(crate) fn corner_radius_editor(ui: &mut Ui, salt: (&str, u64), radius: &mut Option<[f32; 4]>) {
    corner_radius_editor_bound(ui, salt, radius, None);
}

/// The widget's Border Radius (p.radius, or each corner in spec "radii") in the corner editor with
/// ⚙ (Container, Button: right/strips/container, button).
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

/// The variable keys of the four corners (top left, top right, bottom left, bottom right) and of
/// the all-corners value, as the Container's export reads them.
pub(crate) use crate::widget::RADIUS_KEYS;

/// The corner editor with ⚙ inside each corner's field and beside the all-corners value
/// (right/strips/container, placepicker), when `bound` gives the widget's variables.
pub(crate) fn corner_radius_editor_bound(ui: &mut Ui, salt: (&str, u64), radius: &mut Option<[f32; 4]>,
    mut bound: Option<(u64, &mut crate::core::bindings::Bindings, &[crate::core::bindings::Choice])>) {
    let lucide = |size: f32| FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    let mode_id = ui.make_persistent_id((salt, "locked"));
    let mut locked = ui.data(|d| d.get_temp::<bool>(mode_id)).unwrap_or(radius.map(|r| r.iter().all(|v| *v == r[0])).unwrap_or(false));
    ui.horizontal(|ui| {
        // The lock pair starts where the second column does (orig/07-properties/03).
        let label_w = (ui.available_width() / 2.0 - ui.spacing().item_spacing.x + 1.0).max(90.0);
        ui.allocate_ui_with_layout(vec2(label_w, 28.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.label(RichText::new("Border Radius").color(MUTED).size(12.5));
        });
        egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (glyph, tip, value) in [('\u{e10c}', "Each corner", false), ('\u{e10b}', "All corners", true)] {
                let on = locked == value;
                let (r, resp) = ui.allocate_exact_size(vec2(36.0, 24.0), Sense::click());
                if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x14, 0x15, 0x18)); }
                ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(13.0), if on { TEXT } else { MUTED });
                if resp.on_hover_text(tip).clicked() { locked = value; }
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(lucide_text('\u{e148}', 13.0).color(MUTED)).frame(false)).on_hover_text("Reset Border Radius").clicked() { *radius = None; }
            ui.add(egui::Button::new(lucide_text('\u{e0f3}', 13.0).color(MUTED)).frame(false)).on_hover_text("Set from radius design token");
            ui.add(egui::Button::new(lucide_text('\u{e09e}', 13.0).color(MUTED)).frame(false)).on_hover_text("Copy");
        });
    });
    ui.data_mut(|d| d.insert_temp(mode_id, locked));
    if locked {
        ui.horizontal(|ui| {
            let mut all = radius.map(|r| r[0]).unwrap_or(0.0);
            ui.spacing_mut().slider_width = (ui.available_width() - 110.0).max(60.0);
            ui.visuals_mut().selection.bg_fill = ACCENT;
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
                            // A corner set from a variable shows it, × removes it.
                            let name = bindings.get(RADIUS_KEYS[slot]).map(|b| b.name.clone()).unwrap_or_default();
                            let (rect, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
                            ui.painter().rect_stroke(rect, 8, Stroke::new(1.0, BORDER), StrokeKind::Inside);
                            ui.painter().with_clip_rect(rect.shrink(4.0)).text(rect.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, name, FontId::proportional(12.0), ACCENT_HI);
                            let x = egui::Rect::from_min_size(egui::pos2(rect.right() - 46.0, rect.top() + 4.0), vec2(20.0, 22.0));
                            ui.painter().text(x.center(), Align2::CENTER_CENTER, LUCIDE_X.to_string(), lucide(12.0), MUTED);
                            if ui.interact(x, ui.make_persistent_id((salt, "unbind", slot)), Sense::click()).on_hover_text("Remove Variable").clicked() { bindings.remove(RADIUS_KEYS[slot]); }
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
            let stroke = Stroke::new(1.5, MUTED);
            for (corner, dx, dy) in [(b.left_top(), 1.0, 1.0), (b.right_top(), -1.0, 1.0), (b.left_bottom(), 1.0, -1.0), (b.right_bottom(), -1.0, -1.0)] {
                cols[1].painter().line_segment([corner, corner + vec2(12.0 * dx, 0.0)], stroke);
                cols[1].painter().line_segment([corner, corner + vec2(0.0, 12.0 * dy)], stroke);
            }
        });
        if r != before { *radius = Some(r); }
    }
}

/// An optional number as the captures' fields: a 30-high box, empty while unset.
pub(crate) fn optional_box(ui: &mut Ui, id: impl std::hash::Hash, value: &mut Option<f32>) {
    let key = ui.make_persistent_id(("optional-box", id));
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| value.map(|v| crate::render::shaders::dart_double(v as f64)).unwrap_or_default());
    let response = ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut text).vertical_align(egui::Align::Center));
    if response.changed() {
        *value = text.trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v >= 0.0);
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
}

pub(crate) fn optional_number(ui: &mut Ui, value: &mut Option<f32>, default: f32) {
    let mut on = value.is_some();
    if ui.checkbox(&mut on, "").changed() {
        *value = on.then_some(default);
    }
    if let Some(v) = value.as_mut() {
        ui.add(egui::DragValue::new(v).range(0.0..=4000.0));
    }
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
    // An instance in a component can't show a component that shows that one (a cycle).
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
    // Sections read the kind for their ⓘ descriptions (section_info).
    ui.data_mut(|d| d.insert_temp(egui::Id::new("right_panel_kind"), n.kind.label().to_string()));
    // A ListView's panel undoes what would crash it in a Column (crate::editor::property::layout_props::list_view).
    ui.data_mut(|d| d.insert_temp(egui::Id::new("right_panel_parent"), parent_kind.map(|k| k.label().to_string()).unwrap_or_default()));
    crate::editor::theme::widgets::selector(ui, &theme.widgets, n);
    let id = n.id;
    let k = n.kind;
    // A change the panel undid because it would crash the layout (crate::widget::flex: Scrollable).
    let mut layout_undone = false;
    // _startAtEndLockedTooltip (0xd64e7c) and "Cannot enable reordering when infinite scrolling is enabled."
    let paginated = n.inspector.backend.as_ref().is_some_and(|q| q.infinite_scroll);
    let mut bindings = n.props.bindings.clone();
    macro_rules! property_row {
        ($ui:expr, $label:expr, $add:expr) => {
            crate::core::bindings::row($ui, $label, k, id, &mut bindings, &binding_choices, $add)
        };
    }
    let p = &mut n.props;

    // The Text's priority field, above Visibility (right/text/t-top.png).
    if k == Kind::Text && matches_query(&q, "Text Properties text") {
        // « Text ⚙ » and its field, as FlutterFlow (crate::editor::property::text_panel).
        crate::editor::property::text_panel::text_row(ui, id, p, &mut bindings, &binding_choices);
        if crate::editor::code::custom::decode(p.text()).is_some() {
            let var_names: Vec<_> = vars.iter().map(|(n, _)| n.clone()).collect();
            if let Some(idx) = crate::editor::code::custom::function_value_ui(ui, p.text_mut(), &sources, &var_names) { open_custom = Some(idx); }
        }
    }

    // "Active Page [Page 1]" above Visibility (crate::widget::page_view, shared with SwipeableStack).
    if matches!(k, Kind::Carousel | Kind::PageView | Kind::SwipeableStack) && matches_query(&q, "Active Page") {
        crate::widget::ui::page_view::active_page(ui, n);
    }
    let p = &mut n.props;
    section(ui, &q, "Visibility", "opacity animated hidden conditional responsive mobile tablet desktop", |ui| {
        // Conditional ⟶ Responsive ⟶ Opacity (03-column/01-panneau-haut): rows 8 under the head, 8 apart.
        ui.spacing_mut().item_spacing.y = 0.0;
        let cond_id = ui.make_persistent_id(("conditional-visibility", id));
        // On, even unset, it is kept with the widget (spec « conditional_visibility », as an import marks it): the tree
        // shows its eye (03-column/68) and it reads back.
        let _ = cond_id;
        let mut conditional = !p.visible_if.is_empty() || bindings.contains_key("visible") || p.spec.contains_key("conditional_visibility");
        if toggle_row(ui, "Conditional", &mut conditional).changed() {
            if conditional { p.spec.insert("conditional_visibility".into(), "1".into()); p.show_in_builder = true; }
            else { p.visible_if.clear(); bindings.remove("visible"); p.spec.remove("conditional_visibility"); }
        }
        if conditional {
            // On: the condition's box (« Unset » in red; a click opens Set from Variable, Type: Boolean) and « Show in
            // UI Builder », checked (03-column/67-conditional-on).
            ui.add_space(8.0);
            if let Some(condition) = bindings.get("visible").cloned() {
                let chip = crate::core::bindings::chip(ui, ("visible", id), crate::core::bindings::type_glyph(VarType::Boolean, false), &crate::core::bindings::describe(&condition), false);
                if chip.removed { bindings.remove("visible"); }
            } else {
                let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
                ui.painter().rect_stroke(rect, 8, Stroke::new(1.0, Color32::from_rgb(0x22, 0x26, 0x2B)), StrokeKind::Inside);
                ui.painter().text(rect.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, "Unset", FontId::proportional(13.0), UNSET_RED);
                response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Set from Variable: Conditional"));
                crate::editor::property::page_panel::variable_popup(ui, &response, rect.left_center(), ui.make_persistent_id(("visible_variable", id)), VarType::Boolean, "visible", &mut bindings, &binding_choices);
            }
            ui.add_space(9.0);
            let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
            ui.new_child(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::left_to_right(egui::Align::Center))).scope(|ui| {
                square_check(ui, &mut p.show_in_builder, "Show in UI Builder", MUTED);
            });
            ui.add_space(-1.0);
        }
        // Projects saved with a hidden widget keep a way back.
        if !p.visible { property_row!(ui, "Visible", |ui| { ui.checkbox(&mut p.visible, "Visible"); }); }
        ui.add_space(9.0);
        crate::export::responsive::visibility_ui(ui, &mut p.responsive_visibility, breakpoints, viewport_width);
        // Spacer has no Opacity (right/strips/spacer).
        if k != Kind::Spacer { ui.add_space(10.0); crate::editor::property::opacity::ui(ui, &mut p.opacity, &binding_choices); }
        ui.add_space(9.0);
    });
    // round13/platform: "Platform › Platform Type" (Adaptive or Android) of the adaptive widgets.
    if matches!(k, Kind::Switch | Kind::SwitchListTile | Kind::Slider) {
        section(ui, &q, "Platform", "platform type adaptive android", |ui| {
            // Platform Type and its list (73-switch/06), at the original's pixel (crate::editor::property::form_kit).
            let f = p.form_mut();
            crate::editor::property::form_kit::body(ui, crate::editor::property::form_kit::FIRST + crate::editor::property::form_kit::UNDER + crate::editor::property::form_kit::FIELD + crate::editor::property::form_kit::END_FIELD, |ui, x, w, top| {
                let ink = top + crate::editor::property::form_kit::FIRST;
                crate::editor::property::form_kit::label(ui, x, ink, "Platform Type");
                let current = usize::from(f.platform_android);
                if let Some(i) = crate::editor::property::form_kit::select(ui, crate::editor::property::form_kit::field(x, ink, w), egui::Id::new(("platform-type", id)), ["Adaptive", "Android"][current], &["Adaptive", "Android"], Some(current), 2) { f.platform_android = i == 1; }
            });
        });
    }
    let bare_layout = matches!(k, Kind::Divider | Kind::VerticalDivider | Kind::Spacer);
    if !bare_layout && matches!(parent_kind, Some(Kind::Row) | Some(Kind::Column) | Some(Kind::Flex)) && k != Kind::Spacer && matches_query(&q, "Expansion flex expanded flexible") {
        // "Expansion ⓘ  [Flex]  [fold | unfold | move]" (right/hover/exp-*, i-exp). widgets/flutterflow/23-text/01-ajout:
        // a row 32 high 10 under the previous rule and 10 above its own; the bar of 94 (#23282E, its cells 28 × 26
        // three in, the chosen one #16181B) at the content's end, the Flex box 56 wide 9 before it.
        let vertical = parent_kind != Some(Kind::Row);
        let axis = if vertical { "vertical" } else { "horizontal" };
        let saved_spacing = ui.spacing().item_spacing.y;
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add_space(11.0);
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        let title = ui.painter().text(egui::pos2(row.left(), row.center().y), Align2::LEFT_CENTER, "Expansion", FontId::new(SECTION_TITLE, crate::render::bold_family()), TEXT);
        let bar = egui::Rect::from_min_size(egui::pos2(row.right() - 94.0, row.top()), vec2(94.0, 32.0));
        ui.painter().rect_filled(bar, 8, Color32::from_rgb(0x23, 0x28, 0x2E));
        let mode = if p.flex == 0 { 0 } else if p.flexible { 1 } else { 2 };
        // Lucide fold / unfold / move, vertical in a Column and horizontal in a Row.
        let glyphs = if vertical { ['\u{e43c}', '\u{e43e}', '\u{e1c7}'] } else { ['\u{e43b}', '\u{e43d}', '\u{e1c6}'] };
        let tips = [format!("Default: don't fill the {axis} axis"), format!("Flexible: take up to the available {axis} space"), format!("Expanded: fill the {axis} space")];
        for i in 0..3 {
            let cell = egui::Rect::from_min_size(egui::pos2(bar.left() + 3.0 + 29.0 * i as f32, bar.top() + 3.0), vec2(28.0, 26.0));
            let resp = ui.interact(cell, ui.make_persistent_id(("expansion-mode", id, i)), Sense::click());
            if mode == i { ui.painter().rect_filled(cell, 6, Color32::from_rgb(0x16, 0x18, 0x1B)); }
            ui.painter().text(cell.center(), Align2::CENTER_CENTER, glyphs[i].to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if mode == i || resp.hovered() { TEXT } else { MUTED });
            if resp.on_hover_text(&tips[i]).clicked() {
                match i { 0 => { p.flex = 0; p.flexible = false; } 1 => { p.flex = p.flex.max(1); p.flexible = true; } _ => { p.flex = p.flex.max(1); p.flexible = false; } }
            }
        }
        // "Flex" stays a hint while the widget doesn't flex (its box dimmer, inert).
        let flex_box = egui::Rect::from_min_size(egui::pos2(bar.left() - 64.0, row.top()), vec2(56.0, 32.0));
        ui.painter().rect_stroke(flex_box, 8, Stroke::new(1.0, if p.flex > 0 { Color32::from_rgb(0x2E, 0x33, 0x3A) } else { Color32::from_rgb(0x1E, 0x22, 0x26) }), StrokeKind::Inside);
        let key = ui.make_persistent_id(("expansion-flex", id));
        let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| if p.flex > 1 { p.flex.to_string() } else { String::new() });
        let inner = egui::Rect::from_min_max(egui::pos2(flex_box.left() + 10.0, flex_box.top() + 1.0), egui::pos2(flex_box.right() - 4.0, flex_box.bottom() - 1.0));
        let response = ui.put(inner, egui::TextEdit::singleline(&mut text).frame(false).interactive(p.flex > 0).font(FontId::proportional(13.0)).text_color(TEXT).margin(egui::Margin::ZERO)
            .vertical_align(egui::Align::Center).hint_text(RichText::new("Flex").size(13.0).color(MUTED)));
        let response = if p.flex > 0 { response } else { response.on_hover_text("Disabled.\nOnly applicable when Expansion is set to Flexible or Expanded.") };
        if response.changed() { if let Ok(v) = text.trim().parse::<u32>() { if (1..=99).contains(&v) { p.flex = v as _; } } }
        if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
        title_info(ui, row, ui.rect_contains_pointer(row), title.width(), "If multiple widgets inside a Row/Column are Expanded, the \"Flex\" dictates the amount of space each widget takes up.\nFor example, if widget A has Flex = 1 and widget B has Flex = 2, then A will be given 1/3 of the available space, and B will be given 2/3 of it.");
        ui.add_space(10.0);
        section_rule(ui);
        ui.spacing_mut().item_spacing.y = saved_spacing;
    }
    if !bare_layout {
    section(ui, &q, "Padding", "padding spacing", |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        // A Button's padding around it is spec "outer_padding" (its `padding` is Button Padding, inside it).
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
    section(ui, &q, "Alignment", "alignment position padding & alignment", |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut value = crate::editor::property::common_props::align_self(p);
        crate::editor::property::common_props::alignment(ui, id, &mut value);
        crate::editor::property::common_props::set_align_self(p, value);
    });
    section(ui, &q, "Value Key", "testing key identifier", |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        crate::editor::property::common_props::value_key(ui, id, &mut n.inspector.testing_key);
    });
    }
    // List tiles: "Slidable Properties" follows Value Key (right/strips/listtile).
    if matches!(k, Kind::ListTile | Kind::SlidableListTile) {
        p.bindings = bindings.clone();
        crate::widget::ui::slidable_list_tile::slidable_properties(ui, &q, n);
        bindings = n.props.bindings.clone();
    }
    let p = &mut n.props;
    let k = n.kind;

    // ListView: its Empty List Widget section first (crate::widget::ui::list_view::EMPTY), once its children are generated
    // (a new list has none: widgets/flutterflow/07-listview).
    if k == Kind::ListView && n.inspector.dynamic.is_some() {
        let mut ctx = crate::widget::ui::panel::PanelCtx { kind: k, id, props: p, theme: &theme, bindings: &mut bindings, choices: &binding_choices, assets: &assets,
            custom_icons: &custom_icons, spacing_tokens: &spacing_tokens, children: &n.children, undone: false,
            media_directory: &media_directory, imported: None, testing_key: &mut n.inspector.testing_key, query: &q,
            components: &comps, paginated, index_host: index_host.as_deref(), name: &list_name, columns: None, select_parent: false, vars: &vars,
            custom_code: &sources, component_definitions: &component_definitions, component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None, flows: &n.flows };
        crate::widget::ui::panel::draw_sections(ui, &q, &crate::widget::ui::list_view::EMPTY, &mut ctx);
    }

    // TextField: Width and Min / Max Lines in an untitled group first (tf-0.png; crate::widget::ui::text_field::LEAD).
    if k == Kind::TextField {
        let mut ctx = crate::widget::ui::panel::PanelCtx { kind: k, id, props: p, theme: &theme, bindings: &mut bindings, choices: &binding_choices, assets: &assets,
            custom_icons: &custom_icons, spacing_tokens: &spacing_tokens, children: &n.children, undone: false,
            media_directory: &media_directory, imported: None, testing_key: &mut n.inspector.testing_key, query: &q,
            components: &comps, paginated, index_host: index_host.as_deref(), name: &list_name, columns: None, select_parent: false, vars: &vars,
            custom_code: &sources, component_definitions: &component_definitions, component_arguments: &mut n.inspector.component_arguments, open_custom: None, open_flow: None, flows: &n.flows };
        crate::widget::ui::panel::draw_sections(ui, &q, &crate::widget::ui::text_field::LEAD, &mut ctx);
    }
    // RichText, Markdown and Chart rows follow Value Key without a title (right/strips).
    // The audio player's sections start right after Value Key (right/live/audioplayer-0: "Audio Options").
    let title = if matches!(k, Kind::RichText | Kind::Markdown | Kind::Chart | Kind::ToggleIcon | Kind::AudioPlayer | Kind::Tooltip | Kind::Form | Kind::CreditCardForm) { format!("\0{} Properties", k.label()) } else if let Some(t) = crate::editor::property::widget_specs::title(k) { t.to_string() } else if k == Kind::DropDown && p.spec.get("option_labels").is_some_and(|v| v == "true") { "Define Options Values".to_string() } else if matches!(k, Kind::ChoiceChips | Kind::DropDown | Kind::RadioButton | Kind::CheckboxGroup) { "Define Options".to_string() } else if k == Kind::GridView { "GridView Properties".to_string() } else if k == Kind::Tooltip { "Tooltip Properties".to_string() } else if k == Kind::RatingBar { "Rating Bar Properties".to_string() } else if k == Kind::CountController { "Count Controller Properties".to_string() } else if k == Kind::CheckboxListTile { "Checkbox List Tile Properties".to_string() } else if k == Kind::SwitchListTile { "Switch List Tile Properties".to_string() } else if matches!(k, Kind::ListTile | Kind::SlidableListTile) { "Style Properties".to_string() } else if k == Kind::IconButton { "Button Default Style".to_string() } else if k == Kind::ProgressBar { "Progress Bar Properties".to_string() } else if k == Kind::Image || k == Kind::CircleImage { "Image".to_string() } else if k == Kind::Signature { "Signature".to_string() } else if k == Kind::Button { "Button Text".to_string() } else if k == Kind::TextField { "Text Field Properties".to_string() } else if k == Kind::PageView { "Page View Properties".to_string() } else if matches!(k, Kind::RichText | Kind::Markdown | Kind::Chart) { format!("\0{} Properties", k.label()) } else if k == Kind::ConditionalBuilder { "Conditional Builder Properties".to_string() } else if k == Kind::AspectRatio { "Aspect Ratio".to_string() } else if k == Kind::Timer { "Timer".to_string() } else { format!("{} Properties", k.label()) };
    // A custom widget's section holds its size and parameters (« Custom Widget Properties », 05-…-camerarecord).
    let words = if k == Kind::CustomWidget { "width height size enforce parameters callbacks text style color icon value options" } else { "text style color icon value options" };
    if !matches!(k, Kind::TabBar | Kind::PaginatedDataTable) { section(ui, &q, &title, words, |ui| match k {
        // The registry's panels (crate::widget::<kind>::SPEC.panel).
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
        | Kind::MuxBroadcast | Kind::AdBanner | Kind::ChatPage | Kind::GenUIChat | Kind::ChatPreview | Kind::ShaderWrapper | Kind::ShaderFill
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
                // A Custom Widget's code or callback flow (crate::widget::custom_widget).
                if ctx.open_custom.is_some() { open_custom = ctx.open_custom; }
                if let Some(trigger) = ctx.open_flow { open_custom_flow = Some((id, trigger)); }
            }
        }
        _ => {}
    }); }

    // The sections the registry's widgets have after their own (crate::widget::<kind>::SPEC.sections).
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
    // A PaginatedDataTable's new Number of Columns: a header and a cell per column (crate::widget::data_table).
    if let Some(count) = table_columns {
        crate::widget::data_table::resize_table_columns(n, count);
    }
    let p = &mut n.props;
    // The original has no "Dimensions" section (right/strips): sizes sit in each widget's own section as the Width |
    // Height pair. Custom widgets keep theirs under "Custom Widget" (crate::widget::custom_widget::SPEC.sections).
    let _ = editing_component;
    p.bindings = bindings;
    // The ConditionalBuilder's branches follow its conditions (crate::widget::conditional_builder).
    if k == Kind::ConditionalBuilder {
        crate::widget::conditional_builder::fit_branches(n);
    }
    // Row, Column, ListView and Text show no "Additional Properties" (captures): their
    // settings sit in their own sections.
    // Nor do Image, CircleImage, GridView and Stack (right/strips).
    if !matches!(k, Kind::Row | Kind::Column | Kind::Flex | Kind::ListView | Kind::Text | Kind::Image | Kind::CircleImage | Kind::GridView | Kind::Stack) && matches_query(&q,"Additional Properties keyboard input scroll axis overflow") {crate::editor::property::inspector::advanced_ui(ui,&q,n,&binding_choices);}
    // StaticMap, GoogleMap, AdBanner, MediaDisplay and PdfViewer have none (38-staticmap, 39-googlemap, 40-adbanner,
    // 47-mediadisplay, 49-pdfviewer: their last section ends the panel).
    let no_flutter_properties = matches!(n.kind, Kind::StaticMap | Kind::GoogleMap | Kind::AdBanner | Kind::MediaDisplay | Kind::PdfViewer | Kind::Button | Kind::IconButton | Kind::VideoPlayer | Kind::YoutubePlayer | Kind::WebView | Kind::AudioPlayer);
    if !no_flutter_properties && matches_query(&q, "Additional Flutter Properties") { crate::editor::property::inspector::additional_ui(ui, &q, n); }
    // The Button's panel ends 12 lower (28-button/06-panneau-bas: scrolled to its end, Icon Padding ends at 664).
    if n.kind == Kind::Button && q.is_empty() { ui.add_space(12.0); }
    drop(n_part);
    if let Some(source) = imported_image { if !editor.project.assets.contains(&source) { editor.project.scope().assets.push(source); } }
    if let Some(error) = image_error { editor.toast(error); }
    // The change undone: the warning with the widget that couldn't be rendered and « Layout docs », the page selected
    // (widgets/flutterflow/07-listview/05, 14).
    if layout_undone {
        editor.toast(format!("{}\n{}\n\n{} could not be rendered.", crate::studio::UNDONE_TITLE, crate::studio::UNDONE_BODY, k.label()));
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

/// Which Scaffold page element (AppBar, Drawer, End Drawer, FloatingActionButton)
/// is selected in the widget tree. The original lists them as tree children of
/// the page, not as Scaffold property sections (builder tour videos).
pub fn page_element(ctx: &egui::Context, page: u64) -> Option<String> {
    ctx.data_mut(|d| d.get_temp::<String>(egui::Id::new(("page_element", page))))
}

pub fn select_page_element(ctx: &egui::Context, page: u64, element: Option<&str>) {
    ctx.data_mut(|d| match element {
        Some(e) => d.insert_temp(egui::Id::new(("page_element", page)), e.to_string()),
        None => d.remove::<String>(egui::Id::new(("page_element", page))),
    });
}

/// The original's checkbox: a 16 px square, outlined grey, filled in the accent with a white
/// check when on, then its text (right/strips/riveanimation, lottieanimation).
pub(crate) fn square_check(ui: &mut Ui, on: &mut bool, text: &str, color: Color32) -> egui::Response {
    let font = FontId::proportional(12.5);
    let text_w = ui.painter().layout_no_wrap(text.to_string(), font.clone(), color).size().x;
    let (rect, mut response) = ui.allocate_exact_size(vec2(26.0 + text_w, 24.0), Sense::click());
    if response.clicked() { *on = !*on; response.mark_changed(); }
    let square = egui::Rect::from_center_size(egui::pos2(rect.left() + 8.0, rect.center().y), vec2(16.0, 16.0));
    let painter = ui.painter();
    if *on {
        painter.rect_filled(square, 3, ACCENT);
        painter.text(square.center(), Align2::CENTER_CENTER, '\u{e06c}', FontId::new(12.0, egui::FontFamily::Name("lucide-light".into())), Color32::WHITE);
    } else {
        painter.rect_stroke(square.shrink(0.75), 3, Stroke::new(1.5, if response.hovered() { MUTED } else { Color32::from_rgb(0x5d, 0x61, 0x6b) }), egui::StrokeKind::Inside);
    }
    painter.text(egui::pos2(rect.left() + 24.0, rect.center().y), Align2::LEFT_CENTER, text, font, color);
    response
}

pub(crate) fn lucide_text(glyph: char, size: f32) -> RichText {
    RichText::new(glyph.to_string()).font(FontId::new(size, egui::FontFamily::Name("lucide-light".into())))
}

/// Properties of a Scaffold page element selected in the widget tree. Labels are
/// App strings: Background Color, Text Color, Center Title, Back Button,
/// Elevation, Title, Icon.
pub fn page_element_props(editor: &mut Editor, ui: &mut Ui, element: &str) {
    let Some(pg) = editor.page_mut() else { return };
    match element {
        // The AppBar has the panel of a widget (crate::editor::property::app_bar).
        "FloatingActionButton" => if let Some(icon) = pg.fab.as_mut() {
            row(ui, "Icon", |ui| icon_combo(ui, "fabico", icon));
        },
        _ => {}
    }
}

/// Full-width colour field: swatch, token name and a clear (×) that restores
/// the default, as the original's Background Color field.
pub(crate) fn color_chip(ui: &mut Ui, id: impl std::hash::Hash, c: &mut ColorRef, theme: &Theme, default: ColorRef) {
    let shown = match c {
        ColorRef::Theme(n) => n.clone(),
        // Flutter's named colours read by name (right/strips: "White", "Transparent").
        ColorRef::Custom([255, 255, 255, 255]) => "White".into(),
        ColorRef::Custom([0, 0, 0, 255]) => "Black".into(),
        ColorRef::Custom([_, _, _, 0]) => "Transparent".into(),
        // Not opaque: its alpha first (widgets/flutterflow/02-container/14-box-shadow-on: « #33000000 »).
        ColorRef::Custom([r, g, b, a]) if *a != 255 => format!("#{a:02X}{r:02X}{g:02X}{b:02X}"),
        // In lower case where the original writes it so (a shader's colours: 44-shaderwrapper, 45-shaderfill).
        ColorRef::Custom(v) if ui.data(|d| d.get_temp::<bool>(egui::Id::new("color_chip_lower"))).unwrap_or(false) => format!("#{:02x}{:02x}{:02x}", v[0], v[1], v[2]),
        ColorRef::Custom(v) => format!("#{:02X}{:02X}{:02X}", v[0], v[1], v[2]),
        // An unset colour reads "Unset" with no × (captures: Icon Color, Border Color…).
        ColorRef::None => "Unset".into(),
    };
    let unset = *c == ColorRef::None;
    // A text look's colour equal to its style's own colour reads as inherited: no × (right/strips/listtile).
    let inherited = default != ColorRef::None && *c == default && ui.data(|d| d.get_temp::<bool>(egui::Id::new("color_chip_inherit"))).unwrap_or(false);
    let swatch = match c {
        ColorRef::Theme(n) => c32(theme.color(n, false)),
        ColorRef::Custom(v) => c32(*v),
        ColorRef::None => Color32::TRANSPARENT,
    };
    let popup_id = ui.make_persistent_id(("color_chip", &id));
    // The chip fills its half column (orig/07-properties/03: 159 wide), the name cut with "…".
    // A wide chip when asked (a Text gradient's colours: 05-text/36), else at most 160.
    let wide = ui.data(|d| d.get_temp::<bool>(egui::Id::new("color_chip_wide"))).unwrap_or(false);
    let (r, resp) = ui.allocate_exact_size(vec2(if wide { ui.available_width() } else { ui.available_width().min(160.0) }, 30.0), Sense::click());
    // Hovered: the accent edge and the colour's hex under it (04-appbar/11-hover-couleur: « #4B39EF »).
    ui.painter().rect(r, CornerRadius::same(8), Color32::TRANSPARENT, Stroke::new(1.0, if resp.hovered() { ACCENT } else { fullapp_ui::control::EDITOR_FIELD_BORDER }), StrokeKind::Inside);
    if !unset { panel_tip(ui, &resp, &format!("#{:02X}{:02X}{:02X}", swatch.r(), swatch.g(), swatch.b())); }
    let sw = egui::Rect::from_center_size(r.left_center() + vec2(17.0, 0.0), vec2(15.0, 15.0));
    ui.painter().rect(sw, CornerRadius::same(4), swatch, Stroke::new(1.0, BORDER), StrokeKind::Inside);
    // Without its × the name takes the room up to the edge (05-text/03: « Primary Text » whole in 132).
    let room = r.width() - 33.0 - if unset || inherited { 8.0 } else { 26.0 };
    let mut label = shown.clone();
    // The name in SemiBold (04-appbar/11-hover-couleur: « Primary »).
    let font = fullapp_ui::control::semibold(13.0);
    while label.chars().count() > 1 && ui.painter().layout_no_wrap(format!("{label}…"), font.clone(), TEXT).size().x > room { label.pop(); }
    if label != shown { label = format!("{}…", label.trim_end()); }
    ui.painter().text(r.left_center() + vec2(33.0, 0.0), Align2::LEFT_CENTER, &label, font, if unset { MUTED } else { TEXT });
    let x = egui::Rect::from_center_size(r.right_center() - vec2(15.0, 0.0), vec2(20.0, 20.0));
    if !unset && !inherited { ui.painter().text(x.center(), Align2::CENTER_CENTER, LUCIDE_X.to_string(), FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED); }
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
        if egui::color_picker::color_edit_button_srgba(ui, &mut col, egui::color_picker::Alpha::OnlyBlend).on_hover_text("Custom color").changed() {
            *c = ColorRef::Custom(col.to_srgba_unmultiplied());
        }
    });
}

#[cfg(test)]
fn page_toggle(ui: &mut Ui, label: &str, on: &mut bool) -> egui::Response {
    // Rows 40 apart, as FlutterFlow's Scaffold switches (01-userlibrary-nothing-selected.png).
    ui.horizontal(|ui| {
        ui.set_min_height(32.0);
        let width = (ui.available_width() - 34.0 - ui.spacing().item_spacing.x).max(1.0);
        let text = ui.allocate_ui_with_layout(vec2(width, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_width(width);
            ui.add(egui::Label::new(RichText::new(label).color(MUTED).size(12.5)).wrap().sense(Sense::click()))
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

    /// FlutterFlow's number fields keep digits and one `.` (7.2.41, Font Size: `1e40` → 140, `inf` / `NaN` → the value
    /// before, `1.2.3` → 1.2; shots/chasse-bugs/ff/C2); `inf` and `NaN` were infinite here.
    #[test]
    fn a_number_field_takes_what_flutterflows_takes() {
        // Typed one key at a time, each change filtered.
        let typed = |keys: &str| keys.chars().fold(String::new(), |text, c| number_text(&format!("{text}{c}")));
        assert_eq!(typed("1e40"), "140");
        assert_eq!(typed("inf"), "");
        assert_eq!(typed("NaN"), "");
        assert_eq!(typed("-1"), "-1");
        // Pasted whole.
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
            // The mode icons carry the tooltips; e257 = independent edges, e167 = all edges.
            click(&ctx, &mut app, size, "\u{e257}");
            assert_eq!(app.page().unwrap().safe_area_edges, Some(SafeAreaEdges::all(true)));
            // The edges of the frame: crate::editor::property::page_panel's tests.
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
    crate::editor::property::inspector::heading(ui, "Component Parameters", "Inputs supplied by each component instance.");
    let classes: Vec<(String, String)> = crate::editor::data::custom_classes::classes(&editor.project).into_iter().filter(|c| !c.is_enum).map(|c| (c.import, c.name)).collect();
    if let Some(root) = editor.root_mut() {
        component_parameters_editor(ui, root.id, &mut root.inspector.component_parameters, &types, &classes);
    }
    if crate::widget::child_slot::child_slots_missing(&editor.project) {
        crate::widget::child_slot::sync_child_slots(editor.project.scope());
    }
    ui.add_space(8.0);
    if ui.button("Edit Component State").clicked() { editor.right = RightTab::LocalState; }
    ui.add_space(6.0);
    if ui.button("← Back to pages").clicked() {
        editor.editing = Editing::Page(editor.project.initial_page);
        editor.selected = None;
    }
}

/// The original's component parameter editor (round13/childwidget): a card per parameter with
/// Parameter Name, Description, Type, Is List and Required; changes stay a draft until Save
/// (Discard drops them).
fn component_parameters_editor(ui: &mut Ui, component: u64, saved: &mut Vec<crate::core::model::Variable>, types: &[String], classes: &[(String, String)]) {
    use crate::core::model::{Variable, VarType};
    let draft_id = egui::Id::new(("component-parameter-draft", component));
    let mut draft: Vec<Variable> = ui.data(|d| d.get_temp(draft_id)).unwrap_or_else(|| saved.clone());
    let names: Vec<String> = draft.iter().map(|v| v.name.clone()).collect();
    let mut remove = None;
    for (i, v) in draft.iter_mut().enumerate() {
        ui.push_id(("component-parameter", i), |ui| {
            egui::Frame::new().fill(PANEL2).stroke(Stroke::new(1.0, BORDER)).corner_radius(8).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let title = if v.ty == VarType::ChildWidget { format!("Child Widget {}", i + 1) } else { format!("Parameter {}", i + 1) };
                    ui.label(RichText::new(title).font(FontId::new(13.0, crate::render::bold_family())).color(TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(lucide_text(LUCIDE_TRASH, 13.0).color(MUTED)).frame(false)).on_hover_text("Delete").clicked() { remove = Some(i); }
                    });
                });
                ui.label(RichText::new("Parameter Name").color(MUTED).size(12.5));
                ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut v.name).vertical_align(egui::Align::Center));
                ui.label(RichText::new("Description").color(MUTED).size(12.5));
                ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut v.description).vertical_align(egui::Align::Center));
                ui.label(RichText::new("Type").color(MUTED).size(12.5));
                let shown = v.ty.label().to_string();
                dropdown(ui, &shown, |ui| {
                    for ty in VarType::ALL.into_iter().chain([VarType::ChildWidget, VarType::Action]) {
                        if ui.selectable_label(v.ty == ty, ty.label()).clicked() { v.ty = ty; ui.close(); }
                    }
                });
                if matches!(v.ty, VarType::DataType | VarType::Enum) {
                    let is_enum = v.ty == VarType::Enum;
                    let options: Vec<&str> = types.iter().filter(|n| n.starts_with("enum:") == is_enum).map(|n| n.trim_start_matches("enum:")).collect();
                    ui.label(RichText::new(if is_enum { "Enum" } else { "Data Type Name" }).color(MUTED).size(12.5));
                    let current = v.data_type.clone();
                    dropdown(ui, if current.is_empty() { "Select" } else { &current }, |ui| {
                        for name in &options { if ui.selectable_label(current == *name, *name).clicked() { v.data_type = name.to_string(); ui.close(); } }
                    });
                }
                ui.horizontal(|ui| {
                    if matches!(v.ty, VarType::ChildWidget | VarType::Action) { v.is_list = false; } else { ui.checkbox(&mut v.is_list, RichText::new("Is List").color(MUTED).size(12.5)); }
                    ui.checkbox(&mut v.required, RichText::new("Required").color(MUTED).size(12.5));
                });
                // round15/action-arg.png: "Action Parameter N" cards (name, description, type, Is
                // List, Nullable) and their own "+ Add Parameter".
                if v.ty == VarType::Action {
                    let mut remove_arg = None;
                    for (j, a) in v.action_args.iter_mut().enumerate() {
                        ui.push_id(("action-arg", j), |ui| {
                            egui::Frame::new().stroke(Stroke::new(1.0, BORDER)).corner_radius(8).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("Action Parameter {}", j + 1)).font(FontId::new(12.5, crate::render::bold_family())).color(TEXT));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.add(egui::Button::new(lucide_text(LUCIDE_TRASH, 12.0).color(MUTED)).frame(false)).clicked() { remove_arg = Some(j); }
                                    });
                                });
                                ui.label(RichText::new("Parameter Name").color(MUTED).size(12.0));
                                ui.add_sized([ui.available_width(), 28.0], egui::TextEdit::singleline(&mut a.name).vertical_align(egui::Align::Center));
                                ui.label(RichText::new("Description").color(MUTED).size(12.0));
                                ui.add_sized([ui.available_width(), 28.0], egui::TextEdit::singleline(&mut a.description).vertical_align(egui::Align::Center));
                                ui.label(RichText::new("Type").color(MUTED).size(12.0));
                                let shown = a.ty.label().to_string();
                                dropdown(ui, &shown, |ui| {
                                    for ty in VarType::ALL { if ui.selectable_label(a.ty == ty, ty.label()).clicked() { a.ty = ty; ui.close(); } }
                                });
                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut a.is_list, RichText::new("Is List").color(MUTED).size(12.0));
                                    let mut nullable = !a.required;
                                    if ui.checkbox(&mut nullable, RichText::new("Nullable").color(MUTED).size(12.0)).changed() { a.required = !nullable; }
                                });
                            });
                        });
                    }
                    if let Some(j) = remove_arg { v.action_args.remove(j); }
                    if fullapp_ui::control::add_animated(ui, "Add Parameter", true).clicked() {
                        let mut a = Variable::new("", VarType::Integer, "");
                        a.required = false;
                        v.action_args.push(a);
                    }
                }
                if v.ty == VarType::CustomClass { custom_class_menus(ui, &mut v.data_type, classes); }
                if v.ty != VarType::ChildWidget && !v.required {
                    ui.label(RichText::new(if v.is_list { "Default Value (JSON list)" } else { "Default Value" }).color(MUTED).size(12.5));
                    ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut v.default).vertical_align(egui::Align::Center));
                }
                if !crate::editor::property::inspector::valid_identifier(&v.name) { ui.colored_label(YELLOW, "Enter a valid parameter name."); }
                if names.iter().filter(|n| **n == v.name).count() > 1 { ui.colored_label(YELLOW, "This parameter name is already in use."); }
            });
        });
        ui.add_space(6.0);
    }
    if let Some(i) = remove { draft.remove(i); }
    if fullapp_ui::control::add_animated(ui, "Add Parameter", true).clicked() {
        let mut v = Variable::new("", VarType::String, "");
        v.name = (1..).map(|i| format!("parameter{i}")).find(|n| !names.contains(n)).unwrap_or_default();
        draft.push(v);
    }
    let mut keep = true;
    if draft != *saved {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new("Save").color(Color32::WHITE).strong()).fill(ACCENT).min_size(vec2(70.0, 30.0))).clicked() {
                    *saved = draft.clone();
                    keep = false;
                }
                if ui.add(egui::Button::new(RichText::new("Discard").color(TEXT)).min_size(vec2(80.0, 30.0))).clicked() { keep = false; }
            });
        });
    }
    if keep && draft != *saved { ui.data_mut(|d| d.insert_temp(draft_id, draft)); } else { ui.data_mut(|d| d.remove::<Vec<Variable>>(draft_id)); }
}

/// "Source" (the custom code file defining it) and "Class" of a Custom Class value; the class name
/// is kept, its source follows from it.
pub(crate) fn custom_class_menus(ui: &mut Ui, class: &mut String, classes: &[(String, String)]) {
    let source_id = ui.make_persistent_id("custom-class-source");
    let current_source = classes.iter().find(|(_, name)| name == class).map(|(s, _)| s.clone());
    let mut source: Option<String> = ui.data(|d| d.get_temp(source_id)).or(current_source);
    let mut sources: Vec<&String> = classes.iter().map(|(s, _)| s).collect();
    sources.dedup();
    let file = |s: &str| s.rsplit('/').next().unwrap_or(s).to_string();
    ui.label(RichText::new("Source").color(MUTED).size(12.5));
    let shown = source.as_deref().map(file).unwrap_or_else(|| "Select".into());
    dropdown(ui, &shown, |ui| {
        if sources.is_empty() { ui.label(RichText::new("No custom classes in this project's code").color(MUTED)); }
        for s in &sources { if ui.selectable_label(source.as_deref() == Some(s.as_str()), file(s)).clicked() { source = Some((*s).clone()); ui.close(); } }
    });
    ui.data_mut(|d| if let Some(s) = &source { d.insert_temp(source_id, s.clone()); });
    ui.label(RichText::new("Class").color(MUTED).size(12.5));
    let shown_class = if class.is_empty() { "Select".to_string() } else { class.clone() };
    dropdown(ui, &shown_class, |ui| {
        for (s, name) in classes {
            if source.as_deref().is_some_and(|src| src != s) { continue; }
            if ui.selectable_label(class == name, name.as_str()).clicked() { *class = name.clone(); ui.close(); }
        }
    });
}

/// An on/off switch styled like the original's.
pub fn toggle(ui: &mut Ui, on: &mut bool) -> egui::Response {
    toggle_with_color(ui, on, ACCENT)
}

pub fn toggle_with_color(ui: &mut Ui, on: &mut bool, on_color: Color32) -> egui::Response {
    fullapp_ui::toggle_with_color(ui, on, on_color)
}

// ---------------------------------------------------------------- actions

fn action_editor(ui: &mut Ui, a: &mut Action, pages: &[(u64, String)], vars: &[(String, VarType)], salt: (u64, usize, usize)) {
    match a {
        Action::NavigateTo { page } => {
            let cur = pages.iter().find(|p| p.0 == *page).map(|p| p.1.clone()).unwrap_or("Choose a page…".into());
            egui::ComboBox::from_id_salt(("nav", salt)).selected_text(cur).show_ui(ui, |ui| {
                for (id, name) in pages {
                    ui.selectable_value(page, *id, name);
                }
            });
        }
        Action::NavigateBack | Action::ToggleDarkMode => {}
        Action::ShowSnackBar { message, millis } => {
            ui.add(egui::TextEdit::singleline(message).hint_text("Message"));
            ui.add(egui::DragValue::new(millis).range(500..=20000).suffix(" ms"));
        }
        Action::UpdateAppState { variable, op, value, index } => {
            egui::ComboBox::from_id_salt(("var", salt)).selected_text(if variable.is_empty() { "Choose a field…" } else { variable.as_str() }).show_ui(ui, |ui| {
                for (v, _) in vars {
                    ui.selectable_value(variable, v.clone(), v);
                }
            });
            egui::ComboBox::from_id_salt(("op", salt)).selected_text(op.label()).show_ui(ui, |ui| {
                for o in StateOp::ALL {
                    ui.selectable_value(op, o, o.label());
                }
            });
            if op.needs_value() {
                ui.add(egui::TextEdit::singleline(value).hint_text("Value"));
            }
            if op.needs_index() {
                ui.add(egui::TextEdit::singleline(index).hint_text("Index"));
            }
        }
        Action::LaunchUrl { url } => {
            ui.add(egui::TextEdit::singleline(url).hint_text("https://"));
        }
        Action::Wait { millis } => {
            ui.add(egui::DragValue::new(millis).range(0..=60000).suffix(" ms"));
        }
        Action::CopyToClipboard { text } => {
            ui.add(egui::TextEdit::singleline(text).hint_text("Text to copy"));
        }
        Action::ShowAlertDialog { title, message } => {
            ui.add(egui::TextEdit::singleline(title).hint_text("Title"));
            ui.add(egui::TextEdit::singleline(message).hint_text("Message"));
        }
        _ => {}
    }
}

fn action_list(ui: &mut Ui, list: &mut Vec<Action>, pages: &[(u64, String)], vars: &[(String, VarType)], salt: (u64, usize)) {
    let mut del = None;
    let mut up = None;
    let n = list.len();
    for (i, a) in list.iter_mut().enumerate() {
        egui::Frame::new().fill(PANEL2).stroke(Stroke::new(1.0, BORDER)).corner_radius(8).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{}", i + 1)).color(MUTED));
                ui.label(RichText::new(a.title()).strong().color(Color32::from_rgb(0x3C, 0xD6, 0xC0)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").clicked() {
                        del = Some(i);
                    }
                    if i > 0 && ui.small_button("⏶").clicked() {
                        up = Some(i);
                    }
                });
            });
            action_editor(ui, a, pages, vars, (salt.0, salt.1, i));
        });
        if i + 1 < n {
            ui.vertical_centered(|ui| ui.label(RichText::new("↓").color(MUTED)));
        }
    }
    if let Some(i) = del {
        list.remove(i);
    }
    if let Some(i) = up {
        list.swap(i, i - 1);
    }
    ui.menu_button(RichText::new("+ Add Action").color(ACCENT_HI), |ui| {
        for t in Action::templates() {
            if ui.button(t.title()).clicked() {
                list.push(t);
                ui.close();
            }
        }
    });
}

fn flow_card(ui: &mut Ui, title: &str, list: &[Action], project: &Project) -> bool {
    let mut open = false;
    egui::Frame::new().fill(PANEL2).stroke(Stroke::new(1.0, BORDER)).corner_radius(10).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(title).strong());
            ui.label(RichText::new(format!("{}", list.len())).color(MUTED));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(if list.is_empty() { "+ Add Action" } else { "Open" }).clicked() {
                    open = true;
                }
            });
        });
        for (i, a) in list.iter().enumerate().take(6) {
            let s = crate::action::summary(a, project);
            ui.label(RichText::new(format!("{}. {}  {}", i + 1, a.title(), s)).size(12.0).color(Color32::from_rgb(0x3C, 0xD6, 0xC0)));
        }
        if list.len() > 6 {
            ui.label(RichText::new(format!("… {} more", list.len() - 6)).size(12.0).color(MUTED));
        }
    });
    ui.add_space(4.0);
    open
}

/// round19/action-blocks-tab.png: "Scope" (App Level), the blocks, or the empty state.
pub(crate) fn action_blocks_view(editor: &mut Editor, ui: &mut Ui) {
    use crate::action::{FlowEditor, FlowTarget};
    let dialog_id = egui::Id::new("new_action_block_dialog");
    // Scope: App Level ✓ / Page Level (orig/04-actions/09-scope-menu).
    let scope_id = egui::Id::new("action_block_scope_page");
    let mut page_level = ui.data(|d| d.get_temp::<bool>(scope_id)).unwrap_or(false);
    // 02-onglets-page/05 and 07: « Scope » over its box, its list App Level / Page Level.
    ui.label(RichText::new("Scope").color(MUTED).size(13.0));
    ui.add_space(6.0);
    let (scope_box, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    let list_id = egui::Id::new("action_block_scope_list");
    crate::editor::property::text_panel::select(ui, scope_box, list_id, crate::editor::property::text_panel::DARK, if page_level { "Page Level" } else { "App Level" });
    if let Some(i) = crate::editor::property::text_panel::list(ui, list_id, scope_box, scope_box.width(), &["App Level".to_string(), "Page Level".to_string()], Some(usize::from(page_level)), 2) { page_level = i == 1; }
    ui.data_mut(|d| d.insert_temp(scope_id, page_level));
    // Page Level: the blocks of the page or component being edited (an imported component keeps its own).
    let page = if page_level { Some(match editor.editing { Editing::Page(id) | Editing::Component(id) => id }) } else { None };
    ui.add_space(11.0);
    ui.label(RichText::new("Action Blocks").color(MUTED).size(13.0));
    ui.add_space(6.0);
    let mut open = None;
    let blocks: Vec<&crate::core::model::ActionBlock> = editor.project.action_blocks.iter().filter(|b| b.page == page).collect();
    if blocks.is_empty() {
        // The original's picture: a block with a cart, joined to a list of steps.
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 166.0), Sense::hover());
        let p = ui.painter();
        let top = egui::Rect::from_min_size(egui::pos2(rect.center().x - 85.0, rect.top() + 4.0), vec2(170.0, 36.0));
        p.rect(top, 6, Color32::from_rgb(0x20, 0x1C, 0x4A), Stroke::new(1.5, ACCENT), StrokeKind::Inside);
        p.text(top.left_center() + vec2(22.0, 0.0), Align2::CENTER_CENTER, "\u{e15c}", FontId::new(17.0, egui::FontFamily::Name("lucide-light".into())), TEXT);
        p.rect_filled(egui::Rect::from_min_size(top.left_center() + vec2(42.0, -6.0), vec2(74.0, 12.0)), 6, TEXT);
        let list = egui::Rect::from_min_size(egui::pos2(rect.center().x - 22.0, top.bottom() + 10.0), vec2(112.0, 90.0));
        p.rect(list, 6, Color32::from_rgb(0x2A, 0x2D, 0x33), Stroke::new(1.0, BORDER), StrokeKind::Inside);
        let badge = egui::Rect::from_min_size(list.left_top() + vec2(6.0, 6.0), vec2(22.0, 22.0));
        p.rect(badge, 4, Color32::from_rgb(0x1E, 0x3A, 0x34), Stroke::new(1.0, Color32::from_rgb(0x3C, 0x8C, 0x7A)), StrokeKind::Inside);
        p.text(badge.center(), Align2::CENTER_CENTER, "\u{e906}", FontId::new(12.0, egui::FontFamily::Name("flutterflow-icons".into())), TEXT);
        for i in 0..4 { p.rect_filled(egui::Rect::from_min_size(list.left_top() + vec2(36.0, 8.0 + i as f32 * 20.0), vec2(68.0, 11.0)), 5, Color32::from_rgb(0x46, 0x4A, 0x52)); }
        let x = top.left() + 6.0;
        p.line_segment([egui::pos2(x, top.bottom()), egui::pos2(x, list.top() + 52.0)], Stroke::new(2.0, ACCENT));
        p.line_segment([egui::pos2(x, list.top() + 52.0), egui::pos2(list.left(), list.top() + 52.0)], Stroke::new(2.0, ACCENT));
        p.circle_filled(egui::pos2(list.left(), list.top() + 52.0), 4.0, ACCENT);
        ui.vertical_centered(|ui| {
            ui.add_space(4.0);
            ui.label(RichText::new("No Action Blocks").font(FontId::new(13.5, crate::render::bold_family())).color(TEXT));
            // 02-onglets-page/05: the note 21 under the title, on 14-high lines; the button 33 under it.
            ui.add_space(6.0);
            ui.label(RichText::new("Create action blocks to easily use\nacross your application.").color(MUTED).size(12.0).line_height(Some(14.0)));
        });
    } else {
        for b in blocks {
            let r = ui.add(egui::Button::new(RichText::new(&b.name).color(TEXT)).min_size(vec2(ui.available_width(), 30.0)));
            let r = if b.description.is_empty() { r } else { r.on_hover_text(&b.description) };
            if r.clicked() { open = Some(b.id); }
        }
    }
    ui.add_space(24.0);
    if crate::editor::property::page_tabs::accent(ui, "create-action-block", Some(('\u{e13d}', "lucide-light")), "Create Action Block").clicked() {
        ui.data_mut(|d| d.insert_temp(dialog_id, (true, String::new(), String::new())));
    }
    // "New action block": Action block name, Description (optional), Cancel, Create.
    let (shown, mut name, mut description) = ui.data(|d| d.get_temp::<(bool, String, String)>(dialog_id)).unwrap_or_default();
    if shown {
        let mut keep = true;
        egui::Modal::new(egui::Id::new("new_action_block_modal")).show(ui.ctx(), |ui| {
            ui.set_width(350.0);
            ui.label(RichText::new("New action block").strong().color(TEXT).size(14.0));
            ui.add_space(8.0);
            let r = ui.add(egui::TextEdit::singleline(&mut name).hint_text("Action block name").desired_width(f32::INFINITY));
            let focused_once = egui::Id::new("new_action_block_focused");
            if !ui.data(|d| d.get_temp::<bool>(focused_once).unwrap_or(false)) {
                r.request_focus();
                ui.data_mut(|d| d.insert_temp(focused_once, true));
            }
            ui.add_space(6.0);
            ui.add(egui::TextEdit::multiline(&mut description).hint_text("Description (optional)").desired_rows(3).desired_width(f32::INFINITY));
            ui.add_space(10.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let ready = !name.trim().is_empty();
                if ui.add_enabled(ready, egui::Button::new(RichText::new("Create").color(Color32::WHITE)).fill(ACCENT)).clicked() {
                    let base = crate::action::ident(name.trim());
                    let mut unique = base.clone();
                    let mut n = 1;
                    while editor.project.action_blocks.iter().any(|b| b.name == unique) { n += 1; unique = format!("{base}{n}"); }
                    let id = crate::core::model::new_id();
                    editor.project.scope().action_blocks.push(crate::core::model::ActionBlock { id, name: unique, description: description.trim().to_string(), page, ..Default::default() });
                    open = Some(id);
                    keep = false;
                }
                if ui.button("Cancel").clicked() { keep = false; }
            });
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) { keep = false; }
        });
        ui.data_mut(|d| if keep { d.insert_temp(dialog_id, (true, name, description)); } else { d.remove::<(bool, String, String)>(dialog_id); d.remove::<bool>(egui::Id::new("new_action_block_focused")); });
    }
    if let Some(id) = open {
        editor.flow_editor = Some(FlowEditor::new(FlowTarget::Block(id), Trigger::OnTap));
    }
}

/// A dark two-segment switch filling the width (right/tabs: Actions | Action Blocks, On Page Load |
/// On Action Trigger); the chosen segment is darker with bold text.
pub(crate) fn seg_two(ui: &mut Ui, labels: [(Option<(char, &str)>, &str); 2], selected: usize) -> usize {
    let labels = labels.map(|(icon, label)| (icon.map(|(glyph, family)| (glyph, egui::FontFamily::Name(family.into()))), label));
    fullapp_ui::segmented(ui, ("seg-two", labels[0].1, labels[1].1), &labels, selected)
}

/// An accent button filling the width with an optional glyph (right/tabs: "+ Add Action", "Add Query").
pub(crate) fn accent_wide(ui: &mut Ui, glyph: Option<(char, &str)>, label: &str) -> egui::Response {
    fullapp_ui::accent_button(ui, glyph.map(|(g, family)| (g, egui::FontFamily::Name(family.into()))), label)
}

fn actions(editor: &mut Editor, ui: &mut Ui) {
    use crate::action::{FlowEditor, FlowTarget};
    // round19/action-blocks-tab.png: "Actions | Action Blocks" at the top of the tab.
    let switch_id = egui::Id::new("actions_tab_blocks");
    let blocks = ui.data(|d| d.get_temp::<bool>(switch_id)).unwrap_or(false);
    // FlutterFlow 7.2.44's spacing (02-onglets-page/01): the bar 31 high, the card 18 under it, the button 13 under it.
    ui.spacing_mut().item_spacing.y = 0.0;
    // A widget's tab starts 4 lower than the page's (05-text/41: the bar at 169, 13 under the tabs).
    if editor.selected.is_some() { ui.add_space(4.0); }
    let blocks = crate::editor::property::page_tabs::seg(ui, "actions-blocks", [(Some(('\u{e906}', "flutterflow-icons")), "Actions"), (Some(('\u{e914}', "flutterflow-icons")), "Action Blocks")], usize::from(blocks)) == 1;
    ui.data_mut(|d| d.insert_temp(switch_id, blocks));
    ui.add_space(18.0);
    if blocks {
        action_blocks_view(editor, ui);
        return;
    }
    // "Open Action Flow Editor / Multiple actions, conditions, and loops ↗", then "+ Add Action".
    let open_card = |ui: &mut Ui| -> bool {
        let r = egui::Frame::new().stroke(Stroke::new(1.0, BORDER)).corner_radius(10).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Open Action Flow Editor").font(FontId::new(13.0, crate::render::bold_family())).color(TEXT));
            ui.label(RichText::new("Multiple actions, conditions, and loops").color(MUTED).size(12.0));
        }).response;
        ui.painter().text(r.rect.right_top() + vec2(-14.0, 16.0), Align2::CENTER_CENTER, '\u{e0e7}'.to_string(), FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        ui.interact(r.rect, ui.id().with("open-action-flow"), Sense::click()).on_hover_text("Open Action Flow Editor").clicked()
    };
    let project = editor.project.clone();
    if editor.selected.is_none() {
        let Some(pg) = editor.page() else {
            ui.label(RichText::new("Select a widget to give it actions.").color(MUTED));
            return;
        };
        // The page's triggers (orig/04-actions/91): On Page Load and On Dispose are part of this version.
        let pid = pg.id;
        // On Shortcut Press: kept on the body's root, around which its code goes (crate::action::shortcuts).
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
        if triggers.is_empty(){ui.label(RichText::new("This widget has no action triggers.").color(MUTED));return;}
        let triggers: Vec<(Trigger, &'static str, bool)> = triggers.into_iter().map(|t| (t, t.label(), true)).collect();
        if let Some(trigger) = crate::action::define_action_panel(editor, ui, FlowTarget::Widget(n.id), &triggers) { editor.flow_editor = Some(FlowEditor::new(FlowTarget::Widget(n.id), trigger)); }
        if let Some(node) = editor.find_widget_mut(n.id).as_deref_mut() { crate::action::shortcuts::editor(ui, node); }
    }
}

fn code_snippet(dialogs: &mut Dialogs, editor: &mut Editor, ui: &mut Ui) {
    let text = editor.generated_screen();
    ui.horizontal(|ui| {
        ui.label(RichText::new("Generated code for this screen").color(MUTED).size(12.0));
        if ui.small_button("Copy").clicked() {
            ui.ctx().copy_text(text.to_string());
        }
        if ui.small_button("Open").clicked() {
            dialogs.code_open = true;
        }
    });
    egui::ScrollArea::both().max_height(520.0).show(ui, |ui| {
        ui.add(egui::Label::new(RichText::new(text.as_str()).monospace().size(11.0).color(TEXT)).extend());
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
pub mod inspector_export;
pub mod layout_props;
pub mod opacity;
pub mod page_panel;
pub mod page_tabs;
pub mod text_panel;
pub mod widget_specs;
