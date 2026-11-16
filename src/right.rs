//! Right side: page settings and the properties, actions and animations of the selected widget.

use crate::app::*;
use crate::left::icon_combo;
use crate::model::*;
use crate::render::c32;
use egui::{vec2, Align2, Color32, CornerRadius, FontId, RichText, Sense, Stroke, StrokeKind, Ui};

pub fn panel(app: &mut FlowApp, ui: &mut Ui) {
    // The icon picker's Custom tab: "Add icons" opens the Theme panel's custom icons.
    if ui.ctx().data_mut(|d| d.remove_temp::<bool>(egui::Id::new(crate::icon_picker::OPEN_CUSTOM_ICONS))).unwrap_or(false) {
        app.left = LeftTab::Theme;
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("theme-open-custom-icons"), true));
    }
    let target_id = app.selected.or_else(|| app.root().map(|node| node.id));
    // The head (name, tabs, search) stays put and only the properties scroll under it, as the
    // original (right/live/*: the head is the same on every scrolled capture).
    let scroll_id = ("object_inspector_scroll", target_id, app.right as u8);
    {
        let page_id = match app.editing { Editing::Page(id) => Some(id), _ => None };
        if let Some(id) = page_id.filter(|_| app.selected.is_some()) { select_page_element(ui.ctx(), id, None); }
        let element = page_id.and_then(|id| page_element(ui.ctx(), id)).filter(|e| app.page().is_some_and(|pg| match e.as_str() {
            "AppBar" => pg.app_bar.is_some(), "Drawer" => pg.drawer, "End Drawer" => pg.end_drawer,
            "FloatingActionButton" => pg.fab.is_some(), _ => false }));
        if let Some(element) = element {
            egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                if let Some(icon) = crate::widget_icons::page_element(&element) {
                    let mut title = icon.text(&element, 14.0, TEXT);
                    if let Some(label) = title.sections.last_mut() { label.format.font_id.family = egui::FontFamily::Name("bold".into()); }
                    ui.label(title);
                } else {
                    ui.label(RichText::new(&element).strong().size(14.0).color(TEXT));
                }
                ui.add_space(8.0);
                egui::ScrollArea::vertical().id_salt(scroll_id).auto_shrink([false, false]).show(ui, |ui| page_element_props(app, ui, &element));
            });
            return;
        }
        if page_id.is_some() && app.selected.is_none() {
            page_header(app, ui);
        }
        egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(12).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Fields in this panel: its own colour with a thin edge (i-0.png).
            let v = ui.visuals_mut();
            v.extreme_bg_color = Color32::from_rgb(0x16, 0x19, 0x1D);
            v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x33, 0x3C, 0x43));
            v.widgets.inactive.corner_radius = CornerRadius::same(8);
            v.widgets.hovered.corner_radius = CornerRadius::same(8);
            v.widgets.active.corner_radius = CornerRadius::same(8);
            if app.selected.and_then(|id| app.root().and_then(|r| r.find(id))).is_none() {
                app.selected = None;
            }
            title_block(app, ui);
            ui.add_space(5.0);
            tabs(app, ui);
            if app.right == RightTab::Properties {
                ui.add_space(2.0);
                crate::left::search_box(ui, &mut app.prop_query, "Search properties...");
            }
            ui.add_space(6.0);
            let mut scroll = egui::ScrollArea::vertical().id_salt(scroll_id).auto_shrink([false, false]);
            // Audit states scrolled like the original's captures (orig/07-properties).
            if let Some(offset) = ui.data(|d| d.get_temp::<f32>(egui::Id::new("audit_right_scroll"))) { scroll = scroll.vertical_scroll_offset(offset); }
            scroll.show(ui, |ui| {
            match app.right {
                RightTab::Properties => {
                    if app.selected.is_some() {
                        widget_props(app, ui);
                    } else if matches!(app.editing, Editing::Page(_)) {
                        page_props(app, ui);
                    } else {
                        component_props(app, ui);
                    }
                }
                RightTab::Actions => actions(app, ui),
                RightTab::BackendQuery => crate::inspector::backend_panel(app, ui),
                RightTab::DynamicChildren => crate::inspector::dynamic_panel(app, ui),
                RightTab::Animations => crate::inspector::animations_panel(app, ui),
                RightTab::LocalState => crate::inspector::local_state_panel(app, ui),
                RightTab::Documentation => crate::inspector::documentation_panel(app, ui),
                RightTab::Code => code_snippet(app, ui),
            }
            });
        });
    }
}

fn page_header(app: &mut FlowApp, ui: &mut Ui) {
    let Some(page) = app.page().cloned() else { return };
    // One shared card holding the three rows, each with its value and pencil
    // (builder tour videos, evidence/original-capture20261112).
    let row = |ui: &mut Ui, title: &str, value: &str| -> bool {
        // 41 px rows (right/pagetabs: Page Parameters, Route Settings, Page Imports at 58 / 100 / 141).
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 41.0), Sense::click());
        if resp.hovered() { ui.painter().rect_filled(r.shrink(2.0), CornerRadius::same(8), PANEL2); }
        ui.painter().text(r.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, title, FontId::new(13.5, crate::render::bold_family()), TEXT);
        ui.painter().text(r.right_center() - vec2(38.0, 0.0), Align2::RIGHT_CENTER, value, FontId::proportional(12.5), MUTED);
        ui.painter().text(r.right_center() - vec2(18.0, 0.0), Align2::CENTER_CENTER, LUCIDE_PENCIL.to_string(),
            FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        resp.clicked()
    };
    let id = ui.make_persistent_id("page_hdr_open");
    let mut open: u8 = ui.data(|d| d.get_temp(id).unwrap_or(0));
    // A lighter card 6 px in from the panel's edges; the Scaffold card below covers its rounded
    // foot, starting right under Page Imports (orig/05-backend/17: 46, rows 41 apart, Scaffold 169).
    let card_frame = egui::Frame::new().fill(Color32::from_rgb(0x23, 0x28, 0x2E)).corner_radius(12)
        .inner_margin(egui::Margin { left: 0, right: 0, top: 0, bottom: 14 }).outer_margin(egui::Margin { left: 6, right: 6, top: 0, bottom: 0 });
    let mut clicked = [false; 3];
    card_frame.show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        clicked = [row(ui, "Page Parameters", ""), row(ui, "Route Settings", &page.route), row(ui, "Page Imports", "")];
    });
    if open == 0 && !clicked.iter().any(|c| *c) { ui.add_space(-14.0 - ui.spacing().item_spacing.y); } else { ui.add_space(4.0); }
    if clicked[0] {
        open = if open == 1 { 0 } else { 1 };
    }
    if open == 1 {
        let mut types = crate::values::type_names(&app.project);
        types.extend(crate::custom_classes::classes(&app.project).into_iter().filter(|c| !c.is_enum).map(|c| format!("class:{}", c.name)));
        card(ui, |ui| {
            if let Some(pg) = app.page_mut() {
                crate::inspector::variables_ui(ui,&mut pg.params,&types,"parameter");
            }
        });
    }
    if clicked[1] {
        open = if open == 2 { 0 } else { 2 };
    }
    if open == 2 {
        card(ui, |ui| {
            let route_id = egui::Id::new(("page_route", page.id));
            let mut route = String::new();
            let mut commit = false;
            ui.horizontal(|ui| {
                ui.label("Route");
                (route, commit) = document_draft(ui, route_id, &page.route, ui.available_width(), true);
            });
            let error = if !route.starts_with('/') || route.chars().any(char::is_whitespace) {
                Some("Start the route with / and omit spaces.")
            } else if app.project.pages.iter().any(|p| p.id != page.id && p.route == route) {
                Some("Another page already uses this route.")
            } else { None };
            if let Some(error) = error { ui.colored_label(RED, error); }
            else if commit && route != page.route {
                if let Some(pg) = app.page_mut() { pg.route = route.clone(); }
                ui.data_mut(|d| d.insert_temp(route_id.with("draft"), (route.clone(), route)));
            }
            let initial = app.project.initial_page == page.id;
            if !initial && ui.button("⌂ Make this the initial page").clicked() {
                app.project.initial_page = page.id;
            } else if initial {
                ui.label(RichText::new("⌂ This is the page the app opens on.").color(MUTED));
            }
        });
    }
    if clicked[2] {
        open = if open == 3 { 0 } else { 3 };
    }
    if open == 3 {
        card(ui, |ui| {
            ui.label(RichText::new("import 'package:flutter/material.dart';\nimport '/flutter_flow/flutter_flow_theme.dart';").monospace().size(11.0).color(MUTED));
        });
    }
    ui.data_mut(|d| d.insert_temp(id, open));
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

/// The bordered 32-high name field of the panel's head (fill #111215, edge #262C32).
fn name_field<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui, f32) -> R) -> R {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
    ui.painter().rect(rect, 8, Color32::from_rgb(0x11, 0x12, 0x15), Stroke::new(1.0, Color32::from_rgb(0x26, 0x2C, 0x32)), StrokeKind::Inside);
    let inner = rect.shrink2(vec2(10.0, 0.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    add(&mut child, inner.width())
}

/// A 38-wide head button with a Lucide glyph and its tooltip (title, then the longer hint).
fn head_button(ui: &mut Ui, glyph: char, title: &str, hint: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(if hint.is_empty() { 34.0 } else { 38.0 }, 32.0), Sense::click());
    let on = response.hovered() && ui.is_enabled();
    ui.painter().text(rect.center() + vec2(if hint.is_empty() { 4.0 } else { 6.0 }, 0.0), Align2::CENTER_CENTER, glyph.to_string(),
        FontId::new(16.0, egui::FontFamily::Name("lucide-light".into())), if !ui.is_enabled() { MUTED.gamma_multiply(0.5) } else if on { TEXT } else { MUTED });
    response.on_hover_ui(|ui| {
        ui.label(RichText::new(title).strong());
        if !hint.is_empty() { ui.label(RichText::new(hint).size(12.0).color(MUTED)); }
    })
}

fn title_block(app: &mut FlowApp, ui: &mut Ui) {
    let (glyph, kind) = match app.selected_node() {
        Some(n) => (n.kind.icon(), n.kind.label().to_string()),
        None => match app.editing {
            Editing::Page(_) => (crate::widget_icons::SCAFFOLD, "Scaffold".to_string()),
            Editing::Component(_) => (crate::widget_icons::COMPONENT, "Component".to_string()),
        },
    };
    let mut title = glyph.text(&kind, 14.0, TEXT);
    if let Some(label) = title.sections.last_mut() {
        label.format.font_id.family = egui::FontFamily::Name("bold".into());
    }
    ui.label(title);
    ui.add_space(1.0);
    let mut name_error = None;
    crate::settings_ui::row(ui, 32.0, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if app.selected.is_some() {
            // [name] gem · layout-template · swatch-book, 38 apart (i-0.png); two buttons on widgets
            // without theme widgets, none on Divider, Spacer, VerticalDivider (head_buttons.json).
            let kind = app.selected_node().map(|n| n.kind);
            let bare = matches!(kind, Some(Kind::Divider | Kind::Spacer | Kind::VerticalDivider));
            let themed = kind.is_some_and(crate::theme_widgets::supports);
            let buttons = if bare { 0.0 } else if themed { 3.0 } else { 2.0 };
            let w = (ui.available_width() - buttons * 38.0).max(80.0);
            let mut name = app.selected_node().map(|n| n.display_name()).unwrap_or_default();
            let r = name_field(ui, w, |ui, w| ui.add(egui::TextEdit::singleline(&mut name).frame(false).desired_width(w)));
            if r.changed() {
                if let Some(n) = app.selected_node_mut() {
                    n.name = if name == n.kind.label() { String::new() } else { name };
                }
            }
            if !bare && head_button(ui, '\u{e242}', "Convert to Component", "Convert to reusable custom component.").clicked() {
                app.convert_to_component();
            }
            if !bare && head_button(ui, '\u{e207}', "Save as Template", "Save this widget block as a template that you can reuse across projects.").clicked() {
                if let Some(node) = app.selected_node().cloned() {
                    match crate::marketplace::save(&app.project, crate::marketplace::ItemKind::Element, &node.display_name(), "", crate::marketplace::Content::Node(node.clone())) {
                        Ok(name) => app.toast(format!("Saved template {name}")),
                        Err(error) => app.toast(error),
                    }
                }
            }
            if themed && !bare
                && head_button(ui, '\u{e59f}', "Save As Theme Widget", "Save this widget as a theme widget that you can reuse across projects.").clicked() {
                app.save_selected_as_theme_widget();
            }
        } else {
            let w = (ui.available_width() - 2.0 * 34.0).max(80.0);
            let target = app.editing;
            let (page, id) = match target { Editing::Page(id) => (true, id), Editing::Component(id) => (false, id) };
            let current = app.editing_name();
            let field = egui::Id::new(("document_name", page, id));
            let (name, commit) = name_field(ui, w, |ui, w| document_draft(ui, field, &current, w, false));
            name_error = crate::document_names::rename_error(&app.project, &name, target);
            if commit && name != current && name_error.is_none() {
                match target {
                    Editing::Page(id) => if let Some(pg) = app.project.pages.iter_mut().find(|p| p.id == id) {
                        if pg.route == route_for(&pg.name) { pg.route = route_for(&name); }
                        pg.name = name.clone();
                    },
                    Editing::Component(id) => if let Some(c) = app.project.components.iter_mut().find(|c| c.id == id) { c.name = name.clone(); },
                }
                ui.data_mut(|d| d.insert_temp(field.with("draft"), (name.clone(), name)));
            }
            match app.editing {
                Editing::Page(id) => {
                    let pages = app.project.pages.len();
                    if head_button(ui, LUCIDE_COPY, "Duplicate page", "").clicked() {
                        app.duplicate_page(id);
                    }
                    if ui.add_enabled_ui(pages > 1, |ui| head_button(ui, LUCIDE_TRASH, "Delete page", "")).inner.clicked() {
                        app.delete_page(id);
                    }
                }
                Editing::Component(_) => {}
            }
        }
    });
    if let Some(error) = name_error { ui.colored_label(RED, error); }
    if app.selected.is_none() {
        if let Some(pg) = app.page_mut() {
            ui.add_space(4.0);
            ui.add(egui::TextEdit::singleline(&mut pg.description).hint_text("Describe your page here...").desired_width(f32::INFINITY).min_size(vec2(0.0, 32.0)).vertical_align(egui::Align::Center));
        } else if let Editing::Component(id) = app.editing {
            // The component's description (component/comp-0.png).
            if let Some(c) = app.project.components.iter_mut().find(|c| c.id == id) {
                ui.add_space(4.0);
                ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut c.root.inspector.description).hint_text("Describe your component here...").vertical_align(egui::Align::Center));
            }
        }
    }
}

fn tabs(app: &mut FlowApp, ui: &mut Ui) {
    let items = crate::inspector::tabs(app);
    if app.right != RightTab::Code && !items.iter().any(|(tab, _, _)| *tab == app.right) {
        app.right = RightTab::Properties;
    }
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 32.0), Sense::hover());
    ui.painter().rect(r, CornerRadius::same(8), Color32::from_rgb(0x1C, 0x20, 0x26), Stroke::new(1.0, Color32::from_rgb(0x26, 0x2C, 0x32)), StrokeKind::Inside);
    let tw = w / items.len() as f32;
    for (i, (tab, g, tip)) in items.iter().enumerate() {
        let tr = egui::Rect::from_min_size(r.min + vec2(tw * i as f32, 0.0), vec2(tw, r.height())).shrink(3.0);
        let resp = ui.interact(tr, ui.id().with(("rtab", i)), Sense::click());
        let on = app.right == *tab;
        if on {
            ui.painter().rect(tr, CornerRadius::same(6), Color32::from_rgb(0x11, 0x12, 0x15), Stroke::new(1.0, Color32::from_rgb(0x22, 0x27, 0x2D)), StrokeKind::Inside);
        }
        let family = match tab { RightTab::Animations => "lucide-light", RightTab::DynamicChildren => "material", _ => "flutterflow-icons" };
        ui.painter().text(tr.center(), Align2::CENTER_CENTER, *g, FontId::new(if *tab == RightTab::Animations { 16.0 } else { 18.0 }, egui::FontFamily::Name(family.into())), if on { Color32::WHITE } else { MUTED });
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, *tip));
        if resp.on_hover_text(*tip).clicked() {
            app.right = *tab;
        }
    }
}

// ---------------------------------------------------------------- property helpers

fn matches_query(q: &str, title: &str) -> bool {
    q.is_empty() || title.to_lowercase().contains(&q.to_lowercase())
}

/// The description a section title shows in its ⓘ (App strings; right/hover/i-*). Kind-specific first.
pub(crate) fn section_info(kind: &str, title: &str) -> Option<&'static str> {
    Some(match (kind, title) {
        (_, "Padding") => "Sets the padding of this Widget.\nYou can set the (Left, Top, Right, Bottom) values\nindependently, or at the same time.",
        (_, "Alignment") => "Where to position this widget within its parent.",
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
        ("StaticMap", "Static Map") => "Layout and Metadata properties for this Static Map image",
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
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
    let galley = ui.painter().text(r.left_center(), Align2::LEFT_CENTER, title, FontId::new(13.5, crate::render::bold_family()), TEXT);
    // Where the title ends, for a ⚙ beside it (spec_ui's head_var rows).
    ui.data_mut(|d| d.insert_temp(egui::Id::new("sub_section_head"), (r, galley.width())));
    ui.painter().text(r.right_center() - vec2(8.0, 0.0), Align2::CENTER_CENTER,
        (if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }).to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
    let kind: String = ui.data(|d| d.get_temp(egui::Id::new("right_panel_kind"))).unwrap_or_default();
    if let Some(info) = section_info(&kind, title) { let hovered = ui.rect_contains_pointer(r); title_info(ui, r, hovered, galley.width(), info); }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::CollapsingHeader, true, open, title));
    if resp.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(id, open)); }
    open || !q.is_empty()
}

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
        ui.add_space(2.0);
        ui.separator();
        return;
    }
    if !matches_query(q, title) && !matches_query(q, labels) {
        return;
    }
    // Bold title with the chevron on the right; the body is not indented
    // (builder tour videos, evidence/original-capture20261112).
    ui.add_space(6.0);
    let id = ui.make_persistent_id(("sec", title));
    // Canvas Settings › Keep Common Properties Collapsed (0x1e70fac): Visibility, Padding and
    // Alignment start folded.
    let keep_collapsed = ui.data(|d| d.get_temp::<bool>(egui::Id::new("keep_common_properties_collapsed")).unwrap_or(false));
    // "Additional Flutter Properties" and "Value Key" start folded on the live captures.
    // "Additional Properties" opens with the TextField's settings showing (right/strips/textfield).
    // "Platform" too (right/live/switchlisttile-0: folded under Opacity).
    let folded = (matches!(title, "Additional Flutter Properties" | "Value Key" | "Empty List Widget" | "Platform") || labels == "prefix icon") && q.is_empty();
    let mut open = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(!folded && !(keep_collapsed && matches!(title, "Visibility" | "Padding" | "Alignment"))));
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
    let galley = ui.painter().text(r.left_center(), Align2::LEFT_CENTER, title, FontId::new(13.5, crate::render::bold_family()), TEXT);
    // The body puts the options' ⚙ beside this title (options_from_variable), or another ⚙
    // (title_variable_button).
    if title == "Define Options" { ui.data_mut(|d| d.insert_temp(egui::Id::new("define_options_head"), (r, galley.width()))); }
    ui.data_mut(|d| d.insert_temp(egui::Id::new("section_head"), (r, galley.width())));
    let kind: String = ui.data(|d| d.get_temp(egui::Id::new("right_panel_kind"))).unwrap_or_default();
    if let Some(info) = section_info(&kind, title) {
        let hovered = ui.rect_contains_pointer(r);
        title_info(ui, r, hovered, galley.width(), info);
    }
    ui.painter().text(r.right_center() - vec2(8.0, 0.0), Align2::CENTER_CENTER,
        (if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }).to_string(),
        FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::CollapsingHeader, true, open, title));
    if resp.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(id, open)); }
    if open || !q.is_empty() {
        ui.spacing_mut().item_spacing.y = 6.0;
        add(ui);
    }
    ui.add_space(2.0);
    ui.separator();
}

fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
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
        if let Some(value) = crate::color_sampler::button(ui, sample_id, current) {
            *c = ColorRef::Custom(value);
        }
    });
}

/// "▢ Title Large      Semi Bold, 20.0px ⌄": the style's text colour as a swatch, its name, its
/// weight and size (right/strips/listtile, text).
fn style_combo(ui: &mut Ui, id: impl std::hash::Hash, v: &mut String, theme: &Theme) {
    let summary = |name: &str| theme.styles.iter().find(|s| s.name == name)
        .map(|s| format!("{}, {:.1}px", if s.bold { "Semi Bold" } else { "Normal" }, s.size)).unwrap_or_default();
    let swatch = |name: &str| c32(theme.color(if name.starts_with("Label") { "Secondary Text" } else { "Primary Text" }, false));
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    let painter = ui.painter();
    painter.rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), StrokeKind::Inside);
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

fn size_mode(ui: &mut Ui, id: &str, mode: &mut SizeMode, v: &mut f32) {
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
fn size_cell(ui: &mut Ui, salt: impl std::hash::Hash + Copy, label: &str, value: &mut Option<f32>, percent: &mut bool, binding: impl FnOnce(&mut Ui)) -> bool {
    size_cell_with(ui, salt, label, value, percent, binding, true)
}

/// size_cell without PX | % (a Slider's Width: right/strips/slider).
fn size_cell_plain(ui: &mut Ui, salt: impl std::hash::Hash + Copy, label: &str, value: &mut Option<f32>, binding: impl FnOnce(&mut Ui)) -> bool {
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
    let shown = match value { Some(v) if v.is_infinite() => "inf".to_string(), Some(v) => crate::shaders::dart_double(*v as f64), None => String::new() };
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
fn size_pair(ui: &mut Ui, k: Kind, id: u64, p: &mut Props, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice]) {
    ui.columns(2, |cols| {
        for (col, (label, key)) in [("Width", "width"), ("Height", "height")].into_iter().enumerate() {
            let ui = &mut cols[col];
            let (mode, v) = if col == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
            let mut value = match mode { SizeMode::Auto => None, SizeMode::Fixed => Some(v), SizeMode::Fill => Some(f32::INFINITY) };
            let unit_key = format!("{key}_unit");
            let mut percent = p.spec.get(&unit_key).is_some_and(|u| u == "%");
            let button = |ui: &mut Ui| if let Some((bkey, expected)) = crate::bindings::field(k, label) {
                crate::bindings::variable_button(ui, label, id, bkey, expected, bindings, choices);
            };
            // A WebView's size has no ∞ (right/strips/webview).
            if size_cell_with(ui, ("size-pair", id, key), label, &mut value, &mut percent, button, k != Kind::WebView) {
                let (m, val) = match value { None => (SizeMode::Auto, v), Some(x) if x.is_infinite() => (SizeMode::Fill, v), Some(x) => (SizeMode::Fixed, x) };
                if col == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
                if percent { p.spec.insert(unit_key, "%".into()); } else { p.spec.remove(&unit_key); }
            }
        }
    });
}

/// Padding as the live capture: [all sides | each side] toggle, the spacing-token hexagon and
/// reset on the right, then a box with T / L / R / B fields (one centre field for all sides).
fn padding_editor(ui: &mut Ui, p: &mut [f32; 4], tokens: &[(String, f32)]) {
    padding_editor_labeled(ui, None, p, tokens);
}

/// The padding editor with its label on the switch row ("Content Padding" of the list tiles).
fn padding_editor_labeled(ui: &mut Ui, label: Option<&str>, p: &mut [f32; 4], tokens: &[(String, f32)]) {
    let lucide = |size: f32| FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    let mode_id = ui.make_persistent_id(("padding-mode", label.unwrap_or("")));
    // Each side by default, as the capture.
    let mut each = ui.data(|d| d.get_temp::<bool>(mode_id)).unwrap_or(true);
    ui.horizontal(|ui| {
        if let Some(label) = label {
            ui.allocate_ui_with_layout(vec2(64.0, 34.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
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
            if label.is_some() { ui.add(egui::Button::new(lucide_text('\u{e09e}', 13.0).color(MUTED)).frame(false)).on_hover_text("Copy"); }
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
    ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), StrokeKind::Inside);
    for (a, b) in [(rect.center_top() + vec2(-6.0, 6.0), rect.center_top() + vec2(6.0, 6.0)), (rect.center_bottom() + vec2(-6.0, -6.0), rect.center_bottom() + vec2(6.0, -6.0))] {
        ui.painter().line_segment([a, b], Stroke::new(2.0, MUTED));
    }
    for (a, b) in [(rect.left_center() + vec2(6.0, -6.0), rect.left_center() + vec2(6.0, 6.0)), (rect.right_center() + vec2(-6.0, -6.0), rect.right_center() + vec2(-6.0, 6.0))] {
        ui.painter().line_segment([a, b], Stroke::new(2.0, MUTED));
    }
    let mut cell = |ui: &mut Ui, center: egui::Pos2, value: &mut f32, hint: &str, salt: &str| -> bool {
        let r = egui::Rect::from_center_size(center, vec2(56.0, 24.0));
        let id = ui.make_persistent_id(("padding-cell", salt));
        let mut text: String = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| if *value == 0.0 { String::new() } else { crate::shaders::dart_double(*value as f64) });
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

/// "Text ⚙ … 文A" and its field (list tiles' Title and Subtitle, right/strips/listtile).
fn text_with_translate(ui: &mut Ui, id: u64, key: &'static str, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice], text: &mut String) {
    let top = ui.cursor().min;
    let width = ui.available_width();
    crate::bindings::row_keyed(ui, "Text", id, key, crate::model::VarType::String, bindings, choices, |ui| {
        ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(text).vertical_align(egui::Align::Center).id_salt(("lt-text", id, key)));
    });
    let r = egui::Rect::from_min_size(egui::pos2(top.x + width - 22.0, top.y), vec2(22.0, 21.0));
    ui.painter().text(r.center(), Align2::CENTER_CENTER, '\u{e67b}'.to_string(), FontId::new(15.0, egui::FontFamily::Name("material".into())), MUTED);
    ui.interact(r, ui.make_persistent_id(("translate", id, key)), Sense::hover()).on_hover_text("Translate");
}

/// "+ Add Animated …" for values this editor doesn't animate (outlined, disabled).
fn animated_placeholder(ui: &mut Ui, label: &str) {
    crate::settings_ui::add_animated(ui, label, false).on_hover_text("Only values set from variables can be animated");
}

/// The right panel's dropdown: full width, 32 high, the field edge, the value and a chevron;
/// the choices open under it.
fn dropdown<R>(ui: &mut Ui, text: &str, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    let edge = if response.hovered() { Color32::from_rgb(0x45, 0x4D, 0x55) } else { Color32::from_rgb(0x33, 0x3C, 0x43) };
    ui.painter().rect(rect, 8, Color32::TRANSPARENT, Stroke::new(1.0, edge), StrokeKind::Inside);
    let clip = egui::Rect::from_min_max(rect.min, egui::pos2(rect.right() - 28.0, rect.bottom()));
    ui.painter().with_clip_rect(clip).text(rect.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, text, FontId::proportional(13.5), TEXT);
    ui.painter().text(rect.right_center() - vec2(16.0, 0.0), Align2::CENTER_CENTER, LUCIDE_CHEVRON_DOWN.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, text));
    egui::Popup::menu(&response).show(|ui| { ui.set_min_width(rect.width() - 12.0); add(ui) }).map(|r| r.inner)
}

/// A label on the left and a switch on the right, on one row 40 apart (the captures' Auto Size,
/// Selectable, Shrink Wrap…).
fn switch_line(ui: &mut Ui, label: &str, bold: bool, value: &mut bool) -> egui::Response {
    crate::settings_ui::row(ui, 34.0, |ui| {
        let text = if bold { RichText::new(label).font(FontId::new(13.5, crate::render::bold_family())).color(TEXT) } else { RichText::new(label).color(MUTED).size(12.5) };
        ui.label(text);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| toggle(ui, value)).inner
    }).inner
}

/// The text block many widgets share (captures: Badge, Timer, CountController, ProgressBar,
/// DropDown, RadioButton, list tiles): Theme Text Style, Font Family, Font Weight | Styling, Font
/// Size | Text Color, Line Height | Letter Spacing, Text Align, Shadows, Text Overflow Replacement.
#[allow(clippy::too_many_arguments)]
fn text_block(ui: &mut Ui, k: Kind, id: u64, p: &mut Props, theme: &Theme, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice], heading: Option<&str>) {
    // The heading is a section of its own in the original ("DropDown Text Style", "Radio Button
    // Text Style": right/strips/dropdown, radiobutton).
    if let Some(h) = heading {
        if !sub_section(ui, "", h) { return; }
    }
    crate::bindings::row(ui, "Theme Text Style", k, id, bindings, choices, |ui| style_combo(ui, ("tb-style", id), &mut p.style, theme));
    let b = &mut p.button;
    ui.label(RichText::new("Font Family").color(MUTED).size(12.5));
    let family = if b.font_family.is_empty() { "Primary Family".to_string() } else { b.font_family.clone() };
    dropdown(ui, &family, |ui| {
        if ui.selectable_label(b.font_family.is_empty(), "Primary Family").clicked() { b.font_family.clear(); ui.close(); }
        for name in crate::left::FONTS { if ui.selectable_label(b.font_family == *name, *name).clicked() { b.font_family = name.to_string(); ui.close(); } }
    });
    // The weight shown follows the theme style until it's set (right/strips: Badge, Timer, ProgressBar
    // read "600 - Semi Bold" with Title Small); these widgets show no Styling and a full-width
    // weight (right/strips: AudioPlayer, Badge, CheckboxGroup, CountController, CreditCardForm,
    // LanguageSelector, PlacePicker, RadioButton).
    let style_bold = theme.styles.iter().find(|s| s.name == p.style).is_some_and(|s| s.bold);
    let shown = if p.bold { 600 } else if b.font_weight == 0 { if style_bold { 600 } else { 400 } } else { b.font_weight };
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
                    for (glyph, tip, value) in [('\u{e0fb}', "Italic", &mut p.italic), ('\u{e19a}', "Underline", &mut p.underline), ('\u{e177}', "Strikethrough", &mut b.strikethrough)] {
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
    if weight != shown { p.bold = false; b.font_weight = weight; }
    // Font Size, Line Height and Letter Spacing carry ⚙ (right/strips/audioplayer, placepicker).
    // An unset size shows the theme style's (right/strips/audioplayer "20.0", placepicker "16.0").
    let style_size = theme.styles.iter().find(|s| s.name == p.style).map(|s| s.size).unwrap_or(14.0);
    let (font_size, color) = (&mut p.font_size, &mut p.color);
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Font Size", id, "font_size", VarType::Double, bindings, choices, |ui| {
            let mut shown = if *font_size > 0.0 { *font_size } else { style_size };
            if number_box(ui, ("tb-size", id), &mut shown) && shown != style_size { *font_size = shown; }
        });
        crate::bindings::row(&mut cols[1], "Text Color", k, id, bindings, choices, |ui| color_chip(ui, ("tb-color", id), color, theme, ColorRef::None));
    });
    let b = &mut p.button;
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Line Height", id, "line_height", VarType::Double, bindings, choices, |ui| { number_box(ui, ("tb-line", id), &mut b.line_height); });
        crate::bindings::row_keyed(&mut cols[1], "Letter Spacing", id, "letter_spacing", VarType::Double, bindings, choices, |ui| { number_box(ui, ("tb-spacing", id), &mut b.letter_spacing); });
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
        let (align, spec) = (&mut p.text_align, &mut p.spec);
        ui.columns(2, |cols| {
            align_ui(&mut cols[0], align);
            crate::bindings::row_keyed(&mut cols[1], "Max Lines", id, "max_lines", VarType::Integer, bindings, choices, |ui| {
                let mut v = spec.get("max_lines").and_then(|v| v.trim().parse::<f32>().ok());
                let before = v;
                optional_box(ui, ("tb-max-lines", id), &mut v);
                if v != before { spec.insert("max_lines".into(), v.map(|v| (v.max(0.0).round() as i64).to_string()).unwrap_or_default()); }
            });
        });
    } else {
        align_ui(ui, &mut p.text_align);
    }
    ui.add_space(8.0);
    ui.label(RichText::new("Shadows").font(FontId::new(13.0, crate::render::bold_family())).color(TEXT));
    let b = &mut p.button;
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
    if crate::settings_ui::add_animated(ui, "Add Shadow", true).clicked() { b.text_shadows.push([2.0, 2.0, 4.0]); }
    ui.add_space(8.0);
    ui.label(RichText::new("Text Overflow Replacement").color(MUTED).size(12.5));
    let shown = p.text_overflow.map(|m| m.label()).unwrap_or("Unspecified");
    dropdown(ui, shown, |ui| {
        if ui.selectable_label(p.text_overflow.is_none(), "Unspecified").clicked() { p.text_overflow = None; ui.close(); }
        for mode in TextOverflowMode::ALL { if ui.selectable_label(p.text_overflow == Some(mode), mode.label()).clicked() { p.text_overflow = Some(mode); ui.close(); } }
    });
}

/// The specialised widgets' settings (widget_specs.rs) between rows `from` and `to`, in the
/// captures' order: half rows side by side, rows hidden by their `when`.
#[allow(clippy::too_many_arguments)]
/// "Set from Variable" for a Google Map marker source: app state variables of the marker type
/// (LatLng or a data type), lists for Multiple.
fn marker_variable_menu(ui: &mut Ui, k: Kind, key: &str, p: &mut Props, choices: &[crate::bindings::Choice]) {
    use crate::widget_specs as ws;
    let want = if ws::text(p, k, "marker_type") == "Data Type" { VarType::DataType } else { VarType::LatLng };
    if ws::text(p, k, "marker_type") == "Document" { return; }
    let list = ws::text(p, k, "markers") == "Multiple";
    let names: Vec<String> = choices.iter()
        .filter(|c| c.binding.source == crate::bindings::Source::AppState && c.ty == want && c.is_list == list)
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

fn spec_ui(ui: &mut Ui, k: Kind, id: u64, p: &mut Props, theme: &Theme, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice],
    custom_icons: &[String], tokens: &[(String, f32)], range: std::ops::Range<usize>) {
    let rows = crate::widget_specs::rows(k);
    let end = range.end.min(rows.len());
    let mut i = range.start;
    let mut folded = false;
    while i < end {
        let row = &rows[i];
        if matches!(row.f, crate::widget_specs::F::Head) {
            folded = !sub_section(ui, "", row.label);
            // A head with a key carries ⚙ beside its title ("Icon ⚙": right/strips/placepicker).
            if !row.key.is_empty() {
                if let Some((r, w)) = ui.data(|d| d.get_temp::<(egui::Rect, f32)>(egui::Id::new("sub_section_head"))) {
                    let at = egui::Rect::from_min_size(egui::pos2(r.left() + w + 4.0, r.top() + 1.0), vec2(22.0, r.height() - 2.0));
                    crate::bindings::variable_button_at(ui, at, row.label, id, row.key, VarType::String, bindings, choices);
                }
            }
            i += 1;
            continue;
        }
        if folded || !crate::widget_specs::visible(p, k, row) { i += 1; continue; }
        if row.half {
            // A run of side-by-side rows: two per line, or four for quarter rows.
            let per = row.cols.max(2) as usize;
            let mut run = vec![row];
            while run.len() < per {
                match rows.get(i + run.len()).filter(|n| i + run.len() < end && n.half && n.cols == row.cols && crate::widget_specs::visible(p, k, n)) {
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
fn spec_cell(ui: &mut Ui, k: Kind, id: u64, p: &mut Props, theme: &Theme, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice],
    custom_icons: &[String], tokens: &[(String, f32)], row: &crate::widget_specs::R) {
    use crate::widget_specs::{self as ws, F};
    let key = row.key;
    // ⚙ beside numbers, colours, texts and icons, and the switches the original marks
    // (ws::variable_switch); a bound row shows its variable instead of its control.
    // The chart's Axis Bounds (quarter rows) have no ⚙ in the original.
    // ... nor the half-wide optional numbers (ws::plain_half).
    // ... nor the chart's Data Source, whose variables are in its own list.
    let chart_source = k == Kind::Chart && (key == "values" || key.starts_with("values@"));
    let bindable = !key.is_empty() && row.cols != 4 && !ws::plain_half(k, key) && !chart_source && match row.f {
        F::Num(_) | F::Int(_) | F::Dec(_) | F::Opt | F::Color(_) | F::Text(_) | F::Long(_) | F::Path(_) => true,
        // An icon without a label sits under a head that carries its ⚙.
        F::Icon(_) => !row.label.is_empty(),
        F::Switch(_) | F::Check(_) => ws::variable_switch(k, row.label),
        _ => false,
    };
    let expected = match row.f { F::Int(_) => VarType::Integer, F::Color(_) => VarType::Color, F::Text(_) | F::Long(_) | F::Path(_) | F::Icon(_) => VarType::String, F::Switch(_) | F::Check(_) => VarType::Boolean, _ => VarType::Double };
    if bindable && bindings.contains_key(key) {
        crate::bindings::row_keyed(ui, row.label, id, key, expected, bindings, choices, |_| {});
        return;
    }
    let tip = ws::tip(k, key);
    let label = |ui: &mut Ui, bindings: &mut crate::bindings::Bindings| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let shown = ui.label(RichText::new(row.label).color(MUTED).size(12.5));
            if let Some(tip) = tip { shown.on_hover_text(tip); }
            if bindable { crate::bindings::variable_button(ui, row.label, id, key, expected, bindings, choices); }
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
                crate::bindings::row_inline(ui, row.label, id, key, VarType::Boolean, bindings, choices, |ui| { toggle(ui, &mut v); });
                if v != before { p.spec.insert(key.into(), v.to_string()); }
            } else if switch_line(ui, row.label, false, &mut v).changed() { p.spec.insert(key.into(), v.to_string()); }
        }
        F::Num(_) if matches!(row.label, "Width" | "Height") && matches!(key, "w" | "h") => {
            let raw = ws::raw(p, k, key);
            let mut value = raw.trim().parse::<f32>().ok();
            let unit_key = format!("{key}_unit");
            let mut percent = p.spec.get(&unit_key).is_some_and(|u| u == "%");
            if size_cell_with(ui, salt, row.label, &mut value, &mut percent, |ui| crate::bindings::variable_button(ui, row.label, id, key, VarType::Double, bindings, choices), k != Kind::LottieAnimation) {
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
        F::Text(_) if k == Kind::Chart && (key == "values" || key.starts_with("values@")) => {
            // right/strips/chart: "Data Source" reads "Unset" until it's chosen: a list variable of
            // numbers from the dropdown, or typed values (comma separated), shown under it.
            ui.label(RichText::new(row.label).color(MUTED).size(12.5));
            let current = ws::text(p, k, key);
            let bound = bindings.get(key).map(|b| b.name.clone());
            let typed = bound.is_none() && !current.trim().is_empty();
            let shown = bound.clone().unwrap_or_else(|| if typed { "Values".into() } else { "Unset".into() });
            let lists: Vec<&crate::bindings::Choice> = choices.iter().filter(|c| c.is_list && matches!(c.ty, VarType::Double | VarType::Integer)).collect();
            dropdown(ui, &shown, |ui| {
                if ui.selectable_label(!typed && bound.is_none(), "Unset").clicked() { p.spec.remove(key); bindings.remove(key); ui.close(); }
                for c in &lists {
                    if ui.selectable_label(bound.as_deref() == Some(c.binding.name.as_str()), &c.label).on_hover_text(c.binding.source.label()).clicked() {
                        bindings.insert(key.into(), c.binding.clone());
                        ui.close();
                    }
                }
                if ui.selectable_label(typed, "Values").on_hover_text("Type the values, comma separated").clicked() {
                    bindings.remove(key);
                    if !typed { p.spec.insert(key.into(), if p.options.is_empty() { "3, 7, 4, 9, 6".into() } else { p.options.join(", ") }); }
                    ui.close();
                }
            });
            if typed {
                let mut s = current;
                if ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut s).vertical_align(egui::Align::Center).id_salt(salt)).changed() {
                    p.spec.insert(key.into(), s);
                }
            }
        }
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
            let state = crate::rive_file::contents(ui.ctx(), &ws::text(p, k, "path"));
            dropdown(ui, &current, |ui| match &state {
                crate::rive_file::State::Ready(boards) => for board in boards.iter() {
                    if ui.selectable_label(current == board.name, &board.name).clicked() { p.spec.insert(key.into(), board.name.clone()); ui.close(); }
                },
                crate::rive_file::State::Loading => { ui.label(RichText::new("Loading artboards…").color(MUTED).size(12.0)); }
                crate::rive_file::State::Error(e) => { ui.label(RichText::new(e).color(RED).size(12.0)); }
            });
        }
        F::RiveAnimations(_) => {
            // right/strips/riveanimation: one checkbox per animation of the artboard, read from
            // the file, then the purple "Preview Animations" (plays them on the canvas), under
            // their own foldable "Animations".
            if !sub_section(ui, "", row.label) { return; }
            let state = crate::rive_file::contents(ui.ctx(), &ws::text(p, k, "path"));
            let mut chosen: Vec<String> = ws::text(p, k, key).split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            let mut changed = false;
            match &state {
                crate::rive_file::State::Ready(boards) => {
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
                crate::rive_file::State::Loading => { ui.label(RichText::new("Loading animations…").color(MUTED).size(12.0)); }
                crate::rive_file::State::Error(e) => { ui.label(RichText::new(e).color(RED).size(12.0)); }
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
            if crate::settings_ui::outlined(ui, Some('\u{e13d}'), "Add Shadow", 30.0).clicked() { shadows.push([2.0, 2.0, 4.0]); }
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
            if crate::icon_picker::button_clearable(ui, salt, &mut s, custom_icons) { p.spec.insert(key.into(), s); }
        }
        F::Icon(_) => {
            label(ui, bindings);
            let mut s = ws::text(p, k, key);
            if crate::icon_picker::button(ui, salt, &mut s, custom_icons) { p.spec.insert(key.into(), s); }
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
            ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut p.text).vertical_align(egui::Align::Center).id_salt(salt));
            let r = egui::Rect::from_min_size(egui::pos2(top.x + width - 22.0, top.y), vec2(22.0, 21.0));
            ui.painter().text(r.center(), Align2::CENTER_CENTER, '\u{e67b}'.to_string(), FontId::new(15.0, egui::FontFamily::Name("material".into())), MUTED);
            ui.interact(r, ui.make_persistent_id(("translate", id, "text")), Sense::hover()).on_hover_text("Translate");
        }
        F::MainText => {
            crate::bindings::row(ui, row.label, k, id, bindings, choices, |ui| {
                ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut p.text).vertical_align(egui::Align::Center));
            });
        }
    }
}

