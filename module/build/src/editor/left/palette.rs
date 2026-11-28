use crate::render::widget_icons::IconPaint;
use crate::studio::*;
use crate::core::model::*;
use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind, Ui};
use crate::editor::canvas::CanvasView;
use crate::editor::Editor;
use crate::editor::left::LeftPanel;
use crate::editor::data::schema::SchemaUi;
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::Role;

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


const MARGIN: f32 = 13.0;
const LIST_TOP_PAD: f32 = 8.0;
const SECTION_ROW: f32 = 37.0;
const SECTION_CAP: f32 = 20.5;
const GRID_GAP: f32 = 6.0;
const GRID_PITCH: f32 = 90.0;
pub use crate::verified::PALETTE_TILE_ASPECT;
const GRID_FOOT: f32 = 4.0;
const POPOVER_TOP_PAD: f32 = 3.5;
const POPOVER_GAP: f32 = 7.0;
const POPOVER_TILE: f32 = 73.0;
const POPOVER_HEAD: f32 = 1.5;
const POPOVER_FOOT: f32 = 8.0;
const LIST_HEAD: f32 = 0.5;
const LIST_FOOT: f32 = 1.0;
const LIST_ROW: f32 = 34.0;
const MARKET_TILE: f32 = 112.0;
const MARKET_GAP: f32 = 12.0;

fn inter(size: f32) -> FontId { FontId::new(size, egui::FontFamily::Name("storyboard".into())) }
fn semibold(size: f32) -> FontId { FontId::new(size, egui::FontFamily::Name("storyboard-bold".into())) }
fn lucide(size: f32) -> FontId { FontId::new(size, egui::FontFamily::Name("lucide-light".into())) }

