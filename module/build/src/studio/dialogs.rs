use fullapp_theme::{color as hue, Role};
use fullapp_i18n::t;
use crate::render::widget_icons::IconPaint;
use crate::studio::*;
use crate::render::Runtime;
use crate::editor::canvas::screen::{draw_frame, draw_screen, ScreenArgs, DEVICES};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use crate::editor::Editor;
use crate::run::localrun::LocalRun;
use crate::editor::canvas::storyboard::StoryUi;

#[derive(Default)]
pub struct Dialogs {
    pub new_project: Option<NewProjectDialog>,
    pub rename_project: Option<String>,
    pub download_warning: Option<usize>,
    pub logs: bool,
    pub command_open: bool,
    pub command_query: String,
    pub code_open: bool,
    pub code_file: usize,
    pub code_rewrites: Vec<crate::export::codegen::custom_rewrite::Rewritten>,
    pub code_rewrite_undo: bool,
}

pub fn dashboard(app: &mut FlowApp, ctx: &egui::Context) {
    crate::dashboard::show(app, ctx);
}

pub(crate) fn thumbnail(painter: &egui::Painter, area: Rect, p: &Project, time: f64) {
    let Some(page) = p.page(p.initial_page).or(p.pages.first()) else { return };
    let dev = &DEVICES[0];
    let s = (area.height() - 20.0) / dev.h;
    let center = pos2(area.center().x, area.center().y + 4.0);
    let screen = draw_frame(painter, center, vec2(dev.w, dev.h) * s, dev, s);
    let rt = Runtime::from_project(p);
    let args = ScreenArgs {
        chrome: None,
        project: p,
        root: &page.root,
        page: Some(page),
        rt: &rt,
        dark: false,
        preview: true,
        viewport: vec2(dev.w, dev.h),
        time,
        anim_t0: -100.0,
        s,
        scroll: 0.0,
        can_go_back: false,
        device: dev,
    };
    draw_screen(painter, screen, &args);
}

pub fn new_project(app: &mut FlowApp, ctx: &egui::Context) {
    crate::studio::look::over(ctx, || new_project_now(app, ctx));
}

fn new_project_now(app: &mut FlowApp, ctx: &egui::Context) {
    let Some(d) = app.dialogs.new_project.as_mut() else { return };
    let mut create = false;
    let mut cancel = false;
    egui::Modal::new(egui::Id::new("newproj")).show(ctx, |ui| {
        ui.set_width(560.0);
        ui.label(RichText::new(t!("build-studio-create-a-new-project")).size(15.0).strong());
        ui.add_space(10.0);
        ui.label(t!("build-studio-project-name"));
        ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(f32::INFINITY));
        ui.add_space(10.0);
        ui.label(t!("build-studio-start-from"));
        ui.horizontal(|ui| {
            for (i, t) in PROJECT_TEMPLATES.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(vec2(126.0, 96.0), Sense::click());
                let on = d.template == i;
                ui.painter().rect(r, CornerRadius::same(10), if on { hue(ui, Role::BuildStudioSelectedFill) } else { hue(ui, Role::SurfaceRaised) }, Stroke::new(if on { 2.0 } else { 1.0 }, if on { hue(ui, Role::AccentHover) } else { hue(ui, Role::Line) }), StrokeKind::Inside);
                let glyph = ["＋", "✈", "☑", "🛒"][i.min(3)];
                ui.painter().text(r.center() - vec2(0.0, 12.0), Align2::CENTER_CENTER, glyph, FontId::proportional(18.0), hue(ui, Role::Text));
                ui.painter().text(r.center() + vec2(0.0, 22.0), Align2::CENTER_CENTER, *t, FontId::proportional(12.0), hue(ui, Role::Text));
                if resp.clicked() {
                    d.template = i;
                }
            }
        });
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            if ui.add(egui::Button::new(RichText::new(t!("build-studio-create")).color(hue(ui, Role::AccentText))).fill(hue(ui, Role::Accent)).min_size(vec2(90.0, 32.0))).clicked() {
                create = true;
            }
            if ui.button(t!("cancel")).clicked() {
                cancel = true;
            }
        });
    });
    if create {
        let name = if d.name.trim().is_empty() { "My App".to_string() } else { d.name.trim().to_string() };
        let p = project_from_template(PROJECT_TEMPLATES[d.template], &name);
        let path = projects_dir().join(format!("{}-{}.json", package_for(&name), (app.time * 1000.0) as u64 + app.projects.len() as u64));
        app.dialogs.new_project = None;
        app.open_project(p, Some(path));
        app.save();
    } else if cancel {
        app.dialogs.new_project = None;
    }
}

pub const GALLERY_TAB: &str = "template_gallery_tab";

