//! The generation picker: Claude Code / Codex connections (checked automatically), their
//! models, the API key and offline templates; the agent pill at the top of the canvas and the
//! connection rows at the bottom of the left panel.

use egui::{pos2, vec2, Align2, Color32, Context, Id, Rect, RichText, Sense, Stroke, Ui};

use crate::agents::{self, AgentStatus, Provider};
use crate::app::{pal, Action, App};
use crate::icons;
use fullapp_kit::ui as kit;

const GREEN: Color32 = Color32::from_rgb(0x22, 0xA5, 0x59);
const AMBER: Color32 = Color32::from_rgb(0xE0, 0x9A, 0x1A);
const GREY: Color32 = Color32::from_rgb(0xB0, 0xB0, 0xB4);

pub fn provider_icon(p: Provider) -> &'static str {
    match p {
        Provider::Auto => "sparkles",
        Provider::Claude => "bot",
        Provider::Codex => "terminal",
        Provider::ApiKey => "key-round",
        Provider::Offline => "layout-grid",
    }
}

fn status_line(s: &AgentStatus) -> (Color32, String) {
    if !s.checked {
        (GREY, "Checking…".into())
    } else if !s.installed {
        (GREY, "Not installed".into())
    } else if s.logged_in {
        let plan = if s.plan.is_empty() { String::new() } else { format!(" · {}", s.plan) };
        (GREEN, format!("Connected{}", plan))
    } else {
        (AMBER, "Not signed in".into())
    }
}

impl App {
    /// The provider actually used now (Automatic resolves to the first connected one).
    pub fn active_provider(&self) -> Provider {
        match self.engine() {
            Some(crate::ai::Engine::Agent { provider, .. }) => provider,
            Some(crate::ai::Engine::Api { .. }) => Provider::ApiKey,
            None => Provider::Offline,
        }
    }

