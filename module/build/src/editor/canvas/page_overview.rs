//! View All Pages / View All Components, in the canvas's place (FlutterFlow Studio 7.2.44,
//! evidence/parite/explorer/flutterflow/04-vue-toutes-pages). The device frames preference is kept on the desktop
//! (0x246cd00 / 0x1748b24 in 7.2.41); the cards draw the pages without running their actions.

use crate::render::widget_icons::IconPaint;
use crate::{studio::*, render::Runtime, editor::canvas::screen::*};
use egui::{vec2, Align2, Color32, FontFamily, FontId, Rect, RichText, Sense, Stroke, StrokeKind};
use crate::editor::canvas::CanvasView;
use crate::editor::Editor;

#[derive(Default)]
pub struct PageOverview {
    pub open: bool,
    pub query: String,
    pub bezels: bool,
    /// The Components tab (View All Components).
    pub components: bool,
}

// 0x246cd00 / 0x1748b24, object-pool entry +0x117230.
pub const BEZELS_PREFERENCE: &str = "__builder_v2_page_browser_bezels__";

impl PageOverview {
    pub fn load(&mut self, storage: &dyn eframe::Storage) {
        self.bezels = storage.get_string(BEZELS_PREFERENCE)
            .and_then(|value| value.parse().ok()).unwrap_or(false);
    }

    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        storage.set_string(BEZELS_PREFERENCE, self.bezels.to_string());
    }

    pub fn close_for_project_change(&mut self) {
        self.open = false;
        self.query.clear();
        // The original stores this on the desktop, independently of projects.
    }
}

/// View All Pages (View All Components) as FlutterFlow Studio 7.2.44 shows it (evidence/parite/explorer/flutterflow/
/// 04-vue-toutes-pages): a card 720 wide in the canvas's place, the panels on both sides staying; its title and count,
/// « + New page », × (Escape); the Pages / Components tabs, « Show device frames », the search (focused as it opens);
/// then the cards, 165 × 318 and 12 apart, each page drawn whole without its device, its name under it (the open page's
/// in violet with « Open », the others dimmed until the pointer rests on them).
const CARD_W: f32 = 165.0;
const CARD_H: f32 = 318.0;
const CARD_GAP: f32 = 12.0;
const VIEW_WIDTH: f32 = 720.0;
const VIOLET: Color32 = Color32::from_rgb(0x41, 0x36, 0xE6);
const OPEN_NAME: Color32 = Color32::from_rgb(0xAD, 0xA5, 0xFA);
const DIM_NAME: Color32 = Color32::from_rgb(0x76, 0x7D, 0x85);
const LABEL: Color32 = Color32::from_rgb(0x91, 0x9A, 0xA4);
const WHITE: Color32 = Color32::from_rgb(0xF3, 0xF5, 0xF7);
const WELL: Color32 = Color32::from_rgb(0x23, 0x28, 0x2F);
const WELL_EDGE: Color32 = Color32::from_rgb(0x27, 0x2C, 0x33);
const FIELD: Color32 = Color32::from_rgb(0x11, 0x13, 0x16);
const FIELD_EDGE: Color32 = Color32::from_rgb(0x21, 0x25, 0x29);
const FOCUS: Color32 = Color32::from_rgb(0x60, 0x54, 0xF0);
const HOVER: Color32 = Color32::from_rgb(0x23, 0x28, 0x2E);
pub const SEARCH_ID: &str = "page_overview_search";

fn empty_message(query: &str) -> &'static str {
    if query.is_empty() { "No pages yet" } else { "No pages match your search" }
}

/// Opens the view (from the explorer's grid or the command palette), its search taking the focus.
pub fn open(page_overview: &mut PageOverview, ctx: &egui::Context, components: bool) {
    page_overview.open = true;
    page_overview.components = components;
    page_overview.query.clear();
    // The field takes the focus the first time it is drawn.
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("page_overview_focus"), true));
}

fn font(size: f32, bold: bool) -> FontId { FontId::new(size, FontFamily::Name(if bold { "storyboard-bold" } else { "storyboard" }.into())) }
fn lucide(size: f32) -> FontId { fullapp_ui::control::lucide(size) }