fn template_gallery(editor: &mut Editor, ctx: &egui::Context) {
    let Some(d) = editor.new_page.as_mut() else { return };
    let tab_id = egui::Id::new(GALLERY_TAB);
    let mut tab = ctx.data(|m| m.get_temp::<usize>(tab_id)).unwrap_or(usize::from(d.component));
    let query_id = egui::Id::new("template_gallery_query");
    let mut query = ctx.data(|m| m.get_temp::<String>(query_id)).unwrap_or_default();
    let chip_id = egui::Id::new("template_gallery_chip");
    let mut chip = ctx.data(|m| m.get_temp::<usize>(chip_id)).unwrap_or(0);
    let desktop_id = egui::Id::new("template_gallery_desktop");
    let mut desktop = ctx.data(|m| m.get_temp::<bool>(desktop_id)).unwrap_or(false);
    let (mut close, mut blank, pick) = (false, false, None::<usize>);
    let mut pick_item: Option<String> = None;
    let insert_id = egui::Id::new("template_gallery_insert");
    let insert_mode = tab == 3 || ctx.data(|m| m.get_temp::<bool>(insert_id).unwrap_or(false));
    ctx.data_mut(|m| m.insert_temp(insert_id, insert_mode));
    let mut insert_kind = None;
    let frame = egui::Frame::new().fill(hue(ctx, Role::SurfacePanel)).stroke(egui::Stroke::new(1.0, hue(ctx, Role::Line))).corner_radius(12).inner_margin(egui::Margin::same(16));
    egui::Modal::new(egui::Id::new("template_gallery")).frame(frame).show(ctx, |ui| {
        ui.set_width((ctx.content_rect().width() - 260.0).clamp(560.0, 1000.0));
        ui.horizontal(|ui| {
            let tabs: Vec<(usize, String)> = if insert_mode { vec![(3, t!("build-studio-insert")), (0, t!("build-studio-new-page-2")), (1, t!("build-studio-new-component")), (2, t!("build-studio-flows"))] } else { vec![(0, t!("build-studio-new-page-2")), (1, t!("build-studio-new-component")), (2, t!("build-studio-flows"))] };
            for (i, label) in tabs {
                let text = RichText::new(label.as_str()).color(if tab == i { hue(ui, Role::Text) } else { hue(ui, Role::TextMuted) }).font(egui::FontId::new(13.0, if tab == i { crate::render::bold_family() } else { egui::FontFamily::Proportional }));
                if ui.add(egui::Button::new(text).selected(tab == i).frame(tab == i)).clicked() && tab != i { tab = i; chip = 0; query.clear(); }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new("✕").size(16.0).color(hue(ui, Role::Text))).frame(false)).clicked() { close = true; }
            });
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let hint = match tab {
                0 => t!("build-studio-create-new-page-or-search"),
                1 => t!("build-studio-create-new-component-or-search"),
                3 => t!("build-studio-search-for-widget"),
                _ => t!("build-studio-search-for-flows"),
            };
            let width = if tab < 2 { ui.available_width() - 360.0 } else { ui.available_width() };
            ui.add_sized([width, 36.0], egui::TextEdit::singleline(&mut query).hint_text(hint).vertical_align(egui::Align::Center));
            if tab < 2 {
                let tip = if tab == 0 { t!("build-studio-generate-a-page-with-flutterflow") } else { t!("build-studio-generate-a-component-with-flutterflow") };
                ui.add_enabled(false, egui::Button::new(t!("build-studio-generate-with-designer")).corner_radius(8).min_size(vec2(186.0, 36.0))).on_disabled_hover_text(tip);
                if ui.add(egui::Button::new(RichText::new(t!("build-studio-create-blank")).color(hue(ui, Role::AccentText))).fill(hue(ui, Role::Accent)).corner_radius(8).min_size(vec2(146.0, 36.0))).clicked() { blank = true; }
            }
        });
        ui.add_space(8.0);
        let sources = crate::marketplace::sources();
        let flows = [t!("build-studio-all"), t!("build-studio-content"), t!("build-studio-e-commerce"), t!("build-studio-list"), t!("build-studio-auth"), t!("build-studio-settings")];
        let flows: Vec<&str> = flows.iter().map(String::as_str).collect();
        let chips: &[&str] = match tab {
            0 | 1 => &sources,
            _ => &flows,
        };
        if tab != 3 { ui.horizontal(|ui| {
            if tab == 0 {
                if ui.selectable_label(!desktop, "📱").on_hover_text(t!("build-studio-mobile")).clicked() { desktop = false; }
                if ui.selectable_label(desktop, "🖥").on_hover_text(t!("build-studio-desktop")).clicked() { desktop = true; }
                ui.add_space(8.0);
            }
            for (i, name) in chips.iter().enumerate() {
                if ui.add(egui::Button::new(*name).selected(chip == i).corner_radius(6).min_size(vec2(0.0, 32.0))).clicked() { chip = i; }
            }
        }); }
        ui.add_space(8.0);
        let runtime = crate::editor::canvas::editor_runtime(&editor.project);
        let height = (ctx.content_rect().height() - 360.0).max(240.0);
        egui::ScrollArea::vertical().max_height(height).min_scrolled_height(height).auto_shrink([false, false]).show(ui, |ui| {
            if tab == 3 {
                let q = query.trim().to_lowercase();
                for category in PALETTE {
                    let kinds: Vec<Kind> = category.kinds.iter().copied().filter(|k| palette_label(*k).to_lowercase().contains(&q)).collect();
                    if kinds.is_empty() { continue; }
                    ui.label(RichText::new(category.name.to_uppercase()).size(11.5).color(hue(ui, Role::TextMuted)));
                    ui.add_space(4.0);
                    let width = 92.0;
                    let columns = ((ui.available_width() + 8.0) / (width + 8.0)).floor().max(1.0) as usize;
                    for row in kinds.chunks(columns) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            for kind in row {
                                let (rect, response) = ui.allocate_exact_size(vec2(width, 84.0), egui::Sense::click());
                                ui.painter().rect(rect, 6, if response.hovered() { hue(ui, Role::SurfaceRaised) } else { hue(ui, Role::BgWindow) }, egui::Stroke::new(1.0, if response.hovered() { hue(ui, Role::Accent) } else { hue(ui, Role::Line) }), egui::StrokeKind::Inside);
                                kind.icon().paint(ui.painter(), rect.center() - vec2(0.0, 10.0), 22.0, hue(ui, Role::TextMuted));
                                ui.painter().text(egui::pos2(rect.center().x, rect.center().y + 18.0), egui::Align2::CENTER_CENTER, palette_label(*kind), egui::FontId::proportional(12.0), hue(ui, Role::TextMuted));
                                if response.clicked() { insert_kind = Some(*kind); }
                            }
                        });
                        ui.add_space(8.0);
                    }
                    ui.add_space(6.0);
                }
                return;
            }
            if tab > 1 { return; }
            let _ = &runtime;
            let kind = if tab == 0 { crate::marketplace::ItemKind::Page } else { crate::marketplace::ItemKind::Component };
            let items = crate::marketplace::find(&crate::marketplace::cached(), kind, chips[chip.min(chips.len() - 1)], &query);
            if items.is_empty() {
                ui.add_space(24.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(if tab == 0 { t!("build-studio-no-page-templates-here-yet") } else { t!("build-studio-no-component-templates-here-yet") }).color(hue(ui, Role::Text)));
                    ui.label(RichText::new(t!("build-studio-import-a-project-you-exported")).color(hue(ui, Role::TextMuted)).size(12.5));
                });
                return;
            }
            let columns = 4usize;
            let width = (ui.available_width() - 12.0 * (columns - 1) as f32) / columns as f32;
            for row in items.chunks(columns) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    for item in row {
                        let (rect, response) = ui.allocate_exact_size(vec2(width, width * 1.45), egui::Sense::click());
                        ui.painter().rect(rect, 8, if response.hovered() { hue(ui, Role::SurfaceRaised) } else { hue(ui, Role::BgWindow) }, egui::Stroke::new(1.0, if response.hovered() { hue(ui, Role::Accent) } else { hue(ui, Role::Line) }), egui::StrokeKind::Inside);
                        ui.painter().text(rect.left_top() + vec2(10.0, 10.0), egui::Align2::LEFT_TOP, &item.name, egui::FontId::new(15.0, crate::render::bold_family()), hue(ui, Role::Text));
                        ui.painter().text(rect.left_top() + vec2(10.0, 30.0), egui::Align2::LEFT_TOP, &item.group, egui::FontId::proportional(11.5), hue(ui, Role::TextMuted));
                        let preview = egui::Rect::from_min_max(rect.min + vec2(10.0, 50.0), rect.max - vec2(10.0, 10.0));
                        crate::marketplace::draw_preview(ui.painter(), preview, item, &editor.project.theme, editor.time);
                        let response = response.on_hover_text(&item.description);
                        if response.clicked() { pick_item = Some(item.id.clone()); }
                    }
                });
                ui.add_space(12.0);
            }
        });
    });
    ctx.data_mut(|m| { m.insert_temp(tab_id, tab); m.insert_temp(query_id, query.clone()); m.insert_temp(chip_id, chip); m.insert_temp(desktop_id, desktop); });
    if let Some(kind) = insert_kind {
        let target = editor.selected.and_then(|id| editor.root().and_then(|r| r.find(id)).filter(|n| n.can_take_child()).map(|n| (n.id, n.children.len())));
        editor.add_kind(kind, target);
        editor.new_page = None;
    }
    let Some(d) = editor.new_page.as_mut() else { ctx.data_mut(|m| { m.remove::<usize>(tab_id); m.remove::<bool>(insert_id); }); return };
    if blank || pick.is_some() || pick_item.is_some() {
        d.templates = false;
        d.component = tab == 1;
        d.template = pick.unwrap_or(0);
        d.item = pick_item.clone();
        if d.name.is_empty() && query.trim().is_empty() {
            if let Some(item) = pick_item.as_deref().and_then(crate::marketplace::by_id) { d.name = item.name.replace(' ', ""); }
        }
        if d.name.is_empty() && !query.trim().is_empty() { d.name = query.trim().to_string(); }
    } else if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        editor.new_page = None;
    }
    if editor.new_page.as_ref().is_none_or(|d| !d.templates) {
        ctx.data_mut(|m| { m.remove::<usize>(tab_id); m.remove::<String>(query_id); m.remove::<usize>(chip_id); m.remove::<bool>(insert_id); });
    }
}

