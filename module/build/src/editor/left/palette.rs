//! The Widget Palette (the rail's first icon, « Add Elements ») as FlutterFlow Studio 7.2.44 draws it in a 1600 × 1000
//! window (evidence/parite/widgets/flutterflow/01-palette, project mytesta): its tabs (Built-in, Components, Templates,
//! Theme widgets) in a well, Detach palette and « + », the search with Grid view / List view, the collapsible sections
//! of tiles or rows, the search's TOP RESULTS, MARKETPLACE and « Request Widget », the Templates' sections and Use My
//! Theme. The same body serves the docked column, the detached window and the palette « Add a child to this widget »
//! opens from the Widget Tree.

use crate::render::widget_icons::IconPaint;
use crate::studio::*;
use crate::core::model::*;
use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind, Ui};
use crate::editor::canvas::CanvasView;
use crate::editor::Editor;
use crate::editor::left::LeftPanel;
use crate::editor::data::schema::SchemaUi;

#[derive(Default)]
pub struct PaletteState {
    pub query: String,
    pub list: bool,
    pub preferences: crate::editor::left::palette_view::Preferences,
    shown_for: Option<std::path::PathBuf>,
}

impl PaletteState {
    pub fn open(&mut self, path: Option<&std::path::Path>) {
        self.shown_for = path.map(std::path::Path::to_path_buf);
        self.list = self.preferences.cached(path);
    }

    pub fn select_view(&mut self, path: Option<&std::path::Path>, list: bool) {
        self.list = list;
        self.preferences.select(path, list);
    }

    pub fn follow(&mut self, path: Option<&std::path::Path>) {
        if self.shown_for.as_deref() == path { return; }
        if let (None, Some(path)) = (&self.shown_for, path) { self.preferences.bind_new_file(path); }
        self.shown_for = path.map(std::path::Path::to_path_buf);
    }

    pub fn sync(&mut self, storage: &mut dyn eframe::Storage, path: Option<&std::path::Path>) {
        self.follow(path);
        self.list = self.preferences.restore(storage, path);
        self.preferences.flush(storage);
    }
}

// ---------------------------------------------------------------- measures (01-palette/01-palette-haut)

/// The cards' fill and edge (the explorer's).
const CARD_FILL: Color32 = crate::editor::left::CARD_FILL;
const CARD_EDGE: Color32 = crate::editor::left::CARD_EDGE;
/// The tabs' and the views' well, a tile's edge, a tile under the pointer.
const WELL: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
const TILE_EDGE: Color32 = Color32::from_rgb(0x1E, 0x21, 0x25);
const TILE_HOVER: Color32 = Color32::from_rgb(0x23, 0x27, 0x2D);
const BUTTON_HOVER: Color32 = Color32::from_rgb(0x23, 0x28, 0x2E);
/// Glyphs and names (#919AA4), a section's title (#6C737B), white.
const INK: Color32 = Color32::from_rgb(0x91, 0x9A, 0xA4);
const SECTION_INK: Color32 = INK;
const WHITE: Color32 = Color32::from_rgb(0xF3, 0xF5, 0xF8);
const PLUS_GLYPH: Color32 = Color32::from_rgb(0x8B, 0x95, 0x9D);
/// The search field's edge, lit with a query or the focus.
const SEARCH_EDGE: Color32 = Color32::from_rgb(0x21, 0x25, 0x29);
const SEARCH_FOCUS: Color32 = Color32::from_rgb(0x60, 0x54, 0xF0);
/// « Request Widget ».
const REQUEST_FILL: Color32 = Color32::from_rgb(0x4B, 0x39, 0xEF);
/// The line between « No Results » and « Not seeing the widget you want? ».
const RULE: Color32 = Color32::from_rgb(0x1F, 0x22, 0x26);

/// Inside margin of the card: the well, the search and the tiles start 13 in.
const MARGIN: f32 = 13.0;
/// The content's first section title 8 under the list's top (the search's foot).
const LIST_TOP_PAD: f32 = 8.0;
/// A section's title row: 37 high, its capitals centred 20.5 down.
const SECTION_ROW: f32 = 37.0;
const SECTION_CAP: f32 = 20.5;
/// Tiles: 3 a row in 296, 6 apart, 82 high in a 1600 window (aspect 1.15).
const GRID_GAP: f32 = 6.0;
const GRID_PITCH: f32 = 90.0;
pub use crate::verified::PALETTE_TILE_ASPECT;
/// Under a section's tiles before the next title; the list view's rows start 4 higher and end 2.5 nearer.
const GRID_FOOT: f32 = 4.0;
/// The Widget Tree's palette (65-appbar/00, 66-fab/00): its first title 4.5 nearer the search, its tiles 7 apart and
/// 73 high, 1.5 lower under their title, 4.5 more under them.
const POPOVER_TOP_PAD: f32 = 3.5;
const POPOVER_GAP: f32 = 7.0;
const POPOVER_TILE: f32 = 73.0;
const POPOVER_HEAD: f32 = 1.5;
const POPOVER_FOOT: f32 = 8.0;
const LIST_HEAD: f32 = 0.5;
const LIST_FOOT: f32 = 1.0;
const LIST_ROW: f32 = 34.0;
/// MARKETPLACE's tiles: 112 high, 12 apart.
const MARKET_TILE: f32 = 112.0;
const MARKET_GAP: f32 = 12.0;

fn inter(size: f32) -> FontId { FontId::new(size, egui::FontFamily::Name("storyboard".into())) }
fn semibold(size: f32) -> FontId { FontId::new(size, egui::FontFamily::Name("storyboard-bold".into())) }
fn lucide(size: f32) -> FontId { FontId::new(size, egui::FontFamily::Name("lucide-light".into())) }

/// How many tiles a row holds in `width` (the original's 90-point pitch, at least 3).
pub fn palette_columns(width: f32) -> usize {
    (width / GRID_PITCH).floor().max(3.0) as usize
}

/// Where the palette is drawn: the left column, the detached window, or the palette « Add a child to this widget » opens
/// beside the Widget Tree (no Detach, no views: the search is the row's whole width).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Place { Docked, Floating, Popover }

/// The palette's tab: 0 Built-in, 1 Components, 2 Templates, 3 Theme widgets.
const TAB: &str = "palette_tab";
/// The detached palette is open.
pub const FLOATING: &str = "palette_detached";

fn tab_of(editor: &Editor, ctx: &egui::Context) -> usize {
    if editor.left == LeftTab::Components { 1 } else { ctx.data_mut(|d| d.get_temp::<usize>(egui::Id::new(TAB)).unwrap_or(0)) }
}

/// The left column on the palette: one card the column's height (52-373 × 45-965 in a 1600 × 1000 window).
pub fn panel(schema: &mut SchemaUi, canvas: &mut CanvasView, left_panel: &mut LeftPanel, palette: &mut PaletteState, editor: &mut Editor, ui: &mut Ui) {
    let card = ui.available_rect_before_wrap();
    ui.allocate_rect(card, Sense::hover());
    ui.painter().rect(card, 12, CARD_FILL, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside);
    body(schema, canvas, left_panel, palette, editor, ui, card, card.top(), Place::Docked);
}