/// A full-width segmented control (Main Axis Size, the alignments, Scrollable on the captures):
/// 32 high, filled #1C2026 with an edge, the chosen segment darker (#111215) with its own edge.
fn seg_bar(ui: &mut Ui, id: impl std::hash::Hash, options: &[(char, &str)], selected: usize) -> Option<usize> {
    let id = ui.make_persistent_id(id);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().rect(rect, 8, Color32::from_rgb(0x1C, 0x20, 0x26), Stroke::new(1.0, Color32::from_rgb(0x26, 0x2C, 0x32)), StrokeKind::Inside);
    let w = (rect.width() - 6.0) / options.len().max(1) as f32;
    let mut picked = None;
    for (i, (glyph, tip)) in options.iter().enumerate() {
        let r = egui::Rect::from_min_size(rect.min + vec2(3.0 + w * i as f32, 3.0), vec2(w, 26.0));
        let resp = ui.interact(r, id.with(i), Sense::click());
        let on = i == selected;
        if on { ui.painter().rect(r, 6, Color32::from_rgb(0x11, 0x12, 0x15), Stroke::new(1.0, Color32::from_rgb(0x22, 0x27, 0x2D)), StrokeKind::Inside); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if on || resp.hovered() { TEXT } else { MUTED });
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, *tip));
        if resp.on_hover_text(*tip).clicked() && !on { picked = Some(i); }
    }
    picked
}

/// A switch for a widget field kept in the node's widget fields (ListView's Shrink Wrap…).
/// field_switch with ⚙: the variable is kept in the field's Input (right/strips/gridview).
fn field_switch_bound(ui: &mut Ui, id: u64, fields: &mut std::collections::BTreeMap<String, crate::bindings::Input>, key: &'static str, label: &str, default: bool, choices: &[crate::bindings::Choice]) {
    let mut held: crate::bindings::Bindings = fields.get(key).and_then(|i| i.variable.as_ref()).map(|b| [(key.to_string(), (**b).clone())].into_iter().collect()).unwrap_or_default();
    let mut on = fields.get(key).map(|i| i.value == "true").unwrap_or(default);
    let before = on;
    crate::bindings::row_inline(ui, label, id, key, VarType::Boolean, &mut held, choices, |ui| { toggle(ui, &mut on); });
    let variable = held.remove(key).map(Box::new);
    if on != before || fields.get(key).and_then(|i| i.variable.clone()) != variable {
        let mut input = crate::bindings::Input::literal(VarType::Boolean, if on { "true" } else { "false" });
        input.variable = variable;
        fields.insert(key.into(), input);
    }
}

fn field_switch(ui: &mut Ui, fields: &mut std::collections::BTreeMap<String, crate::bindings::Input>, key: &str, label: &str, default: bool) {
    let mut on = fields.get(key).map(|i| i.value == "true").unwrap_or(default);
    if switch_line(ui, label, false, &mut on).changed() {
        fields.insert(key.into(), crate::bindings::Input::literal(VarType::Boolean, if on { "true" } else { "false" }));
    }
}

/// A full-width dropdown for a widget field: options are (value, label).
fn field_choice(ui: &mut Ui, id: impl std::hash::Hash, fields: &mut std::collections::BTreeMap<String, crate::bindings::Input>, key: &str, label: &str, default: &str, options: &[(&str, &str)]) {
    ui.label(RichText::new(label).color(MUTED).size(12.5));
    let current = fields.get(key).map(|i| i.value.clone()).unwrap_or_else(|| default.into());
    let shown = options.iter().find(|(v, _)| *v == current).map(|(_, l)| *l).unwrap_or(current.as_str()).to_string();
    let _ = ui.make_persistent_id(id);
    dropdown(ui, &shown, |ui| {
        for (value, text) in options {
            if ui.selectable_label(current == *value, *text).clicked() {
                fields.insert(key.into(), crate::bindings::Input::literal(VarType::String, *value));
                ui.close();
            }
        }
    });
}

/// A number in a 30-high outlined box that shows 0 too ("0.0" on the captures).
fn value_box(ui: &mut Ui, id: impl std::hash::Hash, value: &mut f32) -> bool {
    let key = ui.make_persistent_id(("value-box", id));
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| crate::shaders::dart_double(*value as f64));
    let response = ui.add_sized([ui.available_width().min(160.0), 30.0], egui::TextEdit::singleline(&mut text).vertical_align(egui::Align::Center));
    let mut changed = false;
    if response.changed() {
        if let Ok(v) = text.trim().parse::<f32>() { if v.is_finite() { *value = v; changed = true; } }
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    changed
}

/// A whole number kept in a float field, shown without decimals.
fn int_box(ui: &mut Ui, id: impl std::hash::Hash, value: &mut f32) -> bool {
    let key = ui.make_persistent_id(("int-box", id));
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| format!("{}", value.round() as i64));
    let response = ui.add_sized([ui.available_width().min(160.0), 30.0], egui::TextEdit::singleline(&mut text).vertical_align(egui::Align::Center));
    let mut changed = false;
    if response.changed() { if let Ok(v) = text.trim().parse::<i64>() { *value = v as f32; changed = true; } }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    changed
}

/// A number in a 30-high outlined box, empty while it's 0 (unset).
fn number_box<T: egui::emath::Numeric + std::str::FromStr + PartialEq + Default + std::fmt::Display>(ui: &mut Ui, id: impl std::hash::Hash, value: &mut T) -> bool {
    let key = ui.make_persistent_id(("number-box", id));
    let shown = |v: &T| { let s = v.to_string(); if std::any::type_name::<T>().starts_with('f') && !s.contains(['.', 'e', 'i', 'N']) { format!("{s}.0") } else { s } };
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| if *value == T::default() { String::new() } else { shown(value) });
    let response = ui.add_sized([ui.available_width().min(160.0), 30.0], egui::TextEdit::singleline(&mut text).vertical_align(egui::Align::Center));
    let mut changed = false;
    if response.changed() {
        *value = if text.trim().is_empty() { T::default() } else { text.trim().parse::<T>().unwrap_or(*value) };
        changed = true;
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
    changed
}

fn font_weight_label(weight: u16) -> String {
    let name = match weight { 100 => "Thin", 200 => "Extra Light", 300 => "Light", 400 => "Normal", 500 => "Medium", 600 => "Semi Bold", 700 => "Bold", 800 => "Extra Bold", 900 => "Black", _ => "Normal" };
    format!("{weight} - {name}")
}

fn options_editor(ui: &mut Ui, opts: &mut Vec<String>) {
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

/// Alignment as the live capture: X and Y fields on the left, reset, and a 3×3 dot grid.
fn align_grid(ui: &mut Ui, a: &mut Align9) {
    let a_center = a.x == 0 && a.y == 0;
    ui.horizontal_top(|ui| {
        let grid = 95.0;
        ui.vertical(|ui| {
            ui.set_width(ui.available_width() - grid - 12.0);
            for (axis, value) in [("X", &mut a.x), ("Y", &mut a.y)] {
                crate::settings_ui::row(ui, 16.0, |ui| {
                    ui.label(RichText::new(axis).color(MUTED).size(12.5));
                    ui.label(lucide_text('\u{e986}', 12.0).family(egui::FontFamily::Name("flutterflow-icons".into())).color(Color32::from_rgb(0xF0, 0x9A, 0x6A)));
                });
                // Centre shows as unset, as the capture's empty fields.
                let mut text = if a_center { String::new() } else { format!("{:.1}", *value as f32) };
                if ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut text).vertical_align(egui::Align::Center)).changed() {
                    if let Ok(v) = text.trim().parse::<f32>() { *value = v.round().clamp(-1.0, 1.0) as i8; }
                }
                ui.add_space(3.0);
            }
        });
        ui.vertical(|ui| {
            let (reset, response) = ui.allocate_exact_size(vec2(ui.available_width(), 16.0), Sense::click());
            let hovered = response.hovered();
            ui.painter().text(reset.right_center() - vec2(10.0, 0.0), Align2::CENTER_CENTER, '\u{e148}'.to_string(),
                FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), if hovered { TEXT } else { MUTED });
            if response.on_hover_text("Reset Alignment").clicked() { *a = Align9 { x: 0, y: 0 }; }
            let (r, _) = ui.allocate_exact_size(vec2(grid, grid), Sense::hover());
            ui.painter().rect_filled(r, 8, PANEL2);
            for y in -1..=1 {
                for x in -1..=1 {
                    let c = r.center() + vec2(x as f32 * 29.0, y as f32 * 29.0);
                    let hit = egui::Rect::from_center_size(c, vec2(26.0, 26.0));
                    let resp = ui.interact(hit, ui.id().with(("align-dot", x, y)), Sense::click());
                    let on = a.x == x && a.y == y && !(x == 0 && y == 0);
                    if on { ui.painter().circle_filled(c, 4.5, ACCENT_HI); } else { ui.painter().circle_filled(c, 2.0, if resp.hovered() { TEXT } else { MUTED }); }
                    if resp.clicked() { *a = Align9 { x, y }; }
                }
            }
        });
    });
}

// ---------------------------------------------------------------- widget properties

const SPAN_DELETE_RED: Color32 = Color32::from_rgb(0xFF, 0x59, 0x63);

fn material_text(glyph: char, size: f32) -> RichText {
    RichText::new(glyph.to_string()).family(egui::FontFamily::Name("material".into())).size(size)
}

/// FFRichTextClass.priorityPropertyEditors (0xe43f54): one row per span with a drag
/// handle, its text, a style button that selects it and a delete button; then "Add TextSpan".
fn rich_text_content(app: &mut FlowApp, ui: &mut Ui) {
    let Some(rich) = app.selected_node() else { return };
    let rich_id = rich.id;
    let spans: Vec<u64> = rich.children.iter().filter(|c| c.kind == Kind::RichTextSpan).map(|c| c.id).collect();
    let q = app.prop_query.clone();
    let mut select = None;
    let mut delete = None;
    let mut add = false;
    let mut moved: Option<(u64, u64)> = None;
    section(ui, &q, "Rich Text Content", "text span spans add textspan", |ui| {
        ui.label(RichText::new("Define the text spans of the rich text. Each text span can have its own styling and actions.").color(MUTED).size(12.0));
        ui.add_space(4.0);
        let field_w = (ui.available_width() - 84.0).max(60.0);
        for (i, span_id) in spans.iter().enumerate() {
            let Some(span) = app.selected_node_mut().and_then(|n| n.children.iter_mut().find(|c| c.id == *span_id)) else { continue };
            ui.label(RichText::new(format!("TextSpan {}", i + 1)).color(MUTED).size(12.0));
            let row = ui.horizontal(|ui| {
                ui.dnd_drag_source(egui::Id::new(("rich-span-drag", *span_id)), *span_id, |ui| {
                    ui.label(material_text('\u{e904}', 18.0).color(MUTED));
                })
                .response
                .on_hover_cursor(egui::CursorIcon::Grab);
                ui.add_sized([field_w, 22.0], egui::TextEdit::singleline(&mut span.props.text).hint_text("Type something..."));
                if ui.add(egui::Button::new(material_text('\u{e64a}', 18.0).color(MUTED)).frame(false)).on_hover_text("Text Style").clicked() {
                    select = Some(*span_id);
                }
                if ui.add(egui::Button::new(lucide_text(LUCIDE_TRASH, 16.0).color(SPAN_DELETE_RED)).frame(false)).on_hover_text("Delete").clicked() {
                    delete = Some(*span_id);
                }
            });
            if let Some(source) = row.response.dnd_release_payload::<u64>() {
                moved = Some((*source, *span_id));
            }
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            if ui.button(RichText::new("Add TextSpan").color(ACCENT_HI)).clicked() {
                add = true;
            }
        });
    });
    if let Some(rich) = app.selected_node_mut() {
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
        crate::theme::apply_widget_defaults(&app.project, &mut span);
        let at = app.selected_node().map(|n| n.children.len()).unwrap_or(0);
        app.insert_node(span, Some((rich_id, at)));
        app.selected = Some(rich_id);
    }
    if let Some(id) = select {
        app.selected = Some(id);
    }
    ui.add_space(6.0);
}

/// FFRichTextSpanClass.priorityPropertyEditors (0xe45090) and internalPropertyEditors
/// (0xd7e40c): "Back to RichText", the span's text, its Text Style and its Value Key.
fn rich_text_span_props(app: &mut FlowApp, ui: &mut Ui) {
    let parent = app.selected.and_then(|id| app.root().and_then(|r| r.parent_of(id))).map(|(p, _)| p);
    if let Some(parent) = parent {
        let back = ui.horizontal(|ui| {
            let icon = ui.add(egui::Button::new(material_text('\u{e092}', 16.0).color(TEXT)).frame(false)).clicked();
            icon | ui.add(egui::Button::new(RichText::new("Back to RichText").color(TEXT)).frame(false)).clicked()
        });
        if back.inner {
            app.selected = Some(parent);
            return;
        }
        ui.add_space(4.0);
    }
    let theme = app.project.theme.clone();
    let q = app.prop_query.clone();
    let Some(n) = app.selected_node_mut() else { return };
    let id = n.id;
    let p = &mut n.props;
    ui.label(RichText::new("TextSpan").strong().color(TEXT));
    ui.add(egui::TextEdit::multiline(&mut p.text).hint_text("Type something...").desired_rows(2).desired_width(f32::INFINITY));
    ui.add_space(6.0);
    section(ui, &q, "Text Style", "text style font color size bold italic underline", |ui| {
        ui.label(RichText::new("Change the text style for this text span.").color(MUTED).size(12.0));
        row(ui, "Theme Text Style", |ui| style_combo(ui, ("span-style", id), &mut p.style, &theme));
        row(ui, "Color", |ui| color_field(ui, ("span-color", id), &mut p.color, &theme, true));
        row(ui, "Font Size", |ui| {
            ui.add(egui::DragValue::new(&mut p.font_size).range(0.0..=120.0).suffix(" px"));
            ui.label(RichText::new("0 = style").color(MUTED).size(11.0));
        });
        row(ui, "Bold", |ui| { ui.checkbox(&mut p.bold, ""); });
        row(ui, "Italic", |ui| { ui.checkbox(&mut p.italic, ""); });
        row(ui, "Underline", |ui| { ui.checkbox(&mut p.underline, ""); });
    });
    section(ui, &q, "Testing", "key identifier", |ui| {
        ui.label(RichText::new("Value Key").color(MUTED).size(12.0))
            .on_hover_text("A key that uniquely identifies this widget. This is primarily used for testing but will be present in the generated application code.");
        ui.add(egui::TextEdit::singleline(&mut n.inspector.testing_key).desired_width(f32::INFINITY));
    });
}

/// The "Active Tab" selector (ActiveTabProperty 0x1fe9394): which tab the editor shows,
/// and "+ Add Tab" (a default tab and page, 0x1fe9b3c).
fn active_tab(app: &mut FlowApp, ui: &mut Ui) {
    let Some(n) = app.selected_node() else { return };
    let labels: Vec<String> = crate::model::tab_bar_parts(n).0.iter().map(|t| t.props.text.clone()).collect();
    let mut active = n.props.tab_bar.active.min(labels.len().saturating_sub(1));
    let mut add = false;
    ui.label(RichText::new("Active Tab").font(FontId::new(13.5, crate::render::bold_family())).color(TEXT)).on_hover_text("Choose which tab is currently active in the editor.");
    let shown = labels.get(active).cloned().unwrap_or_else(|| "Unset".into());
    dropdown(ui, &shown, |ui| {
        for (i, label) in labels.iter().enumerate() { if ui.selectable_label(active == i, label).clicked() { active = i; ui.close(); } }
        ui.separator();
        if ui.button("+ Add Tab").clicked() { add = true; ui.close(); }
    });
    ui.separator();
    if let Some(n) = app.selected_node_mut() {
        if add {
            let count = crate::model::tab_bar_parts(n).0.len();
            n.children.push(crate::extra::default_tab(count));
            n.children.push(crate::extra::default_tab_page());
            active = count;
        }
        n.props.tab_bar.active = active;
    }
    ui.add_space(6.0);
}

/// FFTabBarClass.internalPropertyEditors (0xe24c48): Label, Tab and General Properties.
fn tab_bar_sections(ui: &mut Ui, q: &str, id: u64, p: &mut Props, theme: &Theme, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice]) {
    // round13/tabbar: Label Padding (always shown), Selected | Unselected Color, the "Label Style"
    // and "Unselected Label Style" blocks (no Styling or Text Color: the colours are above).
    section(ui, q, "Label Properties", "label padding selected unselected color style", |ui| {
        // "Label\nPadding" beside its mode switch (right/strips/tabbar).
        let mut pad = p.tab_bar.label_padding.unwrap_or([0.0; 4]);
        padding_editor_labeled(ui, Some("Label\nPadding"), &mut pad, &[]);
        if pad != p.tab_bar.label_padding.unwrap_or([0.0; 4]) { p.tab_bar.label_padding = Some(pad); }
        // Selected | Unselected Color with ⚙ (right/strips/tabbar).
        let (selected, unselected) = (&mut p.color, &mut p.tab_bar.unselected_label_color);
        ui.columns(2, |cols| {
            crate::bindings::row_keyed(&mut cols[0], "Selected Color", id, "color", VarType::Color, bindings, choices, |ui| color_chip(ui, ("tb-sel", id), selected, theme, ColorRef::None));
            crate::bindings::row_keyed(&mut cols[1], "Unselected Color", id, "unselected_color", VarType::Color, bindings, choices, |ui| color_chip(ui, ("tb-unsel", id), unselected, theme, ColorRef::None));
        });
        // "Label Style ⌄" and "Unselected Label Style ⌄" fold; Font Size, Line Height and
        // Letter Spacing carry ⚙ (right/strips/tabbar).
        if sub_section(ui, "", "Label Style") {
            let b = &mut p.button;
            let mut weight = if p.bold { 600 } else if b.font_weight == 400 { theme_weight(theme, &p.style) } else { b.font_weight };
            let before = weight;
            tab_label_style(ui, ("tb-label", id), theme, &mut p.style, &mut b.font_family, &mut weight, &mut p.font_size,
                &mut b.line_height, &mut b.letter_spacing, &mut p.text_align, &mut b.text_shadows, &mut p.text_overflow,
                Some((id, &mut *bindings, choices, ["font_size", "line_height", "letter_spacing"])));
            if weight != before { p.bold = false; b.font_weight = weight; }
        }
        switch_line(ui, "Custom Unselected Label Style", false, &mut p.tab_bar.custom_unselected_style);
        if p.tab_bar.custom_unselected_style && sub_section(ui, "", "Unselected Label Style") {
            let t = &mut p.tab_bar;
            let mut weight = if t.unselected_weight == 0 { theme_weight(theme, &t.unselected_style) } else { t.unselected_weight };
            let before = weight;
            tab_label_style(ui, ("tb-unlabel", id), theme, &mut t.unselected_style, &mut t.unselected_family, &mut weight, &mut t.unselected_size,
                &mut t.unselected_line_height, &mut t.unselected_letter_spacing, &mut t.unselected_align, &mut t.unselected_shadows, &mut t.unselected_overflow,
                Some((id, &mut *bindings, choices, ["unselected_size", "unselected_line_height", "unselected_letter_spacing"])));
            if weight != before { t.unselected_weight = weight; }
        }
    });
    section(ui, q, "Tab Properties", "tab bar style indicator button toggle fill border radius elevation margin", |ui| {
        let t = &mut p.tab_bar;
        ui.label(RichText::new("Tab Bar Style").color(MUTED).size(12.5))
            .on_hover_text("Appearance properties for the tabs that tells the user which tab is selected/unselected.");
        dropdown(ui, t.style.label(), |ui| {
            for style in TabBarStyle::ALL {
                if ui.selectable_label(t.style == style, style.label()).clicked() { t.style = style; ui.close(); }
            }
        });
        if t.style == TabBarStyle::Indicator {
            ui.columns(2, |cols| {
                // ⚙ on both (right/strips/tabbar).
                crate::bindings::row_keyed(&mut cols[0], "Color", id, "indicator_color", VarType::Color, bindings, choices, |ui| color_chip(ui, ("tb-ind", id), &mut t.indicator_color, theme, ColorRef::None));
                crate::bindings::row_keyed(&mut cols[1], "Weight", id, "indicator_weight", VarType::Double, bindings, choices, |ui| {
                    let mut weight = (t.indicator_weight > 0.0).then_some(t.indicator_weight);
                    optional_box(ui, ("tb-weight", id), &mut weight);
                    t.indicator_weight = weight.unwrap_or(0.0);
                });
            });
        } else {
            let toggle_style = t.style == TabBarStyle::ToggleButton;
            row(ui, "Fill Color", |ui| color_field(ui, ("tb-fill", id), &mut t.fill_color, theme, false));
            row(ui, "Idle Fill Color", |ui| color_field(ui, ("tb-ifill", id), &mut t.idle_fill_color, theme, false));
            row(ui, "Border Color", |ui| color_field(ui, ("tb-border", id), &mut t.border_color, theme, false));
            row(ui, if toggle_style { "Div Border Color" } else { "Idle Border Color" }, |ui| color_field(ui, ("tb-iborder", id), &mut t.idle_border_color, theme, false));
            row(ui, "Border Width", |ui| { ui.add(egui::DragValue::new(&mut t.border_width).range(0.0..=20.0)); });
            row(ui, "Border Radius", |ui| { ui.add(egui::DragValue::new(&mut t.border_radius).range(0.0..=100.0)); });
            if !toggle_style {
                row(ui, "Elevation", |ui| { ui.add(egui::DragValue::new(&mut t.elevation).range(0.0..=24.0)); });
                ui.label(RichText::new("Button Margin").color(MUTED).size(12.0));
                padding_editor(ui, &mut t.button_margin, &[]);
            }
        }
    });
    section(ui, q, "General Properties", "initial index position scrollable alignment margin swiping keep alive", |ui| {
        let t = &mut p.tab_bar;
        ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| {
            crate::bindings::row_keyed(ui, "Initial Tab Index", id, "initial_tab_index", VarType::Integer, bindings, choices, |ui| {
                let mut index = (t.initial_index > 0).then_some(t.initial_index as f32);
                optional_box(ui, ("tb-index", id), &mut index);
                t.initial_index = index.map(|v| v.round().max(0.0) as u32).unwrap_or(0);
            });
        });
        ui.label(RichText::new("Tab Bar Position").color(MUTED).size(12.5));
        dropdown(ui, if t.at_bottom { "Bottom" } else { "Top" }, |ui| {
            for (bottom, label) in [(false, "Top"), (true, "Bottom")] {
                if ui.selectable_label(t.at_bottom == bottom, label).clicked() { t.at_bottom = bottom; ui.close(); }
            }
        });
        switch_line(ui, "Tab Bar Scrollable", false, &mut t.scrollable);
        // Only a scrollable bar is aligned (TabAlignment.start / center); hidden otherwise, as on
        // the capture where Tab Bar Scrollable is off.
        if t.scrollable {
            row(ui, "Tab Bar Horizontal Alignment", |ui| {
                for (x, label) in [(-1.0, "⇤"), (0.0, "↔"), (1.0, "⇥")] {
                    ui.selectable_value(&mut t.alignment, x, label);
                }
            });
        }
        uniform_margin(ui, ("tb-margin", id), "Tab Bar\nMargin", &mut t.padding);
        crate::bindings::row_inline(ui, "Prevent Swiping To Switch Tabs", id, "prevent_swipe", VarType::Boolean, bindings, choices, |ui| { toggle(ui, &mut t.prevent_swipe).on_hover_text("Whether to prevent switching tabs by swiping left or right on the content in the tab view."); });
        switch_line(ui, "Keep Tab State Alive", false, &mut t.keep_alive).on_hover_text("Whether to keep each tab's state alive when switching tabs instead of (possibly) re-generating the widget every time. This can be useful, for example, if there is an API call or Firestore Query in any of the tabs.");
    });
}

/// A theme text style's weight as the captures show it (Title Medium "600 - Semi Bold",
/// Label Medium "400 - Normal").
fn theme_weight(theme: &Theme, style: &str) -> u16 {
    if theme.styles.iter().any(|s| s.name == style && s.bold) { 600 } else { 400 }
}

/// The Tab Bar's label style block (round13/tabbar): Theme Text Style, Font Family, Font Weight
/// (full width), Font Size (empty shows the theme size), Line Height | Letter Spacing, Text Align,
/// Shadows and Text Overflow Replacement.
#[allow(clippy::too_many_arguments)]
fn tab_label_style(ui: &mut Ui, salt: (&str, u64), theme: &Theme, style: &mut String, family: &mut String, weight: &mut u16, size: &mut f32,
    line: &mut f32, spacing: &mut f32, align: &mut TextAlignment, shadows: &mut Vec<[f32; 3]>, overflow: &mut Option<TextOverflowMode>,
    mut bound: Option<(u64, &mut crate::bindings::Bindings, &[crate::bindings::Choice], [&'static str; 3])>) {
    ui.label(RichText::new("Theme Text Style").color(MUTED).size(12.5));
    style_combo(ui, (salt, "style"), style, theme);
    ui.label(RichText::new("Font Family").color(MUTED).size(12.5));
    let shown = if family.is_empty() { "Primary Family".to_string() } else { family.clone() };
    dropdown(ui, &shown, |ui| {
        if ui.selectable_label(family.is_empty(), "Primary Family").clicked() { family.clear(); ui.close(); }
        for name in crate::left::FONTS { if ui.selectable_label(family == name, *name).clicked() { *family = name.to_string(); ui.close(); } }
    });
    ui.label(RichText::new("Font Weight").color(MUTED).size(12.5));
    dropdown(ui, &font_weight_label(*weight), |ui| {
        for w in [100u16, 200, 300, 400, 500, 600, 700, 800, 900] { if ui.selectable_value(weight, w, font_weight_label(w)).clicked() { ui.close(); } }
    });
    let theme_size = theme.styles.iter().find(|s| s.name == *style).map(|s| s.size).unwrap_or(14.0);
    // Each with ⚙ when the widget's variables are given (bound: id, bindings, choices, keys).
    let row = |ui: &mut Ui, label: &str, i: usize, bound: &mut Option<(u64, &mut crate::bindings::Bindings, &[crate::bindings::Choice], [&'static str; 3])>, add: &mut dyn FnMut(&mut Ui)| {
        match bound.as_mut() {
            Some((id, bindings, choices, keys)) => crate::bindings::row_keyed(ui, label, *id, keys[i], VarType::Double, bindings, choices, |ui| add(ui)),
            None => { ui.label(RichText::new(label).color(MUTED).size(12.5)); add(ui); }
        }
    };
    ui.columns(2, |cols| {
        let mut shown = if *size > 0.0 { *size } else { theme_size };
        row(&mut cols[0], "Font Size", 0, &mut bound, &mut |ui| { if value_box(ui, (salt, "size"), &mut shown) { *size = shown; } });
    });
    ui.columns(2, |cols| {
        row(&mut cols[0], "Line Height", 1, &mut bound, &mut |ui| { number_box(ui, (salt, "line"), line); });
        row(&mut cols[1], "Letter Spacing", 2, &mut bound, &mut |ui| { number_box(ui, (salt, "spacing"), spacing); });
    });
    ui.label(RichText::new("Text Align").color(MUTED).size(12.5));
    ui.allocate_ui(vec2(132.0, 32.0), |ui| {
        let aligns = [(TextAlignment::Start, '\u{e185}', "Left"), (TextAlignment::Center, '\u{e182}', "Center"), (TextAlignment::End, '\u{e183}', "Right"), (TextAlignment::Justify, '\u{e184}', "Justify")];
        let options: Vec<(char, &str)> = aligns.iter().map(|(_, g, t)| (*g, *t)).collect();
        let at = aligns.iter().position(|(a, _, _)| *a == *align).unwrap_or(0);
        if let Some(i) = seg_bar(ui, (salt, "align"), &options, at) { *align = aligns[i].0; }
    });
    ui.label(RichText::new("Shadows").font(FontId::new(13.0, crate::render::bold_family())).color(TEXT));
    let mut remove = None;
    for (i, shadow) in shadows.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            for (j, label) in ["x", "y", "blur"].iter().enumerate() {
                ui.label(RichText::new(*label).color(MUTED).size(11.0));
                ui.add(egui::DragValue::new(&mut shadow[j]).range(if j == 2 { 0.0..=100.0 } else { -50.0..=50.0 }));
            }
            if ui.small_button("×").clicked() { remove = Some(i); }
        });
    }
    if let Some(i) = remove { shadows.remove(i); }
    if crate::settings_ui::add_animated(ui, "Add Shadow", true).clicked() { shadows.push([2.0, 2.0, 4.0]); }
    ui.label(RichText::new("Text Overflow Replacement").color(MUTED).size(12.5));
    let shown = overflow.map(|m| m.label()).unwrap_or("Unspecified");
    dropdown(ui, shown, |ui| {
        if ui.selectable_label(overflow.is_none(), "Unspecified").clicked() { *overflow = None; ui.close(); }
        for mode in TextOverflowMode::ALL { if ui.selectable_label(*overflow == Some(mode), mode.label()).clicked() { *overflow = Some(mode); ui.close(); } }
    });
}

/// "… Disable Options" of a Switch, a Checkbox or their list tiles: the title, its tooltip (the
/// original's text) and the disabled colours with the slot of FormExtras.disabled_colors each edits.
type DisableSpec = (&'static str, &'static str, &'static [(&'static str, usize)]);
const SWITCH_DISABLE: DisableSpec = ("Switch Disable Options", "Turn on to set the disabled condition below. When true, the switch will not be clickable.",
    &[("Disabled Active Color", 0), ("Disabled Active Track Color", 1), ("Disabled Inactive Track Color", 2), ("Disabled Inactive Thumb Color", 3)]);
const SWITCH_TILE_DISABLE: DisableSpec = ("Switch Disable Options", "Turn on to set the disabled condition below. When true, the switch will not be clickable.",
    &[("Disabled Active Thumb Color", 0), ("Disabled Active Track Color", 1), ("Disabled Inactive Thumb Color", 3), ("Disabled Inactive Track Color", 2)]);
const CHECK_DISABLE: DisableSpec = ("Checkbox Disable Options", "Turn on to set the disabled condition below. When true, the checkbox will not be clickable.",
    &[("Disabled Check Color", 0)]);

/// round13/switch, checkbox, checkboxlisttile, swlt: a bold switch row; on, the condition box
/// (red "Unset" until a Boolean is bound), "Preview in UI Builder" and the disabled colours.
fn disable_block(ui: &mut Ui, id: u64, f: &mut crate::model::FormExtras, spec: DisableSpec, theme: &Theme,
    bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice]) {
    let (title, tip, colors) = spec;
    ui.separator();
    switch_line(ui, title, true, &mut f.disable_options).on_hover_text(tip);
    if !f.disable_options { return; }
    crate::bindings::condition_box(ui, id, "disabled", bindings, choices);
    ui.checkbox(&mut f.disable_preview, RichText::new("Preview in UI Builder").color(MUTED).size(12.5));
    for (label, slot) in colors {
        ui.columns(2, |cols| {
            cols[0].label(RichText::new(*label).color(MUTED).size(12.5));
            color_chip(&mut cols[0], ("disabled-color", id, *slot), &mut f.disabled_colors[*slot], theme, ColorRef::None);
        });
    }
}

/// A full text style (the list tiles' Title and Subtitle on round13/swlt): Theme Text Style, Font
/// Family, Font Weight | Styling, Font Size | Text Color, Line Height | Letter Spacing, Text Align,
/// Shadows and Text Overflow Replacement; empty values show the theme style's.
/// The variable keys of a list tile's Title / Subtitle look: font size, colour, line height, spacing.
pub(crate) fn look_keys(text_key: &str) -> [&'static str; 4] {
    if text_key == "label" { ["subtitle_font_size", "subtitle_text_color", "subtitle_line_height", "subtitle_letter_spacing"] }
    else { ["title_font_size", "title_text_color", "title_line_height", "title_letter_spacing"] }
}

fn text_look_block(ui: &mut Ui, salt: (&str, u64, &str), look: &mut crate::model::TextLook, theme: &Theme) {
    text_look_block_bound(ui, salt, look, theme, None);
}

/// The text look, its Font Size, Text Color, Line Height and Letter Spacing settable from a variable.
fn text_look_block_bound(ui: &mut Ui, salt: (&str, u64, &str), look: &mut crate::model::TextLook, theme: &Theme,
    mut bound: Option<(&mut crate::bindings::Bindings, &[crate::bindings::Choice])>) {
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
        for name in crate::left::FONTS { if ui.selectable_label(look.family == *name, *name).clicked() { look.family = name.to_string(); ui.close(); } }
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
            Some((b, c)) => crate::bindings::row_keyed(ui, label, salt.1, keys[i], expected, b, c, |ui| add(ui)),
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
    if crate::settings_ui::add_animated(ui, "Add Shadow", true).clicked() { look.shadows.push([2.0, 2.0, 4.0]); }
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
fn corner_radius_editor(ui: &mut Ui, salt: (&str, u64), radius: &mut Option<[f32; 4]>) {
    corner_radius_editor_bound(ui, salt, radius, None);
}

/// The widget's Border Radius (p.radius, or each corner in spec "radii") in the corner editor with
/// ⚙ (Container, Button: right/strips/container, button).
fn radius_rows(ui: &mut Ui, salt: (&str, u64), id: u64, p: &mut Props, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice]) {
    let corners = p.spec.get("radii").and_then(|s| {
        let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        (v.len() == 4).then(|| [v[0], v[1], v[2], v[3]])
    });
    let mut radius = corners.or_else(|| (p.radius > 0.0).then_some([p.radius; 4]));
    let before = radius;
    corner_radius_editor_bound(ui, salt, &mut radius, Some((id, bindings, choices)));
    if radius != before {
        match radius {
            Some(r) if r.iter().all(|v| *v == r[0]) => { p.radius = r[0]; p.spec.remove("radii"); }
            Some(r) => { p.radius = r.iter().copied().fold(0.0, f32::max); p.spec.insert("radii".into(), format!("{},{},{},{}", r[0], r[1], r[2], r[3])); }
            None => { p.radius = 0.0; p.spec.remove("radii"); }
        }
    }
}

/// The variable keys of the four corners (top left, top right, bottom left, bottom right) and of
/// the all-corners value, as the Container's export reads them.
pub(crate) const RADIUS_KEYS: [&str; 4] = ["radius_tl", "radius_tr", "radius_bl", "radius_br"];

