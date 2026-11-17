//! Original 7.2.41 browser: grid 0x2541380, aspect 0x2541210,
//! defaults 0x246cd00, bezels 0x1748b24, empty state 0x2541c18.
//! Matching original bytes, pool values and completed Ghidra reads live in
//! evidence/page-overview-deep20261111. Modal shell and thumbnail renderer
//! are egui adapters; thumbnails never run page actions.

use crate::{app::*, render::Runtime, screen::*};
use egui::{vec2, Align, Align2, Color32, FontFamily, FontId, Layout, Rect, RichText, Sense, Stroke, StrokeKind};

#[derive(Default)]
pub struct PageOverview {
    pub open: bool,
    pub query: String,
    pub bezels: bool,
}

// 0x246cd00 / 0x1748b24, object-pool entry +0x117230.
pub const BEZELS_PREFERENCE: &str = "__builder_v2_page_browser_bezels__";
pub const TILE_TITLE_HEIGHT: f32 = 40.0;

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

#[derive(Clone, Copy, Debug)]
pub struct GridMetrics {
    pub columns: usize,
    pub padding: f32,
    pub gap: f32,
    pub tile_width: f32,
    pub tile_height: f32,
}

impl GridMetrics {
    /// 0x2541380: ceil((W - 2P + G) / (T + G)), clamped to 1..12.
    /// The original computes in Double; conversion to f32 is an egui boundary.
    pub fn new(width: f32, docked: bool, bezels: bool, device_aspect: f32) -> Self {
        let target = match (docked, bezels) {
            (true, true) => 170.0,
            (true, false) => 200.0,
            (false, true) => 220.0,
            (false, false) => 260.0,
        };
        let padding = if docked { 12.0 } else { 24.0 };
        let gap = padding;
        let content = f64::from(width) - 2.0 * padding;
        let columns = ((content + gap) / (target + gap)).ceil().clamp(1.0, 12.0) as usize;
        let tile_width = (content - gap * (columns - 1) as f64) / columns as f64;
        // 0x2541210: no bezels -> square; pages with bezels -> device ratio.
        let aspect = if bezels { f64::from(device_aspect) } else { 1.0 };
        Self { columns, padding: padding as f32, gap: gap as f32,
            tile_width: tile_width as f32,
            tile_height: (tile_width / aspect + f64::from(TILE_TITLE_HEIGHT)) as f32 }
    }
}

fn empty_message(query: &str) -> &'static str {
    if query.is_empty() { "No pages yet" } else { "No pages match your search" }
}

