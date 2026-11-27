//! The bottom bar's environment menu and its Issues and Suggestions panels, as FlutterFlow Studio 7.2.44 draws them
//! (evidence/settings-parite-20261121/flutterflow/07-barre-du-bas/01-barre).
//!
//! - The environment button opens « ENVIRONMENT »: the environments of Settings › Dev Environments
//!   (crate::setting::project_setup::environment::page::environments), the active one checked, then « Manage environments », which opens that
//!   page. Choosing one makes it the project's active environment (`Project::current_env`), the one the page shows and
//!   the export writes in lib/environment_values.dart.
//! - The issues indicator: « No issues » with a green check, else the warnings and the errors with their counts (the
//!   original shows « Warnings » without its count at zero: FullApp says « 0 Warnings »). A click opens « Issues N »:
//!   tabs Warnings / Errors, each problem its source in bold and its message (crate::core::diagnostics::entry), the empty
//!   states of each tab. A click on a problem opens its place (the settings page of a settings problem, the widget,
//!   the custom code's line) and closes the panel.
use crate::studio::{Editing, LeftTab};
use crate::core::diagnostics::{Diagnostic, Place, Severity};
use egui::{pos2, vec2, Align2, Color32, FontFamily, FontId, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui};
use crate::editor::Editor;
use crate::editor::data::schema::SchemaUi;

pub const TEXT: Color32 = fullapp_ui::control::TEXT;
pub const MUTED: Color32 = fullapp_ui::control::MUTED;
/// Sampled on the original (09-erreur-survol, 02-menu-environnement).
pub const PANEL: Color32 = Color32::from_rgb(0x16, 0x18, 0x1B);
pub const EDGE: Color32 = Color32::from_rgb(0x2E, 0x33, 0x3A);
pub const HOVER: Color32 = Color32::from_rgb(0x23, 0x28, 0x2E);
pub const RULE: Color32 = Color32::from_rgb(0x22, 0x27, 0x2D);
pub const CHIP: Color32 = Color32::from_rgb(0x1E, 0x21, 0x26);
pub const TABS: Color32 = Color32::from_rgb(0x23, 0x28, 0x2E);
pub const TAB_ON: Color32 = Color32::from_rgb(0x16, 0x17, 0x1A);
pub const RED: Color32 = Color32::from_rgb(0xCF, 0x5E, 0x51);
pub const GREEN: Color32 = Color32::from_rgb(0x41, 0x90, 0x86);
pub const ORANGE: Color32 = Color32::from_rgb(0xFB, 0x8C, 0x00);

const WRENCH: char = '\u{e1b1}';
const CHECK: char = '\u{e06c}';
/// Lucide « settings-2 », the original's icon of « Manage environments ».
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

/// Which panel is open over the bar, and its tab.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Open {
    #[default]
    None,
    /// « Issues »: the Warnings tab or the Errors tab.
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

// ------------------------------------------------------------------------------------------------ the bar's buttons

/// A button of the bar: its icon and label, on a chip while its menu or panel is open (`on`).
pub fn chip(ui: &mut Ui, id: Id, glyph: char, glyph_color: Color32, label: &str, color: Color32, on: bool) -> Response {
    let font = regular(12.5);
    let w = ui.painter().layout_no_wrap(label.to_string(), font.clone(), color).size().x;
    let (rect, response) = ui.allocate_exact_size(vec2(8.0 + 14.0 + 6.0 + w + 7.0, 22.0), Sense::click());
    let response = ui.interact(rect, id, Sense::click()).union(response);
    if on { ui.painter().rect_filled(rect, 4, CHIP); }
    ui.painter().text(pos2(rect.left() + 15.0, rect.center().y), Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), glyph_color);
    ui.painter().text(pos2(rect.left() + 28.0, rect.center().y), Align2::LEFT_CENTER, label, font, color);
    response
}