/// The corner editor with ⚙ inside each corner's field and beside the all-corners value
/// (right/strips/container, placepicker), when `bound` gives the widget's variables.
fn corner_radius_editor_bound(ui: &mut Ui, salt: (&str, u64), radius: &mut Option<[f32; 4]>,
    mut bound: Option<(u64, &mut crate::bindings::Bindings, &[crate::bindings::Choice])>) {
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
            if crate::opacity::value_slider(ui, &mut all, 24.0, "Border Radius").changed() { *radius = Some([all; 4]); }
            let mut v = radius.map(|r| r[0]).unwrap_or(0.0);
            let top = ui.cursor().min;
            let w = ui.available_width().min(140.0);
            if value_box(ui, (salt, "all"), &mut v) { *radius = Some([v; 4]); }
            if let Some((id, bindings, choices)) = bound.as_mut() {
                let at = egui::Rect::from_min_size(egui::pos2(top.x + w - 26.0, top.y + 4.0), vec2(22.0, 22.0));
                crate::bindings::variable_button_at(ui, at, "Border Radius", *id, "radius", VarType::Double, bindings, choices);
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
                            crate::bindings::variable_button_at(ui, at, "Border Radius", *id, RADIUS_KEYS[slot], VarType::Double, bindings, choices);
                        }
                        Some((id, bindings, choices)) => {
                            let mut v = (r[slot] > 0.0).then_some(r[slot]);
                            optional_box(ui, (salt, "corner", slot), &mut v);
                            r[slot] = v.unwrap_or(0.0);
                            let at = egui::Rect::from_min_size(egui::pos2(top.x + w - 26.0, top.y + 4.0), vec2(22.0, 22.0));
                            crate::bindings::variable_button_at(ui, at, "Border Radius", *id, RADIUS_KEYS[slot], VarType::Double, bindings, choices);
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

/// A margin edited as the captures' Tab Bar Margin: label on the left with the each side / all
/// sides switch, the token hexagon and reset; all sides shows a slider and its value.
fn uniform_margin(ui: &mut Ui, salt: (&str, u64), label: &str, p: &mut [f32; 4]) {
    let lucide = |size: f32| FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    let mode_id = ui.make_persistent_id((salt, "mode"));
    let mut each = ui.data(|d| d.get_temp::<bool>(mode_id)).unwrap_or(p.iter().any(|v| *v != p[0]));
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(vec2(56.0, 34.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(56.0);
            ui.add(egui::Label::new(RichText::new(label).color(MUTED).size(12.5)).wrap());
        });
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
            if ui.add(egui::Button::new(lucide_text(LUCIDE_ROTATE_CW, 13.0).color(MUTED)).frame(false)).on_hover_text("Reset").clicked() { *p = [0.0; 4]; }
            ui.add(egui::Button::new(lucide_text('\u{e0f3}', 13.0).color(MUTED)).frame(false)).on_hover_text("Spacing tokens");
        });
    });
    ui.data_mut(|d| d.insert_temp(mode_id, each));
    if each {
        padding_editor(ui, p, &[]);
    } else {
        ui.horizontal(|ui| {
            let mut all = p[0];
            ui.spacing_mut().slider_width = (ui.available_width() - 110.0).max(60.0);
            if ui.add(egui::Slider::new(&mut all, 0.0..=100.0).show_value(false)).changed() { *p = [all.round(); 4]; }
            let mut v = p[0];
            if value_box(ui, (salt, "all"), &mut v) { *p = [v; 4]; }
        });
    }
}

/// FFTabClass.internalPropertyEditors (0xe23714): its label, and the icon with its
/// size, colour, alignment and margin.
fn tab_props(app: &mut FlowApp, ui: &mut Ui) {
    let parent = app.selected.and_then(|id| app.root().and_then(|r| r.parent_of(id))).map(|(p, _)| p);
    let theme = app.project.theme.clone();
    let q = app.prop_query.clone();
    let mut edit_label_style = false;
    let Some(n) = app.selected_node_mut() else { return };
    let id = n.id;
    let p = &mut n.props;
    section(ui, &q, "Label", "label text style", |ui| {
        row(ui, "Text", |ui| { ui.text_edit_singleline(&mut p.text); });
        edit_label_style = ui.button("Edit Label Style").on_hover_text("You can edit the label style from the TabBar properties. Click here to do so.").clicked();
    });
    section(ui, &q, "Icon", "icon size color align horizontally margin", |ui| {
        ui.label(RichText::new("Tab icon type, size, and color.").color(MUTED).size(12.0));
        row(ui, "Icon", |ui| {
            let mut has = !p.icon.is_empty();
            if ui.checkbox(&mut has, "").changed() {
                p.icon = if has { "add".into() } else { String::new() };
            }
            if has {
                icon_combo(ui, &format!("tab-icon{id}"), &mut p.icon);
            }
        });
        if !p.icon.is_empty() {
            row(ui, "Icon Size", |ui| { ui.add(egui::DragValue::new(&mut p.icon_size).range(4.0..=96.0)); });
            row(ui, "Icon Color", |ui| color_field(ui, ("tab-icon-color", id), &mut p.color, &theme, true));
            row(ui, "Align Horizontally", |ui| { toggle(ui, &mut p.icon_inline).on_hover_text("By default the icon is rendered above the label. Check this button to align it to the left instead."); });
            ui.label(RichText::new("Icon Margin").color(MUTED).size(12.0));
            padding_editor(ui, &mut p.padding, &[]);
        }
    });
    if edit_label_style {
        app.selected = parent;
    }
}

/// FFDataTableHeaderClass.internalPropertyEditors (0xd07194).
fn table_header_props(app: &mut FlowApp, ui: &mut Ui) {
    let q = app.prop_query.clone();
    let Some(n) = app.selected_node_mut() else { return };
    let p = &mut n.props;
    section(ui, &q, "Data Table Header Properties", "width sortable", |ui| {
        let mut fixed = p.width_mode == SizeMode::Fixed;
        row(ui, "Width", |ui| {
            if ui.checkbox(&mut fixed, "").on_hover_text("Use this to set an explicit width for your Data Table Header.").changed() {
                p.width_mode = if fixed { SizeMode::Fixed } else { SizeMode::Auto };
                if fixed && p.width <= 0.0 {
                    p.width = 100.0;
                }
            }
            if fixed {
                ui.add(egui::DragValue::new(&mut p.width).range(10.0..=2000.0));
            }
        });
        row(ui, "Sortable", |ui| {
            toggle(ui, &mut p.sortable).on_hover_text("Whether this column is sortable. If so, it will display a sort icon next to it.\nNOTE: You must handle sorting on your own by using the \"On Sort Changed\" action on the data table. This will not be taken care of automatically.");
        });
    });
}

/// An optional number as the captures' fields: a 30-high box, empty while unset.
fn optional_box(ui: &mut Ui, id: impl std::hash::Hash, value: &mut Option<f32>) {
    let key = ui.make_persistent_id(("optional-box", id));
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| value.map(|v| crate::shaders::dart_double(v as f64)).unwrap_or_default());
    let response = ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut text).vertical_align(egui::Align::Center));
    if response.changed() {
        *value = text.trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v >= 0.0);
    }
    if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
}

fn optional_number(ui: &mut Ui, value: &mut Option<f32>, default: f32) {
    let mut on = value.is_some();
    if ui.checkbox(&mut on, "").changed() {
        *value = on.then_some(default);
    }
    if let Some(v) = value.as_mut() {
        ui.add(egui::DragValue::new(v).range(0.0..=4000.0));
    }
}

/// FFPaginatedDataTableClass.internalPropertyEditors (0xd6eb40).
/// The data table's own sections, after Value Key (right/strips/datatable).
fn table_sections(ui: &mut Ui, q: &str, theme: &Theme, choices: &[crate::bindings::Choice], n: &mut Node) {
    let q = q.to_string();
    let theme = theme.clone();
    let choices = choices.to_vec();
    let id = n.id;
    let mut columns = crate::model::data_table_parts(n).0.len();
    section(ui, &q, "Paginated Data Table Properties", "columns rows paginated selectable paginator", |ui| {
        let props = &mut n.props;
        // right/live/datatable-0: three half-width boxes, the help texts as tooltips.
        let half = |ui: &Ui| (ui.available_width() / 2.0 - 4.0).max(80.0);
        crate::bindings::row(ui, "Number of Columns", Kind::PaginatedDataTable, id, &mut props.bindings, &choices, |ui| {
            let w = half(ui);
            ui.scope(|ui| { ui.set_max_width(w); number_box(ui, ("dt-columns", id), &mut columns); })
                .response.on_hover_text("If the number of Columns is set from a variable, this Data Table will generate its columns dynamically. Simply edit the first column in this Data Table to set how each column will look.\n\nTip: Use the \"Dynamic Column Index\" variable to show the right information for the given column.");
        });
        let dynamic = props.bindings.contains_key("num_columns");
        let t = &mut props.data_table;
        ui.add_space(4.0);
        ui.label(RichText::new("Number of Rows (Optional)").color(MUTED).size(12.5))
            .on_hover_text("Specify the total number of rows in order to indicate that more should be loaded. Otherwise, the total number of rows will be assumed to be the generated list length.");
        let mut total = t.num_rows.unwrap_or(0);
        let w = half(ui);
        ui.scope(|ui| {
            ui.set_max_width(w);
            let key = ui.make_persistent_id(("dt-rows", id));
            let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| if total == 0 { String::new() } else { total.to_string() });
            let r = ui.add_sized([w, 30.0], egui::TextEdit::singleline(&mut text).hint_text("Unset").vertical_align(egui::Align::Center));
            if r.changed() { total = text.trim().parse().unwrap_or(0); t.num_rows = (total > 0).then_some(total); }
            if r.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
        });
        ui.add_space(4.0);
        ui.label(RichText::new("UI Builder Number of Rows (Optional)").color(MUTED).size(12.5))
            .on_hover_text("In order to visualize, you can edit the number of rows to display in the builder (defaults to 4). This does not affect the actual application.");
        // Empty while it's the default 4, as the original's capture.
        let mut shown = if t.builder_rows == 4 { 0 } else { t.builder_rows };
        ui.scope(|ui| { ui.set_max_width(w); if number_box(ui, ("dt-builder-rows", id), &mut shown) { t.builder_rows = if shown == 0 { 4 } else { shown.min(50) }; } });
        // 0xd6f048: only when the columns come from a variable.
        if dynamic {
            let mut set = t.builder_columns.is_some();
            row(ui, "UI Builder Number of Columns (Optional)", |ui| {
                if ui.checkbox(&mut set, "").changed() {
                    t.builder_columns = set.then_some(4);
                }
                if let Some(v) = t.builder_columns.as_mut() {
                    ui.add(egui::DragValue::new(v).range(0..=50));
                }
            });
        }
        // Switches on their label's row; help in the tooltips (right/strips/datatable).
        switch_line(ui, "Paginated", false, &mut t.paginated).on_hover_text("Whether this table is paginated. Despite the name, this table works for non-paginated use cases as well.");
        switch_line(ui, "Selectable", false, &mut t.selectable).on_hover_text("Whether rows are selectable via a checkbox.");
        if t.selectable { switch_line(ui, "Rebuild Page on Select", false, &mut t.rebuild_on_select).on_hover_text("Whether to rebuild the page when a row is selected."); }
        switch_line(ui, "Hide Paginator", false, &mut t.hide_paginator).on_hover_text("Whether to hide the pagination widget at the bottom.");
        switch_line(ui, "Show First And Last Buttons", false, &mut t.show_first_last).on_hover_text("Whether to also show first and last page buttons alongside the previous and next buttons.");
    });
    if columns != crate::model::data_table_parts(n).0.len() {
        crate::extra::resize_table_columns(n, columns);
    }
    let (t, spec) = (&mut n.props.data_table, &mut n.props.spec);
    section(ui, &q, "Layout Properties", "width height row spacing", |ui| {
        // PX | % kept per size (spec "<key>_unit"), exported as a share of the screen.
        let unit = |spec: &std::collections::BTreeMap<String, String>, key: &str| spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%");
        let (mut pa, mut pb, mut pm) = (unit(spec, "table_width"), unit(spec, "table_height"), unit(spec, "min_width"));
        ui.columns(2, |cols| {
            size_cell(&mut cols[0], ("dt-w", id), "Table Width", &mut t.table_width, &mut pa, |_| {});
            size_cell(&mut cols[1], ("dt-h", id), "Table Height", &mut t.table_height, &mut pb, |_| {});
        });
        ui.scope(|ui| size_cell(ui, ("dt-min", id), "Min Width", &mut t.min_width, &mut pm, |_| {})).response
            .on_hover_text("The minimum width of the data table. If set and the contents exceed this width, the table will become horizontally scrollable.");
        for (key, on) in [("table_width", pa), ("table_height", pb), ("min_width", pm)] {
            if on { spec.insert(format!("{key}_unit"), "%".into()); } else { spec.remove(&format!("{key}_unit")); }
        }
        ui.columns(2, |cols| {
            row(&mut cols[0], "Header Row Height", |ui| { value_box(ui, ("dt-hrh", id), &mut t.heading_row_height); });
            row(&mut cols[1], "Data Row Height", |ui| { value_box(ui, ("dt-drh", id), &mut t.data_row_height); });
        });
        ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| { row(ui, "Column Spacing", |ui| { value_box(ui, ("dt-cs", id), &mut t.column_spacing); }); });
    });
    section(ui, &q, "Style Properties", "color row divider radius sort", |ui| {
        ui.columns(2, |cols| {
            row(&mut cols[0], "Header Row Color", |ui| color_chip(ui, ("dt-head", id), &mut t.heading_row_color, &theme, ColorRef::None));
            row(&mut cols[1], "Row Color", |ui| color_chip(ui, ("dt-row", id), &mut t.row_color, &theme, ColorRef::None));
        });
        ui.columns(2, |cols| {
            cols[0].scope(|ui| row(ui, "Alternate Row Color", |ui| color_chip(ui, ("dt-alt", id), &mut t.alternate_row_color, &theme, ColorRef::None))).response.on_hover_text("If set, the rows will alternate colors.");
            cols[1].scope(|ui| row(ui, "Sort Icon Color", |ui| color_chip(ui, ("dt-sort", id), &mut t.sort_icon_color, &theme, ColorRef::None))).response.on_hover_text("The color of the sort icon for any columns that are sortable.");
        });
        let mut radius = Some([t.border_radius; 4]);
        corner_radius_editor(ui, ("dt-radius", id), &mut radius);
        t.border_radius = radius.map(|r| r[0]).unwrap_or(0.0);
        switch_line(ui, "Add Horizontal Dividers", false, &mut t.add_horizontal_dividers);
        if t.add_horizontal_dividers {
            ui.columns(2, |cols| {
                row(&mut cols[0], "Color", |ui| color_chip(ui, ("dt-hdiv", id), &mut t.horizontal_divider_color, &theme, ColorRef::None));
                row(&mut cols[1], "Thickness", |ui| { value_box(ui, ("dt-hth", id), &mut t.horizontal_divider_thickness); });
            });
        }
        switch_line(ui, "Add Bottom Horizontal Divider", false, &mut t.add_bottom_divider).on_hover_text("Whether to also add the horizontal divider below the last row.");
        switch_line(ui, "Hide Default Dividers", false, &mut t.hide_default_dividers).on_hover_text("Whether to hide the default dividers typically present in the data table.");
        switch_line(ui, "Add Vertical Dividers", false, &mut t.add_vertical_dividers);
        if t.add_vertical_dividers {
            ui.columns(2, |cols| {
                row(&mut cols[0], "Color", |ui| color_chip(ui, ("dt-vdiv", id), &mut t.vertical_divider_color, &theme, ColorRef::None));
                row(&mut cols[1], "Thickness", |ui| { value_box(ui, ("dt-vth", id), &mut t.vertical_divider_thickness); });
            });
        }
    });
    // Only with Selectable on (right/strips/datatable shows none while it's off).
    if t.selectable { section(ui, &q, "Selectable Checkbox Properties", "checkbox fill border check", |ui| {
        row(ui, "Selected Fill Color", |ui| color_field(ui, ("dt-cbsf", id), &mut t.checkbox_selected_fill, &theme, false));
        row(ui, "Unselected Fill Color", |ui| color_field(ui, ("dt-cbuf", id), &mut t.checkbox_unselected_fill, &theme, false));
        row(ui, "Unselected Border Color", |ui| color_field(ui, ("dt-cbub", id), &mut t.checkbox_unselected_border, &theme, false));
        row(ui, "Selected Border Color", |ui| color_field(ui, ("dt-cbsb", id), &mut t.checkbox_selected_border, &theme, false));
        row(ui, "Check Color", |ui| color_field(ui, ("dt-cbc", id), &mut t.checkbox_check, &theme, false));
    }); }
}

/// FFListTileClass.internalPropertyEditors (0xd60b04), "Slidable Properties": the Slidable
/// switch turns a ListTile into a Slidable List Tile with one default action and back;
/// "Add Action" adds a default SlidableActionWidget (createDefaultSlidableActionWidget 0xd62af0).
fn slidable_properties(ui: &mut Ui, q: &str, n: &mut Node) {
    let q = q.to_string();
    let mut slidable = n.kind == Kind::SlidableListTile;
    let mut add = false;
    let id = n.id;
    // round14/slidable: the Slidable switch, then "Open Slidable" and "Add Action" side by side.
    section(ui, &q, "Slidable Properties", "slidable action add open", |ui| {
        switch_line(ui, "Slidable", false, &mut slidable).on_hover_text("Toggle whether this ListTile is slidable and add slidable actions.");
        if slidable {
            let open_id = egui::Id::new(("slidable-open", id));
            let open = ui.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
            ui.columns(2, |cols| {
                let button = |ui: &mut Ui, text: &str| ui.add_sized([ui.available_width(), 34.0], egui::Button::new(RichText::new(text).color(Color32::WHITE).strong()).fill(ACCENT).corner_radius(8));
                if button(&mut cols[0], "Open Slidable").clicked() { cols[0].ctx().data_mut(|d| d.insert_temp(open_id, !open)); }
                add = button(&mut cols[1], "Add Action").clicked();
            });
        }
    });
    if slidable != (n.kind == Kind::SlidableListTile) {
        if slidable {
            n.kind = Kind::SlidableListTile;
            n.children = vec![Node::new(Kind::SlidableActionWidget)];
        } else {
            n.kind = Kind::ListTile;
            n.children.clear();
        }
    } else if add {
        n.children.push(Node::new(Kind::SlidableActionWidget));
    }
}

/// FFSlidableActionWidgetClass.internalPropertyEditors (0xe18a8c).
fn slidable_action_props(app: &mut FlowApp, ui: &mut Ui) {
    let q = app.prop_query.clone();
    let theme = app.project.theme.clone();
    let Some(n) = app.selected_node_mut() else { return };
    let id = n.id;
    let p = &mut n.props;
    section(ui, &q, "Slidable Action Widget Properties", "text color icon", |ui| {
        ui.label(RichText::new("Appearance properties for this Slidable Action Widget.").color(MUTED).size(12.0));
        row(ui, "Text", |ui| { ui.text_edit_singleline(&mut p.text); });
        row(ui, "Color", |ui| color_field(ui, ("sa-color", id), &mut p.color, &theme, false));
        row(ui, "Icon", |ui| {
            let mut has = !p.icon.is_empty();
            if ui.checkbox(&mut has, "").changed() {
                p.icon = if has { "delete_outline_rounded".into() } else { String::new() };
            }
            if has {
                icon_combo(ui, &format!("sa-icon{id}"), &mut p.icon);
            }
        });
    });
}

/// FFChildSlotClass.internalPropertyEditors (0xce0940): "Preview Dimensions".
fn child_slot_props(app: &mut FlowApp, ui: &mut Ui) {
    let q = app.prop_query.clone();
    let Some(n) = app.selected_node_mut() else { return };
    let p = &mut n.props;
    section(ui, &q, "Preview Dimensions", "width height preview", |ui| {
        ui.label(RichText::new("Dimensions of the placeholder shown in the component editor").color(MUTED).size(12.0));
        row(ui, "Width", |ui| { ui.add(egui::DragValue::new(&mut p.width).range(1.0..=2000.0)); });
        row(ui, "Height", |ui| { ui.add(egui::DragValue::new(&mut p.height).range(1.0..=2000.0)); });
    });
}

