use crate::studio::{Editing, LeftTab};
use crate::core::diagnostics::{Diagnostic, Place, Severity};
use egui::{pos2, vec2, Align2, Color32, FontFamily, FontId, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui};
use crate::editor::Editor;
use crate::editor::data::schema::SchemaUi;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

const WRENCH: char = '\u{e1b1}';
const CHECK: char = '\u{e06c}';
const SETTINGS_2: char = '\u{e245}';
const CIRCLE_CHECK: char = '\u{e226}';
const CIRCLE_ALERT: char = '\u{e077}';
const TRIANGLE_ALERT: char = '\u{e193}';
const LIGHTBULB: char = '\u{e1c2}';
const X: char = '\u{e1b2}';
const CHEVRON_RIGHT: char = '\u{e06f}';

fn lucide(size: f32) -> FontId { FontId::new(size, FontFamily::Name("lucide-light".into())) }
fn regular(size: f32) -> FontId { fullapp_ui::control::regular(size) }
fn semibold(size: f32) -> FontId { fullapp_ui::control::semibold(size) }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Open {
    #[default]
    None,
    Issues { errors: bool },
    Suggestions,
}

fn open_id() -> Id { Id::new("bottom-bar-open") }
fn menu_id() -> Id { Id::new("bottom-bar-environment-menu") }
fn scroll_id() -> Id { Id::new("bottom-bar-issues-scroll") }

pub fn open(ctx: &egui::Context) -> Open { ctx.data(|d| d.get_temp::<Open>(open_id()).unwrap_or_default()) }
pub fn set_open(ctx: &egui::Context, o: Open) {
    ctx.data_mut(|d| { d.insert_temp(open_id(), o); d.remove::<f32>(scroll_id()); });
}

pub fn chip(ui: &mut Ui, id: Id, glyph: char, glyph_color: Color32, label: &str, colour: Color32, on: bool) -> Response {
    let font = regular(12.5);
    let w = ui.painter().layout_no_wrap(label.to_string(), font.clone(), colour).size().x;
    let (rect, response) = ui.allocate_exact_size(vec2(8.0 + 14.0 + 6.0 + w + 7.0, 22.0), Sense::click());
    let response = ui.interact(rect, id, Sense::click()).union(response);
    if on { ui.painter().rect_filled(rect, 4, color(ui, Role::BuildEditorChip)); }
    ui.painter().text(pos2(rect.left() + 15.0, rect.center().y), Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), glyph_color);
    ui.painter().text(pos2(rect.left() + 28.0, rect.center().y), Align2::LEFT_CENTER, label, font, colour);
    response
}

pub fn environment(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    crate::editor::tone::region(ui, |ui| environment_body(schema, editor, ui))
}