/// A tooltip under an icon button, after the pointer rests on it.
fn tip(ui: &egui::Ui, response: &egui::Response, text: &str) {
    crate::editor::left::tip_at(ui, response, text, egui::pos2(response.rect.center().x, response.rect.bottom() + 10.0), Align2::CENTER_TOP, 365.0);
}

pub fn panel(canvas: &mut CanvasView, page_overview: &mut PageOverview, editor: &mut Editor, ui: &mut egui::Ui) {
    let area = ui.max_rect();
    let card = Rect::from_min_size(area.min, vec2(VIEW_WIDTH.min(area.width()), area.height()));
    ui.painter().rect(card, 12, crate::editor::left::CARD_FILL, Stroke::new(1.0, crate::editor::left::CARD_EDGE), StrokeKind::Inside);
    let components = page_overview.components;
    let (left, top) = (card.left() + 13.0, card.top());
    // Title and count.
    let title = if components { "Components" } else { "Pages" };
    let count = if components { editor.project.components.len() } else { editor.project.pages.len() };
    let t = ui.painter().text(egui::pos2(left, top + 29.0), Align2::LEFT_CENTER, title, font(14.0, true), WHITE);
    ui.painter().text(egui::pos2(t.right() + 8.0, top + 29.0), Align2::LEFT_CENTER, count.to_string(), font(13.0, false), LABEL);
    let mut close = false;
    // « × » (Close (Esc)) and « + New page ».
    let x = Rect::from_center_size(egui::pos2(card.right() - 25.0, top + 29.0), vec2(26.0, 26.0));
    let x_hit = ui.interact(x, egui::Id::new("page_overview_close"), Sense::click());
    if x_hit.hovered() { ui.painter().rect_filled(x, 6, HOVER); }
    ui.painter().text(x.center(), Align2::CENTER_CENTER, '\u{e1b2}'.to_string(), lucide(14.0), if x_hit.hovered() { WHITE } else { LABEL });
    x_hit.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Close (Esc)"));
    tip(ui, &x_hit, "Close (Esc)");
    if x_hit.clicked() { close = true; }
    let label = if components { "New component" } else { "New page" };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font(13.0, false), Color32::WHITE);
    let button = Rect::from_min_max(egui::pos2(card.right() - 45.0 - galley.size().x - 52.0, top + 14.0), egui::pos2(card.right() - 45.0, top + 46.0));
    let new_hit = ui.interact(button, egui::Id::new("page_overview_new"), Sense::click());
    ui.painter().rect_filled(button, 6, if new_hit.hovered() { fullapp_ui::control::ACCENT_HOVER } else { VIOLET });
    ui.painter().text(egui::pos2(button.left() + 22.0, button.center().y), Align2::CENTER_CENTER, '\u{e13d}'.to_string(), lucide(14.0), Color32::WHITE);
    ui.painter().galley(egui::pos2(button.left() + 37.0, button.center().y - galley.size().y / 2.0), galley, Color32::WHITE);
    new_hit.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    if new_hit.clicked() {
        editor.new_page = Some(NewPageDialog { name: String::new(), template: 0, component: components, description: String::new(), templates: false, item: None });
    }
    // Pages / Components.
    let well = Rect::from_min_max(egui::pos2(left, top + 54.0), egui::pos2(left + 257.0, top + 86.0));
    ui.painter().rect(well, 8, WELL, Stroke::new(1.0, WELL_EDGE), StrokeKind::Inside);
    for (index, (glyph, name)) in [('\u{e914}', "Pages"), ('\u{e915}', "Components")].into_iter().enumerate() {
        let cell = Rect::from_min_size(egui::pos2(well.left() + 4.0 + 123.0 * index as f32, well.top() + 3.0), vec2(if index == 0 { 123.0 } else { 126.0 }, 26.0));
        let on = components == (index == 1);
        let hit = ui.interact(cell, egui::Id::new(("page_overview_tab", index)), Sense::click());
        if on { ui.painter().rect_filled(cell, 6, crate::editor::left::CARD_FILL); }
        let colour = if on || hit.hovered() { WHITE } else { LABEL };
        let text = ui.painter().layout_no_wrap(name.to_string(), font(13.0, on), colour);
        let width = 14.0 + 7.0 + text.size().x;
        let x0 = cell.center().x - width / 2.0;
        crate::render::widget_icons::WidgetIcon::new("flutterflow-icons", glyph).paint(ui.painter(), egui::pos2(x0 + 7.0, cell.center().y), 14.0, colour);
        ui.painter().galley(egui::pos2(x0 + 21.0, cell.center().y - text.size().y / 2.0), text, colour);
        hit.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, name));
        if hit.clicked() && !on { page_overview.components = index == 1; page_overview.query.clear(); }
    }
    let components = page_overview.components;
    // Show device frames (pages only), then the search.
    let mut field_left = well.right() + 9.0;
    if !components {
        let device = Rect::from_center_size(egui::pos2(well.right() + 25.0, well.center().y), vec2(26.0, 26.0));
        let hit = ui.interact(device, egui::Id::new("page_overview_bezels"), Sense::click());
        if hit.hovered() || page_overview.bezels { ui.painter().rect_filled(device, 6, HOVER); }
        ui.painter().text(device.center(), Align2::CENTER_CENTER, '\u{e163}'.to_string(), lucide(13.0), if hit.hovered() || page_overview.bezels { WHITE } else { LABEL });
        hit.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, page_overview.bezels, "Show device frames"));
        tip(ui, &hit, "Show device frames");
        if hit.clicked() { page_overview.bezels = !page_overview.bezels; }
        field_left = device.right() + 11.0;
    }
    let field = Rect::from_min_max(egui::pos2(field_left, well.top()), egui::pos2(card.right() - 12.0, well.bottom()));
    let id = egui::Id::new(SEARCH_ID);
    let focused = ui.memory(|m| m.has_focus(id));
    ui.painter().rect(field, 8, FIELD, Stroke::new(1.0, if focused { FOCUS } else { FIELD_EDGE }), StrokeKind::Inside);
    ui.painter().text(egui::pos2(field.left() + 19.0, field.center().y), Align2::CENTER_CENTER, '\u{e151}'.to_string(), lucide(13.0), LABEL);
    let text_rect = Rect::from_min_max(egui::pos2(field.left() + 35.0, field.top() + 1.0), egui::pos2(field.right() - 8.0, field.bottom() - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let hint = if components { "Search components" } else { "Search pages" };
    let edit = egui::TextEdit::singleline(&mut page_overview.query).id(id).frame(false).font(font(13.0, false)).text_color(WHITE)
        .hint_text(RichText::new(hint).font(font(13.0, false)).color(LABEL)).margin(egui::Margin::ZERO)
        .vertical_align(egui::Align::Center).desired_width(text_rect.width());
    let response = child.add_sized(text_rect.size(), edit);
    if ui.ctx().data_mut(|d| d.remove_temp::<bool>(egui::Id::new("page_overview_focus"))).unwrap_or(false) { response.request_focus(); }
    // Escape closes the view, even from the search (capture 08).
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) && (focused || response.lost_focus() || ui.memory(|m| m.focused().is_none())) { close = true; }
    let query = page_overview.query.trim().to_lowercase();
    let grid = Rect::from_min_max(egui::pos2(left, top + 101.0), egui::pos2(card.right() - 12.0, card.bottom() - 1.0));
    let mut chosen = None;
    if components {
        let items: Vec<_> = editor.project.components.iter().filter(|c| c.name.to_lowercase().contains(&query)).map(|c| (c.id, c.name.clone())).collect();
        if items.is_empty() {
            let (glyph, message) = if query.is_empty() { ('\u{e242}', "No components yet") } else { ('\u{e4ad}', "No components match your search") };
            empty(ui, card, glyph, message);
        } else {
            chosen = cards(canvas, page_overview, editor, ui, grid, &items, true, !query.is_empty()).map(|id| (id, true));
        }
    } else {
        let items: Vec<_> = editor.project.pages.iter().filter(|p| p.name.to_lowercase().contains(&query)).map(|p| (p.id, p.name.clone())).collect();
        if items.is_empty() {
            empty(ui, card, if query.is_empty() { '\u{e0cf}' } else { '\u{e4ad}' }, empty_message(&query));
        } else {
            chosen = cards(canvas, page_overview, editor, ui, grid, &items, false, !query.is_empty()).map(|id| (id, false));
        }
        // Enter opens the first page found.
        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !query.is_empty() {
            chosen = items.first().map(|(id, _)| (*id, false));
        }
    }
    if let Some((id, component)) = chosen {
        crate::editor::code::file_editor::close(editor);
        editor.editing = if component { Editing::Component(id) } else { Editing::Page(id) };
        editor.selected = None;
        canvas.scroll = 0.0;
        close = true;
    }
    if close { page_overview.open = false; page_overview.query.clear(); }
}