fn widget_props(app: &mut FlowApp, ui: &mut Ui) {
    match app.selected_node().map(|n| n.kind) {
        Some(Kind::ChildSlot) => return child_slot_props(app, ui),
        Some(Kind::SlidableActionWidget) => return slidable_action_props(app, ui),
        Some(Kind::RichTextSpan) => return rich_text_span_props(app, ui),
        Some(Kind::Tab) => return tab_props(app, ui),
        Some(Kind::DataTableHeader) => return table_header_props(app, ui),
        Some(Kind::RichText) => rich_text_content(app, ui),
        Some(Kind::TabBar) => active_tab(app, ui),
        _ => {}
    }
    let theme = app.project.theme.clone();
    let mut binding_choices = crate::inspector::scoped_choices(app);
    if app.page().is_none() {
        crate::variable_sources::extend_widget_choices(app.root(), &mut binding_choices);
    }
    let vars: Vec<(String, VarType)> = app.project.app_state.iter().chain(app.project.constants.iter())
        .chain(app.page().into_iter().flat_map(|page| page.state.iter()))
        .filter(|v| !v.is_list).map(|v| (v.name.clone(), v.ty))
        .chain(app.project.env_values.iter().filter(|v|!v.private).map(|v|(format!("env.{}",v.name),v.ty))).collect();
    let comps: Vec<(u64, String)> = app.project.components.iter().map(|c| (c.id, c.name.clone())).collect();
    let component_definitions = app.project.components.clone();
    let spacing_tokens: Vec<(String, f32)> = crate::theme::token_rows(&app.project, "theme.spacing").into_iter()
        .filter_map(|r| Some((r.first()?.clone(), r.get(1)?.parse::<f32>().ok()?))).collect();
    let parent_kind = app
        .selected
        .and_then(|id| app.root().and_then(|r| r.parent_of(id)))
        .and_then(|(p, _)| app.root().and_then(|r| r.find(p)))
        .map(|n| n.kind);
    let sources = app.project.custom_code.clone();
    let custom_icons = crate::icon_picker::custom_icons(&app.project);
    let mut open_custom = None;
    let mut open_custom_flow = None;
    let q = app.prop_query.clone();
    let editing_component = matches!(app.editing, Editing::Component(_));
    let assets = app.project.assets.clone();
    let breakpoints = app.project.theme.breakpoints;
    let viewport_width = crate::screen::device_size(&app.current_device(), app.landscape).x;
    let media_directory = crate::media::storage_dir(app.path.as_deref());
    let mut imported_image = None;
    let mut image_error = None;
    let index_host = app.selected.and_then(|list| crate::actions::index_scroll_host(&app.project, list));
    let list_name = app.selected_node().map(|n| n.display_name()).unwrap_or_default();
    let Some(n) = app.selected_node_mut() else { return };
    // An empty page slot reads "Empty" (right/strips/conditionalbuilder).
    let child_names: Vec<String> = n.children.iter().map(|c| if c.kind == Kind::PlaceholderWidget { c.children.first().map(|g| g.display_name()).unwrap_or_default() } else { c.display_name() }).collect();
    // Sections read the kind for their ⓘ descriptions (section_info).
    ui.data_mut(|d| d.insert_temp(egui::Id::new("right_panel_kind"), n.kind.label().to_string()));
    crate::theme_widgets::selector(ui, &theme.widgets, n);
    let id = n.id;
    let k = n.kind;
    // A flex child (Flexible, Expanded, Spacer) can't sit in a scrolling Row or Column.
    let crashes_when_scrolled = n.children.iter().any(|c| c.props.flex > 0 || c.kind == Kind::Spacer);
    let mut layout_undone = false;
    // _startAtEndLockedTooltip (0xd64e7c) and "Cannot enable reordering when infinite scrolling is enabled."
    let paginated = n.inspector.backend.as_ref().is_some_and(|q| q.infinite_scroll);
    let mut bindings = n.props.bindings.clone();
    macro_rules! property_row {
        ($ui:expr, $label:expr, $add:expr) => {
            crate::bindings::row($ui, $label, k, id, &mut bindings, &binding_choices, $add)
        };
    }
    let p = &mut n.props;

    // The Text's priority field, above Visibility (right/text/t-top.png).
    if k == Kind::Text && matches_query(&q, "Text Properties text") {
        property_row!(ui, "Text", |ui| {
            if crate::custom::decode(&p.text).is_none() {
                ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut p.text).vertical_align(egui::Align::Center));
            }
        });
        let var_names: Vec<_> = vars.iter().map(|(n, _)| n.clone()).collect();
        if let Some(idx) = crate::custom::function_value_ui(ui, &mut p.text, &sources, &var_names) { open_custom = Some(idx); }
        ui.separator();
    }

    // "Active Page [Page 1]" above Visibility (right/strips/carousel, pageview, swipeablestack): the
    // page the canvas shows.
    if matches!(k, Kind::Carousel | Kind::PageView | Kind::SwipeableStack) && matches_query(&q, "Active Page") {
        ui.label(RichText::new("Active Page").font(FontId::new(13.5, crate::render::bold_family())).color(TEXT));
        let pages = n.children.len().max(1);
        let mut active: usize = n.props.spec.get("active_page").and_then(|v| v.parse().ok()).unwrap_or(0).min(pages - 1);
        dropdown(ui, &format!("Page {}", active + 1), |ui| {
            for i in 0..pages { if ui.selectable_label(active == i, format!("Page {}", i + 1)).clicked() { active = i; ui.close(); } }
        });
        if active == 0 { n.props.spec.remove("active_page"); } else { n.props.spec.insert("active_page".into(), active.to_string()); }
        ui.add_space(6.0);
        ui.separator();
    }
    let p = &mut n.props;
    section(ui, &q, "Visibility", "opacity animated hidden conditional responsive mobile tablet desktop", |ui| {
        // Conditional ⟶ Responsive ⟶ Opacity, as the live capture.
        let cond_id = ui.make_persistent_id(("conditional-visibility", id));
        let mut conditional = ui.data(|d| d.get_temp::<bool>(cond_id)).unwrap_or(!p.visible_if.is_empty());
        ui.horizontal(|ui| {
            let label = ui.add(egui::Label::new(RichText::new("Conditional").color(MUTED).size(12.5)).sense(Sense::click()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let changed = toggle(ui, &mut conditional).changed();
                if label.clicked() { conditional = !conditional; }
                if (changed || label.clicked()) && !conditional { p.visible_if.clear(); }
            });
        });
        ui.data_mut(|d| d.insert_temp(cond_id, conditional));
        // Measured on right/live/*-0: "Conditional" to "Responsive" 37 px, "Responsive" to
        // "Opacity" 32 px.
        ui.add_space(7.0);
        if conditional {
            property_row!(ui, "Show only if", |ui| {
                let shown = if p.visible_if.is_empty() { "Always".to_string() } else { p.visible_if.clone() };
                egui::ComboBox::from_id_salt(("vis", id)).selected_text(shown).show_ui(ui, |ui| {
                    ui.selectable_value(&mut p.visible_if, String::new(), "Always");
                    for (v, t) in &vars {
                        if *t == VarType::Boolean {
                            ui.selectable_value(&mut p.visible_if, v.clone(), v);
                        }
                    }
                });
            });
            if !p.visible_if.is_empty() { ui.checkbox(&mut p.show_in_builder, "Show in UI Builder"); }
        }
        // Projects saved with a hidden widget keep a way back.
        if !p.visible { property_row!(ui, "Visible", |ui| { ui.checkbox(&mut p.visible, "Visible"); }); }
        crate::responsive::visibility_ui(ui, &mut p.responsive_visibility, breakpoints, viewport_width);
        // Spacer has no Opacity (right/strips/spacer).
        if k != Kind::Spacer { crate::opacity::ui(ui, &mut p.opacity, &binding_choices); }
    });
    // round13/platform: "Platform › Platform Type" (Adaptive or Android) of the adaptive widgets.
    if matches!(k, Kind::Switch | Kind::SwitchListTile | Kind::Slider) {
        section(ui, &q, "Platform", "platform type adaptive android", |ui| {
            ui.label(RichText::new("Platform Type").color(MUTED).size(12.5));
            let f = &mut p.form;
            dropdown(ui, if f.platform_android { "Android" } else { "Adaptive" }, |ui| {
                for (android, label) in [(false, "Adaptive"), (true, "Android")] {
                    if ui.selectable_label(f.platform_android == android, label).clicked() { f.platform_android = android; ui.close(); }
                }
            });
        });
    }
    let bare_layout = matches!(k, Kind::Divider | Kind::VerticalDivider | Kind::Spacer);
    if !bare_layout && matches!(parent_kind, Some(Kind::Row) | Some(Kind::Column) | Some(Kind::Flex)) && k != Kind::Spacer && matches_query(&q, "Expansion flex expanded flexible") {
        // "Expansion ⓘ  [Flex]  [fold | unfold | move]" (right/hover/exp-*, i-exp).
        let vertical = parent_kind != Some(Kind::Row);
        let axis = if vertical { "vertical" } else { "horizontal" };
        ui.add_space(4.0);
        let row = ui.horizontal(|ui| {
            let title = ui.label(RichText::new("Expansion").font(FontId::new(13.5, crate::render::bold_family())).color(TEXT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let mode = if p.flex == 0 { 0 } else if p.flexible { 1 } else { 2 };
                    // Lucide fold / unfold / move, vertical in a Column and horizontal in a Row.
                    let glyphs = if vertical { ['\u{e43c}', '\u{e43e}', '\u{e1c7}'] } else { ['\u{e43b}', '\u{e43d}', '\u{e1c6}'] };
                    let tips = [format!("Default: don't fill the {axis} axis"), format!("Flexible: take up to the available {axis} space"), format!("Expanded: fill the {axis} space")];
                    for i in (0..3).rev() {
                        let (r, resp) = ui.allocate_exact_size(vec2(28.0, 26.0), Sense::click());
                        if mode == i { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x14, 0x15, 0x18)); }
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyphs[i].to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if mode == i { TEXT } else { MUTED });
                        if resp.on_hover_text(&tips[i]).clicked() {
                            match i { 0 => { p.flex = 0; p.flexible = false; } 1 => { p.flex = p.flex.max(1); p.flexible = true; } _ => { p.flex = p.flex.max(1); p.flexible = false; } }
                        }
                    }
                });
                // "Flex" stays a hint while the widget doesn't flex.
                let key = ui.make_persistent_id(("expansion-flex", id));
                let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| if p.flex > 1 { p.flex.to_string() } else { String::new() });
                let response = ui.add_enabled(p.flex > 0, egui::TextEdit::singleline(&mut text).hint_text("Flex").desired_width(40.0).vertical_align(egui::Align::Center).min_size(vec2(54.0, 30.0)));
                let response = if p.flex > 0 { response } else { response.on_disabled_hover_text("Disabled.\nOnly applicable when Expansion is set to Flexible or Expanded.") };
                if response.changed() { if let Ok(v) = text.trim().parse::<u32>() { if (1..=99).contains(&v) { p.flex = v as _; } } }
                if response.has_focus() { ui.data_mut(|d| d.insert_temp(key, text)); } else { ui.data_mut(|d| d.remove::<String>(key)); }
            });
            title
        });
        let title = row.inner;
        title_info(ui, row.response.rect, ui.rect_contains_pointer(row.response.rect), title.rect.width(), "If multiple widgets inside a Row/Column are Expanded, the \"Flex\" dictates the amount of space each widget takes up.\nFor example, if widget A has Flex = 1 and widget B has Flex = 2, then A will be given 1/3 of the available space, and B will be given 2/3 of it.");
        ui.separator();
    }
    if !bare_layout {
    section(ui, &q, "Padding", "padding spacing", |ui| {
        padding_editor(ui, &mut p.padding, &spacing_tokens);
        ui.add_space(4.0);
        animated_placeholder(ui, "Add Animated Padding");
    });
    section(ui, &q, "Alignment", "alignment position padding & alignment", |ui| {
        align_grid(ui, &mut p.align);
        animated_placeholder(ui, "Add Animated Alignment");
    });
    section(ui, &q, "Value Key", "testing key identifier", |ui| {
        ui.add(egui::TextEdit::singleline(&mut n.inspector.testing_key).desired_width(f32::INFINITY));
    });
    }
    // List tiles: "Slidable Properties" follows Value Key (right/strips/listtile).
    if matches!(k, Kind::ListTile | Kind::SlidableListTile) {
        p.bindings = bindings.clone();
        slidable_properties(ui, &q, n);
        bindings = n.props.bindings.clone();
    }
    if k == Kind::PaginatedDataTable {
        n.props.bindings = bindings.clone();
        table_sections(ui, &q, &theme, &binding_choices, n);
        bindings = n.props.bindings.clone();
    }
    let p = &mut n.props;
    let k = n.kind;

    if k == Kind::ListView {
        let lv = &mut p.list_view;
        section(ui, &q, "Empty List Widget", "empty list widget component image", |ui| {
            switch_line(ui, "Show Empty List Widget", false, &mut lv.show_empty);
            if lv.show_empty {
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
                    let current = comps.iter().find(|(cid, _)| *cid == lv.empty_component).map(|(_, name)| name.clone()).unwrap_or_default();
                    dropdown(ui, &current, |ui| {
                        for (cid, name) in &comps { if ui.selectable_value(&mut lv.empty_component, *cid, name).clicked() { ui.close(); } }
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
        });
    }

    // TextField: Width and Min / Max Lines in an untitled group first (tf-0.png).
    if k == Kind::TextField && matches_query(&q, "Width Min Lines Max Lines") {
        property_row!(ui, "Width", |ui| size_mode(ui, "w", &mut p.width_mode, &mut p.width));
        let fields = &mut n.inspector.widget_fields;
        ui.columns(2, |cols| {
            for (col, key, label) in [(0, "minLines", "Min Lines"), (1, "maxLines", "Max Lines")] {
                cols[col].label(RichText::new(label).color(MUTED).size(12.5));
                let mut value = fields.get(key).and_then(|i| i.value.parse::<f32>().ok());
                let before = value;
                optional_box(&mut cols[col], (key, id), &mut value);
                if value != before {
                    match value { Some(v) => { fields.insert(key.into(), crate::bindings::Input::literal(VarType::Integer, &format!("{}", v.round() as i64))); } None => { fields.remove(key); } }
                }
            }
        });
        ui.add_space(6.0);
        ui.separator();
    }
    // RichText, Markdown and Chart rows follow Value Key without a title (right/strips).
    // The audio player's sections start right after Value Key (right/live/audioplayer-0: "Audio Options").
    let title = if matches!(k, Kind::RichText | Kind::Markdown | Kind::Chart | Kind::ToggleIcon | Kind::AudioPlayer) { format!("\0{} Properties", k.label()) } else if let Some(t) = crate::widget_specs::title(k) { t.to_string() } else if matches!(k, Kind::ChoiceChips | Kind::DropDown | Kind::RadioButton | Kind::CheckboxGroup) { "Define Options".to_string() } else if k == Kind::GridView { "GridView Properties".to_string() } else if k == Kind::Tooltip { "Tooltip Properties".to_string() } else if k == Kind::RatingBar { "Rating Bar Properties".to_string() } else if k == Kind::CountController { "Count Controller Properties".to_string() } else if k == Kind::CheckboxListTile { "Checkbox List Tile Properties".to_string() } else if k == Kind::SwitchListTile { "Switch List Tile Properties".to_string() } else if k == Kind::ListTile { "Style Properties".to_string() } else if k == Kind::IconButton { "Button Default Style".to_string() } else if k == Kind::ProgressBar { "Progress Bar Properties".to_string() } else if k == Kind::Image || k == Kind::CircleImage { "Image".to_string() } else if k == Kind::Signature { "Signature".to_string() } else if k == Kind::Button { "Button Text".to_string() } else if k == Kind::TextField { "Text Field Properties".to_string() } else if k == Kind::PageView { "Page View Properties".to_string() } else if matches!(k, Kind::RichText | Kind::Markdown | Kind::Chart) { format!("\0{} Properties", k.label()) } else if k == Kind::ConditionalBuilder { "Conditional Builder Properties".to_string() } else if k == Kind::AspectRatio { "Aspect Ratio".to_string() } else if k == Kind::Timer { "Timer".to_string() } else { format!("{} Properties", k.label()) };
    if k == Kind::TabBar {
        tab_bar_sections(ui, &q, id, p, &theme, &mut bindings, &binding_choices);
    }
    if !matches!(k, Kind::TabBar | Kind::PaginatedDataTable) { section(ui, &q, &title, "text style color icon value options", |ui| match k {
        Kind::PinCode | Kind::CheckboxGroup | Kind::CreditCardForm | Kind::Calendar | Kind::LanguageSelector | Kind::AudioPlayer
        | Kind::VideoPlayer | Kind::YoutubePlayer | Kind::MediaDisplay | Kind::PdfViewer | Kind::WebView | Kind::GoogleMap | Kind::StaticMap
        | Kind::PlacePicker | Kind::Barcode | Kind::Chart | Kind::Expandable | Kind::RiveAnimation | Kind::LottieAnimation
        | Kind::SwipeableStack | Kind::Draggable | Kind::MouseRegion | Kind::FlippableCard | Kind::Transform | Kind::StickyHeader => {
            // Specialised widgets (widget_specs.rs, captures of the test page).
            if k == Kind::PinCode {
                // "Pin Length ⚙" (right/strips/pincode): its variable is exported through "columns".
                crate::bindings::row_keyed(ui, "Pin Length", id, "columns", VarType::Integer, &mut bindings, &binding_choices, |ui| { number_box(ui, ("pin-length", id), &mut p.columns); });
            }
            if k == Kind::Expandable {
                property_row!(ui, "Header", |ui| {
                    ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut p.text).vertical_align(egui::Align::Center));
                });
            }
            if k == Kind::CheckboxGroup {
                // "Define Options" and "Initially Selected" (right/checkboxgroup).
                // Options as "Option N ⚙ 文A" (right/strips/checkboxgroup), or a list variable (⚙ on the title).
                let accent = Color32::from_rgb(0xF0, 0x9A, 0x6A);
                if !options_from_variable(ui, id, &mut bindings, &binding_choices) {
                    let mut remove = None;
                    for i in 0..p.options.len() {
                        if option_field(ui, id, i, &mut p.options[i], &mut bindings, &binding_choices) { remove = Some(i); }
                    }
                    if let Some(i) = remove { p.options.remove(i); }
                    if ui.add(egui::Label::new(RichText::new("Add Option").font(FontId::new(13.5, crate::render::bold_family())).color(accent)).sense(Sense::click())).clicked() {
                        p.options.push(format!("Option {}", p.options.len() + 1));
                    }
                }
                ui.separator();
                ui.label(RichText::new("Initially Selected").font(FontId::new(13.5, crate::render::bold_family())).color(TEXT));
                let mut picked: Vec<String> = p.spec.get("initial").map(|s| s.split('\n').filter(|s| !s.is_empty()).map(String::from).collect()).unwrap_or_default();
                let before = picked.clone();
                let mut drop = None;
                for (i, value) in picked.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        ui.allocate_ui(vec2(ui.available_width() - 30.0, 32.0), |ui| {
                            let current = value.clone();
                            dropdown(ui, &current, |ui| { for o in &p.options { if ui.selectable_label(current == *o, o).clicked() { *value = o.clone(); ui.close(); } } });
                        });
                        if ui.add(egui::Button::new(lucide_text(LUCIDE_X, 13.0).color(MUTED)).frame(false)).clicked() { drop = Some(i); }
                    });
                }
                if let Some(i) = drop { picked.remove(i); }
                if ui.add(egui::Label::new(RichText::new("Add Selected").font(FontId::new(13.5, crate::render::bold_family())).color(accent)).sense(Sense::click())).clicked() {
                    if let Some(first) = p.options.iter().find(|o| !picked.contains(o)) { picked.push(first.clone()); }
                }
                if picked != before { p.spec.insert("initial".into(), picked.join("\n")); }
                ui.separator();
            }
            if k == Kind::Chart {
                chart_series_ui(ui, id, p, &theme, &mut bindings, &binding_choices, &custom_icons, &spacing_tokens);
            } else {
                spec_ui(ui, k, id, p, &theme, &mut bindings, &binding_choices, &custom_icons, &spacing_tokens, 0..usize::MAX);
            }
        }
        Kind::Text | Kind::TextField => {
            if k == Kind::TextField {
                property_row!(ui, "Initial Value", |ui| {
                    ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut p.text_field.initial_value).vertical_align(egui::Align::Center));
                });
            }
            property_row!(ui, "Theme Text Style", |ui| style_combo(ui, ("st", id), &mut p.style, &theme));
            {
                // The original's text block (right/strips/text): Font Family and Font Weight as the
                // panel's dropdowns, the weight following the style (400 is the export's "unset"),
                // Styling as a segmented bar.
                let style_def = theme.styles.iter().find(|s| s.name == p.style).cloned();
                let b = &mut p.button;
                ui.label(RichText::new("Font Family").color(MUTED).size(12.5));
                let family = if b.font_family.is_empty() { "Primary Family".to_string() } else { b.font_family.clone() };
                dropdown(ui, &family, |ui| {
                    if ui.selectable_label(b.font_family.is_empty(), "Primary Family").clicked() { b.font_family.clear(); ui.close(); }
                    for name in crate::left::FONTS { if ui.selectable_label(b.font_family == *name, *name).clicked() { b.font_family = name.to_string(); ui.close(); } }
                });
                ui.columns(2, |cols| {
                    cols[0].label(RichText::new("Font Weight").color(MUTED).size(12.5));
                    let theme_weight = if style_def.as_ref().is_some_and(|s| s.bold) { 600 } else { 400 };
                    let shown = if p.bold { 600 } else if matches!(b.font_weight, 0 | 400) { theme_weight } else { b.font_weight };
                    let mut weight = shown;
                    dropdown(&mut cols[0], &font_weight_label(shown), |ui| {
                        for w in [100u16, 200, 300, 400, 500, 600, 700, 800, 900] { if ui.selectable_value(&mut weight, w, font_weight_label(w)).clicked() { ui.close(); } }
                    });
                    if weight != shown { p.bold = false; b.font_weight = weight; }
                    cols[1].label(RichText::new("Styling").color(MUTED).size(12.5));
                    egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(&mut cols[1], |ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        ui.horizontal(|ui| {
                            for (glyph, tip, value) in [('\u{e0fb}', "Italic", &mut p.italic), ('\u{e19a}', "Underline", &mut p.underline), ('\u{e177}', "Strikethrough", &mut b.strikethrough)] {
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
            // Font Size, Line Height, Letter Spacing and Max Lines carry ⚙; an unset size shows the
            // style's (right/strips/text).
            let style_size = theme.styles.iter().find(|s| s.name == p.style).map(|s| s.size).unwrap_or(14.0);
            let (b, ch) = (&mut bindings, &binding_choices);
            let (font_size, text_color) = (&mut p.font_size, &mut p.color);
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Font Size", id, "font_size", VarType::Double, b, ch, |ui| {
                    let mut shown = if *font_size > 0.0 { *font_size } else { style_size };
                    if number_box(ui, ("font-size", id), &mut shown) && shown != style_size { *font_size = shown; }
                });
                crate::bindings::row_keyed(&mut cols[1], "Text Color", id, "color", VarType::Color, b, ch, |ui| color_chip(ui, ("tc", id), text_color, &theme, ColorRef::theme("Primary Text")));
            });
            {
                let bt = &mut p.button;
                ui.columns(2, |cols| {
                    crate::bindings::row_keyed(&mut cols[0], "Line Height", id, "line_height", VarType::Double, b, ch, |ui| { number_box(ui, ("line-height", id), &mut bt.line_height); });
                    crate::bindings::row_keyed(&mut cols[1], "Letter Spacing", id, "letter_spacing", VarType::Double, b, ch, |ui| { number_box(ui, ("letter-spacing", id), &mut bt.letter_spacing); });
                });
            }
            ui.columns(2, |cols| {
                cols[0].label(RichText::new("Text Align").color(MUTED).size(12.5));
                egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(&mut cols[0], |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for (a, glyph, tip) in [(TextAlignment::Start, '\u{e185}', "Left"), (TextAlignment::Center, '\u{e182}', "Center"), (TextAlignment::End, '\u{e183}', "Right"), (TextAlignment::Justify, '\u{e184}', "Justify")] {
                            let on = p.text_align == a;
                            let (r, resp) = ui.allocate_exact_size(vec2(28.0, 24.0), Sense::click());
                            if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x2C, 0x2E, 0x34)); }
                            ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), if on { TEXT } else { MUTED });
                            if resp.on_hover_text(tip).clicked() { p.text_align = a; }
                        }
                    });
                });
                if k == Kind::Text && p.text_gradient.is_none() {
                    let max_lines = &mut p.max_lines;
                    crate::bindings::row_keyed(&mut cols[1], "Max Lines", id, "max_lines", VarType::Integer, b, ch, |ui| { number_box(ui, ("max-lines", id), max_lines); });
                }
            });
            {
                let b = &mut p.button;
                ui.label(RichText::new("Shadows").strong().size(13.0));
                let mut remove = None;
                for (i, shadow) in b.text_shadows.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        for (k, label) in ["x", "y", "blur"].iter().enumerate() {
                            ui.label(RichText::new(*label).color(MUTED).size(11.0));
                            ui.add(egui::DragValue::new(&mut shadow[k]).range(if k == 2 { 0.0..=100.0 } else { -50.0..=50.0 }));
                        }
                        if ui.small_button("×").clicked() { remove = Some(i); }
                    });
                }
                if let Some(i) = remove { b.text_shadows.remove(i); }
                if crate::settings_ui::outlined(ui, Some('\u{e13d}'), "Add Shadow", 30.0).clicked() { b.text_shadows.push([2.0, 2.0, 4.0]); }
            }
            if k == Kind::Text && p.text_gradient.is_none() {
                // TextProperties.build (0x24bb58c): "Auto Size", then "Min Font Size".
                switch_line(ui, "Auto Size", false, &mut p.auto_size);
                if p.auto_size {
                    // DoubleValueProperty with no starting value (0x24bbdb0): empty until typed.
                    property_row!(ui, "Min Font Size", |ui| {
                        let key = egui::Id::new(("min-font-size", id));
                        let mut text = ui.data_mut(|d| d.get_temp::<String>(key)).unwrap_or_else(|| p.min_font_size.map(|v| crate::shaders::dart_double(v as f64)).unwrap_or_default());
                        if ui.add(egui::TextEdit::singleline(&mut text).hint_text("Unset").desired_width(80.0)).changed() {
                            p.min_font_size = text.trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0);
                        }
                        ui.data_mut(|d| d.insert_temp(key, text));
                    });
                    ui.label(RichText::new("The minimum font size this text will shrink to when there is insufficient space.  Note: The \"maximum\" font size is the font size set above.").color(MUTED).size(11.0));
                }
            }
            // TextProperties.build (0x24bc0d8).
            // A full-width dropdown, as the original (right/strips/text).
            ui.label(RichText::new("Text Overflow Replacement").color(MUTED).size(12.5)).on_hover_text("How overflowing text should be handled.\n\n- Clip: Clip the overflowing text to fit its container.\n- Ellipsis: Use an ellipsis (…) to indicate that the text has overflowed.\n- Fade: Fade the overflowing text to transparent.\n- Visible: Render overflowing text outside of its container.");
            let shown = p.text_overflow.map(|m| m.label()).unwrap_or("Unspecified");
            dropdown(ui, shown, |ui| {
                if ui.selectable_label(p.text_overflow.is_none(), "Unspecified").clicked() { p.text_overflow = None; ui.close(); }
                for mode in TextOverflowMode::ALL {
                    if ui.selectable_label(p.text_overflow == Some(mode), mode.label()).clicked() { p.text_overflow = Some(mode); ui.close(); }
                }
            });
            if k == Kind::Text {
            // FFTextClass.internalPropertyEditors (0xe28730).
            switch_line(ui, "Selectable", false, &mut p.selectable).on_hover_text("Whether to make the text selectable");
            // FFTextClass.internalPropertyEditors (0xe28730): the gradient, then the animation.
            ui.separator();
            {
                // "Gradient", its copy and gradient icons, then the switch (right/strips/text).
                let mut on = p.text_gradient.is_some();
                let before = on;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Gradient").font(FontId::new(13.5, crate::render::bold_family())).color(TEXT))
                        .on_hover_text("Text gradient color properties.  Note: This disables text Auto Size and doesn't allow using Max Lines.");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        toggle(ui, &mut on);
                        ui.add_space(6.0);
                        ui.label(lucide_text('\u{e1dd}', 14.0).color(MUTED)).on_hover_text("Gradient colors");
                        ui.label(lucide_text('\u{e09e}', 14.0).color(MUTED)).on_hover_text("Copy");
                    });
                });
                if on != before { crate::model::set_text_gradient(p, on); }
            }
            if let Some(gradient) = p.text_gradient.as_mut() {
                property_row!(ui, "Type", |ui| {
                    egui::ComboBox::from_id_salt(("text-grad-type", id)).selected_text(if gradient.radial { "Radial" } else { "Linear" }).show_ui(ui, |ui| {
                        ui.selectable_value(&mut gradient.radial, false, "Linear");
                        ui.selectable_value(&mut gradient.radial, true, "Radial");
                    }).response.on_hover_text("Choose the type of text gradient");
                });
                if gradient.radial {
                    property_row!(ui, "Radius", |ui| { ui.add(egui::DragValue::new(&mut gradient.radius).speed(0.05)); });
                } else {
                    property_row!(ui, "Direction", |ui| {
                        egui::ComboBox::from_id_salt(("text-grad-dir", id)).selected_text(format!("{:?}", gradient.direction).to_uppercase()).show_ui(ui, |ui| {
                            for d in GradientDirection::ALL {
                                ui.selectable_value(&mut gradient.direction, d, format!("{d:?}").to_uppercase());
                            }
                        }).response.on_hover_text("From where to start the text color gradient");
                    });
                }
                let mut remove = None;
                for (i, c) in gradient.colors.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        color_field(ui, ("text-grad-color", id, i), c, &theme, false);
                        if ui.small_button("×").clicked() { remove = Some(i); }
                    });
                }
                if let Some(i) = remove { gradient.colors.remove(i); }
                if ui.button("Add Color").clicked() { gradient.colors.push(ColorRef::theme("Tertiary")); }
            }
            if p.text_gradient.is_some() {
                ui.label(RichText::new("Turn off gradient to enable animation.").color(MUTED).size(11.0));
            } else if p.auto_size {
                ui.label(RichText::new("Turn off auto size to enable animation.").color(MUTED).size(11.0));
            } else {
                ui.separator();
                let mut on = p.text_animation.is_some();
                if switch_line(ui, "Animate Changes", false, &mut on).on_hover_text("Whether to animate changes to the text. Any changes to the text, like the font color, size, style, and weight, will be automatically animated").changed() {
                    p.text_animation = on.then(TextAnimation::default);
                }
            }
            if let Some(animation) = p.text_animation.as_mut() {
                // SliderOptions 0-3000 (0xe29bf4).
                property_row!(ui, "Animation Duration (ms)", |ui| {
                    ui.add(egui::Slider::new(&mut animation.duration_ms, 0.0..=3000.0).step_by(1.0));
                });
                property_row!(ui, "Animation Curve", |ui| {
                    let shown = animation.curve.clone().unwrap_or_else(|| "Unset".into());
                    egui::ComboBox::from_id_salt(("text-anim-curve", id)).selected_text(shown).show_ui(ui, |ui| {
                        for curve in crate::actions::CURVE_CHOICES {
                            let value = (*curve != "Unset").then(|| curve.to_string());
                            ui.selectable_value(&mut animation.curve, value, *curve);
                        }
                    }).response.on_hover_text("Curves dictate how the animation behaves over the specified duration. FlutterFlow Studio only displays the most common animation curves, and defaults to the most common Ease-In-Out animation curve.\n\nDetails of each animation curve are listed here: https://api.flutter.dev/flutter/animation/Curves-class.html");
                });
            }
            }
        }
        Kind::Button => {
            // "Button Text" (right/strips/button): Text ⚙ 文A, the theme style, Font Family and
            // Font Weight dropdowns, Styling, Font Size | Text Color and Line Height | Letter
            // Spacing with ⚙, Shadows, Text Overflow Replacement.
            text_with_translate(ui, id, "text", &mut bindings, &binding_choices, &mut p.text);
            property_row!(ui, "Theme Text Style", |ui| style_combo(ui, ("bs", id), &mut p.style, &theme));
            let style_def = theme.styles.iter().find(|s| s.name == p.style).cloned();
            let b = &mut p.button;
            ui.label(RichText::new("Font Family").color(MUTED).size(12.5));
            let family = if b.font_family.is_empty() { String::new() } else { b.font_family.clone() };
            dropdown(ui, &family, |ui| {
                if ui.selectable_label(b.font_family.is_empty(), "Theme font").clicked() { b.font_family.clear(); ui.close(); }
                for name in crate::left::FONTS { if ui.selectable_label(b.font_family == *name, *name).clicked() { b.font_family = name.to_string(); ui.close(); } }
            });
            ui.columns(2, |cols| {
                cols[0].label(RichText::new("Font Weight").color(MUTED).size(12.5));
                let theme_weight = if style_def.as_ref().is_some_and(|s| s.bold) { 600 } else { 400 };
                let shown = if matches!(b.font_weight, 0) { theme_weight } else { b.font_weight };
                let mut weight = shown;
                dropdown(&mut cols[0], &font_weight_label(shown), |ui| {
                    for w in [100u16, 200, 300, 400, 500, 600, 700, 800, 900] { if ui.selectable_value(&mut weight, w, font_weight_label(w)).clicked() { ui.close(); } }
                });
                if weight != shown { b.font_weight = weight; }
                cols[1].label(RichText::new("Styling").color(MUTED).size(12.5));
                egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(&mut cols[1], |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    ui.horizontal(|ui| {
                        for (glyph, tip, value) in [('\u{e0fb}', "Italic", &mut p.italic), ('\u{e19a}', "Underline", &mut p.underline), ('\u{e177}', "Strikethrough", &mut b.strikethrough)] {
                            let on = *value;
                            let (r, resp) = ui.allocate_exact_size(vec2(32.0, 26.0), Sense::click());
                            if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x14, 0x15, 0x18)); }
                            ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if on { TEXT } else { MUTED });
                            if resp.on_hover_text(tip).clicked() { *value = !on; }
                        }
                    });
                });
            });
            let (bd, ch) = (&mut bindings, &binding_choices);
            let (font_size, text_color) = (&mut p.font_size, &mut p.color);
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Font Size", id, "font_size", VarType::Double, bd, ch, |ui| { number_box(ui, ("font-size", id), font_size); });
                crate::bindings::row_keyed(&mut cols[1], "Text Color", id, "color", VarType::Color, bd, ch, |ui| color_chip(ui, ("bt", id), text_color, &theme, ColorRef::theme("Primary Background")));
            });
            let b = &mut p.button;
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Line Height", id, "line_height", VarType::Double, bd, ch, |ui| { number_box(ui, ("line-height", id), &mut b.line_height); });
                crate::bindings::row_keyed(&mut cols[1], "Letter Spacing", id, "letter_spacing", VarType::Double, bd, ch, |ui| { number_box(ui, ("letter-spacing", id), &mut b.letter_spacing); });
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Shadows").font(FontId::new(13.0, crate::render::bold_family())).color(TEXT));
            let mut remove = None;
            for (i, shadow) in b.text_shadows.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("x").color(MUTED).size(11.0));
                    ui.add(egui::DragValue::new(&mut shadow[0]).range(-50.0..=50.0));
                    ui.label(RichText::new("y").color(MUTED).size(11.0));
                    ui.add(egui::DragValue::new(&mut shadow[1]).range(-50.0..=50.0));
                    ui.label(RichText::new("blur").color(MUTED).size(11.0));
                    ui.add(egui::DragValue::new(&mut shadow[2]).range(0.0..=100.0));
                    if ui.small_button("×").clicked() { remove = Some(i); }
                });
            }
            if let Some(i) = remove { b.text_shadows.remove(i); }
            if crate::settings_ui::outlined(ui, Some('\u{e13d}'), "Add Shadow", 30.0).clicked() { b.text_shadows.push([2.0, 2.0, 4.0]); }
            ui.label(RichText::new("Text Overflow Replacement").color(MUTED).size(12.5));
            let shown = p.text_overflow.map(|m| m.label()).unwrap_or("Unspecified");
            dropdown(ui, shown, |ui| {
                if ui.selectable_label(p.text_overflow.is_none(), "Unspecified").clicked() { p.text_overflow = None; ui.close(); }
                for mode in TextOverflowMode::ALL { if ui.selectable_label(p.text_overflow == Some(mode), mode.label()).clicked() { p.text_overflow = Some(mode); ui.close(); } }
            });
        }
        Kind::ToggleIcon => {
            // right/strips/toggleicon: no section title; Toggle Value ⚙ ("Unset" in red until a
            // variable is set), Display Value (in UI Builder) (the state the canvas shows), then
            // "On / Off Icon Properties ⚙" with the icon, Icon Size ⚙ and Icon Color ⚙.
            crate::bindings::row_keyed(ui, "Toggle Value", id, "checked", VarType::Boolean, &mut bindings, &binding_choices, |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
                ui.painter().rect_stroke(rect, 8, Stroke::new(1.0, BORDER), StrokeKind::Inside);
                ui.painter().text(rect.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, "Unset", FontId::proportional(13.0), Color32::from_rgb(0xFF, 0x59, 0x63));
            });
            switch_line(ui, "Display Value (in UI Builder)", false, &mut p.checked);
            for on_side in [true, false] {
                let (title, icon_key, size_key, color_key) = if on_side { ("On Icon Properties", "icon", "icon_size", "color") } else { ("Off Icon Properties", "off_icon", "off_icon_size", "off_icon_color") };
                let open = sub_section(ui, "", title);
                if let Some((r, w)) = ui.data(|d| d.get_temp::<(egui::Rect, f32)>(egui::Id::new("sub_section_head"))) {
                    let at = egui::Rect::from_min_size(egui::pos2(r.left() + w + 4.0, r.top() + 1.0), vec2(22.0, r.height() - 2.0));
                    crate::bindings::variable_button_at(ui, at, title, id, icon_key, VarType::String, &mut bindings, &binding_choices);
                }
                if !open { continue; }
                ui.label(RichText::new("Icon").color(MUTED).size(12.5));
                let (b, ch) = (&mut bindings, &binding_choices);
                if on_side {
                    crate::icon_picker::button(ui, ("icon", id), &mut p.icon, &custom_icons);
                    let (size, color) = (&mut p.icon_size, &mut p.color);
                    ui.columns(2, |cols| {
                        crate::bindings::row_keyed(&mut cols[0], "Icon Size", id, size_key, VarType::Double, b, ch, |ui| { number_box(ui, ("icon-size", id), size); });
                        crate::bindings::row_keyed(&mut cols[1], "Icon Color", id, color_key, VarType::Color, b, ch, |ui| color_chip(ui, ("icc", id), color, &theme, ColorRef::None));
                    });
                } else {
                    let f = &mut p.form;
                    let mut off = if f.off_icon.is_empty() { crate::render::toggle_off_icon(&p.icon) } else { f.off_icon.clone() };
                    if crate::icon_picker::button(ui, ("off-icon", id), &mut off, &custom_icons) { f.off_icon = off; }
                    let mut size = f.off_icon_size.unwrap_or(p.icon_size);
                    let off_color = &mut f.off_icon_color;
                    let mut size_changed = false;
                    ui.columns(2, |cols| {
                        crate::bindings::row_keyed(&mut cols[0], "Icon Size", id, size_key, VarType::Double, b, ch, |ui| { size_changed = number_box(ui, ("off-size", id), &mut size); });
                        crate::bindings::row_keyed(&mut cols[1], "Icon Color", id, color_key, VarType::Color, b, ch, |ui| color_chip(ui, ("off-color", id), off_color, &theme, ColorRef::None));
                    });
                    if size_changed { f.off_icon_size = Some(size); }
                }
            }
        }
        Kind::Icon => {
            // "Icon Properties ⚙" (the icon from a variable), Icon Size ⚙ | Icon Color ⚙ (right/strips/icon).
            title_variable_button(ui, "Icon", id, "icon", VarType::String, &mut bindings, &binding_choices);
            ui.label(RichText::new("Icon").color(MUTED).size(12.5));
            crate::icon_picker::button(ui, ("icon", id), &mut p.icon, &custom_icons);
            ui.add_space(2.0);
            let (b, ch) = (&mut bindings, &binding_choices);
            let (size, color) = (&mut p.icon_size, &mut p.color);
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Icon Size", id, "icon_size", VarType::Double, b, ch, |ui| { number_box(ui, ("icon-size", id), size); });
                crate::bindings::row_keyed(&mut cols[1], "Icon Color", id, "color", VarType::Color, b, ch, |ui| color_chip(ui, ("icc", id), color, &theme, ColorRef::None));
            });
        }
        Kind::IconButton => {
            // Button Default Style (right/iconbutton): Button Size, Fill Color, Border Color |
            // Border Width, Border Radius.
            // right/strips/iconbutton: Button Size ⚙ with PX | % and ∞, then every row with ⚙.
            let (b, ch) = (&mut bindings, &binding_choices);
            let mut size = Some(p.width);
            let mut percent = p.spec.get("width_unit").is_some_and(|u| u == "%");
            if size_cell(ui, ("ib-size", id), "Button Size", &mut size, &mut percent, |ui| crate::bindings::variable_button(ui, "Button Size", id, "width", VarType::Double, b, ch)) {
                if let Some(v) = size.filter(|v| v.is_finite()) { p.width = v; }
                if percent { p.spec.insert("width_unit".into(), "%".into()); } else { p.spec.remove("width_unit"); }
            }
            let (fill, border, border_width, radius) = (&mut p.fill, &mut p.border_color, &mut p.border_width, &mut p.radius);
            ui.columns(2, |cols| { crate::bindings::row_keyed(&mut cols[0], "Fill Color", id, "fill", VarType::Color, b, ch, |ui| color_chip(ui, ("ibf", id), fill, &theme, ColorRef::None)); });
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Border Color", id, "border_color", VarType::Color, b, ch, |ui| color_chip(ui, ("ibb", id), border, &theme, ColorRef::None));
                crate::bindings::row_keyed(&mut cols[1], "Border Width", id, "border_width", VarType::Double, b, ch, |ui| { number_box(ui, ("ib-bw", id), border_width); });
            });
            ui.columns(2, |cols| { crate::bindings::row_keyed(&mut cols[0], "Border Radius", id, "radius", VarType::Double, b, ch, |ui| { number_box(ui, ("ib-radius", id), radius); }); });
        }
        Kind::Image | Kind::CircleImage => {
            // right/image, right/circleimage: size, Border Radius, Image Type | Cached, Image Format,
            // Show Error Image on Failure, Path, Box Fit, Image Alignment, Make Expandable, Use Hero
            // Animation.
            if k == Kind::Image {
                // right/strips/image: the pair, Mem Width | Mem Height, Border Radius.
                size_pair(ui, k, id, p, &mut bindings, &binding_choices);
                ui.columns(2, |cols| {
                    for (col, key, label, bkey) in [(0usize, "mem_w", "Mem Width", "mem_width"), (1, "mem_h", "Mem Height", "mem_height")] {
                        crate::bindings::row_keyed(&mut cols[col], label, id, bkey, VarType::Integer, &mut bindings, &binding_choices, |ui| {
                            let mut v = p.spec.get(key).and_then(|v| v.parse::<f32>().ok());
                            let before = v;
                            optional_box(ui, ("img-mem", id, key), &mut v);
                            if v != before { match v { Some(v) => { p.spec.insert(key.into(), v.to_string()); } None => { p.spec.remove(key); } } }
                        });
                    }
                });
                // Each corner or all of them, with ⚙ (right/strips/image).
                radius_rows(ui, ("img-radius", id), id, p, &mut bindings, &binding_choices);
            }
            if k != Kind::Image {
                // Diameter ⚙ with PX | % and ∞ (right/strips/circleimage).
                let mut value = Some(p.width);
                let mut percent = p.spec.get("width_unit").is_some_and(|u| u == "%");
                let (b, ch) = (&mut bindings, &binding_choices);
                if size_cell(ui, ("img-diameter", id), "Diameter", &mut value, &mut percent, |ui| crate::bindings::variable_button(ui, "Diameter", id, "width", VarType::Double, b, ch)) {
                    if let Some(v) = value.filter(|v| v.is_finite()) { p.width = v; }
                    if percent { p.spec.insert("width_unit".into(), "%".into()); } else { p.spec.remove("width_unit"); }
                }
                p.height = p.width;
            }
            let f = &mut p.form;
            let asset = assets.contains(&p.image_path);
            let mut chosen: Option<bool> = None;
            let type_menu = |ui: &mut Ui, chosen: &mut Option<bool>| {
                ui.label(RichText::new("Image Type").color(MUTED).size(12.5));
                dropdown(ui, if asset { "Asset" } else { "Network" }, |ui| {
                    if ui.selectable_label(!asset, "Network").clicked() { *chosen = Some(false); ui.close(); }
                    if ui.selectable_label(asset, "Asset").clicked() { *chosen = Some(true); ui.close(); }
                });
            };
            if k == Kind::Image {
                // Image Type full width, then Cached on its own row (right/strips/image).
                type_menu(ui, &mut chosen);
                switch_line(ui, "Cached", false, &mut f.cached).on_hover_text("Keep network images in the device cache (cached_network_image).");
            } else {
                // Image Type | Cached on one line (right/strips/circleimage).
                ui.columns(2, |cols| {
                    type_menu(&mut cols[0], &mut chosen);
                    cols[1].label(RichText::new("Cached").color(MUTED).size(12.5));
                    cols[1].horizontal(|ui| { toggle(ui, &mut f.cached).on_hover_text("Keep network images in the device cache (cached_network_image)."); });
                });
            }
            match chosen {
                Some(true) if !asset => { p.image_path = assets.first().cloned().unwrap_or_default(); }
                Some(false) if asset => { p.image_path.clear(); }
                _ => {}
            }
            if k == Kind::Image {
                ui.label(RichText::new("Image Format").color(MUTED).size(12.5));
                ui.add_enabled_ui(false, |ui| dropdown(ui, "Auto", |_| {})).response.on_disabled_hover_text("Other formats aren't part of this version.");
            }
            // Show Error Image on Failure ⚙ and Use Blur Hash ⚙ with its Blur Hash String ⚙
            // (right/strips/image; the App's own help and checks).
            crate::bindings::row_inline(ui, "Show Error Image on Failure", id, "error_image", VarType::Boolean, &mut bindings, &binding_choices, |ui| { toggle(ui, &mut f.error_image); });
            if k == Kind::Image {
                let mut blur = p.spec.get("blur_hash").is_some_and(|v| v == "true");
                let before = blur;
                crate::bindings::row_inline(ui, "Use Blur Hash", id, "use_blur_hash", VarType::Boolean, &mut bindings, &binding_choices, |ui| {
                    toggle(ui, &mut blur).on_hover_text("Whether to show a blurred preview of the image while it loads, decoded from the Blur Hash String. Only applies to non-SVG network images, and requires an explicit width and height.");
                });
                if blur != before { p.spec.insert("blur_hash".into(), blur.to_string()); }
                if blur || bindings.contains_key("use_blur_hash") {
                    let mut hash = p.spec.get("blur_hash_string").cloned().unwrap_or_default();
                    crate::bindings::row_keyed(ui, "Blur Hash String", id, "blur_hash_string", VarType::String, &mut bindings, &binding_choices, |ui| {
                        if ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut hash).vertical_align(egui::Align::Center).id_salt(("blur-hash", id)))
                            .on_hover_text("BlurHash helps you show a blurred preview of an image while it is loading.").changed() {
                            p.spec.insert("blur_hash_string".into(), hash.clone());
                        }
                    });
                    if !bindings.contains_key("blur_hash_string") && hash.trim().len() < 6 {
                        ui.label(RichText::new("Blurhash should be at least 6 characters").color(RED).size(11.5));
                    }
                    if p.width_mode != SizeMode::Fixed || p.height_mode != SizeMode::Fixed {
                        ui.label(RichText::new("Image using BlurHash should have an explicit width and height.").color(RED).size(11.5));
                    }
                }
            }
            if asset {
                property_row!(ui, "Asset Image", |ui| {
                    let label = crate::media::name(&p.image_path);
                    dropdown(ui, &label, |ui| {
                        for a in &assets { if ui.selectable_label(*a == p.image_path, crate::media::name(a)).clicked() { p.image_path = a.clone(); ui.close(); } }
                    });
                });
            } else {
                // Path ⚙ on as many lines as it needs, and 🔍 beside it to pick a picture
                // (right/strips/image, circleimage).
                let mut pick = false;
                let (path, seed) = (&mut p.image_path, p.image_seed);
                crate::bindings::row_keyed(ui, "Path", id, "image_path", VarType::ImagePath, &mut bindings, &binding_choices, |ui| {
                    ui.horizontal_top(|ui| {
                        let mut text = if path.is_empty() { format!("https://picsum.photos/seed/{seed}/600") } else { path.clone() };
                        if ui.add(egui::TextEdit::multiline(&mut text).desired_rows(1).desired_width(ui.available_width() - 30.0).id_salt(("img-path", id))).changed() {
                            *path = text.replace(['\n', '\r'], "");
                        }
                        pick = ui.add(egui::Button::new(lucide_text('\u{e151}', 14.0).color(MUTED)).frame(false)).on_hover_text("Choose an image").clicked();
                    });
                });
                if pick {
                    if let Some(file) = crate::media::pick_files().and_then(|v| v.into_iter().next()) {
                        match crate::media::import_file(&file,&media_directory) {
                            Ok(source) => { p.image_path = source.clone(); imported_image = Some(source); }
                            Err(e) => image_error = Some(e),
                        }
                    }
                }
            }
            if k == Kind::Image {
                ui.label(RichText::new("Box Fit").color(MUTED).size(12.5));
                // BoxFit order: fill, contain, cover, fitWidth, fitHeight, none, scaleDown (the
                // glyphs of widget_specs::FIT_ICONS).
                let fits = [(ImageFit::Fill, '\u{e121}', "Fill"), (ImageFit::Contain, '\u{e167}', "Contain"), (ImageFit::Cover, '\u{e257}', "Cover"),
                    (ImageFit::FitWidth, '\u{e1c6}', "Fit Width"), (ImageFit::FitHeight, '\u{e1c7}', "Fit Height"), (ImageFit::None, '\u{e1b2}', "None"), (ImageFit::ScaleDown, '\u{e220}', "Scale Down")];
                ui.allocate_ui(vec2(214.0, 32.0), |ui| {
                    let options: Vec<(char, &str)> = fits.iter().map(|(_, g, t)| (*g, *t)).collect();
                    let at = fits.iter().position(|(fit, _, _)| *fit == p.image_fit).unwrap_or(2);
                    if let Some(i) = seg_bar(ui, ("box-fit", id), &options, at) { p.image_fit = fits[i].0; }
                });
                ui.label(RichText::new("Image Alignment").color(MUTED).size(12.5));
                align_grid(ui, &mut f.image_align);
            }
            switch_line(ui, "Make Expandable", false, &mut f.expandable);
            if k == Kind::Image { switch_line(ui, "Use Hero Animation", false, &mut f.hero); }
            if !p.image_path.is_empty() {
                match crate::media::load(ui.ctx(),p.image_path.trim()) {
                    crate::media::ImageState::Error(e) => { ui.label(RichText::new(e).size(11.5).color(RED)); }
                    _ => {}
                }
            }
        }
        Kind::Card => {
            // right/card: Color | Elevation, Border Radius.
            // Color ⚙ | Elevation ⚙ and the corner editor (right/strips/card).
            let (b, ch) = (&mut bindings, &binding_choices);
            let (fill, elevation) = (&mut p.fill, &mut p.elevation);
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Color", id, "fill", VarType::Color, b, ch, |ui| color_chip(ui, ("cf", id), fill, &theme, ColorRef::None));
                crate::bindings::row_keyed(&mut cols[1], "Elevation", id, "elevation", VarType::Double, b, ch, |ui| { value_box(ui, ("card-elevation", id), elevation); });
            });
            radius_rows(ui, ("card-radius", id), id, p, b, ch);
        }
        Kind::Container => {
            // The original's Container Properties (right/strips/container): shape; Width | Height
            // with ⚙, PX | % and ∞; Fill | Border Color ⚙; the corner editor with ⚙ in each
            // corner; Border Width | Elevation ⚙; Border Style; Border Sides; Min / Max W and H
            // with ⚙, PX | % and ∞; Clip Content; Box Shadow, Gradient, Background Image; Child
            // Alignment; Implicit Animated; Safe Area.
            egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (glyph, tip, circle) in [(LUCIDE_SQUARE, "Rectangle", false), ('\u{e076}', "Circle", true)] {
                        let on = p.circular == circle;
                        let (r, resp) = ui.allocate_exact_size(vec2(36.0, 24.0), Sense::click());
                        if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x2C, 0x2E, 0x34)); }
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), if on { TEXT } else { MUTED });
                        if resp.on_hover_text(tip).clicked() { p.circular = circle; }
                    }
                });
            });
            size_pair(ui, k, id, p, &mut bindings, &binding_choices);
            let (b, ch) = (&mut bindings, &binding_choices);
            let (fill, border) = (&mut p.fill, &mut p.border_color);
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Fill Color", id, "fill", VarType::Color, b, ch, |ui| color_chip(ui, ("cf", id), fill, &theme, ColorRef::None));
                crate::bindings::row_keyed(&mut cols[1], "Border Color", id, "border_color", VarType::Color, b, ch, |ui| color_chip(ui, ("cb", id), border, &theme, ColorRef::None));
            });
            // Each corner (spec "radii": top left, top right, bottom left, bottom right) or all of them.
            radius_rows(ui, ("container-radius", id), id, p, b, ch);
            let (border_width, elevation) = (&mut p.border_width, &mut p.elevation);
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Border Width", id, "border_width", VarType::Double, b, ch, |ui| { number_box(ui, ("border-width", id), border_width); });
                crate::bindings::row_keyed(&mut cols[1], "Elevation", id, "elevation", VarType::Double, b, ch, |ui| { number_box(ui, ("elevation", id), elevation); });
            });
            let c = &mut p.container;
            ui.label(RichText::new("Border Style").color(MUTED).size(12.5));
            let current = c.border_style.clone();
            dropdown(ui, &current, |ui| {
                for style in ["Solid", "Dashed", "Dotted"] { if ui.selectable_label(current == style, style).clicked() { c.border_style = style.into(); ui.close(); } }
            });
            // Border Sides: four panel icons, each side on or off (lucide panel-top e435,
            // panel-right e431, panel-bottom e42c, panel-left e12a).
            ui.horizontal(|ui| {
                ui.label(RichText::new("Border Sides").color(MUTED).size(12.5));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            // Laid out from the right: listed in reverse.
                            for (i, glyph, tip) in [(0usize, '\u{e435}', "Top"), (1, '\u{e431}', "Right"), (2, '\u{e42c}', "Bottom"), (3, '\u{e12a}', "Left")].into_iter().rev() {
                                let on = c.border_sides[i];
                                let (r, resp) = ui.allocate_exact_size(vec2(30.0, 24.0), Sense::click());
                                if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x14, 0x15, 0x18)); }
                                ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if on { TEXT } else { MUTED });
                                if resp.on_hover_text(tip).clicked() { c.border_sides[i] = !on; }
                            }
                        });
                    });
                });
            });
            // Min / Max with ⚙, PX | % and ∞ (spec "<key>_unit"); 0 is unset.
            for row in [[("Min W", "min_width"), ("Min H", "min_height")], [("Max W", "max_width"), ("Max H", "max_height")]] {
                let spec = &mut p.spec;
                let c = &mut p.container;
                ui.columns(2, |cols| {
                    for (col, (label, key)) in row.into_iter().enumerate() {
                        let value = match key { "min_width" => &mut c.min_width, "min_height" => &mut c.min_height, "max_width" => &mut c.max_width, _ => &mut c.max_height };
                        let mut v = (*value != 0.0).then_some(*value);
                        let unit_key = format!("{key}_unit");
                        let mut percent = spec.get(&unit_key).is_some_and(|u| u == "%");
                        let expected = VarType::Double;
                        if size_cell(&mut cols[col], ("container-limit", id, key), label, &mut v, &mut percent, |ui| crate::bindings::variable_button(ui, label, id, key, expected, b, ch)) {
                            *value = v.unwrap_or(0.0);
                            if percent { spec.insert(unit_key, "%".into()); } else { spec.remove(&unit_key); }
                        }
                    }
                });
            }
            let c = &mut p.container;
            switch_line(ui, "Clip Content", false, &mut c.clip);
            ui.separator();
            // Box Shadow and Gradient: bold, an icon, the switch (right/strips/container).
            let bold_switch = |ui: &mut Ui, label: &str, glyph: char, tip: &str, value: &mut bool| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).font(FontId::new(13.5, crate::render::bold_family())).color(TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        toggle(ui, value);
                        ui.add_space(6.0);
                        ui.label(lucide_text(glyph, 14.0).color(MUTED)).on_hover_text(tip);
                    });
                });
            };
            bold_switch(ui, "Box Shadow", '\u{e0f3}', "Shadow design tokens", &mut c.box_shadow);
            ui.separator();
            bold_switch(ui, "Gradient", '\u{e1dd}', "Gradient colors", &mut p.gradient);
            if p.gradient {
                crate::bindings::row_keyed(ui, "Gradient To", id, "gradient_to", VarType::Color, b, ch, |ui| color_chip(ui, ("cg", id), &mut p.gradient_to, &theme, ColorRef::None));
            }
            ui.separator();
            let bg_open = ui.make_persistent_id(("background-image", id));
            let mut open = ui.data(|d| d.get_temp::<bool>(bg_open).unwrap_or(!p.container.background_image.is_empty()));
            ui.horizontal(|ui| {
                if ui.add(egui::Label::new(RichText::new("Background Image").font(FontId::new(13.5, crate::render::bold_family())).color(TEXT)).sense(Sense::click())).clicked() { open = !open; }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(lucide_text(if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }, 14.0).color(MUTED)).frame(false)).clicked() { open = !open; }
                });
            });
            ui.data_mut(|d| d.insert_temp(bg_open, open));
            if open {
                let c = &mut p.container;
                let shown = if c.background_image.is_empty() { "None".to_string() } else { crate::media::name(&c.background_image) };
                dropdown(ui, &shown, |ui| {
                    if ui.selectable_label(c.background_image.is_empty(), "None").clicked() { c.background_image.clear(); ui.close(); }
                    for asset in &assets { if ui.selectable_label(c.background_image == *asset, crate::media::name(asset)).clicked() { c.background_image = asset.clone(); ui.close(); } }
                });
            }
            // Child: foldable, with the child's alignment (X ⚙, Y ⚙, reset, grid).
            if sub_section(ui, "", "Child") {
                ui.label(RichText::new("Child Alignment").color(MUTED).size(12.5));
                align_grid(ui, &mut p.align);
            }
            ui.separator();
            let c = &mut p.container;
            ui.horizontal(|ui| {
                ui.label(RichText::new("Implicit Animated").font(FontId::new(13.5, crate::render::bold_family())).color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { toggle(ui, &mut c.implicit_animated); });
            });
            ui.separator();
            // Safe Area: [each edge | all edges], then the switch, as the page's (spec "safe_edges":
            // top, left, right, bottom).
            let mut edges: [bool; 4] = p.spec.get("safe_edges").map(|s| {
                let v: Vec<bool> = s.split(',').map(|x| x.trim() == "1").collect();
                [v.first() == Some(&true), v.get(1) == Some(&true), v.get(2) == Some(&true), v.get(3) == Some(&true)]
            }).unwrap_or([true; 4]);
            let mut each = p.spec.contains_key("safe_edges");
            let before = (edges, each);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Safe Area").color(MUTED).size(12.5));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    toggle(ui, &mut c.safe_area);
                    ui.add_space(6.0);
                    egui::Frame::new().fill(PANEL2).corner_radius(7).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            for (glyph, tip, value) in [(LUCIDE_SCAN, "Independent edges", true), (LUCIDE_SQUARE, "All edges", false)].into_iter().rev() {
                                let on = each == value;
                                let (r, resp) = ui.allocate_exact_size(vec2(30.0, 24.0), Sense::click());
                                if on { ui.painter().rect_filled(r, 5, Color32::from_rgb(0x14, 0x15, 0x18)); }
                                ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), if on { TEXT } else { MUTED });
                                if resp.on_hover_text(tip).clicked() { each = value; }
                            }
                        });
                    });
                });
            });
            if each && c.safe_area {
                ui.horizontal(|ui| {
                    for (i, name) in ["Top", "Left", "Right", "Bottom"].into_iter().enumerate() { square_check(ui, &mut edges[i], name, MUTED); }
                });
            }
            if (edges, each) != before {
                if each { p.spec.insert("safe_edges".into(), edges.iter().map(|e| if *e { "1" } else { "0" }).collect::<Vec<_>>().join(",")); }
                else { p.spec.remove("safe_edges"); }
            }
        }
        Kind::Row | Kind::Column | Kind::Flex | Kind::ListView | Kind::Wrap => {
            // FFFlexClass.internalPropertyEditors 0xd39f5c: "Is Horizontal" with its help text.
            if k == Kind::Flex {
                // "Is Horizontal ⚙ …… ●", its help in the tooltip; then Main Axis Size (right/strips/flex).
                crate::bindings::row_inline(ui, "Is Horizontal", id, "flex_horizontal", VarType::Boolean, &mut bindings, &binding_choices, |ui| {
                    toggle(ui, &mut p.flex_horizontal).on_hover_text("Indicates whether the flex widget is horizontal (true) or vertical (false).");
                });
            }
            if k != Kind::ListView && k != Kind::Wrap {
                // Lucide glyphs (lucide_icons_flutter 3.1.14 codepoints.json) and the tooltips
                // of the App strings, in the captures' order.
                let horizontal = k == Kind::Row || (k == Kind::Flex && p.flex_horizontal);
                if matches!(k, Kind::Row | Kind::Column | Kind::Flex) {
                    let fields = &mut n.inspector.widget_fields;
                    let min = fields.get("mainAxisSize").is_some_and(|i| i.value == "min");
                    // Main Axis Size, Main / Cross Axis Alignment carry ⚙ (right/strips/row).
                    crate::bindings::row_keyed(ui, "Main Axis Size", id, "main_axis_size", VarType::String, &mut bindings, &binding_choices, |ui| {
                        if let Some(i) = seg_bar(ui, ("main-axis-size", id), &[('\u{e43b}', "Use minimum amount of size on the main axis."), ('\u{e1c6}', "Use maximum amount of size on the main axis. Expands to fill available space.")], if min { 0 } else { 1 }) {
                            fields.insert("mainAxisSize".into(), crate::bindings::Input::literal(VarType::String, if i == 0 { "min" } else { "max" }));
                        }
                    });
                    ui.add_space(12.0);
                }
                let main_glyphs = if horizontal { ['\u{e274}', '\u{e272}', '\u{e273}', '\u{e03c}', '\u{e275}', '\u{e276}'] } else { ['\u{e279}', '\u{e277}', '\u{e278}', '\u{e27e}', '\u{e27a}', '\u{e27b}'] };
                let main_values = [MainAxis::Start, MainAxis::Center, MainAxis::End, MainAxis::SpaceEvenly, MainAxis::SpaceAround, MainAxis::SpaceBetween];
                let main_tips = ["Start. Place child elements as close to the beginning as possible.", "Center. Place child elements as close to the middle as possible.", "End. Place child elements as close to the end as possible.", "Space Evenly. Evenly space child elements.", "Space Around. Place the free space evenly between the child elements with some extra space at the beginning and end.", "Space Between. Place the free space evenly between the child elements."];
                crate::bindings::row_keyed(ui, "Main Axis Alignment", id, "main_axis", VarType::String, &mut bindings, &binding_choices, |ui| {
                    let options: Vec<(char, &str)> = main_glyphs.iter().copied().zip(main_tips.iter().copied()).collect();
                    let at = main_values.iter().position(|m| *m == p.main_axis).unwrap_or(0);
                    if let Some(i) = seg_bar(ui, ("main-axis", id), &options, at) { p.main_axis = main_values[i]; }
                });
                ui.add_space(12.0);
                let cross_glyphs = if horizontal { ['\u{e279}', '\u{e277}', '\u{e278}', '\u{e27c}'] } else { ['\u{e274}', '\u{e272}', '\u{e273}', '\u{e27d}'] };
                let cross_values = [CrossAxis::Start, CrossAxis::Center, CrossAxis::End, CrossAxis::Stretch];
                let stretch_tip = if horizontal { "Stretch. Makes children fill the cross axis (vertically)." } else { "Stretch. Makes children fill the cross axis (horizontally)." };
                let cross_tips = ["Start. Place children elements as close to the beginning as possible.", "Center. Place children elements as close to the middle as possible.", "End. Place children elements as close to the end as possible.", stretch_tip];
                crate::bindings::row_keyed(ui, "Cross Axis Alignment", id, "cross_axis", VarType::String, &mut bindings, &binding_choices, |ui| {
                    let options: Vec<(char, &str)> = cross_glyphs.iter().copied().zip(cross_tips.iter().copied()).collect();
                    let at = cross_values.iter().position(|c| *c == p.cross_axis).unwrap_or(0);
                    if let Some(i) = seg_bar(ui, ("cross-axis", id), &options, at) { p.cross_axis = cross_values[i]; }
                });
                ui.add_space(12.0);
                let what = match k { Kind::Row => "row", Kind::Column => "column", _ => "flex widget" };
                let sc = &mut p.scroll;
                ui.label(RichText::new("Scrollable").color(MUTED).size(12.5));
                if let Some(i) = seg_bar(ui, ("scrollable", id), &[('\u{e175}', "Do not allow scrolling."), (if horizontal { '\u{e1c6}' } else { '\u{e1c7}' }, "Allow scrolling.")], if sc.scrollable { 1 } else { 0 }) {
                    if i == 1 && crashes_when_scrolled { layout_undone = true; } else { sc.scrollable = i == 1; }
                }
                ui.add_space(12.0);
                if sc.scrollable {
                    if k == Kind::Column {
                        property_row!(ui, "Primary", |ui| { toggle(ui, &mut sc.primary).on_hover_text("When this is true, the scroll view remains scrollable regardless of its content size and is used for default scroll actions, such as responding to key events or scrolling to the top on iOS."); });
                    }
                    property_row!(ui, "Scroll Physics", |ui| {
                        egui::ComboBox::from_id_salt(("scroll-physics", id)).selected_text(sc.physics.label()).show_ui(ui, |ui| {
                            for physics in crate::model::ScrollPhysics::ALL {
                                ui.selectable_value(&mut sc.physics, physics, physics.label());
                            }
                        });
                    });
                    ui.label(RichText::new(format!("Controls how the {what} responds to user drag input.")).color(MUTED).size(11.0));
                }
                property_row!(ui, "Items Spacing", |ui| { number_box(ui, ("items-spacing", id), &mut p.spacing); });
                let lv = &mut p.list_view;
                switch_line(ui, "Apply to Start & End", false, &mut lv.apply_to_start_end);
                if !lv.apply_to_start_end {
                    // Both with ⚙ (right/strips/row).
                    let (b, ch) = (&mut bindings, &binding_choices);
                    let (start, end) = (&mut lv.start_spacing, &mut lv.end_spacing);
                    ui.columns(2, |cols| {
                        crate::bindings::row_keyed(&mut cols[0], "Start Spacing", id, "start_spacing", VarType::Double, b, ch, |ui| optional_box(ui, ("start-spacing", id), start));
                        crate::bindings::row_keyed(&mut cols[1], "End Spacing", id, "end_spacing", VarType::Double, b, ch, |ui| optional_box(ui, ("end-spacing", id), end));
                    });
                }
                let sc = &mut p.scroll;
                if k == Kind::Column {
                    switch_line(ui, "Use Intrinsic Width", false, &mut sc.intrinsic).on_hover_text("Wraps the column in an IntrinsicWidth widget, making all children match the width of the widest child. This can be expensive performance-wise.");
                } else if k == Kind::Row {
                    switch_line(ui, "Use Intrinsic Height", false, &mut sc.intrinsic).on_hover_text("Wraps the row in an IntrinsicHeight widget, making all children match the height of the tallest child. This can be expensive performance-wise.");
                }
            } else if k == Kind::Wrap {
                // right/wrap: Spacing | Run Spacing, Direction, Alignment, Run Alignment, Cross Axis
                // Alignment, Vertical Direction, Clip Behavior.
                let f = &mut p.form;
                ui.columns(2, |cols| {
                    property_row!(&mut cols[0], "Spacing", |ui| { value_box(ui, ("wrap-spacing", id), &mut p.spacing); });
                    cols[1].label(RichText::new("Run Spacing").color(MUTED).size(12.5));
                    value_box(&mut cols[1], ("wrap-run", id), &mut f.run_spacing);
                });
                let choose = |ui: &mut Ui, label: &str, value: &mut String, options: &[&str]| {
                    ui.label(RichText::new(label).color(MUTED).size(12.5));
                    let current = value.clone();
                    dropdown(ui, &current, |ui| {
                        for o in options { if ui.selectable_label(current == *o, *o).clicked() { *value = o.to_string(); ui.close(); } }
                    });
                };
                ui.label(RichText::new("Direction").color(MUTED).size(12.5));
                dropdown(ui, if f.wrap_vertical { "Vertical" } else { "Horizontal" }, |ui| {
                    if ui.selectable_label(!f.wrap_vertical, "Horizontal").clicked() { f.wrap_vertical = false; ui.close(); }
                    if ui.selectable_label(f.wrap_vertical, "Vertical").clicked() { f.wrap_vertical = true; ui.close(); }
                });
                let aligns = ["Start", "End", "Center", "Space Between", "Space Around", "Space Evenly"];
                choose(ui, "Alignment", &mut f.wrap_alignment, &aligns);
                choose(ui, "Run Alignment", &mut f.run_alignment, &aligns);
                choose(ui, "Cross Axis Alignment", &mut f.wrap_cross, &["Start", "End", "Center"]);
                ui.label(RichText::new("Vertical Direction").color(MUTED).size(12.5));
                dropdown(ui, if f.vertical_up { "Up" } else { "Down" }, |ui| {
                    if ui.selectable_label(!f.vertical_up, "Down").clicked() { f.vertical_up = false; ui.close(); }
                    if ui.selectable_label(f.vertical_up, "Up").clicked() { f.vertical_up = true; ui.close(); }
                });
                choose(ui, "Clip Behavior", &mut f.clip, &["No clip", "Hard Edge", "Anti Alias", "Anti Alias With Save Layer"]);
            }
            // FFListViewClass.internalPropertyEditors (0xd62f48): Start at End, Reorderable, Drag Handle.
            if k == Kind::ListView {
                let fields = &mut n.inspector.widget_fields;
                field_choice(ui, ("list-axis", id), fields, "scrollDirection", "Axis", "vertical", &[("vertical", "Vertical"), ("horizontal", "Horizontal")]);
                let lv = &mut p.list_view;
                // "List Separator Type", its component and size, "Apply to Start & End", "Start / End Spacing".
                ui.label(RichText::new("List Separator Type").color(MUTED).size(12.5));
                let tip = if lv.reorderable { "Not supported for reorderable lists." } else { "Whether to separate items with fixed spacing or with a custom component." };
                ui.add_enabled_ui(!lv.reorderable, |ui| {
                    dropdown(ui, lv.separator.label(), |ui| {
                        for kind in crate::model::SeparatorType::ALL {
                            if ui.selectable_value(&mut lv.separator, kind, kind.label()).clicked() { ui.close(); }
                        }
                    });
                }).response.on_hover_text(tip).on_disabled_hover_text(tip);
                if lv.separator == crate::model::SeparatorType::Component && !lv.reorderable {
                    let current = comps.iter().find(|(cid, _)| *cid == lv.separator_component).map(|(_, name)| name.clone()).unwrap_or_default();
                    property_row!(ui, "Component Name", |ui| {
                        egui::ComboBox::from_id_salt(("separator-component", id)).selected_text(current).show_ui(ui, |ui| {
                            for (cid, name) in &comps {
                                ui.selectable_value(&mut lv.separator_component, *cid, name);
                            }
                        }).response.on_hover_text("The component that will render as a separator between list items.");
                    });
                    property_row!(ui, "Width", |ui| optional_number(ui, &mut lv.separator_width, 0.0));
                    property_row!(ui, "Height", |ui| optional_number(ui, &mut lv.separator_height, 0.0));
                }
                property_row!(ui, "Items Spacing", |ui| { number_box(ui, ("list-spacing", id), &mut p.spacing); });
                let lv = &mut p.list_view;
                switch_line(ui, "Apply to Start & End", false, &mut lv.apply_to_start_end).on_hover_text("Applies the same spacing to the start and end of the ListView.");
                if !lv.apply_to_start_end {
                    // Both with ⚙ (right/strips/row).
                    let (b, ch) = (&mut bindings, &binding_choices);
                    let (start, end) = (&mut lv.start_spacing, &mut lv.end_spacing);
                    ui.columns(2, |cols| {
                        crate::bindings::row_keyed(&mut cols[0], "Start Spacing", id, "start_spacing", VarType::Double, b, ch, |ui| optional_box(ui, ("start-spacing", id), start));
                        crate::bindings::row_keyed(&mut cols[1], "End Spacing", id, "end_spacing", VarType::Double, b, ch, |ui| optional_box(ui, ("end-spacing", id), end));
                    });
                }
                field_switch(ui, fields, "shrinkWrap", "Shrink Wrap", true);
                field_switch(ui, fields, "primary", "Primary", false);
                field_switch(ui, fields, "reverse", "Reverse", false);
                let start_help = "Opens the list already scrolled to the bottom, keeping the normal item order (first item at the top). Good for a log, a transaction history, or a leaderboard you want to land at the end of.\n\nIt moves the scroll position once, on load — later items do not scroll the list. For a chat, where new messages should push older ones up, use Reverse instead: it flips the order so the newest item sits at the bottom.";
                let start_tip = match &index_host {
                    Some(host) => format!("Unavailable: {list_name} is scrolled by index, because of a Scroll To Index action on {host}. Aligning the last item exactly with the bottom of the screen needs the other kind of scrolling, and a list can only use one. Remove that to turn this on.\n\n{start_help}"),
                    None => start_help.to_string(),
                };
                ui.add_enabled_ui(index_host.is_none(), |ui| switch_line(ui, "Start at End", false, &mut lv.start_at_end)).inner.on_hover_text(&start_tip).on_disabled_hover_text(&start_tip);
                field_choice(ui, ("list-physics", id), fields, "physics", "Scroll Physics", "Default", &[("Default", "Default"), ("ClampingScrollPhysics", "Clamping"), ("BouncingScrollPhysics", "Bouncing"), ("NeverScrollableScrollPhysics", "Never Scrollable"), ("AlwaysScrollableScrollPhysics", "Always Scrollable")]);
                let reorder_tip = if paginated { "Cannot enable reordering when infinite scrolling is enabled." } else { "Whether to allow reordering of items in the list.\n\nNote: This will not automatically persist the order of items in the list, but instead lets you define an \"On Reorder\" action to make any necessary changes yourself.\n\nOn Web or Desktop this will add drag handles, but on mobile the reorder is triggered by long pressing an item." };
                ui.add_enabled_ui(!paginated || lv.reorderable, |ui| switch_line(ui, "Reorderable", false, &mut lv.reorderable)).inner.on_hover_text(reorder_tip).on_disabled_hover_text(reorder_tip);
                if lv.reorderable {
                    property_row!(ui, "Drag Handle", |ui| {
                        egui::ComboBox::from_id_salt(("drag-handle", id)).selected_text(lv.drag_handle.label()).show_ui(ui, |ui| {
                            for handle in crate::model::DragHandle::ALL {
                                ui.selectable_value(&mut lv.drag_handle, handle, handle.label());
                            }
                        }).response.on_hover_text("Controls how items are grabbed for reordering.\n\nDefault: shows a drag handle icon on each item.\nEntire Item: dragging anywhere on the item starts a reorder.\nCustom: use a component as the drag handle.");
                    });
                    if lv.drag_handle == crate::model::DragHandle::Custom {
                        let current = comps.iter().find(|(cid, _)| *cid == lv.drag_component).map(|(_, name)| name.clone()).unwrap_or_default();
                        property_row!(ui, "Component Name", |ui| {
                            egui::ComboBox::from_id_salt(("drag-component", id)).selected_text(current).show_ui(ui, |ui| {
                                for (cid, name) in &comps {
                                    ui.selectable_value(&mut lv.drag_component, *cid, name);
                                }
                            }).response.on_hover_text("The component to use as the drag handle for reordering.");
                        });
                    }
                }
            }
        }
        Kind::Stack => {
            // right/strips/stack: Width | Height, Default Child Alignment.
            size_pair(ui, k, id, p, &mut bindings, &binding_choices);
            ui.label(RichText::new("Default Child Alignment").color(MUTED).size(12.5));
            align_grid(ui, &mut p.align);
        }
        Kind::GridView => {
            // right/gridview: Is Horizontal, Cross Axis Count | Cross Axis Spacing, Main Axis
            // Spacing | Child Aspect Ratio, Start | End Spacing, Shrink Wrap, Primary, Scroll Physics.
            let fields = &mut n.inspector.widget_fields;
            let mut horizontal = fields.get("scrollDirection").is_some_and(|i| i.value == "horizontal");
            let before = horizontal;
            // Is Horizontal ⚙ (right/strips/gridview).
            crate::bindings::row_inline(ui, "Is Horizontal", id, "scroll_horizontal", VarType::Boolean, &mut bindings, &binding_choices, |ui| { toggle(ui, &mut horizontal); });
            if horizontal != before {
                fields.insert("scrollDirection".into(), crate::bindings::Input::literal(VarType::String, if horizontal { "horizontal" } else { "vertical" }));
            }
            // Every number with ⚙ (right/strips/gridview).
            let f = &mut p.form;
            let (b, ch) = (&mut bindings, &binding_choices);
            let (columns, spacing, aspect) = (&mut p.columns, &mut p.spacing, &mut p.aspect);
            ui.columns(2, |cols| {
                // A whole number, as the original shows it ("3").
                let mut count = *columns as i64;
                crate::bindings::row_keyed(&mut cols[0], "Cross Axis Count", id, "columns", VarType::Integer, b, ch, |ui| { if number_box(ui, ("grid-count", id), &mut count) { *columns = count.max(1) as _; } });
                crate::bindings::row_keyed(&mut cols[1], "Cross Axis Spacing", id, "spacing", VarType::Double, b, ch, |ui| { value_box(ui, ("grid-cross", id), spacing); });
            });
            ui.columns(2, |cols| {
                let mut main = f.main_spacing.unwrap_or(*spacing);
                crate::bindings::row_keyed(&mut cols[0], "Main Axis Spacing", id, "main_spacing", VarType::Double, b, ch, |ui| { if value_box(ui, ("grid-main", id), &mut main) { f.main_spacing = Some(main); } });
                crate::bindings::row_keyed(&mut cols[1], "Child Aspect Ratio", id, "aspect", VarType::Double, b, ch, |ui| { value_box(ui, ("grid-ratio", id), aspect); });
            });
            let lv = &mut p.list_view;
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Start Spacing", id, "start_spacing", VarType::Double, b, ch, |ui| optional_box(ui, ("grid-start", id), &mut lv.start_spacing));
                crate::bindings::row_keyed(&mut cols[1], "End Spacing", id, "end_spacing", VarType::Double, b, ch, |ui| optional_box(ui, ("grid-end", id), &mut lv.end_spacing));
            });
            // Shrink Wrap ⚙ and Primary ⚙ (right/strips/gridview).
            field_switch_bound(ui, id, fields, "shrinkWrap", "Shrink Wrap", true, &binding_choices);
            field_switch_bound(ui, id, fields, "primary", "Primary", false, &binding_choices);
            field_choice(ui, ("grid-physics", id), fields, "physics", "Scroll Physics", "Default", &[("Default", "Default"), ("ClampingScrollPhysics", "Clamping"), ("BouncingScrollPhysics", "Bouncing"), ("NeverScrollableScrollPhysics", "Never Scrollable"), ("AlwaysScrollableScrollPhysics", "Always Scrollable")]);
        }
        Kind::Spacer => property_row!(ui, "Flex", |ui| {
            let mut flex = p.flex.max(1) as f32;
            ui.allocate_ui(vec2(ui.available_width() / 2.0, 30.0), |ui| { if number_box(ui, ("spacer-flex", id), &mut flex) { p.flex = (flex.round() as i64).clamp(1, 99) as _; } });
        }),
        // FFPageViewClass.internalPropertyEditors (0xd6c26c), laid out as right/strips/pageview:
        // the pair, Axis, three switches, Margin, Initial Page Index, then "Indicator Properties".
        Kind::PageView => {
            size_pair(ui, k, id, p, &mut bindings, &binding_choices);
            let v = &mut p.page_view;
            ui.label(RichText::new("Axis").color(MUTED).size(12.5));
            dropdown(ui, if v.vertical { "Vertical" } else { "Horizontal" }, |ui| {
                for (vert, t) in [(false, "Horizontal"), (true, "Vertical")] { if ui.selectable_label(v.vertical == vert, t).clicked() { v.vertical = vert; ui.close(); } }
            });
            switch_line(ui, "Allow swipe scrolling", false, &mut v.allow_swipe).on_hover_text("Whether to allow the user to scroll the PageView by swiping.");
            switch_line(ui, "Keep Page State Alive", false, &mut v.keep_alive).on_hover_text("Whether to keep each page's state alive when it is swiped off-screen, instead of rebuilding it when the user swipes back. This keeps things like form input and scroll position.");
            switch_line(ui, "Update Page on Swipe", false, &mut v.update_on_swipe).on_hover_text("Whether to update the pageview on a swipe action, which may be useful if you are displaying or otherwise using the current page index. For more fine-grained control on swipe, use the \"On Page Swipe\" trigger.");
            padding_editor_labeled(ui, Some("Margin"), &mut v.margin, &spacing_tokens);
            ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| {
                crate::bindings::row_keyed(ui, "Initial Page Index", id, "initial_page_index", VarType::Integer, &mut bindings, &binding_choices, |ui| {
                    let mut i = v.initial_index as f32;
                    if value_box(ui, ("pv-index", id), &mut i) { v.initial_index = i.max(0.0) as u32; }
                });
            });
            if sub_section(ui, &q, "Indicator Properties") {
                switch_line(ui, "Show Indicator", false, &mut v.show_indicator);
                if v.show_indicator {
                    ui.label(RichText::new("Indicator Alignment").color(MUTED).size(12.5)).on_hover_text("Where to position the indicator within the page view.");
                    let mut a = Align9 { x: v.indicator_x.round() as i8, y: v.indicator_y.round() as i8 };
                    align_grid(ui, &mut a);
                    v.indicator_x = a.x as f32; v.indicator_y = a.y as f32;
                    padding_editor_labeled(ui, Some("Padding"), &mut v.indicator_padding, &spacing_tokens);
                    ui.columns(2, |cols| {
                        crate::bindings::row_keyed(&mut cols[0], "Inactive Color", id, "indicator_inactive", VarType::Color, &mut bindings, &binding_choices, |ui| color_chip(ui, ("pv-inactive", id), &mut v.inactive_color, &theme, ColorRef::None));
                        crate::bindings::row_keyed(&mut cols[1], "Active Color", id, "indicator_active", VarType::Color, &mut bindings, &binding_choices, |ui| color_chip(ui, ("pv-active", id), &mut v.active_color, &theme, ColorRef::None));
                    });
                    ui.columns(2, |cols| {
                        crate::bindings::row_keyed(&mut cols[0], "Dot Width", id, "dot_width", VarType::Double, &mut bindings, &binding_choices, |ui| { value_box(ui, ("pv-dw", id), &mut v.dot_width); });
                        crate::bindings::row_keyed(&mut cols[1], "Dot Height", id, "dot_height", VarType::Double, &mut bindings, &binding_choices, |ui| { value_box(ui, ("pv-dh", id), &mut v.dot_height); });
                    });
                    ui.columns(2, |cols| {
                        crate::bindings::row_keyed(&mut cols[0], "Spacing", id, "dot_spacing", VarType::Double, &mut bindings, &binding_choices, |ui| { value_box(ui, ("pv-sp", id), &mut v.spacing); });
                        crate::bindings::row_keyed(&mut cols[1], "Expansion Factor", id, "expansion_factor", VarType::Double, &mut bindings, &binding_choices, |ui| { value_box(ui, ("pv-ef", id), &mut v.expansion_factor); });
                    });
                    ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| {
                        crate::bindings::row_keyed(ui, "Border Radius", id, "dot_radius", VarType::Double, &mut bindings, &binding_choices, |ui| { value_box(ui, ("pv-r", id), &mut v.radius); });
                    });
                    // "Outline" switch (right/strips/pageview), as before.
                    switch_line(ui, "Outline", false, &mut v.outline);
                }
            }
        }
        Kind::Expandable => property_row!(ui, "Header", |ui| {
            ui.text_edit_singleline(&mut p.text);
        }),
        Kind::Divider | Kind::VerticalDivider => {
            // right/divider: Line Style, Color | Thickness, Height | Width (Optional), Indent |
            // End-Indent.
            ui.label(RichText::new("Line Style").color(MUTED).size(12.5));
            dropdown(ui, "Solid", |ui| { if ui.selectable_label(true, "Solid").clicked() { ui.close(); } });
            ui.columns(2, |cols| {
                property_row!(&mut cols[0], "Color", |ui| color_chip(ui, ("dc", id), &mut p.color, &theme, ColorRef::None));
                property_row!(&mut cols[1], "Thickness", |ui| { number_box(ui, ("div-thickness", id), &mut p.border_width); });
            });
            let f = &mut p.form;
            ui.columns(2, |cols| {
                if k == Kind::Divider {
                    property_row!(&mut cols[0], "Height", |ui| { number_box(ui, ("div-height", id), &mut p.height); });
                    cols[1].label(RichText::new("Width (Optional)").color(MUTED).size(12.5));
                    optional_box(&mut cols[1], ("div-width", id), &mut f.line_width);
                } else {
                    cols[0].label(RichText::new("Width").color(MUTED).size(12.5));
                    optional_box(&mut cols[0], ("div-width", id), &mut f.line_width);
                    property_row!(&mut cols[1], "Height", |ui| { value_box(ui, ("div-height", id), &mut p.height); });
                }
            });
            ui.columns(2, |cols| {
                cols[0].label(RichText::new("Indent").color(MUTED).size(12.5));
                optional_box(&mut cols[0], ("div-indent", id), &mut f.indent);
                cols[1].label(RichText::new("End-Indent").color(MUTED).size(12.5));
                optional_box(&mut cols[1], ("div-end", id), &mut f.end_indent);
            });
        }
        Kind::ProgressBar => {
            // right/progressbar: Progress Value, Progress Bar Shape, Diameter | Thickness, Start
            // Angle, Animate Progress, Progress Color | Background Color, then the Text block.
            // Progress Value, Diameter, Thickness, Start Angle and Animate Progress carry ⚙; the Text
            // is a section with Text ⚙ 文A (right/strips/progressbar).
            let value = &mut p.value;
            ui.columns(2, |cols| { crate::bindings::row_keyed(&mut cols[0], "Progress Value", id, "value", VarType::Double, &mut bindings, &binding_choices, |ui| { number_box(ui, ("pb-value", id), value); }); });
            ui.label(RichText::new("Progress Bar Shape").color(MUTED).size(12.5));
            dropdown(ui, if p.circular { "Circular" } else { "Linear" }, |ui| {
                if ui.selectable_label(p.circular, "Circular").clicked() { p.circular = true; ui.close(); }
                if ui.selectable_label(!p.circular, "Linear").clicked() { p.circular = false; ui.close(); }
            });
            let f = &mut p.form;
            if !p.circular {
                property_row!(ui, "Width", |ui| size_mode(ui, "w", &mut p.width_mode, &mut p.width));
            }
            let (b, ch) = (&mut bindings, &binding_choices);
            let (circular, spec, thickness) = (p.circular, &mut p.spec, &mut p.height);
            ui.columns(2, |cols| {
                if circular {
                    // "Diameter ⚙" with PX | % (right/strips/progressbar).
                    let mut v = (f.diameter > 0.0).then_some(f.diameter);
                    let mut pct = spec.get("diameter_unit").is_some_and(|u| u == "%");
                    if size_cell(&mut cols[0], ("pb-diameter", id), "Diameter", &mut v, &mut pct, |ui| crate::bindings::variable_button(ui, "Diameter", id, "diameter", VarType::Double, b, ch)) {
                        f.diameter = v.filter(|x| x.is_finite()).unwrap_or(0.0);
                        if pct { spec.insert("diameter_unit".into(), "%".into()); } else { spec.remove("diameter_unit"); }
                    }
                }
                crate::bindings::row_keyed(&mut cols[1], "Thickness", id, "height", VarType::Double, b, ch, |ui| { number_box(ui, ("pb-thickness", id), thickness); });
            });
            if circular {
                let angle = &mut f.start_angle;
                ui.columns(2, |cols| { crate::bindings::row_keyed(&mut cols[0], "Start Angle (degree)", id, "start_angle", VarType::Double, b, ch, |ui| optional_box(ui, ("pb-angle", id), angle)); });
            }
            crate::bindings::row_inline(ui, "Animate Progress", id, "animate", VarType::Boolean, b, ch, |ui| { toggle(ui, &mut f.animate); });
            ui.columns(2, |cols| {
                property_row!(&mut cols[0], "Progress Color", |ui| color_chip(ui, ("pc", id), &mut p.color, &theme, ColorRef::None));
                property_row!(&mut cols[1], "Background Color", |ui| color_chip(ui, ("pt", id), &mut p.fill, &theme, ColorRef::None));
            });
            if sub_section(ui, "", "Text") {
                text_with_translate(ui, id, "text", &mut bindings, &binding_choices, &mut p.text);
                text_block(ui, k, id, p, &theme, &mut bindings, &binding_choices, None);
            }
        }
        Kind::Badge => {
            // right/badge: Text with its block, Show Badge, Badge Color | Elevation, Position
            // (Start or End), Padding, Animate.
            ui.label(RichText::new("Text").font(FontId::new(13.5, crate::render::bold_family())).color(TEXT));
            property_row!(ui, "Text", |ui| {
                ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut p.text).vertical_align(egui::Align::Center));
            });
            text_block(ui, k, id, p, &theme, &mut bindings, &binding_choices, None);
            let f = &mut p.form;
            property_row!(ui, "Show Badge", |ui| { ui.checkbox(&mut f.show_badge, "Show Badge"); });
            ui.columns(2, |cols| {
                property_row!(&mut cols[0], "Badge Color", |ui| color_chip(ui, ("bg", id), &mut p.fill, &theme, ColorRef::None));
                property_row!(&mut cols[1], "Elevation", |ui| { value_box(ui, ("badge-elevation", id), &mut p.elevation); });
            });
            ui.label(RichText::new("Position (Start or End)").color(MUTED).size(12.5));
            if let Some(i) = seg_bar(ui, ("badge-pos", id), &[('\u{e279}', "Start"), ('\u{e278}', "End")], if f.badge_start { 0 } else { 1 }) { f.badge_start = i == 0; }
            ui.label(RichText::new("Padding").color(MUTED).size(12.5));
            padding_editor(ui, &mut f.badge_padding, &spacing_tokens);
            switch_line(ui, "Animate", false, &mut f.animate);
        }
        Kind::Checkbox => {
            // right/checkbox: Checkbox Initial Value, Checked Color | Check Border Color, Check
            // Color, Border Radius, Circular Check, Density.
            // Every row with ⚙, a square check, the radius in the corner editor (right/strips/checkbox).
            let (b, ch) = (&mut bindings, &binding_choices);
            let checked = &mut p.checked;
            crate::bindings::row_keyed(ui, "Checkbox Initial Value", id, "checked", VarType::Boolean, b, ch, |ui| { square_check(ui, checked, "Checkbox Initial Value", TEXT); });
            let f = &mut p.form;
            let color = &mut p.color;
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Checked Color", id, "color", VarType::Color, b, ch, |ui| color_chip(ui, ("cc", id), color, &theme, ColorRef::None));
                crate::bindings::row_keyed(&mut cols[1], "Check Border Color", id, "check_border", VarType::Color, b, ch, |ui| color_chip(ui, ("cbc", id), &mut f.check_border_color, &theme, ColorRef::None));
            });
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Check Color", id, "check_color", VarType::Color, b, ch, |ui| color_chip(ui, ("ckc", id), &mut f.check_color, &theme, ColorRef::None));
            });
            let mut radius = Some([f.check_radius; 4]);
            corner_radius_editor_bound(ui, ("check-radius", id), &mut radius, Some((id, b, ch)));
            f.check_radius = radius.map(|r| r[0]).unwrap_or(0.0);
            switch_line(ui, "Circular Check", false, &mut f.circular_check);
            ui.label(RichText::new("Density").color(MUTED).size(12.5));
            let current = f.density.clone();
            dropdown(ui, &current, |ui| {
                for d in ["Standard", "Dense"] { if ui.selectable_label(current == d, d).clicked() { f.density = d.into(); ui.close(); } }
            });
            disable_block(ui, id, &mut p.form, CHECK_DISABLE, &theme, &mut bindings, &binding_choices);
        }
        Kind::Switch => {
            // right/switch: Switch Initial Value, Active Color, Active / Inactive Track Color,
            // Inactive Thumb Color; round13/switch: Switch Disable Options.
            // The value and each colour with ⚙, a square check (right/strips/switch).
            let (b, ch) = (&mut bindings, &binding_choices);
            let checked = &mut p.checked;
            crate::bindings::row_keyed(ui, "Switch Initial Value", id, "checked", VarType::Boolean, b, ch, |ui| { square_check(ui, checked, "Switch Initial Value", TEXT); });
            let f = &mut p.form;
            let color = &mut p.color;
            ui.columns(2, |cols| { crate::bindings::row_keyed(&mut cols[0], "Active Color", id, "color", VarType::Color, b, ch, |ui| color_chip(ui, ("swa", id), color, &theme, ColorRef::None)); });
            for (label, value, salt, key) in [("Active Track Color", &mut f.active_track_color, "swat", "active_track"), ("Inactive Track Color", &mut f.inactive_track_color, "swit", "inactive_track"), ("Inactive Thumb Color", &mut f.inactive_thumb_color, "swth", "inactive_thumb")] {
                ui.columns(2, |cols| {
                    crate::bindings::row_keyed(&mut cols[0], label, id, key, VarType::Color, b, ch, |ui| color_chip(ui, (salt, id), value, &theme, ColorRef::None));
                });
            }
            disable_block(ui, id, &mut p.form, SWITCH_DISABLE, &theme, &mut bindings, &binding_choices);
        }
        Kind::CheckboxListTile | Kind::SwitchListTile => {
            // round13/swlt and right/checkboxlisttile: the value, Tile Color, the control's
            // colours, Content Padding, Border Radius, the switches, Disable Options, then the
            // Title and Subtitle with their own full text styles.
            // The value, Tile Color and the control's colours carry ⚙ (right/strips/switchlisttile);
            // the keys are those the export reads.
            let value_label = if k == Kind::SwitchListTile { "Switch Initial Value" } else { "Checkbox Initial Value" };
            let checked = &mut p.checked;
            crate::bindings::row_keyed(ui, value_label, id, "checked", VarType::Boolean, &mut bindings, &binding_choices, |ui| { square_check(ui, checked, value_label, TEXT); });
            let (fill, active) = (&mut p.fill, &mut p.color);
            let (b, ch) = (&mut bindings, &binding_choices);
            ui.columns(2, |cols| { crate::bindings::row_keyed(&mut cols[0], "Tile Color", id, "fill", VarType::Color, b, ch, |ui| color_chip(ui, ("ltc", id), fill, &theme, ColorRef::None)); });
            let f = &mut p.form;
            let rows: [(&str, &'static str, &mut ColorRef, &str); 4] = if k == Kind::SwitchListTile {
                [("Active Thumb Color", "color", active, "lt-thumb"), ("Track Color", "active_track", &mut f.active_track_color, "lt-track"),
                 ("Inactive Thumb Color", "inactive_thumb", &mut f.inactive_thumb_color, "lt-ithumb"), ("Inactive Track Color", "inactive_track", &mut f.inactive_track_color, "lt-itrack")]
            } else {
                [("Checked Color", "color", active, "lc"), ("Unchecked Color", "check_border", &mut f.check_border_color, "lt-unchecked"),
                 ("Check Color", "check_color", &mut f.check_color, "lt-check"), ("", "", &mut ColorRef::None.clone(), "")]
            };
            let mut rows = rows.into_iter().filter(|r| !r.0.is_empty()).collect::<Vec<_>>();
            while !rows.is_empty() {
                let pair: Vec<_> = rows.drain(..rows.len().min(2)).collect();
                ui.columns(2, |cols| {
                    for (col, (label, key, value, salt)) in cols.iter_mut().zip(pair) {
                        crate::bindings::row_keyed(col, label, id, key, VarType::Color, b, ch, |ui| color_chip(ui, (salt, id), value, &theme, ColorRef::None));
                    }
                });
            }
            let lt = &mut p.list_tile;
            let mut pad = lt.content_padding.unwrap_or([0.0; 4]);
            padding_editor_labeled(ui, Some("Content\nPadding"), &mut pad, &spacing_tokens);
            if pad != lt.content_padding.unwrap_or([0.0; 4]) { lt.content_padding = Some(pad); }
            // ⚙ in each corner (right/strips/switchlisttile).
            corner_radius_editor_bound(ui, ("lt-radius", id), &mut lt.radius, Some((id, &mut bindings, &binding_choices)));
            if k == Kind::CheckboxListTile { switch_line(ui, "Circular Check", false, &mut f.circular_check); }
            switch_line(ui, "Dense", false, &mut lt.dense);
            switch_line(ui, "Leading", false, &mut lt.leading);
            if k == Kind::CheckboxListTile {
                ui.label(RichText::new("Checkbox Density").color(MUTED).size(12.5));
                let current = f.density.clone();
                dropdown(ui, &current, |ui| {
                    for d in ["Standard", "Dense"] { if ui.selectable_label(current == d, d).clicked() { f.density = d.into(); ui.close(); } }
                });
            }
            disable_block(ui, id, &mut p.form, if k == Kind::SwitchListTile { SWITCH_TILE_DISABLE } else { CHECK_DISABLE }, &theme, &mut bindings, &binding_choices);
            // Title and Subtitle follow as their own sections, as the ListTile's.
        }
        Kind::ListTile => {
            // right/strips/listtile: Color, Content Padding, Border Radius, Dense; Title, Subtitle,
            // Leading and Trailing Icon Properties follow as their own sections.
            property_row!(ui, "Color", |ui| color_chip(ui, ("ltc", id), &mut p.fill, &theme, ColorRef::None));
            let lt = &mut p.list_tile;
            let mut pad = lt.content_padding.unwrap_or([12.0, 0.0, 12.0, 0.0]);
            padding_editor_labeled(ui, Some("Content\nPadding"), &mut pad, &spacing_tokens);
            if pad != lt.content_padding.unwrap_or([12.0, 0.0, 12.0, 0.0]) { lt.content_padding = Some(pad); }
            if lt.radius.is_none() { lt.radius = Some([p.radius; 4]); }
            // ⚙ in each corner (right/strips/listtile).
            corner_radius_editor_bound(ui, ("lt-radius", id), &mut lt.radius, Some((id, &mut bindings, &binding_choices)));
            p.radius = lt.radius.map(|r| r[0]).unwrap_or(p.radius);
            crate::bindings::row_inline(ui, "Dense", id, "dense", VarType::Boolean, &mut bindings, &binding_choices, |ui| { toggle(ui, &mut p.list_tile.dense); });
        }
        Kind::Slider => {
            // right/slider: Initial Value, Minimum | Maximum, Step Size | Width, Active | Inactive
            // Color, Show Value, Round Value, Num Decimal Places; "Disable" below.
            ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| { property_row!(ui, "Initial Value", |ui| { number_box(ui, ("sl-value", id), &mut p.value); }); });
            ui.columns(2, |cols| {
                property_row!(&mut cols[0], "Minimum", |ui| { value_box(ui, ("sl-min", id), &mut p.min); });
                property_row!(&mut cols[1], "Maximum", |ui| { number_box(ui, ("sl-max", id), &mut p.max); });
            });
            // Step Size | Width ⚙ (PX | % and ∞), Active | Inactive Color ⚙ (right/strips/slider).
            let (b, ch) = (&mut bindings, &binding_choices);
            let f = &mut p.form;
            let (mode, width, spec) = (&mut p.width_mode, &mut p.width, &mut p.spec);
            ui.columns(2, |cols| {
                cols[0].label(RichText::new("Step Size").color(MUTED).size(12.5));
                optional_box(&mut cols[0], ("sl-step", id), &mut f.step);
                let mut value = match *mode { SizeMode::Auto => None, SizeMode::Fixed => Some(*width), SizeMode::Fill => Some(f32::INFINITY) };
                // Width ⚙ with ∞ only (right/strips/slider).
                let _ = &spec;
                if size_cell_plain(&mut cols[1], ("sl-width", id), "Width", &mut value, |ui| crate::bindings::variable_button(ui, "Width", id, "width", VarType::Double, b, ch)) {
                    match value { None => *mode = SizeMode::Auto, Some(v) if v.is_infinite() => *mode = SizeMode::Fill, Some(v) => { *mode = SizeMode::Fixed; *width = v; } }
                }
            });
            let color = &mut p.color;
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Active Color", id, "color", VarType::Color, b, ch, |ui| color_chip(ui, ("slc", id), color, &theme, ColorRef::None));
                crate::bindings::row_keyed(&mut cols[1], "Inactive Color", id, "inactive_color", VarType::Color, b, ch, |ui| color_chip(ui, ("sli", id), &mut f.inactive_color, &theme, ColorRef::None));
            });
            switch_line(ui, "Show Value", false, &mut f.show_value);
            switch_line(ui, "Round Value", false, &mut f.round_value);
            if f.round_value {
                ui.label(RichText::new("Num Decimal Places").color(MUTED).size(12.5));
                ui.allocate_ui(vec2(ui.available_width() / 2.0, 30.0), |ui| { number_box(ui, ("sl-dec", id), &mut f.decimals); });
            }
            ui.separator();
            switch_line(ui, "Disable", true, &mut f.disabled);
        }
        Kind::ChoiceChips => {
            // "Define Options" (right/strips/choicechips): each option as "Option N ⚙ 文A" over
            // its field with ×, then its icon ("None"); Add Option; Initial Option ⚙ 文A; the rules.
            let mut icons: Vec<String> = p.spec.get("option_icons").map(|s| s.split('\n').map(str::to_string).collect()).unwrap_or_default();
            let before = icons.clone();
            if !options_from_variable(ui, id, &mut bindings, &binding_choices) {
                let mut remove = None;
                for i in 0..p.options.len() {
                    if option_field(ui, id, i, &mut p.options[i], &mut bindings, &binding_choices) { remove = Some(i); }
                    while icons.len() <= i { icons.push(String::new()); }
                    ui.add_space(4.0);
                    crate::icon_picker::button_clearable_wide(ui, ("chip-option-icon", id, i), &mut icons[i], &custom_icons);
                    ui.add_space(4.0);
                }
                if let Some(i) = remove { p.options.remove(i); if i < icons.len() { icons.remove(i); } }
                if ui.add(egui::Label::new(RichText::new("Add Option").font(FontId::new(13.5, crate::render::bold_family())).color(Color32::from_rgb(0xF0, 0x9A, 0x6A))).sense(Sense::click())).clicked() {
                    p.options.push(format!("Option {}", p.options.len() + 1));
                }
            }
            icons.truncate(p.options.len());
            if icons != before { p.spec.insert("option_icons".into(), icons.join("\n")); }
            ui.separator();
            let c = &mut p.chips;
            text_with_translate_labeled(ui, id, "Initial Option", "initial_option", &mut bindings, &binding_choices, &mut c.initial_option);
            switch_line(ui, "Allow Multiselect", false, &mut c.multiselect);
            // Require Selection carries ⚙ (right/strips/choicechips).
            crate::bindings::row_inline(ui, "Require Selection", id, "require_selection", VarType::Boolean, &mut bindings, &binding_choices, |ui| { toggle(ui, &mut c.require_selection); });
        }
        Kind::DropDown => dropdown_props(ui, id, p, &theme, &mut bindings, &binding_choices, &custom_icons, &spacing_tokens),
        Kind::RadioButton => {
            // "Define Options" (right/dropdown, right/radiobutton): Option N with ×, Add Option,
            // then Initial Option (Value) and the dropdown's Hint Text and Disable Dropdown.
            if !options_from_variable(ui, id, &mut bindings, &binding_choices) {
                let mut remove = None;
                for i in 0..p.options.len() {
                    if option_field(ui, id, i, &mut p.options[i], &mut bindings, &binding_choices) { remove = Some(i); }
                }
                if let Some(i) = remove { p.options.remove(i); }
                if ui.add(egui::Label::new(RichText::new("Add Option").font(FontId::new(13.5, crate::render::bold_family())).color(Color32::from_rgb(0xF0, 0x9A, 0x6A))).sense(Sense::click())).clicked() {
                    p.options.push(format!("Option {}", p.options.len() + 1));
                }
            }
            ui.separator();
            let f = &mut p.form;
            ui.label(RichText::new(if k == Kind::DropDown { "Initial Option Value" } else { "Initial Option" }).color(MUTED).size(12.5));
            ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut f.initial_option).vertical_align(egui::Align::Center));
            if k == Kind::DropDown {
                property_row!(ui, "Hint Text", |ui| {
                    ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut p.hint).vertical_align(egui::Align::Center));
                });
                ui.separator();
                switch_line(ui, "Disable Dropdown", true, &mut f.disabled);
                spec_ui(ui, k, id, p, &theme, &mut bindings, &binding_choices, &custom_icons, &spacing_tokens, 0..5);
            }
            text_block(ui, k, id, p, &theme, &mut bindings, &binding_choices, Some(if k == Kind::DropDown { "DropDown Text Style" } else { "Radio Button Text Style" }));
            spec_ui(ui, k, id, p, &theme, &mut bindings, &binding_choices, &custom_icons, &spacing_tokens, if k == Kind::DropDown { 5..usize::MAX } else { 0..usize::MAX });
        }
        Kind::RatingBar => {
            // right/ratingbar: Initial Rating, Interactive, Icon Count | Icon Size, Icon Selector,
            // Rated | Unrated Color, Icon Padding, Axis.
            // Initial Rating, Icon Count (a whole number), Icon Size and both colours carry ⚙
            // (right/strips/ratingbar); the keys are those the export reads.
            let (b, ch) = (&mut bindings, &binding_choices);
            let value = &mut p.value;
            ui.columns(2, |cols| { crate::bindings::row_keyed(&mut cols[0], "Initial Rating", id, "value", VarType::Double, b, ch, |ui| { value_box(ui, ("rb-value", id), value); }); });
            let f = &mut p.form;
            switch_line(ui, "Interactive", false, &mut f.interactive);
            let (max, icon_size) = (&mut p.max, &mut p.icon_size);
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Icon Count", id, "max", VarType::Integer, b, ch, |ui| {
                    let mut count = max.round() as i64;
                    if number_box(ui, ("rb-count", id), &mut count) { *max = count.max(1) as f32; }
                });
                crate::bindings::row_keyed(&mut cols[1], "Icon Size", id, "icon_size", VarType::Double, b, ch, |ui| { number_box(ui, ("rb-size", id), icon_size); });
            });
            ui.label(RichText::new("Icon Selector").color(MUTED).size(12.5));
            let mut glyph = if p.icon.is_empty() { "star_rounded".to_string() } else { p.icon.clone() };
            if crate::icon_picker::button(ui, ("rating-icon", id), &mut glyph, &custom_icons) { p.icon = glyph; }
            let rated = &mut p.color;
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Rated Color", id, "color", VarType::Color, b, ch, |ui| color_chip(ui, ("rc", id), rated, &theme, ColorRef::None));
                crate::bindings::row_keyed(&mut cols[1], "Unrated Color", id, "unrated_color", VarType::Color, b, ch, |ui| color_chip(ui, ("ruc", id), &mut f.unrated_color, &theme, ColorRef::None));
            });
            padding_editor_labeled(ui, Some("Icon\nPadding"), &mut f.icon_padding, &spacing_tokens);
            ui.label(RichText::new("Axis").color(MUTED).size(12.5));
            dropdown(ui, if f.vertical { "Vertical" } else { "Horizontal" }, |ui| {
                if ui.selectable_label(!f.vertical, "Horizontal").clicked() { f.vertical = false; ui.close(); }
                if ui.selectable_label(f.vertical, "Vertical").clicked() { f.vertical = true; ui.close(); }
            });
        }
        Kind::CountController => {
            // right/counterbutton: Initial Count | Step Size, Minimum | Maximum; Style Properties
            // (Decrement / Increment Icon with size and colour, Disabled Icon Color); Count Text
            // Style; Content Padding.
            let f = &mut p.form;
            // Initial Count, Minimum, Maximum, the icons and their colours carry ⚙ (right/strips/counterbutton).
            let (value, step) = (&mut p.value, &mut p.step);
            ui.columns(2, |cols| {
                // Whole numbers, as the original shows them (right/live/counterbutton-0: 0 and 1).
                crate::bindings::row_keyed(&mut cols[0], "Initial Count", id, "value", VarType::Integer, &mut bindings, &binding_choices, |ui| { int_box(ui, ("cc-count", id), value); });
                cols[1].label(RichText::new("Step Size").color(MUTED).size(12.5));
                int_box(&mut cols[1], ("cc-step", id), step);
            });
            // Older projects kept the limits in min / max behind a switch; they show here and move
            // to the optional fields when edited.
            let legacy = p.limit && f.count_min.is_none() && f.count_max.is_none();
            let (mut min, mut max) = if legacy { (Some(p.min), Some(p.max)) } else { (f.count_min, f.count_max) };
            let before = (min, max);
            let (b, ch) = (&mut bindings, &binding_choices);
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Minimum", id, "count_min", VarType::Integer, b, ch, |ui| optional_box(ui, ("cc-min", id), &mut min));
                crate::bindings::row_keyed(&mut cols[1], "Maximum", id, "count_max", VarType::Integer, b, ch, |ui| optional_box(ui, ("cc-max", id), &mut max));
            });
            if (min, max) != before { f.count_min = min; f.count_max = max; p.limit = false; }
            // right/strips/counterbutton: "Style Properties", "Count Text Style" (with Content
            // Padding) and "Container Properties" are sections of their own.
            if sub_section(ui, &q, "Style Properties") {
                for (title, icon, color, salt, icon_key, color_key) in [("Decrement Icon", &mut f.decrement_icon, &mut f.decrement_color, "dec", "decrement_icon", "decrement_color"), ("Increment Icon", &mut f.increment_icon, &mut f.increment_color, "inc", "increment_icon", "increment_color")] {
                    crate::bindings::row_keyed(ui, title, id, icon_key, VarType::String, b, ch, |ui| { crate::icon_picker::button_clearable(ui, ("cc-icon", salt, id), icon, &custom_icons); });
                    let size = &mut f.control_icon_size;
                    ui.columns(2, |cols| {
                        crate::bindings::row_keyed(&mut cols[0], "Icon Size", id, "control_icon_size", VarType::Double, b, ch, |ui| { number_box(ui, ("cc-icon-size", salt, id), size); });
                        crate::bindings::row_keyed(&mut cols[1], "Icon Color", id, color_key, VarType::Color, b, ch, |ui| color_chip(ui, ("cc-icon-color", salt, id), color, &theme, ColorRef::None));
                    });
                }
                ui.columns(2, |cols| {
                    crate::bindings::row_keyed(&mut cols[0], "Disabled Icon Color", id, "disabled_icon_color", VarType::Color, b, ch, |ui| color_chip(ui, ("cc-disabled", id), &mut f.disabled_icon_color, &theme, ColorRef::None));
                });
            }
            text_block(ui, k, id, p, &theme, &mut bindings, &binding_choices, Some("Count Text Style"));
            padding_editor_labeled(ui, Some("Content\nPadding"), &mut p.form.content_padding, &spacing_tokens);
            if sub_section(ui, &q, "Container Properties") {
                size_pair(ui, k, id, p, &mut bindings, &binding_choices);
                ui.columns(2, |cols| {
                    property_row!(&mut cols[0], "Fill Color", |ui| color_chip(ui, ("cc-fill", id), &mut p.fill, &theme, ColorRef::None));
                    property_row!(&mut cols[1], "Border Color", |ui| color_chip(ui, ("cc-border", id), &mut p.border_color, &theme, ColorRef::None));
                });
                let mut radius = Some([p.radius; 4]);
                corner_radius_editor(ui, ("cc-radius", id), &mut radius);
                p.radius = radius.map(|r| r[0]).unwrap_or(0.0);
                ui.columns(2, |cols| {
                    property_row!(&mut cols[0], "Elevation", |ui| { value_box(ui, ("cc-elev", id), &mut p.elevation); });
                    property_row!(&mut cols[1], "Border Width", |ui| { value_box(ui, ("cc-bw", id), &mut p.border_width); });
                });
                ui.add_enabled_ui(false, |ui| { let mut g = false; switch_line(ui, "Gradient", false, &mut g); }).response.on_disabled_hover_text("Gradients aren't part of this version.");
            }
        }
        Kind::PinCode => property_row!(ui, "Length", |ui| {
            ui.add(egui::Slider::new(&mut p.columns, 3..=8));
        }),
        Kind::Tooltip => {
            // right/tooltip: Tooltip Type, Message (text and its block), Trigger Mode, Preferred
            // Direction.
            ui.label(RichText::new("Tooltip Type").color(MUTED).size(12.5));
            dropdown(ui, "Text", |ui| { if ui.selectable_label(true, "Text").clicked() { ui.close(); } });
            ui.label(RichText::new("Message").font(FontId::new(13.5, crate::render::bold_family())).color(TEXT));
            property_row!(ui, "Text", |ui| {
                ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut p.text).hint_text("Message...").vertical_align(egui::Align::Center));
            });
            text_block(ui, k, id, p, &theme, &mut bindings, &binding_choices, None);
            let f = &mut p.form;
            ui.label(RichText::new("Trigger Mode").color(MUTED).size(12.5));
            let trigger = f.tooltip_trigger.clone();
            dropdown(ui, &trigger, |ui| {
                for t in ["Tap", "Long Press", "Manual"] { if ui.selectable_label(trigger == t, t).clicked() { f.tooltip_trigger = t.into(); ui.close(); } }
            });
            ui.label(RichText::new("Preferred Direction").color(MUTED).size(12.5));
            dropdown(ui, if f.prefer_above { "Above" } else { "Below" }, |ui| {
                if ui.selectable_label(!f.prefer_above, "Below").clicked() { f.prefer_above = false; ui.close(); }
                if ui.selectable_label(f.prefer_above, "Above").clicked() { f.prefer_above = true; ui.close(); }
            });
            spec_ui(ui, k, id, p, &theme, &mut bindings, &binding_choices, &custom_icons, &spacing_tokens, 0..usize::MAX);
        }
        Kind::Timer => {
            // right/timer: Type, Format, Countdown Time (ms), Update Page Interval (ms), then Timer
            // Text Style.
            let f = &mut p.form;
            ui.label(RichText::new("Type").color(MUTED).size(12.5));
            dropdown(ui, if f.count_up { "Count Up" } else { "Count Down" }, |ui| {
                if ui.selectable_label(!f.count_up, "Count Down").clicked() { f.count_up = false; ui.close(); }
                if ui.selectable_label(f.count_up, "Count Up").clicked() { f.count_up = true; ui.close(); }
            });
            ui.label(RichText::new("Format").color(MUTED).size(12.5));
            let format = f.timer_format.clone();
            dropdown(ui, &format, |ui| {
                for fmt in ["mm:ss", "HH:mm:ss", "ss"] { if ui.selectable_label(format == fmt, fmt).clicked() { f.timer_format = fmt.into(); ui.close(); } }
            });
            let mut ms = p.value * 1000.0;
            ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| { property_row!(ui, if f.count_up { "Start Time (ms)" } else { "Countdown Time (ms)" }, |ui| { if value_box(ui, ("timer-ms", id), &mut ms) { p.value = ms / 1000.0; } }); });
            ui.label(RichText::new("Update Page Interval (ms)").color(MUTED).size(12.5));
            ui.allocate_ui(vec2(ui.available_width() / 2.0, 30.0), |ui| { value_box(ui, ("timer-interval", id), &mut f.update_interval_ms); });
            text_block(ui, k, id, p, &theme, &mut bindings, &binding_choices, Some("Timer Text Style"));
        }
        Kind::CustomWidget => {
            egui::ComboBox::from_id_salt(("custom_widget", id)).selected_text(&p.custom_name).show_ui(ui, |ui| {
                for file in sources.iter().filter(|f| f.category == "Widgets") { ui.selectable_value(&mut p.custom_name, file.name.clone(), &file.name); }
            });
            if let Some((idx, file)) = sources.iter().enumerate().find(|(_, f)| f.category == "Widgets" && f.name == p.custom_name) {
                if ui.button("</> Open custom widget code").clicked() { open_custom = Some(idx); }
                let var_names: Vec<_> = vars.iter().map(|(n, _)| n.clone()).collect();
                crate::custom::arguments_ui(ui, file, &mut p.custom_args, "", &var_names);
                for arg in file.parameters.iter().filter(|arg| arg.ty == "Action") {
                    if let Some(trigger) = p.custom_args.get(&arg.name).and_then(|v| Trigger::ALL.iter().copied().find(|t| t.label() == v)) {
                        if ui.button(format!("⚡ Edit {} flow", arg.name)).clicked() { open_custom_flow = Some((id, trigger)); }
                    }
                }
            } else { ui.colored_label(RED, "Missing custom widget definition"); }
            ui.label(RichText::new("Use the Actions tab to connect this widget to an action flow. Local Run renders its Dart code.").color(MUTED).size(12.0));
        }
        Kind::ComponentRef => {
            property_row!(ui, "Component", |ui| {
                let cur = comps.iter().find(|c| c.0 == p.component).map(|c| c.1.clone()).unwrap_or("Missing".into());
                egui::ComboBox::from_id_salt(("cr", id)).selected_text(cur).show_ui(ui, |ui| {
                    for (cid, name) in &comps {
                        ui.selectable_value(&mut p.component, *cid, name);
                    }
                });
            });
            if let Some(component) = comps.iter().find(|(id,_)| *id == p.component) {
                ui.label(RichText::new(format!("{} Parameters", component.1)).strong());
            }
            if let Some(component) = component_definitions.iter().find(|component| component.id == p.component) {
                for variable in component.root.inspector.component_parameters.iter().filter(|v| v.ty != VarType::ChildWidget) {
                    crate::inspector::component_parameter_ui(ui, variable, &mut n.inspector.component_arguments, &binding_choices);
                }
            }
        }
        _ => extra_props(ui, k, id, p, &theme, &vars, &mut bindings, &binding_choices, &child_names),
    }); }

    if k == Kind::IconButton {
        let b = &mut p.button;
        let (bd, ch) = (&mut bindings, &binding_choices);
        section(ui, &q, "Icon Properties", "icon size color", |ui| {
            // "Icon Properties ⚙", Icon Size ⚙ | Icon Color ⚙ (right/strips/iconbutton).
            title_variable_button(ui, "Icon", id, "icon", VarType::String, bd, ch);
            ui.label(RichText::new("Icon").color(MUTED).size(12.5));
            crate::icon_picker::button(ui, ("icon-button", id), &mut p.icon, &custom_icons);
            let (size, color) = (&mut p.icon_size, &mut p.color);
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Icon Size", id, "icon_size", VarType::Double, bd, ch, |ui| { number_box(ui, ("ib-icon-size", id), size); });
                crate::bindings::row_keyed(&mut cols[1], "Icon Color", id, "color", VarType::Color, bd, ch, |ui| color_chip(ui, ("ibc", id), color, &theme, ColorRef::None));
            });
        });
        if matches_query(&q, "Show Loading Indicator Disable Button Hover Style") {
            ui.add_space(4.0);
            crate::bindings::row_inline(ui, "Show Loading Indicator", id, "show_loading", VarType::Boolean, bd, ch, |ui| { toggle(ui, &mut p.form.loading); });
            ui.separator();
            switch_line(ui, "Disable", true, &mut b.disable_options);
            if b.disable_options {
                ui.columns(2, |cols| {
                    property_row!(&mut cols[0], "Disabled Color", |ui| color_chip(ui, ("ibdc", id), &mut b.disabled_color, &theme, ColorRef::None));
                    property_row!(&mut cols[1], "Disabled Icon Color", |ui| color_chip(ui, ("ibdi", id), &mut b.disabled_text_color, &theme, ColorRef::None));
                });
            }
            ui.separator();
            switch_line(ui, "Button Hover Style", true, &mut b.hover_style);
            if b.hover_style {
                ui.columns(2, |cols| {
                    property_row!(&mut cols[0], "Hover Color", |ui| color_chip(ui, ("ibhc", id), &mut b.hover_color, &theme, ColorRef::None));
                    property_row!(&mut cols[1], "Hover Icon Color", |ui| color_chip(ui, ("ibhi", id), &mut b.hover_text_color, &theme, ColorRef::None));
                });
            }
            ui.separator();
        }
    }
    if k == Kind::ChoiceChips {
        section(ui, &q, "Layout", "layout type chip spacing row spacing alignment", |ui| {
            ui.label(RichText::new("Layout Type").color(MUTED).size(12.5));
            dropdown(ui, "Wrap", |ui| { if ui.selectable_label(true, "Wrap").clicked() { ui.close(); } });
            // Both with ⚙ (right/strips/choicechips).
            let (spacing, row_spacing) = (&mut p.spacing, &mut p.chips.row_spacing);
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Chip Spacing", id, "spacing", VarType::Double, &mut bindings, &binding_choices, |ui| { number_box(ui, ("chip-spacing", id), spacing); });
                crate::bindings::row_keyed(&mut cols[1], "Row Spacing", id, "row_spacing", VarType::Double, &mut bindings, &binding_choices, |ui| { optional_box(ui, ("row-spacing", id), row_spacing); });
            });
            ui.label(RichText::new("Alignment").color(MUTED).size(12.5));
            let current = p.chips.alignment.clone();
            dropdown(ui, &current, |ui| {
                for a in ["Start", "Center", "End", "Space Between", "Space Around", "Space Evenly"] {
                    if ui.selectable_label(current == a, a).clicked() { p.chips.alignment = a.into(); ui.close(); }
                }
            });
        });
        if matches_query(&q, "Disable") {
            ui.add_space(6.0);
            switch_line(ui, "Disable", true, &mut p.chips.disabled);
            ui.add_space(6.0);
            ui.separator();
        }
        for selected in [true, false] {
            let title = if selected { "Selected Chip Style" } else { "Unselected Chip Style" };
            let fill = &mut p.fill;
            let look = if selected { &mut p.chips.selected } else { &mut p.chips.unselected };
            // Every row with ⚙ and the radius editor (right/strips/choicechips); the variables'
            // keys are chip_keys(selected), read by the export.
            let [kc, ki, ks, ke, kb, kw] = chip_keys(selected);
            let (b, ch) = (&mut bindings, &binding_choices);
            section(ui, &q, title, "color icon size elevation border radius label padding", |ui| {
                ui.columns(2, |cols| {
                    crate::bindings::row_keyed(&mut cols[0], "Color", id, kc, VarType::Color, b, ch, |ui| {
                        if selected { color_chip(ui, ("chip-sel", id), fill, &theme, ColorRef::None); }
                        else { color_chip(ui, ("chip-unsel", id), &mut look.color, &theme, ColorRef::None); }
                    });
                    crate::bindings::row_keyed(&mut cols[1], "Icon Color", id, ki, VarType::Color, b, ch, |ui| color_chip(ui, ("chip-icon", id, selected), &mut look.icon_color, &theme, ColorRef::None));
                });
                ui.columns(2, |cols| {
                    crate::bindings::row_keyed(&mut cols[0], "Icon Size", id, ks, VarType::Double, b, ch, |ui| optional_box(ui, ("chip-icon-size", id, selected), &mut look.icon_size));
                    crate::bindings::row_keyed(&mut cols[1], "Elevation", id, ke, VarType::Double, b, ch, |ui| { value_box(ui, ("chip-elevation", id, selected), &mut look.elevation); });
                });
                ui.columns(2, |cols| {
                    crate::bindings::row_keyed(&mut cols[0], "Border Color", id, kb, VarType::Color, b, ch, |ui| color_chip(ui, ("chip-border", id, selected), &mut look.border_color, &theme, ColorRef::None));
                    crate::bindings::row_keyed(&mut cols[1], "Border Width", id, kw, VarType::Double, b, ch, |ui| optional_box(ui, ("chip-border-width", id, selected), &mut look.border_width));
                });
                let mut radius = Some([look.radius; 4]);
                corner_radius_editor(ui, (if selected { "chip-radius-sel" } else { "chip-radius-unsel" }, id), &mut radius);
                if let Some(r) = radius { look.radius = r[0]; }
                padding_editor_labeled(ui, Some("Label\nPadding"), &mut look.padding, &spacing_tokens);
                // Its label's text style, a section of its own (right/strips/choicechips).
                if sub_section(ui, "", if selected { "Selected Text Style" } else { "Unselected Text Style" }) {
                    text_look_block(ui, ("chip-text", id, if selected { "sel" } else { "unsel" }), &mut look.text, &theme);
                }
            });
        }
    }
    if k == Kind::TextField {
        section(ui, &q, "Label Properties", "label text align hint", |ui| {
            let tf = &mut p.text_field;
            property_row!(ui, "Label Text", |ui| {
                ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut p.label).vertical_align(egui::Align::Center));
            });
            switch_line(ui, "Align Label With Hint", false, &mut tf.align_label_with_hint);
            spec_ui(ui, k, id, p, &theme, &mut bindings, &binding_choices, &custom_icons, &spacing_tokens, 0..4);
        });
        section(ui, &q, "Hint Properties", "hint text", |ui| {
            property_row!(ui, "Hint Text", |ui| {
                ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut p.hint).vertical_align(egui::Align::Center));
            });
            spec_ui(ui, k, id, p, &theme, &mut bindings, &binding_choices, &custom_icons, &spacing_tokens, 4..8);
        });
        section(ui, &q, "Input Decoration Properties", "input border type filled border fill focus error width radius hover content padding dense", |ui| {
            let tf = &mut p.text_field;
            ui.label(RichText::new("Input Border Type").color(MUTED).size(12.5));
            let shown = if tf.border_type.is_empty() { "Outline".to_string() } else { tf.border_type.clone() };
            dropdown(ui, &shown, |ui| {
                for kind in ["Outline", "Underline", "None"] { if ui.selectable_label(shown == kind, kind).clicked() { tf.border_type = kind.into(); ui.close(); } }
            });
            let mut filled = !tf.not_filled;
            if switch_line(ui, "Filled", false, &mut filled).changed() { tf.not_filled = !filled; }
            ui.columns(2, |cols| {
                property_row!(&mut cols[0], "Border Color", |ui| color_chip(ui, ("tfb", id), &mut p.border_color, &theme, ColorRef::None));
                property_row!(&mut cols[1], "Fill Color", |ui| color_chip(ui, ("tff", id), &mut p.fill, &theme, ColorRef::None));
            });
            ui.columns(2, |cols| {
                cols[0].label(RichText::new("Focus Border Color").color(MUTED).size(12.5));
                color_chip(&mut cols[0], ("tffb", id), &mut tf.focus_border_color, &theme, ColorRef::None);
            });
            ui.columns(2, |cols| {
                cols[0].label(RichText::new("Error Border Color").color(MUTED).size(12.5));
                color_chip(&mut cols[0], ("tfeb", id), &mut tf.error_border_color, &theme, ColorRef::None);
            });
            ui.columns(2, |cols| {
                property_row!(&mut cols[0], "Border Width", |ui| { number_box(ui, ("tf-border-width", id), &mut p.border_width); });
                property_row!(&mut cols[1], "Border Radius", |ui| { number_box(ui, ("tf-radius", id), &mut p.radius); });
            });
            ui.columns(2, |cols| {
                cols[0].label(RichText::new("Hover Color").color(MUTED).size(12.5));
                color_chip(&mut cols[0], ("tfh", id), &mut tf.hover_color, &theme, ColorRef::None);
            });
            padding_editor_labeled(ui, Some("Content\nPadding"), &mut tf.content_padding, &spacing_tokens);
            switch_line(ui, "Dense", false, &mut tf.dense);
            spec_ui(ui, k, id, p, &theme, &mut bindings, &binding_choices, &custom_icons, &spacing_tokens, 8..12);
        });
        section(ui, &q, "Icon Properties", "prefix icon", |ui| {
            ui.label(RichText::new("Prefix Icon").color(MUTED).size(12.5));
            crate::icon_picker::button(ui, ("textfield-icon", id), &mut p.icon, &custom_icons);
            if !p.icon.is_empty() && crate::settings_ui::add_animated(ui, "Remove Icon", true).clicked() { p.icon.clear(); }
        });
    }
    // The original has no "Dimensions" section (right/strips): sizes sit in each widget's own
    // section as the Width | Height pair. Custom widgets keep theirs under "Custom Widget".
    if k == Kind::CustomWidget {
        section(ui, &q, "Custom Widget", "width height size", |ui| {
            size_pair(ui, k, id, p, &mut bindings, &binding_choices);
            ui.checkbox(&mut p.enforce_custom_widget_dimensions, "Enforce Width and Height")
                .on_hover_text("Wrap this custom widget in a Container with the specified width and height. Disable this when the widget handles its own dimensions.");
        });
    }
    if k == Kind::Button {
        // right/strips/button: Width | Height with ⚙, PX | % and ∞; Fill Color | Elevation and
        // Border Color | Border Width with ⚙; the corner editor (⚙ on its value); Button Padding;
        // Show Loading Indicator ⚙.
        section(ui, &q, "Button Default Style", "width height fill elevation border radius padding loading", |ui| {
            size_pair(ui, k, id, p, &mut bindings, &binding_choices);
            let (bd, ch) = (&mut bindings, &binding_choices);
            let (fill, elevation) = (&mut p.fill, &mut p.elevation);
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Fill Color", id, "fill", VarType::Color, bd, ch, |ui| color_chip(ui, ("bf", id), fill, &theme, ColorRef::theme("Primary")));
                crate::bindings::row_keyed(&mut cols[1], "Elevation", id, "elevation", VarType::Double, bd, ch, |ui| { number_box(ui, ("button-elevation", id), elevation); });
            });
            let (border, border_width) = (&mut p.border_color, &mut p.border_width);
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Border Color", id, "border_color", VarType::Color, bd, ch, |ui| color_chip(ui, ("bb", id), border, &theme, ColorRef::None));
                crate::bindings::row_keyed(&mut cols[1], "Border Width", id, "border_width", VarType::Double, bd, ch, |ui| { number_box(ui, ("button-border-width", id), border_width); });
            });
            radius_rows(ui, ("button-radius", id), id, p, bd, ch);
            padding_editor_labeled(ui, Some("Button\nPadding"), &mut p.padding, &spacing_tokens);
            let b = &mut p.button;
            crate::bindings::row_inline(ui, "Show Loading Indicator", id, "show_loading", VarType::Boolean, bd, ch, |ui| { toggle(ui, &mut b.show_loading); });
        });
        let b = &mut p.button;
        for (title, value) in [("Button Disable Options", &mut b.disable_options), ("Button Hover Style", &mut b.hover_style)] {
            if !matches_query(&q, title) { continue; }
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).font(FontId::new(13.5, crate::render::bold_family())).color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { toggle(ui, value); });
            });
            ui.separator();
        }
        if b.disable_options {
            crate::bindings::condition_box(ui, id, "disabled", &mut bindings, &binding_choices);
            ui.checkbox(&mut b.disable_preview, RichText::new("Preview in UI Builder").color(MUTED).size(12.5));
            ui.columns(2, |cols| {
                property_row!(&mut cols[0], "Disabled Color", |ui| color_chip(ui, ("bdc", id), &mut b.disabled_color, &theme, ColorRef::None));
                property_row!(&mut cols[1], "Text/Icon Color", |ui| color_chip(ui, ("bdt", id), &mut b.disabled_text_color, &theme, ColorRef::None));
            });
        }
        if b.hover_style {
            ui.columns(2, |cols| {
                property_row!(&mut cols[0], "Fill Color", |ui| color_chip(ui, ("bhc", id), &mut b.hover_color, &theme, ColorRef::None));
                property_row!(&mut cols[1], "Border Color", |ui| color_chip(ui, ("bhb", id), &mut b.hover_border_color, &theme, ColorRef::None));
            });
            ui.columns(2, |cols| {
                property_row!(&mut cols[0], "Text/Icon Color", |ui| color_chip(ui, ("bht", id), &mut b.hover_text_color, &theme, ColorRef::None));
                cols[1].label(RichText::new("Elevation").color(MUTED).size(12.5));
                optional_box(&mut cols[1], ("bhe", id), &mut b.hover_elevation);
            });
        }
        // "Icon Properties ⚙" (the icon can come from a variable), Icon Size | Icon Color with ⚙,
        // Icon Position as the panel's dropdown (right/strips/button).
        let title_w = ui.painter().layout_no_wrap("Icon Properties".to_string(), FontId::new(13.5, crate::render::bold_family()), TEXT).size().x;
        let top = ui.cursor().min + vec2(0.0, 6.0);
        let icon_at = egui::Rect::from_min_size(egui::pos2(top.x + title_w + 2.0, top.y + 2.5), vec2(23.0, 21.0));
        let (bd, ch) = (&mut bindings, &binding_choices);
        section(ui, &q, "Icon Properties", "icon size color position padding", |ui| {
            ui.label(RichText::new("Icon").color(MUTED).size(12.5));
            ui.horizontal(|ui| {
                if p.icon.is_empty() {
                    if crate::settings_ui::outlined(ui, Some('\u{e13d}'), "Add", 30.0).clicked() { p.icon = "add".into(); }
                } else {
                    crate::icon_picker::button_clearable(ui, ("button-icon", id), &mut p.icon, &custom_icons);
                }
            });
            let icon_size = &mut p.icon_size;
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Icon Size", id, "icon_size", VarType::Double, bd, ch, |ui| { number_box(ui, ("button-icon-size", id), icon_size); });
                crate::bindings::row_keyed(&mut cols[1], "Icon Color", id, "icon_color", VarType::Color, bd, ch, |ui| color_chip(ui, ("bic", id), &mut b.icon_color, &theme, ColorRef::None));
            });
            ui.label(RichText::new("Icon Position").color(MUTED).size(12.5));
            dropdown(ui, if b.icon_trailing { "Trailing" } else { "Leading" }, |ui| {
                if ui.selectable_label(!b.icon_trailing, "Leading").clicked() { b.icon_trailing = false; ui.close(); }
                if ui.selectable_label(b.icon_trailing, "Trailing").clicked() { b.icon_trailing = true; ui.close(); }
            });
            padding_editor_labeled(ui, Some("Icon\nPadding"), &mut b.icon_padding, &spacing_tokens);
        });
        if matches_query(&q, "Icon Properties") {
            crate::bindings::variable_button_at(ui, icon_at, "Icon", id, "icon", VarType::String, bd, ch);
        }
    }
    if matches!(k, Kind::ListTile | Kind::CheckboxListTile | Kind::SwitchListTile) {
        // right/strips/listtile, switchlisttile: "Title ⌄" and "Subtitle ⌄" with Text ⚙ 文A and a
        // full text style whose size, colour and spacing carry ⚙.
        for (title, look, text_key) in [("Title", 0usize, "text"), ("Subtitle", 1, "label")] {
            section(ui, &q, title, "text style font", |ui| {
                text_with_translate(ui, id, text_key, &mut bindings, &binding_choices, if look == 0 { &mut p.text } else { &mut p.label });
                let look = if look == 0 { &mut p.list_tile.title } else { &mut p.list_tile.subtitle };
                text_look_block_bound(ui, ("lt-look", id, text_key), look, &theme, Some((&mut bindings, &binding_choices)));
            });
        }
    }
    if k == Kind::ListTile {
        // "Leading / Trailing Icon Properties ⚙": the icon can come from a variable (right/strips/listtile).
        let title_button = |ui: &mut Ui, title: &str| {
            let w = ui.painter().layout_no_wrap(title.to_string(), FontId::new(13.5, crate::render::bold_family()), TEXT).size().x;
            let top = ui.cursor().min + vec2(0.0, 6.0);
            egui::Rect::from_min_size(egui::pos2(top.x + w + 2.0, top.y + 2.5), vec2(23.0, 21.0))
        };
        let leading_at = title_button(ui, "Leading Icon Properties");
        section(ui, &q, "Leading Icon Properties", "leading icon", |ui| {
            ui.label(RichText::new("Icon").color(MUTED).size(12.5));
            let mut icon = p.spec.get("leading_icon").cloned().unwrap_or_default();
            if crate::icon_picker::button_clearable(ui, ("lt-leading", id), &mut icon, &custom_icons) {
                if icon.is_empty() { p.spec.remove("leading_icon"); } else { p.spec.insert("leading_icon".into(), icon); }
            }
        });
        crate::bindings::variable_button_at(ui, leading_at, "Leading Icon", id, "leading_icon", VarType::String, &mut bindings, &binding_choices);
        let trailing_at = title_button(ui, "Trailing Icon Properties");
        section(ui, &q, "Trailing Icon Properties", "trailing icon color size", |ui| {
            ui.label(RichText::new("Icon").color(MUTED).size(12.5));
            crate::icon_picker::button_clearable(ui, ("lt-icon", id), &mut p.icon, &custom_icons);
            ui.columns(2, |cols| {
                property_row!(&mut cols[0], "Icon Size", |ui| {
                    let mut size = if p.icon_size > 0.0 { p.icon_size } else { 24.0 };
                    if value_box(ui, ("lt-icon-size", id), &mut size) { p.icon_size = size; }
                });
                property_row!(&mut cols[1], "Icon Color", |ui| color_chip(ui, ("lt-icon-color", id), &mut p.color, &theme, ColorRef::None));
            });
        });
        crate::bindings::variable_button_at(ui, trailing_at, "Trailing Icon", id, "trailing_icon", VarType::String, &mut bindings, &binding_choices);
    }
    let _ = editing_component;
    p.bindings = bindings;
    if k == Kind::ConditionalBuilder {
        let want: usize = n.props.spec.get("cb_branches").and_then(|v| v.parse().ok()).unwrap_or(2);
        // A new Else If gets an empty branch before ELSE; a deleted one takes its branch with it.
        if let Some(i) = n.props.spec.remove("cb_remove").and_then(|v| v.parse::<usize>().ok()) { if i < n.children.len() && n.children.len() > want { n.children.remove(i); } }
        while n.children.len() < want { let at = if n.children.len() >= 2 { n.children.len() - 1 } else { n.children.len() }; n.children.insert(at, Node::new(Kind::PlaceholderWidget)); }
        while n.children.len() > want { n.children.remove(want - 1); }
    }
    // Row, Column, ListView and Text show no "Additional Properties" (captures): their
    // settings sit in their own sections.
    // Nor do Image, CircleImage, GridView and Stack (right/strips).
    if !matches!(k, Kind::Row | Kind::Column | Kind::Flex | Kind::ListView | Kind::Text | Kind::Image | Kind::CircleImage | Kind::GridView | Kind::Stack) && matches_query(&q,"Additional Properties keyboard input scroll axis overflow") {crate::inspector::advanced_ui(ui,&q,n,&binding_choices);}
    if matches_query(&q, "Additional Flutter Properties") { crate::inspector::additional_ui(ui, &q, n); }
    if let Some(source) = imported_image { if !app.project.assets.contains(&source) { app.project.assets.push(source); } }
    if let Some(error) = image_error { app.toast(error); }
    if layout_undone { app.toast("Change undone\nThat change would have crashed the layout, so it was undone."); }
    if let Some((id, trigger)) = open_custom_flow {
        app.flow_editor = Some(crate::actions::FlowEditor::new(crate::actions::FlowTarget::Widget(id), trigger));
        app.right = RightTab::Actions;
    }
    if let Some(idx) = open_custom {
        app.schema.code_return = None;
        app.schema.code_sel = idx;
        app.schema.code_tab = 0;
        app.left = LeftTab::CustomCode;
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

fn page_props(app: &mut FlowApp, ui: &mut Ui) {
    let theme = app.project.theme.clone();
    let q = app.prop_query.clone();
    let show_nav = app.project.show_nav_bar;
    let choices = crate::inspector::scoped_choices(app);
    let Some(pg) = app.page_mut() else { return };
    // "Visibility ⌄" with Opacity, as the live 7.2.41 capture (33-scaffold.png).
    section(ui, &q, "Visibility", "opacity animated curve duration", |ui| {
        crate::opacity::ui(ui, &mut pg.opacity, &choices);
    });
    // Original capture 250, tour videos and App strings 0x42ae420 / 0x3db3170;
    // generator excerpts and provenance: evidence/completion-20261111.
    section(ui, &q, "Page (Scaffold) Properties", "background safe independent edges top left right bottom keyboard accessibility android back resize bottom inset", |ui| {
        // Background Color carries ⚙ (right/strips/page).
        let page_id = pg.id;
        let (background, page_bindings) = (&mut pg.background, &mut pg.bindings);
        crate::bindings::row_keyed(ui, "Background Color", page_id, "background", VarType::Color, page_bindings, &choices, |ui| {
            color_chip(ui, ("pbg", page_id), background, &theme, ColorRef::theme("Primary Background"));
        });
        // Safe Area: [independent edges] [all edges] mode icons, then the switch.
        ui.horizontal(|ui| {
            let label = ui.add(egui::Label::new(RichText::new("Safe Area").color(MUTED).size(12.5)).sense(Sense::click()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut safe = pg.effective_safe_area_edges().any();
                if toggle(ui, &mut safe).changed() || label.clicked() {
                    if label.clicked() { safe = !safe; }
                    pg.set_safe_area_enabled(safe);
                }
                ui.add_space(6.0);
                let independent = pg.safe_area_edges.is_some();
                egui::Frame::new().fill(PANEL2).corner_radius(8).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (glyph, tip, mode) in [(LUCIDE_SQUARE, "Safe Area", false), (LUCIDE_SCAN, "Independent Safe Area", true)] {
                        let on = independent == mode;
                        let b = egui::Button::new(lucide_text(glyph, 15.0).color(if on { TEXT } else { MUTED }))
                            .fill(if on { Color32::from_rgb(0x2C, 0x2E, 0x34) } else { Color32::TRANSPARENT }).corner_radius(6.0).min_size(vec2(30.0, 28.0));
                        let r = ui.add(b).on_hover_text(tip);
                        r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, tip));
                        if r.clicked() && !on { pg.select_safe_area_mode(mode); }
                    }
                });
            });
        });
        if let Some(edges) = &mut pg.safe_area_edges {
            egui::Grid::new("page-safe-area-edges").num_columns(2).spacing(vec2(18.0, 6.0)).show(ui, |ui| {
                ui.checkbox(&mut edges.top, "Top");
                ui.checkbox(&mut edges.bottom, "Bottom");
                ui.end_row();
                ui.checkbox(&mut edges.left, "Left");
                ui.checkbox(&mut edges.right, "Right");
                ui.end_row();
            });
        }
        page_toggle(ui, "Hide Keyboard on Tap", &mut pg.hide_keyboard_on_tap);
        page_toggle(ui, "Exclude Background Dismiss from Accessibility", &mut pg.exclude_background_dismiss_from_accessibility);
        page_toggle(ui, "Disable Android Back Button", &mut pg.disable_android_back_button);
        page_toggle(ui, "Disable Resize To Avoid Bottom Inset", &mut pg.disable_resize_to_avoid_bottom_inset);
    });
    section(ui, &q, "Nav Bar Item Properties", "nav bar", |ui| {
        let mut on = pg.nav_item.is_some();
        if page_toggle(ui, "Show on Nav Bar", &mut on).changed() {
            pg.nav_item = if on { Some(NavItem { label: pg.name.clone(), icon: "home".into() }) } else { None };
        }
        if let Some(it) = pg.nav_item.as_mut() {
            row(ui, "Label", |ui| {
                ui.text_edit_singleline(&mut it.label);
            });
            row(ui, "Icon", |ui| icon_combo(ui, "navico", &mut it.icon));
            let _ = show_nav;
        }
    });
    section(ui, &q, "Additional Flutter Properties", "flutter", |ui| {
        ui.label(RichText::new(format!("Route {}", pg.route)).color(MUTED).size(12.0));
    });
}

