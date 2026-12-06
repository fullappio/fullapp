use crate::dashboard::{glyph, Page};
use crate::studio::{FlowApp, LeftTab, NewProjectDialog, View, LUCIDE_CHEVRONS_UP_DOWN, LUCIDE_PENCIL};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color as hue, Role};

pub const TOP_BAR_HEIGHT: f32 = 38.0;
pub const PANEL_HEADER_HEIGHT: f32 = 30.0;
pub const STATUS_BAR_HEIGHT: f32 = 24.0;
pub const RAIL_WIDTH: f32 = 40.0;
pub const STRIP_WIDTH: f32 = 28.0;

pub const WORKSPACE_DEFAULT: f32 = 200.0;
pub const WORKSPACE_MIN: f32 = 180.0;
pub const WORKSPACE_MAX: f32 = 300.0;

pub const PROVIDER_DEFAULT: f32 = 340.0;
pub const PROVIDER_MIN: f32 = 260.0;
pub const PROVIDER_MAX: f32 = 1600.0;

/// Maximum resizable width of the chat Provider pane for the current viewport.
/// Allows expanding freely across almost the entire window while keeping the icon rail & workspace reachable.
pub fn provider_max_width(viewport_w: f32) -> f32 {
    if viewport_w > 0.0 {
        (viewport_w - 220.0).max(PROVIDER_MIN)
    } else {
        PROVIDER_MAX
    }
}

pub const LEFT_DEFAULT: f32 = 268.0;
pub const LEFT_MIN: f32 = 256.0;
pub const LEFT_MAX: f32 = 380.0;

pub const PROPERTIES_DEFAULT: f32 = 318.0;
pub const PROPERTIES_MIN: f32 = 260.0;
pub const PROPERTIES_MAX: f32 = 460.0;

/// Minimum viewport width where Workspace and Provider stay open automatically.
pub const NARROW_THRESHOLD: f32 = 1220.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pane {
    Workspace,
    Provider,
    Left,
    Properties,
}

#[derive(Clone, Debug)]
pub struct WorkspaceLayout {
    pub workspace_open: bool,
    pub left_open: bool,
    pub properties_open: bool,
    pub workspace_width: f32,
    pub provider_width: f32,
    pub left_width: f32,
    pub properties_width: f32,
    pub saved_before_focus: Option<[bool; 4]>,
    pub narrow_override: bool,
}

impl Default for WorkspaceLayout {
    fn default() -> Self {
        Self {
            workspace_open: true,
            left_open: true,
            properties_open: true,
            workspace_width: WORKSPACE_DEFAULT,
            provider_width: PROVIDER_DEFAULT,
            left_width: LEFT_DEFAULT,
            properties_width: PROPERTIES_DEFAULT,
            saved_before_focus: None,
            narrow_override: false,
        }
    }
}

impl WorkspaceLayout {
    pub fn is_open(&self, pane: Pane, ai_open: bool, viewport_w: f32) -> bool {
        let narrow = viewport_w > 0.0 && viewport_w < NARROW_THRESHOLD && !self.narrow_override;
        match pane {
            Pane::Workspace => self.workspace_open && !narrow,
            Pane::Provider => ai_open && !narrow,
            Pane::Left => self.left_open,
            Pane::Properties => self.properties_open,
        }
    }

    pub fn set_open(&mut self, pane: Pane, ai_open: &mut bool, open: bool, viewport_w: f32) {
        if open && viewport_w > 0.0 && viewport_w < NARROW_THRESHOLD && matches!(pane, Pane::Workspace | Pane::Provider) {
            self.narrow_override = true;
        }
        match pane {
            Pane::Workspace => self.workspace_open = open,
            Pane::Provider => *ai_open = open,
            Pane::Left => self.left_open = open,
            Pane::Properties => self.properties_open = open,
        }
        self.saved_before_focus = None;
    }

    pub fn toggle(&mut self, pane: Pane, ai_open: &mut bool, viewport_w: f32) {
        let next = !self.is_open(pane, *ai_open, viewport_w);
        self.set_open(pane, ai_open, next, viewport_w);
    }

    pub fn focused(&self) -> bool {
        self.saved_before_focus.is_some()
    }

