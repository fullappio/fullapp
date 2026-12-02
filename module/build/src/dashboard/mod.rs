use crate::studio::*;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use crate::studio::dialogs::Dialogs;
use crate::editor::Editor;
use crate::ai::home::HomeAi;
use fullapp_i18n::t;
use fullapp_theme::Role;

pub mod account;
mod project_files;
pub mod update;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Page {
    #[default]
    Projects,
    Templates,
    TemplateDetail,
    Resources,
    Account,
    Billing,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Appearance {
    #[default]
    Dark,
    Light,
    System,
}

impl Appearance {
    pub fn light(self, ctx: &egui::Context) -> bool {
        match self {
            Self::Light => true,
            Self::Dark => false,
            Self::System => matches!(ctx.input(|i| i.raw.system_theme), Some(egui::Theme::Light)),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum AccountDialog {
    #[default]
    None,
    Email,
    Password,
    SignOut,
    Billing,
}

#[derive(Default)]
pub struct Dashboard {
    pub query: String,
    pub list: bool,
    pub light: bool,
    pub alphabetical: bool,
    pub ai_open: bool,
    pub page: Page,
    pub tag_filter: Option<String>,
    pub new_tag: Option<String>,
    pub template_query: String,
    pub(crate) marketplace: crate::marketplace::template_page::State,
    pub(crate) personal_templates: bool,
    pub template_kind: usize,
    pub template_source: usize,
    pub store: Option<Store>,
    pub user_menu: bool,
    pub profile_name: String,
    pub profile_email: String,
    pub sign_in: String,
    pub appearance: Appearance,
    pub interface_size: usize,
    pub new_ui: bool,
    pub account_dialog: AccountDialog,
    pub email_draft: String,
    pub password_draft: String,
    pub password_confirm: String,
    pub password_old: String,
    pub account_photo: Option<String>,
    pub account: account::Account,
    pub update: update::Update,
    pub cloud: crate::cloud::Cloud,
    pub project_count: usize,
}

impl Dashboard {
    pub fn new() -> Self {
        let mut d = Self::default();
        d.profile_name = user_name();
        d.sign_in = "Local".into();
        d.appearance = Appearance::Dark;
        d.interface_size = 3;
        d.new_ui = true;
        d
    }
}

pub const INTERFACE_SIZES: [f32; 9] = [0.75, 0.80, 0.90, 1.00, 1.10, 1.25, 1.50, 1.75, 2.00];

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    pub tags: Vec<String>,
    pub project_tags: BTreeMap<String, Vec<String>>,
    pub pinned: Vec<String>,
    pub recent: Vec<(String, u64)>,
}

impl Store {
    fn path() -> std::path::PathBuf {
        projects_dir().join("dashboard.json")
    }
    pub fn load() -> Self {
        std::fs::read_to_string(Self::path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }
    fn save(&self) {
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::create_dir_all(projects_dir());
            let _ = std::fs::write(Self::path(), text);
        }
    }
    pub fn recent_paths(&self) -> Vec<String> {
        let mut recent = self.recent.clone();
        recent.sort_by(|a, b| b.1.cmp(&a.1));
        recent.into_iter().map(|(p, _)| p).take(RECENT_LIMIT).collect()
    }
    pub fn opened(&mut self, path: &str, when: u64) {
        self.recent.retain(|(p, _)| p != path);
        self.recent.push((path.to_string(), when));
    }
}

pub const RECENT_LIMIT: usize = 3;
pub const SIDEBAR_WIDTH: f32 = 256.0;
pub const COMPOSER_MAX_WIDTH: f32 = 680.0;
pub const CARD_HEIGHT: f32 = 150.0;
pub const CARD_GAP: f32 = 16.0;
pub const LIST_ROW_HEIGHT: f32 = 62.0;

#[derive(Clone, Copy)]
pub(crate) struct Palette { pub(crate) dark: bool, pub(crate) background: Color32, pub(crate) surface: Color32, pub(crate) selected: Color32, pub(crate) border: Color32, pub(crate) text: Color32, pub(crate) muted: Color32 }

impl Palette {
    pub(crate) fn new(light: bool) -> Self {
        let theme = fullapp_theme::of(!light);
        Self { dark: !light, background: theme.get(Role::BuildDashboardBackground), surface: theme.get(Role::BuildDashboardSurface),
            selected: theme.get(Role::BuildDashboardSelected), border: theme.get(Role::BuildDashboardBorder),
            text: theme.get(Role::BuildDashboardText), muted: theme.get(Role::BuildDashboardMuted) }
    }
    pub(crate) fn get(self, role: Role) -> Color32 {
        fullapp_theme::of(self.dark).get(role)
    }
    fn style(self, ui: &mut Ui, light: bool) {
        *ui.visuals_mut() = if light { egui::Visuals::light() } else { egui::Visuals::dark() };
        ui.visuals_mut().override_text_color = Some(self.text);
        ui.visuals_mut().selection.bg_fill = self.get(Role::Accent);
        ui.visuals_mut().selection.stroke = Stroke::new(1.0, Color32::WHITE);
        ui.visuals_mut().extreme_bg_color = self.surface;
        ui.visuals_mut().widgets.inactive.bg_fill = self.surface;
        ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, self.border);
        ui.visuals_mut().widgets.inactive.corner_radius = CornerRadius::same(6);
        ui.spacing_mut().button_padding = vec2(12.0, 9.0);
        ui.spacing_mut().item_spacing = vec2(10.0, 8.0);
    }
}

pub(crate) mod glyph {
    pub const PROJECTS: char = '\u{e0ff}';
    pub const MANAGE_TEAM: char = '\u{e245}';
    pub const TEMPLATES: char = '\u{e207}';
    pub const RESOURCES: char = '\u{e05f}';
    pub const PLUS: char = '\u{e13d}';
    pub const TAG: char = '\u{e17f}';
    pub const PIN: char = '\u{e259}';
    pub const RECENT: char = '\u{e087}';
    pub const SUN: char = '\u{e178}';
    pub const MOON: char = '\u{e11e}';
    pub const HELP: char = '\u{e0f1}';
    pub const BELL: char = '\u{e059}';
    pub const BLANK: char = '\u{e0c0}';
    pub const IDEA: char = '\u{e1c2}';
    pub const SEND: char = '\u{e04a}';
    pub const SEARCH: char = '\u{e151}';
    pub const GRID: char = '\u{e0ff}';
    pub const LIST: char = '\u{e106}';
    pub const CHEVRONS: char = '\u{e211}';
    pub const PERSONAL: char = '\u{e19f}';
    pub const EXTERNAL: char = '\u{e0b9}';
    pub const BOOK: char = '\u{e05f}';
    pub const SUPPORT: char = '\u{e101}';
    pub const FORUM: char = '\u{e117}';
    pub const DESKTOP: char = '\u{e11d}';
}

fn lucide_font(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("lucide-light".into()))
}

fn brands_font(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("font-awesome-brands".into()))
}

pub(crate) fn tr(key: &str) -> String {
    fullapp_i18n::tr(&crate::LOCALE, key)
}

pub(crate) fn paint_glyph(ui: &Ui, at: egui::Pos2, g: char, size: f32, color: Color32) {
    ui.painter().text(at, Align2::CENTER_CENTER, g.to_string(), lucide_font(size), color);
}

pub(crate) fn bold(size: f32) -> FontId {
    FontId::new(size, crate::render::bold_family())
}

pub(crate) fn user_name() -> String {
    std::env::var("USER").ok().filter(|u| !u.is_empty()).map(|u| {
        let mut c = u.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    }).unwrap_or_else(|| "You".into())
}

fn initials(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).take(2).collect::<String>().to_uppercase()
}

pub fn user_menu(app: &mut FlowApp, ui: &mut Ui, at: egui::Pos2, pivot: Align2, anchor: Rect) {
    if !app.dashboard.user_menu { return; }
    let light = app.dashboard.light;
    let p = Palette::new(light);
    let fill = p.get(Role::BuildDashboardMenuFill);
    let edge = p.get(Role::BuildDashboardMenuEdge);
    let name = app.dashboard.profile_name.clone();
    let email = app.dashboard.profile_email.clone();
    let appearance = app.dashboard.appearance;
    let area = egui::Area::new(egui::Id::new("user-menu")).order(egui::Order::Tooltip).fixed_pos(at).pivot(pivot).show(ui.ctx(), |ui| {
        egui::Frame::new().fill(fill).stroke(Stroke::new(1.0, edge)).corner_radius(10)
            .inner_margin(egui::Margin::same(0))
            .shadow(egui::epaint::Shadow { offset: [0, 6], blur: 18, spread: 0, color: p.get(Role::BuildDashboardMenuShadow) })
            .show(ui, |ui| {
                ui.set_width(262.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    let (a, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                    ui.painter().circle_filled(a.center(), 16.0, p.get(Role::BuildDashboardAvatar));
                    ui.painter().text(a.center(), Align2::CENTER_CENTER, initials(&name), FontId::new(12.0, crate::render::bold_family()), Color32::WHITE);
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&name).size(14.0).strong().color(p.text));
                        ui.label(RichText::new(&email).size(12.0).color(p.muted));
                    });
                });
                ui.add_space(12.0);
                menu_rule(ui, 262.0, edge);
                if user_row(ui, &t!("build-dashboard-account-settings"), '\u{e154}', 38.0, p.text, &p).clicked() {
                    app.view = View::Dashboard;
                    app.dashboard.page = Page::Account;
                    app.dashboard.user_menu = false;
                }
                if user_row(ui, &t!("build-dashboard-manage-team"), glyph::MANAGE_TEAM, 38.0, p.text, &p).clicked() {
                    app.view = View::Dashboard;
                    app.dashboard.page = Page::Billing;
                    app.dashboard.user_menu = false;
                }
                if user_row(ui, &t!("build-dashboard-update-check"), glyph::SEARCH, 38.0, p.text, &p).clicked() {
                    app.dashboard.update.start_check(ui.ctx());
                    app.dashboard.user_menu = false;
                }
                menu_rule(ui, 262.0, edge);
                if user_row(ui, &t!("build-dashboard-fullapp-studio-docs"), '\u{e05f}', 32.0, p.text, &p).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(crate::brand::REPOSITORY));
                    app.dashboard.user_menu = false;
                }
                if user_row(ui, &t!("build-dashboard-help-support"), '\u{e101}', 44.0, p.text, &p).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(crate::brand::ISSUES));
                    app.dashboard.user_menu = false;
                }
                let (r, _) = ui.allocate_exact_size(vec2(262.0, 40.0), Sense::hover());
                ui.painter().text(r.left_center() + vec2(44.0, 0.0), Align2::LEFT_CENTER, t!("build-dashboard-theme"), FontId::proportional(13.5), p.text);
                let seg = Rect::from_center_size(pos2(r.right() - 42.0, r.center().y), vec2(84.0, 26.0));
                let back = p.get(Role::BuildDashboardSegment);
                ui.painter().rect_filled(seg, 13.0, back);
                for (i, (glyph, mode)) in [('\u{e178}', Appearance::Light), ('\u{e11e}', Appearance::Dark), ('\u{e11d}', Appearance::System)].into_iter().enumerate() {
                    let cell = Rect::from_center_size(pos2(seg.left() + 14.0 + i as f32 * 28.0, seg.center().y), vec2(26.0, 26.0));
                    let resp = ui.interact(cell, egui::Id::new(("user-theme", i)), Sense::click());
                    let on = appearance == mode;
                    if on {
                        ui.painter().circle_filled(cell.center(), 11.0, p.get(Role::BuildDashboardSegmentOn));
                    }
                    paint_glyph(ui, cell.center(), glyph, 14.0, if on { p.text } else { p.muted });
                    if resp.clicked() {
                        app.dashboard.appearance = mode;
                        app.dashboard.light = mode.light(ui.ctx());
                    }
                }
                menu_rule(ui, 262.0, edge);
                let (version, _) = ui.allocate_exact_size(vec2(262.0, 26.0), Sense::hover());
                ui.painter().text(version.left_center() + vec2(20.0, 0.0), Align2::LEFT_CENTER,
                    t!("build-dashboard-version", version = update::Update::version()), FontId::proportional(11.5), p.muted);
                menu_rule(ui, 262.0, edge);
                if app.dashboard.account.can_sign_in() {
                    if user_row(ui, &t!("build-account-sign-in"), '\u{e048}', 35.0, p.get(Role::Accent), &p).clicked() {
                        account::sign_in_again(&mut app.dashboard);
                    }
                } else if user_row(ui, &t!("build-dashboard-sign-out"), '\u{e048}', 35.0, p.get(Role::BuildDashboardDanger), &p).clicked() {
                    app.dashboard.account_dialog = AccountDialog::SignOut;
                    app.dashboard.user_menu = false;
                }
            });
    });
    let pointer = ui.ctx().pointer_interact_pos();
    let inside = pointer.is_some_and(|p| area.response.rect.contains(p) || anchor.contains(p));
    if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape))
        || (ui.ctx().input(|i| i.pointer.any_click()) && !inside) {
        app.dashboard.user_menu = false;
    }
}