pub fn new_page(story: &mut StoryUi, editor: &mut Editor, ctx: &egui::Context) {
    crate::studio::look::over(ctx, || new_page_now(story, editor, ctx));
}

fn new_page_now(story: &mut StoryUi, editor: &mut Editor, ctx: &egui::Context) {
    if editor.new_page.as_ref().is_some_and(|d| d.templates) {
        template_gallery(editor, ctx);
        return;
    }
    let Some(d) = editor.new_page.as_mut() else { return };
    let mut create = false;
    let mut cancel = false;
    let comp = d.component;
    let frame = egui::Frame::new().fill(hue(ctx, Role::SurfacePanel)).stroke(egui::Stroke::new(1.0, hue(ctx, Role::Line))).corner_radius(12).inner_margin(egui::Margin::same(16));
    egui::Modal::new(egui::Id::new("newpage")).frame(frame).show(ctx, |ui| {
        ui.set_width(506.0);
        ui.spacing_mut().item_spacing.y = 10.0;
        ui.label(RichText::new(if comp { t!("build-studio-new-component") } else { t!("build-studio-new-page-2") }).font(egui::FontId::new(13.5, crate::render::bold_family())).color(hue(ui, Role::Text)));
        let r = ui.add_sized([ui.available_width(), 32.0], egui::TextEdit::singleline(&mut d.name).id(egui::Id::new("new_document_name"))
            .hint_text(if comp { t!("build-studio-component-name-required") } else { t!("build-studio-page-name-required") }).vertical_align(egui::Align::Center));
        if ui.memory(|m| m.focused().is_none()) { r.request_focus(); }
        ui.add_sized([ui.available_width(), 52.0], egui::TextEdit::multiline(&mut d.description).desired_rows(2)
            .hint_text(if comp { t!("build-studio-component-description-optional") } else { t!("build-studio-page-description-optional") }));
        let valid = !d.name.trim().is_empty();
        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && valid {
            create = true;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = if comp { t!("build-studio-create-component") } else { t!("build-studio-create-page") };
            if ui.add_enabled(valid, egui::Button::new(RichText::new(label).color(hue(ui, Role::AccentText)).strong()).fill(hue(ui, Role::Accent)).corner_radius(8).min_size(vec2(0.0, 32.0))).clicked() {
                create = true;
            }
            if ui.add(egui::Button::new(RichText::new(t!("cancel")).strong()).fill(Color32::TRANSPARENT).stroke(egui::Stroke::new(1.0, hue(ui, Role::Line))).corner_radius(8).min_size(vec2(0.0, 32.0))).clicked() {
                cancel = true;
            }
        });
    });
    if create {
        let name = d.name.clone();
        let description = d.description.clone();
        let template = PAGE_TEMPLATES[d.template.min(PAGE_TEMPLATES.len() - 1)];
        let item = d.item.as_deref().and_then(crate::marketplace::by_id);
        editor.new_page = None;
        if let Some(item) = item {
            if comp {
                let name = crate::core::document_names::unique(&editor.project, &name, &format!("Component{}", editor.project.components.len() + 1), false);
                if let Some(id) = crate::marketplace::new_component(&item, editor.project.scope(), &name) {
                    if let Some(c) = editor.project.scope().components.iter_mut().find(|c| c.id == id) { c.root.inspector.description = description; }
                    editor.editing = Editing::Component(id);
                    editor.selected = None;
                }
            } else {
                let name = crate::core::document_names::unique(&editor.project, &name, &format!("Page{}", editor.project.pages.len() + 1), true);
                if let Some(mut page) = item.page(&name) {
                    if !description.trim().is_empty() { page.description = description; }
                    item.bring_components(editor.project.scope());
                    let id = page.id;
                    editor.project.scope().pages.push(page);
                    editor.editing = Editing::Page(id);
                    editor.selected = None;
                    story.fitted = false;
                }
            }
        } else if comp {
            let name = crate::core::document_names::unique(&editor.project, &name, &format!("Component{}", editor.project.components.len() + 1), false);
            let mut root = Node::new(Kind::Container).with(|p| {
                p.width_mode = SizeMode::Fixed;
                p.width = 200.0;
                p.height = 100.0;
                *p.radius_mut() = 12.0;
            });
            root.inspector.description = description;
            let c = Component { id: new_id(), name, root };
            let id = c.id;
            editor.project.scope().components.push(c);
            editor.editing = Editing::Component(id);
            editor.selected = None;
        } else {
            editor.add_page(&name, template);
            if let Some(pg) = editor.page_mut() { pg.description = description; }
        }
    } else if cancel || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        editor.new_page = None;
    }
}