    pub fn toggle_focus(&mut self, ai_open: &mut bool, viewport_w: f32) {
        if let Some([ws, pr, lf, pp]) = self.saved_before_focus.take() {
            self.workspace_open = ws;
            *ai_open = pr;
            self.left_open = lf;
            self.properties_open = pp;
        } else {
            self.saved_before_focus = Some([
                self.is_open(Pane::Workspace, *ai_open, viewport_w),
                self.is_open(Pane::Provider, *ai_open, viewport_w),
                self.left_open,
                self.properties_open,
            ]);
            self.workspace_open = false;
            *ai_open = false;
            self.left_open = false;
            self.properties_open = false;
        }
    }

    pub fn sync_workspace_width(&mut self, width: f32) {
        if width >= WORKSPACE_MIN - 2.0 && width <= WORKSPACE_MAX + 2.0 {
            self.workspace_width = width;
        }
    }
}

pub fn left_panel_title(tab: LeftTab, file_open: bool) -> String {
    if tab == LeftTab::Pages && file_open {
        let raw = t!("build-left-rail-explorer");
        return raw.split(" (Tab+").next().unwrap_or(&raw).trim().to_string();
    }
    left_tab_title(tab)
}

pub fn left_tab_title(tab: LeftTab) -> String {
    let raw = match tab {
        LeftTab::Palette | LeftTab::Components => t!("build-left-rail-palette"),
        LeftTab::Pages => t!("build-left-rail-tree"),
        LeftTab::Search => t!("build-left-rail-search"),
        LeftTab::Theme => t!("build-left-rail-theme"),
        LeftTab::Backend => t!("build-left-rail-backend"),
        LeftTab::DataTypes => t!("build-left-rail-data-types"),
        LeftTab::AppState => t!("build-left-rail-app-values"),
        LeftTab::ApiCalls => t!("build-left-rail-api-calls"),
        LeftTab::AppEvents => t!("build-left-rail-app-events"),
        LeftTab::Media => t!("build-left-rail-media"),
        LeftTab::Storyboard => t!("build-left-rail-storyboard"),
        LeftTab::AiAgents => t!("build-left-rail-agents"),
        LeftTab::TestPilot | LeftTab::TestMode => t!("build-left-rail-tests"),
        LeftTab::Design => t!("build-left-rail-design"),
        LeftTab::Screens => t!("build-left-rail-screens"),
        LeftTab::Onboarding => t!("build-left-rail-onboarding"),
        LeftTab::Paywall => t!("build-left-rail-paywall"),
        LeftTab::Settings => t!("build-left-rail-settings"),
        LeftTab::CloudFunctions | LeftTab::CustomCode => t!("build-left-rail-cloud-functions"),
    };
    raw.split(" (Tab+").next().unwrap_or(&raw).trim().to_string()
}

pub fn handle_shortcuts(ctx: &egui::Context, layout: &mut WorkspaceLayout, ai_open: &mut bool) {
    let viewport_w = ctx.content_rect().width();
    let typing = ctx.wants_keyboard_input();
    let (alt1, alt2, alt3, alt4, cmd_bs, cmd_j, cmd_b, cmd_alt_b) = ctx.input(|i| {
        let cmd = i.modifiers.command;
        let alt = i.modifiers.alt;
        (
            alt && !cmd && !typing && i.key_pressed(egui::Key::Num1),
            alt && !cmd && !typing && i.key_pressed(egui::Key::Num2),
            alt && !cmd && !typing && i.key_pressed(egui::Key::Num3),
            alt && !cmd && !typing && i.key_pressed(egui::Key::Num4),
            cmd && !alt && i.key_pressed(egui::Key::Backslash),
            cmd && !alt && i.key_pressed(egui::Key::J),
            cmd && !alt && !i.modifiers.shift && i.key_pressed(egui::Key::B),
            cmd && alt && i.key_pressed(egui::Key::B),
        )
    });
    if alt1 || cmd_bs {
        layout.toggle(Pane::Workspace, ai_open, viewport_w);
    }
    if alt2 || cmd_j {
        layout.toggle(Pane::Provider, ai_open, viewport_w);
    }
    if alt3 || cmd_b {
        layout.toggle(Pane::Left, ai_open, viewport_w);
    }
    if alt4 || cmd_alt_b {
        layout.toggle(Pane::Properties, ai_open, viewport_w);
    }
}

/// Exact FullApp monochrome mark: black rounded square with white `F`.
pub fn paint_brand_f_box(painter: &egui::Painter, rect: Rect, edge: Color32) {
    painter.rect(rect, CornerRadius::same(5), Color32::BLACK, Stroke::new(1.0, edge), StrokeKind::Inside);
    crate::brand::paint_mark(painter, rect.shrink(3.6), Color32::WHITE);
}