/// The palette in `frame` (its left, right and foot), its head starting at `top` (the tabs' well 13 under it).
pub fn body(schema: &mut SchemaUi, canvas: &mut CanvasView, left_panel: &mut LeftPanel, palette: &mut PaletteState, editor: &mut Editor, ui: &mut Ui, frame: Rect, top: f32, place: Place) {
    let ctx = ui.ctx().clone();
    let mut tab = tab_of(editor, &ctx);
    let left = frame.left() + MARGIN;
    let right = frame.right() - MARGIN;
    // The tabs in their well: 148 × 32, each cell 36 wide, the one shown lit in the card's fill.
    let well = Rect::from_min_size(pos2(left, top + MARGIN), vec2(148.0, 32.0));
    ui.painter().rect_filled(well, 8, WELL);
    for (index, (glyph, tip)) in [('\u{ef37}', "Built-in FullApp widgets"), ('\u{e915}', "Components and custom widgets defined in this project"),
        ('\u{e207}', "Template widgets"), ('\u{e59f}', "Theme widgets")].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(well.left() + 2.0 + 36.0 * index as f32, well.top() + 2.0), vec2(36.0, 28.0));
        let response = ui.interact(cell, ui.id().with(("palette_tab_cell", place, index)), Sense::click());
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("palette_tab_control", index)), cell));
        let on = tab == index;
        if on { ui.painter().rect_filled(cell, 6, CARD_FILL); }
        let ink = if on || response.hovered() { WHITE } else { INK };
        let center = pos2(well.left() + 20.0 + 36.0 * index as f32, well.center().y);
        match index {
            0 => { ui.painter().text(center, Align2::CENTER_CENTER, glyph, FontId::new(18.0, egui::FontFamily::Name("material".into())), ink); }
            1 => { crate::render::widget_icons::WidgetIcon::new("flutterflow-icons", glyph).paint(ui.painter(), center, 16.0, ink); }
            _ => { ui.painter().text(center, Align2::CENTER_CENTER, glyph, lucide(16.0), ink); }
        }
        response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, tip));
        crate::editor::left::tip_at(ui, &response, tip, pos2(cell.center().x, well.bottom() + 10.0), Align2::CENTER_TOP, 365.0);
        if response.clicked() && tab != index {
            // Back on Templates, its list is at the top and its sections folded but UI ELEMENTS (step 82).
            if index == 2 { reset_templates(&ctx); }
            tab = index;
            if place == Place::Docked { editor.left = if index == 1 { LeftTab::Components } else { LeftTab::Palette }; }
            palette.query.clear();
        }
    }
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(TAB), tab));
    // « + »: 32 square, outlined, 13 from the edge; Detach palette 20 left of it (docked only).
    let plus = Rect::from_min_size(pos2(right - 32.0, top + MARGIN), vec2(32.0, 32.0));
    let add = ui.interact(plus, ui.id().with(("palette_add", place)), Sense::click());
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("explorer_control", "Add Page, Component, Custom Code, or Flow")), plus));
    ui.painter().rect(plus, 8, if add.hovered() { BUTTON_HOVER } else { CARD_FILL }, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside);
    ui.painter().text(plus.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::PLUS.to_string(), lucide(17.0), if add.hovered() { WHITE } else { PLUS_GLYPH });
    add.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Add Page, Component, Custom Code, or Flow"));
    crate::editor::left::tip_at(ui, &add, "Add Page, Component, Custom Code, or Flow", pos2(plus.center().x, plus.bottom() + 10.0), Align2::CENTER_TOP, 365.0);
    crate::editor::left::add_menu(schema, left_panel, editor, &add, plus);
    if place == Place::Docked {
        let detach = Rect::from_center_size(pos2(plus.left() - 20.0, plus.center().y), vec2(32.0, 32.0));
        let response = ui.interact(detach, ui.id().with("palette_detach"), Sense::click());
        if response.hovered() { ui.painter().rect_filled(detach, 8, BUTTON_HOVER); }
        ui.painter().text(detach.center(), Align2::CENTER_CENTER, '\u{e3ae}'.to_string(), lucide(16.0), if response.hovered() { WHITE } else { INK });
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Detach palette"));
        crate::editor::left::tip_at(ui, &response, "Detach palette", pos2(detach.center().x, detach.bottom() + 10.0), Align2::CENTER_TOP, 365.0);
        if response.clicked() {
            // The palette floats over the canvas as « Add Elements »; the column shows the explorer (step 101).
            ctx.data_mut(|d| d.insert_temp(egui::Id::new(FLOATING), true));
            editor.left = LeftTab::Pages;
        }
    }
    // The search: 32 high, 44 under the well's top; Grid view and List view in a well at its right on Built-in.
    let views = tab == 0 && place != Place::Popover;
    let search_top = top + MARGIN + 44.0 + if place == Place::Popover { 1.0 } else { 0.0 };
    let field = Rect::from_min_max(pos2(left, search_top), pos2(if views { right - 84.0 } else { right }, search_top + 32.0));
    let hint = match tab { 1 => "Search component or custom widget...", 2 => "Search template...", 3 => "Search theme widget...", _ => "Search widget..." };
    let search_id = egui::Id::new(("palette_search", place));
    search(ui, field, &mut palette.query, hint, search_id);
    if views {
        let well = Rect::from_min_max(pos2(right - 75.0, search_top), pos2(right, search_top + 32.0));
        ui.painter().rect_filled(well, 8, WELL);
        for (list, glyph, tip) in [(false, '\u{e0ff}', "Grid view"), (true, '\u{e106}', "List view")] {
            let cell = Rect::from_min_size(pos2(well.left() + 1.0 + if list { 36.5 } else { 0.0 }, well.top() + 2.0), vec2(36.5, 28.0));
            let response = ui.interact(cell, ui.id().with(("palette_view", place, list)), Sense::click());
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("palette_view_toggle", list)), cell));
            let on = palette.list == list;
            if on { ui.painter().rect_filled(cell, 6, CARD_FILL); }
            let center = pos2(well.left() + if list { 56.0 } else { 20.0 }, well.center().y);
            ui.painter().text(center, Align2::CENTER_CENTER, glyph.to_string(), lucide(16.0), if on || response.hovered() { WHITE } else { INK });
            response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, tip));
            crate::editor::left::tip_at(ui, &response, tip, pos2(cell.center().x, well.bottom() + 10.0), Align2::CENTER_TOP, 365.0);
            if response.clicked() { palette.select_view(editor.path.as_deref(), list); }
        }
    }
    // The list under the search, to the card's foot; Templates keep Use My Theme under it.
    let foot = if tab == 2 { frame.bottom() - 41.0 } else { frame.bottom() - 1.0 };
    let list = Rect::from_min_max(pos2(left, field.bottom() + 1.0), pos2(frame.right() - 2.0, foot));
    if tab == 2 { use_my_theme(ui, frame, place); }
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(("palette_list", place, tab)).max_rect(list).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(list.expand2(vec2(MARGIN, 0.0)).intersect(ui.clip_rect()));
    let width = right - left;
    let style = child.style_mut();
    style.spacing.scroll = egui::style::ScrollStyle { bar_width: 4.0, floating_allocated_width: 0.0, bar_inner_margin: 2.0, bar_outer_margin: 0.0, ..egui::style::ScrollStyle::floating() };
    style.spacing.item_spacing = vec2(0.0, 0.0);
    // Its bar shows a moment after a click or a turn of the wheel in it (96-section-frequents-repliee), not on a mere
    // hover (17-hover-tuile-text).
    let active_id = egui::Id::new(("palette_scroll_active", place));
    let now = ui.input(|i| i.time);
    if ui.rect_contains_pointer(list) && ui.input(|i| i.pointer.any_pressed() || i.raw_scroll_delta != egui::Vec2::ZERO) { ctx.data_mut(|d| d.insert_temp(active_id, now)); }
    let active = ctx.data(|d| d.get_temp::<f64>(active_id)).is_some_and(|t| now - t < 1.5);
    if active { ctx.request_repaint(); }
    let visibility = if active { egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded } else { egui::scroll_area::ScrollBarVisibility::AlwaysHidden };
    let mut scroll = egui::ScrollArea::vertical().id_salt(("palette_scroll", place, tab)).auto_shrink([false, false]).max_height(list.height()).scroll_bar_visibility(visibility);
    if tab == 2 && ctx.data_mut(|d| d.remove_temp::<bool>(egui::Id::new("palette_templates_top"))).unwrap_or(false) { scroll = scroll.vertical_scroll_offset(0.0); }
    scroll.show(&mut child, |ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        match tab {
            1 => components(schema, canvas, palette, editor, ui, place),
            2 => crate::editor::left::palette_templates::list(palette, editor, ui, width),
            3 => theme_widgets(palette, editor, ui),
            _ => built_in(palette, editor, ui, width, place),
        }
    });
}