pub fn rename_project(dialogs: &mut Dialogs, editor: &mut Editor, ctx: &egui::Context) {
    crate::studio::look::over(ctx, || rename_project_now(dialogs, editor, ctx));
}

fn rename_project_now(dialogs: &mut Dialogs, editor: &mut Editor, ctx: &egui::Context) {
    let Some(name) = dialogs.rename_project.as_mut() else { return };
    let mut done = None;
    egui::Modal::new(egui::Id::new("rename")).show(ctx, |ui| {
        ui.set_width(360.0);
        ui.label(RichText::new(t!("build-studio-rename-project-2")).size(15.0).strong());
        ui.text_edit_singleline(name);
        ui.horizontal(|ui| {
            if ui.button(t!("save")).clicked() {
                done = Some(true);
            }
            if ui.button(t!("cancel")).clicked() {
                done = Some(false);
            }
        });
    });
    match done {
        Some(true) => {
            editor.project.scope().name = dialogs.rename_project.take().unwrap_or_default();
        }
        Some(false) => dialogs.rename_project = None,
        None => {}
    }
}

pub fn logs(local: &mut LocalRun, dialogs: &mut Dialogs, ctx: &egui::Context) {
    crate::studio::look::over(ctx, || logs_now(local, dialogs, ctx));
}

