use fullapp_i18n::t;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_theme::{color, Role};

use crate::design::ai;
use crate::design::app::{AiTarget, App, View};
use crate::design::icons;
use fullapp_ui as kit;
use crate::design::layout::{self, Cx};
use crate::design::model::*;
use crate::design::render::{frame_background, paint_nodes, Paint};
use crate::design::theme::{self, Theme};

pub const FIRST_BATCH: usize = 8;
pub const MORE_BATCH: usize = 4;
const CARD_W: f32 = 300.0;
const GAP: f32 = 33.0;
const SIDEBAR_W: f32 = 330.0;

pub struct Variant {
    pub name: String,
    pub direction: String,
    pub preset: String,
    pub theme: Theme,
    pub root: Option<Node>,
    pub busy: bool,
    pub error: Option<String>,
    pub group: usize,
}

pub struct Explorer {
    pub idea: String,
    pub desktop: bool,
    pub variants: Vec<Variant>,
    pub groups: Vec<String>,
    pub generations: usize,
    pub dark: bool,
    pub change_for: Option<usize>,
    pub change_text: String,
    pub refs: Vec<std::path::PathBuf>,
}

impl Explorer {
    pub fn ready(&self) -> usize {
        self.variants.iter().filter(|v| v.root.is_some()).count()
    }
}

fn preset_theme(name: &str) -> Theme {
    theme::presets().into_iter().find(|p| p.name == name).unwrap_or_else(theme::default_theme)
}

impl App {
    pub fn start_explorer(&mut self, idea: &str, desktop: bool) {
        let refs = self.take_attachments();
        let mut ex = Explorer { idea: idea.to_string(), desktop, variants: Vec::new(), groups: vec![t!("design-original-styles")], generations: 0, dark: false, change_for: None, change_text: String::new(), refs };
        for (name, preset, direction) in crate::design::prompts::pick_directions(0, FIRST_BATCH) {
            let mut th = preset_theme(preset);
            th.name = name.to_string();
            ex.variants.push(Variant { name: name.into(), direction: direction.into(), preset: preset.into(), theme: th, root: None, busy: true, error: None, group: 0 });
        }
        ex.generations = 1;
        self.explorer = Some(ex);
        self.view = View::Explorer;
        for i in 0..FIRST_BATCH {
            self.request_variant(i, None, None);
        }
    }

    fn request_variant(&mut self, i: usize, base: Option<Node>, change: Option<String>) {
        let Some(ex) = self.explorer.as_mut() else { return };
        let Some(v) = ex.variants.get_mut(i) else { return };
        v.busy = true;
        v.error = None;
        let req = ai::Request::Variant { idea: ex.idea.clone(), desktop: ex.desktop, direction: format!("{} — {}", v.name, v.direction), theme: v.theme.clone(), base, change, refs: ex.refs.clone() };
        let label = t!("design-style-label", name = v.name.as_str());
        self.start_ai(req, AiTarget::Variant(i), label);
    }

    fn more_like(&mut self, i: usize) {
        let Some(ex) = self.explorer.as_mut() else { return };
        let Some(src) = ex.variants.get(i) else { return };
        let (name, direction, preset, th, root) = (src.name.clone(), src.direction.clone(), src.preset.clone(), src.theme.clone(), src.root.clone());
        ex.groups.push(t!("design-more-like", name = name.as_str()));
        let g = ex.groups.len() - 1;
        ex.generations += 1;
        let first = ex.variants.len();
        for k in 0..MORE_BATCH {
            let mut t = th.clone();
            if k > 0 {
                t.remix(k as u64 * 23);
            }
            ex.variants.push(Variant { name: format!("{name} {}", k + 1), direction: direction.clone(), preset: preset.clone(), theme: t, root: None, busy: true, error: None, group: g });
        }
        for k in 0..MORE_BATCH {
            self.request_variant(first + k, root.clone(), None);
        }
    }

    fn stop_explorer(&mut self) {
        self.ai_jobs.retain(|(job, target)| {
            if matches!(target, AiTarget::Variant(_)) {
                job.stop();
                return false;
            }
            true
        });
        self.ai_queue.retain(|job| !matches!(job.target, AiTarget::Variant(_)));
    }