/// The search field: 32 high, the Lucide magnifier 16 in, the text 31 in; lit violet with the focus or a query, an ×
/// clearing it (the focus stays). Escape leaves it as it is (step 95).
fn search(ui: &mut Ui, rect: Rect, text: &mut String, hint: &str, id: egui::Id) -> egui::Response {
    let focused = ui.memory(|m| m.has_focus(id));
    // Violet while it has the focus only (65-appbar/00: a query typed, the focus gone, grey).
    let lit = focused;
    ui.painter().rect(rect, 8, CARD_FILL, Stroke::new(1.0, if lit { SEARCH_FOCUS } else { SEARCH_EDGE }), StrokeKind::Inside);
    ui.painter().text(pos2(rect.left() + 16.0, rect.center().y), Align2::CENTER_CENTER, fullapp_ui::control::icon::SEARCH.to_string(), lucide(14.0), INK);
    let clear = !text.is_empty();
    let text_rect = Rect::from_min_max(pos2(rect.left() + 31.0, rect.top() + 1.0), pos2(rect.right() - if clear { 34.0 } else { 8.0 }, rect.bottom() - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let font = inter(13.0);
    let edit = egui::TextEdit::singleline(text).id(id).frame(false).font(font.clone()).text_color(WHITE)
        .hint_text(egui::RichText::new(hint).font(font).color(INK)).margin(egui::Margin::ZERO)
        .vertical_align(egui::Align::Center).desired_width(text_rect.width());
    let response = child.add_sized(text_rect.size(), edit);
    // Escape neither clears the query nor leaves the field (step 95).
    if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) { response.request_focus(); }
    // A field asked to take the focus as it opens (the palette « Add a child to this widget » opens).
    let autofocus = egui::Id::new(("search_autofocus", "Search widget..."));
    if ui.ctx().data_mut(|d| d.get_temp::<bool>(autofocus)).unwrap_or(false) {
        if response.has_focus() { ui.ctx().data_mut(|d| d.remove::<bool>(autofocus)); } else { response.request_focus(); }
    }
    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("search_box_rect", hint)), rect));
    if clear {
        let x = Rect::from_center_size(pos2(rect.right() - 20.0, rect.center().y), vec2(20.0, 20.0));
        let hit = ui.interact(x, id.with("clear"), Sense::click());
        ui.painter().text(x.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::X.to_string(), lucide(13.0), if hit.hovered() { WHITE } else { INK });
        if hit.clicked() {
            text.clear();
            ui.memory_mut(|m| m.request_focus(id));
        }
    }
    response
}

// ---------------------------------------------------------------- sections

/// A section's title: its capitals spaced, a chevron at the right (› folded); a click folds or unfolds it.
/// Returns whether it is open.
fn section_title(ui: &mut Ui, salt: impl std::hash::Hash, name: &str, default_open: bool) -> bool {
    let id = egui::Id::new(("palette_section", salt, name));
    let mut open = ui.ctx().data_mut(|d| d.get_temp::<bool>(id)).unwrap_or(default_open);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), SECTION_ROW), Sense::click());
    let cap = rect.top() + SECTION_CAP;
    ui.painter().add(egui::Shape::galley(pos2(rect.left() + 4.0, cap - 7.5), section_galley(ui, name), SECTION_INK));
    let chevron = if open { fullapp_ui::control::icon::CHEVRON_DOWN } else { fullapp_ui::control::icon::CHEVRON_RIGHT };
    ui.painter().text(pos2(rect.right() - 11.0, cap), Align2::CENTER_CENTER, chevron.to_string(), lucide(14.0), INK);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    if response.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(id, open)); }
    open
}

/// FREQUENTLY USED ELEMENTS…: Inter 12.5 in capitals, 0.9 between letters.
fn section_galley(ui: &Ui, name: &str) -> std::sync::Arc<egui::Galley> {
    let job = egui::text::LayoutJob::single_section(name.to_uppercase(), egui::TextFormat {
        font_id: inter(12.5), color: SECTION_INK, extra_letter_spacing: 0.5, ..Default::default() });
    ui.painter().layout_job(job)
}

/// The tiles' names: Inter 12.5, the part matching the search in SemiBold white (« Icon**Button** »).
fn name_job(label: &str, query: &str, size: f32, width: Option<f32>, ellipsis: bool) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let q = query.trim().to_lowercase();
    let lower = label.to_lowercase();
    let hit = if q.is_empty() { None } else { lower.find(&q).filter(|_| lower.len() == label.len()) };
    let plain = egui::TextFormat { font_id: inter(size), color: INK, ..Default::default() };
    let strong = egui::TextFormat { font_id: semibold(size), color: WHITE, ..Default::default() };
    match hit {
        Some(start) => {
            let end = start + q.len();
            if start > 0 { job.append(&label[..start], 0.0, plain.clone()); }
            job.append(&label[start..end], 0.0, strong);
            if end < label.len() { job.append(&label[end..], 0.0, plain); }
        }
        None => job.append(label, 0.0, plain),
    }
    if let Some(width) = width {
        job.wrap.max_width = width;
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        if !ellipsis { job.wrap.overflow_character = None; }
    }
    job
}

/// What a tile adds: a widget, or a page element (its key, its tile's name, its name in the tree's palette).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Hit { Widget(Kind), Page(&'static str, &'static str, &'static str) }