fn menu_rule(ui: &mut Ui, width: f32, edge: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(width, 1.0), Sense::hover());
    ui.painter().hline(r.x_range(), r.center().y, Stroke::new(1.0, edge));
}

fn user_row(ui: &mut Ui, label: &str, glyph: char, height: f32, color: Color32, p: &Palette) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(262.0, height), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r.shrink2(vec2(6.0, 1.0)), 6, p.selected);
    }
    paint_glyph(ui, r.left_center() + vec2(20.0, 0.0), glyph, 16.0, color);
    ui.painter().text(r.left_center() + vec2(44.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(13.5), color);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    resp
}

#[derive(Default)]
struct Actions { open: Option<usize>, duplicate: Option<usize>, delete: Option<usize>, pin: Option<usize>, tag: Option<(usize, String)> }

fn project_menu(ui: &mut Ui, app: &FlowApp, i: usize, generating: bool, actions: &mut Actions) {
    let path = app.projects[i].path.display().to_string();
    let store = app.dashboard.store.clone().unwrap_or_default();
    if ui.button(t!("build-dashboard-open-project")).clicked() { actions.open = Some(i); ui.close(); }
    if ui.button(if store.pinned.contains(&path) { t!("build-dashboard-unpin") } else { t!("build-dashboard-pin") }).clicked() { actions.pin = Some(i); ui.close(); }
    if !store.tags.is_empty() {
        ui.menu_button(t!("build-dashboard-tags"), |ui| {
            for tag in &store.tags {
                let on = store.project_tags.get(&path).is_some_and(|t| t.contains(tag));
                if ui.selectable_label(on, tag).clicked() { actions.tag = Some((i, tag.clone())); ui.close(); }
            }
        });
    }
    let danger = fullapp_theme::color(ui.ctx(), Role::BuildDashboardDanger);
    if ui.add_enabled(!generating, egui::Button::new(t!("duplicate"))).clicked() { actions.duplicate = Some(i); ui.close(); }
    if ui.add_enabled(!generating, egui::Button::new(RichText::new(t!("delete")).color(danger))).clicked() { actions.delete = Some(i); ui.close(); }
}

fn visible_projects(app: &FlowApp) -> Vec<usize> {
    let query = app.dashboard.query.trim().to_lowercase();
    let store = app.dashboard.store.clone().unwrap_or_default();
    let mut indices: Vec<_> = app.projects.iter().enumerate()
        .filter(|(_, e)| e.project.name.to_lowercase().contains(&query))
        .filter(|(_, e)| app.dashboard.tag_filter.as_ref().is_none_or(|tag| {
            store.project_tags.get(&e.path.display().to_string()).is_some_and(|t| t.contains(tag))
        }))
        .map(|(i, _)| i).collect();
    indices.sort_by(|&a, &b| {
        let a = &app.projects[a].project;
        let b = &app.projects[b].project;
        if app.dashboard.alphabetical { a.name.to_lowercase().cmp(&b.name.to_lowercase()) }
        else { b.updated.cmp(&a.updated).then_with(|| a.name.cmp(&b.name)) }
    });
    indices
}

fn nav_row(ui: &mut Ui, g: char, label: &str, selected: bool, p: Palette) -> egui::Response {
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    if selected || response.hovered() {
        ui.painter().rect_filled(r, 8, p.selected);
    }
    let color = if selected { p.text } else { p.muted };
    paint_glyph(ui, r.left_center() + vec2(18.0, 0.0), g, 15.0, color);
    ui.painter().text(r.left_center() + vec2(33.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(14.0), color);
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, label));
    response
}

fn list_row(ui: &mut Ui, g: char, label: &str, p: Palette) -> egui::Response {
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
    if response.hovered() { ui.painter().rect_filled(r, 8, p.selected); }
    paint_glyph(ui, r.left_center() + vec2(18.0, 0.0), g, 14.0, p.muted);
    ui.painter().text(r.left_center() + vec2(33.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(14.0), p.muted);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    response
}

fn section_header(ui: &mut Ui, text: &str, p: Palette) -> Rect {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().text(r.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, text.to_uppercase(), FontId::proportional(12.0), p.muted);
    r
}

fn sidebar(app: &mut FlowApp, ui: &mut Ui, p: Palette, actions: &mut Actions) {
    let store = app.dashboard.store.clone().unwrap_or_default();
    ui.add_space(56.0);
    let (r, team) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    let avatar = Rect::from_center_size(pos2(r.left() + 19.0, r.center().y), vec2(22.0, 22.0));
    ui.painter().rect_filled(avatar, 6, p.get(Role::BuildDashboardTeamAvatar));
    let workspace = t!("build-dashboard-team", name = app.dashboard.profile_name.clone());
    let letter = app.dashboard.profile_name.chars().next().unwrap_or('\'').to_uppercase().to_string();
    ui.painter().text(avatar.center(), Align2::CENTER_CENTER, letter, bold(12.0), Color32::WHITE);
    ui.painter().text(pos2(r.left() + 38.0, r.center().y), Align2::LEFT_CENTER, &workspace, bold(14.0), p.text);
    paint_glyph(ui, pos2(r.right() - 14.0, r.center().y), glyph::CHEVRONS, 14.0, p.muted);
    egui::Popup::menu(&team).show(|ui| {
        ui.set_min_width(200.0);
        let _ = ui.selectable_label(true, &workspace);
        ui.label(RichText::new(t!("build-dashboard-saved-on-this-computer")).size(11.5).color(p.muted));
    });
    ui.add_space(21.0);
    let page = app.dashboard.page;
    ui.spacing_mut().item_spacing.y = 4.0;
    if nav_row(ui, glyph::PROJECTS, &t!("build-dashboard-projects"), page == Page::Projects, p).clicked() { app.dashboard.page = Page::Projects; }
    if nav_row(ui, glyph::MANAGE_TEAM, &t!("build-dashboard-manage-team"), page == Page::Billing, p).on_hover_text(t!("build-dashboard-team-hint")).clicked() {
        app.dashboard.page = Page::Billing;
    }
    if nav_row(ui, glyph::TEMPLATES, &t!("build-dashboard-templates"), page == Page::Templates, p).clicked() { app.dashboard.page = Page::Templates; }
    if nav_row(ui, glyph::RESOURCES, &t!("build-dashboard-resources"), page == Page::Resources, p).clicked() { app.dashboard.page = Page::Resources; }

    ui.add_space(29.0);
    let header = section_header(ui, &t!("build-dashboard-tags"), p);
    let add = Rect::from_center_size(pos2(header.right() - 15.0, header.center().y), vec2(32.0, 32.0));
    let add_resp = ui.interact(add, egui::Id::new("dashboard_add_tag"), Sense::click()).on_hover_text(t!("build-dashboard-manage-tags"));
    ui.painter().rect(add, 8, if add_resp.hovered() { p.selected } else { p.background }, Stroke::new(1.0, p.border), StrokeKind::Inside);
    paint_glyph(ui, add.center(), glyph::PLUS, 14.0, p.muted);
    if add_resp.clicked() { app.dashboard.new_tag = Some(String::new()); }
    ui.add_space(3.0);
    for tag in &store.tags {
        let on = app.dashboard.tag_filter.as_deref() == Some(tag.as_str());
        if nav_row(ui, glyph::TAG, tag, on, p).clicked() {
            app.dashboard.tag_filter = if on { None } else { Some(tag.clone()) };
            app.dashboard.page = Page::Projects;
        }
    }
    if let Some(mut text) = app.dashboard.new_tag.take() {
        let edit = ui.add(egui::TextEdit::singleline(&mut text).hint_text(t!("build-dashboard-tag-name")).desired_width(ui.available_width() - 8.0));
        if !edit.has_focus() && text.is_empty() { edit.request_focus(); }
        let done = edit.lost_focus();
        if done && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !text.trim().is_empty() {
            let mut s = store.clone();
            if !s.tags.contains(&text.trim().to_string()) { s.tags.push(text.trim().to_string()); }
            s.save();
            app.dashboard.store = Some(s);
        } else if !done {
            app.dashboard.new_tag = Some(text);
        }
    } else if nav_row(ui, glyph::PLUS, &t!("build-dashboard-add-a-tag"), false, p).clicked() {
        app.dashboard.new_tag = Some(String::new());
    }

    ui.add_space(27.0);
    section_header(ui, &t!("build-dashboard-pinned"), p);
    let find = |path: &str| app.projects.iter().position(|e| e.path.display().to_string() == path);
    let pinned: Vec<usize> = store.pinned.iter().filter_map(|path| find(path)).collect();
    if pinned.is_empty() {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
        ui.painter().text(r.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, t!("build-dashboard-no-pinned-projects-yet"), FontId::proportional(13.0), p.muted);
    }
    for i in pinned {
        if list_row(ui, glyph::PIN, &app.projects[i].project.name.clone(), p).clicked() { actions.open = Some(i); }
    }
    ui.add_space(28.0);
    section_header(ui, &t!("build-dashboard-recent"), p);
    for path in store.recent_paths() {
        if let Some(i) = find(&path) {
            if list_row(ui, glyph::RECENT, &app.projects[i].project.name.clone(), p).clicked() { actions.open = Some(i); }
        }
    }

    let mut user_row_rect = None;
    ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
        ui.add_space(2.0);
        let (r, user) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
        if user.hovered() { ui.painter().rect_filled(r, 8, p.selected); }
        if user.clicked() { app.dashboard.user_menu = !app.dashboard.user_menu; }
        user_row_rect = Some(r);
        let name = app.dashboard.profile_name.clone();
        let avatar = pos2(r.left() + 21.0, r.center().y);
        ui.painter().circle_filled(avatar, 12.0, p.get(Role::BuildDashboardUserAvatar));
        ui.painter().text(avatar, Align2::CENTER_CENTER, initials(&name), bold(10.0), p.get(Role::BuildDashboardInk));
        ui.painter().text(pos2(r.left() + 46.0, r.center().y), Align2::LEFT_CENTER, name, bold(14.0), p.text);
        paint_glyph(ui, pos2(r.right() - 16.0, r.center().y), glyph::EXTERNAL, 14.0, p.muted);
        ui.add_space(14.0);
        let (card, _) = ui.allocate_exact_size(vec2(ui.available_width(), 100.0), Sense::hover());
        ui.painter().rect(card, 10, p.surface, Stroke::new(1.0, p.border), StrokeKind::Inside);
        ui.painter().text(card.min + vec2(13.0, 23.0), Align2::LEFT_CENTER, t!("build-dashboard-plan-free"), bold(14.0), p.text);
        ui.painter().text(card.min + vec2(13.0, 46.0), Align2::LEFT_CENTER, t!("build-dashboard-usage-projects", count = app.dashboard.project_count.to_string()), FontId::proportional(12.5), p.muted);
        let manage = Rect::from_min_size(card.min + vec2(8.0, 62.0), vec2(card.width() - 16.0, 28.0));
        let manage_resp = ui.interact(manage, egui::Id::new("dashboard_manage_plan"), Sense::click());
        ui.painter().rect(manage, 6, p.background, Stroke::new(1.0, p.border), StrokeKind::Inside);
        ui.painter().text(manage.center(), Align2::CENTER_CENTER, t!("build-dashboard-manage-plan"), FontId::proportional(12.5), p.text);
        if manage_resp.clicked() { app.dashboard.page = Page::Billing; }
        ui.add_space(8.0);
        app.dashboard.update.card(ui, p);
    });
    if let Some(r) = user_row_rect {
        user_menu(app, ui, pos2(r.left(), r.top() - 4.0), Align2::LEFT_BOTTOM, r);
    }
}

