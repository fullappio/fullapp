//! The Style Explorer, as the original's (filmed 2026-11-19, MECHANICS.md §18): the generation
//! prompt in "Explore Styles" mode opens it at once with eight skeleton phone cards that fill
//! side by side with the app's main screen in eight different style directions (the original
//! had all eight in about 20 s). A sidebar explains it: hover a proposal to reveal its actions,
//! More Like This makes nearby variations (a new group), Remix Colors shifts the palette at
//! once, Prompt for Changes edits one, the ↻ regenerates one, Use This Style starts the full
//! app in that style.

use egui::{pos2, vec2, Align2, Color32, Context, CornerRadius, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::ai;
use crate::app::{pal, AiTarget, App, View};
use crate::icons;
use crate::layout::{self, Cx};
use crate::model::*;
use crate::render::{frame_background, paint_nodes, Paint};
use crate::theme::{self, Theme};

/// Proposals in one generation, as the original (8 cards).
pub const FIRST_BATCH: usize = 8;
/// Nearby variations made by More Like This.
pub const MORE_BATCH: usize = 4;
/// Card size of a phone proposal (the original's 300 × 655 cards, 33 px apart).
const CARD_W: f32 = 300.0;
const GAP: f32 = 33.0;
const SIDEBAR_W: f32 = 330.0;

pub struct Variant {
    /// the style's name ("Zen Sanctuary"), the direction's until the AI names it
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
    /// "Original styles", then "More like <name>" for each More Like This
    pub groups: Vec<String>,
    pub generations: usize,
    /// the proposals shown dark (the sidebar's sun / moon)
    pub dark: bool,
    /// the proposal whose "Prompt for Changes" box is open, and its text
    pub change_for: Option<usize>,
    pub change_text: String,
    /// pictures attached to the app prompt, shown to the AI with every proposal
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
    /// The app prompt in Explore Styles mode: open the explorer and ask for eight proposals.
    pub fn start_explorer(&mut self, idea: &str, desktop: bool) {
        let refs = self.take_attachments();
        let mut ex = Explorer { idea: idea.to_string(), desktop, variants: Vec::new(), groups: vec!["Original styles".into()], generations: 0, dark: false, change_for: None, change_text: String::new(), refs };
        for (name, preset, direction) in crate::prompts::pick_directions(0, FIRST_BATCH) {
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
        let label = format!("Style: {}", v.name);
        self.start_ai(req, AiTarget::Variant(i), label);
    }

    fn more_like(&mut self, i: usize) {
        let Some(ex) = self.explorer.as_mut() else { return };
        let Some(src) = ex.variants.get(i) else { return };
        let (name, direction, preset, th, root) = (src.name.clone(), src.direction.clone(), src.preset.clone(), src.theme.clone(), src.root.clone());
        ex.groups.push(format!("More like {name}"));
        let g = ex.groups.len() - 1;
        ex.generations += 1;
        let first = ex.variants.len();
        for k in 0..MORE_BATCH {
            let mut t = th.clone();
            if k > 0 {
                // the nearby variations shift the accent a little each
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
            d.name = crate::generator::title_from_prompt(&ex.idea);
        }
        d.theme = th.clone();
        d.generated_theme = Some(th);
        d.prompts.push(ex.idea.clone());
        let mut f = Frame::new("Home", dev, root);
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

    pub fn explorer_ui(&mut self, ctx: &Context) {
        let p = pal(self.settings.dark_ui);
        let Some(ex) = self.explorer.as_ref() else {
            self.view = View::Editor;
            return;
        };
        let (n_ready, n_gen) = (ex.ready(), ex.generations);
        let groups: Vec<(String, usize)> = ex.groups.iter().enumerate().map(|(g, t)| (t.clone(), ex.variants.iter().filter(|v| v.group == g && v.root.is_some()).count())).collect();
        let mut back = false;
        let mut toggle_dark = false;
        egui::SidePanel::left("design_explorer_side").show_separator_line(false).exact_width(SIDEBAR_W).resizable(false).frame(egui::Frame::new().fill(p.panel).inner_margin(egui::Margin { left: 30, right: 22, top: 16, bottom: 16 })).show(ctx, |ui| {
            ui.set_style(self.ui_style());
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let w = ui.available_width();
            let panel = ui.max_rect();
            ui.painter().line_segment([pos2(panel.max.x + 22.0 - 0.5, panel.min.y - 16.0), pos2(panel.max.x + 22.0 - 0.5, panel.max.y + 16.0)], Stroke::new(1.0, Color32::from_rgb(0xE9, 0xE9, 0xEA)));
            let (top, _) = ui.allocate_exact_size(vec2(w, 26.0), Sense::hover());
            let br = Rect::from_center_size(pos2(top.min.x + 0.0, top.center().y), vec2(24.0, 24.0));
            if ui.interact(br, Id::new("ex_back"), Sense::click()).on_hover_text("Back to Design").clicked() {
                back = true;
            }
            icons::lucide(ui.painter(), br.center(), 14.0, "arrow-left", p.weak);
            let sr = Rect::from_center_size(pos2(top.max.x - 0.0, top.center().y), vec2(24.0, 24.0));
            if ui.interact(sr, Id::new("ex_dark"), Sense::click()).on_hover_text("Show the proposals light or dark").clicked() {
                toggle_dark = true;
            }
            icons::lucide(ui.painter(), sr.center(), 14.0, "sun", p.weak);
            ui.add_space(18.0);
            for line in ["Style", "Explorer"] {
                let (r, _) = ui.allocate_exact_size(vec2(w, 33.0), Sense::hover());
                ui.painter().text(pos2(r.min.x, r.center().y), Align2::LEFT_CENTER, line, icons::ui_font(31.0, 500), p.text);
            }
            ui.add_space(10.0);
            let desc = "Browse and refine style directions for your app. Once you find a direction you like, click \"Use This Style\" to start full generation.";
            let g = ui.painter().layout(desc.to_string(), icons::ui_font(11.5, 400), p.weak, w);
            let (r, _) = ui.allocate_exact_size(vec2(w, g.size().y), Sense::hover());
            ui.painter().galley(r.min, g, p.weak);
            ui.add_space(10.0);
            let (r, _) = ui.allocate_exact_size(vec2(w, 14.0), Sense::hover());
            ui.painter().text(pos2(r.min.x, r.center().y), Align2::LEFT_CENTER, format!("{n_ready} variants across {n_gen} generations"), crate::icons::ui_mono(10.0), p.faint);
            ui.add_space(14.0);
            let (r, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
            ui.painter().line_segment([pos2(r.min.x - 14.0, r.center().y), pos2(r.max.x + 0.0, r.center().y)], Stroke::new(1.0, p.border));
            ui.add_space(14.0);
            let tips: [(&str, &str, &str); 6] = [
                ("", "Hover any variant", " to reveal actions"),
                ("", "More Like This", " creates nearby variations"),
                ("", "Remix Colors", " shifts the palette instantly"),
                ("", "Prompt", " for specific modifications"),
                ("Click ", "Regenerate", " to fix issues"),
                ("Click ", "Use This Style", " to start building"),
            ];
            for (k, (pre, key, rest)) in tips.iter().enumerate() {
                let (r, _) = ui.allocate_exact_size(vec2(w, 25.0), Sense::hover());
                ui.painter().text(pos2(r.min.x, r.center().y), Align2::LEFT_CENTER, format!("{}.", k + 1), crate::icons::ui_mono(11.5), p.text);
                let mut job = egui::text::LayoutJob::default();
                let plain = egui::TextFormat::simple(icons::ui_font(11.5, 400), p.weak);
                let strong = egui::TextFormat::simple(icons::ui_font(11.5, 500), p.text);
                // the first tip's key words are plain in the original; the others stand out
                let (kf, pf) = if k == 0 { (plain.clone(), plain.clone()) } else { (strong.clone(), plain.clone()) };
                job.append(pre, 0.0, pf.clone());
                job.append(key, 0.0, kf);
                job.append(rest, 0.0, pf);
                let g = ui.painter().layout_job(job);
                ui.painter().galley(pos2(r.min.x + 22.0, r.center().y - g.size().y / 2.0), g, p.text);
            }
            ui.add_space(14.0);
            let (r, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
            ui.painter().line_segment([pos2(r.min.x - 14.0, r.center().y), pos2(r.max.x + 0.0, r.center().y)], Stroke::new(1.0, p.border));
            ui.add_space(12.0);
            for (gi, (title, count)) in groups.iter().enumerate() {
                let (r, _) = ui.allocate_exact_size(vec2(w, 28.0), Sense::hover());
                let dot = if gi == 0 { Color32::from_rgb(0x43, 0xA0, 0x47) } else { p.accent };
                ui.painter().circle_filled(pos2(r.min.x + 4.0, r.center().y), 4.0, dot);
                let g = ui.painter().layout_no_wrap(title.clone(), icons::ui_font(11.5, 500), p.text);
                let tw = g.size().x;
                ui.painter().galley(pos2(r.min.x + 16.0, r.center().y - g.size().y / 2.0), g, p.text);
                let cr = Rect::from_min_size(pos2(r.min.x + 16.0 + tw + 6.0, r.center().y - 8.0), vec2(14.0 + 6.0 * (count.to_string().len() as f32 - 1.0), 16.0));
                ui.painter().rect_filled(cr, 4, p.hover);
                ui.painter().text(cr.center(), Align2::CENTER_CENTER, count.to_string(), icons::ui_font(10.0, 400), p.faint);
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
        egui::CentralPanel::default().frame(egui::Frame::new().fill(p.panel)).show(ctx, |ui| {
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
                                let g = painter.layout(e.chars().take(140).collect::<String>(), icons::ui_font(11.0, 400), Color32::from_rgb(0xB0, 0x30, 0x30), r.width() - 40.0);
                                let pos = pos2(r.center().x - g.size().x / 2.0, r.center().y - g.size().y - 4.0);
                                painter.rect_filled(Rect::from_min_size(pos - vec2(8.0, 6.0), g.size() + vec2(16.0, 12.0)), 6, Color32::from_rgba_unmultiplied(255, 255, 255, 230));
                                painter.galley(pos, g, Color32::from_rgb(0xB0, 0x30, 0x30));
                            }
                        }
                    }
                    ui.painter().rect_stroke(r, 10, Stroke::new(1.0, Color32::from_rgb(0xE4, 0xE4, 0xE5)), StrokeKind::Inside);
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
            // Pixabay asks for a mention wherever its photos appear
            if self.photos.take_shown() {
                let r = ui.max_rect();
                ui.painter().text(r.right_bottom() + vec2(-16.0, -12.0), Align2::RIGHT_BOTTOM, "Photos: Pixabay", icons::ui_font(10.5, 400), p.faint);
            }
        });
        // the "Prompt for Changes" box
        if let Some(i) = self.explorer.as_ref().and_then(|e| e.change_for) {
            let mut submit = false;
            let mut close = false;
            egui::Area::new(Id::new("design_ex_change")).anchor(egui::Align2::CENTER_BOTTOM, vec2(0.0, -40.0)).order(egui::Order::Foreground).show(ctx, |ui| {
                egui::Frame::new().fill(p.panel).stroke(Stroke::new(1.0, p.border)).corner_radius(14).inner_margin(12).shadow(egui::epaint::Shadow { offset: [0, 6], blur: 24, spread: 0, color: Color32::from_black_alpha(30) }).show(ui, |ui| {
                    ui.set_width(560.0);
                    let name = self.explorer.as_ref().and_then(|e| e.variants.get(i)).map(|v| v.name.clone()).unwrap_or_default();
                    ui.label(egui::RichText::new(format!("Changes to \"{name}\"")).size(11.5).color(p.weak));
                    ui.add_space(6.0);
                    if let Some(ex) = self.explorer.as_mut() {
                        let te = ui.add(egui::TextEdit::singleline(&mut ex.change_text).hint_text("Describe what to change…").desired_width(f32::INFINITY));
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

/// A grey phone card while its proposal is being made: the original shows several layouts
/// (a big picture, a list of rows, a profile with buttons), breathing like the frame skeleton.
fn card_skeleton(painter: &egui::Painter, r: Rect, i: usize, now: f64) {
    painter.rect_filled(r, 10, Color32::from_rgb(0xF6, 0xF6, 0xF6));
    let pulse = crate::ui_canvas::skeleton_pulse(now % 3.0 + 0.7);
    let c = |a: f32| {
        let v = 0xF6 as f32 + (0xE2 as f32 - 0xF6 as f32) * a * pulse;
        Color32::from_gray(v as u8)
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
    // the tab bar dots
    for k2 in 0..4 {
        painter.rect_filled(at(52.0 + k2 as f32 * 58.0, 617.0, 20.0, 20.0), rr, c(1.0));
    }
}

fn frosted(painter: &egui::Painter, r: Rect, radius: u8) {
    painter.rect_filled(r, radius, Color32::from_rgba_unmultiplied(0xFA, 0xFA, 0xFA, 232));
    painter.rect_stroke(r, radius, Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 200)), StrokeKind::Inside);
}

/// The actions over a hovered proposal: a frosted strip at the top with ↻ (regenerate), and a
/// frosted panel at the bottom with More Like This, Remix Colors, Prompt for Changes and the
/// black Use This Style button.
fn card_overlay(ui: &mut Ui, r: Rect, i: usize, name: &str, prompting: bool) -> Option<(usize, &'static str)> {
    let painter = ui.painter().clone();
    let mut out = None;
    let top = Rect::from_min_size(r.min + vec2(8.0, 6.0), vec2(r.width() - 16.0, 44.0));
    frosted(&painter, top, 10);
    // the style's name at the left of the strip (the original's "Otl Aicher Yoga Functionalism")
    let mut job = egui::text::LayoutJob::simple_singleline(name.to_string(), icons::ui_font(12.0, 500), Color32::from_rgb(0x1A, 0x1A, 0x1C));
    job.wrap.max_width = top.width() - 54.0;
    job.wrap.max_rows = 1;
    job.wrap.overflow_character = Some('…');
    let g = painter.layout_job(job);
    painter.galley(pos2(top.min.x + 12.0, top.center().y - g.size().y / 2.0), g, Color32::BLACK);
    let rg = Rect::from_center_size(pos2(top.max.x - 20.0, top.center().y), vec2(26.0, 26.0));
    let rresp = ui.interact(rg, Id::new(("ex_regen", i)), Sense::click());
    if rresp.hovered() {
        painter.rect_filled(rg, 6, Color32::from_black_alpha(14));
    }
    icons::lucide(&painter, rg.center(), 14.0, "refresh-cw", Color32::from_rgb(0x55, 0x55, 0x58));
    if rresp.on_hover_text("Regenerate").clicked() {
        out = Some((i, "regen"));
    }
    let panel = Rect::from_min_max(pos2(r.min.x + 8.0, r.max.y - 160.0), pos2(r.max.x - 8.0, r.max.y - 8.0));
    frosted(&painter, panel, 10);
    let items: [(&str, &'static str); 3] = [("More Like This", "more"), ("Remix Colors", "remix"), ("Prompt for Changes", "prompt")];
    for (k, (label, key)) in items.iter().enumerate() {
        let row = Rect::from_min_size(pos2(panel.min.x + 6.0, panel.min.y + 8.0 + k as f32 * 34.0), vec2(panel.width() - 12.0, 32.0));
        let resp = ui.interact(row, Id::new(("ex_act", i, k)), Sense::click());
        if resp.hovered() || (prompting && *key == "prompt") {
            painter.rect_filled(row, 6, Color32::from_black_alpha(12));
        }
        painter.text(row.center(), Align2::CENTER_CENTER, *label, icons::ui_font(11.5, 400), Color32::from_rgb(0x1A, 0x1A, 0x1C));
        if resp.clicked() {
            out = Some((i, *key));
        }
    }
    let ub = Rect::from_min_max(pos2(panel.min.x + 8.0, panel.max.y - 40.0), pos2(panel.max.x - 8.0, panel.max.y - 8.0));
    let uresp = ui.interact(ub, Id::new(("ex_use", i)), Sense::click());
    painter.rect_filled(ub, 6, if uresp.hovered() { Color32::from_rgb(0x2A, 0x2A, 0x2E) } else { Color32::from_rgb(0x11, 0x11, 0x14) });
    painter.text(ub.center(), Align2::CENTER_CENTER, "Use This Style", icons::ui_font(11.5, 500), Color32::WHITE);
    if uresp.clicked() {
        out = Some((i, "use"));
    }
    out
}

fn retry_button(ui: &mut Ui, r: Rect, i: usize) -> Option<(usize, &'static str)> {
    let b = Rect::from_center_size(pos2(r.center().x, r.center().y + 34.0), vec2(110.0, 30.0));
    let resp = ui.interact(b, Id::new(("ex_retry", i)), Sense::click());
    ui.painter().rect_filled(b, 6, Color32::from_rgb(0x11, 0x11, 0x14));
    ui.painter().text(b.center(), Align2::CENTER_CENTER, "Try again", icons::ui_font(11.5, 500), Color32::WHITE);
    resp.clicked().then_some((i, "regen"))
}