pub fn paint_arrow_left(painter: &egui::Painter, c: Pos2, color: Color32) {
    let s = Stroke::new(1.5, color);
    painter.line_segment([pos2(c.x + 5.0, c.y), pos2(c.x - 5.0, c.y)], s);
    painter.line_segment([pos2(c.x - 0.5, c.y - 4.5), pos2(c.x - 5.0, c.y)], s);
    painter.line_segment([pos2(c.x - 0.5, c.y + 4.5), pos2(c.x - 5.0, c.y)], s);
}

pub fn paint_arrow_right(painter: &egui::Painter, c: Pos2, color: Color32) {
    let s = Stroke::new(1.5, color);
    painter.line_segment([pos2(c.x - 5.0, c.y), pos2(c.x + 5.0, c.y)], s);
    painter.line_segment([pos2(c.x + 0.5, c.y - 4.5), pos2(c.x + 5.0, c.y)], s);
    painter.line_segment([pos2(c.x + 0.5, c.y + 4.5), pos2(c.x + 5.0, c.y)], s);
}

pub fn paint_x_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let s = Stroke::new(1.4, color);
    let d = 3.8;
    painter.line_segment([pos2(c.x - d, c.y - d), pos2(c.x + d, c.y + d)], s);
    painter.line_segment([pos2(c.x + d, c.y - d), pos2(c.x - d, c.y + d)], s);
}

pub fn paint_maximize_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let r = Rect::from_center_size(c, vec2(11.0, 11.0));
    painter.rect_stroke(r, CornerRadius::same(2), Stroke::new(1.35, color), StrokeKind::Inside);
}

pub fn paint_sparkle_icon(painter: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    let inner = r * 0.28;
    let pts = [
        pos2(c.x, c.y - r),
        pos2(c.x + inner, c.y - inner),
        pos2(c.x + r, c.y),
        pos2(c.x + inner, c.y + inner),
        pos2(c.x, c.y + r),
        pos2(c.x - inner, c.y + inner),
        pos2(c.x - r, c.y),
        pos2(c.x - inner, c.y - inner),
        pos2(c.x, c.y - r),
    ];
    let stroke = Stroke::new(1.35, color);
    for seg in pts.windows(2) {
        painter.line_segment([seg[0], seg[1]], stroke);
    }
}

pub fn paint_pane_icon(painter: &egui::Painter, c: Pos2, pane: Pane, color: Color32) {
    let s = Stroke::new(1.35, color);
    match pane {
        Pane::Provider => paint_sparkle_icon(painter, c, 5.5, color),
        Pane::Workspace | Pane::Left => {
            let r = Rect::from_center_size(c, vec2(12.0, 11.0));
            painter.rect_stroke(r, CornerRadius::same(2), s, StrokeKind::Inside);
            let split_x = if pane == Pane::Workspace { r.left() + 4.0 } else { r.left() + 5.0 };
            painter.line_segment([pos2(split_x, r.top() + 0.5), pos2(split_x, r.bottom() - 0.5)], s);
        }
        Pane::Properties => {
            let r = Rect::from_center_size(c, vec2(12.0, 11.0));
            painter.rect_stroke(r, CornerRadius::same(2), s, StrokeKind::Inside);
            let split_x = r.right() - 4.5;
            painter.line_segment([pos2(split_x, r.top() + 0.5), pos2(split_x, r.bottom() - 0.5)], s);
        }
    }
}

pub fn paint_play_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let pts = vec![
        pos2(c.x - 3.5, c.y - 4.5),
        pos2(c.x + 4.5, c.y),
        pos2(c.x - 3.5, c.y + 4.5),
    ];
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

pub fn paint_stop_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let r = Rect::from_center_size(c, vec2(8.5, 8.5));
    painter.rect_stroke(r, CornerRadius::same(1), Stroke::new(1.4, color), StrokeKind::Inside);
}

