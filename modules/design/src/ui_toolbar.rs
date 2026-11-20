//! Editor panels, canvas controls, prompt and minimap.

use egui::{pos2, vec2, Color32, Context, Id, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2};
use fullapp_kit::ui as kit;

use crate::app::{pal, Action, App};
use crate::icons;
use crate::model::*;

/// Where the canvas's floating pills start and how high they are (Build's zoom pill).
pub const PILL_INSET: Vec2 = vec2(16.0, 4.0);
pub const PILL_H: f32 = 36.0;

/// A tool in a pill drawn with a Lucide glyph of Design's icon font: Build's 28 px button.
fn pill_glyph(ui: &mut Ui, r: Rect, id: &str, glyph: &str, tip: &str, enabled: bool) -> egui::Response {
    let font = crate::ui_left::glyph_font(17.0);
    let resp = ui.interact(r, Id::new(("design_pill", id)), if enabled { Sense::click() } else { Sense::hover() });
    if enabled && resp.hovered() {
        ui.painter().rect_filled(r, fullapp_kit::chrome::CONTROL_RADIUS, kit::tone(ui, fullapp_kit::chrome::PANEL2));
    }
    let colour = kit::tone(ui, if enabled { fullapp_kit::chrome::TEXT } else { fullapp_kit::chrome::MUTED });
    let colour = if enabled { colour } else { colour.gamma_multiply(0.6) };
    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, icons::lucide_char(glyph), font, colour);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, tip));
    resp.on_hover_text(tip)
}