fn billing_page(dashboard: &mut Dashboard, _editor: &mut Editor, ui: &mut Ui, p: Palette) {
    ui.add_space(95.0);
    let width = (ui.available_width() - 64.0).max(720.0);
    let signed = dashboard.account.signed();
    let name = dashboard.account.user().map(|user| user.display_name()).unwrap_or_else(|| dashboard.profile_name.clone());
    let email = dashboard.profile_email.clone();
    let host = dashboard.account.host();
    if signed && !dashboard.cloud.loaded && !dashboard.cloud.busy() {
        dashboard.cloud.refresh(ui.ctx(), &dashboard.account);
    }
    let backups = dashboard.cloud.files.len();
    let backup_bytes: u64 = dashboard.cloud.files.iter().map(|file| file.size).sum();
    let cloud_line = if backups == 0 {
        t!("build-dashboard-usage-cloud-empty")
    } else {
        t!("build-dashboard-usage-cloud", count = backups.to_string(), size = format!("{:.1} Mo", backup_bytes as f64 / 1_048_576.0))
    };
    ui.horizontal(|ui| {
        ui.add_space(32.0);
        ui.vertical(|ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                let (r, back) = ui.allocate_exact_size(vec2(26.0, 30.0), Sense::click());
                paint_glyph(ui, r.center(), '\u{e048}', 18.0, p.text);
                if back.clicked() { dashboard.page = Page::Account; }
                ui.add_space(10.0);
                let (a, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                ui.painter().rect_filled(a.shrink(2.0), 7, p.get(Role::BuildDashboardTeamAvatar));
                let letter = name.chars().next().unwrap_or('\'').to_uppercase().to_string();
                ui.painter().text(a.center(), Align2::CENTER_CENTER, letter, bold(12.0), Color32::WHITE);
                ui.add_space(4.0);
                ui.label(RichText::new(&name).font(FontId::new(24.0, crate::render::bold_family())).color(p.text));
            });
            ui.add_space(2.0);
            let line = if signed {
                t!("build-dashboard-signed-in-as", email = email.clone())
            } else {
                t!("build-dashboard-local-mode")
            };
            ui.label(RichText::new(line).size(13.0).color(p.muted));
            ui.add_space(18.0);
            account_rule(ui, p);
            ui.add_space(18.0);

            ui.horizontal(|ui| {
                let card_w = (ui.available_width() - 14.0) / 2.0;
                for (title, value, note) in [
                    (t!("build-dashboard-plan-current"), t!("build-dashboard-plan-free"), t!("build-dashboard-plan-none")),
                    (t!("build-dashboard-usage"), t!("build-dashboard-usage-projects", count = dashboard.project_count.to_string()), cloud_line.clone()),
                ] {
                    let (r, _) = ui.allocate_exact_size(vec2(card_w, 128.0), Sense::hover());
                    ui.painter().rect(r, 10, p.surface, Stroke::new(1.0, p.border), egui::StrokeKind::Inside);
                    let x = r.left() + 20.0;
                    ui.painter().text(pos2(x, r.top() + 22.0), Align2::LEFT_BOTTOM, title, FontId::proportional(11.0), p.muted);
                    ui.painter().text(pos2(x, r.top() + 52.0), Align2::LEFT_BOTTOM, value, FontId::new(20.0, crate::render::bold_family()), p.text);
                    let job = egui::text::LayoutJob::simple(note, FontId::proportional(12.5), p.muted, card_w - 40.0);
                    ui.painter().galley(pos2(x, r.top() + 68.0), ui.painter().layout_job(job), p.muted);
                }
            });
            ui.add_space(22.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(RichText::new(t!("build-dashboard-open-site")).size(13.0).color(p.text))
                    .fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(6).min_size(vec2(160.0, 30.0))).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(crate::brand::REPOSITORY));
                }
                if !signed && ui.add(egui::Button::new(RichText::new(t!("build-account-sign-in")).size(13.0).color(p.text))
                    .fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(6).min_size(vec2(120.0, 30.0))).clicked() {
                    dashboard.account_dialog = AccountDialog::Email;
                }
            });
            ui.add_space(20.0);
            account_rule(ui, p);
            ui.add_space(18.0);
            ui.label(RichText::new(t!("build-dashboard-billing-intro")).size(14.0).color(p.muted));
            ui.add_space(6.0);
            ui.label(RichText::new(t!("build-dashboard-usage-version", version = update::Update::version())).size(13.0).color(p.muted));
            if signed {
                ui.label(RichText::new(t!("build-dashboard-billing-host", host = host)).size(13.0).color(p.muted));
            }
            ui.add_space(24.0);
        });
    });
}


fn cloud_section(dashboard: &mut Dashboard, editor: &mut Editor, ui: &mut Ui, p: Palette) {
    ui.add_space(20.0);
    account_rule(ui, p);
    ui.add_space(20.0);
    ui.label(RichText::new(t!("build-dashboard-cloud")).size(16.0).strong().color(p.text));
    ui.label(RichText::new(t!("build-dashboard-cloud-intro")).size(14.0).color(p.muted));
    ui.add_space(12.0);
    let path = editor.path.clone();
    let has_project = path.is_some();
    let project_id = if path.is_some() && !editor.no_save {
        let id = crate::core::project_setting::cloud_backup::get(&editor.project);
        if !crate::core::project_setting::cloud_backup::is_valid(&id) && editor.dirty_at.is_none() {
            if editor.write_project().is_err() {
                editor.dirty_at = Some(editor.time);
            }
        }
        let id = crate::core::project_setting::cloud_backup::get(&editor.project);
        crate::core::project_setting::cloud_backup::is_valid(&id).then_some(id)
    } else {
        None
    };
    let Dashboard { cloud, account, .. } = dashboard;
    if !account.signed() {
        ui.label(RichText::new(t!("build-dashboard-cloud-needs-account")).size(13.0).color(p.muted));
        return;
    }
    if !cloud.loaded && !cloud.busy() {
        cloud.refresh(ui.ctx(), account);
    }
    let busy = cloud.busy();
    ui.horizontal(|ui| {
        if ui.add_enabled(!busy && project_id.is_some(), egui::Button::new(RichText::new(t!("build-dashboard-cloud-save")).size(13.0).color(p.text))
            .fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(6).min_size(vec2(160.0, 30.0))).clicked() {
            cloud.save_now(ui.ctx(), account, path.as_deref(), project_id.as_deref());
        }
        if ui.add_enabled(!busy, egui::Button::new(RichText::new(t!("build-dashboard-cloud-refresh")).size(13.0).color(p.text))
            .fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(6).min_size(vec2(100.0, 30.0))).clicked() {
            cloud.refresh(ui.ctx(), account);
        }
        if !cloud.legacy.is_empty()
            && ui.add_enabled(!busy && !has_project, egui::Button::new(RichText::new(t!("build-dashboard-cloud-migrate", count = cloud.legacy.len().to_string())).size(13.0).color(p.text))
                .fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(6).min_size(vec2(240.0, 30.0))).clicked() {
            cloud.migrate(ui.ctx(), account);
        }
        let status = match cloud.status {
            crate::cloud::Status::Saving => Some(t!("build-dashboard-cloud-saving")),
            crate::cloud::Status::Saved => Some(t!("build-dashboard-cloud-saved")),
            crate::cloud::Status::Loading => Some(t!("build-dashboard-cloud-loading")),
            crate::cloud::Status::Restoring => Some(t!("build-dashboard-cloud-restoring")),
            crate::cloud::Status::Migrating => Some(t!("build-dashboard-cloud-migrating")),
            _ => None,
        };
        if let Some(status) = status {
            ui.label(RichText::new(status).size(12.5).color(p.muted));
        }
    });
    if let Some(error) = &cloud.error {
        ui.add_space(4.0);
        ui.add(egui::Label::new(RichText::new(t!("build-dashboard-cloud-failed", error = error.clone())).size(12.5).color(p.get(Role::Danger))).wrap());
    }
    if let Some(report) = &cloud.migration {
        ui.add_space(4.0);
        ui.label(RichText::new(t!(
            "build-dashboard-cloud-migrated",
            ok = report.migrated.to_string(),
            skipped = report.skipped.to_string(),
            failed = report.failed.len().to_string()
        )).size(12.5).color(p.muted));
    }
    ui.add_space(10.0);
    let user_id = account.user().map(|user| user.id.clone());
    if cloud.files.is_empty() && cloud.legacy.is_empty() {
        ui.label(RichText::new(t!("build-dashboard-cloud-empty")).size(13.0).color(p.muted));
        return;
    }
    for file in cloud.files.clone().iter().take(20) {
        let name = user_id
            .as_deref()
            .map(|id| cloud.project_name(id, file))
            .unwrap_or_else(|| file.name.clone());
        ui.horizontal(|ui| {
            ui.label(RichText::new(name).size(13.0).color(p.text));
            ui.label(RichText::new(t!("build-dashboard-cloud-size", size = format!("{:.0} Ko", file.size as f64 / 1024.0))).size(12.0).color(p.muted));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new(t!("build-dashboard-cloud-restore")).size(12.5).color(p.text))
                    .fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(6).min_size(vec2(90.0, 26.0))).clicked() {
                    cloud.restore(ui.ctx(), account, file.clone());
                }
            });
        });
    }
    if !cloud.legacy.is_empty() {
        ui.add_space(10.0);
        ui.label(RichText::new(t!("build-dashboard-cloud-legacy", count = cloud.legacy.len().to_string())).size(13.0).color(p.muted));
        for file in cloud.legacy.clone().iter().take(10) {
            ui.horizontal(|ui| {
                ui.label(RichText::new(if file.name.is_empty() { file.id.clone() } else { file.name.clone() }).size(13.0).color(p.text));
                ui.label(RichText::new(t!("build-dashboard-cloud-size", size = format!("{:.0} Ko", file.size as f64 / 1024.0))).size(12.0).color(p.muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(RichText::new(t!("build-dashboard-cloud-restore")).size(12.5).color(p.text))
                        .fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(6).min_size(vec2(90.0, 26.0))).clicked() {
                        cloud.restore(ui.ctx(), account, file.clone());
                    }
                });
            });
        }
    }
}