    fn use_style(&mut self, i: usize) {
        self.stop_explorer();
        let Some(ex) = self.explorer.take() else { return };
        let Some(v) = ex.variants.get(i) else { return };
        let Some(root) = v.root.clone() else { return };
        let dev = if ex.desktop { "desktop" } else { DEFAULT_PHONE };
        let mut th = v.theme.clone();
        th.name = v.name.clone();
        let Some(d) = self.design_mut() else { return };
        if d.frames.is_empty() {
            d.name = crate::design::generator::title_from_prompt(&ex.idea);
        }
        d.theme = th.clone();
        d.generated_theme = Some(th);
        d.prompts.push(ex.idea.clone());
        let mut f = Frame::new(&t!("design-home"), dev, root);
        f.prompt = ex.idea.clone();
        let fid = d.add_frame(f);
        self.view = View::Editor;
        self.fit_pending = true;
        self.studio = None;
        self.sel_node = None;
        self.sel_frame = None;
        let style = Some(v.preset.clone());
        self.start_app_generation(&ex.idea, ex.desktop, style, Some(fid), ex.refs.clone());
    }

    pub fn explorer_ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let dark_ui = self.settings.dark_ui;
        let Some(ex) = self.explorer.as_ref() else {
            self.view = View::Editor;
            return;
        };
        let (n_ready, n_gen) = (ex.ready(), ex.generations);
        let groups: Vec<(String, usize)> = ex.groups.iter().enumerate().map(|(g, t)| (t.clone(), ex.variants.iter().filter(|v| v.group == g && v.root.is_some()).count())).collect();
        let mut back = false;
        let mut toggle_dark = false;
        egui::SidePanel::left("design_explorer_side").show_separator_line(false).exact_width(SIDEBAR_W).resizable(false).frame(egui::Frame::new().fill(color(&dark_ui, Role::SurfacePanel)).inner_margin(egui::Margin { left: 30, right: 22, top: 16, bottom: 16 })).show_inside(ui, |ui| {
            ui.set_style(self.ui_style());
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let w = ui.available_width();
            let panel = ui.max_rect();
            ui.painter().line_segment([pos2(panel.max.x + 22.0 - 0.5, panel.min.y - 16.0), pos2(panel.max.x + 22.0 - 0.5, panel.max.y + 16.0)], Stroke::new(1.0, color(&dark_ui, Role::Line)));
            ui.horizontal(|ui| {
                if crate::design::ui_left::icon_button(ui, "arrow-left", &t!("design-back-to-design")).clicked() {
                    back = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::design::ui_left::icon_button(ui, "sun", &t!("design-show-the-proposals-light-or-dark")).clicked() {
                        toggle_dark = true;
                    }
                });
            });
            ui.add_space(14.0);
            ui.label(egui::RichText::new(&t!("design-style-explorer")).font(kit::bold(kit::HEADING_SIZE)).color(color(&dark_ui, Role::Text)));
            ui.add_space(8.0);
            let desc = t!("design-style-explorer-help");
            let g = ui.painter().layout(desc.to_string(), kit::body(kit::LABEL_SIZE), color(&dark_ui, Role::TextMuted), w);
            let (r, _) = ui.allocate_exact_size(vec2(w, g.size().y), Sense::hover());
            ui.painter().galley(r.min, g, color(&dark_ui, Role::TextMuted));
            ui.add_space(10.0);
            let (r, _) = ui.allocate_exact_size(vec2(w, 14.0), Sense::hover());
            ui.painter().text(pos2(r.min.x, r.center().y), Align2::LEFT_CENTER, t!("design-variants-across", variants = n_ready, generations = n_gen), kit::body(kit::SMALL_SIZE), color(&dark_ui, Role::TextMuted));
            ui.add_space(14.0);
            let (r, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
            ui.painter().line_segment([pos2(r.min.x - 14.0, r.center().y), pos2(r.max.x + 0.0, r.center().y)], Stroke::new(1.0, color(&dark_ui, Role::Line)));
            ui.add_space(14.0);
            let tips: [(&str, &str, &str); 6] = [
                ("", &t!("design-hover-any-variant"), &t!("design-to-reveal-actions")),
                ("", &t!("design-more-like-this"), &t!("design-creates-nearby-variations")),
                ("", &t!("design-remix-colors"), &t!("design-shifts-the-palette-instantly")),
                ("", &t!("design-prompt"), &t!("design-for-specific-modifications")),
                (&t!("design-click"), &t!("design-regenerate"), &t!("design-to-fix-issues")),
                (&t!("design-click"), &t!("design-use-this-style"), &t!("design-to-start-building")),
            ];
            for (k, (pre, key, rest)) in tips.iter().enumerate() {
                let (r, _) = ui.allocate_exact_size(vec2(w, 25.0), Sense::hover());
                ui.painter().text(pos2(r.min.x, r.center().y), Align2::LEFT_CENTER, format!("{}.", k + 1), kit::body(kit::LABEL_SIZE), color(&dark_ui, Role::Text));
                let mut job = egui::text::LayoutJob::default();
                let plain = egui::TextFormat::simple(kit::body(kit::LABEL_SIZE), color(&dark_ui, Role::TextMuted));
                let strong = egui::TextFormat::simple(kit::semibold(kit::LABEL_SIZE), color(&dark_ui, Role::Text));
                let (kf, pf) = if k == 0 { (plain.clone(), plain.clone()) } else { (strong.clone(), plain.clone()) };
                job.append(pre, 0.0, pf.clone());
                job.append(key, 0.0, kf);
                job.append(rest, 0.0, pf);
                let g = ui.painter().layout_job(job);
                ui.painter().galley(pos2(r.min.x + 22.0, r.center().y - g.size().y / 2.0), g, color(&dark_ui, Role::Text));
            }
            ui.add_space(14.0);
            let (r, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
            ui.painter().line_segment([pos2(r.min.x - 14.0, r.center().y), pos2(r.max.x + 0.0, r.center().y)], Stroke::new(1.0, color(&dark_ui, Role::Line)));
            ui.add_space(12.0);
            for (gi, (title, count)) in groups.iter().enumerate() {
                let (r, _) = ui.allocate_exact_size(vec2(w, 28.0), Sense::hover());
                let dot = if gi == 0 { color(&dark_ui, Role::DesignGroupFirst) } else { color(&dark_ui, Role::Accent) };
                ui.painter().circle_filled(pos2(r.min.x + 4.0, r.center().y), 4.0, dot);
                let g = ui.painter().layout_no_wrap(title.clone(), kit::semibold(kit::LABEL_SIZE), color(&dark_ui, Role::Text));
                let tw = g.size().x;
                ui.painter().galley(pos2(r.min.x + 16.0, r.center().y - g.size().y / 2.0), g, color(&dark_ui, Role::Text));
                let cr = Rect::from_min_size(pos2(r.min.x + 16.0 + tw + 6.0, r.center().y - 8.0), vec2(14.0 + 6.0 * (count.to_string().len() as f32 - 1.0), 16.0));
                ui.painter().rect_filled(cr, 4, color(&dark_ui, Role::SurfaceRaised));
                ui.painter().text(cr.center(), Align2::CENTER_CENTER, count.to_string(), kit::body(kit::SMALL_SIZE), color(&dark_ui, Role::TextMuted));
            }
        });
        if back {
            self.stop_explorer();
            self.explorer = None;
            self.view = View::Editor;
            return;
        }
        if toggle_dark {
            if let Some(ex) = self.explorer.as_mut() {
                ex.dark = !ex.dark;
            }
        }
        let mut act: Option<(usize, &'static str)> = None;
        egui::CentralPanel::default().frame(egui::Frame::new().fill(color(&dark_ui, Role::SurfacePanel))).show_inside(ui, |ui| {
            ui.set_style(self.ui_style());
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let Some(ex) = self.explorer.as_ref() else { return };
                let card_h = if ex.desktop { CARD_W * 1024.0 / 1440.0 * 2.0 } else { CARD_W * 956.0 / 440.0 };
                let card_w = if ex.desktop { CARD_W * 2.0 } else { CARD_W };
                let avail = ui.available_width() - 20.0;
                let cols = (((avail + GAP) / (card_w + GAP)).floor() as usize).max(1);
                let now = ui.ctx().input(|i| i.time);
                let start = ui.cursor().min + vec2(20.0, 12.0);
                let n = ex.variants.len();
                let rows = n.div_ceil(cols);
                ui.allocate_exact_size(vec2(avail, rows as f32 * (card_h + GAP) + 24.0), Sense::hover());
                let mut animating = false;
                for (i, v) in ex.variants.iter().enumerate() {
                    let (row, col) = (i / cols, i % cols);
                    let r = Rect::from_min_size(start + vec2(col as f32 * (card_w + GAP), row as f32 * (card_h + GAP)), vec2(card_w, card_h));
                    if !r.intersects(ui.clip_rect()) {
                        continue;
                    }
                    let resp = ui.interact(r, Id::new(("ex_card", i)), Sense::hover());
                    let painter = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
                    match (&v.root, v.busy) {
                        (Some(root), false) => {
                            let size = if ex.desktop { vec2(1440.0, 1024.0) } else { vec2(440.0, 956.0) };
                            painter.rect_filled(r, 10, frame_background(&v.theme, ex.dark));
                            let zoom = r.width() / size.x;
                            let expanded = layout::expand(root, &[]);
                            let cx = Cx { painter: &painter, theme: &v.theme };
                            let laid = layout::layout(&expanded, size, &cx);
                            paint_nodes(&Paint { painter: &painter, origin: r.min, zoom, theme: &v.theme, dark: ex.dark, photos: &self.photos }, &laid);
                        }
                        _ => {
                            card_skeleton(&painter, r, i, now);
                            animating = true;
                            if let Some(e) = &v.error {
                                let g = painter.layout(e.chars().take(140).collect::<String>(), kit::body(kit::SMALL_SIZE), color(&dark_ui, Role::DesignError), r.width() - 40.0);
                                let pos = pos2(r.center().x - g.size().x / 2.0, r.center().y - g.size().y - 4.0);
                                painter.rect_filled(Rect::from_min_size(pos - vec2(8.0, 6.0), g.size() + vec2(16.0, 12.0)), 6, color(&dark_ui, Role::DesignErrorFill));
                                painter.galley(pos, g, color(&dark_ui, Role::DesignError));
                            }
                        }
                    }
                    ui.painter().rect_stroke(r, 10, Stroke::new(1.0, color(&dark_ui, Role::Line)), StrokeKind::Inside);
                    let over = resp.contains_pointer();
                    let show = (over || ex.change_for == Some(i)) && v.root.is_some() && !v.busy;
                    if v.error.is_some() && over {
                        if let Some(a) = retry_button(ui, r, i) {
                            act = Some(a);
                        }
                    }
                    if show {
                        if let Some(a) = card_overlay(ui, r, i, &v.name, ex.change_for == Some(i)) {
                            act = Some(a);
                        }
                    }
                }
                if animating {
                    ui.ctx().request_repaint();
                }
            });
            if self.photos.take_shown() {
                let r = ui.max_rect();
                ui.painter().text(r.right_bottom() + vec2(-16.0, -12.0), Align2::RIGHT_BOTTOM, &t!("design-photos-pixabay"), kit::body(kit::SMALL_SIZE), color(&dark_ui, Role::TextMuted));
            }
        });
        if let Some(i) = self.explorer.as_ref().and_then(|e| e.change_for) {
            let mut submit = false;
            let mut close = false;
            egui::Area::new(Id::new("design_ex_change")).anchor(egui::Align2::CENTER_BOTTOM, vec2(0.0, -40.0)).order(egui::Order::Foreground).show(&ctx, |ui| {
                ui.set_style(self.ui_style());
                egui::Frame::new().fill(color(&dark_ui, Role::SurfacePanel)).stroke(Stroke::new(1.0, color(&dark_ui, Role::Line))).corner_radius(fullapp_ui::chrome::PANEL_RADIUS).inner_margin(12).shadow(egui::epaint::Shadow { offset: [0, 6], blur: 24, spread: 0, color: color(&dark_ui, Role::DesignShadowSoft) }).show(ui, |ui| {
                    ui.set_width(560.0);
                    let name = self.explorer.as_ref().and_then(|e| e.variants.get(i)).map(|v| v.name.clone()).unwrap_or_default();
                    kit::field_label(ui, &t!("design-changes-to", name = name.as_str()));
                    if let Some(ex) = self.explorer.as_mut() {
                        let te = ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut ex.change_text).hint_text(&t!("design-describe-what-to-change")).vertical_align(egui::Align::Center));
                        te.request_focus();
                        if ui.input(|k| k.key_pressed(Key::Enter)) && !ex.change_text.trim().is_empty() {
                            submit = true;
                        }
                        if ui.input(|k| k.key_pressed(Key::Escape)) {
                            close = true;
                        }
                    }
                });
            });
            if submit {
                let (text, base) = {
                    let ex = self.explorer.as_mut().unwrap();
                    ex.change_for = None;
                    (std::mem::take(&mut ex.change_text), ex.variants.get(i).and_then(|v| v.root.clone()))
                };
                self.request_variant(i, base, Some(text));
            } else if close {
                if let Some(ex) = self.explorer.as_mut() {
                    ex.change_for = None;
                }
            }
        }
        if let Some((i, what)) = act {
            match what {
                "more" => self.more_like(i),
                "remix" => {
                    if let Some(v) = self.explorer.as_mut().and_then(|e| e.variants.get_mut(i)) {
                        v.theme.remix(ctx.cumulative_pass_nr().wrapping_mul(2654435761));
                    }
                }
                "prompt" => {
                    if let Some(ex) = self.explorer.as_mut() {
                        ex.change_for = Some(i);
                        ex.change_text.clear();
                    }
                }
                "regen" => {
                    if let Some(v) = self.explorer.as_mut().and_then(|e| e.variants.get_mut(i)) {
                        v.root = None;
                    }
                    self.request_variant(i, None, None);
                }
                "use" => self.use_style(i),
                _ => {}
            }
        }
    }
}