/// Compact 30 px flat Dreamflow panel header with optional icon, bold title, and retract `×`.
pub fn panel_header(ui: &mut Ui, id: &str, title: &str, icon: Option<Pane>) -> bool {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, PANEL_HEADER_HEIGHT), Sense::hover());
    let [bg, line, text, muted, hover] = fullapp_theme::colors(ui, [
        Role::SurfacePanel, Role::Line, Role::Text, Role::TextMuted, Role::Hover,
    ]);
    ui.painter().rect_filled(rect, CornerRadius::ZERO, bg);
    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, line));

    let mut left_x = rect.left() + 10.0;
    if let Some(pane) = icon {
        paint_pane_icon(ui.painter(), pos2(left_x + 6.0, rect.center().y), pane, muted);
        left_x += 18.0;
    }
    let close_rect = Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), vec2(22.0, 22.0));
    let title_max_w = (close_rect.left() - left_x - 6.0).max(20.0);
    let mut job = egui::text::LayoutJob::simple(
        title.to_string(),
        FontId::new(12.0, crate::render::bold_family()),
        text,
        title_max_w,
    );
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(pos2(left_x, rect.center().y - galley.size().y / 2.0), galley, text);

    let close = ui.interact(close_rect, ui.id().with(("panel_close", id)), Sense::click());
    if close.hovered() {
        ui.painter().rect_filled(close_rect, CornerRadius::same(5), hover);
    }
    paint_x_icon(ui.painter(), close_rect.center(), if close.hovered() { text } else { muted });
    let tip = t!("build-studio-retract-panel");
    close.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &tip));
    close.on_hover_text(tip).clicked()
}

pub struct StripOutcome {
    pub opened: bool,
    pub avatar_clicked: bool,
    pub avatar_rect: Option<Rect>,
}

/// Retracted 28 px vertical panel strip (Dreamflow-style).
pub fn retracted_strip_panel(
    ctx: &egui::Context,
    id: &'static str,
    right_side: bool,
    pane: Pane,
    label: &str,
    bottom_initials: Option<&str>,
) -> StripOutcome {
    let mut outcome = StripOutcome { opened: false, avatar_clicked: false, avatar_rect: None };
    let fill = hue(ctx, Role::SurfacePanel);
    let panel = if right_side { egui::SidePanel::right(id) } else { egui::SidePanel::left(id) };
    panel
        .exact_width(STRIP_WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .frame(egui::Frame::new().fill(fill).inner_margin(egui::Margin::ZERO))
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            let [line, text, muted, hover] = fullapp_theme::colors(ui, [Role::Line, Role::Text, Role::TextMuted, Role::Hover]);
            let avatar_zone_h = if bottom_initials.is_some() { 38.0 } else { 0.0 };
            let strip_rect = Rect::from_min_max(rect.min, pos2(rect.right(), (rect.bottom() - avatar_zone_h).max(rect.top())));
            let resp = ui.interact(strip_rect, ui.id().with(("strip", id)), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(strip_rect, CornerRadius::ZERO, hover);
            }
            let fg = if resp.hovered() { text } else { muted };
            paint_pane_icon(ui.painter(), pos2(rect.center().x, rect.top() + 15.0), pane, fg);

            let galley = ui.painter().layout_no_wrap(label.to_string(), FontId::proportional(11.0), fg);
            let gsize = galley.size();
            let origin = pos2(rect.center().x + gsize.y / 2.0, rect.top() + 30.0);
            ui.painter().add(egui::epaint::TextShape::new(origin, galley, fg).with_angle(std::f32::consts::FRAC_PI_2));

            let expand_tip = format!("{} — {}", label, t!("build-studio-expand-panel"));
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
            if resp.on_hover_text(expand_tip).clicked() {
                outcome.opened = true;
            }

            if let Some(short) = bottom_initials {
                let av_rect = Rect::from_center_size(pos2(rect.center().x, rect.bottom() - 18.0), vec2(22.0, 22.0));
                let av = ui.interact(av_rect, ui.id().with(("strip_avatar", id)), Sense::click());
                ui.painter().circle_filled(av_rect.center(), 11.0, hue(ui, Role::BuildDashboardUserAvatar));
                ui.painter().text(
                    av_rect.center(),
                    Align2::CENTER_CENTER,
                    short,
                    FontId::new(9.5, crate::render::bold_family()),
                    hue(ui, Role::BuildDashboardInk),
                );
                outcome.avatar_rect = Some(av_rect);
                if av.clicked() {
                    outcome.avatar_clicked = true;
                }
            }

            let border_x = if right_side { rect.left() + 0.5 } else { rect.right() - 0.5 };
            ui.painter().vline(border_x, rect.y_range(), Stroke::new(1.0, line));
        });
    outcome
}