fn account_page(dashboard: &mut Dashboard, editor: &mut Editor, ui: &mut Ui, p: Palette) {
    ui.add_space(97.0);
    let width = (ui.available_width() - 64.0).max(720.0);
    ui.horizontal(|ui| {
        ui.add_space(32.0);
        ui.vertical(|ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                let (r, back) = ui.allocate_exact_size(vec2(26.0, 30.0), Sense::click());
                paint_glyph(ui, r.center(), '\u{e048}', 18.0, p.text);
                if back.clicked() { dashboard.page = Page::Projects; }
                ui.add_space(10.0);
                ui.label(RichText::new(t!("build-dashboard-account")).font(FontId::new(28.0, crate::render::bold_family())).color(p.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(RichText::new(t!("build-dashboard-billing")).size(13.0).color(p.text))
                        .fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(6)
                        .min_size(vec2(80.0, 30.0))).clicked() {
                        dashboard.page = Page::Billing;
                    }
                });
            });
            ui.add_space(2.0);
            ui.label(RichText::new(t!("build-dashboard-account-intro")).size(14.0).color(p.muted));
            ui.add_space(14.0);
            account_rule(ui, p);

            ui.add_space(24.0);
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(t!("build-dashboard-profile")).size(16.0).strong().color(p.text));
                ui.label(RichText::new(t!("build-dashboard-profile-intro")).size(14.0).color(p.muted));
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let (a, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
                ui.painter().circle_filled(a.center(), 32.0, p.get(Role::BuildDashboardAvatar));
                ui.painter().text(a.center(), Align2::CENTER_CENTER, initials(&dashboard.profile_name), FontId::new(22.0, crate::render::bold_family()), Color32::WHITE);
                ui.add_space(28.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(t!("build-dashboard-name")).size(12.0).color(p.muted));
                    ui.add_sized([415.0, 32.0], egui::TextEdit::singleline(&mut dashboard.profile_name).vertical_align(egui::Align::Center));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(t!("build-dashboard-email")).size(12.0).color(p.muted));
                            let mut email = dashboard.profile_email.clone();
                            let _ = ui.add_sized([295.0, 32.0], egui::TextEdit::singleline(&mut email).interactive(false).vertical_align(egui::Align::Center));
                        });
                        ui.add_space(6.0);
                        if ui.add(egui::Button::new(RichText::new(t!("build-dashboard-change-email")).size(13.0).color(p.text))
                            .fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(6)
                            .min_size(vec2(110.0, 32.0))).clicked() {
                            dashboard.email_draft.clear();
                            dashboard.password_draft.clear();
                            dashboard.account.dialog_error = None;
                            dashboard.account_dialog = AccountDialog::Email;
                        }
                    });
                });
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.add_space(20.0);
                if ui.add(egui::Button::new((lucide_label('\u{e0f6}', 15.0, p.text), RichText::new(t!("build-dashboard-change-photo")).size(13.0).color(p.text)))
                    .fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(6)
                    .min_size(vec2(100.0, 30.0))).clicked() {
                    if let Some(path) = rfd::FileDialog::new().add_filter(t!("build-dashboard-image"), &["png", "jpg", "jpeg", "webp"]).pick_file() {
                        dashboard.account_photo = Some(path.display().to_string());
                        editor.toast(t!("build-dashboard-photo-changed"));
                    }
                }
                if ui.add(egui::Button::new(RichText::new(t!("build-dashboard-save-changes")).size(13.0).color(p.text))
                    .fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(6)
                    .min_size(vec2(113.0, 30.0))).clicked() {
                    let renamed = dashboard.account.user().is_some_and(|user| user.name != dashboard.profile_name.trim());
                    if renamed { dashboard.account.rename(&dashboard.profile_name.clone(), ui.ctx()); }
                    else { editor.toast(t!("build-dashboard-changes-saved")); }
                }
            });
            ui.add_space(20.0);
            account_rule(ui, p);

            ui.add_space(20.0);
            let signed = dashboard.account.signed();
            let google = dashboard.sign_in == "Google" && !signed;
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(t!("build-dashboard-sign-in")).size(16.0).strong().color(p.text));
                let line = if signed { t!("build-account-you-sign-in-with", email = dashboard.profile_email.clone(), host = dashboard.account.host()) }
                    else if google { t!("build-dashboard-you-sign-in-with-google") } else { t!("build-dashboard-you-use-fullapp-here") };
                ui.label(RichText::new(line).size(14.0).color(p.muted));
            });
            ui.add_space(12.0);
            if google {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 16.0, p.get(Role::BuildDashboardBadge));
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, "\u{f1a0}".to_string(), brands_font(16.0), Color32::WHITE);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(t!("build-dashboard-google")).size(13.0).strong().color(p.text));
                        ui.label(RichText::new(&dashboard.profile_email).size(12.0).color(p.muted));
                    });
                });
                ui.add_space(1.0);
                ui.label(RichText::new(t!("build-dashboard-sign-in-method")).size(12.0).color(p.muted));
                ui.add_space(9.0);
            }
            ui.horizontal(|ui| {
                let password = if signed { t!("build-account-change-password") } else { t!("build-dashboard-add-a-password") };
                if ui.add(egui::Button::new((lucide_label('\u{e0fd}', 15.0, p.text), RichText::new(password).size(13.0).color(p.text)))
                    .fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(6)
                    .min_size(vec2(148.0, 30.0))).clicked() {
                    dashboard.password_draft.clear();
                    dashboard.password_confirm.clear();
                    dashboard.password_old.clear();
                    dashboard.account.dialog_error = None;
                    dashboard.account_dialog = AccountDialog::Password;
                }
                let sign_in = dashboard.account.can_sign_in();
                let out = if sign_in { t!("build-account-sign-in") } else { t!("build-dashboard-sign-out") };
                if ui.add(egui::Button::new((lucide_label('\u{e048}', 15.0, p.text), RichText::new(out).size(13.0).color(p.text)))
                    .fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(6)
                    .min_size(vec2(106.0, 30.0))).clicked() {
                    if sign_in { account::sign_in_again(dashboard); } else { dashboard.account_dialog = AccountDialog::SignOut; }
                }
            });
            cloud_section(dashboard, editor, ui, p);

            ui.add_space(20.0);
            account_rule(ui, p);

            ui.add_space(20.0);
            ui.label(RichText::new(t!("build-dashboard-appearance")).size(16.0).strong().color(p.text));
            ui.label(RichText::new(t!("build-dashboard-appearance-intro")).size(14.0).color(p.muted));
            ui.add_space(12.0);
            let mut appearance = dashboard.appearance;
            let (system, light, dark) = (t!("system"), t!("build-dashboard-light"), t!("build-dashboard-dark"));
            if account_segment(ui, &mut appearance, &[(system.as_str(), Appearance::System), (light.as_str(), Appearance::Light), (dark.as_str(), Appearance::Dark)], p) {
                dashboard.appearance = appearance;
                dashboard.light = appearance.light(ui.ctx());
            }
            ui.add_space(24.0);
            account_rule(ui, p);

            ui.add_space(24.0);
            ui.label(RichText::new(t!("build-dashboard-interface-size")).size(16.0).strong().color(p.text));
            ui.label(RichText::new(t!("build-dashboard-interface-size-intro")).size(14.0).color(p.muted));
            ui.add_space(12.0);
            let mut size = dashboard.interface_size;
            let labels: Vec<String> = INTERFACE_SIZES.iter().map(|s| format!("{}%", (s * 100.0).round() as i32)).collect();
            let options: Vec<(&str, usize)> = labels.iter().enumerate().map(|(i, l)| (l.as_str(), i)).collect();
            if account_size_segment(ui, &mut size, &options, p) {
                dashboard.interface_size = size;
                ui.ctx().set_zoom_factor(INTERFACE_SIZES[size]);
            }
            ui.add_space(24.0);
            account_rule(ui, p);

            ui.add_space(24.0);
            ui.label(RichText::new(t!("build-dashboard-new-ui")).size(16.0).strong().color(p.text));
            ui.label(RichText::new(t!("build-dashboard-new-ui-intro")).size(14.0).color(p.muted));
            ui.add_space(12.0);
            let mut on = dashboard.new_ui;
            if account_bool_segment(ui, &mut on, &t!("build-dashboard-on"), &t!("build-dashboard-off"), p) {
                dashboard.new_ui = on;
                if !on { editor.toast(t!("build-dashboard-classic-ui")); }
            }
            ui.add_space(30.0);
        });
    });
    account_dialogs(dashboard, editor, ui.ctx());
}

fn account_rule(ui: &mut Ui, p: Palette) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(r.x_range(), r.center().y, Stroke::new(1.0, p.border));
}

fn lucide_label(glyph: char, size: f32, color: Color32) -> RichText {
    RichText::new(glyph.to_string()).font(lucide_font(size)).color(color)
}

fn account_segment(ui: &mut Ui, value: &mut Appearance, options: &[(&str, Appearance)], p: Palette) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (label, mode) in options {
            let on = *value == *mode;
            let (r, resp) = ui.allocate_exact_size(vec2(58.0, 28.0), Sense::click());
            if on { ui.painter().rect_filled(r, 14, Color32::WHITE); }
            ui.painter().text(r.center(), Align2::CENTER_CENTER, *label,
                FontId::proportional(12.5), if on { p.get(Role::BuildDashboardInk) } else { p.muted });
            if resp.clicked() && !on { *value = *mode; changed = true; }
        }
    });
    changed
}

fn account_size_segment(ui: &mut Ui, value: &mut usize, options: &[(&str, usize)], p: Palette) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (label, i) in options {
            let on = *value == *i;
            let (r, resp) = ui.allocate_exact_size(vec2(44.0, 28.0), Sense::click());
            if on { ui.painter().rect_filled(r, 14, Color32::WHITE); }
            ui.painter().text(r.center(), Align2::CENTER_CENTER, *label,
                FontId::proportional(12.0), if on { p.get(Role::BuildDashboardInk) } else { p.muted });
            if resp.clicked() && !on { *value = *i; changed = true; }
        }
    });
    changed
}

fn account_bool_segment(ui: &mut Ui, value: &mut bool, on: &str, off: &str, p: Palette) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (label, v) in [(on, true), (off, false)] {
            let selected = *value == v;
            let (r, resp) = ui.allocate_exact_size(vec2(44.0, 28.0), Sense::click());
            if selected { ui.painter().rect_filled(r, 14, Color32::WHITE); }
            ui.painter().text(r.center(), Align2::CENTER_CENTER, label,
                FontId::proportional(12.5), if selected { p.get(Role::BuildDashboardInk) } else { p.muted });
            if resp.clicked() && !selected { *value = v; changed = true; }
        }
    });
    changed
}

fn account_dialogs(dashboard: &mut Dashboard, editor: &mut Editor, ctx: &egui::Context) {
    let dialog = dashboard.account_dialog;
    if dialog == AccountDialog::None { return; }
    let light = dashboard.light;
    let p = Palette::new(light);
    let email = dashboard.profile_email.clone();
    let signed = dashboard.account.signed();
    let busy = dashboard.account.busy();
    let google = dashboard.sign_in == "Google" && !signed;
    let response = egui::Modal::new(egui::Id::new("account-dialog")).frame(
        egui::Frame::new().fill(p.surface).stroke(Stroke::new(1.0, p.border)).corner_radius(10).inner_margin(egui::Margin::same(20))
    ).show(ctx, |ui| {
        ui.set_width(408.0);
        let mut close = false;
        let mut confirm = false;
        match dialog {
            AccountDialog::Email if signed => {
                dialog_title(ui, &t!("build-dashboard-update-email"), &mut close, p);
                ui.add_space(10.0);
                ui.label(RichText::new(t!("build-account-update-email-intro")).size(13.0).color(p.muted));
                ui.add_space(14.0);
                ui.label(RichText::new(t!("build-dashboard-current-email")).size(12.0).color(p.muted));
                ui.add_sized([400.0, 32.0], egui::TextEdit::singleline(&mut email.clone()).interactive(false).vertical_align(egui::Align::Center));
                ui.add_space(10.0);
                ui.label(RichText::new(t!("build-dashboard-new-email")).size(12.0).color(p.muted));
                ui.add_sized([400.0, 32.0], egui::TextEdit::singleline(&mut dashboard.email_draft).hint_text(t!("build-dashboard-enter-new-email")).vertical_align(egui::Align::Center));
                ui.add_space(10.0);
                ui.label(RichText::new(t!("build-account-password")).size(12.0).color(p.muted));
                ui.add_sized([400.0, 32.0], egui::TextEdit::singleline(&mut dashboard.password_draft).password(true).vertical_align(egui::Align::Center));
                dialog_error(ui, dashboard.account.dialog_error.as_deref(), p);
                ui.add_space(16.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_enabled(!busy, egui::Button::new(RichText::new(t!("build-account-update-email")).color(p.get(Role::AccentText)).size(13.0)).fill(p.get(Role::Accent))).clicked() { confirm = true; }
                    ui.add_space(8.0);
                    if ui.add(egui::Button::new(t!("cancel")).frame(false)).clicked() { close = true; }
                    if busy { ui.add(egui::Spinner::new().size(14.0).color(p.muted)); }
                });
                if confirm {
                    dashboard.account.change_email(&dashboard.email_draft, &dashboard.password_draft, ui.ctx());
                }
            }
            AccountDialog::Password if signed => {
                dialog_title(ui, &t!("build-account-change-password"), &mut close, p);
                ui.add_space(10.0);
                ui.label(RichText::new(t!("build-account-change-password-intro", email = email.clone())).size(13.0).color(p.muted));
                ui.add_space(12.0);
                ui.label(RichText::new(t!("build-account-current-password")).size(12.0).color(p.muted));
                ui.add_sized([400.0, 32.0], egui::TextEdit::singleline(&mut dashboard.password_old).password(true).vertical_align(egui::Align::Center));
                ui.add_space(6.0);
                ui.label(RichText::new(t!("build-dashboard-new-password")).size(12.0).color(p.muted));
                ui.add_sized([400.0, 32.0], egui::TextEdit::singleline(&mut dashboard.password_draft).password(true).hint_text(t!("build-dashboard-at-least-8")).vertical_align(egui::Align::Center));
                ui.add_space(6.0);
                let long = dashboard.password_draft.chars().count() >= 8;
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                    ui.painter().circle_stroke(r.center(), 6.5, Stroke::new(1.0, if long { p.get(Role::Success) } else { p.muted }));
                    if long { paint_glyph(ui, r.center(), '\u{e06c}', 10.0, p.get(Role::Success)); }
                    ui.label(RichText::new(t!("build-dashboard-8-plus")).size(12.0).color(p.muted));
                });
                ui.add_space(6.0);
                ui.label(RichText::new(t!("build-dashboard-confirm-new-password")).size(12.0).color(p.muted));
                ui.add_sized([400.0, 32.0], egui::TextEdit::singleline(&mut dashboard.password_confirm).password(true).vertical_align(egui::Align::Center));
                dialog_error(ui, dashboard.account.dialog_error.as_deref(), p);
                ui.add_space(16.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_enabled(!busy, egui::Button::new(RichText::new(t!("build-account-change-password")).color(p.get(Role::AccentText)).size(13.0)).fill(p.get(Role::Accent))).clicked() { confirm = true; }
                    ui.add_space(8.0);
                    if ui.add(egui::Button::new(t!("cancel")).frame(false)).clicked() { close = true; }
                    if busy { ui.add(egui::Spinner::new().size(14.0).color(p.muted)); }
                });
                if confirm {
                    if dashboard.password_draft != dashboard.password_confirm { dashboard.account.dialog_error = Some(t!("build-account-passwords-differ")); }
                    else { dashboard.account.change_password(&dashboard.password_draft, &dashboard.password_old, ui.ctx()); }
                }
            }
            AccountDialog::Email => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t!("build-dashboard-update-email")).size(20.0).strong().color(p.text));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(lucide_label('\u{e1b2}', 14.0, p.muted)).frame(false)).clicked() { close = true; }
                    });
                });
                ui.add_space(10.0);
                ui.label(RichText::new(t!("build-dashboard-update-email-intro")).size(13.0).color(p.muted));
                ui.add_space(14.0);
                ui.label(RichText::new(t!("build-dashboard-current-email")).size(12.0).color(p.muted));
                ui.add_sized([400.0, 32.0], egui::TextEdit::singleline(&mut email.clone()).interactive(false).vertical_align(egui::Align::Center));
                ui.add_space(10.0);
                ui.label(RichText::new(t!("build-dashboard-new-email")).size(12.0).color(p.muted));
                ui.add_sized([400.0, 32.0], egui::TextEdit::singleline(&mut dashboard.email_draft).hint_text(t!("build-dashboard-enter-new-email")).vertical_align(egui::Align::Center));
                ui.add_space(12.0);
                if google {
                    ui.label(RichText::new(t!("build-dashboard-google-confirm")).size(13.0).color(p.muted));
                }
                ui.add_space(16.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(RichText::new(t!("build-dashboard-confirm-google-log-out")).color(p.get(Role::AccentText)).size(13.0)).fill(p.get(Role::Accent))).clicked() { confirm = true; }
                    ui.add_space(8.0);
                    if ui.add(egui::Button::new(t!("cancel")).frame(false)).clicked() { close = true; }
                });
                if confirm {
                    if dashboard.email_draft.trim().is_empty() { editor.toast(t!("build-dashboard-enter-a-new-email")); }
                    else {
                        dashboard.profile_email = dashboard.email_draft.trim().to_string();
                        editor.toast(t!("build-dashboard-email-changed"));
                        close = true;
                    }
                }
            }
            AccountDialog::Password => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t!("build-dashboard-add-a-password")).size(20.0).strong().color(p.text));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(lucide_label('\u{e1b2}', 14.0, p.muted)).frame(false)).clicked() { close = true; }
                    });
                });
                ui.add_space(10.0);
                ui.label(RichText::new(t!("build-dashboard-password-intro", email = email.clone())).size(13.0).color(p.muted));
                ui.add_space(12.0);
                ui.label(RichText::new(t!("build-dashboard-new-password")).size(12.0).color(p.muted));
                ui.add_sized([400.0, 32.0], egui::TextEdit::singleline(&mut dashboard.password_draft).password(true).hint_text(t!("build-dashboard-at-least-8")).vertical_align(egui::Align::Center));
                ui.add_space(6.0);
                let long = dashboard.password_draft.chars().count() >= 8;
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                    ui.painter().circle_stroke(r.center(), 6.5, Stroke::new(1.0, if long { p.get(Role::Success) } else { p.muted }));
                    if long { paint_glyph(ui, r.center(), '\u{e06c}', 10.0, p.get(Role::Success)); }
                    ui.label(RichText::new(t!("build-dashboard-8-plus")).size(12.0).color(p.muted));
                });
                ui.add_space(6.0);
                ui.label(RichText::new(t!("build-dashboard-confirm-new-password")).size(12.0).color(p.muted));
                ui.add_sized([400.0, 32.0], egui::TextEdit::singleline(&mut dashboard.password_confirm).password(true).vertical_align(egui::Align::Center));
                ui.add_space(16.0);
                let same = long && dashboard.password_draft == dashboard.password_confirm;
                if ui.add_sized([408.0, 30.0], egui::Button::new(RichText::new(t!("build-dashboard-confirm-google-add")).color(p.text).size(13.0))
                    .fill(p.background).stroke(Stroke::new(1.0, p.border))).clicked() {
                    if same { dashboard.sign_in = "Google".into(); editor.toast(t!("build-dashboard-password-added")); close = true; }
                    else { editor.toast(t!("build-dashboard-passwords-mismatch")); }
                }
                ui.add_space(4.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(t!("cancel")).frame(false)).clicked() { close = true; }
                });
            }
            AccountDialog::SignOut => {
                ui.label(RichText::new(t!("build-dashboard-sign-out")).size(18.0).strong().color(p.text));
                ui.add_space(8.0);
                ui.label(RichText::new(t!("build-dashboard-sign-out-question")).size(13.0).color(p.muted));
                ui.add_space(60.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(RichText::new(t!("build-dashboard-sign-out")).color(p.get(Role::AccentText))).fill(p.get(Role::Accent))).clicked() {
                        if signed { account::sign_out(dashboard, editor); }
                        else {
                            dashboard.page = Page::Projects;
                            editor.toast(t!("build-dashboard-signed-out"));
                        }
                        close = true;
                    }
                    ui.add_space(8.0);
                    if ui.add(egui::Button::new(t!("cancel")).frame(false)).clicked() { close = true; }
                });
            }
            AccountDialog::Billing => {
                ui.label(RichText::new(t!("build-dashboard-billing")).size(18.0).strong().color(p.text));
                ui.add_space(8.0);
                ui.label(RichText::new(t!("build-dashboard-billing-online")).size(13.0).color(p.muted));
                ui.add_space(16.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(t!("close")).frame(false)).clicked() { close = true; }
                });
            }
            AccountDialog::None => {}
        }
        if close { dashboard.account_dialog = AccountDialog::None; }
        if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) { dashboard.account_dialog = AccountDialog::None; }
    });
    if response.should_close() { dashboard.account_dialog = AccountDialog::None; }
}