fn card_skeleton(painter: &egui::Painter, r: Rect, i: usize, now: f64) {
    let (base, pulsed) = (color(painter.ctx(), Role::DesignCardSkeleton), color(painter.ctx(), Role::DesignCardSkeletonPulse));
    painter.rect_filled(r, 10, base);
    let pulse = crate::design::ui_canvas::skeleton_pulse(now % 3.0 + 0.7);
    let c = |a: f32| {
        let v = base.r() as f32 + (pulsed.r() as f32 - base.r() as f32) * a * pulse;
        Color32::from_rgb(v as u8, v as u8, v as u8)
    };
    let k = r.width() / 300.0;
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(r.min + vec2(x, y) * k, vec2(w, h) * k);
    let rr = CornerRadius::same((6.0 * k) as u8);
    painter.rect_filled(at(14.0, 8.0, 272.0, 18.0), rr, c(1.0));
    match i % 3 {
        0 => {
            painter.rect_filled(at(14.0, 43.0, 272.0, 402.0), rr, c(1.0));
            painter.rect_filled(at(14.0, 455.0, 272.0, 10.0), rr, c(0.8));
            painter.rect_filled(at(14.0, 472.0, 90.0, 10.0), rr, c(0.8));
            painter.rect_filled(at(14.0, 498.0, 272.0, 36.0), rr, c(1.0));
        }
        1 => {
            for k2 in 0..4 {
                let y = 52.0 + k2 as f32 * 55.0;
                painter.rect_filled(at(14.0, y, 44.0, 44.0), rr, c(1.0));
                painter.rect_filled(at(68.0, y + 8.0, 218.0, 10.0), rr, c(0.8));
                painter.rect_filled(at(68.0, y + 26.0, 76.0, 8.0), rr, c(0.8));
            }
        }
        _ => {
            painter.circle_filled(r.min + vec2(150.0, 72.0) * k, 30.0 * k, c(1.0));
            painter.rect_filled(at(94.0, 112.0, 112.0, 10.0), rr, c(0.8));
            painter.rect_filled(at(112.0, 130.0, 76.0, 8.0), rr, c(0.8));
            for k2 in 0..3 {
                painter.rect_filled(at(14.0, 165.0 + k2 as f32 * 46.0, 272.0, 36.0), rr, c(1.0));
            }
            painter.rect_filled(at(14.0, 568.0, 132.0, 36.0), rr, c(1.0));
            painter.rect_filled(at(154.0, 568.0, 132.0, 36.0), rr, c(1.0));
        }
    }
    for k2 in 0..4 {
        painter.rect_filled(at(52.0 + k2 as f32 * 58.0, 617.0, 20.0, 20.0), rr, c(1.0));
    }
}