/// The empty view: its icon and line, centred in the card (captures 05, 06).
fn empty(ui: &egui::Ui, card: Rect, glyph: char, message: &str) {
    let c = egui::pos2(card.center().x, card.top() + 491.0);
    ui.painter().text(c, Align2::CENTER_CENTER, glyph.to_string(), lucide(20.0), WHITE);
    ui.painter().text(c + vec2(0.0, 38.0), Align2::CENTER_CENTER, message, font(13.0, true), WHITE);
}

/// The cards: each page (or component) drawn whole in 165 × 318 without its device (with it, « Show device frames »),
/// its name under it. The open one is named in violet with « Open »; the others are dimmed until the pointer rests on
/// one (lifted 3 %, its name white, its « ⋯ » menu shown) or the search finds it first. Returns the one clicked.
fn cards(canvas: &mut CanvasView, page_overview: &mut PageOverview, editor: &mut Editor, ui: &mut egui::Ui, grid: Rect, items: &[(u64, String)], components: bool, searching: bool) -> Option<u64> {
    let columns = (((grid.width() + CARD_GAP) / (CARD_W + CARD_GAP)).floor() as usize).max(1);
    let device = canvas.current_device();
    let viewport = device_size(&device, canvas.landscape);
    let mut runtime = Runtime::from_project(&editor.project);
    let mut chosen = None;
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt("page_overview_grid").max_rect(grid).layout(egui::Layout::top_down(egui::Align::Min)));
    egui::ScrollArea::vertical().id_salt("page_overview_scroll").auto_shrink([false, false]).max_height(grid.height())
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(&mut child, |ui| {
        let origin = ui.cursor().min;
        let rows = items.len().div_ceil(columns);
        ui.allocate_space(vec2(grid.width(), rows as f32 * (CARD_H + 52.0)));
        for (index, (id, name)) in items.iter().enumerate() {
            let at = origin + vec2((CARD_W + CARD_GAP) * (index % columns) as f32, (CARD_H + 52.0) * (index / columns) as f32);
            let base = Rect::from_min_size(at, vec2(CARD_W, CARD_H));
            let hit = ui.interact(base.union(Rect::from_min_size(base.left_bottom(), vec2(CARD_W, 36.0))), egui::Id::new(("page_overview_card", *id)), Sense::click());
            let open = if components { editor.editing == Editing::Component(*id) } else { editor.editing == Editing::Page(*id) };
            let lifted = hit.hovered() || (searching && index == 0);
            let rect = if lifted { base.expand2(vec2(2.5, 4.0)) } else { base };
            let painter = ui.painter().with_clip_rect(ui.clip_rect());
            painter.rect_filled(rect, 12, Color32::from_rgb(0xF0, 0xF2, 0xF6));
            let (root, page) = if components {
                match editor.project.components.iter().find(|c| c.id == *id) { Some(c) => (c.root.clone(), None), None => continue }
            } else {
                match editor.project.pages.iter().find(|p| p.id == *id) { Some(p) => (p.root.clone(), Some(p.clone())), None => continue }
            };
            let bezels = page_overview.bezels && !components;
            // The page drawn at the device's width, as tall as the card allows.
            let scale = rect.width() / viewport.x;
            let view = vec2(viewport.x, rect.height() / scale);
            if let Some(page) = &page { runtime.page_state = page_state_defaults(page); }
            let screen_painter = painter.with_clip_rect(rect.intersect(ui.clip_rect()));
            draw_screen(&screen_painter, Rect::from_min_size(rect.min, view * scale), &ScreenArgs {
                chrome: Some(ScreenChrome { frame: bezels, status_bar: bezels, safe_area: bezels }),
                project: &editor.project, root: &root, page: page.as_ref(), rt: &runtime,
                dark: canvas.dark, preview: false, time: 0.0, anim_t0: 0.0,
                s: scale, viewport: view, scroll: 0.0, can_go_back: false, device: &device,
            });
            // An empty page body: « Drag Widgets Into Column » in the card's middle, as the canvas shows it (capture 01).
            if root.children.is_empty() && matches!(root.kind, crate::core::model::Kind::Column | crate::core::model::Kind::Flex) {
                let hint = Color32::from_rgb(0x92, 0x9B, 0xA4);
                let c = egui::pos2(rect.center().x, rect.top() + rect.height() * 0.49);
                // A little larger than the page's own scale, as the original's thumbnails draw it.
                let k = scale * 1.25;
                let r = Rect::from_center_size(c, vec2(46.0, 46.0) * k);
                screen_painter.rect_stroke(r, (9.0 * k) as u8, Stroke::new(2.5 * k, hint), StrokeKind::Inside);
                screen_painter.text(r.center(), Align2::CENTER_CENTER, "+", FontId::proportional(30.0 * k), hint);
                let mut job = egui::text::LayoutJob::simple(format!("Drag Widgets Into\n{}", root.kind.label()), FontId::proportional(15.0 * k), hint, 220.0 * k);
                job.halign = egui::Align::Center;
                let galley = screen_painter.layout_job(job);
                screen_painter.galley(egui::pos2(c.x, r.bottom() + 8.0 * k), galley, hint);
            }
            // Rounded corners: the card's fill drawn over what the page left outside them.
            painter.rect_stroke(rect, 12, Stroke::new(8.0, crate::editor::left::CARD_FILL), StrokeKind::Outside);
            if !open && !lifted { painter.rect_filled(rect, 12, Color32::from_black_alpha(54)); }
            let y = base.bottom() + 20.0;
            let (colour, bold) = if lifted { (WHITE, true) } else if open { (OPEN_NAME, true) } else { (DIM_NAME, false) };
            painter.text(egui::pos2(base.left() + 1.0, y), Align2::LEFT_CENTER, name, font(13.0, bold), colour);
            if open && !lifted { painter.text(egui::pos2(base.left() + 110.0, y), Align2::LEFT_CENTER, "Open", font(12.0, false), LABEL); }
            if lifted {
                let more = Rect::from_center_size(egui::pos2(base.right() - 12.0, y), vec2(20.0, 18.0));
                let more_hit = ui.interact(more, egui::Id::new(("page_overview_more", *id)), Sense::click());
                painter.text(more.center(), Align2::CENTER_CENTER, '\u{e0b6}'.to_string(), lucide(16.0), WHITE);
                let kind = if components { "component" } else { "page" };
                egui::Popup::menu(&more_hit).show(|ui| crate::editor::left::document_menu(editor, ui, kind, *id, ""));
                if more_hit.clicked() { continue; }
            }
            hit.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, open, name));
            if hit.clicked() { chosen = Some(*id); }
        }
    });
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::Storage;
    use crate::{gate::audit::ui_test::{click, click_at, frame}, core::model::*};

    #[derive(Default)]
    struct MemoryStorage(std::collections::HashMap<String, String>);
    impl eframe::Storage for MemoryStorage {
        fn get_string(&self, key: &str) -> Option<String> { self.0.get(key).cloned() }
        fn set_string(&mut self, key: &str, value: String) { self.0.insert(key.into(), value); }
        fn flush(&mut self) {}
    }

    #[test]
    fn the_view_takes_the_canvas_place_with_the_originals_cards_and_keeps_its_frames_preference() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        let mut project = Project::blank("Native grid fixture");
        for index in 2..=6 { project.pages.push(Page::new(&format!("Page{index}"))); }
        app.open_project(project.clone(), None);
        app.left = LeftTab::Pages;
        crate::editor::canvas::page_overview::open(&mut app.page_overview, &ctx, false);
        let size = [1600.0, 1000.0];
        for _ in 0..3 { frame(&ctx, &mut app, size, vec![]); }
        let cards: Vec<Rect> = app.project.pages.iter().map(|page| ctx.read_response(egui::Id::new(("page_overview_card", page.id))).unwrap().rect).collect();
        // 165 wide, 12 apart (04-vue-toutes-pages/01), as many to a row as the 720-wide view's 694 hold: three.
        assert!((cards[0].width() - CARD_W).abs() < 0.1);
        assert!((cards[1].left() - cards[0].right() - CARD_GAP).abs() < 0.1);
        assert_eq!(cards.iter().take_while(|r| r.top() == cards[0].top()).count(), 3);
        assert!((cards[0].left() - 391.0).abs() < 1.0 && (cards[0].top() - 146.0).abs() < 1.0, "{:?}", cards[0]);
        // The search has the focus as the view opens; the explorer and the right panel stay.
        assert!(ctx.memory(|m| m.has_focus(egui::Id::new(SEARCH_ID))));
        let device = ctx.read_response(egui::Id::new("page_overview_bezels")).unwrap().rect.center();
        click_at(&ctx, &mut app, size, device);
        assert!(app.page_overview.bezels);
        assert_eq!(app.project, project);
        let mut storage = MemoryStorage::default();
        eframe::App::save(&mut app, &mut storage);
        assert_eq!(storage.get_string(BEZELS_PREFERENCE).as_deref(), Some("true"));
        let mut restored = PageOverview::default();
        restored.load(&storage);
        assert!(restored.bezels && !restored.open);
        app.open_project(Project::blank("Another project"), None);
        assert!(app.page_overview.bezels && !app.page_overview.open);
    }

    #[test]
    fn escape_closes_the_view_and_the_components_tab_says_none_yet() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test(&ctx, Project::blank("Escape fixture"));
        app.left = LeftTab::Pages;
        crate::editor::canvas::page_overview::open(&mut app.page_overview, &ctx, false);
        let size = [1600.0, 1000.0];
        frame(&ctx, &mut app, size, vec![]);
        click(&ctx, &mut app, size, "Components");
        let output = frame(&ctx, &mut app, size, vec![]);
        assert!(app.page_overview.components);
        for text in ["No components yet", "New component", "Search components"] {
            assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(t) if t.galley.job.text == text)), "{text}");
        }
        let key = |pressed| egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE };
        frame(&ctx, &mut app, size, vec![key(true)]);
        frame(&ctx, &mut app, size, vec![key(false)]);
        assert!(!app.page_overview.open);
    }

    #[test]
    fn empty_search_paints_the_original_message_and_clearing_restores_cards() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test(&ctx, Project::blank("Empty state fixture"));
        app.left = LeftTab::Pages;
        app.page_overview.open = true;
        app.page_overview.query = "MissingPage".into();
        let size = [1100.0, 700.0];
        for _ in 0..2 { frame(&ctx, &mut app, size, vec![]); }
        let output = frame(&ctx, &mut app, size, vec![]);
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text)
            if text.galley.job.text == "No pages match your search")));
        app.page_overview.query.clear();
        frame(&ctx, &mut app, size, vec![]);
        assert!(ctx.read_response(egui::Id::new(("page_overview_card", app.project.pages[0].id))).is_some());
        app.project.setup().pages.clear();
        let output = frame(&ctx, &mut app, size, vec![]);
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text)
            if text.galley.job.text == "No pages yet")));
    }

    #[test]
    fn explorer_overview_search_select_and_return_preserve_project_data() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::for_test_sample(&ctx);
            let mut project = Project::blank("Overview interaction fixture");
            let mut second = Page::new("SecondPage");
            second.on_load.push(Action::UpdateAppState {
                variable: "visits".into(), op: StateOp::Increment, value: "1".into(), index: String::new(),
            });
            let second_id = second.id;
            project.pages.push(second);
            project.app_state.push(Variable::new("visits", VarType::Integer, "0"));
            app.open_project(project.clone(), None);
            app.left = LeftTab::Pages;
            app.dialogs.command_open = true;
            app.dialogs.command_query = "View All".into();
            click(&ctx, &mut app, size, "View All Pages");
            assert!(app.page_overview.open);
            click(&ctx, &mut app, size, "Search pages");
            frame(&ctx, &mut app, size, vec![egui::Event::Text("  sEcOnD  ".into())]);
            assert_eq!(app.page_overview.query, "  sEcOnD  ");
            let output = frame(&ctx, &mut app, size, vec![]);
            let card = output.shapes.iter().rev().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == "SecondPage" =>
                    Some(text.pos + text.galley.size() / 2.0),
                _ => None,
            }).expect("The filtered page card is painted");
            click_at(&ctx, &mut app, size, card);
            assert!(!app.page_overview.open);
            assert_eq!(app.editing, Editing::Page(second_id));
            assert!(app.selected.is_none());
            assert!(app.preview.running.is_none(), "Overview must not execute page-load actions");
            assert_eq!(app.project, project, "Browsing must not change any project data");
        }
    }
}