fn logs_now(local: &mut LocalRun, dialogs: &mut Dialogs, ctx: &egui::Context) {
    if !dialogs.logs {
        return;
    }
    let mut open = true;
    egui::Window::new(t!("build-studio-logs")).id(egui::Id::new("Logs")).open(&mut open).default_pos([380.0, 480.0]).default_size(vec2(720.0, 340.0)).resizable(true).show(ctx, |ui| {
        ui.add(egui::TextEdit::singleline(&mut local.log_filter).hint_text(t!("build-studio-filter-logs")).desired_width(f32::INFINITY));
        let q = local.log_filter.to_lowercase();
        let lines: Vec<String> = local.sessions.iter()
            .flat_map(|s| s.log.lock().map(|l| l.clone()).unwrap_or_default())
            .filter(|l| q.is_empty() || l.to_lowercase().contains(&q))
            .collect();
        ui.separator();
        egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
            if lines.is_empty() {
                ui.label(RichText::new(t!("build-studio-no-local-run-logs-yet")).color(hue(ui, Role::TextMuted)));
            } else {
                for line in lines { ui.monospace(line); }
            }
        });
    });
    dialogs.logs = open;
}
pub fn code_rewrites(app: &mut FlowApp, ctx: &egui::Context) {
    crate::studio::look::over(ctx, || code_rewrites_now(app, ctx));
}

fn code_rewrites_now(app: &mut FlowApp, ctx: &egui::Context) {
    if app.dialogs.code_rewrites.is_empty() || app.view != View::Editor {
        return;
    }
    let (mut keep, mut undo) = (false, false);
    egui::Modal::new(egui::Id::new("code-rewrites")).show(ctx, |ui| {
        ui.set_width(620.0);
        ui.label(RichText::new(t!("build-studio-custom-code-updated-to-the")).size(15.0).strong());
        ui.add_space(6.0);
        let n = app.dialogs.code_rewrites.len();
        ui.label(t!("build-studio-code-rewritten", count = n));
        ui.add_space(8.0);
        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
            for r in &app.dialogs.code_rewrites {
                ui.label(RichText::new(format!("{} ({})", r.name, r.category)).strong());
                for change in &r.changes {
                    ui.label(RichText::new(format!("    {change}")).monospace().color(hue(ui, Role::TextMuted)));
                }
            }
        });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if ui.button(t!("build-studio-keep-the-new-names")).clicked() { keep = true; }
            if app.dialogs.code_rewrite_undo && ui.button(t!("build-studio-undo-restore-the-old-code")).on_hover_text(t!("build-studio-puts-the-custom-code-back")).clicked() { undo = true; }
        });
    });
    if undo { app.do_undo(); }
    if keep || undo { app.dialogs.code_rewrites.clear(); }
}

const KEYWORDS: &[&str] = &[
    "import", "class", "extends", "return", "final", "const", "late", "static", "void", "async", "await", "if", "else", "true", "false", "null", "super", "this", "new", "get", "set", "abstract", "override", "Future", "Widget", "State", "BuildContext", "String", "int", "double", "bool",
];

fn highlight(text: &str, dark: bool) -> egui::text::LayoutJob {
    syntax_highlight(text, true, dark)
}

pub(crate) fn highlight_editable(text: &str) -> egui::text::LayoutJob {
    syntax_highlight(text, false, true)
}