/// The page elements as their tiles read (PAGE ELEMENTS: AppBar, FAB, Drawer, EndDrawer; the Widget Tree's palette
/// names the FAB in full: 66-fab/00-recherche-fab).
const PAGE_TILES: [(&str, &str, &str); 4] = [("AppBar", "AppBar", "AppBar"), ("FloatingActionButton", "FAB", "FloatingActionButton"),
    ("Drawer", "Drawer", "Drawer"), ("End Drawer", "EndDrawer", "EndDrawer")];

impl Hit {
    fn label(self, place: Place) -> &'static str {
        match self { Hit::Widget(kind) => palette_label(kind), Hit::Page(_, short, long) => if place == Place::Popover { long } else { short } }
    }
    fn score(self, query: &str) -> Option<f64> {
        match self {
            Hit::Widget(kind) => palette_score(palette_label(kind), query),
            Hit::Page(_, short, long) => match (palette_score(short, query), palette_score(long, query)) {
                (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b),
            },
        }
    }
}

/// Built-in: the sections, or the search's TOP RESULTS, the sections holding a match, MARKETPLACE and the request.
fn built_in(palette: &mut PaletteState, editor: &mut Editor, ui: &mut Ui, width: f32, place: Place) {
    let query = palette.query.trim().to_string();
    ui.add_space(if place == Place::Popover { POPOVER_TOP_PAD } else { LIST_TOP_PAD });
    let ranked = |hits: Vec<Hit>| -> Vec<Hit> {
        if query.is_empty() { return hits; }
        let mut scored: Vec<(f64, usize, Hit)> = hits.into_iter().enumerate().filter_map(|(i, h)| h.score(&query).map(|s| (s, i, h))).collect();
        scored.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        scored.into_iter().map(|(_, _, h)| h).collect()
    };
    let mut sections: Vec<(&str, Vec<Hit>)> = vec![];
    // The Widget Tree's palette lists a VerticalDivider in its section only for a Row; the search's TOP RESULTS still
    // has it (widgets/flutterflow/11-verticaldivider/00-refus-dans-column: TOP RESULTS alone).
    let target = ui.ctx().data_mut(|d| d.get_temp::<u64>(egui::Id::new("palette_add_target")));
    let off_row = place == Place::Popover && target.and_then(|t| editor.root().and_then(|r| r.find(t))).is_some_and(|n| n.kind != Kind::Row);
    let mut listed: Vec<Hit> = vec![];
    for category in PALETTE {
        if category.name == "Form Elements" { sections.push(("Page Elements", ranked(PAGE_TILES.iter().map(|(k, s, l)| Hit::Page(k, s, l)).collect()))); }
        listed.extend(category.kinds.iter().map(|k| Hit::Widget(*k)));
        sections.push((category.name, ranked(category.kinds.iter().filter(|k| !(off_row && **k == Kind::VerticalDivider)).map(|k| Hit::Widget(*k)).collect())));
    }
    let market = if query.is_empty() { vec![] } else { marketplace(&query) };
    if !query.is_empty() && sections.iter().all(|(_, hits)| hits.is_empty()) && ranked(listed.clone()).is_empty() && market.is_empty() {
        no_results(ui, width);
        return;
    }
    if !query.is_empty() {
        // TOP RESULTS: the three best widgets or page elements; they stay in their sections too.
        let mut seen = vec![];
        let all: Vec<Hit> = sections.iter().flat_map(|(_, h)| h.iter().copied()).chain(ranked(listed.clone())).filter(|h| { let new = !seen.contains(h); seen.push(*h); new }).collect();
        let top: Vec<Hit> = ranked(all).into_iter().take(3).collect();
        if section_title(ui, place, "Top Results", true) { hits_block(palette, editor, ui, "Top Results", &top, width, place, &query); }
    }
    for (name, hits) in sections {
        if hits.is_empty() { continue; }
        if section_title(ui, place, name, true) { hits_block(palette, editor, ui, name, &hits, width, place, &query); }
    }
    if !market.is_empty() && section_title(ui, place, "Marketplace", true) { market_block(editor, ui, &market, width); }
    // In the Widget Tree's palette 32 under where another section would start (11-verticaldivider/00, 60-stickyheader/00).
    if !query.is_empty() { request_footer(ui, width, if place == Place::Popover { 42.0 } else { 70.0 }); }
    // The list ends 56 under the last section (07-palette-defile, 88-vue-liste-defile).
    else { ui.add_space(56.0); }
}

/// A section's tiles (3 a row) or rows (List view).
fn hits_block(palette: &mut PaletteState, editor: &mut Editor, ui: &mut Ui, section: &str, hits: &[Hit], width: f32, place: Place, query: &str) {
    if palette.list && place != Place::Popover {
        ui.add_space(LIST_HEAD);
        for hit in hits { row(editor, ui, section, *hit, width, place, query); }
        ui.add_space(LIST_FOOT);
        return;
    }
    let columns = palette_columns(width);
    // The Widget Tree's palette: tiles 7 apart, 73 high, 1.5 lower under their title and 4.5 more under them
    // (65-appbar/00-refus-appbar-existe: 85.7 × 73 in 271).
    let popover = place == Place::Popover;
    let (gap, width) = if popover { (POPOVER_GAP, width - 1.0) } else { (GRID_GAP, width) };
    let tile_w = (width - gap * (columns - 1) as f32) / columns as f32;
    let tile_h = if popover { POPOVER_TILE } else { tile_w / PALETTE_TILE_ASPECT };
    if popover { ui.add_space(POPOVER_HEAD); }
    // The block at once: rows 88.33 apart in the column (01-palette-haut), the cursor not rounding each row.
    let rows = hits.len().div_ceil(columns);
    let (block, _) = ui.allocate_exact_size(vec2(width, rows as f32 * tile_h + rows.saturating_sub(1) as f32 * gap), Sense::hover());
    for (i, chunk) in hits.chunks(columns).enumerate() {
        for (j, hit) in chunk.iter().enumerate() {
            let rect = Rect::from_min_size(pos2(block.left() + j as f32 * (tile_w + gap), block.top() + i as f32 * (tile_h + gap)), vec2(tile_w, tile_h));
            tile(editor, ui, section, rect, *hit, place, query);
        }
    }
    ui.add_space(if popover { POPOVER_FOOT } else { GRID_FOOT });
}

fn hit_icon(hit: Hit) -> Option<crate::render::widget_icons::WidgetIcon> {
    match hit { Hit::Widget(kind) => Some(kind.icon()), Hit::Page(key, _, _) => crate::render::widget_icons::page_element(key) }
}