fn environment_body(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let active = crate::setting::project_setup::environment::page::active(&editor.project);
    let showing = ctx.data(|d| d.get_temp::<bool>(menu_id()).unwrap_or(false));
    let tone = color(ui, if showing { Role::FormText } else { Role::FormTextMuted });
    let button = chip(ui, Id::new("bottom-bar-environment"), WRENCH, tone, &active, tone, showing);
    let button = if showing { button } else { button.on_hover_text(t!("build-editor-switch-environment")) };
    let mut showing = showing;
    if button.clicked() { showing = !showing; }
    if showing {
        let bar_top = ui.max_rect().top();
        let names = crate::setting::project_setup::environment::page::environments(&editor.project);
        let height = 32.0 + 31.0 * names.len() as f32 + 7.0 + 39.0;
        let rect = Rect::from_min_size(pos2(button.rect.left() - 1.0, bar_top - height), vec2(240.0, height));
        let mut choose = None;
        let mut manage = false;
        let area = egui::Area::new(menu_id()).order(egui::Order::Foreground).fixed_pos(rect.min).show(&ctx, |ui| {
            ui.allocate_rect(rect, Sense::click());
            let [ink, muted, surface, edge, hover, menu_rule] = fullapp_theme::colors(ui, [Role::FormText, Role::FormTextMuted, Role::FormSurface, Role::BuildPanelEdge, Role::FormHover, Role::BuildEditorMenuRule]);
            let p = ui.painter();
            p.rect(rect, 8, surface, Stroke::new(1.0, edge), StrokeKind::Inside);
            let mut job = egui::text::LayoutJob::default();
            job.append(&t!("build-editor-environment-heading"), 0.0, egui::TextFormat { font_id: semibold(11.0), color: muted, extra_letter_spacing: 1.0, ..Default::default() });
            let galley = ui.fonts_mut(|f| f.layout_job(job));
            p.galley(pos2(rect.left() + 13.0, rect.top() + 18.5 - galley.size().y / 2.0), galley, muted);
            let rows: Vec<Rect> = (0..names.len()).map(|i| Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 32.0 + 31.0 * i as f32), vec2(230.0, 30.0))).collect();
            let rule = rect.top() + 32.0 + 31.0 * names.len() as f32 + 3.0;
            let manage_row = Rect::from_min_size(pos2(rect.left() + 5.0, rule + 5.0), vec2(230.0, 30.0));
            let hovered: Vec<bool> = rows.iter().chain([&manage_row]).enumerate().map(|(i, r)| ui.interact(*r, menu_id().with(i), Sense::click()).hovered()).collect();
            let any = hovered.iter().any(|h| *h);
            for (i, (name, r)) in names.iter().zip(&rows).enumerate() {
                let current = *name == active;
                if hovered[i] || (!any && current) { ui.painter().rect_filled(*r, 6, hover); }
                ui.painter().text(pos2(r.left() + 8.0, r.center().y), Align2::LEFT_CENTER, name, regular(13.0), ink);
                if current { ui.painter().text(pos2(r.right() - 15.0, r.center().y), Align2::CENTER_CENTER, CHECK.to_string(), lucide(14.0), ink); }
                if ui.interact(*r, menu_id().with(i), Sense::click()).clicked() { choose = Some(name.clone()); }
            }
            ui.painter().hline(rect.x_range().shrink(1.0), rule, Stroke::new(1.0, menu_rule));
            if hovered[names.len()] { ui.painter().rect_filled(manage_row, 6, hover); }
            ui.painter().text(pos2(manage_row.left() + 16.0, manage_row.center().y), Align2::CENTER_CENTER, SETTINGS_2.to_string(), lucide(14.0), ink);
            ui.painter().text(pos2(manage_row.left() + 34.0, manage_row.center().y), Align2::LEFT_CENTER, t!("build-editor-manage-environments"), regular(13.0), ink);
            if ui.interact(manage_row, menu_id().with(names.len()), Sense::click()).clicked() { manage = true; }
        });
        if let Some(name) = choose {
            editor.project.scope().current_env = name;
            showing = false;
        }
        if manage {
            open_settings(schema, editor, "Dev Environments");
            showing = false;
        }
        let outside = ctx.input(|i| i.pointer.any_pressed()) && !area.response.contains_pointer() && !button.contains_pointer();
        if outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) { showing = false; }
    }
    ctx.data_mut(|d| d.insert_temp(menu_id(), showing));
}

pub fn open_settings(schema: &mut SchemaUi, editor: &mut Editor, name: &str) {
    if crate::setting::go_to(schema, name) { editor.left = LeftTab::Settings; }
}

pub fn count(n: usize, singular: &str, plural: &str) -> String {
    if n == 1 { format!("1 {singular}") } else { format!("{n} {plural}") }
}

pub fn issues(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui, diagnostics: &[Diagnostic]) {
    crate::editor::tone::region(ui, |ui| issues_body(schema, editor, ui, diagnostics))
}