pub fn palette_columns(width: f32) -> usize {
    (width / GRID_PITCH).floor().max(3.0) as usize
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Place { Docked, Floating, Popover }

const TAB: &str = "palette_tab";
pub const FLOATING: &str = "palette_detached";

fn tab_of(editor: &Editor, ctx: &egui::Context) -> usize {
    if editor.left == LeftTab::Components { 1 } else { ctx.data_mut(|d| d.get_temp::<usize>(egui::Id::new(TAB)).unwrap_or(0)) }
}

pub fn panel(schema: &mut SchemaUi, canvas: &mut CanvasView, left_panel: &mut LeftPanel, palette: &mut PaletteState, editor: &mut Editor, ui: &mut Ui) {
    let card = ui.available_rect_before_wrap();
    ui.allocate_rect(card, Sense::hover());
    ui.painter().rect(card, 12, fullapp_theme::color(ui, Role::FormSurface), Stroke::new(1.0, fullapp_theme::color(ui, Role::FormSwitchOff)), StrokeKind::Inside);
    body(schema, canvas, left_panel, palette, editor, ui, card, card.top(), Place::Docked);
}

pub fn body(schema: &mut SchemaUi, canvas: &mut CanvasView, left_panel: &mut LeftPanel, palette: &mut PaletteState, editor: &mut Editor, ui: &mut Ui, frame: Rect, top: f32, place: Place) {
    let ctx = ui.ctx().clone();
    let mut tab = tab_of(editor, &ctx);
    let left = frame.left() + MARGIN;
    let right = frame.right() - MARGIN;
    let well = Rect::from_min_size(pos2(left, top + MARGIN), vec2(148.0, 32.0));
    ui.painter().rect_filled(well, 8, fullapp_theme::color(ui, Role::BuildLeftScopeWell));
    for (index, (glyph, tip)) in [('\u{ef37}', t!("build-left-palette-built-in")), ('\u{e915}', t!("build-left-palette-project")),
        ('\u{e207}', t!("build-left-palette-templates")), ('\u{e59f}', t!("build-left-palette-theme"))].into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(well.left() + 2.0 + 36.0 * index as f32, well.top() + 2.0), vec2(36.0, 28.0));
        let response = ui.interact(cell, ui.id().with(("palette_tab_cell", place, index)), Sense::click());
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("palette_tab_control", index)), cell));
        let on = tab == index;
        if on { ui.painter().rect_filled(cell, 6, fullapp_theme::color(ui, Role::FormSurface)); }
        let ink = if on || response.hovered() { fullapp_theme::color(ui, Role::BuildLeftRowSelectedText) } else { fullapp_theme::color(ui, Role::FormTextMuted) };
        let center = pos2(well.left() + 20.0 + 36.0 * index as f32, well.center().y);
        match index {
            0 => { ui.painter().text(center, Align2::CENTER_CENTER, glyph, FontId::new(18.0, egui::FontFamily::Name("material".into())), ink); }
            1 => { crate::render::widget_icons::WidgetIcon::new("flutterflow-icons", glyph).paint(ui.painter(), center, 16.0, ink); }
            _ => { ui.painter().text(center, Align2::CENTER_CENTER, glyph, lucide(16.0), ink); }
        }
        response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, &tip));
        crate::editor::left::tip_at(ui, &response, &tip, pos2(cell.center().x, well.bottom() + 10.0), Align2::CENTER_TOP, 365.0);
        if response.clicked() && tab != index {
            if index == 2 { reset_templates(&ctx); }
            tab = index;
            if place == Place::Docked { editor.left = if index == 1 { LeftTab::Components } else { LeftTab::Palette }; }
            palette.query.clear();
        }
    }
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(TAB), tab));
    let plus = Rect::from_min_size(pos2(right - 32.0, top + MARGIN), vec2(32.0, 32.0));
    let add = ui.interact(plus, ui.id().with(("palette_add", place)), Sense::click());
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("explorer_control", "Add Page, Component, Custom Code, or Flow")), plus));
    ui.painter().rect(plus, 8, if add.hovered() { fullapp_theme::color(ui, Role::FormHover) } else { fullapp_theme::color(ui, Role::FormSurface) }, Stroke::new(1.0, fullapp_theme::color(ui, Role::FormSwitchOff)), StrokeKind::Inside);
    ui.painter().text(plus.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::PLUS.to_string(), lucide(17.0), if add.hovered() { fullapp_theme::color(ui, Role::BuildLeftRowSelectedText) } else { fullapp_theme::color(ui, Role::BuildLeftPlusGlyph) });
    let add_tip = t!("build-left-add-tip");
    add.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &add_tip));
    crate::editor::left::tip_at(ui, &add, &add_tip, pos2(plus.center().x, plus.bottom() + 10.0), Align2::CENTER_TOP, 365.0);
    crate::editor::left::add_menu(schema, left_panel, editor, &add, plus);
    if place == Place::Docked {
        let detach = Rect::from_center_size(pos2(plus.left() - 20.0, plus.center().y), vec2(32.0, 32.0));
        let response = ui.interact(detach, ui.id().with("palette_detach"), Sense::click());
        if response.hovered() { ui.painter().rect_filled(detach, 8, fullapp_theme::color(ui, Role::FormHover)); }
        ui.painter().text(detach.center(), Align2::CENTER_CENTER, '\u{e3ae}'.to_string(), lucide(16.0), if response.hovered() { fullapp_theme::color(ui, Role::BuildLeftRowSelectedText) } else { fullapp_theme::color(ui, Role::FormTextMuted) });
        let detach_tip = t!("build-left-detach-palette");
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &detach_tip));
        crate::editor::left::tip_at(ui, &response, &detach_tip, pos2(detach.center().x, detach.bottom() + 10.0), Align2::CENTER_TOP, 365.0);
        if response.clicked() {
            ctx.data_mut(|d| d.insert_temp(egui::Id::new(FLOATING), true));
            editor.left = LeftTab::Pages;
        }
    }
    let views = tab == 0 && place != Place::Popover;
    let search_top = top + MARGIN + 44.0 + if place == Place::Popover { 1.0 } else { 0.0 };
    let field = Rect::from_min_max(pos2(left, search_top), pos2(if views { right - 84.0 } else { right }, search_top + 32.0));
    let hint = match tab { 1 => t!("build-left-search-component"), 2 => t!("build-left-search-template"), 3 => t!("build-left-search-theme-widget"), _ => t!("build-left-search-widget") };
    let search_id = egui::Id::new(("palette_search", place));
    search(ui, field, &mut palette.query, &hint, search_id);
    if views {
        let well = Rect::from_min_max(pos2(right - 75.0, search_top), pos2(right, search_top + 32.0));
        ui.painter().rect_filled(well, 8, fullapp_theme::color(ui, Role::BuildLeftScopeWell));
        for (list, glyph, tip) in [(false, '\u{e0ff}', t!("build-left-grid-view")), (true, '\u{e106}', t!("build-left-list-view"))] {
            let cell = Rect::from_min_size(pos2(well.left() + 1.0 + if list { 36.5 } else { 0.0 }, well.top() + 2.0), vec2(36.5, 28.0));
            let response = ui.interact(cell, ui.id().with(("palette_view", place, list)), Sense::click());
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("palette_view_toggle", list)), cell));
            let on = palette.list == list;
            if on { ui.painter().rect_filled(cell, 6, fullapp_theme::color(ui, Role::FormSurface)); }
            let center = pos2(well.left() + if list { 56.0 } else { 20.0 }, well.center().y);
            ui.painter().text(center, Align2::CENTER_CENTER, glyph.to_string(), lucide(16.0), if on || response.hovered() { fullapp_theme::color(ui, Role::BuildLeftRowSelectedText) } else { fullapp_theme::color(ui, Role::FormTextMuted) });
            response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, &tip));
            crate::editor::left::tip_at(ui, &response, &tip, pos2(cell.center().x, well.bottom() + 10.0), Align2::CENTER_TOP, 365.0);
            if response.clicked() { palette.select_view(editor.path.as_deref(), list); }
        }
    }
    let foot = if tab == 2 { frame.bottom() - 41.0 } else { frame.bottom() - 1.0 };
    let list = Rect::from_min_max(pos2(left, field.bottom() + 1.0), pos2(frame.right() - 2.0, foot));
    if tab == 2 { use_my_theme(ui, frame, place); }
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(("palette_list", place, tab)).max_rect(list).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(list.expand2(vec2(MARGIN, 0.0)).intersect(ui.clip_rect()));
    let width = right - left;
    let style = child.style_mut();
    style.spacing.scroll = egui::style::ScrollStyle { bar_width: 4.0, floating_allocated_width: 0.0, bar_inner_margin: 2.0, bar_outer_margin: 0.0, ..egui::style::ScrollStyle::floating() };
    style.spacing.item_spacing = vec2(0.0, 0.0);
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