/// 4-panel toggle group in the top-right title bar (`Workspace`, `Provider`, `Left`, `Properties`).
pub fn layout_toggle_group(app: &mut FlowApp, ui: &mut Ui) {
    let viewport_w = ui.ctx().content_rect().width();
    let [line, raised, text, muted, hover] = fullapp_theme::colors(ui, [
        Role::Line, Role::SurfaceRaised, Role::Text, Role::TextMuted, Role::Hover,
    ]);
    let cell_w = 28.0;
    let h = 23.0;
    let total = vec2(cell_w * 4.0, h);
    let (group_rect, _) = ui.allocate_exact_size(total, Sense::hover());
    let items = [
        (Pane::Workspace, t!("build-studio-toggle-workspace")),
        (Pane::Provider, t!("build-studio-toggle-provider")),
        (Pane::Left, t!("build-studio-toggle-left")),
        (Pane::Properties, t!("build-studio-toggle-properties")),
    ];
    for (idx, (pane, tip)) in items.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(group_rect.left() + idx as f32 * cell_w, group_rect.top()), vec2(cell_w, h));
        let on = app.layout.is_open(*pane, app.ai.open, viewport_w);
        let resp = ui.interact(cell, ui.id().with(("lay_tog", idx)), Sense::click());
        let cr = CornerRadius {
            nw: if idx == 0 { 6 } else { 0 },
            sw: if idx == 0 { 6 } else { 0 },
            ne: if idx == 3 { 6 } else { 0 },
            se: if idx == 3 { 6 } else { 0 },
        };
        if on {
            ui.painter().rect_filled(cell, cr, raised);
        } else if resp.hovered() {
            ui.painter().rect_filled(cell, cr, hover);
        }
        if idx > 0 {
            ui.painter().vline(cell.left(), (cell.top() + 1.0)..=(cell.bottom() - 1.0), Stroke::new(1.0, line));
        }
        let fg = if on || resp.hovered() { text } else { muted };
        paint_pane_icon(ui.painter(), cell.center(), *pane, fg);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, tip));
        if resp.on_hover_text(tip).clicked() {
            app.layout.toggle(*pane, &mut app.ai.open, viewport_w);
        }
    }
    ui.painter().rect_stroke(group_rect, CornerRadius::same(6), Stroke::new(1.0, line), StrokeKind::Inside);
}

fn initials(name: &str) -> String {
    let s: String = name.chars().filter(|c| c.is_alphanumeric()).take(2).collect::<String>().to_uppercase();
    if s.is_empty() { "U".into() } else { s }
}

fn project_initial(name: &str) -> String {
    name.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "P".into())
}

fn workspace_nav_row(ui: &mut Ui, id: &str, icon: char, label: &str, kbd: Option<&str>, active: bool) -> egui::Response {
    let w = (ui.available_width() - 12.0).max(40.0);
    let (outer, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    let rect = Rect::from_center_size(outer.center(), vec2(w, 24.0));
    let resp = ui.interact(rect, ui.id().with(("ws_nav", id)), Sense::click());
    let [raised, hover, text, muted, faint] = fullapp_theme::colors(ui, [
        Role::SurfaceRaised, Role::Hover, Role::Text, Role::TextMuted, Role::TextFaint,
    ]);
    if active {
        ui.painter().rect_filled(rect, CornerRadius::same(6), raised);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(6), hover);
    }
    let fg = if active || resp.hovered() { text } else { muted };
    ui.painter().text(
        pos2(rect.left() + 15.0, rect.center().y),
        Align2::CENTER_CENTER,
        icon.to_string(),
        FontId::new(13.5, egui::FontFamily::Name("lucide-light".into())),
        fg,
    );
    ui.painter().text(
        pos2(rect.left() + 28.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.0),
        fg,
    );
    if let Some(hint) = kbd {
        ui.painter().text(
            pos2(rect.right() - 8.0, rect.center().y),
            Align2::RIGHT_CENTER,
            hint,
            FontId::monospace(10.5),
            faint,
        );
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, active, label));
    resp
}

/// Whether the global Workspace sidebar is currently open (always obeys user toggle on Dashboard).
pub fn is_workspace_open(app: &FlowApp, viewport_w: f32) -> bool {
    if app.view == View::Dashboard {
        app.layout.workspace_open
    } else {
        app.layout.is_open(Pane::Workspace, app.ai.open, viewport_w)
    }
}