fn syntax_highlight(text: &str, line_numbers: bool, dark: bool) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let font = FontId::monospace(12.5);
    let plain = hue(&dark, Role::BuildStudioCodePlain);
    let kw = hue(&dark, Role::BuildStudioCodeKeyword);
    let string = hue(&dark, Role::BuildStudioCodeString);
    let num = hue(&dark, Role::BuildStudioCodeNumber);
    let comment = hue(&dark, Role::BuildStudioCodeComment);
    let ty = hue(&dark, Role::BuildStudioCodeType);
    for (ln, line) in text.split_inclusive('\n').enumerate() {
        if line_numbers { job.append(&format!("{:>4}  ", ln + 1), 0.0, egui::TextFormat::simple(font.clone(), comment)); }
        if line.trim_start().starts_with("//") {
            job.append(line, 0.0, egui::TextFormat::simple(font.clone(), comment));
            continue;
        }
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c == '\'' || c == '"' {
                let q = c;
                let mut j = i + 1;
                while j < chars.len() && chars[j] != q {
                    if chars[j] == '\\' {
                        j += 1;
                    }
                    j += 1;
                }
                let end = (j + 1).min(chars.len());
                job.append(&chars[i..end].iter().collect::<String>(), 0.0, egui::TextFormat::simple(font.clone(), string));
                i = end;
            } else if c.is_alphabetic() || c == '_' {
                let mut j = i;
                while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '_') {
                    j += 1;
                }
                let w: String = chars[i..j].iter().collect();
                let col = if KEYWORDS.contains(&w.as_str()) {
                    kw
                } else if w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) {
                    ty
                } else {
                    plain
                };
                job.append(&w, 0.0, egui::TextFormat::simple(font.clone(), col));
                i = j;
            } else if c.is_ascii_digit() {
                let mut j = i;
                while j < chars.len() && (chars[j].is_ascii_hexdigit() || chars[j] == '.' || chars[j] == 'x') {
                    j += 1;
                }
                job.append(&chars[i..j].iter().collect::<String>(), 0.0, egui::TextFormat::simple(font.clone(), num));
                i = j;
            } else {
                job.append(&c.to_string(), 0.0, egui::TextFormat::simple(font.clone(), plain));
                i += 1;
            }
        }
    }
    job
}

pub fn code_view(app: &mut FlowApp, ctx: &egui::Context) {
    crate::studio::look::over(ctx, || code_view_now(app, ctx));
}

fn code_view_now(app: &mut FlowApp, ctx: &egui::Context) {
    if !app.dialogs.code_open {
        return;
    }
    let files = app.generated_files();
    let mut close = false;
    let mut download = false;
    let screen = ctx.content_rect();
    egui::Modal::new(egui::Id::new("code")).frame(egui::Frame::new().fill(hue(ctx, Role::SurfacePanel)).stroke(Stroke::new(1.0, hue(ctx, Role::Line))).corner_radius(12).inner_margin(egui::Margin::same(14))).show(ctx, |ui| {
        ui.set_width((screen.width() - 160.0).min(1200.0));
        ui.set_height((screen.height() - 140.0).min(800.0));
        ui.horizontal(|ui| {
            ui.label(RichText::new(t!("build-studio-code")).size(15.0).strong());
            ui.label(RichText::new(t!("build-studio-flutter-source-generated-from-your")).color(hue(ui, Role::TextMuted)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("✕").clicked() {
                    close = true;
                }
                if ui.add(egui::Button::new(RichText::new(t!("build-studio-download-code-3")).color(hue(ui, Role::AccentText))).fill(hue(ui, Role::Accent))).clicked() {
                    download = true;
                }
                if ui.button(t!("build-studio-copy-file")).clicked() {
                    if let Some(f) = files.get(app.dialogs.code_file) {
                        ui.ctx().copy_text(f.text.clone());
                    }
                }
            });
        });
        ui.separator();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(270.0);
                egui::ScrollArea::vertical().id_salt("files").show(ui, |ui| {
                    for (i, f) in files.iter().enumerate() {
                        if ui.selectable_label(app.dialogs.code_file == i, RichText::new(&f.path).size(12.5)).clicked() {
                            app.dialogs.code_file = i;
                        }
                    }
                });
            });
            ui.separator();
            ui.vertical(|ui| {
                if let Some(f) = files.get(app.dialogs.code_file.min(files.len().saturating_sub(1))) {
                    egui::Frame::new().fill(hue(ui, Role::BuildStudioWell)).corner_radius(8).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                        egui::ScrollArea::both().id_salt("codetext").auto_shrink([false, false]).show(ui, |ui| {
                            ui.add(egui::Label::new(highlight(&f.text, ui.visuals().dark_mode)).extend());
                        });
                    });
                }
            });
        });
    });
    if close {
        app.dialogs.code_open = false;
    }
    if download {
        app.download_code();
    }
}

enum Cmd {
    ViewAllPages,
    BuilderTheme,
    Page(u64),
    Comp(u64),
    Add(Kind),
    Tab(LeftTab),
    Preview,
    Code,
    NewPage,
    Undo,
    Redo,
    Dark,
    Dashboard,
    Download,
    LocalRun,
    Preferences,
}

pub fn command_palette(app: &mut FlowApp, ctx: &egui::Context) {
    crate::studio::look::over(ctx, || command_palette_now(app, ctx));
}