fn search(ui: &mut Ui, rect: Rect, text: &mut String, hint: &str, id: egui::Id) -> egui::Response {
    let focused = ui.memory(|m| m.has_focus(id));
    let lit = focused;
    ui.painter().rect(rect, 8, fullapp_theme::color(ui, Role::FormSurface), Stroke::new(1.0, if lit { fullapp_theme::color(ui, Role::BuildLeftSearchFocus) } else { fullapp_theme::color(ui, Role::BuildLeftSearchEdge) }), StrokeKind::Inside);
    ui.painter().text(pos2(rect.left() + 16.0, rect.center().y), Align2::CENTER_CENTER, fullapp_ui::control::icon::SEARCH.to_string(), lucide(14.0), fullapp_theme::color(ui, Role::FormTextMuted));
    let clear = !text.is_empty();
    let text_rect = Rect::from_min_max(pos2(rect.left() + 31.0, rect.top() + 1.0), pos2(rect.right() - if clear { 34.0 } else { 8.0 }, rect.bottom() - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let font = inter(13.0);
    let edit = egui::TextEdit::singleline(text).id(id).frame(false).font(font.clone()).text_color(fullapp_theme::color(ui, Role::BuildLeftRowSelectedText))
        .hint_text(egui::RichText::new(hint).font(font).color(fullapp_theme::color(ui, Role::FormTextMuted))).margin(egui::Margin::ZERO)
        .vertical_align(egui::Align::Center).desired_width(text_rect.width());
    let response = child.add_sized(text_rect.size(), edit);
    if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) { response.request_focus(); }
    let autofocus = egui::Id::new(("search_autofocus", "Search widget..."));
    if ui.ctx().data_mut(|d| d.get_temp::<bool>(autofocus)).unwrap_or(false) {
        if response.has_focus() { ui.ctx().data_mut(|d| d.remove::<bool>(autofocus)); } else { response.request_focus(); }
    }
    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("search_box_rect", hint)), rect));
    if clear {
        let x = Rect::from_center_size(pos2(rect.right() - 20.0, rect.center().y), vec2(20.0, 20.0));
        let hit = ui.interact(x, id.with("clear"), Sense::click());
        ui.painter().text(x.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::X.to_string(), lucide(13.0), if hit.hovered() { fullapp_theme::color(ui, Role::BuildLeftRowSelectedText) } else { fullapp_theme::color(ui, Role::FormTextMuted) });
        if hit.clicked() {
            text.clear();
            ui.memory_mut(|m| m.request_focus(id));
        }
    }
    response
}

fn section_title(ui: &mut Ui, salt: impl std::hash::Hash, name: &str, default_open: bool) -> bool {
    let id = egui::Id::new(("palette_section", salt, name));
    let mut open = ui.ctx().data_mut(|d| d.get_temp::<bool>(id)).unwrap_or(default_open);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), SECTION_ROW), Sense::click());
    let cap = rect.top() + SECTION_CAP;
    let shown = ff(name);
    ui.painter().add(egui::Shape::galley(pos2(rect.left() + 4.0, cap - 7.5), section_galley(ui, &shown), fullapp_theme::color(ui, Role::FormTextMuted)));
    let chevron = if open { fullapp_ui::control::icon::CHEVRON_DOWN } else { fullapp_ui::control::icon::CHEVRON_RIGHT };
    ui.painter().text(pos2(rect.right() - 11.0, cap), Align2::CENTER_CENTER, chevron.to_string(), lucide(14.0), fullapp_theme::color(ui, Role::FormTextMuted));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &shown));
    if response.clicked() { open = !open; ui.ctx().data_mut(|d| d.insert_temp(id, open)); }
    open
}