/// A tile: edged, its glyph 31 down, its name 57 down (cut with « … »; a page element's long name only clipped);
/// under the pointer lighter and white (17-hover-tuile-text). A tile is dragged onto the page; in the Widget Tree's
/// palette a click adds it.
fn tile(editor: &mut Editor, ui: &mut Ui, section: &str, rect: Rect, hit: Hit, place: Place, query: &str) {
    let response = ui.interact(rect, ui.id().with(("palette_tile", section, hit_key(hit))), Sense::click_and_drag());
    // After a refusal the palette is drawn again: no hover until the pointer moves (11-verticaldivider/00).
    let pointer = ui.input(|i| i.pointer.latest_pos());
    let refused_at = ui.ctx().data(|d| d.get_temp::<egui::Pos2>(egui::Id::new(REFUSED_AT)));
    let still = refused_at.is_some() && refused_at == pointer;
    if refused_at.is_some() && !still { ui.ctx().data_mut(|d| d.remove::<egui::Pos2>(egui::Id::new(REFUSED_AT))); }
    let hovered = response.hovered() && !ui.input(|i| i.pointer.any_down()) && !still;
    ui.painter().rect(rect, 8, if hovered { TILE_HOVER } else { CARD_FILL }, Stroke::new(1.0, TILE_EDGE), StrokeKind::Inside);
    let ink = if hovered { WHITE } else { INK };
    // The Widget Tree's palette draws its tiles smaller (65-appbar/00: glyph 18 at 23, name at 47).
    let (glyph_y, glyph_size, name_y, name_size) = if place == Place::Popover { (23.0, 18.0, 47.0, 12.0) } else { (31.0, 26.0, 57.0, 12.5) };
    if let Some(icon) = hit_icon(hit) { icon.paint(ui.painter(), pos2(rect.center().x, rect.top() + glyph_y), glyph_size, ink); }
    let label = hit.label(place);
    let ellipsis = !matches!(hit, Hit::Page(..)) || place != Place::Popover;
    // A page element's name is not marked by the search (65-appbar/00: « AppBar » plain), its long name only clipped.
    // Nor a widget's in the Widget Tree's palette (11-verticaldivider/00, 60-stickyheader/00: « VerticalDivider » plain, whole).
    let marked = if matches!(hit, Hit::Page(..)) || place == Place::Popover { "" } else { query };
    let mut job = name_job(label, marked, name_size, ellipsis.then_some(rect.width() - 4.0), ellipsis);
    if hovered { for s in &mut job.sections { s.format.color = WHITE; } }
    let galley = ui.painter().layout_job(job);
    let at = pos2((rect.center().x - galley.size().x / 2.0).max(rect.left() + 1.0), rect.top() + name_y - galley.size().y / 2.0);
    ui.painter().with_clip_rect(rect.shrink(1.0).intersect(ui.clip_rect())).galley(at, galley, ink);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    activate(editor, ui, &response, hit);
}

/// A row of List view: its glyph 17 in, its whole name 32 in.
fn row(editor: &mut Editor, ui: &mut Ui, section: &str, hit: Hit, width: f32, place: Place, query: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, LIST_ROW), Sense::hover());
    let response = ui.interact(rect, ui.id().with(("palette_row", section, hit_key(hit))), Sense::click_and_drag());
    let hovered = response.hovered() && !ui.input(|i| i.pointer.any_down());
    if hovered { ui.painter().rect_filled(rect, 6, TILE_HOVER); }
    let ink = if hovered { WHITE } else { INK };
    if let Some(icon) = hit_icon(hit) { icon.paint(ui.painter(), pos2(rect.left() + 17.0, rect.center().y), 16.0, ink); }
    let label = hit.label(place);
    let mut job = name_job(label, if matches!(hit, Hit::Page(..)) { "" } else { query }, 13.0, None, true);
    if hovered { for s in &mut job.sections { s.format.color = WHITE; } }
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(pos2(rect.left() + 32.0, rect.center().y - galley.size().y / 2.0), galley, ink);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    activate(editor, ui, &response, hit);
}

fn hit_key(hit: Hit) -> String {
    match hit { Hit::Widget(kind) => format!("{kind:?}"), Hit::Page(key, _, _) => key.to_string() }
}

/// Where the pointer was when the Widget Tree's palette refused a widget (`activate`, `tile`).
const REFUSED_AT: &str = "palette_refused_at";

/// A drag carries the tile; a click adds it only in the Widget Tree's palette (02-arbre/33), a page element on the page
/// (a 2nd AppBar refused: 65-appbar/00-refus-appbar-existe).
fn activate(editor: &mut Editor, ui: &Ui, response: &egui::Response, hit: Hit) {
    if response.drag_started() {
        egui::DragAndDrop::set_payload(ui.ctx(), match hit { Hit::Widget(kind) => DragItem::New(kind), Hit::Page(key, _, _) => DragItem::PageElement(key) });
    }
    if !response.clicked() { return; }
    let Some(target) = ui.ctx().data_mut(|d| d.get_temp::<u64>(egui::Id::new("palette_add_target"))) else { return };
    match hit {
        Hit::Widget(kind) => {
            let index = editor.root().and_then(|r| r.find(target)).map(|n| n.children.len()).unwrap_or(0);
            editor.add_kind(kind, Some((target, index)));
            // Refused (« VerticalDivider can only be added to Row »): the page is selected, the palette stays open
            // on its search (widgets/flutterflow/11-verticaldivider/00-refus-dans-column).
            if editor.selected.is_some() {
                editor.collapsed.remove(&target);
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("palette_added"), true));
            } else if let Some(at) = ui.input(|i| i.pointer.latest_pos()) {
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(REFUSED_AT), at));
            }
        }
        Hit::Page(key, _, _) => {
            if let Some(refused) = crate::editor::left::page_elements::add(editor, key) {
                fullapp_ui::control::show_toast_kind(ui.ctx(), refused, true);
            } else {
                crate::editor::left::page_elements::select(editor, ui.ctx(), key);
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("palette_added"), true));
            }
        }
    }
}

// ---------------------------------------------------------------- search: marketplace, request, no results

/// MARKETPLACE: the original lists FlutterFlow's online marketplace (its servers); here the local marketplace's widget
/// blocks and components that match, in the same tiles.
fn marketplace(query: &str) -> Vec<crate::marketplace::Item> {
    let catalog = crate::marketplace::cached();
    let mut items = crate::marketplace::find(&catalog, crate::marketplace::ItemKind::Element, "All", query);
    items.extend(crate::marketplace::find(&catalog, crate::marketplace::ItemKind::Component, "All", query));
    items
}

fn market_block(editor: &mut Editor, ui: &mut Ui, items: &[crate::marketplace::Item], width: f32) {
    let tile_w = (width - GRID_GAP * 2.0) / 3.0;
    for (i, chunk) in items.chunks(3).enumerate() {
        if i > 0 { ui.add_space(MARKET_GAP); }
        let (line, _) = ui.allocate_exact_size(vec2(width, MARKET_TILE), Sense::hover());
        for (j, item) in chunk.iter().enumerate() {
            let rect = Rect::from_min_size(pos2(line.left() + j as f32 * (tile_w + GRID_GAP), line.top()), vec2(tile_w, MARKET_TILE));
            let response = ui.interact(rect, ui.id().with(("palette_market", &item.id)), Sense::click());
            ui.painter().rect(rect, 8, if response.hovered() { TILE_HOVER } else { CARD_FILL }, Stroke::new(1.0, TILE_EDGE), StrokeKind::Inside);
            let preview = Rect::from_center_size(pos2(rect.center().x, rect.top() + 46.0), vec2(70.0, 46.0));
            crate::marketplace::draw_preview(ui.painter(), preview, item, &editor.project.theme, editor.time);
            let mut job = name_job(&item.name, "", 12.5, Some(rect.width() - 2.0), false);
            job.wrap.break_anywhere = true;
            let galley = ui.painter().layout_job(job);
            ui.painter().with_clip_rect(rect.shrink(1.0).intersect(ui.clip_rect())).galley(pos2(rect.left() + 1.0, rect.top() + 87.0 - galley.size().y / 2.0), galley, INK);
            let response = response.on_hover_text(format!("{}\n{}", item.group, item.description));
            if response.clicked() {
                if let Some(node) = item.node() {
                    item.bring_components(editor.project.scope());
                    editor.insert_node(node, None);
                }
            }
        }
    }
    ui.add_space(GRID_FOOT);
}

