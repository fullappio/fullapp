//! Home, laid out as the original's (captures shots/original/theme/t0_start.png, x0_home.png):
//! a 288 px sidebar (window buttons, the app's name, New Design, Search, Integrations, My
//! Designs with how long ago each was changed) and, centred in the rest, the two modes
//! "Explore Styles" (eight style proposals first, the default) and "Instant Generation" (the
//! app at once), the prompt box with "+", the phone / desktop switch and the send button, and
//! suggestion chips in a monospace font.

use egui::{pos2, vec2, Align2, Color32, Context, Id, Key, KeyboardShortcut, Modifiers, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::app::{pal, Action, App};
use crate::icons;
use crate::model::*;

const SIDEBAR_W: f32 = 288.0;
const C_LABEL: Color32 = Color32::from_rgb(0x46, 0x46, 0x46);
const C_GREY: Color32 = Color32::from_rgb(0x9A, 0x9A, 0x9A);
const C_BOX: Color32 = Color32::from_rgb(0xF5, 0xF5, 0xF5);
const C_BOX_BORDER: Color32 = Color32::from_rgb(0xEF, 0xEF, 0xEF);
const C_TRACK: Color32 = Color32::from_rgb(0xEF, 0xEF, 0xEF);
const C_CHIP: Color32 = Color32::from_rgb(0xF4, 0xF4, 0xF4);
const C_CHIP_BORDER: Color32 = Color32::from_rgb(0xE6, 0xE6, 0xE6);

/// Suggestions under the prompt (this rebuild's own, without brand names).
const SUGGESTIONS: [&str; 7] = [
    "Professional invoice generator",
    "Client CRM for agencies",
    "Rental property management app",
    "Yoga class booking app",
    "Personal finance tracker",
    "Trip itinerary planner",
    "Recipe and meal planner",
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
        // month/day of the change, from days since 1970 (civil calendar)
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

/// The window's three buttons where the original draws them.
pub fn window_lights(ui: &Ui, x0: f32, y0: f32) {
    let focused = ui.input(|i| i.viewport().focused.unwrap_or(true));
    let lights = [
        (Color32::from_rgb(0xEE, 0x68, 0x50), egui::ViewportCommand::Close),
        (Color32::from_rgb(0xF4, 0xB9, 0x3C), egui::ViewportCommand::Minimized(true)),
        (Color32::from_rgb(0x4F, 0xBA, 0x45), egui::ViewportCommand::Fullscreen(!ui.input(|i| i.viewport().fullscreen.unwrap_or(false)))),
    ];
    let group = Rect::from_min_max(pos2(x0 + 18.0, y0 + 14.0), pos2(x0 + 77.0, y0 + 33.0));
    let hover = ui.rect_contains_pointer(group);
    for (i, (fill, cmd)) in lights.into_iter().enumerate() {
        let c = pos2(x0 + 28.0 + 20.0 * i as f32, y0 + 24.0);
        let resp = ui.interact(Rect::from_center_size(c, vec2(12.0, 12.0)), Id::new(("home_light", i)), Sense::click());
        ui.painter().circle_filled(c, 5.6, if focused || hover { fill } else { Color32::from_rgb(0xDD, 0xDD, 0xDD) });
        if hover {
            icons::lucide(ui.painter(), c, 9.0, ["x", "minus", "plus"][i], Color32::from_black_alpha(150));
        }
        if resp.clicked() {
            ui.ctx().send_viewport_cmd(cmd);
        }
    }
}

impl App {
    pub fn home_ui(&mut self, ctx: &Context) {
        let p = pal(self.settings.dark_ui);
        let mut open: Option<usize> = None;
        let mut delete: Option<usize> = None;
        let mut new_blank = false;
        egui::SidePanel::left("home_nav").show_separator_line(false)
            .exact_width(SIDEBAR_W)
            .resizable(false)
            .frame(egui::Frame::new().fill(p.panel).stroke(Stroke::new(1.0, Color32::from_rgb(0xE9, 0xE9, 0xEA))))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let full = ui.max_rect();
                let (x0, y0) = (full.min.x, full.min.y);
                window_lights(ui, x0, y0);
                icons::lucide(ui.painter(), pos2(x0 + 105.0, y0 + 24.5), 13.3, "panel-left", Color32::from_rgb(0x8E, 0x8E, 0x90));
                let strip = Rect::from_min_max(pos2(x0 + 120.0, y0), pos2(full.max.x, y0 + 44.0));
                if ui.interact(strip, Id::new("home_drag"), Sense::drag()).drag_started() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                // the app's name (its own, in the original's monospace look)
                let tc = if self.settings.dark_ui { p.text } else { crate::ui_left::C_TEXT };
                let mark = Rect::from_center_size(pos2(x0 + 25.0, y0 + 64.0), vec2(16.0, 16.0));
                ui.painter().rect_filled(mark, 4, tc);
                icons::paint(ui.painter(), mark.shrink(3.5), icons::Ic::Brand, p.panel);
                ui.painter().text(pos2(x0 + 39.0, y0 + 64.0), Align2::LEFT_CENTER, "screen designer", egui::FontId::monospace(12.5), tc);
                // menu: New Design, Search, Integrations (the AI connections)
                let rows: [(&str, &str, f32); 3] = [("plus", "New Design", 109.0), ("search", "Search", 141.0), ("puzzle", "Integrations", 173.0)];
                for (icon, label, y) in rows {
                    let r = Rect::from_min_max(pos2(x0 + 8.0, y0 + y - 14.0), pos2(full.max.x - 8.0, y0 + y + 14.0));
                    let resp = ui.interact(r, Id::new(("home_menu", label)), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 6, p.hover);
                    }
                    icons::lucide(ui.painter(), pos2(x0 + 21.0, y0 + y), 12.5, icon, C_LABEL);
                    ui.painter().text(pos2(x0 + 36.0, y0 + y), Align2::LEFT_CENTER, label, icons::ui_font(12.5, 400), C_LABEL);
                    if label == "Search" {
                        for (k, key) in ["⌘", "K"].iter().enumerate() {
                            let kr = Rect::from_center_size(pos2(x0 + 248.0 + 17.0 * k as f32, y0 + y), vec2(14.0, 16.0));
                            ui.painter().rect_filled(kr, 3, p.hover);
                            ui.painter().text(kr.center(), Align2::CENTER_CENTER, *key, icons::ui_font(9.5, 500), C_LABEL);
                        }
                    }
                    if resp.clicked() {
                        match label {
                            "New Design" => new_blank = true,
                            "Search" => self.want.push(Action::OpenPalette),
                            _ => self.show_settings = true,
                        }
                    }
                }
                // My Designs
                ui.painter().text(pos2(x0 + 14.0, y0 + 213.0), Align2::LEFT_CENTER, "My Designs", icons::ui_font(11.0, 400), C_GREY);
                icons::lucide(ui.painter(), pos2(x0 + 272.0, y0 + 213.0), 11.0, "chevron-down", C_GREY);
                let mut order: Vec<usize> = (0..self.designs.len()).collect();
                order.sort_by_key(|i| std::cmp::Reverse(self.designs[*i].updated));
                let list = Rect::from_min_max(pos2(x0, y0 + 229.0), pos2(full.max.x, full.max.y - 70.0));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list));
                egui::ScrollArea::vertical().id_salt("home_designs").show(&mut child, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    // the row asking "Delete", and whether it was asked this very frame
                    let mut keep: Option<Rect> = None;
                    let mut just_set = false;
                    for i in order {
                        let d = &self.designs[i];
                        let (r, resp) = ui.allocate_exact_size(vec2(SIDEBAR_W - 1.0, 30.0), Sense::click());
                        let row = r.shrink2(vec2(8.0, 1.0));
                        let del_key = Id::new("home_del");
                        let confirming = ui.data(|m| m.get_temp::<u64>(del_key)) == Some(d.id);
                        // the pointer anywhere on the row, its buttons included (hovered() turns
                        // false over the trash, which made it vanish and the click open the project)
                        let over = resp.contains_pointer();
                        if over || confirming {
                            ui.painter().rect_filled(row, 6, p.hover);
                        }
                        icons::lucide(ui.painter(), pos2(r.min.x + 21.0, r.center().y), 12.0, "file", C_LABEL);
                        ui.painter().text(pos2(r.min.x + 35.0, r.center().y), Align2::LEFT_CENTER, &d.name, icons::ui_font(12.5, 400), C_LABEL);
                        let tr = Rect::from_center_size(pos2(r.max.x - 22.0, r.center().y), vec2(22.0, 22.0));
                        let dr = Rect::from_min_max(pos2(r.max.x - 80.0, row.min.y + 3.0), pos2(row.max.x - 4.0, row.max.y - 3.0));
                        let mut on_button = false;
                        if confirming {
                            keep = Some(r);
                            // the original asks once more with a red "Delete" in the row
                            let dresp = ui.interact(dr, Id::new(("home_del_ok", d.id)), Sense::click());
                            ui.painter().rect_filled(dr, 6, if dresp.hovered() { Color32::from_rgb(0xF8, 0xD3, 0xCE) } else { Color32::from_rgb(0xFB, 0xE4, 0xE1) });
                            ui.painter().text(dr.center(), Align2::CENTER_CENTER, "Delete", icons::ui_font(11.5, 500), Color32::from_rgb(0xD0, 0x45, 0x30));
                            on_button = dresp.contains_pointer();
                            if dresp.clicked() {
                                delete = Some(i);
                            }
                        } else if over {
                            let tresp = ui.interact(tr, Id::new(("home_trash", d.id)), Sense::click());
                            on_button = tresp.contains_pointer();
                            if on_button {
                                ui.painter().rect_filled(tr, 5, Color32::from_rgb(0xEC, 0xEC, 0xEC));
                            }
                            icons::lucide(ui.painter(), tr.center(), 12.0, "trash-2", if on_button { Color32::from_rgb(0xD0, 0x45, 0x30) } else { C_GREY });
                            if tresp.on_hover_text("Delete project").clicked() {
                                ui.data_mut(|m| m.insert_temp(del_key, d.id));
                                just_set = true;
                            }
                        } else {
                            ui.painter().text(pos2(r.max.x - 12.0, r.center().y), Align2::RIGHT_CENTER, ago(d.updated), icons::ui_font(11.0, 400), Color32::from_rgb(0x9D, 0x9D, 0x9D));
                        }
                        // a click on the row (not on its trash or Delete) opens the project
                        if resp.clicked() && !on_button && !confirming && open.is_none() {
                            open = Some(i);
                        }
                        // right click: the same actions, always at hand
                        let did = d.id;
                        resp.context_menu(|ui| {
                            if ui.button("Open").clicked() {
                                open = Some(i);
                                ui.close();
                            }
                            if ui.button("Delete project…").clicked() {
                                ui.data_mut(|m| m.insert_temp(del_key, did));
                                just_set = true;
                                ui.close();
                            }
                        });
                    }
                    // a click outside the row waiting for "Delete", or Escape, forgets it
                    if !just_set && delete.is_none() {
                        if let Some(id) = ui.data(|m| m.get_temp::<u64>(Id::new("home_del"))) {
                            let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
                            let click_at = ui.input(|i| if i.pointer.any_click() { i.pointer.interact_pos() } else { None });
                            let outside = click_at.is_some_and(|p| keep.is_none_or(|k| !k.contains(p)));
                            let gone = !self.designs.iter().any(|d| d.id == id);
                            if escape || outside || open.is_some() || gone {
                                ui.data_mut(|m| m.remove::<u64>(Id::new("home_del")));
                            }
                        }
                    }
                });
                // the bottom: settings and the interface's light / dark look
                let by = full.max.y - 34.0;
                for (k, (icon, tip)) in [("settings", "Settings"), (if self.settings.dark_ui { "sun" } else { "moon" }, "Light / dark interface")].iter().enumerate() {
                    let r = Rect::from_center_size(pos2(x0 + 26.0 + 32.0 * k as f32, by), vec2(26.0, 26.0));
                    let resp = ui.interact(r, Id::new(("home_bottom", k)), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 6, p.hover);
                    }
                    icons::lucide(ui.painter(), r.center(), 13.0, icon, C_LABEL);
                    if resp.on_hover_text(*tip).clicked() {
                        if k == 0 {
                            self.show_settings = true;
                        } else {
                            self.want.push(Action::ToggleAppDark);
                        }
                    }
                }
            });
        if let Some(i) = delete {
            ctx.data_mut(|m| m.remove::<u64>(Id::new("home_del")));
            self.designs.remove(i);
            self.cur = None;
            self.dirty = true;
            self.notify(ctx, "Project Deleted");
        } else if let Some(i) = open {
            self.designs[i].updated = now_secs();
            self.open_design(i);
            self.dirty = true;
        }
        if new_blank {
            self.home_prompt.clear();
            self.create_design_from_home(ctx, true);
            return;
        }
        egui::CentralPanel::default().frame(egui::Frame::new().fill(p.panel)).show(ctx, |ui| {
            self.home_center(ui);
        });
    }

    fn home_center(&mut self, ui: &mut Ui) {
        let p = pal(self.settings.dark_ui);
        let area = ui.max_rect();
        let cx = area.center().x;
        // the original's block sits a little above the middle (tabs at 296 in a 900 px window)
        let top = area.min.y + (area.height() / 2.0 - 154.0).max(40.0);
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        // mode tabs: 338 × 24, white selected half on #EFEFEF
        let tabs = Rect::from_center_size(pos2(cx, top + 12.0), vec2(338.0, 24.0));
        ui.painter().rect_filled(tabs, 7, C_TRACK);
        for (k, label) in ["Explore Styles", "Instant Generation"].iter().enumerate() {
            let cell = Rect::from_min_size(pos2(tabs.min.x + 2.0 + k as f32 * 167.0, tabs.min.y + 2.0), vec2(167.0, 20.0));
            let resp = ui.interact(cell, Id::new(("home_mode", k)), Sense::click());
            let on = self.home_mode == k;
            if on {
                ui.painter().rect_filled(cell, 6, Color32::WHITE);
            }
            ui.painter().text(cell.center(), Align2::CENTER_CENTER, *label, icons::ui_font(10.5, 500), if on { crate::ui_left::C_TEXT } else { Color32::from_rgb(0x53, 0x53, 0x53) });
            let tip = if k == 0 { "Explore different design styles and variations before generating." } else { "Generate beautiful UI designs instantly." };
            if resp.on_hover_text(tip).clicked() {
                self.home_mode = k;
            }
        }
        // pictures chosen in the file window, or dropped on the page
        if let Some(rx) = &self.attach_rx {
            if let Ok(paths) = rx.try_recv() {
                self.attach_rx = None;
                let ctx = ui.ctx().clone();
                self.add_attachments(&ctx, paths);
            } else {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
            }
        }
        let dropped: Vec<std::path::PathBuf> = ui.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if !dropped.is_empty() {
            let ctx = ui.ctx().clone();
            self.add_attachments(&ctx, dropped);
        }
        let dragging_files = ui.input(|i| !i.raw.hovered_files.is_empty());
        // the prompt box: 750 × 114, radius 14 (taller with a row of attached pictures)
        let extra = if self.home_attachments.is_empty() { 0.0 } else { 64.0 };
        let bx = Rect::from_min_size(pos2(cx - 750.0_f32.min(area.width() - 60.0) / 2.0, top + 32.0), vec2(750.0_f32.min(area.width() - 60.0), 114.0 + extra));
        ui.painter().rect_filled(bx, 14, C_BOX);
        ui.painter().rect_stroke(bx, 14, Stroke::new(if dragging_files { 2.0 } else { 1.0 }, if dragging_files { p.accent } else { C_BOX_BORDER }), StrokeKind::Inside);
        let text_r = Rect::from_min_max(pos2(bx.min.x + 17.0, bx.min.y + 16.0), pos2(bx.max.x - 17.0, bx.min.y + 70.0));
        // the attached pictures: 52 px thumbnails, each with a × to take it away
        let mut remove: Option<usize> = None;
        for (k, path) in self.home_attachments.clone().iter().enumerate() {
            let r = Rect::from_min_size(pos2(bx.min.x + 17.0 + k as f32 * 60.0, bx.min.y + 72.0), vec2(52.0, 52.0));
            if let Some(tex) = self.thumb(ui.ctx(), path) {
                let px = tex.size();
                let uv = crate::images::cover_uv(px, r.size());
                ui.painter().add(egui::epaint::RectShape::filled(r, 8, Color32::WHITE).with_texture(tex.id(), uv));
            } else {
                ui.painter().rect_filled(r, 8, C_TRACK);
                icons::lucide(ui.painter(), r.center(), 14.0, "image", C_GREY);
            }
            ui.painter().rect_stroke(r, 8, Stroke::new(1.0, C_CHIP_BORDER), StrokeKind::Inside);
            let xr = Rect::from_center_size(pos2(r.max.x - 4.0, r.min.y + 4.0), vec2(16.0, 16.0));
            let xresp = ui.interact(xr, Id::new(("home_attach_x", k)), Sense::click());
            ui.painter().circle_filled(xr.center(), 8.0, if xresp.hovered() { Color32::from_rgb(0x33, 0x33, 0x36) } else { Color32::from_rgb(0x55, 0x55, 0x58) });
            icons::lucide(ui.painter(), xr.center(), 9.0, "x", Color32::WHITE);
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
            if xresp.on_hover_text(format!("Remove {name}")).clicked() {
                remove = Some(k);
            }
        }
        if let Some(k) = remove {
            self.home_attachments.remove(k);
        }
        if dragging_files {
            ui.painter().text(pos2(bx.max.x - 60.0, bx.max.y - 24.0), Align2::RIGHT_CENTER, "Drop pictures to attach them", icons::ui_font(11.5, 400), p.accent);
        }
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_r));
        let mut go = false;
        let te = child.add(
            egui::TextEdit::multiline(&mut self.home_prompt)
                .id(Id::new("home_prompt"))
                .frame(false)
                .hint_text(egui::RichText::new("What kind of app do you want to design today?").color(C_GREY).font(icons::ui_font(13.0, 400)))
                .font(icons::ui_font(13.0, 400))
                .text_color(crate::ui_left::C_TEXT)
                .desired_width(text_r.width())
                .desired_rows(2)
                .margin(vec2(0.0, 0.0))
                .return_key(Some(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter))),
        );
        if te.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !self.home_prompt.trim().is_empty() {
            go = true;
        }
        let row_y = bx.max.y - 24.0;
        // "+": the original's menu above it, "Attach image" (capture z1_plus)
        let plus = Rect::from_center_size(pos2(bx.min.x + 24.0, row_y), vec2(26.0, 26.0));
        let presp = ui.interact(plus, Id::new("home_plus"), Sense::click());
        if presp.hovered() {
            ui.painter().rect_filled(plus, 6, C_TRACK);
        }
        icons::lucide(ui.painter(), plus.center(), 13.0, "plus", Color32::from_rgb(0x63, 0x63, 0x64));
        let mut blank = false;
        let mut attach = false;
        egui::Popup::menu(&presp)
            .align(egui::RectAlign::TOP_START)
            .gap(8.0)
            .width(180.0)
            .frame(
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0xE4, 0xE4, 0xE5)))
                    .corner_radius(8)
                    .inner_margin(egui::Margin::same(4))
                    .shadow(egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(24) }),
            )
            .show(|ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                for (icon, label) in [("image", "Attach image"), ("file", "Blank design")] {
                    let (r, resp) = ui.allocate_exact_size(vec2(172.0, 28.0), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 6, C_TRACK);
                    }
                    icons::lucide(ui.painter(), pos2(r.min.x + 16.0, r.center().y), 12.0, icon, crate::ui_left::C_TEXT);
                    ui.painter().text(pos2(r.min.x + 32.0, r.center().y), Align2::LEFT_CENTER, label, icons::ui_font(11.5, 400), crate::ui_left::C_TEXT);
                    if resp.clicked() {
                        if label == "Attach image" {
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
        // phone / desktop
        let tr = Rect::from_min_size(pos2(bx.min.x + 45.0, row_y - 13.0), vec2(66.0, 26.0));
        ui.painter().rect_filled(tr, 7, Color32::from_rgb(0xE9, 0xE9, 0xE9));
        for (k, glyph) in ["smartphone", "monitor"].iter().enumerate() {
            let cell = Rect::from_min_size(pos2(tr.min.x + 2.0 + 31.0 * k as f32, tr.min.y + 2.0), vec2(31.0, 22.0));
            let on = (k == 1) == self.home_desktop;
            if on {
                ui.painter().rect_filled(cell, 6, Color32::WHITE);
            }
            icons::lucide(ui.painter(), cell.center(), 13.0, glyph, if on { Color32::from_rgb(0x3E, 0x3E, 0x3F) } else { Color32::from_rgb(0x8E, 0x8E, 0x90) });
            if ui.interact(cell, Id::new(("home_dev", k)), Sense::click()).on_hover_text(if k == 0 { "Mobile" } else { "Desktop" }).clicked() {
                self.home_desktop = k == 1;
            }
        }
        // send
        let has = !self.home_prompt.trim().is_empty();
        let send = Rect::from_center_size(pos2(bx.max.x - 24.0, row_y), vec2(28.0, 28.0));
        let sresp = ui.interact(send, Id::new("home_send"), Sense::click());
        ui.painter().rect_filled(send, 7, if has { crate::ui_left::C_TEXT } else { Color32::from_rgb(0xEC, 0xEC, 0xEC) });
        icons::lucide(ui.painter(), send.center(), 13.0, "arrow-up", if has { Color32::WHITE } else { Color32::from_rgb(0xAB, 0xAB, 0xAB) });
        if sresp.clicked() && has {
            go = true;
        }
        // suggestion chips, centred rows, monospace
        let mut y = bx.max.y + 38.0;
        let font = egui::FontId::monospace(11.5);
        let gal: Vec<_> = SUGGESTIONS.iter().map(|s| ui.painter().layout_no_wrap(s.to_string(), font.clone(), C_LABEL)).collect();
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
                ui.painter().rect_filled(r, 6, if resp.hovered() { Color32::from_rgb(0xEC, 0xEC, 0xEC) } else { C_CHIP });
                ui.painter().rect_stroke(r, 6, Stroke::new(1.0, C_CHIP_BORDER), StrokeKind::Inside);
                ui.painter().galley(pos2(r.min.x + 11.0, r.center().y - gal[*k].size().y / 2.0), gal[*k].clone(), C_LABEL);
                if resp.clicked() {
                    self.home_prompt = SUGGESTIONS[*k].to_string();
                }
                x += cw + 6.0;
            }
            i += row.len();
            y += 38.0;
        }
        // what generates (the agents' picker), discreet under the chips
        let ar = Rect::from_center_size(pos2(cx, y + 6.0), vec2(220.0, 30.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(ar).layout(egui::Layout::left_to_right(egui::Align::Center)));
        child.add_space(((ar.width() - 190.0) / 2.0).max(0.0));
        self.agent_chip(&mut child);
        let _ = p;
        if go || blank {
            if blank {
                self.home_prompt.clear();
            }
            blank = blank && !go;
            let ctx = ui.ctx().clone();
            self.create_design_from_home(&ctx, blank);
        }
    }

    /// "Attach image": the system's file window for pictures (several at once), on a thread so
    /// the app keeps drawing; the choice comes back through `attach_rx`.
    pub fn choose_attachments(&mut self) {
        if self.attach_rx.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.attach_rx = Some(rx);
        std::thread::spawn(move || {
            let mut out = Vec::new();
            if cfg!(target_os = "macos") {
                let script = "tell me to activate\nset fs to choose file with prompt \"Attach image\" of type {\"public.image\"} with multiple selections allowed\nset out to \"\"\nrepeat with f in fs\nset out to out & POSIX path of f & linefeed\nend repeat\nreturn out";
                if let Ok(o) = std::process::Command::new("osascript").arg("-e").arg(script).output() {
                    out = String::from_utf8_lossy(&o.stdout).lines().map(|l| l.trim()).filter(|l| !l.is_empty()).map(std::path::PathBuf::from).collect();
                }
            }
            let _ = tx.send(out);
        });
    }

    /// Keep pictures for the next generation: PNG, JPEG, GIF or WebP (what the AI services read),
    /// copied into the data folder's attachments/ so they stay there; six at most.
    pub fn add_attachments(&mut self, ctx: &Context, paths: Vec<std::path::PathBuf>) {
        let dir = crate::storage::data_dir().join("attachments");
        let _ = std::fs::create_dir_all(&dir);
        let mut refused = 0;
        for p in paths {
            if crate::ai::media_type(&p).is_none() {
                refused += 1;
                continue;
            }
            if self.home_attachments.len() >= 6 {
                break;
            }
            let Ok(bytes) = std::fs::read(&p) else { continue };
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("picture.png").to_string();
            let stamp = format!("{:08x}", bytes.iter().fold(2166136261u32, |h, b| (h ^ *b as u32).wrapping_mul(16777619)));
            let keep = dir.join(format!("{stamp}-{name}"));
            if !keep.exists() && std::fs::write(&keep, &bytes).is_err() {
                continue;
            }
            if !self.home_attachments.contains(&keep) {
                self.home_attachments.push(keep);
            }
        }
        if refused > 0 {
            self.notify(ctx, "Only PNG, JPEG, GIF or WebP pictures can be attached");
        }
    }

    /// A small texture of an attached picture (made once).
    fn thumb(&mut self, ctx: &Context, path: &std::path::Path) -> Option<egui::TextureHandle> {
        if let Some(t) = self.thumbs.get(path) {
            return Some(t.clone());
        }
        let img = image::open(path).ok()?.thumbnail(160, 160).to_rgba8();
        let (w, h) = img.dimensions();
        let tex = ctx.load_texture(format!("attach:{}", path.display()), egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw()), egui::TextureOptions::LINEAR);
        self.thumbs.insert(path.to_path_buf(), tex.clone());
        Some(tex)
    }
}