/// Properties of a Scaffold page element selected in the widget tree. Labels are
/// App strings: Background Color, Text Color, Center Title, Back Button,
/// Elevation, Title, Icon.
pub fn page_element_props(app: &mut FlowApp, ui: &mut Ui, element: &str) {
    let theme = app.project.theme.clone();
    let Some(pg) = app.page_mut() else { return };
    match element {
        "AppBar" => if let Some(ab) = pg.app_bar.as_mut() {
            // The capture's order (right/appbar/ab-0.png).
            ui.label(RichText::new("Background Color").color(MUTED).size(12.5));
            color_chip(ui, "abf", &mut ab.fill, &theme, ColorRef::theme("Primary"));
            ui.label(RichText::new("Elevation").color(MUTED).size(12.5));
            value_box(ui, "ab-elevation", &mut ab.elevation);
            switch_line(ui, "Show Default Button", false, &mut ab.back_button);
            if ab.back_button {
                ui.label(RichText::new("Default Button Color").color(MUTED).size(12.5));
                color_chip(ui, "abb", &mut ab.button_color, &theme, ColorRef::None);
            }
            ui.add_space(4.0);
            ui.separator();
            section(ui, "", "Layout Properties", "appbar height toolbar", |ui| {
                ui.label(RichText::new("AppBar Height").color(MUTED).size(12.5));
                optional_box(ui, "ab-height", &mut ab.appbar_height);
                ui.label(RichText::new("Toolbar Height").color(MUTED).size(12.5));
                optional_box(ui, "ab-toolbar", &mut ab.toolbar_height);
            });
            section(ui, "", "Title Properties", "title center", |ui| {
                ui.label(RichText::new("Title").color(MUTED).size(12.5));
                ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut ab.title).vertical_align(egui::Align::Center));
                ui.label(RichText::new("Text Color").color(MUTED).size(12.5));
                color_chip(ui, "abt", &mut ab.text_color, &theme, ColorRef::Custom([255, 255, 255, 255]));
                switch_line(ui, "Center Title", false, &mut ab.center_title);
            });
        },
        "FloatingActionButton" => if let Some(icon) = pg.fab.as_mut() {
            row(ui, "Icon", |ui| icon_combo(ui, "fabico", icon));
        },
        _ => {}
    }
}