impl App {
    pub fn editor_ui(&mut self, ctx: &Context) {
        let p = pal(self.settings.dark_ui);
        let Some(snap) = self.design().cloned() else { return };
        if self.show_left {
            egui::SidePanel::left("design_left_panel")
                .exact_width(260.0)
                .resizable(false)
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(p.canvas))
                .show(ctx, |ui| {
                    ui.set_style(self.ui_style());
                    let bounds = fullapp_kit::chrome::side_card(ui, !self.settings.dark_ui);
                    let mut inner = ui.new_child(UiBuilder::new().max_rect(bounds));
                    inner.set_clip_rect(bounds);
                    self.left_panel(&mut inner, &snap)
                });
        }
        if self.show_right {
            egui::SidePanel::right("design_right_panel")
                .exact_width(285.0)
                .resizable(false)
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(p.canvas))
                .show(ctx, |ui| {
                    ui.set_style(self.ui_style());
                    let bounds = fullapp_kit::chrome::side_card(ui, !self.settings.dark_ui);
                    let mut inner = ui.new_child(UiBuilder::new().max_rect(bounds));
                    inner.set_clip_rect(bounds);
                    self.right_panel(&mut inner, &snap)
                });
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.canvas))
            .show(ctx, |ui| {
                ui.set_style(self.ui_style());
                let canvas = ui.max_rect();
                self.canvas_rect = canvas;
                let mut cui = ui.new_child(UiBuilder::new().max_rect(canvas));
                cui.set_clip_rect(canvas);
                self.canvas(&mut cui, &snap);
                let top = Rect::from_min_size(canvas.min, vec2(canvas.width(), 52.0));
                let mut tui = ui.new_child(UiBuilder::new().max_rect(top));
                self.top_bar(&mut tui, &snap);
            });
        self.prompt_bar(ctx, &snap);
        self.minimap(ctx, &snap);
        self.agent_pill(ctx);

    }

    /// The canvas's floating tools in Build's pills, at the top right: undo / redo, the canvas
    /// brightness, zoom and the generator, comments; then Share.
    fn top_bar(&mut self, ui: &mut Ui, snap: &Design) {
        let r = ui.max_rect();
        let y = r.min.y + PILL_INSET.y;
        let mut right = r.max.x - PILL_INSET.x;
        if !self.show_right {
            let b = Rect::from_min_size(pos2(right - PILL_H, y), vec2(PILL_H, PILL_H));
            kit::pill(ui, b);
            if pill_glyph(ui, Rect::from_center_size(b.center(), vec2(28.0, 28.0)), "show_right", "panel-right", "Show right panel", true).clicked() {
                self.want.push(Action::ToggleRight);
            }
            right = b.min.x - 10.0;
        }
        // Share: the accent button, its menu below
        let sr = Rect::from_min_size(pos2(right - 92.0, y), vec2(92.0, PILL_H));
        let share = ui.interact(sr, Id::new("design_share"), Sense::click());
        let glyph = (icons::lucide_char("share"), egui::FontFamily::Name("design:lucide".into()));
        kit::paint_accent_button(ui, sr, &share, Some(glyph), "Share");
        egui::Popup::menu(&share).show(|ui| {
            ui.set_min_width(200.0);
            if ui.button("Export frame as PNG").clicked() {
                self.want.push(Action::ExportPng(false));
                ui.close();
            }
            if ui.button("Export Frames as PNGs").clicked() {
                self.want.push(Action::ExportPng(true));
                ui.close();
            }
            if ui.add_enabled(!self.selected_frames().is_empty(), egui::Button::new("Send to Screen")).clicked() {
                self.want.push(Action::SendToScreen);
                ui.close();
            }
            ui.separator();
            if ui.button("Copy DSL").clicked() {
                self.want.push(Action::CopyDsl);
                ui.close();
            }
            if ui.button("Copy Theme").clicked() {
                self.want.push(Action::CopyTheme);
                ui.close();
            }
        });
        right = sr.min.x - 10.0;
        // the tools' pill: [undo redo] | [brightness] | [zoom ⌄  generator ⌄] | [comments]
        let zoom_text = format!("{:.0}%", self.zoom * 100.0);
        let zoom_font = kit::bold(kit::SECTION_SIZE);
        let zoom_w = ui.painter().layout_no_wrap(zoom_text.clone(), zoom_font.clone(), Color32::WHITE).size().x + 36.0;
        let model_w = 48.0;
        let width = 8.0 + (28.0 + 2.0) * 4.0 + zoom_w + 2.0 + model_w + 2.0 + 9.0 * 3.0 + 6.0;
        let pill = Rect::from_min_size(pos2(right - width, y), vec2(width, PILL_H));
        kit::pill(ui, pill);
        let mut x = pill.min.x + 8.0;
        let mut cell = |w: f32| {
            let c = Rect::from_min_size(pos2(x, pill.min.y + 4.0), vec2(w, 28.0));
            x += w + 2.0;
            c
        };
        let can_undo = !self.undo.is_empty() || self.pending.is_some();
        if pill_glyph(ui, cell(28.0), "undo", "undo-2", "Undo", can_undo).clicked() {
            self.want.push(Action::Undo);
        }
        if pill_glyph(ui, cell(28.0), "redo", "redo-2", "Redo", !self.redo.is_empty()).clicked() {
            self.want.push(Action::Redo);
        }
        let d1 = cell(5.0);
        kit::pill_divider(ui, pill, d1.center().x);
        let sun = if snap.dark { "moon" } else { "sun" };
        if pill_glyph(ui, cell(28.0), "brightness", sun, "Toggle Canvas Theme Brightness", true).clicked() {
            self.want.push(Action::ToggleCanvasDark);
        }
        let d2 = cell(5.0);
        kit::pill_divider(ui, pill, d2.center().x);
        // zoom: the value and a chevron, its menu below
        let zr = cell(zoom_w);
        let zresp = kit::pill_button(ui, zr, Id::new("design_zoom"), "", zoom_font.clone());
        ui.painter().text(zr.left_center() + vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, &zoom_text, zoom_font, kit::tone(ui, fullapp_kit::chrome::TEXT));
        ui.painter().text(zr.right_center() - vec2(12.0, 0.0), egui::Align2::CENTER_CENTER, kit::LUCIDE_CHEVRON_DOWN.to_string(), kit::lucide(14.0), kit::tone(ui, fullapp_kit::chrome::TEXT));
        egui::Popup::menu(&zresp).show(|ui| {
            ui.set_min_width(170.0);
            for (label, a) in [
                ("Zoom In", Action::ZoomIn),
                ("Zoom Out", Action::ZoomOut),
                ("Fit to Screen", Action::FitSelection),
                ("Fit All Frames", Action::FitAll),
                ("50%", Action::ZoomTo(0.5)),
                ("100%", Action::ZoomTo(1.0)),
                ("200%", Action::ZoomTo(2.0)),
            ] {
                if ui.button(label).clicked() {
                    self.want.push(a);
                    ui.close();
                }
            }
        });
        // the generator: its icon (accent while one is connected) and a chevron
        let mr = cell(model_w);
        let mresp = kit::pill_button(ui, mr, Id::new("design_model"), "", kit::body(kit::BODY_SIZE));
        let prov = self.active_provider();
        let mc = if self.ai_enabled() { fullapp_kit::chrome::ACCENT_HI } else { kit::tone(ui, fullapp_kit::chrome::MUTED) };
        icons::lucide(ui.painter(), pos2(mr.min.x + 15.0, mr.center().y), 16.0, crate::ui_agents::provider_icon(prov), mc);
        ui.painter().text(mr.right_center() - vec2(12.0, 0.0), egui::Align2::CENTER_CENTER, kit::LUCIDE_CHEVRON_DOWN.to_string(), kit::lucide(14.0), kit::tone(ui, fullapp_kit::chrome::TEXT));
        let mresp = mresp.on_hover_text(format!("Generation: {}", self.engine_label()));
        egui::Popup::menu(&mresp).show(|ui| self.agent_menu(ui));
        let d3 = cell(5.0);
        kit::pill_divider(ui, pill, d3.center().x);
        let cr = cell(28.0);
        if kit::pill_toggle(ui, cr, Id::new("design_comments"), &icons::lucide_char("message-square").to_string(), crate::ui_left::glyph_font(17.0), self.comment_mode, "Comments").clicked() {
            self.want.push(Action::ToggleComments);
        }
        if !self.show_left {
            let b = Rect::from_min_size(r.min + vec2(64.0, PILL_INSET.y), vec2(PILL_H, PILL_H));
            kit::pill(ui, b);
            if pill_glyph(ui, Rect::from_center_size(b.center(), vec2(28.0, 28.0)), "show_left", "panel-left", "Show left panel", true).clicked() {
                self.want.push(Action::ToggleLeft);
            }
        }
    }

    /// Bottom-right overview of every frame with the visible area, as in the original.
    fn minimap(&mut self, ctx: &Context, snap: &Design) {
        if self.studio.is_some() || snap.frames.is_empty() {
            return;
        }
        let p = pal(self.settings.dark_ui);
        let cr = self.canvas_rect;
        let size = vec2(157.0, 115.0);
        let pos = pos2(cr.max.x - 13.0 - size.x, cr.max.y - 15.0 - size.y);
        let Some(bounds) = self.content_bounds() else { return };
        let style = self.ui_style();
        egui::Area::new(Id::new("design_minimap")).fixed_pos(pos).order(egui::Order::Middle).show(ctx, |ui| {
            ui.set_style(style);
            let (r, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
            kit::pill(ui, r);
            let inner = r.shrink(10.0);
            let s = (inner.width() / bounds.width()).min(inner.height() / bounds.height());
            let off = inner.center() - bounds.center().to_vec2() * s;
            let map = |x: f32, y: f32| off + vec2(x, y) * s;
            for f in &snap.frames {
                let fr = Rect::from_min_max(map(f.x, f.y), map(f.x + f.w, f.y + f.h));
                ui.painter().rect_filled(fr, 1, p.band);
                ui.painter().rect_stroke(fr, 1, Stroke::new(0.6, p.border), StrokeKind::Inside);
            }
            let tl = (cr.min - cr.min - self.pan) / self.zoom;
            let br = (cr.max - cr.min - self.pan) / self.zoom;
            let vr = Rect::from_min_max(map(tl.x, tl.y), map(br.x, br.y)).intersect(r.shrink(2.0));
            if vr.is_positive() {
                ui.painter().rect_filled(vr, 2, fullapp_kit::chrome::ACCENT.gamma_multiply(0.12));
                ui.painter().rect_stroke(vr, 2, Stroke::new(1.0, fullapp_kit::chrome::ACCENT_HI), StrokeKind::Inside);
            }
            if let Some(pp) = resp.interact_pointer_pos() {
                if resp.clicked() || resp.dragged() {
                    let d = (pp - off) / s;
                    self.glide = None;
                    self.pan = cr.size() / 2.0 - d * self.zoom;
                }
            }
        });
    }
}