fn section_galley(ui: &Ui, name: &str) -> std::sync::Arc<egui::Galley> {
    let job = egui::text::LayoutJob::single_section(name.to_uppercase(), egui::TextFormat {
        font_id: inter(12.5), color: fullapp_theme::color(ui, Role::FormTextMuted), extra_letter_spacing: 0.5, ..Default::default() });
    ui.painter().layout_job(job)
}

fn name_job(label: &str, query: &str, size: f32, width: Option<f32>, ellipsis: bool, [ink, bright]: [Color32; 2]) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let q = query.trim().to_lowercase();
    let lower = label.to_lowercase();
    let hit = if q.is_empty() { None } else { lower.find(&q).filter(|_| lower.len() == label.len()) };
    let plain = egui::TextFormat { font_id: inter(size), color: ink, ..Default::default() };
    let strong = egui::TextFormat { font_id: semibold(size), color: bright, ..Default::default() };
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

fn best(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    match (a, b) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Hit { Widget(Kind), Page(&'static str, &'static str, &'static str) }

const PAGE_TILES: [(&str, &str, &str); 4] = [("AppBar", "AppBar", "AppBar"), ("FloatingActionButton", "FAB", "FloatingActionButton"),
    ("Drawer", "Drawer", "Drawer"), ("End Drawer", "EndDrawer", "EndDrawer")];

impl Hit {
    fn label(self, place: Place) -> &'static str {
        match self { Hit::Widget(kind) => palette_label(kind), Hit::Page(_, short, long) => if place == Place::Popover { long } else { short } }
    }
    fn score(self, query: &str) -> Option<f64> {
        match self {
            Hit::Widget(kind) => best(palette_score(palette_label(kind), query), palette_score(&ff(palette_label(kind)), query)),
            Hit::Page(_, short, long) => [palette_score(short, query), palette_score(long, query), palette_score(&ff(short), query), palette_score(&ff(long), query)].into_iter().fold(None, best),

        }
    }
}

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
    if !query.is_empty() { request_footer(ui, width, if place == Place::Popover { 42.0 } else { 70.0 }); }
    else { ui.add_space(56.0); }
}

fn hits_block(palette: &mut PaletteState, editor: &mut Editor, ui: &mut Ui, section: &str, hits: &[Hit], width: f32, place: Place, query: &str) {
    if palette.list && place != Place::Popover {
        ui.add_space(LIST_HEAD);
        for hit in hits { row(editor, ui, section, *hit, width, place, query); }
        ui.add_space(LIST_FOOT);
        return;
    }
    let columns = palette_columns(width);
    let popover = place == Place::Popover;
    let (gap, width) = if popover { (POPOVER_GAP, width - 1.0) } else { (GRID_GAP, width) };
    let tile_w = (width - gap * (columns - 1) as f32) / columns as f32;
    let tile_h = if popover { POPOVER_TILE } else { tile_w / PALETTE_TILE_ASPECT };
    if popover { ui.add_space(POPOVER_HEAD); }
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

fn tile(editor: &mut Editor, ui: &mut Ui, section: &str, rect: Rect, hit: Hit, place: Place, query: &str) {
    let response = ui.interact(rect, ui.id().with(("palette_tile", section, hit_key(hit))), Sense::click_and_drag());
    let pointer = ui.input(|i| i.pointer.latest_pos());
    let refused_at = ui.ctx().data(|d| d.get_temp::<egui::Pos2>(egui::Id::new(REFUSED_AT)));
    let still = refused_at.is_some() && refused_at == pointer;
    if refused_at.is_some() && !still { ui.ctx().data_mut(|d| d.remove::<egui::Pos2>(egui::Id::new(REFUSED_AT))); }
    let hovered = response.hovered() && !ui.input(|i| i.pointer.any_down()) && !still;
    ui.painter().rect(rect, 8, if hovered { fullapp_theme::color(ui, Role::BuildLeftTileHover) } else { fullapp_theme::color(ui, Role::FormSurface) }, Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildLeftTileEdge)), StrokeKind::Inside);
    let ink = if hovered { fullapp_theme::color(ui, Role::BuildLeftRowSelectedText) } else { fullapp_theme::color(ui, Role::FormTextMuted) };
    let (glyph_y, glyph_size, name_y, name_size) = if place == Place::Popover { (23.0, 18.0, 47.0, 12.0) } else { (31.0, 26.0, 57.0, 12.5) };
    if let Some(icon) = hit_icon(hit) { icon.paint(ui.painter(), pos2(rect.center().x, rect.top() + glyph_y), glyph_size, ink); }
    let label = ff(hit.label(place));
    let ellipsis = !matches!(hit, Hit::Page(..)) || place != Place::Popover;
    let marked = if matches!(hit, Hit::Page(..)) || place == Place::Popover { "" } else { query };
    let mut job = name_job(&label, marked, name_size, ellipsis.then_some(rect.width() - 4.0), ellipsis, fullapp_theme::colors(ui, [Role::FormTextMuted, Role::BuildLeftRowSelectedText]));
    if hovered { for s in &mut job.sections { s.format.color = fullapp_theme::color(ui, Role::BuildLeftRowSelectedText); } }
    let galley = ui.painter().layout_job(job);
    let at = pos2((rect.center().x - galley.size().x / 2.0).max(rect.left() + 1.0), rect.top() + name_y - galley.size().y / 2.0);
    ui.painter().with_clip_rect(rect.shrink(1.0).intersect(ui.clip_rect())).galley(at, galley, ink);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
    activate(editor, ui, &response, hit);
}