fn command_palette_now(app: &mut FlowApp, ctx: &egui::Context) {
    if !app.dialogs.command_open {
        return;
    }
    let mut items: Vec<(String, Cmd)> = vec![
        (t!("build-studio-view-code-3").into(), Cmd::Code),
        (t!("build-studio-app-settings-ai-skills").into(), Cmd::Tab(LeftTab::Settings)),
        (t!("build-studio-app-settings-app-details").into(), Cmd::Tab(LeftTab::Settings)),
        (t!("build-studio-app-settings-gemini").into(), Cmd::Tab(LeftTab::Settings)),
        (if app.dashboard.light { t!("build-studio-dark-mode").into() } else { t!("build-studio-light-mode").into() }, Cmd::BuilderTheme),
        (t!("build-studio-tabs-custom-code").into(), Cmd::Tab(LeftTab::CustomCode)),
        (t!("build-studio-tabs-theme-settings").into(), Cmd::Tab(LeftTab::Theme)),
        (t!("build-studio-theme-settings-design-tokens").into(), Cmd::Tab(LeftTab::Theme)),
        (t!("build-studio-add-component").into(), Cmd::NewPage),
        (t!("build-studio-add-component-from-figma").into(), Cmd::NewPage),
        (t!("build-studio-add-component-with-designer").into(), Cmd::NewPage),
        (t!("build-studio-add-custom-action").into(), Cmd::Tab(LeftTab::CustomCode)),
        (t!("build-studio-add-custom-code-file").into(), Cmd::Tab(LeftTab::CustomCode)),
        (t!("build-studio-add-custom-function").into(), Cmd::Tab(LeftTab::CustomCode)),
    ];
    let q = app.dialogs.command_query.to_lowercase();
    if !q.is_empty() {
        for p in &app.project.pages {
            items.push((t!("build-studio-go-to-page", name = p.name.as_str()), Cmd::Page(p.id)));
        }
        for c in &app.project.components {
            items.push((t!("build-studio-edit-component", name = c.name.as_str()), Cmd::Comp(c.id)));
        }
        let mut seen = std::collections::HashSet::new();
        for cat in PALETTE {
            for k in cat.kinds {
                if seen.insert(*k) {
                    items.push((t!("build-studio-add-widget", name = k.label()), Cmd::Add(*k)));
                }
            }
        }
        for (t, name) in [
            (LeftTab::Theme, "build-studio-tab-theme-settings"),
            (LeftTab::AppState, "build-studio-tab-app-state"),
            (LeftTab::DataTypes, "build-studio-tab-data-schema"),
            (LeftTab::Backend, "build-studio-tab-firestore-collections"),
            (LeftTab::CloudFunctions, "build-studio-tab-cloud-functions"),
            (LeftTab::CustomCode, "build-studio-tab-custom-code"),
            (LeftTab::ApiCalls, "build-studio-tab-api-calls"),
            (LeftTab::AppEvents, "build-studio-tab-app-events"),
            (LeftTab::AiAgents, "build-studio-tab-ai-agents"),
            (LeftTab::TestPilot, "build-studio-tab-test-pilot"),
            (LeftTab::Design, "build-studio-tab-design"),
            (LeftTab::Screens, "build-studio-tab-screens"),
            (LeftTab::Onboarding, "build-studio-tab-onboarding"),
            (LeftTab::Paywall, "build-studio-tab-paywall"),
            (LeftTab::Storyboard, "build-studio-tab-storyboard"),
            (LeftTab::TestMode, "build-studio-tab-test-mode-tab"),
            (LeftTab::Settings, "build-studio-tab-settings-and-integrations"),
            (LeftTab::Palette, "build-studio-tab-widget-palette"),
            (LeftTab::Pages, "build-studio-tab-widget-tree"),
        ] {
            items.push((t!("build-studio-open-tab", name = fullapp_i18n::tr(&crate::LOCALE, name)), Cmd::Tab(t)));
        }
        items.push((t!("build-studio-preview-the-app").into(), Cmd::Preview));
        items.push((t!("build-studio-local-run-flutter-on-your").into(), Cmd::LocalRun));
        items.push((t!("build-studio-view-code-2").into(), Cmd::Code));
        items.push((t!("build-studio-download-code-4").into(), Cmd::Download));
        items.push((t!("build-studio-new-page").into(), Cmd::NewPage));
        items.push((t!("build-studio-view-all-pages").into(), Cmd::ViewAllPages));
        items.push((t!("build-studio-undo").into(), Cmd::Undo));
        items.push((t!("build-studio-redo-2").into(), Cmd::Redo));
        items.push((t!("build-studio-toggle-dark-canvas").into(), Cmd::Dark));
        items.push((if app.dashboard.light { t!("build-studio-dark-mode").into() } else { t!("build-studio-light-mode").into() }, Cmd::BuilderTheme));
        items.push((t!("build-studio-back-to-dashboard-2").into(), Cmd::Dashboard));
        items.push((t!("build-studio-preferences"), Cmd::Preferences));
    }
    let filtered: Vec<usize> = items.iter().enumerate().filter(|(_, (t, _))| q.is_empty() || t.to_lowercase().contains(&q)).map(|(i, _)| i).take(15).collect();
    let mut chosen: Option<usize> = None;
    let mut close = false;
    egui::Modal::new(egui::Id::new("cmd")).frame(egui::Frame::new().fill(hue(ctx, Role::SurfacePanel)).stroke(Stroke::new(1.0, hue(ctx, Role::Line))).corner_radius(12).inner_margin(egui::Margin::same(12))).show(ctx, |ui| {
        ui.set_width(520.0);
        let r = ui.add(egui::TextEdit::singleline(&mut app.dialogs.command_query).hint_text(t!("build-studio-search-or-run-a-command-2")).desired_width(f32::INFINITY).font(FontId::proportional(13.5)));
        r.request_focus();
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            chosen = filtered.first().copied();
        }
        ui.separator();
        for i in &filtered {
            let (label, command) = &items[*i];
            let text = match command {
                Cmd::Add(kind) => egui::WidgetText::from(kind.icon().text(label, 13.0, hue(ui, Role::Text))),
                Cmd::Comp(_) => egui::WidgetText::from(crate::render::widget_icons::COMPONENT.text(label, 13.0, hue(ui, Role::Text))),
                _ => egui::WidgetText::from(label.as_str()),
            };
            if ui.selectable_label(false, text).clicked() {
                chosen = Some(*i);
            }
        }
        if filtered.is_empty() {
            ui.label(RichText::new(t!("build-studio-no-matches")).color(hue(ui, Role::TextMuted)));
        }
        ui.add_space(4.0);
        ui.label(RichText::new(t!("build-studio-tab-or-to-navigate-enter")).size(11.0).color(hue(ui, Role::TextMuted)));
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            close = true;
        }
    });
    if let Some(i) = chosen {
        app.dialogs.command_open = false;
        match &items[i].1 {
            Cmd::Page(id) => {
                app.editing = Editing::Page(*id);
                app.selected = None;
            }
            Cmd::Comp(id) => {
                app.editing = Editing::Component(*id);
                app.selected = None;
            }
            Cmd::Add(k) => app.add_kind(*k, None),
            Cmd::Tab(t) => app.left = *t,
            Cmd::Preview => app.start_preview(),
            Cmd::LocalRun => app.local.panel = true,
            Cmd::Code => app.dialogs.code_open = true,
            Cmd::Download => app.download_code(),
            Cmd::NewPage => app.new_page = Some(NewPageDialog { name: String::new(), template: 0, component: false, description: String::new(), templates: true, item: None }),
            Cmd::ViewAllPages => { app.left = LeftTab::Pages; crate::editor::canvas::page_overview::open(&mut app.page_overview, ctx, false) },
            Cmd::Undo => app.do_undo(),
            Cmd::Redo => app.do_redo(),
            Cmd::Dark => app.canvas.dark = !app.canvas.dark,
            Cmd::BuilderTheme => app.dashboard.light = !app.dashboard.light,
            Cmd::Preferences => app.open_preferences = true,
            Cmd::Dashboard => {
                app.save();
                app.reload_projects();
                app.view = View::Dashboard;
            }
        }
    } else if close {
        app.dialogs.command_open = false;
    }
}