/// Renders the global Workspace panel (open sidebar or 28 px retracted strip) identically in Dashboard & Editor.
pub fn workspace_panel(app: &mut FlowApp, ctx: &egui::Context) {
    let viewport_w = ctx.content_rect().width();
    if is_workspace_open(app, viewport_w) {
        let ws_resp = egui::SidePanel::left("workspace_sidebar")
            .default_width(app.layout.workspace_width)
            .width_range(WORKSPACE_MIN..=WORKSPACE_MAX)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(hue(ctx, Role::SurfacePanel)).inner_margin(egui::Margin::ZERO))
            .show(ctx, |ui| {
                crate::studio::look::zone(ui, |ui| workspace_sidebar(app, ui));
            });
        app.layout.sync_workspace_width(ws_resp.response.rect.width());
    } else {
        let name = app.dashboard.profile_name.clone();
        let short: String = name.chars().filter(|c| c.is_alphanumeric()).take(2).collect::<String>().to_uppercase();
        let short = if short.is_empty() { "U".into() } else { short };
        let out = retracted_strip_panel(
            ctx,
            "workspace_strip",
            false,
            Pane::Workspace,
            &t!("build-studio-workspace"),
            Some(&short),
        );
        if out.opened {
            app.layout.set_open(Pane::Workspace, &mut app.ai.open, true, viewport_w);
        }
        if out.avatar_clicked {
            app.dashboard.user_menu = !app.dashboard.user_menu;
        }
        if let Some(av_rect) = out.avatar_rect {
            egui::Area::new(egui::Id::new("workspace_strip_user_menu_anchor"))
                .fixed_pos(pos2(av_rect.right() + 4.0, av_rect.bottom()))
                .show(ctx, |ui| {
                    crate::dashboard::user_menu(app, ui, pos2(av_rect.right() + 6.0, av_rect.bottom()), Align2::LEFT_BOTTOM, av_rect);
                });
        }
    }
}