fn row(editor: &mut Editor, ui: &mut Ui, section: &str, hit: Hit, width: f32, place: Place, query: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, LIST_ROW), Sense::hover());
    let response = ui.interact(rect, ui.id().with(("palette_row", section, hit_key(hit))), Sense::click_and_drag());
    let hovered = response.hovered() && !ui.input(|i| i.pointer.any_down());
    if hovered { ui.painter().rect_filled(rect, 6, fullapp_theme::color(ui, Role::BuildLeftTileHover)); }
    let ink = if hovered { fullapp_theme::color(ui, Role::BuildLeftRowSelectedText) } else { fullapp_theme::color(ui, Role::FormTextMuted) };
    if let Some(icon) = hit_icon(hit) { icon.paint(ui.painter(), pos2(rect.left() + 17.0, rect.center().y), 16.0, ink); }
    let label = ff(hit.label(place));
    let mut job = name_job(&label, if matches!(hit, Hit::Page(..)) { "" } else { query }, 13.0, None, true, fullapp_theme::colors(ui, [Role::FormTextMuted, Role::BuildLeftRowSelectedText]));
    if hovered { for s in &mut job.sections { s.format.color = fullapp_theme::color(ui, Role::BuildLeftRowSelectedText); } }
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(pos2(rect.left() + 32.0, rect.center().y - galley.size().y / 2.0), galley, ink);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
    activate(editor, ui, &response, hit);
}

fn hit_key(hit: Hit) -> String {
    match hit { Hit::Widget(kind) => format!("{kind:?}"), Hit::Page(key, _, _) => key.to_string() }
}

const REFUSED_AT: &str = "palette_refused_at";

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
            if editor.selected.is_some() {
                editor.collapsed.remove(&target);
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("palette_added"), true));
            } else if let Some(at) = ui.input(|i| i.pointer.latest_pos()) {
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(REFUSED_AT), at));
            }
        }
        Hit::Page(key, _, _) => {
            if let Some(refused) = crate::editor::left::page_elements::add(editor, key) {
                fullapp_ui::control::show_toast_kind(ui.ctx(), &refused, true);
            } else {
                crate::editor::left::page_elements::select(editor, ui.ctx(), key);
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("palette_added"), true));
            }
        }
    }
}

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
            ui.painter().rect(rect, 8, if response.hovered() { fullapp_theme::color(ui, Role::BuildLeftTileHover) } else { fullapp_theme::color(ui, Role::FormSurface) }, Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildLeftTileEdge)), StrokeKind::Inside);
            let preview = Rect::from_center_size(pos2(rect.center().x, rect.top() + 46.0), vec2(70.0, 46.0));
            crate::marketplace::draw_preview(ui.painter(), preview, item, &editor.project.theme, editor.time);
            let mut job = name_job(&item.name, "", 12.5, Some(rect.width() - 2.0), false, fullapp_theme::colors(ui, [Role::FormTextMuted, Role::BuildLeftRowSelectedText]));
            job.wrap.break_anywhere = true;
            let galley = ui.painter().layout_job(job);
            ui.painter().with_clip_rect(rect.shrink(1.0).intersect(ui.clip_rect())).galley(pos2(rect.left() + 1.0, rect.top() + 87.0 - galley.size().y / 2.0), galley, fullapp_theme::color(ui, Role::FormTextMuted));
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