/// « Not seeing the widget you want? » `gap` under the results, « + Request Widget » 57.5 under it (a request goes to
/// FlutterFlow's team: its dialog, crate::editor::left::request_widget_dialog).
fn request_footer(ui: &mut Ui, width: f32, gap: f32) {
    ui.add_space(gap);
    let (line, _) = ui.allocate_exact_size(vec2(width, 18.0), Sense::hover());
    ui.painter().text(line.center(), Align2::CENTER_CENTER, "Not seeing the widget you want?", inter(12.5), INK);
    ui.add_space(30.5);
    let (row, _) = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover());
    let button = Rect::from_center_size(row.center(), vec2(163.0, 36.0));
    let response = ui.interact(button, ui.id().with("palette_request_widget"), Sense::click());
    ui.painter().rect_filled(button, 8, if response.hovered() { fullapp_ui::control::ACCENT_HOVER } else { REQUEST_FILL });
    let label = ui.painter().layout_no_wrap("Request Widget".into(), semibold(14.0), Color32::WHITE);
    let x = button.center().x - (label.size().x + 22.0) / 2.0;
    ui.painter().text(pos2(x + 6.0, button.center().y), Align2::CENTER_CENTER, fullapp_ui::control::icon::PLUS.to_string(), lucide(16.0), Color32::WHITE);
    ui.painter().galley(pos2(x + 22.0, button.center().y - label.size().y / 2.0), label, Color32::WHITE);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Request Widget"));
    if response.clicked() { crate::editor::left::open_request_widget(ui.ctx()); }
    ui.add_space(28.0);
}

/// No widget matches (94-recherche-sans-resultat): the illustration 97 under the list's start, « No Results » centred
/// 236 down, the note in 12.5 wrapped at 205 (lines 16.5 apart from 268), a line at 320, then the request.
fn no_results(ui: &mut Ui, width: f32) {
    let (area, _) = ui.allocate_exact_size(vec2(width, 340.0), Sense::hover());
    let y0 = area.top();
    illustration(ui.painter(), pos2(area.center().x - 89.5, y0 + 97.0));
    ui.painter().text(pos2(area.center().x, y0 + 236.0), Align2::CENTER_CENTER, "No Results", semibold(15.0), WHITE);
    let mut job = egui::text::LayoutJob::single_section("We are always trying to build our library, you can request a widget below.".into(),
        egui::TextFormat { font_id: inter(12.5), color: INK, line_height: Some(16.5), ..Default::default() });
    job.wrap.max_width = 205.0;
    job.halign = egui::Align::Center;
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(pos2(area.center().x, y0 + 266.0 - 8.25), galley, INK);
    ui.painter().hline(area.left() + 33.0..=area.right() - 33.0, y0 + 320.5, Stroke::new(1.0, RULE));
    request_footer(ui, width, 13.0);
}

/// The original's « No Results » drawing: a grey card cut at the top left, a page sketched in orange and white.
fn illustration(p: &egui::Painter, o: egui::Pos2) {
    let at = |x: f32, y: f32| pos2(o.x + x, o.y + y);
    let shape = Color32::from_rgb(0x23, 0x26, 0x2B);
    let orange = Color32::from_rgb(0xC4, 0x6E, 0x47);
    let white = Color32::from_rgb(0xE8, 0xEA, 0xED);
    // The card: rounded 45 at the top left, its foot slightly curved.
    let mut points = vec![];
    for i in 0..=8 { let a = std::f32::consts::PI + std::f32::consts::FRAC_PI_2 * i as f32 / 8.0; points.push(at(45.0 + 45.0 * a.cos(), 45.0 + 45.0 * a.sin())); }
    points.push(at(178.0, 0.0));
    points.push(at(180.0, 2.0));
    points.push(at(180.0, 90.0));
    for i in 0..=8 { let t = i as f32 / 8.0; points.push(at(180.0 - 180.0 * t, 90.0 + 10.0 * (std::f32::consts::PI * t).sin() - 4.0 * t)); }
    p.add(egui::Shape::convex_polygon(points, shape, Stroke::NONE));
    let stroke = |c: Color32| Stroke::new(1.0, c);
    p.rect_stroke(Rect::from_min_max(at(50.5, 9.5), at(120.5, 70.0)), 0, stroke(orange), StrokeKind::Inside);
    p.rect_stroke(Rect::from_min_max(at(66.0, 17.0), at(138.0, 50.0)), 1, stroke(white), StrokeKind::Inside);
    for (y, w) in [(28.0, 42.0), (33.0, 42.0), (38.0, 18.0)] { p.hline(at(81.0, y).x..=at(81.0 + w, y).x, at(0.0, y).y, Stroke::new(1.2, white)); }
    p.circle_filled(at(62.0, 59.0), 4.5, white);
    p.hline(at(73.0, 0.0).x..=at(115.0, 0.0).x, at(0.0, 56.5).y, Stroke::new(1.5, orange));
    p.hline(at(73.0, 0.0).x..=at(92.0, 0.0).x, at(0.0, 61.5).y, Stroke::new(1.2, white));
    p.hline(at(129.0, 0.0).x..=at(162.0, 0.0).x, at(0.0, 58.5).y, Stroke::new(2.0, orange));
    p.rect_stroke(Rect::from_min_max(at(60.5, 76.5), at(110.5, 90.5)), 0, stroke(orange), StrokeKind::Inside);
    p.circle_filled(at(68.0, 83.5), 3.5, white);
    for (y, w) in [(82.0, 30.0), (86.0, 14.0)] { p.hline(at(76.0, 0.0).x..=at(76.0 + w, 0.0).x, at(0.0, y).y, Stroke::new(1.0, white)); }
    p.rect_stroke(Rect::from_min_max(at(133.5, 67.5), at(156.5, 91.5)), 1, stroke(orange), StrokeKind::Inside);
    p.circle_filled(at(145.0, 75.0), 3.5, white);
    for y in [82.0, 86.0] { p.hline(at(139.0, 0.0).x..=at(151.0, 0.0).x, at(0.0, y).y, Stroke::new(1.0, white)); }
    let dots = Color32::from_rgb(0x3A, 0x3F, 0x47);
    for r in 0..6 { for c in 0..4 { p.circle_filled(at(11.0 + c as f32 * 3.5, 50.5 + r as f32 * 4.0), 0.8, dots); } }
}

// ---------------------------------------------------------------- Components and Theme widgets