fn dialog_title(ui: &mut Ui, title: &str, close: &mut bool, p: Palette) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(20.0).strong().color(p.text));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(egui::Button::new(lucide_label('\u{e1b2}', 14.0, p.muted)).frame(false)).clicked() { *close = true; }
        });
    });
}

fn dialog_error(ui: &mut Ui, error: Option<&str>, p: Palette) {
    if let Some(error) = error {
        ui.add_space(8.0);
        ui.add(egui::Label::new(RichText::new(error).size(12.5).color(p.get(Role::Danger))).wrap());
    }
}

fn top_bar(dashboard: &mut Dashboard, ui: &Ui, area: Rect, p: Palette) {
    let y = area.top() + 31.0;
    let items: [(char, &str, f32); 3] = [
        (glyph::HELP, "build-dashboard-help-support", 120.0),
        (if dashboard.light { glyph::MOON } else { glyph::SUN }, "build-dashboard-toggle-appearance", 84.0),
        (glyph::BELL, "build-dashboard-notifications", 49.0),
    ];
    for (g, key, from_right) in items {
        let label = tr(key);
        let r = Rect::from_center_size(pos2(area.right() - from_right, y), vec2(30.0, 30.0));
        let resp = ui.interact(r, egui::Id::new(("dashboard_top", key)), Sense::click()).on_hover_text(&label);
        if resp.hovered() { ui.painter().rect_filled(r, 8, p.selected); }
        paint_glyph(ui, r.center(), g, 16.0, p.muted);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
        if resp.clicked() {
            match key {
                "build-dashboard-help-support" => ui.ctx().open_url(egui::OpenUrl::new_tab("https://docs.flutterflow.io/")),
                "build-dashboard-toggle-appearance" => dashboard.light = !dashboard.light,
                _ => {}
            }
        }
        if key == "build-dashboard-notifications" {
            egui::Popup::menu(&resp).show(|ui| {
                ui.set_max_width(260.0);
                ui.label(RichText::new(&label).strong());
                ui.label(RichText::new(t!("build-dashboard-notifications-empty")).size(12.5).color(p.muted));
            });
        }
    }
}

fn pill(ui: &mut Ui, at: Rect, g: char, label: &str, p: Palette) -> egui::Response {
    let resp = ui.interact(at, egui::Id::new(("dashboard_pill", label)), Sense::click());
    ui.painter().rect(at, 16, if resp.hovered() { p.selected } else { p.background }, Stroke::new(1.0, p.border), StrokeKind::Inside);
    paint_glyph(ui, pos2(at.left() + 19.0, at.center().y), g, 14.0, p.muted);
    ui.painter().text(pos2(at.left() + 34.0, at.center().y), Align2::LEFT_CENTER, label, FontId::proportional(14.0), p.text);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    resp
}

fn pill_width(ui: &Ui, label: &str) -> f32 {
    ui.painter().layout_no_wrap(label.into(), FontId::proportional(14.0), Color32::WHITE).size().x + 47.0
}

fn hero(home_ai: &mut HomeAi, dashboard: &mut Dashboard, dialogs: &mut Dialogs, ui: &mut Ui, area: Rect, top: f32, p: Palette) -> f32 {
    let cx = area.center().x;
    ui.painter().text(pos2(cx, top + 130.0), Align2::CENTER_CENTER, t!("build-dashboard-what-should-we-build"), FontId::proportional(32.0), p.text);
    let width = COMPOSER_MAX_WIDTH.min(area.width() - 40.0);
    let composer = Rect::from_min_size(pos2(cx - width / 2.0, top + 174.0), vec2(width, 120.0));
    ui.painter().rect(composer, 20, p.surface, Stroke::new(1.0, p.border), StrokeKind::Inside);
    let edit_rect = Rect::from_min_max(composer.min + vec2(20.0, 16.0), pos2(composer.right() - 20.0, composer.top() + 72.0));
    ui.put(edit_rect, egui::TextEdit::multiline(&mut home_ai.prompt).id_salt("dashboard_prompt")
        .hint_text(RichText::new(t!("build-dashboard-describe-app")).color(p.muted).size(16.0))
        .font(FontId::proportional(16.0)).frame(false).desired_rows(2));
    let chip = Rect::from_min_size(pos2(composer.left() + 15.0, composer.top() + 78.0), vec2(167.0, 27.0));
    let chip_resp = ui.interact(chip, egui::Id::new("dashboard_examples"), Sense::click());
    ui.painter().rect(chip, 6, if chip_resp.hovered() { p.selected } else { p.surface }, Stroke::new(1.0, p.border), StrokeKind::Inside);
    paint_glyph(ui, pos2(chip.left() + 19.0, chip.center().y), glyph::IDEA, 13.0, p.muted);
    ui.painter().text(pos2(chip.left() + 34.0, chip.center().y), Align2::LEFT_CENTER, t!("build-dashboard-app-idea-examples"), FontId::proportional(14.0), p.text);
    chip_resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, t!("build-dashboard-app-idea-examples")));
    egui::Popup::menu(&chip_resp).show(|ui| {
        ui.label(RichText::new(t!("build-dashboard-try-one-of-these")).size(12.0).color(p.muted));
        for example in IDEA_EXAMPLES {
            if ui.button(*example).clicked() { home_ai.prompt = example.to_string(); ui.close(); }
        }
    });
    let send = Rect::from_center_size(pos2(composer.right() - 32.0, composer.top() + 92.0), vec2(34.0, 34.0));
    let ready = !home_ai.prompt.trim().is_empty();
    let send_resp = ui.interact(send, egui::Id::new("dashboard_send"), Sense::click()).on_hover_text(t!("build-dashboard-start-from-prompt"));
    ui.painter().circle_filled(send.center(), 17.0, if ready { p.get(Role::Accent) } else { p.get(Role::FormAccentDisabled) });
    paint_glyph(ui, send.center(), glyph::SEND, 15.0, if ready { p.get(Role::AccentText) } else { p.get(Role::BuildDashboardSendOffGlyph) });
    send_resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, t!("build-dashboard-start-from-prompt")));
    if send_resp.clicked() && ready { dashboard.ai_open = true; }
    let (a, b) = (t!("build-dashboard-start-from-template"), t!("build-dashboard-start-blank"));
    let (wa, wb) = (pill_width(ui, &a), pill_width(ui, &b));
    let left = cx - (wa + 13.0 + wb) / 2.0;
    let y = top + 327.0;
    if pill(ui, Rect::from_min_size(pos2(left, y - 16.0), vec2(wa, 32.0)), glyph::TEMPLATES, &a, p).clicked() {
        dashboard.page = Page::Templates;
    }
    if pill(ui, Rect::from_min_size(pos2(left + wa + 13.0, y - 16.0), vec2(wb, 32.0)), glyph::BLANK, &b, p).clicked() {
        dialogs.new_project = Some(NewProjectDialog { name: "My App".into(), template: 0 });
    }
    top + 343.0
}

pub const IDEA_EXAMPLES: &[&str] = &[
    "A music streaming app inspired by Spotify",
    "A language learning flashcard app",
    "A restaurant reservation app",
    "A real estate listing app like Zillow",
    "A local events discovery app",
];

const PROJECTS_MAX_WIDTH: f32 = 1056.0;
const SEARCH_HINT: &str = "build-dashboard-search-in-personal";