pub fn _unused(_: &mut Ui) {}


pub fn download_warning(app: &mut FlowApp, ctx: &egui::Context) {
    crate::studio::look::over(ctx, || download_warning_now(app, ctx));
}

fn download_warning_now(app: &mut FlowApp, ctx: &egui::Context) {
    let Some(errors) = app.dialogs.download_warning else { return };
    let mut answer = None;
    egui::Modal::new(egui::Id::new("download-code-warning")).show(ctx, |ui| {
        ui.set_width(400.0);
        ui.label(egui::RichText::new(t!("build-studio-download-code-question")).strong().size(15.0).color(hue(ui, Role::Text)));
        ui.add_space(8.0);
        ui.add(egui::Label::new(egui::RichText::new(t!("build-studio-download-errors", count = errors)).color(hue(ui, Role::TextMuted)).size(13.0)).wrap());
        ui.add_space(14.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(egui::RichText::new(t!("build-studio-download-anyway")).color(hue(ui, Role::AccentText))).fill(hue(ui, Role::Accent))).clicked() { answer = Some(true); }
            if ui.button(t!("cancel")).clicked() { answer = Some(false); }
        });
    });
    if ui_escape(ctx) { answer = Some(false); }
    if let Some(go) = answer {
        app.dialogs.download_warning = None;
        if go { app.download_code_now(); }
    }
}

fn ui_escape(ctx: &egui::Context) -> bool { ctx.input(|i| i.key_pressed(egui::Key::Escape)) }

#[cfg(test)]
mod syntax_tests {
    #[test]
    fn editable_highlighting_preserves_exact_source_and_unicode() {
        for source in ["", "void action() {}", "// café 🐈\nreturn 'été';\n", "\n\n", "const value = 1;\r\n"] {
            let job = super::highlight_editable(source);
            assert_eq!(job.text, source);
            for section in job.sections { assert!(source.get(section.byte_range).is_some()); }
        }
    }
}