/// Persistent left global `Workspace` sidebar (Lovable-inspired, compact monochrome B&W project marks).
pub fn workspace_sidebar(app: &mut FlowApp, ui: &mut Ui) {
    let viewport_w = ui.ctx().content_rect().width();
    let full = ui.max_rect();
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);

    if panel_header(ui, "workspace", &t!("build-studio-workspace"), None) {
        app.layout.set_open(Pane::Workspace, &mut app.ai.open, false, viewport_w);
    }

    ui.add_space(6.0);
    let in_dash = app.view == View::Dashboard;
    if workspace_nav_row(ui, "new", LUCIDE_PENCIL, &t!("build-studio-new"), None, in_dash && app.dashboard.page == Page::New).clicked() {
        app.view = View::Dashboard;
        app.dashboard.page = Page::New;
    }
    if workspace_nav_row(ui, "search", glyph::SEARCH, &t!("build-studio-search"), Some("⌘K"), false).clicked() {
        app.dialogs.command_open = true;
        app.dialogs.command_query.clear();
    }
    if workspace_nav_row(ui, "projects", glyph::PROJECTS, &t!("build-dashboard-projects"), None, in_dash && app.dashboard.page == Page::Projects).clicked() {
        app.view = View::Dashboard;
        app.dashboard.page = Page::Projects;
    }
    if workspace_nav_row(ui, "templates", glyph::TEMPLATES, &t!("build-dashboard-templates"), None, in_dash && app.dashboard.page == Page::Templates).clicked() {
        app.view = View::Dashboard;
        app.dashboard.page = Page::Templates;
    }
    if workspace_nav_row(ui, "resources", glyph::RESOURCES, &t!("build-dashboard-resources"), None, in_dash && app.dashboard.page == Page::Resources).clicked() {
        app.view = View::Dashboard;
        app.dashboard.page = Page::Resources;
    }

    // PROJECTS section header + "+" button
    ui.add_space(8.0);
    let (sec_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    let [line, raised, hover, text, muted, faint, accent] = fullapp_theme::colors(ui, [
        Role::Line, Role::SurfaceRaised, Role::Hover, Role::Text, Role::TextMuted, Role::TextFaint, Role::Accent,
    ]);
    ui.painter().text(
        pos2(sec_rect.left() + 14.0, sec_rect.center().y),
        Align2::LEFT_CENTER,
        t!("build-studio-projects-section"),
        FontId::new(10.0, crate::render::bold_family()),
        faint,
    );
    let add_rect = Rect::from_center_size(pos2(sec_rect.right() - 15.0, sec_rect.center().y), vec2(20.0, 20.0));
    let add_resp = ui.interact(add_rect, ui.id().with("ws_add_project"), Sense::click());
    if add_resp.hovered() {
        ui.painter().rect_filled(add_rect, CornerRadius::same(5), hover);
    }
    ui.painter().text(
        add_rect.center(),
        Align2::CENTER_CENTER,
        glyph::PLUS.to_string(),
        FontId::new(12.5, egui::FontFamily::Name("lucide-light".into())),
        if add_resp.hovered() { text } else { muted },
    );
    if add_resp.on_hover_text(t!("build-studio-new-project-tip")).clicked() {
        app.dialogs.new_project = Some(NewProjectDialog { name: String::new(), template: 0 });
    }

    // Scrollable monochrome project list (leaves space for optional update card + 42px bottom account row)
    let update_reserve = if app.dashboard.update.release.is_some() { 96.0 } else { 0.0 };
    let list_h = (full.bottom() - ui.cursor().top() - 46.0 - update_reserve).max(40.0);
    let active_path = app.editor.path.clone();
    let active_name = app.editor.project.name.clone();
    let mut open_idx: Option<usize> = None;

    egui::ScrollArea::vertical()
        .id_salt("workspace_projects_scroll")
        .max_height(list_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
            if app.projects.is_empty() {
                draw_project_row(ui, "cur", &active_name, !in_dash, raised, hover, text, muted);
            } else {
                for (idx, entry) in app.projects.iter().enumerate() {
                    let is_current = !in_dash
                        && active_path.as_ref().map_or(entry.project.name == active_name, |p| *p == entry.path);
                    let resp = draw_project_row(ui, &idx.to_string(), &entry.project.name, is_current, raised, hover, text, muted);
                    if resp.clicked() {
                        open_idx = Some(idx);
                    }
                }
            }
        });

    if let Some(i) = open_idx {
        let generating = *app.ai.running.lock().unwrap();
        if generating {
            app.toast(t!("build-dashboard-ai-running"));
        } else if let Some((proj, path)) = app.projects.get(i).map(|e| (e.project.clone(), e.path.clone())) {
            if let Some(store) = app.dashboard.store.as_mut() {
                store.opened(&path.display().to_string(), crate::studio::now_secs_pub());
            }
            app.open_project(proj, Some(path));
        }
    }

    if app.dashboard.update.release.is_some() {
        let card_rect = Rect::from_min_max(pos2(full.left() + 8.0, full.bottom() - 42.0 - 92.0), pos2(full.right() - 8.0, full.bottom() - 48.0));
        let p = crate::dashboard::Palette::new(app.dashboard.light);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(card_rect));
        app.dashboard.update.card(&mut child, p);
    }

    // Bottom-pinned user account footer
    let foot_rect = Rect::from_min_max(pos2(full.left(), full.bottom() - 42.0), full.max);
    ui.painter().hline(foot_rect.x_range(), foot_rect.top() + 0.5, Stroke::new(1.0, line));
    let foot = ui.interact(foot_rect, ui.id().with("ws_user_footer"), Sense::click());
    if foot.hovered() {
        ui.painter().rect_filled(foot_rect, CornerRadius::ZERO, hover);
    }
    let name = app.dashboard.profile_name.clone();
    let email = app.dashboard.profile_email.clone();
    let av_center = pos2(foot_rect.left() + 21.0, foot_rect.center().y);
    ui.painter().circle_filled(av_center, 11.0, hue(ui, Role::BuildDashboardUserAvatar));
    ui.painter().text(
        av_center,
        Align2::CENTER_CENTER,
        initials(&name),
        FontId::new(9.5, crate::render::bold_family()),
        hue(ui, Role::BuildDashboardInk),
    );
    let text_x = foot_rect.left() + 39.0;
    let right_pad = if app.dashboard.update.release.is_some() { 34.0 } else { 24.0 };
    let text_max = (foot_rect.right() - text_x - right_pad).max(30.0);
    let mut name_job = egui::text::LayoutJob::simple(name.clone(), FontId::new(12.0, crate::render::bold_family()), text, text_max);
    name_job.wrap.max_rows = 1;
    name_job.wrap.break_anywhere = true;
    let name_g = ui.painter().layout_job(name_job);
    let name_y = if email.is_empty() { foot_rect.center().y - name_g.size().y / 2.0 } else { foot_rect.top() + 8.0 };
    ui.painter().galley(pos2(text_x, name_y), name_g, text);
    if !email.is_empty() {
        let mut mail_job = egui::text::LayoutJob::simple(email, FontId::proportional(10.0), faint, text_max);
        mail_job.wrap.max_rows = 1;
        mail_job.wrap.break_anywhere = true;
        let mail_g = ui.painter().layout_job(mail_job);
        ui.painter().galley(pos2(text_x, foot_rect.top() + 22.0), mail_g, faint);
    }
    if app.dashboard.update.release.is_some() {
        ui.painter().circle_filled(pos2(foot_rect.right() - 26.0, foot_rect.center().y), 3.5, accent);
    }
    ui.painter().text(
        pos2(foot_rect.right() - 13.0, foot_rect.center().y),
        Align2::CENTER_CENTER,
        LUCIDE_CHEVRONS_UP_DOWN.to_string(),
        FontId::new(12.0, egui::FontFamily::Name("lucide-light".into())),
        faint,
    );
    foot.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
    if foot.clicked() {
        app.dashboard.user_menu = !app.dashboard.user_menu;
    }
    crate::dashboard::user_menu(app, ui, pos2(foot_rect.left() + 6.0, foot_rect.top() - 4.0), Align2::LEFT_BOTTOM, foot_rect);

    // Crisp 1px right separator
    ui.painter().vline(full.right() - 0.5, full.y_range(), Stroke::new(1.0, line));
}