/// Full-width colour field: swatch, token name and a clear (×) that restores
/// the default, as the original's Background Color field.
fn color_chip(ui: &mut Ui, id: impl std::hash::Hash, c: &mut ColorRef, theme: &Theme, default: ColorRef) {
    let shown = match c {
        ColorRef::Theme(n) => n.clone(),
        // Flutter's named colours read by name (right/strips: "White", "Transparent").
        ColorRef::Custom([255, 255, 255, 255]) => "White".into(),
        ColorRef::Custom([0, 0, 0, 255]) => "Black".into(),
        ColorRef::Custom([_, _, _, 0]) => "Transparent".into(),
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
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width().min(160.0), 30.0), Sense::click());
    ui.painter().rect(r, CornerRadius::same(8), Color32::TRANSPARENT, Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), StrokeKind::Inside);
    let sw = egui::Rect::from_center_size(r.left_center() + vec2(17.0, 0.0), vec2(15.0, 15.0));
    ui.painter().rect(sw, CornerRadius::same(4), swatch, Stroke::new(1.0, BORDER), StrokeKind::Inside);
    let room = r.width() - 33.0 - 26.0;
    let mut label = shown.clone();
    let font = FontId::proportional(13.0);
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

fn page_toggle(ui: &mut Ui, label: &str, on: &mut bool) -> egui::Response {
    ui.horizontal(|ui| {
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
    use crate::audit::ui_test::click;

    #[test]
    fn page_scaffold_controls_edit_persisted_options_at_both_editor_sizes() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            app.selected = None;
            app.prop_query = "Scaffold".into();
            click(&ctx, &mut app, size, "Exclude Background Dismiss from Accessibility");
            click(&ctx, &mut app, size, "Disable Android Back Button");
            if size[1] < 800.0 {
                crate::audit::ui_test::frame(&ctx, &mut app, size, vec![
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
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            app.selected = None;
            app.prop_query = "Scaffold".into();
            // The mode icons carry the tooltips; e257 = independent edges, e167 = all edges.
            click(&ctx, &mut app, size, "\u{e257}");
            assert_eq!(app.page().unwrap().safe_area_edges, Some(SafeAreaEdges::all(true)));
            click(&ctx, &mut app, size, "Top");
            click(&ctx, &mut app, size, "Right");
            assert_eq!(app.page().unwrap().effective_safe_area_edges(), SafeAreaEdges { left: true, top: false, right: false, bottom: true });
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

fn component_props(app: &mut FlowApp, ui: &mut Ui) {
    let types = crate::values::type_names(&app.project);
    crate::inspector::heading(ui, "Component Parameters", "Inputs supplied by each component instance.");
    let classes: Vec<(String, String)> = crate::custom_classes::classes(&app.project).into_iter().filter(|c| !c.is_enum).map(|c| (c.import, c.name)).collect();
    if let Some(root) = app.root_mut() {
        component_parameters_editor(ui, root.id, &mut root.inspector.component_parameters, &types, &classes);
    }
    crate::extra::sync_child_slots(&mut app.project);
    ui.add_space(8.0);
    if ui.button("Edit Component State").clicked() { app.right = RightTab::LocalState; }
    ui.add_space(6.0);
    if ui.button("← Back to pages").clicked() {
        app.editing = Editing::Page(app.project.initial_page);
        app.selected = None;
    }
}

/// The original's component parameter editor (round13/childwidget): a card per parameter with
/// Parameter Name, Description, Type, Is List and Required; changes stay a draft until Save
/// (Discard drops them).
fn component_parameters_editor(ui: &mut Ui, component: u64, saved: &mut Vec<crate::model::Variable>, types: &[String], classes: &[(String, String)]) {
    use crate::model::{Variable, VarType};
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
                    if crate::settings_ui::add_animated(ui, "Add Parameter", true).clicked() {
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
                if !crate::inspector::valid_identifier(&v.name) { ui.colored_label(YELLOW, "Enter a valid parameter name."); }
                if names.iter().filter(|n| **n == v.name).count() > 1 { ui.colored_label(YELLOW, "This parameter name is already in use."); }
            });
        });
        ui.add_space(6.0);
    }
    if let Some(i) = remove { draft.remove(i); }
    if crate::settings_ui::add_animated(ui, "Add Parameter", true).clicked() {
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
/// FFShaderWrapperClass / FFShaderFillClass.internalPropertyEditors (0xcb36a4 / 0xc9bec0).
/// "Shader Asset" (custom shaders) isn't rebuilt yet, so only Preset is offered.
fn shader_props(ui: &mut Ui, k: Kind, id: u64, p: &mut Props, theme: &Theme) {
    use crate::shaders::{presets_for, preset, AnimationMode};
    let fill = k == Kind::ShaderFill;
    let s = &mut p.shader;
    row(ui, "Shader Mode", |ui| {
        egui::ComboBox::from_id_salt(("shader-mode", id)).selected_text(if s.custom { "Shader Asset" } else { "Preset" }).show_ui(ui, |ui| {
            ui.selectable_value(&mut s.custom, true, "Shader Asset");
            ui.selectable_value(&mut s.custom, false, "Preset");
        });
    });
    if s.custom {
        // The project's .frag file and buildCustomUniformEditors (0xca03e0): "Uniform <n>", 0-10.
        row(ui, "Shader Asset", |ui| {
            let name = std::path::Path::new(&s.asset).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "Unset".into());
            ui.label(name);
            if ui.button("…").on_hover_text(&s.asset).clicked() {
                if let Some(file) = rfd::FileDialog::new().add_filter("Fragment shader", &["frag"]).pick_file() {
                    s.asset = file.to_string_lossy().to_string();
                }
            }
        });
        let mut remove = None;
        for (i, value) in s.uniforms.iter_mut().enumerate() {
            row(ui, &format!("Uniform {}", i + 1), |ui| {
                ui.add(egui::Slider::new(value, 0.0..=10.0));
                if ui.small_button("×").clicked() { remove = Some(i); }
            });
        }
        if let Some(i) = remove { s.uniforms.remove(i); }
        if ui.small_button("+").clicked() { s.uniforms.push(0.0); }
    }
    if !s.custom {
    row(ui, "Preset", |ui| {
        let current = preset(&s.preset).map(|p| p.label).unwrap_or("Unset");
        egui::ComboBox::from_id_salt(("shader-preset", id)).selected_text(current).show_ui(ui, |ui| {
            for option in presets_for(fill) {
                // ShaderPresetCodegenInfo: the package's shader file for this preset.
                if ui.selectable_label(s.preset == option.id, option.label).on_hover_text(format!("packages/material_palette/shaders/{}", option.frag)).clicked() && s.preset != option.id {
                    crate::shaders::set_preset(s, option.id);
                }
            }
        });
    });
    // The preset's parameters (FFShaderParam): a slider over the definition's range, or the
    // value as a number when it has none; colours with the colour picker.
    if let Some(defs) = crate::shaders::params(&s.preset) {
        for (key, value) in s.values.iter_mut() {
            let (label, range) = match defs.ranges.get(key.as_str()) {
                Some((label, min, max)) => (label.clone(), Some(*min..=*max)),
                None => (key.clone(), None),
            };
            row(ui, &label, |ui| {
                match &range {
                    Some(range) => { ui.add(egui::Slider::new(value, range.clone())); }
                    None => { ui.add(egui::DragValue::new(value).speed(0.01)); }
                }
            });
            if let Some(text) = defs.descriptions.get(key.as_str()) {
                ui.label(RichText::new(text).color(MUTED).size(11.0));
            }
        }
        for (key, color) in s.colors.iter_mut() {
            row(ui, key, |ui| color_field(ui, ("shader-color", id, key.as_str()), color, theme, false));
            if let Some(text) = defs.descriptions.get(key.as_str()) {
                ui.label(RichText::new(text).color(MUTED).size(11.0));
            }
        }
    }
    }
    let taps = !s.custom && preset(&s.preset).is_some_and(|p| p.taps);
    if taps {
        row(ui, "Interactive", |ui| {
            let mut on = s.interactive.unwrap_or(true);
            if toggle(ui, &mut on).on_hover_text("Enable touch interaction").changed() {
                s.interactive = Some(on);
            }
        });
    }
    row(ui, "Time Animation Behavior", |ui| {
        egui::ComboBox::from_id_salt(("shader-anim", id)).selected_text(s.animation_mode.label()).show_ui(ui, |ui| {
            for mode in AnimationMode::ALL {
                ui.selectable_value(&mut s.animation_mode, mode, mode.label());
            }
        });
    });
    ui.label(RichText::new("Implicit to set animation time like another widget parameter, Continuous to run the default animation constantly, Explicit to set the exact animation curve and duration.").color(MUTED).size(11.0));
    match s.animation_mode {
        // SliderOptions from the editors (0xcb36a4): Time 0-10, Duration 0-10000 ms, Delay 0-5000 ms,
        // Range 0-1.
        AnimationMode::Implicit => row(ui, "Time", |ui| {
            ui.add(egui::Slider::new(&mut s.time, 0.0..=10.0));
        }),
        AnimationMode::Explicit => {
            row(ui, "Animation Curve", |ui| {
                let shown = s.curve.clone().unwrap_or_else(|| "Unset".into());
                egui::ComboBox::from_id_salt(("shader-curve", id)).selected_text(shown).show_ui(ui, |ui| {
                    for curve in crate::actions::CURVE_CHOICES {
                        let value = (*curve != "Unset").then(|| curve.to_string());
                        ui.selectable_value(&mut s.curve, value, *curve);
                    }
                });
            });
            for (label, value, default, max) in [("Duration (ms)", &mut s.duration_ms, 2000.0, 10000.0), ("Delay (ms)", &mut s.delay_ms, 0.0, 5000.0)] {
                row(ui, label, |ui| {
                    let mut v = value.unwrap_or(default);
                    if ui.add(egui::Slider::new(&mut v, 0.0..=max)).changed() {
                        *value = Some(v);
                    }
                });
            }
            row(ui, "Loop", |ui| { toggle(ui, &mut s.looping); });
            row(ui, "Reverse", |ui| { toggle(ui, &mut s.reverse); });
            row(ui, "Invert", |ui| { toggle(ui, &mut s.invert); });
            for (label, value, default) in [("Range Start", &mut s.range_start, 0.0), ("Range End", &mut s.range_end, 1.0)] {
                row(ui, label, |ui| {
                    let mut v = value.unwrap_or(default);
                    if ui.add(egui::Slider::new(&mut v, 0.0..=1.0)).changed() {
                        *value = Some(v);
                    }
                });
            }
        }
        AnimationMode::Continuous => {}
    }
    if taps {
        row(ui, "Persist Taps", |ui| {
            let mut on = s.persist_taps.unwrap_or(false);
            if toggle(ui, &mut on).on_hover_text("Keep tap effects visible after touch ends").changed() {
                s.persist_taps = Some(on);
            }
        });
        // buildTapAnimationEditors (0xc9da9c): every row starts unset.
        ui.label(RichText::new("Tap Animation").strong());
        ui.label(RichText::new("Configure the animation played for each tap on interactive shaders.").color(MUTED).size(11.0));
        let tap = &mut s.tap;
        row(ui, "Curve", |ui| {
            let shown = tap.curve.clone().unwrap_or_else(|| "Unset".into());
            egui::ComboBox::from_id_salt(("shader-tap-curve", id)).selected_text(shown).show_ui(ui, |ui| {
                for curve in crate::actions::CURVE_CHOICES {
                    let value = (*curve != "Unset").then(|| curve.to_string());
                    ui.selectable_value(&mut tap.curve, value, *curve);
                }
            });
        });
        for (label, value, max) in [("Duration (ms)", &mut tap.duration_ms, 10000.0), ("Delay (ms)", &mut tap.delay_ms, 5000.0)] {
            row(ui, label, |ui| {
                let mut v = value.unwrap_or(0.0);
                if ui.add(egui::Slider::new(&mut v, 0.0..=max)).changed() { *value = Some(v); }
            });
        }
        for (label, value) in [("Reverse", &mut tap.reverse), ("Invert", &mut tap.invert)] {
            row(ui, label, |ui| {
                let mut on = value.unwrap_or(false);
                if toggle(ui, &mut on).changed() { *value = Some(on); }
            });
        }
        for (label, value, default) in [("Range Start", &mut tap.range_start, 0.0), ("Range End", &mut tap.range_end, 1.0)] {
            row(ui, label, |ui| {
                let mut v = value.unwrap_or(default);
                if ui.add(egui::Slider::new(&mut v, 0.0..=1.0)).changed() { *value = Some(v); }
            });
        }
    }
    row(ui, "Cache", |ui| {
        let mut on = s.cache.unwrap_or(false);
        if toggle(ui, &mut on).on_hover_text("Cache the shader output to improve performance").changed() {
            s.cache = Some(on);
        }
    });
}

pub fn toggle(ui: &mut Ui, on: &mut bool) -> egui::Response {
    let (r, mut resp) = ui.allocate_exact_size(vec2(34.0, 20.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool(resp.id, *on);
    let fill = crate::render::lerp_color(Color32::from_rgb(0x3A, 0x3C, 0x42), ACCENT, t);
    ui.painter().rect_filled(r, CornerRadius::same(10), fill);
    let x = egui::lerp(r.left() + 10.0..=r.right() - 10.0, t);
    ui.painter().circle_filled(egui::pos2(x, r.center().y), 7.0, Color32::WHITE);
    resp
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
        Action::UpdateAppState { variable, op, value } => {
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
            if matches!(op, StateOp::Set | StateOp::Increment | StateOp::Decrement) {
                ui.add(egui::TextEdit::singleline(value).hint_text("Value"));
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
            let s = crate::actions::summary(a, project);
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
fn action_blocks_view(app: &mut FlowApp, ui: &mut Ui) {
    use crate::actions::{FlowEditor, FlowTarget};
    let dialog_id = egui::Id::new("new_action_block_dialog");
    // Scope: App Level ✓ / Page Level (orig/04-actions/09-scope-menu).
    let scope_id = egui::Id::new("action_block_scope_page");
    let mut page_level = ui.data(|d| d.get_temp::<bool>(scope_id)).unwrap_or(false);
    ui.label(RichText::new("Scope").color(MUTED).size(12.5));
    dropdown(ui, if page_level { "Page Level" } else { "App Level" }, |ui| {
        for (label, page) in [("App Level", false), ("Page Level", true)] {
            if ui.selectable_label(page_level == page, label).clicked() { page_level = page; ui.close(); }
        }
    });
    ui.data_mut(|d| d.insert_temp(scope_id, page_level));
    let page = if page_level { app.page().map(|p| p.id) } else { None };
    ui.add_space(8.0);
    ui.label(RichText::new("Action Blocks").color(MUTED).size(12.5));
    ui.add_space(6.0);
    let mut open = None;
    let blocks: Vec<&crate::model::ActionBlock> = app.project.action_blocks.iter().filter(|b| b.page == page).collect();
    if blocks.is_empty() {
        // The original's picture: a block with a cart, joined to a list of steps.
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 150.0), Sense::hover());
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
            ui.label(RichText::new("Create action blocks to easily use\nacross your application.").color(MUTED).size(12.0));
        });
    } else {
        for b in blocks {
            let r = ui.add(egui::Button::new(RichText::new(&b.name).color(TEXT)).min_size(vec2(ui.available_width(), 30.0)));
            let r = if b.description.is_empty() { r } else { r.on_hover_text(&b.description) };
            if r.clicked() { open = Some(b.id); }
        }
    }
    ui.add_space(14.0);
    if accent_wide(ui, Some(('\u{e13d}', "lucide-light")), "Create Action Block").clicked() {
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
                    let base = crate::actions::ident(name.trim());
                    let mut unique = base.clone();
                    let mut n = 1;
                    while app.project.action_blocks.iter().any(|b| b.name == unique) { n += 1; unique = format!("{base}{n}"); }
                    let id = crate::model::new_id();
                    app.project.action_blocks.push(crate::model::ActionBlock { id, name: unique, description: description.trim().to_string(), page, ..Default::default() });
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
        app.flow_editor = Some(FlowEditor::new(FlowTarget::Block(id), Trigger::OnTap));
    }
}

/// A dark two-segment switch filling the width (right/tabs: Actions | Action Blocks, On Page Load |
/// On Action Trigger); the chosen segment is darker with bold text.
pub(crate) fn seg_two(ui: &mut Ui, labels: [(Option<(char, &str)>, &str); 2], selected: usize) -> usize {
    let mut chosen = selected;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    ui.painter().rect_filled(rect, 8, PANEL2);
    let half = (rect.width() - 6.0) / 2.0;
    for (i, (icon, label)) in labels.iter().enumerate() {
        let r = egui::Rect::from_min_size(rect.min + vec2(3.0 + i as f32 * half, 3.0), vec2(half, rect.height() - 6.0));
        let on = selected == i;
        if on { ui.painter().rect_filled(r, 6, Color32::from_rgb(0x14, 0x15, 0x18)); }
        let font = if on { FontId::new(12.5, crate::render::bold_family()) } else { FontId::proportional(12.5) };
        let colour = if on { TEXT } else { MUTED };
        let text_w = ui.painter().layout_no_wrap(label.to_string(), font.clone(), colour).size().x;
        let icon_w = if icon.is_some() { 20.0 } else { 0.0 };
        let left = r.center().x - (text_w + icon_w) / 2.0;
        if let Some((glyph, family)) = icon {
            ui.painter().text(egui::pos2(left + 7.0, r.center().y), Align2::CENTER_CENTER, glyph.to_string(), FontId::new(13.0, egui::FontFamily::Name((*family).into())), colour);
        }
        ui.painter().text(egui::pos2(left + icon_w, r.center().y), Align2::LEFT_CENTER, *label, font, colour);
        if ui.interact(r, ui.id().with(("seg-two", i, label)), Sense::click()).clicked() { chosen = i; }
    }
    chosen
}

/// An accent button filling the width with an optional glyph (right/tabs: "+ Add Action", "Add Query").
pub(crate) fn accent_wide(ui: &mut Ui, glyph: Option<(char, &str)>, label: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    ui.painter().rect_filled(rect, 8, if response.hovered() { ACCENT_HI } else { ACCENT });
    let font = FontId::new(13.0, crate::render::bold_family());
    let text_w = ui.painter().layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE).size().x;
    let icon_w = if glyph.is_some() { 20.0 } else { 0.0 };
    let left = rect.center().x - (text_w + icon_w) / 2.0;
    if let Some((g, family)) = glyph {
        ui.painter().text(egui::pos2(left + 7.0, rect.center().y), Align2::CENTER_CENTER, g.to_string(), FontId::new(14.0, egui::FontFamily::Name(family.into())), Color32::WHITE);
    }
    ui.painter().text(egui::pos2(left + icon_w, rect.center().y), Align2::LEFT_CENTER, label, font, Color32::WHITE);
    response
}

fn actions(app: &mut FlowApp, ui: &mut Ui) {
    use crate::actions::{FlowEditor, FlowTarget};
    // round19/action-blocks-tab.png: "Actions | Action Blocks" at the top of the tab.
    let switch_id = egui::Id::new("actions_tab_blocks");
    let blocks = ui.data(|d| d.get_temp::<bool>(switch_id)).unwrap_or(false);
    let blocks = seg_two(ui, [(Some(('\u{e906}', "flutterflow-icons")), "Actions"), (Some(('\u{e914}', "flutterflow-icons")), "Action Blocks")], usize::from(blocks)) == 1;
    ui.data_mut(|d| d.insert_temp(switch_id, blocks));
    ui.add_space(8.0);
    if blocks {
        action_blocks_view(app, ui);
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
    let project = app.project.clone();
    if app.selected.is_none() {
        let Some(pg) = app.page() else {
            ui.label(RichText::new("Select a widget to give it actions.").color(MUTED));
            return;
        };
        // The page's triggers (orig/04-actions/91): only On Page Load is part of this version.
        let pid = pg.id;
        let triggers = [(Trigger::OnTap, "On Page Load", true), (Trigger::OnDoubleTap, "On Dispose", false), (Trigger::OnLongPress, "On Phone Shake", false), (Trigger::OnChanged, "On Shortcut Press", false)];
        if crate::actions::define_action_panel(app, ui, FlowTarget::PageLoad(pid), &triggers).is_some() { app.flow_editor = Some(FlowEditor::new(FlowTarget::PageLoad(pid), Trigger::OnTap)); }
        let _ = (&open_card, &project);
    } else {
        let Some(n) = app.selected_node().cloned() else { return };
        let triggers = crate::inspector::triggers(&n);
        if triggers.is_empty(){ui.label(RichText::new("This widget has no action triggers.").color(MUTED));return;}
        let triggers: Vec<(Trigger, &'static str, bool)> = triggers.into_iter().map(|t| (t, t.label(), true)).collect();
        if let Some(trigger) = crate::actions::define_action_panel(app, ui, FlowTarget::Widget(n.id), &triggers) { app.flow_editor = Some(FlowEditor::new(FlowTarget::Widget(n.id), trigger)); }
    }
}

fn code_snippet(app: &mut FlowApp, ui: &mut Ui) {
    let text = match app.editing {
        Editing::Page(id) => app.project.page(id).map(|p| crate::codegen::page_file(&app.project, p).text),
        Editing::Component(id) => app.project.component(id).map(|c| crate::codegen::component_file(&app.project, c).text),
    }
    .unwrap_or_default();
    ui.horizontal(|ui| {
        ui.label(RichText::new("Generated code for this screen").color(MUTED).size(12.0));
        if ui.small_button("Copy").clicked() {
            ui.ctx().copy_text(text.clone());
        }
        if ui.small_button("Open").clicked() {
            app.show_code = true;
        }
    });
    egui::ScrollArea::both().max_height(520.0).show(ui, |ui| {
        ui.add(egui::Label::new(RichText::new(text).monospace().size(11.0).color(TEXT)).extend());
    });
}


/// A ⚙ beside the title of the section being drawn ("Icon Properties ⚙": right/strips/icon,
/// iconbutton), from its body.
fn title_variable_button(ui: &mut Ui, label: &str, id: u64, key: &'static str, expected: VarType, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice]) {
    if let Some((r, w)) = ui.data(|d| d.get_temp::<(egui::Rect, f32)>(egui::Id::new("section_head"))) {
        let at = egui::Rect::from_min_size(egui::pos2(r.left() + w + 4.0, r.top() + 1.0), vec2(22.0, r.height() - 2.0));
        crate::bindings::variable_button_at(ui, at, label, id, key, expected, bindings, choices);
    }
}

/// The ⚙ beside the "Define Options" title (right/strips/choicechips, dropdown, radiobutton,
/// checkboxgroup): the options from a list variable. True while they come from one; the
/// written options are then hidden and the variable shows in their place.
fn options_from_variable(ui: &mut Ui, id: u64, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice]) -> bool {
    if let Some((r, w)) = ui.data(|d| d.get_temp::<(egui::Rect, f32)>(egui::Id::new("define_options_head"))) {
        let at = egui::Rect::from_min_size(egui::pos2(r.left() + w + 4.0, r.top() + 1.0), vec2(22.0, r.height() - 2.0));
        crate::bindings::variable_button_at(ui, at, "Define Options", id, "options", VarType::String, bindings, choices);
    }
    if bindings.contains_key("options") {
        crate::bindings::row_keyed(ui, "Options", id, "options", VarType::String, bindings, choices, |_| {});
        return true;
    }
    false
}

/// The variable keys of a chip style's Color, Icon Color, Icon Size, Elevation, Border Color and
/// Border Width (the selected style keeps the keys the export always read: fill, chip_icon,
/// chip_border).
pub(crate) fn chip_keys(selected: bool) -> [&'static str; 6] {
    if selected { ["fill", "chip_icon", "chip_icon_size", "chip_elevation", "chip_border", "chip_border_width"] }
    else { ["chip_unselected", "chip_unsel_icon", "chip_unsel_icon_size", "chip_unsel_elevation", "chip_unsel_border", "chip_unsel_border_width"] }
}

/// One option of a "Define Options" list: "Option N ⚙ 文A" over a field with × inside it
/// (right/strips/dropdown). Returns true when × was pressed.
fn option_field(ui: &mut Ui, id: u64, i: usize, option: &mut String, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice]) -> bool {
    let key: &'static str = ["option_0", "option_1", "option_2", "option_3", "option_4", "option_5", "option_6", "option_7", "option_8", "option_9"].get(i).copied().unwrap_or("option_n");
    let top = ui.cursor().min;
    let width = ui.available_width();
    let mut remove = false;
    crate::bindings::row_keyed(ui, &format!("Option {}", i + 1), id, key, VarType::String, bindings, choices, |ui| {
        egui::Frame::new().stroke(Stroke::new(1.0, crate::settings_ui::FIELD_BORDER)).corner_radius(8).inner_margin(egui::Margin { left: 8, right: 4, top: 0, bottom: 0 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.add_sized([ui.available_width() - 26.0, 30.0], egui::TextEdit::singleline(option).frame(false).vertical_align(egui::Align::Center).id_salt(("dd-option", id, i)));
                remove = ui.add(egui::Button::new(lucide_text(LUCIDE_X, 13.0).color(MUTED)).frame(false)).on_hover_text("Remove option").clicked();
            });
        });
    });
    let r = egui::Rect::from_min_size(egui::pos2(top.x + width - 22.0, top.y), vec2(22.0, 21.0));
    ui.painter().text(r.center(), Align2::CENTER_CENTER, '\u{e67b}'.to_string(), FontId::new(15.0, egui::FontFamily::Name("material".into())), MUTED);
    ui.interact(r, ui.make_persistent_id(("translate-option", id, i)), Sense::hover()).on_hover_text("Translate");
    remove
}

/// The DropDown panel after Value Key (right/strips/dropdown).
#[allow(clippy::too_many_arguments)]
fn dropdown_props(ui: &mut Ui, id: u64, p: &mut Props, theme: &Theme, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice], custom_icons: &[String], tokens: &[(String, f32)]) {
    let k = Kind::DropDown;
    let from_variable = options_from_variable(ui, id, bindings, choices);
    let mut remove = None;
    let labels_on = p.spec.get("option_labels").is_some_and(|v| v == "true");
    let mut option_labels: Vec<String> = p.spec.get("option_label_list").map(|s| s.split('\n').map(str::to_string).collect()).unwrap_or_default();
    for i in 0..if from_variable { 0 } else { p.options.len() } {
        if option_field(ui, id, i, &mut p.options[i], bindings, choices) { remove = Some(i); }
        if labels_on {
            while option_labels.len() <= i { option_labels.push(String::new()); }
            ui.label(RichText::new(format!("Option {} Label", i + 1)).color(MUTED).size(12.5));
            ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut option_labels[i]).vertical_align(egui::Align::Center).id_salt(("dd-label", id, i)));
        }
    }
    if let Some(i) = remove { p.options.remove(i); if i < option_labels.len() { option_labels.remove(i); } }
    if !from_variable && ui.add(egui::Label::new(RichText::new("Add Option").font(FontId::new(13.5, crate::render::bold_family())).color(Color32::from_rgb(0xF0, 0x9A, 0x6A))).sense(Sense::click())).clicked() {
        p.options.push(format!("Option {}", p.options.len() + 1));
    }
    let mut on = labels_on;
    if switch_line(ui, "Add Option Labels", false, &mut on).changed() { p.spec.insert("option_labels".into(), on.to_string()); }
    if labels_on { p.spec.insert("option_label_list".into(), option_labels.join("\n")); }
    if sub_section(ui, "", "Initial Configuration") {
        let f = &mut p.form;
        text_with_translate_labeled(ui, id, "Initial Option Value", "initial_option", bindings, choices, &mut f.initial_option);
        text_with_translate_labeled(ui, id, "Hint Text", "hint", bindings, choices, &mut p.hint);
    }
    ui.add_space(2.0);
    ui.separator();
    switch_line(ui, "Disable Dropdown", true, &mut p.form.disabled);
    spec_ui(ui, k, id, p, theme, bindings, choices, custom_icons, tokens, 0..5);
    if sub_section(ui, "", "DropDown Text Style") {
        text_look_dropdown(ui, k, id, p, theme, bindings, choices);
    }
    if sub_section(ui, "", "DropDown Properties") {
        size_pair(ui, k, id, p, bindings, choices);
        let mut max = crate::widget_specs::opt(p, k, "max_h");
        let mut pct = p.spec.get("max_h_unit").is_some_and(|u| u == "%");
        if size_cell(ui, ("dd-max", id), "Max Height", &mut max, &mut pct, |ui| crate::bindings::variable_button(ui, "Max Height", id, "max_height", VarType::Double, bindings, choices)) {
            p.spec.insert("max_h".into(), max.map(|v| v.to_string()).unwrap_or_default());
            if pct { p.spec.insert("max_h_unit".into(), "%".into()); } else { p.spec.remove("max_h_unit"); }
        }
        let mut margin = crate::widget_specs::pad(p, k, "margin");
        if p.spec.get("margin").is_none() { margin = [12.0, 0.0, 12.0, 0.0]; }
        let before = margin;
        padding_editor_labeled(ui, Some("Margin"), &mut margin, tokens);
        if margin != before { p.spec.insert("margin".into(), format!("{},{},{},{}", margin[0], margin[1], margin[2], margin[3])); }
    }
    if sub_section(ui, "", "DropDown Style") {
        spec_ui(ui, k, id, p, theme, bindings, choices, custom_icons, tokens, 6..8);
        ui.columns(2, |cols| {
            crate::bindings::row_keyed(&mut cols[0], "Border Color", id, "border_color", VarType::Color, bindings, choices, |ui| color_chip(ui, ("dd-border", id), &mut p.border_color, theme, ColorRef::None));
            spec_cell(&mut cols[1], k, id, p, theme, bindings, choices, custom_icons, tokens, &crate::widget_specs::rows(k)[8]);
        });
        ui.columns(2, |cols| {
            crate::bindings::row_keyed(&mut cols[0], "Border Radius", id, "radius", VarType::Double, bindings, choices, |ui| { value_box(ui, ("dd-radius", id), &mut p.radius); });
            spec_cell(&mut cols[1], k, id, p, theme, bindings, choices, custom_icons, tokens, &crate::widget_specs::rows(k)[9]);
        });
        spec_ui(ui, k, id, p, theme, bindings, choices, custom_icons, tokens, 10..12);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Menu Offset").color(MUTED).size(12.5));
            if ui.add(egui::Button::new(lucide_text('\u{e148}', 13.0).color(MUTED)).frame(false)).on_hover_text("Reset Menu Offset").clicked() { p.spec.remove("offset_x"); p.spec.remove("offset_y"); }
        });
        spec_ui(ui, k, id, p, theme, bindings, choices, custom_icons, tokens, 12..14);
    }
    if sub_section(ui, "", "Icon Properties") {
        spec_ui(ui, k, id, p, theme, bindings, choices, custom_icons, tokens, 14..usize::MAX);
    }
}