fn projects_page(app: &mut FlowApp, ui: &mut Ui, generating: bool, p: Palette, actions: &mut Actions) {
    let full = ui.max_rect();
    let content = Rect::from_center_size(full.center(), vec2((full.width() - 128.0).min(PROJECTS_MAX_WIDTH), full.height()));
    let indices = visible_projects(app);
    let cols = (((content.width() + CARD_GAP) / (320.0 + CARD_GAP)).floor() as usize).max(1);
    let rows = indices.len().div_ceil(cols);
    let body = if app.dashboard.list { rows.max(indices.len()) as f32 * LIST_ROW_HEIGHT } else { rows as f32 * (CARD_HEIGHT + CARD_GAP) };
    let height = 492.0 + body.max(120.0) + 64.0;
    let (area, _) = ui.allocate_exact_size(vec2(full.width(), height), Sense::hover());
    let width = (area.width() - 128.0).min(PROJECTS_MAX_WIDTH);
    let content = Rect::from_center_size(pos2(area.center().x, area.center().y), vec2(width, area.height()));
    hero(&mut app.home_ai, &mut app.dashboard, &mut app.dialogs, ui, area, area.top(), p);

    let y = area.top() + 447.0;
    let projects = t!("build-dashboard-projects");
    ui.painter().text(pos2(content.left(), y), Align2::LEFT_CENTER, &projects, bold(17.0), p.text);
    let w = ui.painter().layout_no_wrap(projects, bold(17.0), p.text).size().x;
    ui.painter().text(pos2(content.left() + w + 13.0, y), Align2::LEFT_CENTER, app.projects.len().to_string(), FontId::proportional(14.0), p.muted);
    if !app.unreadable_projects.is_empty() {
        let count = ui.painter().layout_no_wrap(app.projects.len().to_string(), FontId::proportional(14.0), p.muted).size().x;
        let n = app.unreadable_projects.len();
        let label = t!("build-dashboard-unreadable", n = n.to_string());
        let at = ui.painter().text(pos2(content.left() + w + 13.0 + count + 12.0, y), Align2::LEFT_CENTER, label, FontId::proportional(13.0), p.get(Role::IconDanger));
        let details: Vec<String> = app.unreadable_projects.iter().map(|(path, error)| format!("{}: {error}", path.display())).collect();
        ui.interact(at, egui::Id::new("dashboard_unreadable"), Sense::hover()).on_hover_text(details.join("\n\n"));
    }
    let toggle = Rect::from_min_max(pos2(content.right() - 66.0, y - 16.0), pos2(content.right(), y + 16.0));
    ui.painter().rect(toggle, 8, p.background, Stroke::new(1.0, p.border), StrokeKind::Inside);
    for (k, (g, key, list)) in [(glyph::GRID, "build-dashboard-grid-view", false), (glyph::LIST, "build-dashboard-list-view", true)].into_iter().enumerate() {
        let label = tr(key);
        let r = Rect::from_min_size(toggle.min + vec2(3.0 + 30.0 * k as f32, 3.0), vec2(30.0, 26.0));
        let resp = ui.interact(r, egui::Id::new(("dashboard_view", key)), Sense::click()).on_hover_text(&label);
        let on = app.dashboard.list == list;
        if on { ui.painter().rect_filled(r, 6, p.selected); }
        paint_glyph(ui, r.center(), g, 14.0, if on { p.text } else { p.muted });
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, &label));
        if resp.clicked() { app.dashboard.list = list; }
    }
    let search = Rect::from_min_max(pos2(toggle.left() - 12.0 - 317.0, y - 16.0), pos2(toggle.left() - 12.0, y + 16.0));
    ui.painter().rect(search, 8, p.background, Stroke::new(1.0, p.border), StrokeKind::Inside);
    paint_glyph(ui, pos2(search.left() + 19.0, y), glyph::SEARCH, 14.0, p.muted);
    ui.put(Rect::from_min_max(pos2(search.left() + 34.0, search.top() + 4.0), pos2(search.right() - 8.0, search.bottom() - 4.0)),
        egui::TextEdit::singleline(&mut app.dashboard.query).id_salt("dashboard_search").frame(false)
            .hint_text(RichText::new(tr(SEARCH_HINT)).color(p.muted)).font(FontId::proportional(14.0)).vertical_align(egui::Align::Center));
    let import_label = t!("build-dashboard-import-from-flutterflow");
    let import_w = ui.painter().layout_no_wrap(import_label.clone(), FontId::proportional(13.0), p.text).size().x + 22.0;
    let import = Rect::from_min_max(pos2(search.left() - 12.0 - import_w, y - 16.0), pos2(search.left() - 12.0, y + 16.0));
    let import_resp = ui.interact(import, egui::Id::new("dashboard_import_flutterflow"), Sense::click());
    ui.painter().rect(import, 8, if import_resp.hovered() { p.selected } else { p.surface }, Stroke::new(1.0, p.border), StrokeKind::Inside);
    ui.painter().text(import.center(), Align2::CENTER_CENTER, &import_label, FontId::proportional(13.0), p.text);
    import_resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &import_label));
    if import_resp.on_hover_text(t!("build-dashboard-import-from-flutterflow-tip")).clicked() {
        if let Some(path) = crate::studio::file_dialog::FileDialog::new().set_title(t!("build-dashboard-choose-yamls-archive")).add_filter(t!("build-dashboard-flutterflow-yamls"), &["zip"]).pick_file() {
            match crate::marketplace::import_flutterflow(&path) {
                Ok(done) => {
                    let r = done.report;
                    app.editor.toast(t!("build-dashboard-imported-templates", app = r.app_name.clone(), added = done.added.to_string(), pages = r.pages.to_string(), components = r.components.to_string())
                        + &(if r.unknown.is_empty() { String::new() } else { t!("build-dashboard-widget-types-kept", count = r.unknown.len().to_string()) }) + &r.code_summary() + &r.data.first().map(|d| format!("; {d}")).unwrap_or_default());
                    app.dashboard.template_source = 1;
                    app.dashboard.personal_templates = true;
                    app.dashboard.page = Page::Templates;
                }
                Err(e) => app.editor.toast(e),
            }
        }
    }

    ui.painter().line_segment([pos2(content.left(), area.top() + 475.5), pos2(content.right(), area.top() + 475.5)], Stroke::new(1.0, p.border));

    let top = area.top() + 492.0;
    if indices.is_empty() {
        let text = if app.projects.is_empty() { t!("build-dashboard-create-first-project") } else { t!("build-dashboard-no-projects-match") };
        ui.painter().text(pos2(content.center().x, top + 60.0), Align2::CENTER_CENTER, text, bold(16.0), p.text);
        return;
    }
    if app.dashboard.list {
        for (k, &i) in indices.iter().enumerate() {
            let r = Rect::from_min_size(pos2(content.left(), top - 1.0 + k as f32 * LIST_ROW_HEIGHT), vec2(content.width(), LIST_ROW_HEIGHT));
            project_row(app, ui, r, i, generating, p, actions);
        }
    } else {
        let card_w = (content.width() - (cols - 1) as f32 * CARD_GAP) / cols as f32;
        for (k, &i) in indices.iter().enumerate() {
            let r = Rect::from_min_size(pos2(content.left() + (k % cols) as f32 * (card_w + CARD_GAP), top + (k / cols) as f32 * (CARD_HEIGHT + CARD_GAP)), vec2(card_w, CARD_HEIGHT));
            project_card(app, ui, r, i, generating, p, actions);
        }
    }
}

fn project_icon(ui: &Ui, r: Rect, p: Palette) {
    ui.painter().rect_filled(r, 8, Color32::BLACK);
    crate::brand::paint_mark(ui.painter(), r.shrink(r.width() * 0.24), p.get(Role::BuildDashboardMark));
}

fn sharing_label(ui: &Ui, right_center: egui::Pos2, p: Palette) -> f32 {
    let galley = ui.painter().layout_no_wrap(t!("build-dashboard-personal"), FontId::proportional(13.0), p.muted);
    let w = galley.size().x;
    ui.painter().galley(pos2(right_center.x - w, right_center.y - galley.size().y / 2.0), galley, p.muted);
    paint_glyph(ui, pos2(right_center.x - w - 10.0, right_center.y), glyph::PERSONAL, 12.0, p.muted);
    w + 18.0
}

fn avatar(ui: &Ui, at: egui::Pos2, name: &str, p: Palette) {
    ui.painter().circle_filled(at, 8.0, p.get(Role::BuildDashboardAvatarTeal));
    ui.painter().text(at, Align2::CENTER_CENTER, initials(name).chars().next().unwrap_or('Y').to_string(), bold(9.0), Color32::WHITE);
}

fn pinned(app: &FlowApp, i: usize) -> bool {
    app.dashboard.store.as_ref().is_some_and(|s| s.pinned.contains(&app.projects[i].path.display().to_string()))
}

fn project_card(app: &FlowApp, ui: &mut Ui, r: Rect, i: usize, generating: bool, p: Palette, actions: &mut Actions) {
    let project = &app.projects[i].project;
    let response = ui.interact(r, egui::Id::new(("project_card", i)), Sense::click());
    ui.painter().rect(r, 10, p.surface, Stroke::new(1.0, if response.hovered() { p.muted.gamma_multiply(0.5) } else { p.border }), StrokeKind::Inside);
    project_icon(ui, Rect::from_min_size(r.min + vec2(17.0, 17.0), vec2(36.0, 36.0)), p);
    let name_clip = ui.painter().with_clip_rect(Rect::from_min_max(r.min, pos2(r.right() - 17.0, r.top() + 60.0)));
    name_clip.text(r.min + vec2(65.0, 26.0), Align2::LEFT_CENTER, &project.name, bold(15.0), p.text);
    ui.painter().text(r.min + vec2(65.0, 45.0), Align2::LEFT_CENTER, crate::studio::project_meta_line(project.updated), FontId::proportional(13.0), p.muted);
    if pinned(app, i) {
        paint_glyph(ui, pos2(r.right() - 26.0, r.top() + 26.0), glyph::PIN, 13.0, p.muted);
    }
    ui.painter().line_segment([pos2(r.left() + 17.0, r.top() + 104.5), pos2(r.right() - 17.0, r.top() + 104.5)], Stroke::new(1.0, p.border));
    avatar(ui, pos2(r.left() + 27.0, r.top() + 123.0), &app.dashboard.profile_name, p);
    sharing_label(ui, pos2(r.right() - 17.0, r.top() + 123.0), p);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, project.name.clone()));
    if response.clicked() { actions.open = Some(i); }
    response.context_menu(|ui| project_menu(ui, app, i, generating, actions));
}

fn project_row(app: &FlowApp, ui: &mut Ui, r: Rect, i: usize, generating: bool, p: Palette, actions: &mut Actions) {
    let project = &app.projects[i].project;
    let response = ui.interact(r, egui::Id::new(("project_row", i)), Sense::click());
    if response.hovered() { ui.painter().rect_filled(r, 6, p.surface); }
    project_icon(ui, Rect::from_min_size(pos2(r.left() + 12.0, r.center().y - 18.0), vec2(36.0, 36.0)), p);
    ui.painter().text(pos2(r.left() + 60.0, r.center().y - 9.0), Align2::LEFT_CENTER, &project.name, bold(15.0), p.text);
    ui.painter().text(pos2(r.left() + 60.0, r.center().y + 10.0), Align2::LEFT_CENTER, crate::studio::project_meta_line(project.updated), FontId::proportional(13.0), p.muted);
    avatar(ui, pos2(r.right() - 66.0, r.center().y), &app.dashboard.profile_name, p);
    sharing_label(ui, pos2(r.right() - 88.0, r.center().y), p);
    ui.painter().line_segment([pos2(r.left(), r.bottom() - 0.5), pos2(r.right(), r.bottom() - 0.5)], Stroke::new(1.0, p.border));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, project.name.clone()));
    if response.clicked() { actions.open = Some(i); }
    response.context_menu(|ui| project_menu(ui, app, i, generating, actions));
}

fn page_header(ui: &Ui, area: Rect, title: &str, subtitle: &str, p: Palette) {
    ui.painter().text(pos2(area.left() + 32.0, area.top() + 110.0), Align2::LEFT_CENTER, title, bold(26.0), p.text);
    ui.painter().text(pos2(area.left() + 32.0, area.top() + 144.0), Align2::LEFT_CENTER, subtitle, FontId::proportional(14.0), p.muted);
}

fn templates_page(app: &mut FlowApp, ui: &mut Ui, p: Palette) {
    if app.dashboard.personal_templates {
        ui.add_space(54.0);
        if ui.button(t!("build-dashboard-back-to-templates")).clicked() { app.dashboard.personal_templates = false; }
        personal_templates_page(app, ui, p);
    } else {
        crate::marketplace::template_page::show(app, ui, p);
    }
}

