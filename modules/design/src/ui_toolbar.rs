//! Editor frame: panels, the floating toolbar and the minimap, laid out as in a capture of
//! the original (app/shots/original/start.png): 260 px left panel, 270 px right panel, the
//! toolbar floating top-right over the canvas, the prompt box centred at the bottom and the
//! minimap in the bottom-right corner.

use egui::{pos2, vec2, Align2, Color32, Context, FontId, Id, Rect, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder};

use crate::app::{pal, Action, App};
use crate::icons::{self, Ic};
use crate::model::*;

impl App {
    pub fn editor_ui(&mut self, ctx: &Context) {
        let p = pal(self.settings.dark_ui);
        let Some(snap) = self.design().cloned() else { return };
        // left panel x 0..259 with its border at x 259; right panel border at x 1170 and its
        // background from x 1171 in a 1440 px window (captures shots/original/panels)
        if self.show_left {
            egui::SidePanel::left("left_panel")
                .exact_width(260.0)
                .resizable(false)
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(p.panel))
                .show(ctx, |ui| {
                    let r = ui.max_rect();
                    ui.painter().line_segment([pos2(r.max.x - 0.5, r.min.y), pos2(r.max.x - 0.5, r.max.y)], Stroke::new(1.0, p.border));
                    let mut inner = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_max(r.min, pos2(r.max.x - 1.0, r.max.y))));
                    self.left_panel(&mut inner, &snap)
                });
        }
        if self.show_right {
            egui::SidePanel::right("right_panel")
                .exact_width(270.0)
                .resizable(false)
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(p.panel))
                .show(ctx, |ui| {
                    let r = ui.max_rect();
                    ui.painter().line_segment([pos2(r.min.x + 0.5, r.min.y), pos2(r.min.x + 0.5, r.max.y)], Stroke::new(1.0, p.border));
                    let mut inner = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_max(pos2(r.min.x + 1.0, r.min.y), r.max)));
                    self.right_panel(&mut inner, &snap)
                });
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.canvas))
            .show(ctx, |ui| {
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
        // developer aid: SD_LUCIDE=1 shows the Lucide icons the interface uses, to compare
        // them with the original's
        if self.screenshot.is_some() && std::env::var("SD_LUCIDE").is_ok() {
            egui::Area::new(egui::Id::new("lucide_sheet")).fixed_pos(pos2(270.0, 60.0)).show(ctx, |ui| {
                let (r, _) = ui.allocate_exact_size(vec2(880.0, 700.0), Sense::hover());
                ui.painter().rect_filled(r, 0, Color32::WHITE);
                for (i, (name, _)) in icons::LUCIDE.iter().enumerate() {
                    let c = pos2(r.min.x + 30.0 + (i % 8) as f32 * 108.0, r.min.y + 24.0 + (i / 8) as f32 * 56.0);
                    icons::lucide(ui.painter(), c, 16.0, name, Color32::from_gray(40));
                    icons::lucide(ui.painter(), c + vec2(30.0, 0.0), 32.0, name, Color32::from_gray(40));
                    ui.painter().text(c + vec2(-20.0, 22.0), Align2::LEFT_CENTER, *name, icons::ui_font(10.0, 400), Color32::GRAY);
                }
            });
        }
    }

    fn top_bar(&mut self, ui: &mut Ui, snap: &Design) {
        let p = pal(self.settings.dark_ui);
        let r = ui.max_rect();
        let inner = Rect::from_min_max(pos2(r.min.x + 12.0, r.min.y + 10.0), pos2(r.max.x - 12.0, r.min.y + 42.0));
        let mut ui = ui.new_child(UiBuilder::new().max_rect(inner).layout(egui::Layout::right_to_left(egui::Align::Center)));
        ui.spacing_mut().item_spacing.x = 8.0;
        if !self.show_right {
            if icons::button(&mut ui, Ic::PanelRight, "Show right panel", p.weak, true).clicked() {
                self.want.push(Action::ToggleRight);
            }
        }
        let cc = if self.comment_mode { p.accent } else { p.faint };
        if icons::button(&mut ui, Ic::Comment, "Comments", cc, true).clicked() {
            self.want.push(Action::ToggleComments);
        }
        ui.add_space(4.0);
        // Share: black, 74 × 32
        let share = egui::Button::new(RichText::new("      Share").color(p.dark_button_text).strong().size(14.0))
            .fill(p.dark_button)
            .stroke(Stroke::NONE)
            .corner_radius(8)
            .min_size(vec2(74.0, 32.0));
        let share_resp = ui.add(share);
        let ir = Rect::from_center_size(share_resp.rect.left_center() + vec2(17.0, 0.0), vec2(14.0, 14.0));
        icons::paint(ui.painter(), ir, Ic::Share, p.dark_button_text);
        egui::Popup::menu(&share_resp).show(|ui| {
            ui.set_min_width(200.0);
            if ui.button("Export frame as PNG").clicked() {
                self.want.push(Action::ExportPng(false));
                ui.close();
            }
            if ui.button("Export Frames as PNGs").clicked() {
                self.want.push(Action::ExportPng(true));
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
        // model picker: 62 × 32, an icon then a chevron
        let (mr, mresp) = ui.allocate_exact_size(vec2(62.0, 32.0), Sense::click());
        ui.painter().rect_filled(mr, 8, p.field);
        ui.painter().rect_stroke(mr, 8, Stroke::new(1.0, p.field_border), StrokeKind::Inside);
        ui.painter().line_segment(
            [pos2(mr.min.x + 34.0, mr.min.y + 1.0), pos2(mr.min.x + 34.0, mr.max.y - 1.0)],
            Stroke::new(1.0, p.field_border),
        );
        let prov = self.active_provider();
        let mc = if self.ai_enabled() { p.accent } else { p.weak };
        icons::lucide(ui.painter(), pos2(mr.min.x + 17.0, mr.center().y), 15.0, crate::ui_agents::provider_icon(prov), mc);
        icons::lucide(ui.painter(), pos2(mr.min.x + 48.0, mr.center().y), 11.0, "chevron-down", p.faint);
        let mresp = mresp.on_hover_text(format!("Generation: {}", self.engine_label()));
        egui::Popup::menu(&mresp).show(|ui| self.agent_menu(ui));
        // zoom: 70 × 32
        let (zr, zresp) = ui.allocate_exact_size(vec2(70.0, 32.0), Sense::click());
        ui.painter().rect_filled(zr, 8, p.field);
        ui.painter().rect_stroke(zr, 8, Stroke::new(1.0, p.field_border), StrokeKind::Inside);
        ui.painter().text(
            pos2(zr.min.x + 14.0, zr.center().y),
            Align2::LEFT_CENTER,
            format!("{:.0}%", self.zoom * 100.0),
            FontId::proportional(14.0),
            p.text,
        );
        icons::paint(ui.painter(), Rect::from_center_size(pos2(zr.max.x - 15.0, zr.center().y), vec2(11.0, 11.0)), Ic::ChevronDown, p.faint);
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
        let sun = if snap.dark { Ic::Moon } else { Ic::Sun };
        if icons::button(&mut ui, sun, "Toggle Canvas Theme Brightness", p.weak, true).clicked() {
            self.want.push(Action::ToggleCanvasDark);
        }
        if icons::button(&mut ui, Ic::Redo, "Redo", p.weak, !self.redo.is_empty()).clicked() {
            self.want.push(Action::Redo);
        }
        let can_undo = !self.undo.is_empty() || self.pending.is_some();
        if icons::button(&mut ui, Ic::Undo, "Undo", p.weak, can_undo).clicked() {
            self.want.push(Action::Undo);
        }
        if !self.show_left {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add_space(64.0);
                if icons::button(ui, Ic::PanelLeft, "Show left panel", p.weak, true).clicked() {
                    self.want.push(Action::ToggleLeft);
                }
            });
        }
    }

    /// Bottom-right overview of every frame with the visible area, as in the original.
    fn minimap(&mut self, ctx: &Context, snap: &Design) {
        if self.studio.is_some() || snap.frames.is_empty() || self.export.is_some() {
            return;
        }
        let p = pal(self.settings.dark_ui);
        let cr = self.canvas_rect;
        let size = vec2(157.0, 115.0);
        let pos = pos2(cr.max.x - 13.0 - size.x, cr.max.y - 15.0 - size.y);
        let Some(bounds) = self.content_bounds() else { return };
        let dark = self.settings.dark_ui;
        egui::Area::new(Id::new("minimap")).fixed_pos(pos).order(egui::Order::Middle).show(ctx, |ui| {
            let (r, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
            ui.painter().rect_filled(r, 10, if dark { p.panel } else { Color32::from_rgb(0xFA, 0xFA, 0xFA) });
            ui.painter().rect_stroke(r, 10, Stroke::new(1.0, p.border), StrokeKind::Inside);
            let inner = r.shrink(10.0);
            let s = (inner.width() / bounds.width()).min(inner.height() / bounds.height());
            let off = inner.center() - bounds.center().to_vec2() * s;
            let map = |x: f32, y: f32| off + vec2(x, y) * s;
            for f in &snap.frames {
                let fr = Rect::from_min_max(map(f.x, f.y), map(f.x + f.w, f.y + f.h));
                ui.painter().rect_filled(fr, 1, Color32::from_rgb(0xEA, 0xEA, 0xEA));
                ui.painter().rect_stroke(fr, 1, Stroke::new(0.6, Color32::from_rgb(0xDB, 0xDB, 0xDB)), StrokeKind::Inside);
            }
            let tl = (cr.min - cr.min - self.pan) / self.zoom;
            let br = (cr.max - cr.min - self.pan) / self.zoom;
            let vr = Rect::from_min_max(map(tl.x, tl.y), map(br.x, br.y)).intersect(r.shrink(2.0));
            if vr.is_positive() {
                ui.painter().rect_filled(vr, 2, Color32::from_rgba_unmultiplied(0x58, 0x5C, 0xD6, 18));
                ui.painter().rect_stroke(vr, 2, Stroke::new(1.0, Color32::from_rgb(0xC8, 0xCA, 0xEC)), StrokeKind::Inside);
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