/// The DropDown's text style (right/strips/dropdown): no Styling or Text Align, the weight full width.
fn text_look_dropdown(ui: &mut Ui, k: Kind, id: u64, p: &mut Props, theme: &Theme, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice]) {
    if p.style.is_empty() { p.style = "Body Medium".into(); }
    ui.label(RichText::new("Theme Text Style").color(MUTED).size(12.5));
    style_combo(ui, ("dd-style", id), &mut p.style, theme);
    let b = &mut p.button;
    ui.label(RichText::new("Font Family").color(MUTED).size(12.5));
    let family = if b.font_family.is_empty() { "Secondary Family".to_string() } else { b.font_family.clone() };
    dropdown(ui, &family, |ui| {
        for name in ["Primary Family", "Secondary Family"] { if ui.selectable_label(family == name, name).clicked() { b.font_family = if name == "Secondary Family" { String::new() } else { name.into() }; ui.close(); } }
        for name in crate::left::FONTS { if ui.selectable_label(b.font_family == *name, *name).clicked() { b.font_family = name.to_string(); ui.close(); } }
    });
    ui.label(RichText::new("Font Weight").color(MUTED).size(12.5));
    let weight = if p.bold { 600 } else if p.button.font_weight == 0 { 400 } else { p.button.font_weight };
    dropdown(ui, &font_weight_label(weight), |ui| {
        for w in [100u16, 200, 300, 400, 500, 600, 700, 800, 900] { if ui.selectable_label(weight == w, font_weight_label(w)).clicked() { p.bold = false; p.button.font_weight = w; ui.close(); } }
    });
    let def_size = theme.styles.iter().find(|s| s.name == p.style).map(|s| s.size).unwrap_or(14.0);
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Font Size", id, "font_size", VarType::Double, bindings, choices, |ui| {
            let mut size = if p.font_size > 0.0 { p.font_size } else { def_size };
            if value_box(ui, ("dd-size", id), &mut size) { p.font_size = size; }
        });
        crate::bindings::row_keyed(&mut cols[1], "Text Color", id, "text_color", VarType::Color, bindings, choices, |ui| {
            ui.data_mut(|d| d.insert_temp(egui::Id::new("color_chip_inherit"), true));
            let default = ColorRef::theme("Primary Text");
            let mut colour = if p.color == ColorRef::None { default.clone() } else { p.color.clone() };
            color_chip(ui, ("dd-color", id), &mut colour, theme, default.clone());
            if colour != default || p.color != ColorRef::None { p.color = colour; }
            ui.data_mut(|d| d.remove::<bool>(egui::Id::new("color_chip_inherit")));
        });
    });
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Line Height", id, "line_height", VarType::Double, bindings, choices, |ui| { number_box(ui, ("dd-lh", id), &mut p.button.line_height); });
        crate::bindings::row_keyed(&mut cols[1], "Letter Spacing", id, "letter_spacing", VarType::Double, bindings, choices, |ui| { number_box(ui, ("dd-ls", id), &mut p.button.letter_spacing); });
    });
    let _ = k;
    ui.label(RichText::new("Shadows").font(FontId::new(13.0, crate::render::bold_family())).color(TEXT));
    let _ = crate::settings_ui::add_animated(ui, "Add Shadow", true);
    ui.label(RichText::new("Text Overflow Replacement").color(MUTED).size(12.5));
    dropdown(ui, "Unspecified", |ui| { let _ = ui.selectable_label(true, "Unspecified"); });
}