fn personal_templates_page(app: &mut FlowApp, ui: &mut Ui, p: Palette) {
    use crate::marketplace::{self as market, ItemKind};
    let full = ui.max_rect();
    let kinds = [ItemKind::App, ItemKind::Page, ItemKind::Component, ItemKind::Element];
    let sources = market::sources();
    let kind = kinds[app.dashboard.template_kind.min(3)];
    let source = sources[app.dashboard.template_source.min(sources.len() - 1)];
    let items = market::find(&market::cached(), kind, source, &app.dashboard.template_query);
    let width = full.width() - 64.0;
    let cols = (((width + 16.0) / (284.0 + 16.0)).floor() as usize).max(1);
    let rows = items.len().div_ceil(cols).max(1);
    let (area, _) = ui.allocate_exact_size(vec2(full.width(), 360.0 + rows as f32 * 252.0 + 40.0), Sense::hover());
    page_header(ui, area, &t!("build-dashboard-templates"), &t!("build-dashboard-personal-templates-intro"), p);
    let search = Rect::from_min_max(pos2(area.left() + 32.0, area.top() + 177.0), pos2(area.left() + 412.0, area.top() + 209.0));
    ui.painter().rect(search, 8, p.background, Stroke::new(1.0, p.border), StrokeKind::Inside);
    paint_glyph(ui, pos2(search.left() + 19.0, search.center().y), glyph::SEARCH, 14.0, p.muted);
    ui.put(Rect::from_min_max(pos2(search.left() + 34.0, search.top() + 4.0), pos2(search.right() - 8.0, search.bottom() - 4.0)),
        egui::TextEdit::singleline(&mut app.dashboard.template_query).id_salt("dashboard_template_search").frame(false)
            .hint_text(RichText::new(t!("build-dashboard-search-templates")).color(p.muted)).font(FontId::proportional(15.0)).vertical_align(egui::Align::Center));
    let mut x = search.right() + 16.0;
    let mut button = |ui: &mut Ui, label: &str, tip: &str| -> bool {
        let w = ui.painter().layout_no_wrap(label.into(), FontId::proportional(13.5), p.text).size().x + 24.0;
        let r = Rect::from_min_size(pos2(x, search.top()), vec2(w, search.height()));
        x += w + 8.0;
        let resp = ui.interact(r, egui::Id::new(("dashboard_template_button", label)), Sense::click());
        ui.painter().rect(r, 8, if resp.hovered() { p.selected } else { p.surface }, Stroke::new(1.0, p.border), StrokeKind::Inside);
        ui.painter().text(r.center(), Align2::CENTER_CENTER, label, FontId::proportional(13.5), p.text);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
        resp.on_hover_text(tip).clicked()
    };
    if button(ui, &t!("build-dashboard-import-from-flutterflow"), &t!("build-dashboard-import-from-flutterflow-tip")) {
        if let Some(path) = crate::studio::file_dialog::FileDialog::new().set_title(t!("build-dashboard-choose-yamls-archive")).add_filter(t!("build-dashboard-flutterflow-yamls"), &["zip"]).pick_file() {
            match crate::marketplace::import_flutterflow(&path) {
                Ok(done) => {
                    let r = done.report;
                    app.editor.toast(t!("build-dashboard-imported-templates", app = r.app_name.clone(), added = done.added.to_string(), pages = r.pages.to_string(), components = r.components.to_string())
                        + &(if r.unknown.is_empty() { String::new() } else { t!("build-dashboard-widget-types-kept", count = r.unknown.len().to_string()) }) + &r.code_summary() + &r.data.first().map(|d| format!("; {d}")).unwrap_or_default());
                    app.dashboard.template_source = 1;
                }
                Err(e) => app.editor.toast(e),
            }
        }
    }
    if button(ui, &t!("build-dashboard-import-template-file"), &t!("build-dashboard-import-template-file-tip")) {
        if let Some(path) = crate::studio::file_dialog::FileDialog::new().add_filter(t!("build-dashboard-templates"), &["json"]).pick_file() {
            match market::import_file_into(&market::library_file(), &path) { Ok(n) => app.editor.toast(t!("build-dashboard-imported-n-templates", n = n.to_string())), Err(e) => app.editor.toast(e) }
        }
    }
    if button(ui, &t!("build-dashboard-export-my-templates"), &t!("build-dashboard-export-my-templates-tip")) {
        let mine: Vec<_> = market::load_library(&market::library_file());
        if mine.is_empty() { app.editor.toast(t!("build-dashboard-no-own-templates")); }
        else if let Some(path) = crate::studio::file_dialog::FileDialog::new().set_file_name("templates.json").save_file() {
            match market::export_to(&path, &mine) { Ok(n) => app.editor.toast(t!("build-dashboard-exported-n-templates", n = n.to_string())), Err(e) => app.editor.toast(e) }
        }
    }
    let mut tx = area.left() + 32.0;
    for (i, k) in kinds.iter().enumerate() {
        let label = k.label();
        let w = ui.painter().layout_no_wrap(label.into(), FontId::proportional(15.0), p.text).size().x + 24.0;
        let r = Rect::from_min_size(pos2(tx, area.top() + 228.0), vec2(w, 32.0));
        let resp = ui.interact(r, egui::Id::new(("dashboard_template_kind", i)), Sense::click());
        let on = app.dashboard.template_kind == i;
        ui.painter().text(r.center(), Align2::CENTER_CENTER, label, FontId::proportional(15.0), if on { p.text } else { p.muted });
        if on { ui.painter().line_segment([pos2(r.left(), r.bottom()), pos2(r.right(), r.bottom())], Stroke::new(2.0, p.text)); }
        if resp.clicked() { app.dashboard.template_kind = i; }
        tx += w;
    }
    ui.painter().line_segment([pos2(area.left() + 32.0, area.top() + 260.5), pos2(area.right() - 32.0, area.top() + 260.5)], Stroke::new(1.0, p.selected));
    let mut cx = area.left() + 32.0;
    for (i, label) in sources.iter().enumerate() {
        let w = ui.painter().layout_no_wrap((*label).into(), FontId::proportional(13.0), p.text).size().x + 22.0;
        let r = Rect::from_min_size(pos2(cx, area.top() + 276.0), vec2(w, 28.0));
        let resp = ui.interact(r, egui::Id::new(("dashboard_template_source", i)), Sense::click());
        let on = app.dashboard.template_source == i;
        ui.painter().rect(r, 14, if on { p.selected } else { p.background }, Stroke::new(1.0, p.border), StrokeKind::Inside);
        ui.painter().text(r.center(), Align2::CENTER_CENTER, *label, FontId::proportional(13.0), if on { p.text } else { p.muted });
        if resp.clicked() { app.dashboard.template_source = i; }
        cx += w + 8.0;
    }
    if items.is_empty() {
        let message = if source == market::FROM_FLUTTERFLOW || market::find(&market::cached(), kind, market::FROM_FLUTTERFLOW, "").is_empty() && source == "All" {
            t!("build-dashboard-nothing-here-yet")
        } else { t!("build-dashboard-no-templates-match") };
        ui.painter().text(pos2(area.left() + 32.0, area.top() + 340.0), Align2::LEFT_CENTER, message, FontId::proportional(14.0), p.muted);
    }
    let mut used = None;
    for (k, item) in items.iter().enumerate() {
        let r = Rect::from_min_size(pos2(area.left() + 32.0 + (k % cols) as f32 * 300.0, area.top() + 320.0 + (k / cols) as f32 * 252.0), vec2(284.0, 236.0));
        let resp = ui.interact(r, egui::Id::new(("dashboard_template", &item.id)), Sense::click());
        ui.painter().rect(r, 10, p.surface, Stroke::new(1.0, if resp.hovered() { p.muted.gamma_multiply(0.5) } else { p.border }), StrokeKind::Inside);
        let thumb = Rect::from_min_max(r.min + vec2(8.0, 8.0), pos2(r.right() - 8.0, r.top() + 176.0));
        ui.painter().rect_filled(thumb, 8, p.background);
        market::draw_preview(ui.painter(), thumb, item, &app.editor.project.theme, app.editor.time);
        ui.painter().text(pos2(r.left() + 12.0, r.top() + 194.0), Align2::LEFT_CENTER, &item.name, bold(15.0), p.text);
        ui.painter().text(pos2(r.left() + 12.0, r.top() + 216.0), Align2::LEFT_CENTER, if item.group == item.source { item.source.clone() } else { format!("{} · {}", item.group, item.source) }, FontId::proportional(13.0), p.muted);
        let what = if kind == ItemKind::App { t!("build-dashboard-opens-as-new-project") } else { t!("build-dashboard-adds-it-to", project = app.editor.project.name.clone()) };
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, item.name.clone()));
        let resp = resp.on_hover_text(format!("{}\n{what}", item.description));
        if item.source != market::BUILT_IN && !item.id.starts_with(&format!("{}:Saved:", market::MINE)) {
            resp.context_menu(|ui| {
                if ui.button(t!("build-dashboard-remove-from-my-templates")).clicked() {
                    let _ = market::remove_from(&market::library_file(), &item.id);
                    ui.close();
                }
            });
        }
        if resp.clicked() { used = Some(item.clone()); }
    }
    let Some(item) = used else { return };
    match item.kind {
        ItemKind::App => {
            let names: Vec<String> = app.projects.iter().map(|e| e.project.name.clone()).collect();
            let name = (1..).map(|i| if i == 1 { item.name.clone() } else { format!("{} {i}", item.name) }).find(|n| !names.contains(n)).unwrap_or(item.name.clone());
            if let Some(project) = item.project(&name) {
                let path = projects_dir().join(format!("{}-{}.json", crate::core::model::package_for(&name), (app.editor.time * 1000.0) as u64 + app.projects.len() as u64));
                app.open_project(project, Some(path));
                app.editor.save();
            }
        }
        ItemKind::Page => {
            let name = crate::core::document_names::unique(&app.editor.project, &item.name.replace(' ', ""), "Page", true);
            if let Some(page) = item.page(&name) {
                item.bring_components(app.editor.project.scope());
                let id = page.id;
                app.editor.project.scope().pages.push(page);
                app.editor.editing = Editing::Page(id);
                app.editor.selected = None;
                app.view = View::Editor;
                app.editor.toast(t!("build-dashboard-added-page", name = name.clone(), project = app.editor.project.name.clone()));
            }
        }
        ItemKind::Component => {
            let name = crate::core::document_names::unique(&app.editor.project, &item.name.replace(' ', ""), "Component", false);
            if let Some(id) = market::new_component(&item, app.editor.project.scope(), &name) {
                app.editor.editing = Editing::Component(id);
                app.editor.selected = None;
                app.view = View::Editor;
                app.editor.toast(t!("build-dashboard-added-component", name = name.clone(), project = app.editor.project.name.clone()));
            }
        }
        ItemKind::Element => {
            if let Some(node) = item.node() {
                item.bring_components(app.editor.project.scope());
                app.view = View::Editor;
                app.editor.insert_node(node, None);
                app.editor.toast(t!("build-dashboard-added-item", name = item.name.clone(), project = app.editor.project.name.clone()));
            }
        }
    }
}

