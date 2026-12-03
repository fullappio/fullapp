use fullapp_i18n::t;
use egui::{pos2, vec2, Align2, Color32, Context, Id, Rect, RichText, Sense, Stroke, Ui};
use fullapp_theme::{color, Role};

use crate::design::agents::{self, AgentStatus, Provider};
use crate::design::app::{Action, App};
use crate::design::icons;
use fullapp_ui as kit;

const GREEN: Role = Role::DesignAgentConnected;
const AMBER: Role = Role::DesignAgentSignedOut;
const GREY: Role = Role::DesignAgentIdle;

pub fn provider_icon(p: Provider) -> &'static str {
    match p {
        Provider::Auto => "sparkles",
        Provider::Claude => "bot",
        Provider::Codex => "terminal",
        Provider::ApiKey => "key-round",
        Provider::Offline => "layout-grid",
    }
}

fn status_line(s: &AgentStatus) -> (Role, String) {
    if !s.checked {
        (GREY, t!("design-checking"))
    } else if !s.installed {
        (GREY, t!("design-not-installed"))
    } else if s.logged_in {
        let plan = if s.plan.is_empty() { String::new() } else { format!(" · {}", s.plan) };
        (GREEN, t!("design-connected", plan = plan))
    } else {
        (AMBER, t!("design-not-signed-in"))
    }
}

impl App {
    pub fn active_provider(&self) -> Provider {
        match self.engine() {
            Some(crate::design::ai::Engine::Agent { provider, .. }) => provider,
            Some(crate::design::ai::Engine::Api { .. }) => Provider::ApiKey,
            None => Provider::Offline,
        }
    }

    pub fn engine_label(&self) -> String {
        let model_label = |s: &AgentStatus, id: &str| {
            s.models
                .iter()
                .find(|(m, _)| m == id)
                .map(|(_, l)| l.clone())
                .unwrap_or_else(|| if id.is_empty() { t!("design-default") } else { id.to_string() })
        };
        match self.active_provider() {
            Provider::Claude => format!("Claude · {}", model_label(&self.claude, &self.settings.claude_model)),
            Provider::Codex => format!("Codex · {}", model_label(&self.codex, &self.settings.codex_model)),
            Provider::ApiKey => t!("design-api-key"),
            _ => {
                if self.claude.checked || self.codex.checked {
                    t!("design-offline")
                } else {
                    t!("design-checking")
                }
            }
        }
    }

    fn connect(&mut self, ctx: &Context, p: Provider) {
        match agents::open_login(p) {
            Ok(()) => {
                let now = ctx.input(|i| i.time);
                self.agent_watch_until = now + 180.0;
                self.agent_next_check = now + 120.0;
                self.notify(ctx, &t!("design-finish-signing-in-in-the-browser"));
            }
            Err(e) => self.notify(ctx, t!("design-sign-in-failed", error = e.to_string())),
        }
    }

    fn save_settings_now(&mut self, ctx: &Context) {
        if let Err(error) = crate::design::storage::save_settings(&self.settings) {
            self.notify(ctx, error);
        }
    }