/// The environment button and its menu.
pub fn environment(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let active = crate::setting::project_setup::environment::page::active(&editor.project);
    let showing = ctx.data(|d| d.get_temp::<bool>(menu_id()).unwrap_or(false));
    let button = chip(ui, Id::new("bottom-bar-environment"), WRENCH, if showing { TEXT } else { MUTED }, &active, if showing { TEXT } else { MUTED }, showing);
    let button = if showing { button } else { button.on_hover_text("Switch environment") };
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
            let p = ui.painter();
            p.rect(rect, 8, PANEL, Stroke::new(1.0, EDGE), StrokeKind::Inside);
            let mut job = egui::text::LayoutJob::default();
            job.append("ENVIRONMENT", 0.0, egui::TextFormat { font_id: semibold(11.0), color: MUTED, extra_letter_spacing: 1.0, ..Default::default() });
            let galley = ui.fonts_mut(|f| f.layout_job(job));
            p.galley(pos2(rect.left() + 13.0, rect.top() + 18.5 - galley.size().y / 2.0), galley, MUTED);
            let rows: Vec<Rect> = (0..names.len()).map(|i| Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 32.0 + 31.0 * i as f32), vec2(230.0, 30.0))).collect();
            let rule = rect.top() + 32.0 + 31.0 * names.len() as f32 + 3.0;
            let manage_row = Rect::from_min_size(pos2(rect.left() + 5.0, rule + 5.0), vec2(230.0, 30.0));
            let hovered: Vec<bool> = rows.iter().chain([&manage_row]).enumerate().map(|(i, r)| ui.interact(*r, menu_id().with(i), Sense::click()).hovered()).collect();
            let any = hovered.iter().any(|h| *h);
            for (i, (name, r)) in names.iter().zip(&rows).enumerate() {
                let current = *name == active;
                if hovered[i] || (!any && current) { ui.painter().rect_filled(*r, 6, HOVER); }
                ui.painter().text(pos2(r.left() + 8.0, r.center().y), Align2::LEFT_CENTER, name, regular(13.0), TEXT);
                if current { ui.painter().text(pos2(r.right() - 15.0, r.center().y), Align2::CENTER_CENTER, CHECK.to_string(), lucide(14.0), TEXT); }
                if ui.interact(*r, menu_id().with(i), Sense::click()).clicked() { choose = Some(name.clone()); }
            }
            ui.painter().hline(rect.x_range().shrink(1.0), rule, Stroke::new(1.0, Color32::from_rgb(0x24, 0x26, 0x2D)));
            if hovered[names.len()] { ui.painter().rect_filled(manage_row, 6, HOVER); }
            ui.painter().text(pos2(manage_row.left() + 16.0, manage_row.center().y), Align2::CENTER_CENTER, SETTINGS_2.to_string(), lucide(14.0), TEXT);
            ui.painter().text(pos2(manage_row.left() + 34.0, manage_row.center().y), Align2::LEFT_CENTER, "Manage environments", regular(13.0), TEXT);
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
        // A click elsewhere or Escape closes it, as a menu.
        let outside = ctx.input(|i| i.pointer.any_pressed()) && !area.response.contains_pointer() && !button.contains_pointer();
        if outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) { showing = false; }
    }
    ctx.data_mut(|d| d.insert_temp(menu_id(), showing));
}

/// Opens a settings page (its name as `settings_parity::section_index` reads it).
pub fn open_settings(schema: &mut SchemaUi, editor: &mut Editor, name: &str) {
    if let Some(index) = crate::gate::settings_parity::section_index(name) {
        editor.left = LeftTab::Settings;
        schema.settings_sel = index;
    }
}

/// « 0 Warnings », « 1 Warning », « 7 Errors »: the original shows a bare « Warnings » at zero beside errors, which
/// reads as some warnings.
pub fn count(n: usize, singular: &str, plural: &str) -> String {
    if n == 1 { format!("1 {singular}") } else { format!("{n} {plural}") }
}