fn resources_page(app: &mut FlowApp, ui: &mut Ui, p: Palette) {
    let full = ui.max_rect();
    let (area, _) = ui.allocate_exact_size(vec2(full.width(), 730.0), Sense::hover());
    let resources = t!("build-dashboard-resources");
    page_header(ui, area, &resources, &t!("build-dashboard-resources-intro"), p);
    let left = area.left() + 32.0;
    let right = area.right() - 32.0;
    let tab_w = ui.painter().layout_no_wrap(resources.clone(), FontId::proportional(15.0), p.text).size().x + 24.0;
    ui.painter().text(pos2(left + 12.0, area.top() + 198.0), Align2::LEFT_CENTER, resources, FontId::proportional(15.0), p.text);
    let changelog = Rect::from_min_size(pos2(left + tab_w, area.top() + 182.0), vec2(100.0, 32.0));
    ui.painter().text(pos2(changelog.left() + 12.0, area.top() + 198.0), Align2::LEFT_CENTER, t!("build-dashboard-changelog"), FontId::proportional(15.0), p.muted);
    if ui.interact(changelog, egui::Id::new("dashboard_changelog"), Sense::click()).on_hover_text(t!("build-dashboard-open-in-browser")).clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(crate::brand::RELEASES));
    }
    ui.painter().line_segment([pos2(left, area.top() + 218.5), pos2(right, area.top() + 218.5)], Stroke::new(1.0, p.selected));
    ui.painter().line_segment([pos2(left, area.top() + 217.0), pos2(left + tab_w, area.top() + 217.0)], Stroke::new(2.0, p.text));
    enum Destination { Page(Page), Url(&'static str) }
    let groups: [(&str, f32, [(char, &str, &str, &str, Destination); 3]); 2] = [
        ("build-dashboard-learn", 251.0, [
            (glyph::BOOK, "build-dashboard-res-projects-kind", "build-dashboard-res-projects-name", "build-dashboard-res-projects-text", Destination::Page(Page::Projects)),
            (glyph::TEMPLATES, "build-dashboard-res-templates-kind", "build-dashboard-res-templates-name", "build-dashboard-res-templates-text", Destination::Page(Page::Templates)),
            (glyph::PROJECTS, "build-dashboard-res-account-kind", "build-dashboard-res-account-name", "build-dashboard-res-account-text", Destination::Page(Page::Account)),
        ]),
        ("build-dashboard-help-and-tools", 499.0, [
            (glyph::SUPPORT, "build-dashboard-res-docs-kind", "build-dashboard-res-docs-name", "build-dashboard-res-docs-text", Destination::Url(crate::brand::REPOSITORY)),
            (glyph::FORUM, "build-dashboard-res-support-kind", "build-dashboard-res-support-name", "build-dashboard-res-support-text", Destination::Url(crate::brand::ISSUES)),
            (glyph::DESKTOP, "build-dashboard-res-download-kind", "build-dashboard-res-download-name", "build-dashboard-res-download-text", Destination::Url(crate::brand::RELEASES)),
        ]),
    ];
    let card_w = (right - left - 32.0) / 3.0;
    let mut goto = None;
    for (title_key, y, cards) in groups {
        ui.painter().text(pos2(left, area.top() + y), Align2::LEFT_CENTER, tr(title_key).to_uppercase(), FontId::proportional(12.0), p.muted);
        let height = if title_key == "build-dashboard-learn" { 186.0 } else { 166.0 };
        for (k, (g, kind, name_key, text, destination)) in cards.into_iter().enumerate() {
            let (kind, name, text) = (tr(kind), tr(name_key), tr(text));
            let r = Rect::from_min_size(pos2(left + k as f32 * (card_w + 16.0), area.top() + y + 21.0), vec2(card_w, height));
            let resp = ui.interact(r, egui::Id::new(("dashboard_resource", name_key)), Sense::click());
            ui.painter().rect(r, 10, p.surface, Stroke::new(1.0, p.border), StrokeKind::Inside);
            let tile = Rect::from_center_size(r.min + vec2(45.0, 44.0), vec2(40.0, 40.0));
            ui.painter().rect(tile, 8, p.selected, Stroke::new(1.0, p.border), StrokeKind::Inside);
            paint_glyph(ui, tile.center(), g, 15.0, p.text);
            ui.painter().text(r.min + vec2(25.0, 89.0), Align2::LEFT_CENTER, kind.to_uppercase(), FontId::proportional(12.0), p.muted);
            let nw = ui.painter().layout_no_wrap(name.clone(), bold(17.0), p.text).size().x;
            ui.painter().text(r.min + vec2(25.0, 111.0), Align2::LEFT_CENTER, &name, bold(17.0), p.text);
            paint_glyph(ui, r.min + vec2(25.0 + nw + 14.0, 111.0), glyph::EXTERNAL, 13.0, p.muted);
            let job = egui::text::LayoutJob::simple(text, FontId::proportional(14.0), p.muted, r.width() - 50.0);
            ui.painter().galley(r.min + vec2(25.0, 125.0), ui.painter().layout_job(job), p.muted);
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
            if resp.on_hover_text(t!("build-dashboard-open-in-browser")).clicked() {
                match destination {
                    Destination::Page(page) => goto = Some(page),
                    Destination::Url(url) => { ui.ctx().open_url(egui::OpenUrl::new_tab(url)); }
                }
            }
        }
    }
    if let Some(page) = goto {
        app.dashboard.page = page;
    }
}

pub fn show(app: &mut FlowApp, ctx: &egui::Context) {
    let generating = *app.ai.running.lock().unwrap();
    app.dashboard.project_count = app.projects.len();
    if !cfg!(test) {
        app.dashboard.update.auto_check(ctx);
    }
    if app.dashboard.update.poll(ctx) == update::Action::Restart {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
    let p = Palette::new(app.dashboard.light);
    if app.dashboard.store.is_none() {
        app.dashboard.store = Some(if app.offline { Store::default() } else { Store::load() });
    }
    let mut actions = Actions::default();
    if app.dashboard.page == Page::TemplateDetail {
        egui::CentralPanel::default().frame(egui::Frame::new().fill(p.background)).show(ctx, |ui| {
            p.style(ui, app.dashboard.light);
            let id = app.dashboard.marketplace.detail_id();
            egui::ScrollArea::vertical().id_salt(("template-detail", id)).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                crate::marketplace::template_page::show(app, ui, p);
            });
        });
        return;
    }
    egui::SidePanel::left("dash_side").exact_width(SIDEBAR_WIDTH - 1.0).resizable(false)
        .show_separator_line(false)
        .frame(egui::Frame::new().fill(p.background).inner_margin(egui::Margin { left: 16, right: 17, top: 0, bottom: 14 })).show(ctx, |ui| {
        p.style(ui, app.dashboard.light);
        sidebar(app, ui, p, &mut actions);
        let r = ui.max_rect();
        ui.painter().line_segment([pos2(r.right() + 16.5, 0.0), pos2(r.right() + 16.5, ctx.content_rect().bottom())], Stroke::new(1.0, p.get(Role::BuildDashboardSidebarLine)));
    });
    let band = Rect::from_min_size(pos2(0.0, 0.0), vec2(ctx.content_rect().width(), 48.0));
    egui::Area::new(egui::Id::new("dashboard_title_band")).order(egui::Order::Background).fixed_pos(band.min).show(ctx, |ui| {
        let drag = ui.interact(band, egui::Id::new("dashboard_title_drag"), Sense::click_and_drag());
        if drag.double_clicked() { fullapp_platform::native_window::title_double_click(ctx); }
        else if drag.drag_started() { ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag); }
    });
    egui::CentralPanel::default().frame(egui::Frame::new().fill(p.background)).show(ctx, |ui| {
        p.style(ui, app.dashboard.light);
        let area = ui.max_rect();
        egui::ScrollArea::vertical().id_salt(if app.dashboard.page == Page::Templates { "dashboard_templates" } else { "dashboard_projects" }).show(ui, |ui| {
            ui.set_min_width(area.width());
            match app.dashboard.page {
                Page::Projects => projects_page(app, ui, generating, p, &mut actions),
                Page::Templates => templates_page(app, ui, p),
                Page::TemplateDetail => unreachable!(),
                Page::Resources => resources_page(app, ui, p),
                Page::Account => account_page(&mut app.dashboard, &mut app.editor, ui, p),
                Page::Billing => billing_page(&mut app.dashboard, &mut app.editor, ui, p),
            }
        });
        top_bar(&mut app.dashboard, ui, area, p);
    });
    let mut store = app.dashboard.store.clone().unwrap_or_default();
    let mut changed = false;
    if let Some(i) = actions.pin {
        let path = app.projects[i].path.display().to_string();
        if let Some(k) = store.pinned.iter().position(|p| *p == path) { store.pinned.remove(k); } else { store.pinned.push(path); }
        changed = true;
    }
    if let Some((i, tag)) = actions.tag {
        let tags = store.project_tags.entry(app.projects[i].path.display().to_string()).or_default();
        if let Some(k) = tags.iter().position(|t| *t == tag) { tags.remove(k); } else { tags.push(tag); }
        changed = true;
    }
    if let Some(i) = actions.open {
        if generating { app.toast(t!("build-dashboard-ai-running")); }
        else {
            store.opened(&app.projects[i].path.display().to_string(), crate::studio::now_secs_pub());
            changed = true;
            let e = &app.projects[i];
            app.open_project(e.project.clone(), Some(e.path.clone()));
        }
    }
    if changed {
        if !app.offline && !cfg!(test) { store.save(); }
        app.dashboard.store = Some(store);
    }
    if let Some(i) = actions.duplicate {
        let entry = &app.projects[i];
        if let Err(error) = project_files::duplicate(entry) { app.toast(t!("build-dashboard-could-not-duplicate", error = error.to_string())); }
        app.reload_projects();
    }
    if let Some(i) = actions.delete {
        if let Err(error) = project_files::delete(&app.projects[i].path) { app.toast(t!("build-dashboard-could-not-delete", error = error.to_string())); }
        app.reload_projects();
    }
    if app.dashboard.ai_open {
        let mut open = true;
        egui::Window::new(t!("build-dashboard-build-with-ai")).id(egui::Id::new("home_ai_composer")).open(&mut open)
            .default_width(750.0).resizable(false).collapsible(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .max_height((ctx.content_rect().height() - 80.0).max(300.0)).vscroll(true).show(ctx, |ui| {
                crate::ai::home::composer(app, ui);
            });
        app.dashboard.ai_open = open;
    }
    crate::ai::home::setup_window(&mut app.local, &mut app.ai, &mut app.home_ai, &mut app.editor, ctx);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::audit::ui_test;

    fn fixture(ctx: &egui::Context) -> FlowApp {
        let mut app = FlowApp::for_test_sample(ctx);
        app.view = View::Dashboard;
        app.ai.checked = true;
        app.dashboard.store = Some(Store::default());
        app.projects = crate::core::model::PROJECT_TEMPLATES.iter().map(|name| ProjectEntry {
            path: format!("{name}.json").into(), project: crate::core::model::project_from_template(name, name),
        }).collect();
        app
    }

    #[test]
    fn project_home_follows_the_original_and_opens_projects() {
        for size in [[1100.0, 700.0], [1440.0, 868.0]] {
            let ctx = egui::Context::default();
            let mut app = fixture(&ctx);
            app.home_ai.prompt = IDEA_EXAMPLES[0].into();
            ui_test::click(&ctx, &mut app, size, "\u{e04a}");
            assert!(app.dashboard.ai_open);
            app.dashboard.ai_open = false;
            ui_test::click(&ctx, &mut app, size, "Start blank");
            assert!(app.dialogs.new_project.is_some());
            app.dialogs.new_project = None;
            ui_test::click(&ctx, &mut app, size, &tr(SEARCH_HINT));
            ui_test::frame(&ctx, &mut app, size, vec![egui::Event::Text("TRAVEL".into())]);
            assert_eq!(app.dashboard.query, "TRAVEL");
            assert_eq!(visible_projects(&app).len(), 1);
            ui_test::click(&ctx, &mut app, size, "Travel App");
            assert!(app.view == View::Editor);
            assert_eq!(app.project.name, "Travel App");
            assert_eq!(app.dashboard.store.as_ref().unwrap().recent_paths(), vec!["Travel App.json".to_string()]);
        }
    }

    #[test]
    fn sidebar_pages_tags_and_pins() {
        let size = [1440.0, 868.0];
        let ctx = egui::Context::default();
        let mut app = fixture(&ctx);
        ui_test::click(&ctx, &mut app, size, "Templates");
        assert_eq!(app.dashboard.page, Page::Templates);
        ui_test::click(&ctx, &mut app, size, "Resources");
        assert_eq!(app.dashboard.page, Page::Resources);
        ui_test::click(&ctx, &mut app, size, "Projects");
        assert_eq!(app.dashboard.page, Page::Projects);
        let mut store = Store::default();
        store.tags.push("Clients".into());
        store.project_tags.insert("Shop.json".into(), vec!["Clients".into()]);
        store.pinned.push("Shop.json".into());
        app.dashboard.store = Some(store);
        ui_test::click(&ctx, &mut app, size, "Clients");
        assert_eq!(app.dashboard.tag_filter.as_deref(), Some("Clients"));
        let shown: Vec<_> = visible_projects(&app).into_iter().map(|i| app.projects[i].project.name.clone()).collect();
        assert_eq!(shown, vec!["Shop".to_string()]);
        ui_test::frame(&ctx, &mut app, size, vec![]);
        let out = ui_test::frame(&ctx, &mut app, size, vec![]);
        let texts: Vec<String> = out.shapes.iter().filter_map(|s| match &s.shape { egui::Shape::Text(t) => Some(t.galley.job.text.clone()), _ => None }).collect();
        assert!(!texts.iter().any(|t| t == "No pinned projects yet"));
        assert!(texts.iter().any(|t| t == "What should we build?"));
    }

    #[test]
    fn the_bottom_left_row_opens_the_user_menu() {
        let size = [1440.0, 868.0];
        let ctx = egui::Context::default();
        let mut app = fixture(&ctx);
        app.dashboard.profile_name = "Mabza".into();
        app.dashboard.profile_email = "mabza@example.com".into();
        ui_test::click(&ctx, &mut app, size, "Mabza");
        assert!(app.dashboard.user_menu, "the click must leave the menu open");
        let out = ui_test::frame(&ctx, &mut app, size, vec![]);
        let texts: Vec<String> = out.shapes.iter().filter_map(|s| match &s.shape { egui::Shape::Text(t) => Some(t.galley.job.text.clone()), _ => None }).collect();
        assert!(texts.iter().any(|t| *t == tr("build-dashboard-account-settings")), "{texts:?}");
        assert!(texts.iter().any(|t| *t == tr("build-dashboard-sign-out")), "{texts:?}");
    }

    #[test]
    fn recent_keeps_the_three_latest() {
        let mut store = Store::default();
        for (k, path) in ["a", "b", "c", "d"].iter().enumerate() { store.opened(path, k as u64); }
        store.opened("a", 10);
        assert_eq!(store.recent_paths(), vec!["a", "d", "c"]);
    }
}