pub fn show(app: &mut FlowApp, ctx: &egui::Context) {
    if !app.page_overview.open { return; }
    let size = (ctx.content_rect().size() - vec2(64.0, 64.0)).max(vec2(280.0, 240.0));
    let mut close = false;
    let mut selected = None;
    let response = egui::Modal::new(egui::Id::new("page_overview"))
        .frame(egui::Frame::new().fill(BG).stroke(Stroke::new(1.0, BORDER))
            .corner_radius(10).inner_margin(16))
        .show(ctx, |ui| {
            ui.set_min_size(size - vec2(32.0, 32.0));
            ui.set_max_size(size - vec2(32.0, 32.0));
            crate::workspace::resource_style(ui);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(RichText::new(crate::nav_icons::glyph("arrow_back").to_string())
                    .family(FontFamily::Name("navigation-material".into())).size(20.0)).frame(false))
                    .on_hover_text("Back").clicked() { close = true; }
                ui.label(RichText::new(format!("Pages ({})", app.project.pages.len()))
                    .family(FontFamily::Name("storyboard-bold".into())).size(15.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.checkbox(&mut app.page_overview.bezels, "Device frames");
                    ui.add_sized([ui.available_width().min(300.0), 32.0],
                        egui::TextEdit::singleline(&mut app.page_overview.query)
                            .hint_text("Search pages...").id(egui::Id::new("page_overview_search")));
                });
            });
            ui.add_space(16.0);
            let query = app.page_overview.query.trim().to_lowercase();
            let pages: Vec<_> = app.project.pages.iter()
                .filter(|page| page.name.to_lowercase().contains(&query)).collect();
            let device = &app.current_device();
            let viewport = device_size(device, app.landscape);
            let metrics = GridMetrics::new(ui.available_width(), false,
                app.page_overview.bezels, viewport.x / viewport.y);
            let width = metrics.tile_width;
            let mut runtime = Runtime::from_project(&app.project);
            egui::ScrollArea::vertical().id_salt("page_overview_grid")
                .auto_shrink([false, false]).max_height(ui.available_height()).show(ui, |ui| {
                ui.add_space(metrics.padding);
                if pages.is_empty() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(40.0);
                        ui.label(RichText::new(empty_message(&query)).color(MUTED));
                    });
                }
                ui.spacing_mut().item_spacing = vec2(metrics.gap, metrics.gap);
                for row in pages.chunks(metrics.columns) {
                    ui.horizontal_top(|ui| {
                        ui.add_space(metrics.padding);
                        for page in row {
                            let (_, rect) = ui.allocate_space(vec2(width, metrics.tile_height));
                            let hit = ui.interact(rect, egui::Id::new(("page_overview_card", page.id)), Sense::click());
                            let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
                            painter.rect_filled(rect, 8, PANEL);
                            let title = Rect::from_min_size(rect.min + vec2(8.0, 0.0), vec2(width - 16.0, TILE_TITLE_HEIGHT));
                            painter.with_clip_rect(title.intersect(ui.clip_rect())).text(title.center(),
                                Align2::CENTER_CENTER, &page.name,
                                FontId::new(12.0, FontFamily::Name("storyboard".into())), TEXT);
                            let body = Rect::from_min_size(rect.min + vec2(0.0, TILE_TITLE_HEIGHT),
                                vec2(width, metrics.tile_height - TILE_TITLE_HEIGHT));
                            // Fit the existing project renderer in the recovered tile body.
                            // Exact original screenshot caching/cropping is not reconstructed.
                            let scale = (body.width() / viewport.x).min(body.height() / viewport.y);
                            let screen = Rect::from_center_size(body.center(), viewport * scale);
                            runtime.page_state = page_state_defaults(page);
                            draw_screen(&painter, screen, &ScreenArgs {
                                chrome: Some(ScreenChrome { frame: app.page_overview.bezels, status_bar: app.page_overview.bezels, safe_area: true }),
                                project: &app.project, root: &page.root, page: Some(page), rt: &runtime,
                                dark: app.canvas_dark, preview: false, time: 0.0, anim_t0: 0.0,
                                s: scale, viewport,
                                scroll: 0.0, can_go_back: false, device,
                            });
                            let on = app.editing == Editing::Page(page.id);
                            if on || hit.hovered() {
                                painter.rect_stroke(rect, 8, Stroke::new(1.0,
                                    if on { ACCENT_HI } else { Color32::from_gray(85) }), StrokeKind::Inside);
                            }
                            hit.widget_info(|| egui::WidgetInfo::selected(
                                egui::WidgetType::SelectableLabel, true, on, &page.name));
                            if hit.clicked() { selected = Some(page.id); }
                        }
                    });
                }
                ui.add_space(metrics.padding);
            });
        });
    if let Some(id) = selected {
        app.editing = Editing::Page(id);
        app.selected = None;
        app.canvas_scroll = 0.0;
        close = true;
    }
    if close || response.should_close() { app.page_overview.open = false; }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::Storage;
    use crate::{audit::ui_test::{click, click_at, frame}, model::*};

    #[derive(Default)]
    struct MemoryStorage(std::collections::HashMap<String, String>);
    impl eframe::Storage for MemoryStorage {
        fn get_string(&self, key: &str) -> Option<String> { self.0.get(key).cloned() }
        fn set_string(&mut self, key: &str, value: String) { self.0.insert(key.into(), value); }
        fn flush(&mut self) {}
    }

    #[test]
    fn frames_change_real_grid_geometry_and_persist_across_projects_without_edits() {
        for (size, plain_columns, framed_columns) in [
            ([1100.0, 700.0], 4, 5), ([1600.0, 1000.0], 6, 7),
        ] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            let mut project = Project::blank("Native grid fixture");
            for index in 2..=15 { project.pages.push(Page::new(&format!("Page{index}"))); }
            app.open_project(project.clone(), None);
            app.page_overview.open = true;
            frame(&ctx, &mut app, size, vec![]);
            frame(&ctx, &mut app, size, vec![]);
            let geometry = |app: &FlowApp| -> Vec<Rect> {
                app.project.pages.iter().map(|page| ctx.read_response(
                    egui::Id::new(("page_overview_card", page.id))).unwrap().rect).collect()
            };
            let plain = geometry(&app);
            let row = plain.iter().take_while(|rect| rect.top() == plain[0].top()).count();
            assert_eq!(row, plain_columns);
            assert!((plain[0].height() - plain[0].width() - 40.0).abs() < 0.1);
            assert!((plain[1].left() - plain[0].right() - 24.0).abs() < 0.1);
            click(&ctx, &mut app, size, "Device frames");
            frame(&ctx, &mut app, size, vec![]);
            assert!(app.page_overview.bezels);
            let framed = geometry(&app);
            assert_eq!(framed.iter().take_while(|rect| rect.top() == framed[0].top()).count(), framed_columns);
            assert!(framed[0].height() > plain[0].height());
            assert_eq!(app.project, project);
            assert!(app.preview.is_none());

            let mut storage = MemoryStorage::default();
            eframe::App::save(&mut app, &mut storage);
            assert_eq!(storage.get_string(BEZELS_PREFERENCE).as_deref(), Some("true"));
            let mut restored = PageOverview::default();
            restored.load(&storage);
            assert!(restored.bezels);
            assert!(!restored.open);
            app.open_project(Project::blank("Another project"), None);
            assert!(app.page_overview.bezels);
            assert!(!app.page_overview.open);
            restored.load(&MemoryStorage::default());
            assert!(!restored.bezels);
        }
    }

    #[test]
    fn empty_search_paints_the_original_message_and_clearing_restores_cards() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(Project::blank("Empty state fixture"), None);
        app.page_overview.open = true;
        app.page_overview.query = "MissingPage".into();
        let size = [1100.0, 700.0];
        // Egui first measures/centers a newly opened modal before painting it.
        for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
        let output = frame(&ctx, &mut app, size, vec![]);
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text)
            if text.galley.job.text == "No pages match your search")));
        app.page_overview.query.clear();
        frame(&ctx, &mut app, size, vec![]);
        assert!(ctx.read_response(egui::Id::new(("page_overview_card", app.project.pages[0].id))).is_some());
        app.project.pages.clear();
        let output = frame(&ctx, &mut app, size, vec![]);
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text)
            if text.galley.job.text == "No pages yet")));
    }

    #[test]
    fn explorer_overview_search_select_and_return_preserve_project_data() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = egui::Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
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
            app.command_open = true;
            app.command_query = "View All".into();
            click(&ctx, &mut app, size, "View All Pages");
            assert!(app.page_overview.open);
            click(&ctx, &mut app, size, "Search pages...");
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
            assert!(app.preview.is_none(), "Overview must not execute page-load actions");
            assert_eq!(app.project, project, "Browsing must not change any project data");
        }
    }
}