fn request_footer(ui: &mut Ui, width: f32, gap: f32) {
    ui.add_space(gap);
    let (line, _) = ui.allocate_exact_size(vec2(width, 18.0), Sense::hover());
    ui.painter().text(line.center(), Align2::CENTER_CENTER, t!("build-left-not-seeing-widget"), inter(12.5), fullapp_theme::color(ui, Role::FormTextMuted));
    ui.add_space(30.5);
    let (row, _) = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover());
    let button = Rect::from_center_size(row.center(), vec2(163.0, 36.0));
    let response = ui.interact(button, ui.id().with("palette_request_widget"), Sense::click());
    let on_accent = fullapp_theme::color(ui, Role::AccentText);
    ui.painter().rect_filled(button, 8, fullapp_theme::color(ui, if response.hovered() { Role::FormAccentHover } else { Role::Accent }));
    let request = t!("build-left-request-widget");
    let label = ui.painter().layout_no_wrap(request.clone(), semibold(14.0), on_accent);
    let x = button.center().x - (label.size().x + 22.0) / 2.0;
    ui.painter().text(pos2(x + 6.0, button.center().y), Align2::CENTER_CENTER, fullapp_ui::control::icon::PLUS.to_string(), lucide(16.0), on_accent);
    ui.painter().galley(pos2(x + 22.0, button.center().y - label.size().y / 2.0), label, on_accent);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &request));
    if response.clicked() { crate::editor::left::open_request_widget(ui.ctx()); }
    ui.add_space(28.0);
}

fn no_results(ui: &mut Ui, width: f32) {
    let (area, _) = ui.allocate_exact_size(vec2(width, 340.0), Sense::hover());
    let y0 = area.top();
    let art = fullapp_theme::colors(ui, [Role::BuildLeftIllustrationShape, Role::BuildLeftIllustrationAccent, Role::BuildLeftIllustrationLine, Role::BuildLeftIllustrationDots]);
    illustration(ui.painter(), pos2(area.center().x - 89.5, y0 + 97.0), art);
    ui.painter().text(pos2(area.center().x, y0 + 236.0), Align2::CENTER_CENTER, t!("build-left-no-results"), semibold(15.0), fullapp_theme::color(ui, Role::BuildLeftRowSelectedText));
    let mut job = egui::text::LayoutJob::single_section(t!("build-left-no-results-palette"),
        egui::TextFormat { font_id: inter(12.5), color: fullapp_theme::color(ui, Role::FormTextMuted), line_height: Some(16.5), ..Default::default() });
    job.wrap.max_width = 205.0;
    job.halign = egui::Align::Center;
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(pos2(area.center().x, y0 + 266.0 - 8.25), galley, fullapp_theme::color(ui, Role::FormTextMuted));
    ui.painter().hline(area.left() + 33.0..=area.right() - 33.0, y0 + 320.5, Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildLeftPaletteRule)));
    request_footer(ui, width, 13.0);
}