/// Components: the project's components and custom widgets (none in a new project: an empty list, 19-onglet-components).
fn components(schema: &mut SchemaUi, canvas: &mut CanvasView, palette: &mut PaletteState, editor: &mut Editor, ui: &mut Ui, place: Place) {
    let query = palette.query.trim().to_string();
    let components: Vec<_> = crate::editor::left::palette_search::named_items(editor.project.components.iter(), |c| &c.name, &query).into_iter().cloned().collect();
    let widgets: Vec<_> = crate::editor::left::palette_search::named_items(editor.project.custom_code.iter().filter(|f| f.category == "Widgets"), |f| &f.name, &query)
        .into_iter().cloned().collect();
    let slots: Vec<String> = match editor.editing {
        Editing::Component(id) => editor.project.component(id).map(crate::widget::child_slot::child_slot_names).unwrap_or_default(),
        _ => vec![],
    }.into_iter().filter(|name| query.is_empty() || name.to_lowercase().contains(&query.to_lowercase())).collect();
    if components.is_empty() && widgets.is_empty() && slots.is_empty() { return; }
    ui.add_space(LIST_TOP_PAD);
    let width = ui.available_width();
    if !slots.is_empty() && section_title(ui, place, "Child Widgets", true) {
        for name in slots {
            let (rect, response) = ui.allocate_exact_size(vec2(width, 44.0), Sense::click());
            ui.painter().rect(rect, 8, if response.hovered() { TILE_HOVER } else { CARD_FILL }, Stroke::new(1.0, TILE_EDGE), StrokeKind::Inside);
            Kind::ChildSlot.icon().paint(ui.painter(), rect.left_center() + vec2(18.0, 0.0), 20.0, INK);
            ui.painter().text(rect.left_center() + vec2(38.0, 0.0), Align2::LEFT_CENTER, &name, inter(13.0), WHITE);
            if response.on_hover_text("Click to add this child widget slot").clicked() {
                let mut slot = Node::new(Kind::ChildSlot);
                *slot.props.label_mut() = name.clone();
                slot.name = name;
                editor.insert_node(slot, None);
            }
            ui.add_space(GRID_GAP);
        }
    }
    let runtime = crate::editor::canvas::editor_runtime(&editor.project);
    if !components.is_empty() && section_title(ui, place, "Project Components", true) {
        // App Details › Show Component Preview in Palette: off, each component is its name only.
        let previews = crate::core::project_setting::app::COMPONENT_PREVIEW.on(&editor.project);
        for component in &components {
            let (rect, response) = ui.allocate_exact_size(vec2(width, if previews { 316.0 } else { 42.0 }), Sense::click_and_drag());
            ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("component_palette_widget", &component.name)), rect));
            ui.painter().rect(rect, 8, if response.hovered() { TILE_HOVER } else { CARD_FILL }, Stroke::new(1.0, TILE_EDGE), StrokeKind::Inside);
            let name = ui.painter().text(rect.left_top() + vec2(12.0, 14.0), Align2::LEFT_TOP, &component.name, semibold(12.5), INK);
            let info = Rect::from_center_size(pos2(name.right() + 11.0, name.center().y), vec2(14.0, 14.0));
            ui.painter().text(info.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::INFO.to_string(), lucide(12.0), INK);
            if !component.root.inspector.description.is_empty() {
                ui.interact(info, egui::Id::new(("component_info", component.id)), Sense::hover()).on_hover_text(&component.root.inspector.description);
            }
            if previews {
                let preview = Rect::from_min_max(rect.min + vec2(12.0, 40.0), rect.max - vec2(12.0, 12.0));
                let mut renderer = crate::render::Renderer::new(&editor.project, &runtime, ui.painter().with_clip_rect(preview.intersect(ui.clip_rect())),
                    canvas.dark, preview.width() / 390.0, false, 0.0);
                renderer.draw(&component.root, preview, 0);
            }
            if response.drag_started() { egui::DragAndDrop::set_payload(ui.ctx(), DragItem::Component(component.id)); }
            if response.clicked() {
                if let Some(target) = ui.ctx().data_mut(|d| d.get_temp::<u64>(egui::Id::new("palette_add_target"))) {
                    let index = editor.root().and_then(|r| r.find(target)).map(|n| n.children.len()).unwrap_or(0);
                    editor.add_component(component.id, Some((target, index)));
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("palette_added"), true));
                }
            }
            ui.add_space(GRID_GAP);
        }
    }
    if !widgets.is_empty() && section_title(ui, place, "Custom Widgets", true) {
        for file in widgets {
            let (line, _) = ui.allocate_exact_size(vec2(width, 52.0), Sense::hover());
            let rect = Rect::from_min_max(line.min, pos2(line.right() - 38.0, line.bottom()));
            let response = ui.interact(rect, ui.id().with(("custom_palette_widget", &file.name)), Sense::click_and_drag());
            ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("custom_palette_widget", &file.name)), rect));
            ui.painter().rect(rect, 8, if response.hovered() { TILE_HOVER } else { CARD_FILL }, Stroke::new(1.0, TILE_EDGE), StrokeKind::Inside);
            Kind::CustomWidget.icon().paint(ui.painter(), rect.left_center() + vec2(18.0, 0.0), 20.0, INK);
            let text = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()).shrink2(vec2(2.0, 0.0)));
            text.text(rect.left_top() + vec2(38.0, 10.0), Align2::LEFT_TOP, &file.name, inter(13.0), WHITE);
            text.text(rect.left_top() + vec2(38.0, 29.0), Align2::LEFT_TOP, "Custom Widget", inter(11.0), INK);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &file.name));
            if response.drag_started() { egui::DragAndDrop::set_payload(ui.ctx(), DragItem::CustomWidget(file.name.clone())); }
            let edit = Rect::from_center_size(pos2(line.right() - 16.0, line.center().y), vec2(32.0, 30.0));
            let edit_response = ui.interact(edit, ui.id().with(("custom_palette_edit", &file.name)), Sense::click());
            ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("custom_palette_edit", &file.name)), edit));
            if edit_response.hovered() { ui.painter().rect_filled(edit, 6, BUTTON_HOVER); }
            crate::render::widget_icons::WidgetIcon::new("flutterflow-icons", '\u{e91e}').paint(ui.painter(), edit.center(), 16.0, INK);
            if edit_response.on_hover_text("Edit Custom Widget").clicked() { crate::editor::code::custom::edit_widget(schema, editor, &file.name); }
            ui.add_space(GRID_GAP);
        }
    }
}