fn issues_body(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui, diagnostics: &[Diagnostic]) {
    let ctx = ui.ctx().clone();
    let errors = diagnostics.iter().filter(|d| d.severity == Severity::Error).count();
    let warnings = diagnostics.iter().filter(|d| d.severity == Severity::Warning).count();
    let suggestions = diagnostics.iter().filter(|d| d.severity == Severity::Suggestion).count();
    let mut state = open(&ctx);
    if let Some(level) = ctx.data(|d| d.get_temp::<u8>(Id::new("review_issues_open"))) {
        if state == Open::None { state = Open::Issues { errors: level == 2 }; }
    }
    let issues_open = matches!(state, Open::Issues { .. });
    let [ink, muted, red, green, orange] = fullapp_theme::colors(ui, [Role::FormText, Role::FormTextMuted, Role::BuildEditorError, Role::BuildEditorSuccess, Role::BuildEditorWarning]);
    let anchor;
    if errors == 0 && warnings == 0 {
        let r = chip(ui, Id::new("bottom-bar-no-issues"), CIRCLE_CHECK, green, &t!("build-editor-no-issues"), if issues_open { ink } else { muted }, issues_open);
        if r.clicked() { state = if issues_open { Open::None } else { Open::Issues { errors: true } }; }
        anchor = r.rect;
    } else {
        let on = state == Open::Issues { errors: true };
        let label = count(errors, &t!("build-editor-error"), &t!("build-editor-errors"));
        let color = if errors > 0 { red } else { muted };
        let e = chip(ui, Id::new("bottom-bar-errors"), CIRCLE_ALERT, color, &label, color, on);
        if e.clicked() { state = if on { Open::None } else { Open::Issues { errors: true } }; }
        ui.add_space(2.0);
        let on = state == Open::Issues { errors: false };
        let label = count(warnings, &t!("build-editor-warning"), &t!("build-editor-warnings"));
        let color = if warnings > 0 { orange } else { muted };
        let w = chip(ui, Id::new("bottom-bar-warnings"), TRIANGLE_ALERT, color, &label, if warnings > 0 { color } else if on { ink } else { muted }, on);
        if w.clicked() { state = if on { Open::None } else { Open::Issues { errors: false } }; }
        anchor = e.rect;
    }
    ui.add_space(2.0);
    let on = state == Open::Suggestions;
    let s = chip(ui, Id::new("bottom-bar-suggestions"), LIGHTBULB, if on { ink } else { muted },
        &crate::render::status_rules::issue_label(suggestions, &t!("build-editor-suggestion"), &t!("build-editor-suggestions")), if on { ink } else { muted }, on);
    if s.clicked() { state = if on { Open::None } else { Open::Suggestions }; }
    let bar_top = ui.max_rect().top();
    match state {
        Open::Issues { errors: tab } => {
            let rect = Rect::from_min_max(pos2(anchor.right() - 400.0, bar_top - 401.0), pos2(anchor.right(), bar_top));
            let list: Vec<&Diagnostic> = diagnostics.iter().filter(|d| d.severity == if tab { Severity::Error } else { Severity::Warning }).collect();
            panel(schema, editor, &ctx, rect, &mut state, &t!("build-editor-issues"), Some(errors + warnings), Some((warnings, errors, tab)), &list);
        }
        Open::Suggestions => {
            let rect = Rect::from_min_max(pos2(s.rect.right() - 400.0, bar_top - 421.0), pos2(s.rect.right(), bar_top));
            let list: Vec<&Diagnostic> = diagnostics.iter().filter(|d| d.severity == Severity::Suggestion).collect();
            panel(schema, editor, &ctx, rect, &mut state, &t!("build-editor-suggestions"), Some(suggestions), None, &list);
        }
        Open::None => {}
    }
    if state != open(&ctx) { set_open(&ctx, state); }
    if state == Open::None { ctx.data_mut(|d| d.remove::<u8>(Id::new("review_issues_open"))); }
}