/// "Label ⚙ … 文A" over a field (right/strips/dropdown: Initial Option Value, Hint Text).
fn text_with_translate_labeled(ui: &mut Ui, id: u64, label: &str, key: &'static str, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice], text: &mut String) {
    let top = ui.cursor().min;
    let width = ui.available_width();
    crate::bindings::row_keyed(ui, label, id, key, VarType::String, bindings, choices, |ui| {
        ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(text).hint_text(if key == "hint" { "Select..." } else { "" }).vertical_align(egui::Align::Center).id_salt(("ttl", id, key)));
    });
    let r = egui::Rect::from_min_size(egui::pos2(top.x + width - 22.0, top.y), vec2(22.0, 21.0));
    ui.painter().text(r.center(), Align2::CENTER_CENTER, '\u{e67b}'.to_string(), FontId::new(15.0, egui::FontFamily::Name("material".into())), MUTED);
    ui.interact(r, ui.make_persistent_id(("translate", id, key)), Sense::hover()).on_hover_text("Translate");
}

/// A spec key for a chart's series i ("values", "values@1"...), kept for the program's life.
fn series_key(base: &'static str, i: usize) -> &'static str {
    if i == 0 { return base; }
    intern(format!("{base}@{i}"))
}

/// One leaked copy per distinct string (the series keys and their conditions), never per frame.
fn intern(name: String) -> &'static str {
    static KEYS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, &'static str>>> = std::sync::OnceLock::new();
    let mut keys = KEYS.get_or_init(Default::default).lock().unwrap();
    *keys.entry(name.clone()).or_insert_with(|| Box::leak(name.into_boxed_str()))
}

/// The Chart's "Chart Data" (right/strips/chart): one block per series — "[Line] Chart Data N ⋮",
/// Data Source, Legend Name, Line Properties — then "Add Data". Series i keeps its rows under
/// "key@i"; the rest of the chart's rows follow.
#[allow(clippy::too_many_arguments)]
fn chart_series_ui(ui: &mut Ui, id: u64, p: &mut Props, theme: &Theme, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice],
    custom_icons: &[String], tokens: &[(String, f32)]) {
    use crate::widget_specs::{self as ws, F};
    let k = Kind::Chart;
    let rows = ws::rows(k);
    let head_at = |label: &str| rows.iter().position(|r| matches!(r.f, F::Head) && r.label == label).unwrap_or(rows.len());
    let (data_at, props_at) = (head_at("Chart Data"), head_at("Chart Properties"));
    spec_ui(ui, k, id, p, theme, bindings, choices, custom_icons, tokens, 0..data_at);
    let series_rows: Vec<&ws::R> = rows[data_at + 1..props_at].iter().collect();
    let base_keys: Vec<&'static str> = series_rows.iter().map(|r| r.key).filter(|k| !k.is_empty()).collect();
    let count = p.spec.get("series").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).max(1);
    let mut remove = None;
    if sub_section(ui, "", "Chart Data") {
        let kind_name = ws::text(p, k, "type");
        let orange = Color32::from_rgb(0xF0, 0x9A, 0x6A);
        for i in 0..count {
            // A framed block per series, its title in orange, ⋮ and a fold (right/strips/chart).
            egui::Frame::new().stroke(Stroke::new(1.0, BORDER)).corner_radius(8).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let fold = ui.make_persistent_id(("chart-series", id, i));
                let mut open = ui.data(|d| d.get_temp::<bool>(fold)).unwrap_or(true);
                ui.horizontal(|ui| {
                    if ui.add(egui::Label::new(RichText::new(format!("[{kind_name}] Chart Data {}", i + 1)).font(FontId::new(13.0, crate::render::bold_family())).color(orange)).sense(Sense::click())).clicked() { open = !open; }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(lucide_text(if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }, 14.0).color(MUTED)).frame(false)).clicked() { open = !open; }
                        let menu = ui.add(egui::Button::new(lucide_text('\u{e0b7}', 14.0).color(MUTED)).frame(false));
                        egui::Popup::menu(&menu).show(|ui| {
                            if ui.add_enabled(count > 1, egui::Button::new("Delete")).clicked() { remove = Some(i); ui.close(); }
                        });
                    });
                });
                ui.data_mut(|d| d.insert_temp(fold, open));
                if !open { return; }
                let rows: Vec<ws::R> = series_rows.iter().map(|row| {
                    let mut r = **row;
                    if !r.key.is_empty() { r.key = series_key(r.key, i); }
                    if !r.when.is_empty() {
                        let (cond, value) = r.when.split_once('=').map(|(c, v)| (c, Some(v))).unwrap_or((r.when, None));
                        let key = series_key(cond, i);
                        r.when = match value { Some(v) => intern(format!("{key}={v}")), None => key };
                    }
                    r
                }).collect();
                let mut j = 0;
                let mut folded = false;
                while j < rows.len() {
                    let r = &rows[j];
                    if matches!(r.f, F::Head) {
                        // "Line Properties" in orange with its own fold.
                        let sub = ui.make_persistent_id(("chart-series-sub", id, i, r.label));
                        let mut sub_open = ui.data(|d| d.get_temp::<bool>(sub)).unwrap_or(true);
                        ui.horizontal(|ui| {
                            if ui.add(egui::Label::new(RichText::new(r.label).font(FontId::new(12.5, crate::render::bold_family())).color(orange)).sense(Sense::click())).clicked() { sub_open = !sub_open; }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add(egui::Button::new(lucide_text(if sub_open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }, 14.0).color(MUTED)).frame(false)).clicked() { sub_open = !sub_open; }
                            });
                        });
                        ui.data_mut(|d| d.insert_temp(sub, sub_open));
                        folded = !sub_open;
                        j += 1;
                        continue;
                    }
                    if folded || !ws::visible(p, k, r) { j += 1; continue; }
                    if r.half {
                        let next = rows.get(j + 1).filter(|n| n.half && ws::visible(p, k, n));
                        ui.columns(2, |cols| {
                            spec_cell(&mut cols[0], k, id, p, theme, bindings, choices, custom_icons, tokens, r);
                            if let Some(n) = next { spec_cell(&mut cols[1], k, id, p, theme, bindings, choices, custom_icons, tokens, n); }
                        });
                        j += if next.is_some() { 2 } else { 1 };
                        continue;
                    }
                    spec_cell(ui, k, id, p, theme, bindings, choices, custom_icons, tokens, r);
                    j += 1;
                }
            });
            ui.add_space(6.0);
        }
        let accent = Color32::from_rgb(0xF0, 0x9A, 0x6A);
        if ui.add(egui::Label::new(RichText::new("Add Data").font(FontId::new(13.5, crate::render::bold_family())).color(accent)).sense(Sense::click())).clicked() {
            p.spec.insert("series".into(), (count + 1).to_string());
        }
    }
    if let Some(i) = remove {
        // Later series move up one place.
        for j in i..count - 1 {
            for base in &base_keys {
                let (to, from) = (series_key(base, j), series_key(base, j + 1));
                match p.spec.get(from).cloned() { Some(v) => { p.spec.insert(to.into(), v); } None => { p.spec.remove(to); } }
            }
        }
        for base in &base_keys { p.spec.remove(series_key(base, count - 1)); }
        p.spec.insert("series".into(), (count - 1).to_string());
    }
    spec_ui(ui, k, id, p, theme, bindings, choices, custom_icons, tokens, props_at..usize::MAX);
}

/// "Conditional Builder Properties" (right/strips/conditionalbuilder): First Condition — IF
/// [condition] ≡, THEN [branch ✎] and Show in UI Builder; "+" adds an Else If; ELSE [branch ✎] and
/// Show in UI Builder. Branch i is child i; the ELSE branch is the last child.
fn conditional_builder_ui(ui: &mut Ui, id: u64, p: &mut Props, vars: &[(String, VarType)], child_names: &[String]) {
    let red = Color32::from_rgb(0xFF, 0x59, 0x63);
    let mut conditions: Vec<String> = std::iter::once(p.label.clone()).chain(p.spec.get("else_if").into_iter().flat_map(|s| s.split('\n').map(str::to_string))).collect();
    let shown_branch: usize = p.spec.get("cb_show").and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut show = shown_branch;
    let mut remove = None;
    let chip = |ui: &mut Ui, text: &str, fill: Color32| {
        let (r, _) = ui.allocate_exact_size(vec2(34.0, 28.0), Sense::hover());
        ui.painter().rect_filled(r, 6, fill);
        ui.painter().text(r.center(), Align2::CENTER_CENTER, text, FontId::new(10.5, crate::render::bold_family()), TEXT);
    };
    let branch_row = |ui: &mut Ui, label: &str, fill: Color32, index: usize, show: &mut usize| {
        ui.horizontal(|ui| {
            chip(ui, label, fill);
            let name = child_names.get(index).cloned().unwrap_or_default();
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 30.0, 28.0), Sense::hover());
            ui.painter().rect(r, 6, Color32::TRANSPARENT, Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), StrokeKind::Inside);
            ui.painter().text(r.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, if name.is_empty() { "Empty" } else { name.as_str() }, FontId::proportional(12.5), if name.is_empty() { red } else { TEXT });
            ui.add(egui::Button::new(lucide_text('\u{e1f9}', 13.0).color(MUTED)).frame(false)).on_hover_text("Edit in the widget tree");
        });
        let mut on = *show == index;
        if ui.checkbox(&mut on, RichText::new("Show in UI Builder").color(MUTED).size(12.5)).changed() && on { *show = index; }
    };
    for (i, condition) in conditions.iter_mut().enumerate() {
        ui.label(RichText::new(if i == 0 { "First Condition" } else { "Else If" }).color(MUTED).size(12.5));
        ui.horizontal(|ui| {
            chip(ui, if i == 0 { "IF" } else { "ELSE IF" }, Color32::from_rgb(0x2B, 0x2E, 0x36));
            let shown = if condition.is_empty() { "Unset".to_string() } else { condition.clone() };
            let mut picked = None;
            ui.allocate_ui(vec2(ui.available_width() - 30.0, 28.0), |ui| {
                egui::ComboBox::from_id_salt(("cb-cond", id, i)).width(ui.available_width()).selected_text(RichText::new(shown).color(if condition.is_empty() { red } else { TEXT })).show_ui(ui, |ui| {
                    for (v, t) in vars { if *t == VarType::Boolean && ui.selectable_label(*condition == *v, v).clicked() { picked = Some(v.clone()); } }
                });
            });
            if let Some(v) = picked { *condition = v; }
            let menu = ui.add(egui::Button::new(lucide_text('\u{e115}', 14.0).color(MUTED)).frame(false));
            egui::Popup::menu(&menu).show(|ui| {
                if ui.button("Clear condition").clicked() { condition.clear(); ui.close(); }
                if i > 0 && ui.button("Delete condition").clicked() { remove = Some(i); ui.close(); }
            });
        });
        branch_row(ui, "THEN", Color32::from_rgb(0x24, 0x2F, 0x5C), i, &mut show);
        ui.add_space(4.0);
    }
    let mut add = false;
    ui.vertical_centered(|ui| { add = ui.add(egui::Button::new(lucide_text('\u{e13d}', 14.0).color(TEXT)).frame(false)).on_hover_text("Add Condition").clicked(); });
    let else_index = conditions.len();
    branch_row(ui, "ELSE", Color32::from_rgb(0x2B, 0x2E, 0x36), else_index, &mut show);
    if let Some(i) = remove { conditions.remove(i); p.spec.insert("cb_remove".into(), i.to_string()); if show >= i && show > 0 { show -= 1; } }
    if add { conditions.push(String::new()); }
    p.label = conditions.first().cloned().unwrap_or_default();
    let extra: Vec<String> = conditions.iter().skip(1).cloned().collect();
    if extra.is_empty() { p.spec.remove("else_if"); } else { p.spec.insert("else_if".into(), extra.join("\n")); }
    if show == 0 { p.spec.remove("cb_show"); } else { p.spec.insert("cb_show".into(), show.to_string()); }
    // The structure follows: one child per condition, then the ELSE child.
    p.spec.insert("cb_branches".into(), (conditions.len() + 1).to_string());
}

/// Settings of the widgets added from the rest of the original's palette.
fn extra_props(ui: &mut Ui, k: Kind, id: u64, p: &mut Props, theme: &Theme, vars: &[(String, VarType)], bindings: &mut crate::bindings::Bindings, binding_choices: &[crate::bindings::Choice], child_names: &[String]) {
    macro_rules! property_row {
        ($ui:expr, $label:expr, $add:expr) => {
            crate::bindings::row($ui, $label, k, id, bindings, binding_choices, $add)
        };
    }
    let url = |ui: &mut Ui, p: &mut Props, label: &str, bindings: &mut crate::bindings::Bindings| {
        crate::bindings::row(ui, label, k, id, bindings, binding_choices, |ui| {
            ui.add(egui::TextEdit::singleline(&mut p.label).desired_width(f32::INFINITY));
        });
    };
    match k {
        // FFCarouselClass.internalPropertyEditors (0xccb064).
        Kind::Carousel => {
            // right/strips/carousel: the pair, Axis, Initial index, the two switches, the two
            // fractions, then "Auto Play Properties" (its own fold) with Animation Settings.
            size_pair(ui, k, id, p, bindings, binding_choices);
            let c = &mut p.carousel;
            ui.label(RichText::new("Axis").color(MUTED).size(12.5));
            dropdown(ui, if c.vertical { "Vertical" } else { "Horizontal" }, |ui| {
                for (v, t) in [(false, "Horizontal"), (true, "Vertical")] { if ui.selectable_label(c.vertical == v, t).clicked() { c.vertical = v; ui.close(); } }
            });
            ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| {
                property_row!(ui, "Initial index", |ui| { let mut v = c.initial_index as f32; if value_box(ui, ("car-index", id), &mut v) { c.initial_index = v.max(0.0) as u32; } });
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("Loop carousel contents").color(MUTED).size(12.5)).on_hover_text("Have the contents of the carousel loop continuously.");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { toggle(ui, &mut c.loop_items); });
            });
            crate::bindings::row_inline(ui, "Wrap items in Center widget", id, "center_items", VarType::Boolean, bindings, binding_choices, |ui| { toggle(ui, &mut c.center_items).on_hover_text("Wrap the items of this carousel with a Center widget."); });
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Viewport fraction", id, "viewport_fraction", VarType::Double, bindings, binding_choices, |ui| { value_box(ui, ("car-vf", id), &mut c.viewport_fraction); });
                crate::bindings::row_keyed(&mut cols[1], "Shrink factor", id, "shrink_factor", VarType::Double, bindings, binding_choices, |ui| { value_box(ui, ("car-sf", id), &mut c.shrink_factor); });
            });
            let fold = ui.make_persistent_id(("carousel-autoplay", id));
            let mut open = ui.data(|d| d.get_temp::<bool>(fold)).unwrap_or(true);
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
            ui.painter().text(r.left_center(), Align2::LEFT_CENTER, "Auto Play Properties", FontId::new(13.0, crate::render::bold_family()), TEXT);
            ui.painter().text(r.right_center() - vec2(8.0, 0.0), Align2::CENTER_CENTER, (if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }).to_string(), FontId::new(15.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
            title_info(ui, r, ui.rect_contains_pointer(r), ui.painter().layout_no_wrap("Auto Play Properties".into(), FontId::new(13.0, crate::render::bold_family()), TEXT).size().x, "Auto Play Options.");
            if resp.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(fold, open)); }
            if open {
                crate::bindings::row_keyed(ui, "Enable auto play", id, "auto_play", VarType::Boolean, bindings, binding_choices, |ui| {
                    ui.checkbox(&mut c.auto_play, RichText::new("Enable auto play").color(TEXT).size(12.5)).on_hover_text("Enable the auto play feature of the carousel.");
                });
                ui.label(RichText::new("Animation Settings").font(FontId::new(12.5, crate::render::bold_family())).color(TEXT));
                ui.columns(2, |cols| {
                    crate::bindings::row_keyed(&mut cols[0], "Duration", id, "auto_play_duration", VarType::Integer, bindings, binding_choices, |ui| {
                        let mut v = c.auto_play_duration_ms as f32;
                        if value_box(ui, ("car-dur", id), &mut v) { c.auto_play_duration_ms = v.max(0.0) as u32; }
                    });
                    crate::bindings::row_keyed(&mut cols[1], "Delay", id, "auto_play_delay", VarType::Integer, bindings, binding_choices, |ui| {
                        let mut v = c.auto_play_delay_ms as f32;
                        if value_box(ui, ("car-delay", id), &mut v) { c.auto_play_delay_ms = v.max(0.0) as u32; }
                    });
                });
            }
        }
        Kind::StaggeredView => {
            // right/strips/staggeredview.
            let f = &mut p.form;
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Cross Axis Count", id, "cross_axis_count", VarType::Integer, bindings, binding_choices, |ui| {
                    let mut v = p.columns as f32;
                    if value_box(ui, ("sv-count", id), &mut v) { p.columns = (v.round() as i64).max(1) as _; }
                });
                crate::bindings::row_keyed(&mut cols[1], "Cross Axis Spacing", id, "cross_axis_spacing", VarType::Double, bindings, binding_choices, |ui| { value_box(ui, ("sv-cross", id), &mut p.spacing); });
            });
            ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| {
                crate::bindings::row_keyed(ui, "Main Axis Spacing", id, "main_axis_spacing", VarType::Double, bindings, binding_choices, |ui| {
                    let mut main = f.main_spacing.unwrap_or(p.spacing);
                    if value_box(ui, ("sv-main", id), &mut main) { f.main_spacing = Some(main); }
                });
            });
            let lv = &mut p.list_view;
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Start Spacing", id, "start_spacing", VarType::Double, bindings, binding_choices, |ui| { optional_box(ui, ("sv-start", id), &mut lv.start_spacing); });
                crate::bindings::row_keyed(&mut cols[1], "End Spacing", id, "end_spacing", VarType::Double, bindings, binding_choices, |ui| { optional_box(ui, ("sv-end", id), &mut lv.end_spacing); });
            });
            let mut shrink = p.spec.get("shrink_wrap").map(|v| v == "true").unwrap_or(false);
            if switch_line(ui, "Shrink Wrap", false, &mut shrink).changed() { p.spec.insert("shrink_wrap".into(), shrink.to_string()); }
            ui.label(RichText::new("Scrollable").color(MUTED).size(12.5));
            let scroll = p.spec.get("scrollable").map(|v| v != "false").unwrap_or(true);
            if let Some(i) = seg_bar(ui, ("sv-scroll", id), &[('\u{e1b7}', "Not scrollable"), ('\u{e1c7}', "Scroll vertically")], usize::from(scroll)) {
                p.spec.insert("scrollable".into(), (i == 1).to_string());
            }
        }
        Kind::SwipeableStack | Kind::FlippableCard => {
            let what = if k == Kind::FlippableCard { "First child is the front, second the back. Tap in Preview to flip." } else { "Each child is a card. Tap in Preview to swipe to the next one." };
            ui.label(RichText::new(what).color(MUTED).size(12.0));
        }
        Kind::StickyHeader => {
            ui.label(RichText::new("The first child stays on top as the header.").color(MUTED).size(12.0));
            property_row!(ui, "Spacing", |ui| {
                ui.add(egui::Slider::new(&mut p.spacing, 0.0..=40.0));
            });
        }
        Kind::Form => property_row!(ui, "Spacing", |ui| {
            ui.add(egui::Slider::new(&mut p.spacing, 0.0..=40.0));
        }),
        Kind::AspectRatio => {
            // right/strips/aspectratio: "Aspect Ratio" › Ratio [Custom…], Value ⚙.
            const RATIOS: &[(&str, f32)] = &[("1:1", 1.0), ("16:9", 16.0 / 9.0), ("9:16", 9.0 / 16.0), ("4:3", 4.0 / 3.0), ("3:4", 0.75), ("3:2", 1.5), ("2:3", 2.0 / 3.0)];
            let preset = p.spec.get("ratio").cloned().unwrap_or_else(|| "Custom".into());
            ui.label(RichText::new("Ratio").color(MUTED).size(12.5));
            dropdown(ui, &preset, |ui| {
                if ui.selectable_label(preset == "Custom", "Custom").clicked() { p.spec.remove("ratio"); ui.close(); }
                for (name, v) in RATIOS { if ui.selectable_label(preset == *name, *name).clicked() { p.spec.insert("ratio".into(), name.to_string()); p.aspect = *v; ui.close(); } }
            });
            if preset == "Custom" {
                ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| {
                    property_row!(ui, "Value", |ui| { value_box(ui, ("ar-value", id), &mut p.aspect); });
                });
            }
        }
        Kind::Transform => property_row!(ui, "Scale", |ui| {
            ui.add(egui::Slider::new(&mut p.value, 0.2..=3.0));
        }),
        Kind::Blur => {
            // right/blur: Sigma X | Sigma Y, Should Apply Blur, Backdrop.
            let f = &mut p.form;
            ui.columns(2, |cols| {
                cols[0].label(RichText::new("Sigma X").color(MUTED).size(12.5));
                value_box(&mut cols[0], ("blur-x", id), &mut p.value);
                let mut y = f.sigma_y.unwrap_or(p.value);
                cols[1].label(RichText::new("Sigma Y").color(MUTED).size(12.5));
                if value_box(&mut cols[1], ("blur-y", id), &mut y) { f.sigma_y = Some(y); }
            });
            switch_line(ui, "Should Apply Blur", false, &mut f.apply_blur);
            switch_line(ui, "Backdrop", false, &mut f.backdrop);
        }
        Kind::ConditionalBuilder => conditional_builder_ui(ui, id, p, vars, child_names),
        Kind::MouseRegion | Kind::Draggable => {
            ui.label(RichText::new("Wraps one child.").color(MUTED).size(12.0));
        }
        Kind::ShaderWrapper | Kind::ShaderFill => shader_props(ui, k, id, p, theme),
        Kind::DragTarget => property_row!(ui, "Border Color", |ui| color_field(ui, ("dt", id), &mut p.border_color, theme, false)),
        // FFRichTextClass.internalPropertyEditors (0xd7dd00).
        Kind::RichText => {
            // right/strips/richtext: Theme Text Style, Font Family, Font Weight, Font Size | Text
            // Color, Line Height | Letter Spacing, Text Align, Max Lines (the spans hold the rest).
            if p.style.is_empty() { p.style = "Body Medium".into(); }
            ui.label(RichText::new("Theme Text Style").color(MUTED).size(12.5));
            style_combo(ui, ("rt-style", id), &mut p.style, theme);
            let b = &mut p.button;
            ui.label(RichText::new("Font Family").color(MUTED).size(12.5));
            let family = if b.font_family.is_empty() { "Secondary Family".to_string() } else { b.font_family.clone() };
            dropdown(ui, &family, |ui| {
                for name in ["Primary Family", "Secondary Family"] { if ui.selectable_label(family == name, name).clicked() { b.font_family = if name == "Secondary Family" { String::new() } else { name.into() }; ui.close(); } }
                for name in crate::left::FONTS { if ui.selectable_label(b.font_family == *name, *name).clicked() { b.font_family = name.to_string(); ui.close(); } }
            });
            ui.label(RichText::new("Font Weight").color(MUTED).size(12.5));
            let weight = if p.bold { 600 } else if b.font_weight == 0 { 400 } else { b.font_weight };
            dropdown(ui, &font_weight_label(weight), |ui| {
                for w in [100u16, 200, 300, 400, 500, 600, 700, 800, 900] { if ui.selectable_label(weight == w, font_weight_label(w)).clicked() { p.bold = false; b.font_weight = w; ui.close(); } }
            });
            let def_size = theme.styles.iter().find(|s| s.name == p.style).map(|s| s.size).unwrap_or(14.0);
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Font Size", id, "font_size", VarType::Double, bindings, binding_choices, |ui| {
                    let mut size = if p.font_size > 0.0 { p.font_size } else { def_size };
                    if value_box(ui, ("rt-size", id), &mut size) { p.font_size = size; }
                });
                crate::bindings::row_keyed(&mut cols[1], "Text Color", id, "text_color", VarType::Color, bindings, binding_choices, |ui| {
                    ui.data_mut(|d| d.insert_temp(egui::Id::new("color_chip_inherit"), true));
                    let default = ColorRef::theme("Primary Text");
                    let mut colour = if p.color == ColorRef::None { default.clone() } else { p.color.clone() };
                    color_chip(ui, ("rt-color", id), &mut colour, theme, default.clone());
                    if colour != default || p.color != ColorRef::None { p.color = colour; }
                    ui.data_mut(|d| d.remove::<bool>(egui::Id::new("color_chip_inherit")));
                });
            });
            ui.columns(2, |cols| {
                crate::bindings::row_keyed(&mut cols[0], "Line Height", id, "line_height", VarType::Double, bindings, binding_choices, |ui| { number_box(ui, ("rt-lh", id), &mut p.button.line_height); });
                crate::bindings::row_keyed(&mut cols[1], "Letter Spacing", id, "letter_spacing", VarType::Double, bindings, binding_choices, |ui| { number_box(ui, ("rt-ls", id), &mut p.button.letter_spacing); });
            });
            ui.label(RichText::new("Text Align").color(MUTED).size(12.5));
            ui.allocate_ui(vec2(132.0, 32.0), |ui| {
                let aligns = [(TextAlignment::Start, '\u{e185}', "Left"), (TextAlignment::Center, '\u{e182}', "Center"), (TextAlignment::End, '\u{e183}', "Right"), (TextAlignment::Justify, '\u{e184}', "Justify")];
                let options: Vec<(char, &str)> = aligns.iter().map(|(_, g, t)| (*g, *t)).collect();
                let at = aligns.iter().position(|(a, _, _)| *a == p.text_align).unwrap_or(0);
                if let Some(i) = seg_bar(ui, ("rt-align", id), &options, at) { p.text_align = aligns[i].0; }
            });
            ui.allocate_ui(vec2(ui.available_width() / 2.0, 52.0), |ui| {
                crate::bindings::row_keyed(ui, "Max Lines", id, "max_lines", VarType::Integer, bindings, binding_choices, |ui| {
                    let mut v = p.max_lines as f32;
                    if number_box(ui, ("rt-max", id), &mut v) { p.max_lines = v.max(0.0) as _; }
                });
            });
        }
        Kind::Markdown | Kind::HtmlView => {
            // right/strips/markdown: Data ⚙ and Selectable ⚙, without a title.
            if k == Kind::Markdown {
                crate::bindings::row_keyed(ui, "Data", id, "text", VarType::String, bindings, binding_choices, |ui| {
                    ui.add(egui::TextEdit::multiline(&mut p.text).desired_rows(5).desired_width(f32::INFINITY));
                });
                crate::bindings::row_inline(ui, "Selectable", id, "selectable", VarType::Boolean, bindings, binding_choices, |ui| { toggle(ui, &mut p.form.selectable); });
            } else {
                ui.label(RichText::new("HTML").color(MUTED).size(12.5));
                ui.add(egui::TextEdit::multiline(&mut p.text).desired_rows(5).desired_width(f32::INFINITY).code_editor());
            }
        }
        Kind::Chart => {
            property_row!(ui, "Chart Type", |ui| {
                for t in ["Bar", "Line", "Pie"] {
                    ui.selectable_value(&mut p.hint, t.to_string(), t);
                }
            });
            ui.label(RichText::new("Values").color(MUTED).size(12.0));
            options_editor(ui, &mut p.options);
            property_row!(ui, "Color", |ui| color_field(ui, ("chc", id), &mut p.color, theme, false));
            property_row!(ui, "Background Color", |ui| color_field(ui, ("chb", id), &mut p.fill, theme, true));
        }
        Kind::Calendar => {
            property_row!(ui, "Selected Color", |ui| color_field(ui, ("cal", id), &mut p.color, theme, false));
            property_row!(ui, "Background Color", |ui| color_field(ui, ("calb", id), &mut p.fill, theme, true));
        }
        Kind::DataTable => {
            ui.label(RichText::new("Columns").color(MUTED).size(12.0));
            options_editor(ui, &mut p.options);
            property_row!(ui, "Rows", |ui| {
                ui.add(egui::Slider::new(&mut p.columns, 1..=12));
            });
        }
        Kind::Barcode => {
            property_row!(ui, "Data", |ui| {
                ui.text_edit_singleline(&mut p.text);
            });
            property_row!(ui, "Color", |ui| color_field(ui, ("bc", id), &mut p.color, theme, false));
        }
        Kind::LottieAnimation | Kind::RiveAnimation => {
            url(ui, p, "Animation URL", bindings);
            property_row!(ui, "Color", |ui| color_field(ui, ("an", id), &mut p.color, theme, false));
        }
        Kind::MediaDisplay => {
            url(ui, p, "Media path", bindings);
            property_row!(ui, "Corner radius", |ui| {
                ui.add(egui::Slider::new(&mut p.radius, 0.0..=40.0));
            });
        }
        Kind::PlaceholderWidget => property_row!(ui, "Color", |ui| color_field(ui, ("ph", id), &mut p.color, theme, false)),
        Kind::SlidableListTile => {
            property_row!(ui, "Title", |ui| {
                ui.text_edit_singleline(&mut p.text);
            });
            property_row!(ui, "Title Style", |ui| style_combo(ui, ("slts", id), &mut p.style, theme));
            property_row!(ui, "Subtitle", |ui| {
                ui.text_edit_singleline(&mut p.label);
            });
            property_row!(ui, "Subtitle Style", |ui| style_combo(ui, ("slss", id), &mut p.subtitle_style, theme));
            property_row!(ui, "Trailing Icon", |ui| {
                let mut has = !p.icon.is_empty();
                if ui.checkbox(&mut has, "").changed() {
                    p.icon = if has { "arrow_forward_ios".into() } else { String::new() };
                }
                if has {
                    crate::left::icon_combo(ui, &format!("sl{id}"), &mut p.icon);
                }
            });
            property_row!(ui, "Color", |ui| color_field(ui, ("slt", id), &mut p.fill, theme, true));
        }
        Kind::CheckboxGroup | Kind::LanguageSelector => {
            ui.label(RichText::new(if k == Kind::LanguageSelector { "Languages" } else { "Options" }).color(MUTED).size(12.0));
            options_editor(ui, &mut p.options);
            if k == Kind::CheckboxGroup {
                property_row!(ui, "Color", |ui| color_field(ui, ("cg", id), &mut p.color, theme, false));
            }
        }
        // FFSignatureClass.internalPropertyEditors 0xe17f88: labels and help texts.
        Kind::Signature => {
            const STATIC: &str = "Colors in the signature widget are static. This means they will not change once the widget has initialized.";
            // The help texts show on hover, as in the original (nothing printed under the rows).
            // right/strips/signature: the pair, Pen Color | Pen Stroke Width, Background Color,
            // Export Background Color (chips as the other colours).
            size_pair(ui, k, id, p, bindings, binding_choices);
            ui.columns(2, |cols| {
                property_row!(&mut cols[0], "Pen Color", |ui| { ui.scope(|ui| color_chip(ui, ("sg", id), &mut p.color, theme, ColorRef::None)).response.on_hover_text(STATIC); });
                property_row!(&mut cols[1], "Pen Stroke Width", |ui| { value_box(ui, ("sg-w", id), &mut p.pen_stroke_width); });
            });
            ui.columns(2, |cols| {
                property_row!(&mut cols[0], "Background Color", |ui| { ui.scope(|ui| color_chip(ui, ("sgb", id), &mut p.fill, theme, ColorRef::None)).response.on_hover_text(STATIC); });
            });
            ui.columns(2, |cols| {
                property_row!(&mut cols[0], "Export Background Color", |ui| { ui.scope(|ui| color_chip(ui, ("sge", id), &mut p.export_background, theme, ColorRef::None)).response.on_hover_text("Change the color of the signature PNG that is saved.  ".to_string() + STATIC); });
            });
        }
        Kind::CreditCardForm => {
            property_row!(ui, "Card color", |ui| color_field(ui, ("cc1", id), &mut p.fill, theme, false));
            property_row!(ui, "Gradient To", |ui| color_field(ui, ("cc2", id), &mut p.gradient_to, theme, false));
        }
        Kind::PlacePicker => {
            property_row!(ui, "Button Text", |ui| {
                ui.text_edit_singleline(&mut p.text);
            });
            property_row!(ui, "Fill Color", |ui| color_field(ui, ("pp", id), &mut p.fill, theme, false));
        }
        Kind::VideoPlayer | Kind::YoutubePlayer | Kind::WebView | Kind::PdfViewer => {
            url(ui, p, "URL", bindings);
        }
        Kind::AudioPlayer => {
            property_row!(ui, "Title", |ui| {
                ui.text_edit_singleline(&mut p.text);
            });
            url(ui, p, "Audio URL", bindings);
            property_row!(ui, "Color", |ui| color_field(ui, ("au", id), &mut p.color, theme, false));
        }
        Kind::MuxBroadcast => {
            ui.label(RichText::new("Live streaming needs an online video account; Preview shows a stand-in.").color(MUTED).size(12.0));
        }
        Kind::GoogleMap | Kind::StaticMap => {
            property_row!(ui, "Zoom", |ui| {
                ui.add(egui::Slider::new(&mut p.value, 3.0..=20.0));
            });
            property_row!(ui, "Marker Color", |ui| color_field(ui, ("mp", id), &mut p.color, theme, false));
            if k == Kind::StaticMap {
                property_row!(ui, "Corner radius", |ui| {
                    ui.add(egui::Slider::new(&mut p.radius, 0.0..=40.0));
                });
            }
        }
        Kind::AdBanner => {
            ui.label(RichText::new("Ads need an ad account; the canvas shows a 320×50 stand-in.").color(MUTED).size(12.0));
        }
        Kind::ChatPage | Kind::GenUIChat => {
            property_row!(ui, "Input hint", |ui| {
                ui.text_edit_singleline(&mut p.hint);
            });
            property_row!(ui, "Bubble Color", |ui| color_field(ui, ("ch", id), &mut p.fill, theme, false));
        }
        Kind::ChatPreview => {
            property_row!(ui, "Name", |ui| {
                ui.text_edit_singleline(&mut p.text);
            });
            property_row!(ui, "Last message", |ui| {
                ui.text_edit_singleline(&mut p.label);
            });
        }
        _ => {}
    }
}

#[cfg(test)]
mod action_blocks_tab {
    use super::*;
    use crate::audit::ui_test::{click, frame};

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
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.open_project(Project::blank("Blocks"), None);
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
        assert_eq!(app.project.action_blocks[0].name, crate::actions::ident("refresh cart"));
        assert!(matches!(app.flow_editor.as_ref().map(|e| e.target), Some(crate::actions::FlowTarget::Block(b)) if b == id));
    }
}
