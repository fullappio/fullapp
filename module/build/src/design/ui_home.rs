use fullapp_i18n::t;
use egui::{pos2, vec2, Align2, Id, Key, KeyboardShortcut, Modifiers, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use fullapp_theme::{color, Role};

use crate::design::app::{Action, App};
use crate::design::icons::{self, Ic};
use crate::design::model::*;

const SIDEBAR_W: f32 = 288.0;

const SUGGESTION_KEYS: [&str; 7] = [
    "design-suggestion-invoice",
    "design-suggestion-crm",
    "design-suggestion-rental",
    "design-suggestion-yoga",
    "design-suggestion-finance",
    "design-suggestion-trip",
    "design-suggestion-recipe",
];

/// "1m", "28m", "3h", or the month/day for older ones (as the original's list).
fn ago(updated: u64) -> String {
    let now = now_secs();
    let s = now.saturating_sub(updated);
    if s < 3600 {
        format!("{}m", (s / 60).max(1))
    } else if s < 86_400 {
        format!("{}h", s / 3600)
    } else {
        let days = (updated / 86_400) as i64;
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        format!("{m}/{d}")
    }
}

impl App {
    pub fn home_ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let dark_ui = self.settings.dark_ui;
        let c = |role: Role| color(&dark_ui, role);
        let mut open_design = false;
        let mut delete = false;
        let mut new_blank = false;
        egui::SidePanel::left("home_nav")
            .show_separator_line(false)
            .exact_width(SIDEBAR_W)
            .resizable(false)
            .frame(egui::Frame::new().fill(c(Role::SurfacePanel)).stroke(Stroke::new(1.0, c(Role::Line))))
            .show_inside(ui, |ui| {
                ui.set_style(self.ui_style());
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let full = ui.max_rect();
                let (x0, y0) = (full.min.x, full.min.y);
                let mark = Rect::from_center_size(pos2(x0 + 25.0, y0 + 64.0), vec2(16.0, 16.0));
                ui.painter().rect_filled(mark, 4, c(Role::Text));
                icons::paint(ui.painter(), mark.shrink(3.5), Ic::Brand, c(Role::SurfacePanel));
                ui.painter().text(pos2(x0 + 39.0, y0 + 64.0), Align2::LEFT_CENTER, t!("design-home-brand"), egui::FontId::monospace(12.5), c(Role::Text));
                let rows: [(&str, String, f32); 3] = [
                    ("plus", t!("design-new-design"), 109.0),
                    ("search", t!("design-search"), 141.0),
                    ("puzzle", t!("design-integrations"), 173.0),
                ];
                for (icon, label, y) in rows {
                    let r = Rect::from_min_max(pos2(x0 + 8.0, y0 + y - 14.0), pos2(full.max.x - 8.0, y0 + y + 14.0));
                    let resp = ui.interact(r, Id::new(("home_menu", icon)), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 6, c(Role::Hover));
                    }
                    icons::lucide(ui.painter(), pos2(x0 + 21.0, y0 + y), 12.5, icon, c(Role::Text));
                    ui.painter().text(pos2(x0 + 36.0, y0 + y), Align2::LEFT_CENTER, &label, icons::ui_font(12.5, 400), c(Role::Text));
                    if icon == "search" {
                        for (k, key) in ["⌘", "K"].iter().enumerate() {
                            let kr = Rect::from_center_size(pos2(x0 + 248.0 + 17.0 * k as f32, y0 + y), vec2(14.0, 16.0));
                            ui.painter().rect_filled(kr, 3, c(Role::Hover));
                            ui.painter().text(kr.center(), Align2::CENTER_CENTER, *key, icons::ui_font(9.5, 500), c(Role::Text));
                        }
                    }
                    let tip = label.clone();
                    resp.widget_info(move || egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip.clone()));
                    if resp.clicked() {
                        match icon {
                            "plus" => new_blank = true,
                            "search" => self.want.push(Action::OpenPalette),
                            _ => self.want.push(Action::OpenSettings),
                        }
                    }
                }
                ui.painter().text(pos2(x0 + 14.0, y0 + 213.0), Align2::LEFT_CENTER, t!("design-my-designs"), icons::ui_font(11.0, 400), c(Role::TextMuted));
                icons::lucide(ui.painter(), pos2(x0 + 272.0, y0 + 213.0), 11.0, "chevron-down", c(Role::TextMuted));
                let current = self.design().filter(|d| !d.frames.is_empty()).map(|d| (d.id, d.name.clone(), d.updated));
                let list = Rect::from_min_max(pos2(x0, y0 + 229.0), pos2(full.max.x, full.max.y - 70.0));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list));
                egui::ScrollArea::vertical().id_salt("home_designs").show(&mut child, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    let Some((id, name, updated)) = current else { return };
                    let (r, resp) = ui.allocate_exact_size(vec2(SIDEBAR_W - 1.0, 30.0), Sense::click());
                    let row = r.shrink2(vec2(8.0, 1.0));
                    let del_key = Id::new("home_del");
                    let confirming = ui.data(|m| m.get_temp::<u64>(del_key)) == Some(id);
                    let over = resp.contains_pointer();
                    if over || confirming {
                        ui.painter().rect_filled(row, 6, c(Role::Hover));
                    }
                    icons::lucide(ui.painter(), pos2(r.min.x + 21.0, r.center().y), 12.0, "file", c(Role::Text));
                    ui.painter().text(pos2(r.min.x + 35.0, r.center().y), Align2::LEFT_CENTER, &name, icons::ui_font(12.5, 400), c(Role::Text));
                    let tr = Rect::from_center_size(pos2(r.max.x - 22.0, r.center().y), vec2(22.0, 22.0));
                    let dr = Rect::from_min_max(pos2(r.max.x - 80.0, row.min.y + 3.0), pos2(row.max.x - 4.0, row.max.y - 3.0));
                    let mut on_button = false;
                    let mut just_set = false;
                    if confirming {
                        let dresp = ui.interact(dr, Id::new("home_del_ok"), Sense::click());
                        ui.painter().rect_filled(dr, 6, c(if dresp.hovered() { Role::DangerSurface } else { Role::DangerFill }));
                        ui.painter().text(dr.center(), Align2::CENTER_CENTER, t!("design-confirm-delete"), icons::ui_font(11.5, 500), c(Role::Danger));
                        on_button = dresp.contains_pointer();
                        if dresp.clicked() {
                            delete = true;
                        }
                    } else if over {
                        let tresp = ui.interact(tr, Id::new("home_trash"), Sense::click());
                        on_button = tresp.contains_pointer();
                        if on_button {
                            ui.painter().rect_filled(tr, 5, c(Role::SurfaceRaised));
                        }
                        icons::lucide(ui.painter(), tr.center(), 12.0, "trash-2", c(if on_button { Role::Danger } else { Role::TextMuted }));
                        if tresp.on_hover_text(t!("design-delete-project")).clicked() {
                            ui.data_mut(|m| m.insert_temp(del_key, id));
                            just_set = true;
                        }
                    } else {
                        ui.painter().text(pos2(r.max.x - 12.0, r.center().y), Align2::RIGHT_CENTER, ago(updated), icons::ui_font(11.0, 400), c(Role::TextFaint));
                    }
                    if resp.clicked() && !on_button && !confirming {
                        open_design = true;
                    }
                    resp.context_menu(|ui| {
                        if ui.button(t!("design-open")).clicked() {
                            open_design = true;
                            ui.close();
                        }
                        if ui.button(t!("design-delete-project-ellipsis")).clicked() {
                            ui.data_mut(|m| m.insert_temp(del_key, id));
                            just_set = true;
                            ui.close();
                        }
                    });
                    if !just_set && !delete {
                        if let Some(stored) = ui.data(|m| m.get_temp::<u64>(del_key)) {
                            let escape = ui.input(|i| i.key_pressed(Key::Escape));
                            let click_at = ui.input(|i| if i.pointer.any_click() { i.pointer.interact_pos() } else { None });
                            let outside = click_at.is_some_and(|p| !r.contains(p));
                            if escape || outside || open_design || stored != id {
                                ui.data_mut(|m| m.remove::<u64>(del_key));
                            }
                        }
                    }
                });
                let by = full.max.y - 34.0;
                let bottom: [(&str, String); 2] = [
                    ("settings", t!("design-settings-action")),
                    (if dark_ui { "sun" } else { "moon" }, t!("design-light-dark-interface")),
                ];
                for (k, (icon, tip)) in bottom.iter().enumerate() {
                    let r = Rect::from_center_size(pos2(x0 + 26.0 + 32.0 * k as f32, by), vec2(26.0, 26.0));
                    let resp = ui.interact(r, Id::new(("home_bottom", k)), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 6, c(Role::Hover));
                    }
                    icons::lucide(ui.painter(), r.center(), 13.0, icon, c(Role::Text));
                    if resp.on_hover_text(tip.as_str()).clicked() {
                        if k == 0 {
                            self.want.push(Action::OpenSettings);
                        } else {
                            self.want.push(Action::ToggleAppDark);
                        }
                    }
                }
            });
        if delete {
            ctx.data_mut(|m| m.remove::<u64>(Id::new("home_del")));
            self.delete_design(&ctx);
        } else if open_design {
            if let Some(d) = self.design_mut() {
                d.updated = now_secs();
            }
            self.open_editor();
            self.dirty = true;
            self.queue_save(&ctx);
        }
        if new_blank {
            self.generation_prompt.clear();
            self.create_design_from_home(&ctx, true);
            return;
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(c(Role::SurfacePanel)))
            .show_inside(ui, |ui| {
                ui.set_style(self.ui_style());
                self.home_center(ui);
            });
    }

    fn home_center(&mut self, ui: &mut Ui) {
        let dark_ui = self.settings.dark_ui;
        let c = |role: Role| color(&dark_ui, role);
        let area = ui.max_rect();
        let cx = area.center().x;
        let top = area.min.y + (area.height() / 2.0 - 154.0).max(40.0);
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let tabs = Rect::from_center_size(pos2(cx, top + 12.0), vec2(338.0, 24.0));
        ui.painter().rect_filled(tabs, 7, c(Role::SegmentWell));
        let labels = [t!("design-explore-styles"), t!("design-instant-generation")];
        let tips = [t!("design-explore-styles-tip"), t!("design-instant-generation-tip")];
        for k in 0..2 {
            let cell = Rect::from_min_size(pos2(tabs.min.x + 2.0 + k as f32 * 167.0, tabs.min.y + 2.0), vec2(167.0, 20.0));
            let resp = ui.interact(cell, Id::new(("home_mode", k)), Sense::click());
            let on = self.generation_mode == k;
            if on {
                ui.painter().rect_filled(cell, 6, c(Role::SegmentChipPlain));
            }
            ui.painter().text(cell.center(), Align2::CENTER_CENTER, &labels[k], icons::ui_font(10.5, 500), c(if on { Role::Text } else { Role::TextMuted }));
            let tip = tips[k].clone();
            resp.widget_info(move || egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, tip.clone()));
            if resp.on_hover_text(&tips[k]).clicked() {
                self.generation_mode = k;
            }
        }
        let dropped: Vec<std::path::PathBuf> = ui.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if !dropped.is_empty() {
            if let Err(error) = self.add_attachments(dropped) {
                self.notify(ui.ctx(), error);
            }
        }
        let dragging_files = ui.input(|i| !i.raw.hovered_files.is_empty());
        let extra = if self.generation_attachments.is_empty() { 0.0 } else { 64.0 };
        let bw = 750.0_f32.min(area.width() - 60.0);
        let bx = Rect::from_min_size(pos2(cx - bw / 2.0, top + 32.0), vec2(bw, 114.0 + extra));
        ui.painter().rect_filled(bx, 14, c(Role::FieldFill));
        ui.painter().rect_stroke(bx, 14, Stroke::new(if dragging_files { 2.0 } else { 1.0 }, c(if dragging_files { Role::Accent } else { Role::FieldEdge })), StrokeKind::Inside);
        let text_r = Rect::from_min_max(pos2(bx.min.x + 17.0, bx.min.y + 16.0), pos2(bx.max.x - 17.0, bx.min.y + 70.0));
        let mut remove: Option<usize> = None;
        for (k, path) in self.generation_attachments.clone().iter().enumerate() {
            let r = Rect::from_min_size(pos2(bx.min.x + 17.0 + k as f32 * 60.0, bx.min.y + 72.0), vec2(52.0, 52.0));
            if let Some(tex) = self.thumb(ui.ctx(), path) {
                let px = tex.size();
                let uv = crate::design::images::cover_uv(px, r.size());
                ui.painter().add(egui::epaint::RectShape::filled(r, 8, c(Role::SurfacePanel)).with_texture(tex.id(), uv));
            } else {
                ui.painter().rect_filled(r, 8, c(Role::SegmentWell));
                icons::lucide(ui.painter(), r.center(), 14.0, "image", c(Role::TextMuted));
            }
            ui.painter().rect_stroke(r, 8, Stroke::new(1.0, c(Role::Line)), StrokeKind::Inside);
            let xr = Rect::from_center_size(pos2(r.max.x - 4.0, r.min.y + 4.0), vec2(16.0, 16.0));
            let xresp = ui.interact(xr, Id::new(("home_attach_x", k)), Sense::click());
            ui.painter().circle_filled(xr.center(), 8.0, c(if xresp.hovered() { Role::Text } else { Role::TextMuted }));
            icons::lucide(ui.painter(), xr.center(), 9.0, "x", c(Role::SurfacePanel));
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
            if xresp.on_hover_text(t!("design-remove-name", name = name.as_str())).clicked() {
                remove = Some(k);
            }
        }
        if let Some(k) = remove {
            self.generation_attachments.remove(k);
        }
        if dragging_files {
            ui.painter().text(pos2(bx.max.x - 60.0, bx.max.y - 24.0), Align2::RIGHT_CENTER, t!("design-drop-pictures"), icons::ui_font(11.5, 400), c(Role::Accent));
        }
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_r));
        let mut go = false;
        let te = child.add(
            egui::TextEdit::multiline(&mut self.generation_prompt)
                .id(Id::new("home_prompt"))
                .frame(false)
                .hint_text(RichText::new(t!("design-what-kind-of-app")).color(c(Role::TextMuted)).font(icons::ui_font(13.0, 400)))
                .font(icons::ui_font(13.0, 400))
                .text_color(c(Role::Text))
                .desired_width(text_r.width())
                .desired_rows(2)
                .margin(vec2(0.0, 0.0))
                .return_key(Some(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter))),
        );
        if te.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !self.generation_prompt.trim().is_empty() {
            go = true;
        }
        let row_y = bx.max.y - 24.0;
        let plus = Rect::from_center_size(pos2(bx.min.x + 24.0, row_y), vec2(26.0, 26.0));
        let presp = ui.interact(plus, Id::new("home_plus"), Sense::click());
        if presp.hovered() {
            ui.painter().rect_filled(plus, 6, c(Role::SegmentWell));
        }
        icons::lucide(ui.painter(), plus.center(), 13.0, "plus", c(Role::TextMuted));
        let mut blank = false;
        let mut attach = false;
        egui::Popup::menu(&presp)
            .align(egui::RectAlign::TOP_START)
            .gap(8.0)
            .width(180.0)
            .frame(
                egui::Frame::new()
                    .fill(c(Role::SurfacePanel))
                    .stroke(Stroke::new(1.0, c(Role::Line)))
                    .corner_radius(8)
                    .inner_margin(egui::Margin::same(4))
                    .shadow(egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: c(Role::Shadow) }),
            )
            .show(|ui| {
                ui.set_style(self.ui_style());
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                for (icon, label, is_attach) in [("image", t!("design-attach-image-short"), true), ("file", t!("design-blank-design"), false)] {
                    let (r, resp) = ui.allocate_exact_size(vec2(172.0, 28.0), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 6, c(Role::Hover));
                    }
                    icons::lucide(ui.painter(), pos2(r.min.x + 16.0, r.center().y), 12.0, icon, c(Role::Text));
                    ui.painter().text(pos2(r.min.x + 32.0, r.center().y), Align2::LEFT_CENTER, &label, icons::ui_font(11.5, 400), c(Role::Text));
                    if resp.clicked() {
                        if is_attach {
                            attach = true;
                        } else {
                            blank = true;
                        }
                        ui.close();
                    }
                }
            });
        if attach {
            self.choose_attachments();
        }
        let tr = Rect::from_min_size(pos2(bx.min.x + 45.0, row_y - 13.0), vec2(66.0, 26.0));
        ui.painter().rect_filled(tr, 7, c(Role::SegmentWell));
        for (k, glyph) in ["smartphone", "monitor"].iter().enumerate() {
            let cell = Rect::from_min_size(pos2(tr.min.x + 2.0 + 31.0 * k as f32, tr.min.y + 2.0), vec2(31.0, 22.0));
            let on = (k == 1) == self.generation_desktop;
            if on {
                ui.painter().rect_filled(cell, 6, c(Role::SegmentChipPlain));
            }
            icons::lucide(ui.painter(), cell.center(), 13.0, glyph, c(if on { Role::Text } else { Role::TextMuted }));
            let tip = if k == 0 { t!("design-mobile") } else { t!("design-desktop") };
            if ui.interact(cell, Id::new(("home_dev", k)), Sense::click()).on_hover_text(tip).clicked() {
                self.generation_desktop = k == 1;
            }
        }
        let has = !self.generation_prompt.trim().is_empty();
        let send = Rect::from_center_size(pos2(bx.max.x - 24.0, row_y), vec2(28.0, 28.0));
        let sresp = ui.interact(send, Id::new("home_send"), Sense::click());
        ui.painter().rect_filled(send, 7, c(if has { Role::Text } else { Role::SurfaceRaised }));
        icons::lucide(ui.painter(), send.center(), 13.0, "arrow-up", c(if has { Role::BgWindow } else { Role::TextMuted }));
        if sresp.clicked() && has {
            go = true;
        }
        let suggestions: Vec<String> = SUGGESTION_KEYS.iter().map(|key| fullapp_i18n::tr(&crate::design::LOCALE, key)).collect();
        let mut y = bx.max.y + 38.0;
        let font = egui::FontId::monospace(11.5);
        let gal: Vec<_> = suggestions.iter().map(|s| ui.painter().layout_no_wrap(s.clone(), font.clone(), c(Role::Text))).collect();
        let mut i = 0;
        let maxw = bx.width() + 40.0;
        while i < gal.len() {
            let mut row = vec![i];
            let mut w = gal[i].size().x + 22.0;
            while i + row.len() < gal.len() && w + 6.0 + gal[i + row.len()].size().x + 22.0 <= maxw {
                w += 6.0 + gal[i + row.len()].size().x + 22.0;
                row.push(i + row.len());
            }
            let mut x = cx - w / 2.0;
            for k in &row {
                let cw = gal[*k].size().x + 22.0;
                let r = Rect::from_min_size(pos2(x, y - 15.0), vec2(cw, 30.0));
                let resp = ui.interact(r, Id::new(("home_chip", *k)), Sense::click());
                ui.painter().rect_filled(r, 6, c(if resp.hovered() { Role::Hover } else { Role::SurfaceRaised }));
                ui.painter().rect_stroke(r, 6, Stroke::new(1.0, c(Role::Line)), StrokeKind::Inside);
                ui.painter().galley(pos2(r.min.x + 11.0, r.center().y - gal[*k].size().y / 2.0), gal[*k].clone(), c(Role::Text));
                if resp.clicked() {
                    self.generation_prompt = suggestions[*k].clone();
                }
                x += cw + 6.0;
            }
            i += row.len();
            y += 38.0;
        }
        let ar = Rect::from_center_size(pos2(cx, y + 6.0), vec2(220.0, 30.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(ar).layout(egui::Layout::left_to_right(egui::Align::Center)));
        child.add_space(((ar.width() - 190.0) / 2.0).max(0.0));
        self.agent_chip(&mut child);
        if go || blank {
            if blank {
                self.generation_prompt.clear();
            }
            blank = blank && !go;
            let ctx = ui.ctx().clone();
            self.create_design_from_home(&ctx, blank);
        }
    }
}