/// The issues indicator, the suggestions button and their panels; right to left as the bar lays them out.
pub fn issues(schema: &mut SchemaUi, editor: &mut Editor, ui: &mut Ui, diagnostics: &[Diagnostic]) {
    let ctx = ui.ctx().clone();
    let errors = diagnostics.iter().filter(|d| d.severity == Severity::Error).count();
    let warnings = diagnostics.iter().filter(|d| d.severity == Severity::Warning).count();
    let suggestions = diagnostics.iter().filter(|d| d.severity == Severity::Suggestion).count();
    let mut state = open(&ctx);
    // Review aid (`--issues-open errors|warnings`): the list shown open in a screenshot.
    if let Some(level) = ctx.data(|d| d.get_temp::<u8>(Id::new("review_issues_open"))) {
        if state == Open::None { state = Open::Issues { errors: level == 2 }; }
    }
    let issues_open = matches!(state, Open::Issues { .. });
    let anchor;
    if errors == 0 && warnings == 0 {
        let r = chip(ui, Id::new("bottom-bar-no-issues"), CIRCLE_CHECK, GREEN, "No issues", if issues_open { TEXT } else { MUTED }, issues_open);
        if r.clicked() { state = if issues_open { Open::None } else { Open::Issues { errors: true } }; }
        anchor = r.rect;
    } else {
        let on = state == Open::Issues { errors: true };
        let label = count(errors, "Error", "Errors");
        let color = if errors > 0 { RED } else { MUTED };
        let e = chip(ui, Id::new("bottom-bar-errors"), CIRCLE_ALERT, color, &label, color, on);
        if e.clicked() { state = if on { Open::None } else { Open::Issues { errors: true } }; }
        ui.add_space(2.0);
        let on = state == Open::Issues { errors: false };
        let label = count(warnings, "Warning", "Warnings");
        let color = if warnings > 0 { ORANGE } else { MUTED };
        let w = chip(ui, Id::new("bottom-bar-warnings"), TRIANGLE_ALERT, color, &label, if warnings > 0 { color } else if on { TEXT } else { MUTED }, on);
        if w.clicked() { state = if on { Open::None } else { Open::Issues { errors: false } }; }
        anchor = e.rect;
    }
    ui.add_space(2.0);
    let on = state == Open::Suggestions;
    let s = chip(ui, Id::new("bottom-bar-suggestions"), LIGHTBULB, if on { TEXT } else { MUTED },
        &crate::render::status_rules::issue_label(suggestions, "Suggestion", "Suggestions"), if on { TEXT } else { MUTED }, on);
    if s.clicked() { state = if on { Open::None } else { Open::Suggestions }; }
    let bar_top = ui.max_rect().top();
    match state {
        Open::Issues { errors: tab } => {
            let rect = Rect::from_min_max(pos2(anchor.right() - 400.0, bar_top - 401.0), pos2(anchor.right(), bar_top));
            let list: Vec<&Diagnostic> = diagnostics.iter().filter(|d| d.severity == if tab { Severity::Error } else { Severity::Warning }).collect();
            panel(schema, editor, &ctx, rect, &mut state, "Issues", Some(errors + warnings), Some((warnings, errors, tab)), &list);
        }
        Open::Suggestions => {
            let rect = Rect::from_min_max(pos2(s.rect.right() - 400.0, bar_top - 421.0), pos2(s.rect.right(), bar_top));
            let list: Vec<&Diagnostic> = diagnostics.iter().filter(|d| d.severity == Severity::Suggestion).collect();
            panel(schema, editor, &ctx, rect, &mut state, "Suggestions", Some(suggestions), None, &list);
        }
        Open::None => {}
    }
    if state != open(&ctx) { set_open(&ctx, state); }
    if state == Open::None { ctx.data_mut(|d| d.remove::<u8>(Id::new("review_issues_open"))); }
}