    /// Short label for the picker: "Claude · Sonnet 5.5", "Codex · Default", "Offline".
    pub fn engine_label(&self) -> String {
        let model_label = |s: &AgentStatus, id: &str| {
            s.models
                .iter()
                .find(|(m, _)| m == id)
                .map(|(_, l)| l.clone())
                .unwrap_or_else(|| if id.is_empty() { "Default".into() } else { id.to_string() })
        };
        match self.active_provider() {
            Provider::Claude => format!("Claude · {}", model_label(&self.claude, &self.settings.claude_model)),
            Provider::Codex => format!("Codex · {}", model_label(&self.codex, &self.settings.codex_model)),
            Provider::ApiKey => "API key".into(),
            _ => {
                if self.claude.checked || self.codex.checked {
                    "Offline".into()
                } else {
                    "Checking…".into()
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
                self.notify(ctx, "Finish signing in in the browser; the connection is detected automatically.");
            }
            Err(e) => self.notify(ctx, format!("Couldn't start the sign-in: {e}")),
        }
    }

    fn save_settings_now(&mut self, ctx: &Context) {
        if let Err(error) = crate::storage::save_settings(&self.settings) {
            self.notify(ctx, error);
        }
    }

    /// The menu: generators with their connection state, and the active agent's models.
    pub fn agent_menu(&mut self, ui: &mut Ui) {
        ui.set_style(self.ui_style());
        let p = pal(self.settings.dark_ui);
        ui.set_min_width(300.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(RichText::new("Generate with").size(kit::SMALL_SIZE).color(p.faint));
        let ctx = ui.ctx().clone();
        let auto = match self.settings.provider {
            Provider::Auto => format!(
                "now uses {}",
                match self.active_provider() {
                    Provider::Claude => "Claude Code",
                    Provider::Codex => "Codex",
                    Provider::ApiKey => "your API key",
                    _ => "offline templates",
                }
            ),
            _ => "a connected subscription first".into(),
        };
        let (cc, ct) = status_line(&self.claude);
        let (xc, xt) = status_line(&self.codex);
        let key = if self.settings.ai_key.trim().is_empty() { "No key saved (Settings)".to_string() } else { "Key saved".to_string() };
        let rows: Vec<(Provider, String, Color32, Option<AgentStatus>)> = vec![
            (Provider::Auto, auto, p.faint, None),
            (Provider::Claude, ct, cc, Some(self.claude.clone())),
            (Provider::Codex, xt, xc, Some(self.codex.clone())),
            (Provider::ApiKey, key, p.faint, None),
            (Provider::Offline, "built-in templates, no account".into(), p.faint, None),
        ];
        let mut connect: Option<Provider> = None;
        for (prov, detail, dot, status) in rows {
            let selected = self.settings.provider == prov;
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
            if selected {
                ui.painter().rect_filled(r, fullapp_kit::chrome::CONTROL_RADIUS, p.row_sel);
            } else if resp.hovered() {
                ui.painter().rect_filled(r, fullapp_kit::chrome::CONTROL_RADIUS, p.band);
            }
            icons::lucide(ui.painter(), pos2(r.min.x + 16.0, r.center().y), 15.0, provider_icon(prov), p.text);
            let title = match prov {
                Provider::Claude => "Claude Code",
                Provider::Codex => "Codex",
                other => other.label(),
            };
            ui.painter().text(pos2(r.min.x + 34.0, r.min.y + 13.0), Align2::LEFT_CENTER, title, kit::semibold(kit::BODY_SIZE), p.text);
            if status.is_some() {
                ui.painter().circle_filled(pos2(r.min.x + 37.0, r.min.y + 28.0), 3.5, dot);
                ui.painter().text(pos2(r.min.x + 45.0, r.min.y + 28.0), Align2::LEFT_CENTER, &detail, kit::body(kit::SMALL_SIZE), p.weak);
            } else {
                ui.painter().text(pos2(r.min.x + 34.0, r.min.y + 28.0), Align2::LEFT_CENTER, &detail, kit::body(kit::SMALL_SIZE), p.weak);
            }
            let mut button_hit = false;
            if let Some(st) = &status {
                if st.installed && st.checked && !st.logged_in {
                    let br = Rect::from_min_size(pos2(r.max.x - 74.0, r.center().y - 12.0), vec2(66.0, 24.0));
                    let bresp = ui.interact(br, ui.id().with(("connect", title)), Sense::click());
                    kit::paint_accent_button(ui, br, &bresp, None, "Connect");
                    if bresp.clicked() {
                        connect = Some(prov);
                        button_hit = true;
                    }
                }
            }
            if selected {
                icons::lucide(ui.painter(), pos2(r.max.x - 14.0, r.center().y), 14.0, "check", p.text);
            }
            if resp.clicked() && !button_hit {
                self.settings.provider = prov;
                self.save_settings_now(&ctx);
            }
        }
        if let Some(pv) = connect {
            self.connect(&ctx, pv);
        }
        // models of the agent chosen (or the one Automatic uses)
        let model_owner = match self.settings.provider {
            Provider::Claude | Provider::Codex => self.settings.provider,
            _ => self.active_provider(),
        };
        if matches!(model_owner, Provider::Claude | Provider::Codex) {
            ui.add_space(6.0);
            ui.separator();
            let who = if model_owner == Provider::Claude { "Claude Code" } else { "Codex" };
            ui.label(RichText::new(format!("{} model", who)).size(kit::SMALL_SIZE).color(p.faint));
            let mut models = if model_owner == Provider::Claude { self.claude.models.clone() } else { self.codex.models.clone() };
            if models.is_empty() {
                models = if model_owner == Provider::Claude {
                    agents::CLAUDE_MODELS.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
                } else {
                    vec![(String::new(), "Default".to_string())]
                };
            }
            for (id, label) in models {
                let cur = if model_owner == Provider::Claude { self.settings.claude_model.clone() } else { self.settings.codex_model.clone() };
                let text = if id.is_empty() { format!("{}  (the agent's own default)", label) } else { label.clone() };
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
            if ui.button("Check connections again").clicked() {
                let now = ui.input(|i| i.time);
                self.check_agents(now);
            }
            if ui.button("Settings…").clicked() {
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
            ui.label(RichText::new(vers.join("  ·  ")).size(kit::SMALL_SIZE).color(p.faint));
        }
    }

    /// The picker as a chip in the prompt box: icon, "Claude · Sonnet 5.5", status dot, ⌄.
    pub fn agent_chip(&mut self, ui: &mut Ui) {
        let p = pal(self.settings.dark_ui);
        let label = self.engine_label();
        let g = ui.painter().layout_no_wrap(label, kit::body(kit::LABEL_SIZE), p.weak);
        let w = 30.0 + g.size().x + 34.0;
        let (r, resp) = ui.allocate_exact_size(vec2(w, 28.0), Sense::click());
        ui.painter().rect_filled(r, fullapp_kit::chrome::CONTROL_RADIUS, if resp.hovered() { p.hover } else { p.band });
        let prov = self.active_provider();
        icons::lucide(ui.painter(), pos2(r.min.x + 15.0, r.center().y), 14.0, provider_icon(prov), p.weak);
        ui.painter().galley(pos2(r.min.x + 28.0, r.center().y - g.size().y / 2.0), g, p.weak);
        let dot = if prov == Provider::Offline { GREY } else { GREEN };
        ui.painter().circle_filled(pos2(r.max.x - 24.0, r.center().y), 3.0, dot);
        ui.painter().text(r.right_center() - vec2(11.0, 0.0), Align2::CENTER_CENTER, kit::LUCIDE_CHEVRON_DOWN.to_string(), kit::lucide(14.0), p.weak);
        let resp = resp.on_hover_text("Choose what generates: Claude Code or Codex (your subscriptions), an API key or offline templates");
        egui::Popup::menu(&resp).show(|ui| self.agent_menu(ui));
    }

    /// The original's "Agent Session Idle" at the top left of the canvas, in Build's floating
    /// pill: idle, or the running generation with its time and a Stop button.
    pub fn agent_pill(&mut self, ctx: &Context) {
        if self.studio.is_some() {
            return;
        }
        let p = pal(self.settings.dark_ui);
        let cr = self.canvas_rect;
        // the original's pill: "1 Active Agent" while it works (capture t5_probe)
        let jobs: Vec<(u64, String, String)> = self.ai_jobs.iter().map(|(j, _)| (j.started.elapsed().as_secs(), j.engine.clone(), j.label.clone())).collect();
        let running = jobs.first().map(|(s, e, _)| (*s, e.clone(), jobs.iter().map(|(s, _, l)| format!("{l} ({s} s)")).collect::<Vec<_>>().join("\n")));
        let text = match &running {
            Some(_) => {
                let n = jobs.len() + self.ai_queue.len();
                format!("{} Active Agent{}", n, if n == 1 { "" } else { "s" })
            }
            None => "Agent Session Idle".to_string(),
        };
        let style = self.ui_style();
        egui::Area::new(Id::new("design_agent_pill")).fixed_pos(cr.min + crate::ui_toolbar::PILL_INSET).order(egui::Order::Middle).show(ctx, |ui| {
            ui.set_style(style);
            let font = kit::bold(kit::SECTION_SIZE);
            let g = ui.painter().layout_no_wrap(text, font, p.text);
            let stop_w = if running.is_some() { 30.0 } else { 0.0 };
            let w = 38.0 + g.size().x + 30.0 + stop_w;
            let (r, _) = ui.allocate_exact_size(vec2(w, crate::ui_toolbar::PILL_H), Sense::hover());
            kit::pill(ui, r);
            let menu = Rect::from_min_size(r.min + vec2(4.0, 4.0), vec2(w - 8.0 - stop_w, 28.0));
            let resp = ui.interact(menu, Id::new("agent_pill_menu"), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(menu, fullapp_kit::chrome::CONTROL_RADIUS, p.band);
            }
            let c = pos2(r.min.x + 20.0, r.center().y);
            if running.is_some() {
                let t = ui.input(|i| i.time) as f32;
                ui.painter().circle_stroke(c, 7.0, Stroke::new(1.5, p.border));
                let a0 = t * 5.0;
                let pts: Vec<egui::Pos2> = (0..12)
                    .map(|k| {
                        let a = a0 + k as f32 * 0.13;
                        c + vec2(a.cos(), a.sin()) * 7.0
                    })
                    .collect();
                ui.painter().add(egui::Shape::line(pts, Stroke::new(1.5, p.accent)));
                ctx.request_repaint();
            } else {
                icons::lucide(ui.painter(), c, 16.0, provider_icon(self.active_provider()), p.text);
            }
            ui.painter().galley(pos2(r.min.x + 36.0, r.center().y - g.size().y / 2.0), g, p.text);
            ui.painter().text(pos2(menu.max.x - 12.0, r.center().y), Align2::CENTER_CENTER, kit::LUCIDE_CHEVRON_DOWN.to_string(), kit::lucide(14.0), p.text);
            if running.is_some() {
                let sr = Rect::from_center_size(pos2(r.max.x - 18.0, r.center().y), vec2(28.0, 28.0));
                let sresp = ui.interact(sr, Id::new("agent_stop"), Sense::click());
                if sresp.hovered() {
                    ui.painter().rect_filled(sr, fullapp_kit::chrome::CONTROL_RADIUS, p.band);
                }
                icons::lucide(ui.painter(), sr.center(), 16.0, "circle-stop", Color32::from_rgb(0xD0, 0x40, 0x40));
                if sresp.on_hover_text("Stop the generation").clicked() {
                    self.stop_ai();
                }
            }
            egui::Popup::menu(&resp).show(|ui| {
                ui.set_min_width(300.0);
                if let Some((_, eng, label)) = &running {
                    ui.label(RichText::new(format!("{} is working on:", eng)).size(kit::SMALL_SIZE).color(p.faint));
                    ui.label(RichText::new(label.as_str()).size(kit::BODY_SIZE));
                    ui.separator();
                } else if !self.ai_last.is_empty() {
                    ui.label(RichText::new("Last generation").size(kit::SMALL_SIZE).color(p.faint));
                    ui.label(RichText::new(self.ai_last.as_str()).size(kit::BODY_SIZE));
                    ui.separator();
                }
                self.agent_menu(ui);
            });
        });
    }

    /// Connection rows (kept for a possible account view; the side panels stay free of them).
    #[allow(dead_code)]
    pub fn agent_footer(&mut self, ui: &mut Ui, rect: Rect) {
        let p = pal(self.settings.dark_ui);
        ui.painter().rect_filled(rect, 0, p.panel);
        ui.painter().line_segment([pos2(rect.min.x, rect.min.y + 0.5), pos2(rect.max.x, rect.min.y + 0.5)], Stroke::new(1.0, p.border));
        let active = self.active_provider();
        let mut connect: Option<Provider> = None;
        for (i, (prov, title)) in [(Provider::Claude, "Claude Code"), (Provider::Codex, "Codex")].iter().enumerate() {
            let st = if *prov == Provider::Claude { self.claude.clone() } else { self.codex.clone() };
            let row = Rect::from_min_size(pos2(rect.min.x + 8.0, rect.min.y + 7.0 + 30.0 * i as f32), vec2(rect.width() - 16.0, 30.0));
            let resp = ui.interact(row, ui.id().with(("agent_row", i)), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(row.shrink2(vec2(0.0, 1.0)), 6, p.hover);
            }
            let tc = p.text;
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
                kit::paint_accent_button(ui, br, &bresp, None, "Connect");
                if bresp.clicked() {
                    connect = Some(*prov);
                    on_button = true;
                }
            } else {
                let short = line.replace("Connected · ", "");
                let g = ui.painter().layout_no_wrap(short, kit::body(kit::SMALL_SIZE), p.weak);
                let x = row.max.x - 8.0 - g.size().x;
                ui.painter().galley(pos2(x, row.center().y - g.size().y / 2.0 - 1.0), g, p.weak);
                ui.painter().circle_filled(pos2(x - 8.0, row.center().y), 3.0, dot);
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