fn illustration(p: &egui::Painter, o: egui::Pos2, [shape, orange, white, dots]: [Color32; 4]) {
    let at = |x: f32, y: f32| pos2(o.x + x, o.y + y);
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
    for r in 0..6 { for c in 0..4 { p.circle_filled(at(11.0 + c as f32 * 3.5, 50.5 + r as f32 * 4.0), 0.8, dots); } }
}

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
            ui.painter().rect(rect, 8, if response.hovered() { fullapp_theme::color(ui, Role::BuildLeftTileHover) } else { fullapp_theme::color(ui, Role::FormSurface) }, Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildLeftTileEdge)), StrokeKind::Inside);
            Kind::ChildSlot.icon().paint(ui.painter(), rect.left_center() + vec2(18.0, 0.0), 20.0, fullapp_theme::color(ui, Role::FormTextMuted));
            ui.painter().text(rect.left_center() + vec2(38.0, 0.0), Align2::LEFT_CENTER, &name, inter(13.0), fullapp_theme::color(ui, Role::BuildLeftRowSelectedText));
            if response.on_hover_text(t!("build-left-add-child-slot")).clicked() {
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
        let previews = crate::core::project_setting::app::COMPONENT_PREVIEW.on(&editor.project);
        for component in &components {
            let (rect, response) = ui.allocate_exact_size(vec2(width, if previews { 316.0 } else { 42.0 }), Sense::click_and_drag());
            ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("component_palette_widget", &component.name)), rect));
            ui.painter().rect(rect, 8, if response.hovered() { fullapp_theme::color(ui, Role::BuildLeftTileHover) } else { fullapp_theme::color(ui, Role::FormSurface) }, Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildLeftTileEdge)), StrokeKind::Inside);
            let name = ui.painter().text(rect.left_top() + vec2(12.0, 14.0), Align2::LEFT_TOP, &component.name, semibold(12.5), fullapp_theme::color(ui, Role::FormTextMuted));
            let info = Rect::from_center_size(pos2(name.right() + 11.0, name.center().y), vec2(14.0, 14.0));
            ui.painter().text(info.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::INFO.to_string(), lucide(12.0), fullapp_theme::color(ui, Role::FormTextMuted));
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
            ui.painter().rect(rect, 8, if response.hovered() { fullapp_theme::color(ui, Role::BuildLeftTileHover) } else { fullapp_theme::color(ui, Role::FormSurface) }, Stroke::new(1.0, fullapp_theme::color(ui, Role::BuildLeftTileEdge)), StrokeKind::Inside);
            Kind::CustomWidget.icon().paint(ui.painter(), rect.left_center() + vec2(18.0, 0.0), 20.0, fullapp_theme::color(ui, Role::FormTextMuted));
            let text = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()).shrink2(vec2(2.0, 0.0)));
            text.text(rect.left_top() + vec2(38.0, 10.0), Align2::LEFT_TOP, &file.name, inter(13.0), fullapp_theme::color(ui, Role::BuildLeftRowSelectedText));
            text.text(rect.left_top() + vec2(38.0, 29.0), Align2::LEFT_TOP, ff("Custom Widget"), inter(11.0), fullapp_theme::color(ui, Role::FormTextMuted));
            response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &file.name));
            if response.drag_started() { egui::DragAndDrop::set_payload(ui.ctx(), DragItem::CustomWidget(file.name.clone())); }
            let edit = Rect::from_center_size(pos2(line.right() - 16.0, line.center().y), vec2(32.0, 30.0));
            let edit_response = ui.interact(edit, ui.id().with(("custom_palette_edit", &file.name)), Sense::click());
            ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("custom_palette_edit", &file.name)), edit));
            if edit_response.hovered() { ui.painter().rect_filled(edit, 6, fullapp_theme::color(ui, Role::FormHover)); }
            crate::render::widget_icons::WidgetIcon::new("flutterflow-icons", '\u{e91e}').paint(ui.painter(), edit.center(), 16.0, fullapp_theme::color(ui, Role::FormTextMuted));
            if edit_response.on_hover_text(t!("build-left-edit-custom-widget")).clicked() { crate::editor::code::custom::edit_widget(schema, editor, &file.name); }
            ui.add_space(GRID_GAP);
        }
    }
}

fn theme_widgets(palette: &mut PaletteState, editor: &mut Editor, ui: &mut Ui) {
    let query = palette.query.trim().to_lowercase();
    let styles: Vec<_> = editor.project.theme.widgets.iter().filter(|s| s.name.to_lowercase().contains(&query)).cloned().collect();
    if styles.is_empty() { return; }
    ui.add_space(LIST_TOP_PAD);
    let width = ui.available_width();
    for style in styles {
        let (rect, response) = ui.allocate_exact_size(vec2(width, LIST_ROW), Sense::click());
        if response.hovered() { ui.painter().rect_filled(rect, 6, fullapp_theme::color(ui, Role::BuildLeftTileHover)); }
        style.kind.icon().paint(ui.painter(), pos2(rect.left() + 17.0, rect.center().y), 16.0, fullapp_theme::color(ui, Role::FormTextMuted));
        ui.painter().text(pos2(rect.left() + 32.0, rect.center().y), Align2::LEFT_CENTER, &style.name, inter(13.0), if response.hovered() { fullapp_theme::color(ui, Role::BuildLeftRowSelectedText) } else { fullapp_theme::color(ui, Role::FormTextMuted) });
        if response.clicked() {
            editor.add_kind(style.kind, None);
            if let Some(node) = editor.selected_node_mut().as_deref_mut() { crate::editor::theme::widgets::apply(&style, node); }
        }
    }
}