/// The panel: its title and count, the close button, the tabs (Issues), the problems or the empty state.
fn panel(schema: &mut SchemaUi, editor: &mut Editor, ctx: &egui::Context, rect: Rect, state: &mut Open, title: &str, count: Option<usize>, tabs: Option<(usize, usize, bool)>, list: &[&Diagnostic]) {
    let mut go = None;
    egui::Area::new(Id::new("bottom-bar-panel")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 10, PANEL, Stroke::new(1.0, EDGE), StrokeKind::Inside);
        let x = rect.left() + 17.0;
        let head = rect.top() + 28.0;
        let t = ui.painter().text(pos2(x, head), Align2::LEFT_CENTER, title, semibold(14.0), TEXT);
        if let Some(n) = count.filter(|n| *n > 0) {
            ui.painter().text(pos2(t.right() + 8.0, head + 1.0), Align2::LEFT_CENTER, n.to_string(), regular(12.0), MUTED);
        }
        let close = Rect::from_center_size(pos2(rect.right() - 25.0, head), vec2(22.0, 22.0));
        let close_response = ui.interact(close, Id::new("bottom-bar-panel-close"), Sense::click());
        if close_response.hovered() { ui.painter().rect_filled(close, 4, HOVER); }
        ui.painter().text(close.center(), Align2::CENTER_CENTER, X.to_string(), lucide(14.0), if close_response.hovered() { TEXT } else { MUTED });
        if close_response.clicked() { *state = Open::None; }
        let mut top = rect.top() + 52.0;
        if let Some((warnings, errors, tab)) = tabs {
            let strip = Rect::from_min_max(pos2(x, top), pos2(rect.right() - 9.0, top + 32.0));
            ui.painter().rect(strip, 6, TABS, Stroke::new(1.0, EDGE), StrokeKind::Inside);
            let inner = strip.shrink(3.0);
            for (i, (name, n)) in [("Warnings", warnings), ("Errors", errors)].into_iter().enumerate() {
                let half = Rect::from_min_size(pos2(inner.left() + inner.width() / 2.0 * i as f32, inner.top()), vec2(inner.width() / 2.0, inner.height()));
                let on = (i == 1) == tab;
                if on { ui.painter().rect(half, 5, TAB_ON, Stroke::new(1.0, EDGE), StrokeKind::Inside); }
                let font = if on { semibold(13.0) } else { regular(13.0) };
                let wn = ui.painter().layout_no_wrap(name.to_string(), font.clone(), TEXT).size().x;
                let wc = ui.painter().layout_no_wrap(n.to_string(), regular(11.5), MUTED).size().x;
                let left = half.center().x - (wn + 6.0 + wc) / 2.0;
                ui.painter().text(pos2(left, half.center().y), Align2::LEFT_CENTER, name, font, if on { TEXT } else { MUTED });
                ui.painter().text(pos2(left + wn + 6.0, half.center().y + 0.5), Align2::LEFT_CENTER, n.to_string(), regular(11.5), MUTED);
                if ui.interact(half, Id::new(("bottom-bar-tab", i)), Sense::click()).clicked() { *state = Open::Issues { errors: i == 1 }; }
            }
            top = strip.bottom() + 12.0;
            ui.painter().hline(rect.x_range().shrink(1.0), top, Stroke::new(1.0, RULE));
        } else {
            top = rect.top() + 52.0;
            ui.painter().hline(rect.x_range().shrink(1.0), top, Stroke::new(1.0, RULE));
        }
        let area = Rect::from_min_max(pos2(rect.left() + 1.0, top + 1.0), pos2(rect.right() - 1.0, rect.bottom() - 1.0));
        if list.is_empty() {
            let (head, sub) = match (title, tabs) {
                (_, Some((.., false))) => ("No warnings", "Nothing will hurt the user experience."),
                (_, Some((.., true))) => ("No errors", "Nothing will stop your app from running."),
                _ => ("No suggestions", "Nothing to improve for now."),
            };
            let mid = area.center().y;
            ui.painter().text(pos2(area.center().x, mid - 25.0), Align2::CENTER_CENTER, CIRCLE_CHECK.to_string(), lucide(22.0), GREEN);
            ui.painter().text(pos2(area.center().x, mid + 4.5), Align2::CENTER_CENTER, head, semibold(13.0), TEXT);
            ui.painter().text(pos2(area.center().x, mid + 26.5), Align2::CENTER_CENTER, sub, regular(12.0), MUTED);
            return;
        }
        // The problems, scrolled by the wheel over them.
        let entries: Vec<_> = list.iter().map(|d| (crate::core::diagnostics::entry(&editor.project, d), d.severity)).collect();
        let wrap = rect.width() - 88.0;
        let galleys: Vec<_> = entries.iter().map(|(e, _)| {
            let mut job = egui::text::LayoutJob::single_section(e.message.clone(), egui::TextFormat { font_id: regular(12.0), color: MUTED, line_height: Some(17.0), ..Default::default() });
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
                painter.rect_filled(row, 6, HOVER);
                painter.text(pos2(row.right() - 19.0, row.top() + 16.0), Align2::CENTER_CENTER, CHEVRON_RIGHT.to_string(), lucide(14.0), MUTED);
            }
            let (glyph, color) = match severity { Severity::Error => (CIRCLE_ALERT, RED), Severity::Warning => (TRIANGLE_ALERT, ORANGE), Severity::Suggestion => (LIGHTBULB, MUTED) };
            painter.text(pos2(row.left() + 19.0, row.top() + 16.0), Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), color);
            painter.text(pos2(row.left() + 35.0, row.top() + 16.5), Align2::LEFT_CENTER, &e.title, semibold(13.0), TEXT);
            painter.galley(pos2(row.left() + 34.0, row.top() + 30.5), galley, MUTED);
            if response.clicked() { go = Some(e.place.clone()); }
        }
    });
    if let Some(place) = go {
        match place {
            Place::Settings(name) => open_settings(schema, editor, name),
            Place::Widget(owner, node) => {
                editor.editing = Editing::Page(owner);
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
        // The old second column « Development » is not an environment of Dev Environments.
        assert!(!shown.iter().any(|s| s == "Development"), "{shown:?}");
        click(&ctx, &mut app, SIZE, "Staging");
        assert_eq!(app.project.current_env, "Staging");
        assert_eq!(crate::setting::project_setup::environment::page::active(&app.project), "Staging");
        let shown = texts(&ctx, &mut app);
        assert!(!shown.iter().any(|s| s == "ENVIRONMENT"), "the menu closes");
        // The export writes the active environment's values.
        let file = crate::editor::data::schema::env_file(&app.project).unwrap().text;
        assert!(file.contains("currentEnvironment = 'Staging'") && file.contains("https://staging"), "{file}");
        // « Manage environments » opens Settings › Dev Environments.
        click(&ctx, &mut app, SIZE, "Staging");
        click(&ctx, &mut app, SIZE, "Manage environments");
        assert_eq!(app.schema.settings_sel, crate::gate::settings_parity::section_index("Dev Environments").unwrap());
        assert!(texts(&ctx, &mut app).iter().any(|s| s == "Configure development environments for your project."));
    }

    #[test]
    fn the_issues_panel_shows_each_tab_and_opens_the_page_of_a_problem() {
        // A blank project: « No issues », the empty tabs.
        let (ctx, mut app) = editor(crate::gate::settings_parity::start_project("mytesta"), "OneSignal");
        click(&ctx, &mut app, SIZE, "No issues");
        let shown = texts(&ctx, &mut app);
        for t in ["Issues", "Warnings", "Errors", "No errors", "Nothing will stop your app from running."] { assert!(shown.iter().any(|s| s == t), "{t}: {shown:?}"); }
        click(&ctx, &mut app, SIZE, "Warnings");
        let shown = texts(&ctx, &mut app);
        for t in ["No warnings", "Nothing will hurt the user experience."] { assert!(shown.iter().any(|s| s == t), "{t}: {shown:?}"); }
        // An environment value left empty: « 1 Error », its source in bold and its message; a click opens Dev
        // Environments and closes the panel.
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