fn frosted(painter: &egui::Painter, r: Rect, radius: u8) {
    painter.rect_filled(r, radius, color(painter.ctx(), Role::DesignFrost));
    painter.rect_stroke(r, radius, Stroke::new(1.0, color(painter.ctx(), Role::DesignFrostEdge)), StrokeKind::Inside);
}

fn card_overlay(ui: &mut Ui, r: Rect, i: usize, name: &str, prompting: bool) -> Option<(usize, &'static str)> {
    let painter = ui.painter().clone();
    let mut out = None;
    let top = Rect::from_min_size(r.min + vec2(8.0, 6.0), vec2(r.width() - 16.0, 44.0));
    frosted(&painter, top, 10);
    let mut job = egui::text::LayoutJob::simple_singleline(name.to_string(), kit::semibold(kit::BODY_SIZE), color(ui, Role::DesignFrostText));
    job.wrap.max_width = top.width() - 54.0;
    job.wrap.max_rows = 1;
    job.wrap.overflow_character = Some('…');
    let g = painter.layout_job(job);
    painter.galley(pos2(top.min.x + 12.0, top.center().y - g.size().y / 2.0), g, color(ui, Role::DesignFrostText));
    let rg = Rect::from_center_size(pos2(top.max.x - 20.0, top.center().y), vec2(26.0, 26.0));
    let rresp = ui.interact(rg, Id::new(("ex_regen", i)), Sense::click());
    if rresp.hovered() {
        painter.rect_filled(rg, 6, color(ui, Role::DesignFrostHover));
    }
    icons::lucide(&painter, rg.center(), 14.0, "refresh-cw", color(ui, Role::DesignFrostIcon));
    if rresp.on_hover_text(&t!("design-regenerate")).clicked() {
        out = Some((i, "regen"));
    }
    let panel = Rect::from_min_max(pos2(r.min.x + 8.0, r.max.y - 160.0), pos2(r.max.x - 8.0, r.max.y - 8.0));
    frosted(&painter, panel, 10);
    let items: [(&str, &'static str); 3] = [(&t!("design-more-like-this"), "more"), (&t!("design-remix-colors"), "remix"), (&t!("design-prompt-for-changes"), "prompt")];
    for (k, (label, key)) in items.iter().enumerate() {
        let row = Rect::from_min_size(pos2(panel.min.x + 6.0, panel.min.y + 8.0 + k as f32 * 34.0), vec2(panel.width() - 12.0, 32.0));
        let resp = ui.interact(row, Id::new(("ex_act", i, k)), Sense::click());
        if resp.hovered() || (prompting && *key == "prompt") {
            painter.rect_filled(row, 6, color(ui, Role::DesignFrostRow));
        }
        painter.text(row.center(), Align2::CENTER_CENTER, *label, kit::body(kit::BODY_SIZE), color(ui, Role::DesignFrostText));
        if resp.clicked() {
            out = Some((i, *key));
        }
    }
    let ub = Rect::from_min_max(pos2(panel.min.x + 8.0, panel.max.y - 40.0), pos2(panel.max.x - 8.0, panel.max.y - 8.0));
    let uresp = ui.interact(ub, Id::new(("ex_use", i)), Sense::click());
    kit::paint_accent_button(ui, ub, &uresp, None, &t!("design-use-this-style"));
    if uresp.clicked() {
        out = Some((i, "use"));
    }
    out
}

fn retry_button(ui: &mut Ui, r: Rect, i: usize) -> Option<(usize, &'static str)> {
    let b = Rect::from_center_size(pos2(r.center().x, r.center().y + 34.0), vec2(110.0, 30.0));
    let resp = ui.interact(b, Id::new(("ex_retry", i)), Sense::click());
    kit::paint_accent_button(ui, b, &resp, None, &t!("design-try-again"));
    resp.clicked().then_some((i, "regen"))
}