fn use_my_theme(ui: &mut Ui, frame: Rect, place: Place) {
    let y = frame.bottom() - 22.0;
    let use_theme = t!("build-left-use-my-theme");
    let label = ui.painter().text(pos2(frame.left() + 10.0, y), Align2::LEFT_CENTER, &use_theme, inter(14.0), fullapp_theme::color(ui, Role::FormTextMuted));
    let info = Rect::from_center_size(pos2(label.right() + 11.0, y), vec2(16.0, 16.0));
    ui.painter().text(info.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::INFO.to_string(), lucide(14.0), fullapp_theme::color(ui, Role::FormTextMuted));
    let response = ui.interact(info, ui.id().with(("use_my_theme_info", place)), Sense::hover());
    crate::editor::left::tip_at(ui, &response, &t!("build-left-use-my-theme-tip"),
        pos2(info.center().x + 1.0, info.top() - 5.0), Align2::CENTER_BOTTOM, 272.0);
    let id = egui::Id::new("palette_use_my_theme");
    let mut on = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
    let switch = Rect::from_min_size(pos2(frame.right() - 44.0, y - 10.0), vec2(36.0, 20.0));
    let toggle = ui.interact(switch, ui.id().with(("use_my_theme", place)), Sense::click());
    toggle.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, &use_theme));
    if toggle.clicked() { on = !on; ui.ctx().data_mut(|d| d.insert_temp(id, on)); }
    ui.painter().rect_filled(switch, 10.0, fullapp_theme::color(ui, if on { Role::FormAccent } else { Role::BuildLeftSwitchOff }));
    let knob = if on { switch.right() - 10.0 } else { switch.left() + 10.0 };
    ui.painter().circle_filled(pos2(knob, y), 8.0, fullapp_theme::color(ui, Role::Knob));
}

fn reset_templates(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("palette_templates_top"), true));
    crate::editor::left::palette_templates::fold_all(ctx);
}

pub fn shows_templates(editor: &Editor, ctx: &egui::Context) -> bool { tab_of(editor, ctx) == 2 }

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
        ui.painter().add(egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: fullapp_theme::color(ui, Role::Shadow) }.as_shape(frame, 12));
        ui.painter().rect(frame, 12, fullapp_theme::color(ui, Role::FormSurface), Stroke::new(1.0, fullapp_theme::color(ui, Role::FormSwitchOff)), StrokeKind::Inside);
        let title_y = frame.top() + 19.0;
        let grip = Rect::from_center_size(pos2(frame.left() + 15.0, title_y), vec2(16.0, 20.0));
        let drag = ui.interact(Rect::from_min_max(frame.min, pos2(frame.right() - 34.0, frame.top() + 38.0)), egui::Id::new("palette_detached_grip"), Sense::drag());
        if drag.dragged() { ctx.data_mut(|d| d.insert_temp(pos_id, at + drag.drag_delta())); }
        ui.painter().text(grip.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::GRIP_VERTICAL.to_string(), lucide(15.0), fullapp_theme::color(ui, Role::FormTextMuted));
        ui.painter().text(pos2(frame.left() + 32.0, title_y), Align2::LEFT_CENTER, t!("build-left-add-elements"), semibold(14.0), fullapp_theme::color(ui, Role::BuildLeftRowSelectedText));
        let x = Rect::from_center_size(pos2(frame.right() - 20.0, title_y), vec2(24.0, 24.0));
        let response = ui.interact(x, egui::Id::new("palette_detached_close"), Sense::click());
        if response.hovered() { ui.painter().rect_filled(x, 6, fullapp_theme::color(ui, Role::FormHover)); }
        ui.painter().text(x.center(), Align2::CENTER_CENTER, fullapp_ui::control::icon::X.to_string(), lucide(16.0), if response.hovered() { fullapp_theme::color(ui, Role::BuildLeftRowSelectedText) } else { fullapp_theme::color(ui, Role::FormTextMuted) });
        let close_label = t!("close");
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &close_label));
        if response.clicked() { close = true; }
        let left = editor.left;
        if editor.left != LeftTab::Components { editor.left = LeftTab::Palette; }
        body(schema, canvas, left_panel, palette, editor, ui, frame, frame.top() + 43.0, Place::Floating);
        editor.left = left;
    });
    if close { ctx.data_mut(|d| d.insert_temp(id, false)); }
}

pub fn dock(ctx: &egui::Context) { ctx.data_mut(|d| d.insert_temp(egui::Id::new(FLOATING), false)); }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_names_bold_what_the_search_matches() {
        let job = name_job("IconButton", "button", 12.5, None, true, [Color32::GRAY, Color32::WHITE]);
        assert_eq!(job.text, "IconButton");
        assert_eq!(job.sections.len(), 2);
        assert_eq!(job.sections[1].format.color, Color32::WHITE);
        let job = name_job("ToggleIcon", "button", 12.5, None, true, [Color32::GRAY, Color32::WHITE]);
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