    pub fn agent_menu(&mut self, ui: &mut Ui) {
        ui.set_style(self.ui_style());
        let dark_ui = self.settings.dark_ui;
        ui.set_min_width(300.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(RichText::new(&t!("design-generate-with")).size(kit::SMALL_SIZE).color(color(&dark_ui, Role::TextMuted)));
        let ctx = ui.ctx().clone();
        let auto = match self.settings.provider {
            Provider::Auto => format!(
                "now uses {}",
                match self.active_provider() {
                    Provider::Claude => "Claude Code".to_string(),
                    Provider::Codex => "Codex".to_string(),
                    Provider::ApiKey => t!("design-your-api-key"),
                    _ => t!("design-offline-templates"),
                }
            ),
            _ => t!("design-a-connected-subscription-first"),
        };
        let (cc, ct) = status_line(&self.claude);
        let (xc, xt) = status_line(&self.codex);
        let (cc, xc) = (color(&dark_ui, cc), color(&dark_ui, xc));
        let key = if self.settings.ai_key.trim().is_empty() { t!("design-no-key-saved-settings") } else { t!("design-key-saved") };
        let rows: Vec<(Provider, String, Color32, Option<AgentStatus>)> = vec![
            (Provider::Auto, auto, color(&dark_ui, Role::TextMuted), None),
            (Provider::Claude, ct, cc, Some(self.claude.clone())),
            (Provider::Codex, xt, xc, Some(self.codex.clone())),
            (Provider::ApiKey, key, color(&dark_ui, Role::TextMuted), None),
            (Provider::Offline, t!("design-built-in-templates-no-account"), color(&dark_ui, Role::TextMuted), None),
        ];
        let mut connect: Option<Provider> = None;
        for (prov, detail, dot, status) in rows {
            let selected = self.settings.provider == prov;
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
            if selected {
                ui.painter().rect_filled(r, fullapp_ui::chrome::CONTROL_RADIUS, color(&dark_ui, Role::Selection));
            } else if resp.hovered() {
                ui.painter().rect_filled(r, fullapp_ui::chrome::CONTROL_RADIUS, color(&dark_ui, Role::SurfaceRaised));
            }
            icons::lucide(ui.painter(), pos2(r.min.x + 16.0, r.center().y), 15.0, provider_icon(prov), color(&dark_ui, Role::Text));
            let title = match prov {
                Provider::Claude => "Claude Code".to_string(),
                Provider::Codex => "Codex".to_string(),
                other => other.label(),
            };
            ui.painter().text(pos2(r.min.x + 34.0, r.min.y + 13.0), Align2::LEFT_CENTER, &title, kit::semibold(kit::BODY_SIZE), color(&dark_ui, Role::Text));
            if status.is_some() {
                ui.painter().circle_filled(pos2(r.min.x + 37.0, r.min.y + 28.0), 3.5, dot);
                ui.painter().text(pos2(r.min.x + 45.0, r.min.y + 28.0), Align2::LEFT_CENTER, &detail, kit::body(kit::SMALL_SIZE), color(&dark_ui, Role::TextMuted));
            } else {
                ui.painter().text(pos2(r.min.x + 34.0, r.min.y + 28.0), Align2::LEFT_CENTER, &detail, kit::body(kit::SMALL_SIZE), color(&dark_ui, Role::TextMuted));
            }
            let mut button_hit = false;
            if let Some(st) = &status {
                if st.installed && st.checked && !st.logged_in {
                    let br = Rect::from_min_size(pos2(r.max.x - 74.0, r.center().y - 12.0), vec2(66.0, 24.0));
                    let bresp = ui.interact(br, ui.id().with(("connect", &title)), Sense::click());
                    kit::paint_accent_button(ui, br, &bresp, None, &t!("design-connect"));
                    if bresp.clicked() {
                        connect = Some(prov);
                        button_hit = true;
                    }
                }
            }
            if selected {
                icons::lucide(ui.painter(), pos2(r.max.x - 14.0, r.center().y), 14.0, "check", color(&dark_ui, Role::Text));
            }
            if resp.clicked() && !button_hit {
                self.settings.provider = prov;
                self.save_settings_now(&ctx);
            }
        }
        if let Some(pv) = connect {
            self.connect(&ctx, pv);
        }
        let model_owner = match self.settings.provider {
            Provider::Claude | Provider::Codex => self.settings.provider,
            _ => self.active_provider(),
        };
        if matches!(model_owner, Provider::Claude | Provider::Codex) {
            ui.add_space(6.0);
            ui.separator();
            let who = if model_owner == Provider::Claude { "Claude Code" } else { "Codex" };
            ui.label(RichText::new(t!("design-agent-model", agent = who)).size(kit::SMALL_SIZE).color(color(&dark_ui, Role::TextMuted)));
            let mut models = if model_owner == Provider::Claude { self.claude.models.clone() } else { self.codex.models.clone() };
            if models.is_empty() {
                models = if model_owner == Provider::Claude {
                    agents::claude_models()
                } else {
                    vec![(String::new(), t!("design-default"))]
                };
            }
            for (id, label) in models {
                let cur = if model_owner == Provider::Claude { self.settings.claude_model.clone() } else { self.settings.codex_model.clone() };
                let text = if id.is_empty() { t!("design-agent-own-default", model = label.as_str()) } else { label.clone() };
                if ui.selectable_label(cur == id, RichText::new(text).size(kit::BODY_SIZE)).clicked() {
                    if model_owner == Provider::Claude {
                        self.settings.claude_model = id.clone();
                    } else {
                        self.settings.codex_model = id.clone();
                    }
                    self.save_settings_now(&ctx);
                }
            }
        }
        ui.add_space(6.0);
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(&t!("design-check-connections-again")).clicked() {
                let now = ui.input(|i| i.time);
                self.check_agents(now);
            }
            if ui.button(&t!("design-settings")).clicked() {
                self.want.push(Action::OpenSettings);
                ui.close();
            }
        });
        let vers: Vec<String> = [("Claude Code", &self.claude), ("Codex", &self.codex)]
            .iter()
            .filter(|(_, s)| !s.version.is_empty())
            .map(|(n, s)| format!("{} {}", n, s.version.split_whitespace().find(|w| w.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)).unwrap_or("")))
            .collect();
        if !vers.is_empty() {
            ui.label(RichText::new(vers.join("  ·  ")).size(kit::SMALL_SIZE).color(color(&dark_ui, Role::TextMuted)));
        }
    }

    pub fn agent_chip(&mut self, ui: &mut Ui) {
        let dark_ui = self.settings.dark_ui;
        let label = self.engine_label();
        let g = ui.painter().layout_no_wrap(label, kit::body(kit::LABEL_SIZE), color(&dark_ui, Role::TextMuted));
        let w = 30.0 + g.size().x + 34.0;
        let (r, resp) = ui.allocate_exact_size(vec2(w, 28.0), Sense::click());
        ui.painter().rect_filled(r, fullapp_ui::chrome::CONTROL_RADIUS, if resp.hovered() { color(&dark_ui, Role::Hover) } else { color(&dark_ui, Role::SurfaceRaised) });
        let prov = self.active_provider();
        icons::lucide(ui.painter(), pos2(r.min.x + 15.0, r.center().y), 14.0, provider_icon(prov), color(&dark_ui, Role::TextMuted));
        ui.painter().galley(pos2(r.min.x + 28.0, r.center().y - g.size().y / 2.0), g, color(&dark_ui, Role::TextMuted));
        let dot = color(&dark_ui, if prov == Provider::Offline { GREY } else { GREEN });
        ui.painter().circle_filled(pos2(r.max.x - 24.0, r.center().y), 3.0, dot);
        ui.painter().text(r.right_center() - vec2(11.0, 0.0), Align2::CENTER_CENTER, kit::LUCIDE_CHEVRON_DOWN.to_string(), kit::lucide(14.0), color(&dark_ui, Role::TextMuted));
        let resp = resp.on_hover_text(&t!("design-choose-what-generates-claude-code-or"));
        egui::Popup::menu(&resp).show(|ui| self.agent_menu(ui));
    }

    pub fn agent_pill(&mut self, ctx: &Context) {
        if self.studio.is_some() {
            return;
        }
        let dark_ui = self.settings.dark_ui;
        let cr = self.canvas_rect;
        let jobs: Vec<(u64, String, String)> = self.ai_jobs.iter().map(|(j, _)| (j.started.elapsed().as_secs(), j.engine.clone(), j.label.clone())).collect();
        let running = jobs.first().map(|(s, e, _)| (*s, e.clone(), jobs.iter().map(|(s, _, l)| format!("{l} ({s} s)")).collect::<Vec<_>>().join("\n")));
        let text = match &running {
            Some(_) => {
                let n = jobs.len() + self.ai_queue.len();
                t!("design-active-agents", count = n)
            }
            None => t!("design-agent-session-idle"),
        };
        let style = self.ui_style();
        egui::Area::new(Id::new("design_agent_pill")).fixed_pos(cr.min + crate::design::ui_toolbar::PILL_INSET).order(egui::Order::Middle).show(ctx, |ui| {
            ui.set_style(style);
            let font = kit::bold(kit::SECTION_SIZE);
            let g = ui.painter().layout_no_wrap(text, font, color(&dark_ui, Role::Text));
            let stop_w = if running.is_some() { 30.0 } else { 0.0 };
            let w = 38.0 + g.size().x + 30.0 + stop_w;
            let (r, _) = ui.allocate_exact_size(vec2(w, crate::design::ui_toolbar::PILL_H), Sense::hover());
            kit::pill(ui, r);
            let menu = Rect::from_min_size(r.min + vec2(4.0, 4.0), vec2(w - 8.0 - stop_w, 28.0));
            let resp = ui.interact(menu, Id::new("agent_pill_menu"), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(menu, fullapp_ui::chrome::CONTROL_RADIUS, color(&dark_ui, Role::SurfaceRaised));
            }
            let c = pos2(r.min.x + 20.0, r.center().y);
            if running.is_some() {
                let t = ui.input(|i| i.time) as f32;
                ui.painter().circle_stroke(c, 7.0, Stroke::new(1.5, color(&dark_ui, Role::Line)));
                let a0 = t * 5.0;
                let pts: Vec<egui::Pos2> = (0..12)
                    .map(|k| {
                        let a = a0 + k as f32 * 0.13;
                        c + vec2(a.cos(), a.sin()) * 7.0
                    })
                    .collect();
                ui.painter().add(egui::Shape::line(pts, Stroke::new(1.5, color(&dark_ui, Role::Accent))));
                ctx.request_repaint();
            } else {
                icons::lucide(ui.painter(), c, 16.0, provider_icon(self.active_provider()), color(&dark_ui, Role::Text));
            }
            ui.painter().galley(pos2(r.min.x + 36.0, r.center().y - g.size().y / 2.0), g, color(&dark_ui, Role::Text));
            ui.painter().text(pos2(menu.max.x - 12.0, r.center().y), Align2::CENTER_CENTER, kit::LUCIDE_CHEVRON_DOWN.to_string(), kit::lucide(14.0), color(&dark_ui, Role::Text));
            if running.is_some() {
                let sr = Rect::from_center_size(pos2(r.max.x - 18.0, r.center().y), vec2(28.0, 28.0));
                let sresp = ui.interact(sr, Id::new("agent_stop"), Sense::click());
                if sresp.hovered() {
                    ui.painter().rect_filled(sr, fullapp_ui::chrome::CONTROL_RADIUS, color(&dark_ui, Role::SurfaceRaised));
                }
                icons::lucide(ui.painter(), sr.center(), 16.0, "circle-stop", color(ui, Role::DesignAgentStop));
                if sresp.on_hover_text(&t!("design-stop-the-generation")).clicked() {
                    self.stop_ai();
                }
            }
            egui::Popup::menu(&resp).show(|ui| {
                ui.set_min_width(300.0);
                if let Some((_, eng, label)) = &running {
                    ui.label(RichText::new(t!("design-agent-working-on", agent = eng)).size(kit::SMALL_SIZE).color(color(&dark_ui, Role::TextMuted)));
                    ui.label(RichText::new(label.as_str()).size(kit::BODY_SIZE));
                    ui.separator();
                } else if !self.ai_last.is_empty() {
                    ui.label(RichText::new(&t!("design-last-generation")).size(kit::SMALL_SIZE).color(color(&dark_ui, Role::TextMuted)));
                    ui.label(RichText::new(self.ai_last.as_str()).size(kit::BODY_SIZE));
                    ui.separator();
                }
                self.agent_menu(ui);
            });
        });
    }

    #[allow(dead_code)]
    pub fn agent_footer(&mut self, ui: &mut Ui, rect: Rect) {
        let dark_ui = self.settings.dark_ui;
        ui.painter().rect_filled(rect, 0, color(&dark_ui, Role::SurfacePanel));
        ui.painter().line_segment([pos2(rect.min.x, rect.min.y + 0.5), pos2(rect.max.x, rect.min.y + 0.5)], Stroke::new(1.0, color(&dark_ui, Role::Line)));
        let active = self.active_provider();
        let mut connect: Option<Provider> = None;
        for (i, (prov, title)) in [(Provider::Claude, "Claude Code"), (Provider::Codex, "Codex")].iter().enumerate() {
            let st = if *prov == Provider::Claude { self.claude.clone() } else { self.codex.clone() };
            let row = Rect::from_min_size(pos2(rect.min.x + 8.0, rect.min.y + 7.0 + 30.0 * i as f32), vec2(rect.width() - 16.0, 30.0));
            let resp = ui.interact(row, ui.id().with(("agent_row", i)), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(row.shrink2(vec2(0.0, 1.0)), 6, color(&dark_ui, Role::Hover));
            }
            let tc = color(&dark_ui, Role::Text);
            icons::lucide(ui.painter(), pos2(row.min.x + 14.5, row.center().y), 14.0, provider_icon(*prov), tc);
            ui.painter().text(
                pos2(row.min.x + 28.0, row.center().y),
                Align2::LEFT_CENTER,
                *title,
                icons::ui_font(kit::ROW_SIZE, if active == *prov { 600 } else { 400 }),
                tc,
            );
            let (dot, line) = status_line(&st);
            let mut on_button = false;
            if st.installed && st.checked && !st.logged_in {
                let br = Rect::from_min_size(pos2(row.max.x - 64.0, row.center().y - 10.0), vec2(58.0, 20.0));
                let bresp = ui.interact(br, ui.id().with(("agent_connect", i)), Sense::click());
                kit::paint_accent_button(ui, br, &bresp, None, &t!("design-connect"));
                if bresp.clicked() {
                    connect = Some(*prov);
                    on_button = true;
                }
            } else {
                let short = line.replace(&t!("design-connected", plan = " · "), "");
                let g = ui.painter().layout_no_wrap(short, kit::body(kit::SMALL_SIZE), color(&dark_ui, Role::TextMuted));
                let x = row.max.x - 8.0 - g.size().x;
                ui.painter().galley(pos2(x, row.center().y - g.size().y / 2.0 - 1.0), g, color(&dark_ui, Role::TextMuted));
                ui.painter().circle_filled(pos2(x - 8.0, row.center().y), 3.0, color(&dark_ui, dot));
            }
            if !on_button {
                egui::Popup::menu(&resp).show(|ui| self.agent_menu(ui));
            }
        }
        if let Some(pv) = connect {
            let ctx = ui.ctx().clone();
            self.connect(&ctx, pv);
        }
    }
}