/// Theme widgets: the project's widget styles (none in a new project: an empty list, 81-onglet-theme-widgets).
fn theme_widgets(palette: &mut PaletteState, editor: &mut Editor, ui: &mut Ui) {
    let query = palette.query.trim().to_lowercase();
    let styles: Vec<_> = editor.project.theme.widgets.iter().filter(|s| s.name.to_lowercase().contains(&query)).cloned().collect();
    if styles.is_empty() { return; }
    ui.add_space(LIST_TOP_PAD);
    let width = ui.available_width();
    for style in styles {
        let (rect, response) = ui.allocate_exact_size(vec2(width, LIST_ROW), Sense::click());
        if response.hovered() { ui.painter().rect_filled(rect, 6, TILE_HOVER); }
        style.kind.icon().paint(ui.painter(), pos2(rect.left() + 17.0, rect.center().y), 16.0, INK);
        ui.painter().text(pos2(rect.left() + 32.0, rect.center().y), Align2::LEFT_CENTER, &style.name, inter(13.0), if response.hovered() { WHITE } else { INK });
        if response.clicked() {
            editor.add_kind(style.kind, None);
            if let Some(node) = editor.selected_node_mut().as_deref_mut() { crate::editor::theme::widgets::apply(&style, node); }
        }
    }
}

// ---------------------------------------------------------------- Templates

/// Use My Theme under the Templates' list: its ⓘ and its switch (44-hover-use-my-theme, 45-use-my-theme-on).
fn use_my_theme(ui: &mut Ui, frame: Rect, place: Place) {
    let y = frame.bottom() - 22.0;
    let label = ui.painter().text(pos2(frame.left() + 10.0, y), Align2::LEFT_CENTER, "Use My Theme", inter(14.0), INK);
    let info = Rect::from_center_size(pos2(label.right() + 11.0, y), vec2(16.0, 16.0));
    ui.painter().text(info.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::INFO.to_string(), lucide(14.0), INK);
    let response = ui.interact(info, ui.id().with(("use_my_theme_info", place)), Sense::hover());
    crate::editor::left::tip_at(ui, &response, "If switched on, the template will inherit your theme colors when added to the page.\n\nOtherwise, it will use its own theme and appear exactly as in the preview.",
        pos2(info.center().x + 1.0, info.top() - 5.0), Align2::CENTER_BOTTOM, 272.0);
    let id = egui::Id::new("palette_use_my_theme");
    let mut on = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
    let switch = Rect::from_min_size(pos2(frame.right() - 44.0, y - 10.0), vec2(36.0, 20.0));
    let toggle = ui.interact(switch, ui.id().with(("use_my_theme", place)), Sense::click());
    toggle.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, "Use My Theme"));
    if toggle.clicked() { on = !on; ui.ctx().data_mut(|d| d.insert_temp(id, on)); }
    ui.painter().rect_filled(switch, 10.0, if on { fullapp_ui::control::ACCENT } else { Color32::from_rgb(0x2B, 0x2F, 0x35) });
    let knob = if on { switch.right() - 10.0 } else { switch.left() + 10.0 };
    ui.painter().circle_filled(pos2(knob, y), 8.0, Color32::WHITE);
}

/// Back on Templates: the list at its top, its sections folded but UI ELEMENTS.
fn reset_templates(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("palette_templates_top"), true));
    crate::editor::left::palette_templates::fold_all(ctx);
}

/// Whether the docked palette shows the Templates (their list ends above Use My Theme).
pub fn shows_templates(editor: &Editor, ctx: &egui::Context) -> bool { tab_of(editor, ctx) == 2 }

// ---------------------------------------------------------------- the detached window

/// « Add Elements », the palette detached (101-palette-detachee): a 300 × 650 window over the canvas's right, a grip,
/// its title and ×; × closes it (the column stays on the explorer), the rail's palette icon docks it again.
pub fn floating(schema: &mut SchemaUi, canvas: &mut CanvasView, left_panel: &mut LeftPanel, palette: &mut PaletteState, editor: &mut Editor, ctx: &egui::Context) {
    let id = egui::Id::new(FLOATING);
    if !ctx.data(|d| d.get_temp::<bool>(id).unwrap_or(false)) { return; }
    let screen = ctx.content_rect();
    let pos_id = egui::Id::new("palette_detached_pos");
    let at = ctx.data(|d| d.get_temp::<egui::Pos2>(pos_id)).unwrap_or(pos2(screen.right() - 566.0, 95.0));
    let frame = Rect::from_min_size(at, vec2(300.0, 650.0));
    let mut close = false;
    egui::Area::new(egui::Id::new("floating_palette_window")).order(egui::Order::Foreground).fixed_pos(frame.min).show(ctx, |ui| {
        ui.set_clip_rect(frame.expand(12.0));
        ui.allocate_rect(frame, Sense::hover());
        ui.painter().add(egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(80) }.as_shape(frame, 12));
        ui.painter().rect(frame, 12, CARD_FILL, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside);
        let title_y = frame.top() + 19.0;
        let grip = Rect::from_center_size(pos2(frame.left() + 15.0, title_y), vec2(16.0, 20.0));
        let drag = ui.interact(Rect::from_min_max(frame.min, pos2(frame.right() - 34.0, frame.top() + 38.0)), egui::Id::new("palette_detached_grip"), Sense::drag());
        if drag.dragged() { ctx.data_mut(|d| d.insert_temp(pos_id, at + drag.drag_delta())); }
        ui.painter().text(grip.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::GRIP_VERTICAL.to_string(), lucide(15.0), INK);
        ui.painter().text(pos2(frame.left() + 32.0, title_y), Align2::LEFT_CENTER, "Add Elements", semibold(14.0), WHITE);
        let x = Rect::from_center_size(pos2(frame.right() - 20.0, title_y), vec2(24.0, 24.0));
        let response = ui.interact(x, egui::Id::new("palette_detached_close"), Sense::click());
        if response.hovered() { ui.painter().rect_filled(x, 6, BUTTON_HOVER); }
        ui.painter().text(x.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::X.to_string(), lucide(16.0), if response.hovered() { WHITE } else { INK });
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Close"));
        if response.clicked() { close = true; }
        let left = editor.left;
        if editor.left != LeftTab::Components { editor.left = LeftTab::Palette; }
        body(schema, canvas, left_panel, palette, editor, ui, frame, frame.top() + 43.0, Place::Floating);
        editor.left = left;
    });
    if close { ctx.data_mut(|d| d.insert_temp(id, false)); }
}

/// The rail's palette icon docks a detached palette (104-palette-rattachee).
pub fn dock(ctx: &egui::Context) { ctx.data_mut(|d| d.insert_temp(egui::Id::new(FLOATING), false)); }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_names_bold_what_the_search_matches() {
        let job = name_job("IconButton", "button", 12.5, None, true);
        assert_eq!(job.text, "IconButton");
        assert_eq!(job.sections.len(), 2);
        assert_eq!(job.sections[1].format.color, WHITE);
        let job = name_job("ToggleIcon", "button", 12.5, None, true);
        assert_eq!(job.sections.len(), 1);
    }

    #[test]
    fn page_elements_are_found_by_their_full_name_too() {
        let fab = Hit::Page("FloatingActionButton", "FAB", "FloatingActionButton");
        assert!(fab.score("Button").is_some());
        assert!(fab.score("FAB").is_some());
        assert_eq!(fab.label(Place::Docked), "FAB");
        assert_eq!(fab.label(Place::Popover), "FloatingActionButton");
    }

    #[test]
    fn grid_keeps_three_tiles_in_the_column() {
        assert_eq!(palette_columns(296.0), 3);
        assert_eq!(palette_columns(270.0), 3);
        assert_eq!(palette_columns(360.0), 4);
    }
}