fn draw_project_row(
    ui: &mut Ui,
    id: &str,
    name: &str,
    active: bool,
    raised: Color32,
    hover: Color32,
    text: Color32,
    muted: Color32,
) -> egui::Response {
    let w = (ui.available_width() - 12.0).max(40.0);
    let (outer, _) = ui.allocate_exact_size(vec2(ui.available_width(), 25.0), Sense::hover());
    let rect = Rect::from_center_size(outer.center(), vec2(w, 24.0));
    let resp = ui.interact(rect, ui.id().with(("ws_proj", id)), Sense::click());
    if active {
        ui.painter().rect_filled(rect, CornerRadius::same(6), raised);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(6), hover);
    }
    // Small monochrome B&W project monogram (14×14 px)
    let badge = Rect::from_center_size(pos2(rect.left() + 15.0, rect.center().y), vec2(14.0, 14.0));
    ui.painter().rect_filled(badge, CornerRadius::same(4), raised);
    ui.painter().text(
        badge.center(),
        Align2::CENTER_CENTER,
        project_initial(name),
        FontId::new(8.5, crate::render::bold_family()),
        text,
    );
    let fg = if active || resp.hovered() { text } else { muted };
    let label_max = (rect.right() - (badge.right() + 14.0)).max(20.0);
    let mut job = egui::text::LayoutJob::simple(name.to_string(), FontId::proportional(12.0), fg, label_max);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(pos2(badge.right() + 7.0, rect.center().y - galley.size().y / 2.0), galley, fg);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, active, name));
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_retract_and_focus_roundtrip() {
        let mut layout = WorkspaceLayout::default();
        let mut ai_open = true;
        assert!(layout.is_open(Pane::Workspace, ai_open, 1440.0));
        assert!(layout.is_open(Pane::Provider, ai_open, 1440.0));
        assert!(layout.is_open(Pane::Left, ai_open, 1440.0));
        assert!(layout.is_open(Pane::Properties, ai_open, 1440.0));

        // Retract Workspace
        layout.toggle(Pane::Workspace, &mut ai_open, 1440.0);
        assert!(!layout.is_open(Pane::Workspace, ai_open, 1440.0));

        // Focus retracts everything and saves current state
        layout.toggle_focus(&mut ai_open, 1440.0);
        assert!(layout.focused());
        assert!(!layout.is_open(Pane::Provider, ai_open, 1440.0));
        assert!(!layout.is_open(Pane::Left, ai_open, 1440.0));
        assert!(!layout.is_open(Pane::Properties, ai_open, 1440.0));

        // Second focus call restores exact saved state
        layout.toggle_focus(&mut ai_open, 1440.0);
        assert!(!layout.focused());
        assert!(!layout.is_open(Pane::Workspace, ai_open, 1440.0));
        assert!(layout.is_open(Pane::Provider, ai_open, 1440.0));
        assert!(layout.is_open(Pane::Left, ai_open, 1440.0));
        assert!(layout.is_open(Pane::Properties, ai_open, 1440.0));
    }

    #[test]
    fn narrow_viewport_auto_retracts_workspace_and_provider_until_overridden() {
        let mut layout = WorkspaceLayout::default();
        let mut ai_open = true;
        assert!(!layout.is_open(Pane::Workspace, ai_open, 1100.0));
        assert!(!layout.is_open(Pane::Provider, ai_open, 1100.0));
        assert!(layout.is_open(Pane::Left, ai_open, 1100.0));
        layout.toggle(Pane::Provider, &mut ai_open, 1100.0);
        assert!(layout.is_open(Pane::Provider, ai_open, 1100.0));
    }
}