fn panel(schema: &mut SchemaUi, editor: &mut Editor, ctx: &egui::Context, rect: Rect, state: &mut Open, title: &str, count: Option<usize>, tabs: Option<(usize, usize, bool)>, list: &[&Diagnostic]) {
    let mut go = None;
    egui::Area::new(Id::new("bottom-bar-panel")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        let [ink, muted, surface, edge, hover, rule, tab_well, tab_on, red, green, orange] = fullapp_theme::colors(ui, [Role::FormText, Role::FormTextMuted, Role::FormSurface, Role::BuildPanelEdge, Role::FormHover, Role::FormCardLine, Role::BuildEditorTabs, Role::BuildEditorTabOn, Role::BuildEditorError, Role::BuildEditorSuccess, Role::BuildEditorWarning]);
        ui.painter().rect(rect, 10, surface, Stroke::new(1.0, edge), StrokeKind::Inside);
        let x = rect.left() + 17.0;
        let head = rect.top() + 28.0;
        let t = ui.painter().text(pos2(x, head), Align2::LEFT_CENTER, title, semibold(14.0), ink);
        if let Some(n) = count.filter(|n| *n > 0) {
            ui.painter().text(pos2(t.right() + 8.0, head + 1.0), Align2::LEFT_CENTER, n.to_string(), regular(12.0), muted);
        }
        let close = Rect::from_center_size(pos2(rect.right() - 25.0, head), vec2(22.0, 22.0));
        let close_response = ui.interact(close, Id::new("bottom-bar-panel-close"), Sense::click());
        if close_response.hovered() { ui.painter().rect_filled(close, 4, hover); }
        ui.painter().text(close.center(), Align2::CENTER_CENTER, X.to_string(), lucide(14.0), if close_response.hovered() { ink } else { muted });
        if close_response.clicked() { *state = Open::None; }
        let mut top = rect.top() + 52.0;
        if let Some((warnings, errors, tab)) = tabs {
            let strip = Rect::from_min_max(pos2(x, top), pos2(rect.right() - 9.0, top + 32.0));
            ui.painter().rect(strip, 6, tab_well, Stroke::new(1.0, edge), StrokeKind::Inside);
            let inner = strip.shrink(3.0);
            for (i, (name, n)) in [(t!("build-editor-warnings"), warnings), (t!("build-editor-errors"), errors)].into_iter().enumerate() {
                let half = Rect::from_min_size(pos2(inner.left() + inner.width() / 2.0 * i as f32, inner.top()), vec2(inner.width() / 2.0, inner.height()));
                let on = (i == 1) == tab;
                if on { ui.painter().rect(half, 5, tab_on, Stroke::new(1.0, edge), StrokeKind::Inside); }
                let font = if on { semibold(13.0) } else { regular(13.0) };
                let wn = ui.painter().layout_no_wrap(name.to_string(), font.clone(), ink).size().x;
                let wc = ui.painter().layout_no_wrap(n.to_string(), regular(11.5), muted).size().x;
                let left = half.center().x - (wn + 6.0 + wc) / 2.0;
                ui.painter().text(pos2(left, half.center().y), Align2::LEFT_CENTER, &name, font, if on { ink } else { muted });
                ui.painter().text(pos2(left + wn + 6.0, half.center().y + 0.5), Align2::LEFT_CENTER, n.to_string(), regular(11.5), muted);
                if ui.interact(half, Id::new(("bottom-bar-tab", i)), Sense::click()).clicked() { *state = Open::Issues { errors: i == 1 }; }
            }
            top = strip.bottom() + 12.0;
            ui.painter().hline(rect.x_range().shrink(1.0), top, Stroke::new(1.0, rule));
        } else {
            top = rect.top() + 52.0;
            ui.painter().hline(rect.x_range().shrink(1.0), top, Stroke::new(1.0, rule));
        }
        let area = Rect::from_min_max(pos2(rect.left() + 1.0, top + 1.0), pos2(rect.right() - 1.0, rect.bottom() - 1.0));
        if list.is_empty() {
            let (head, sub) = match tabs {
                Some((.., false)) => (t!("build-editor-no-warnings"), t!("build-editor-no-warnings-detail")),
                Some((.., true)) => (t!("build-editor-no-errors"), t!("build-editor-no-errors-detail")),
                None => (t!("build-editor-no-suggestions"), t!("build-editor-no-suggestions-detail")),
            };
            let mid = area.center().y;
            ui.painter().text(pos2(area.center().x, mid - 25.0), Align2::CENTER_CENTER, CIRCLE_CHECK.to_string(), lucide(22.0), green);
            ui.painter().text(pos2(area.center().x, mid + 4.5), Align2::CENTER_CENTER, head, semibold(13.0), ink);
            ui.painter().text(pos2(area.center().x, mid + 26.5), Align2::CENTER_CENTER, sub, regular(12.0), muted);
            return;
        }
        let entries: Vec<_> = list.iter().map(|d| (crate::core::diagnostics::entry(&editor.project, d), d.severity)).collect();
        let wrap = rect.width() - 88.0;
        let galleys: Vec<_> = entries.iter().map(|(e, _)| {
            let mut job = egui::text::LayoutJob::single_section(e.message.clone(), egui::TextFormat { font_id: regular(12.0), color: muted, line_height: Some(17.0), ..Default::default() });
            job.wrap.max_width = wrap;
            ui.fonts_mut(|f| f.layout_job(job))
        }).collect();
        let heights: Vec<f32> = galleys.iter().map(|g| 54.0 + 17.0 * (g.rows.len().max(1) - 1) as f32).collect();
        let total: f32 = heights.iter().sum::<f32>() + 4.0 + 8.0;
        let mut scroll = ctx.data(|d| d.get_temp::<f32>(scroll_id()).unwrap_or(0.0));
        if ui.rect_contains_pointer(area) {
            scroll -= ctx.input(|i| i.smooth_scroll_delta.y);
        }
        scroll = scroll.clamp(0.0, (total - area.height()).max(0.0));
        ctx.data_mut(|d| d.insert_temp(scroll_id(), scroll));
        let painter = ui.painter().with_clip_rect(area);
        let mut y = top + 5.0 - scroll;
        for (i, ((e, severity), galley)) in entries.iter().zip(galleys).enumerate() {
            let row = Rect::from_min_size(pos2(rect.left() + 5.0, y), vec2(rect.width() - 10.0, heights[i] - 1.0));
            y += heights[i];
            if row.bottom() < area.top() || row.top() > area.bottom() { continue; }
            let response = ui.interact(row.intersect(area), Id::new(("bottom-bar-issue", i)), Sense::click());
            if response.hovered() {
                painter.rect_filled(row, 6, hover);
                painter.text(pos2(row.right() - 19.0, row.top() + 16.0), Align2::CENTER_CENTER, CHEVRON_RIGHT.to_string(), lucide(14.0), muted);
            }
            let (glyph, color) = match severity { Severity::Error => (CIRCLE_ALERT, red), Severity::Warning => (TRIANGLE_ALERT, orange), Severity::Suggestion => (LIGHTBULB, muted) };
            painter.text(pos2(row.left() + 19.0, row.top() + 16.0), Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), color);
            painter.text(pos2(row.left() + 35.0, row.top() + 16.5), Align2::LEFT_CENTER, &e.title, semibold(13.0), ink);
            painter.galley(pos2(row.left() + 34.0, row.top() + 30.5), galley, muted);
            if response.clicked() { go = Some(e.place.clone()); }
        }
    });
    if let Some(place) = go {
        match place {
            Place::Settings(name) => open_settings(schema, editor, name),
            Place::Widget(owner, node) => {
                editor.editing = if editor.project.component(owner).is_some() { Editing::Component(owner) } else { Editing::Page(owner) };
                editor.selected = if node == 0 { None } else { Some(node) };
            }
            Place::File(path, line) => { crate::editor::code::file_editor::open_at(schema, editor, &path, line); }
            Place::Nowhere => {}
        }
        *state = Open::None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::FlowApp;
    use crate::gate::audit::ui_test::{click, frame};

    const SIZE: [f32; 2] = [1600.0, 1000.0];

    fn editor(p: crate::core::model::Project, section: &str) -> (egui::Context, FlowApp) {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test(&ctx, p);
        app.no_save = true;
        app.view = crate::studio::View::Editor;
        app.left = LeftTab::Settings;
        app.schema.settings_sel = crate::gate::settings_parity::section_index(section).unwrap();
        (ctx, app)
    }

    fn texts(ctx: &egui::Context, app: &mut FlowApp) -> Vec<String> {
        for _ in 0..3 { frame(ctx, app, SIZE, vec![]); }
        let out = frame(ctx, app, SIZE, vec![]);
        crate::gate::settings_parity::texts(&out.shapes).into_iter().map(|(_, t)| t).collect()
    }

    #[test]
    fn the_environment_menu_lists_dev_environments_and_switches_the_active_one() {
        let mut p = crate::gate::settings_parity::start_project("mytesta");
        crate::core::project_setting::env::MANAGE.set_rows(&mut p, &[vec!["Staging".into()]]);
        p.env_values.push(crate::editor::data::schema::EnvValue { name: "apiBaseUrl".into(), values: vec!["https://prod".into(), String::new(), "https://staging".into()], ..Default::default() });
        let (ctx, mut app) = editor(p, "OneSignal");
        click(&ctx, &mut app, SIZE, "Production");
        let shown = texts(&ctx, &mut app);
        for t in ["ENVIRONMENT", "Staging", "Manage environments"] { assert!(shown.iter().any(|s| s == t), "{t}: {shown:?}"); }
        assert!(!shown.iter().any(|s| s == "Development"), "{shown:?}");
        click(&ctx, &mut app, SIZE, "Staging");
        assert_eq!(app.project.current_env, "Staging");
        assert_eq!(crate::setting::project_setup::environment::page::active(&app.project), "Staging");
        let shown = texts(&ctx, &mut app);
        assert!(!shown.iter().any(|s| s == "ENVIRONMENT"), "the menu closes");
        let file = crate::editor::data::schema::env_file(&app.project).unwrap().text;
        assert!(file.contains("currentEnvironment = 'Staging'") && file.contains("https://staging"), "{file}");
        click(&ctx, &mut app, SIZE, "Staging");
        click(&ctx, &mut app, SIZE, "Manage environments");
        assert_eq!(app.schema.settings_sel, crate::gate::settings_parity::section_index("Dev Environments").unwrap());
        assert!(texts(&ctx, &mut app).iter().any(|s| s == "Configure development environments for your project."));
    }

    #[test]
    fn the_issues_panel_shows_each_tab_and_opens_the_page_of_a_problem() {
        let (ctx, mut app) = editor(crate::gate::settings_parity::start_project("mytesta"), "OneSignal");
        click(&ctx, &mut app, SIZE, "No issues");
        let shown = texts(&ctx, &mut app);
        for t in ["Issues", "Warnings", "Errors", "No errors", "Nothing will stop your app from running."] { assert!(shown.iter().any(|s| s == t), "{t}: {shown:?}"); }
        click(&ctx, &mut app, SIZE, "Warnings");
        let shown = texts(&ctx, &mut app);
        for t in ["No warnings", "Nothing will hurt the user experience."] { assert!(shown.iter().any(|s| s == t), "{t}: {shown:?}"); }
        let mut p = crate::gate::settings_parity::start_project("mytesta");
        p.env_values.push(crate::editor::data::schema::EnvValue { name: "apiBaseUrl".into(), ..Default::default() });
        let (ctx, mut app) = editor(p, "OneSignal");
        let shown = texts(&ctx, &mut app);
        assert!(shown.iter().any(|s| s == "1 Error") && shown.iter().any(|s| s == "0 Warnings"), "{shown:?}");
        click(&ctx, &mut app, SIZE, "1 Error");
        let shown = texts(&ctx, &mut app);
        for t in ["Environment Values Config", "Value apiBaseUrl has no value set in environment Production."] { assert!(shown.iter().any(|s| s == t), "{t}: {shown:?}"); }
        click(&ctx, &mut app, SIZE, "Value apiBaseUrl has no value set in environment Production.");
        assert_eq!(app.schema.settings_sel, crate::gate::settings_parity::section_index("Dev Environments").unwrap());
        assert_eq!(open(&ctx), Open::None);
        assert!(!texts(&ctx, &mut app).iter().any(|s| s == "Environment Values Config"));
    }

    #[test]
    fn counts_say_zero() {
        assert_eq!(count(0, "Warning", "Warnings"), "0 Warnings");
        assert_eq!(count(1, "Error", "Errors"), "1 Error");
        assert_eq!(count(7, "Error", "Errors"), "7 Errors");
    }
}
