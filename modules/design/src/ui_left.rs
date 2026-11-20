//! Left panel (window buttons, project, Frames / Components / Theme tabs, frames and layers)
//! and the right panel header, laid out after a capture of the original
//! (app/shots/original/start.png).

use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, Ui};

use crate::app::{pal, Action, App, DropSpot};
use crate::icons::{self, Ic};
use crate::model::*;
use crate::ui_panels::{bool_seg, section, seg, Target};

// Geometry measured on captures of the original at 1:1 (shots/original/panels, MECHANICS §13).
const ROW_H: f32 = 30.0; // frame and layer rows, 30 px apart
const INDENT: f32 = 12.0; // layer indent per level
/// Interface text: Geist 400 at 11.6 px for rows, 500 at 11.5 px for list headers.
const ROW_FONT: f32 = 11.6;
const HEAD_FONT: f32 = 11.5;
pub const C_TEXT: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0E);
const C_COUNT: Color32 = Color32::from_rgb(0x9B, 0x9B, 0x9B);
const C_LIGHT_ICON: Color32 = Color32::from_rgb(0x9D, 0x9D, 0x9D);
const C_ROW_ICON: Color32 = Color32::from_rgb(0x50, 0x50, 0x51);
const C_TRASH: Color32 = Color32::from_rgb(0xB1, 0xB1, 0xB1);

/// "Frames (7)" / "Layers (66)": 30 px high, text 2 px in, count 6 px after it.
fn header_count(ui: &mut Ui, title: &str, count: usize) -> egui::Rect {
    let p = pal(ui.visuals().dark_mode);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    let tc = if ui.visuals().dark_mode { p.text } else { C_TEXT };
    let g = ui.painter().layout_no_wrap(title.to_string(), icons::ui_font(HEAD_FONT, 500), tc);
    let w = g.size().x;
    let cy = r.center().y - 1.0;
    ui.painter().galley(pos2(r.min.x + 2.0, cy - g.size().y / 2.0), g, tc);
    ui.painter().text(pos2(r.min.x + 7.0 + w, cy), Align2::LEFT_CENTER, format!("({})", count), icons::ui_font(HEAD_FONT, 400), C_COUNT);
    r
}

/// The original's standard components (its "Standard" group); others are the project's own.
const STANDARD_COMPONENTS: &[&str] = &[
    "Accordion", "AccordionItem", "App Layout", "Bottom Nav", "Bottom Sheet", "Button", "Checkbox",
    "Drawer Layout", "Floating Action Button", "NavItem", "Pie Chart", "Radio", "Slider", "Switch",
    "Tab Group", "Tab Item", "TextField",
];

/// Layers the original lists: its IconButton is one row (the rebuild's inner Icon is not
/// listed) and a margin wrapper is not a layer of its own.
pub fn listed_count(n: &Node) -> usize {
    if n.name == "$divider" {
        return 0;
    }
    if n.name == "Margin" {
        return n.children.iter().map(listed_count).sum();
    }
    if n.name == "IconButton" || n.name == "Icon Button" {
        return 1;
    }
    1 + n.children.iter().map(listed_count).sum::<usize>()
}

/// The Lucide icon of a layer row, after the original's node type.
fn layer_icon(n: &Node) -> &'static str {
    match n.name.as_str() {
        "IconButton" | "Icon Button" => "circle-dot",
        "Spacer" => "scan",
        "SizedBox" | "Sized Box" => "move-horizontal",
        "Grid" => "layout-grid",
        _ => icons::kind_icon(n.kind),
    }
}

impl App {
    pub fn left_panel(&mut self, ui: &mut Ui, snap: &Design) {
        let p = pal(self.settings.dark_ui);
        let full = ui.max_rect();
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let x0 = full.min.x;
        let y0 = full.min.y;
        // window buttons (12 px, centres 27.5 / 47.5 / 67.5, y 23.5), drawn here because the
        // original's sit lower and further in than the system ones
        let focused = ui.input(|i| i.viewport().focused.unwrap_or(true));
        let lights = [
            (Color32::from_rgb(0xEE, 0x68, 0x50), Color32::from_rgb(0xE0, 0x5A, 0x43), egui::ViewportCommand::Close),
            (Color32::from_rgb(0xF4, 0xB9, 0x3C), Color32::from_rgb(0xE6, 0xAB, 0x30), egui::ViewportCommand::Minimized(true)),
            (Color32::from_rgb(0x4F, 0xBA, 0x45), Color32::from_rgb(0x44, 0xAC, 0x3A), egui::ViewportCommand::Fullscreen(!ui.input(|i| i.viewport().fullscreen.unwrap_or(false)))),
        ];
        let group = Rect::from_min_max(pos2(x0 + 18.0, y0 + 14.0), pos2(x0 + 77.0, y0 + 33.0));
        let group_hover = ui.rect_contains_pointer(group);
        for (i, (fill, ring, cmd)) in lights.into_iter().enumerate() {
            let c = pos2(x0 + 28.0 + 20.0 * i as f32, y0 + 24.0);
            let r = Rect::from_center_size(c, vec2(12.0, 12.0));
            let resp = ui.interact(r, ui.id().with(("light", i)), Sense::click());
            let (f, rg) = if focused || group_hover { (fill, ring) } else { (Color32::from_rgb(0xDD, 0xDD, 0xDD), Color32::from_rgb(0xC8, 0xC8, 0xC8)) };
            ui.painter().circle_filled(c, 5.6, f);
            ui.painter().circle_stroke(c, 5.35, Stroke::new(0.5, rg));
            if group_hover {
                let sym = ["x", "minus", "plus"][i];
                icons::lucide(ui.painter(), c, 9.0, sym, Color32::from_black_alpha(150));
            }
            if resp.clicked() {
                ui.ctx().send_viewport_cmd(cmd);
            }
        }
        // sidebar and search buttons: Lucide 16 px at x 104.5 / 134.5
        for (i, (name, tip)) in [("panel-left", "Hide left panel"), ("search", "Search for actions, frames, projects, settings...  ⌘K")].iter().enumerate() {
            let c = pos2(x0 + 104.5 + 30.0 * i as f32, y0 + 24.5);
            let r = Rect::from_center_size(c, vec2(26.0, 26.0));
            let resp = ui.interact(r, ui.id().with(*tip), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(r, 6, p.hover);
            }
            icons::lucide(ui.painter(), c, 13.3, name, C_LIGHT_ICON);
            if resp.on_hover_text(*tip).clicked() {
                if i == 0 {
                    self.want.push(Action::ToggleLeft);
                } else {
                    self.want.push(Action::OpenPalette);
                }
            }
        }
        // the empty top strip moves the window, as a title bar would
        let drag_strip = Rect::from_min_max(pos2(x0 + 150.0, y0), pos2(full.max.x, y0 + 44.0));
        if ui.interact(drag_strip, ui.id().with("drag_strip"), Sense::drag()).drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        ui.allocate_exact_size(vec2(full.width(), 44.0), Sense::hover());
        // project switcher: 18 px mark at x 19, name at x 43 (Geist 500, 12.5 px), centre y 62
        let (pr, presp) = ui.allocate_exact_size(vec2(full.width(), 36.0), Sense::click());
        let cy = y0 + 62.0;
        let logo = Rect::from_min_size(pos2(x0 + 19.0, cy - 9.0), vec2(18.0, 18.0));
        ui.painter().rect_filled(logo, 5, snap.theme.color("primary", false).unwrap_or(Color32::DARK_GRAY));
        icons::paint(ui.painter(), logo.shrink(4.0), Ic::Brand, Color32::WHITE);
        let tc = if self.settings.dark_ui { p.text } else { C_TEXT };
        let ng = ui.painter().layout_no_wrap(snap.name.clone(), icons::ui_font(12.5, 500), tc);
        let nw = ng.size().x;
        ui.painter().galley(pos2(x0 + 42.0, cy + 1.0 - ng.size().y / 2.0), ng, tc);
        icons::lucide(ui.painter(), pos2(x0 + 42.0 + nw + 11.5, cy), 11.0, "chevrons-up-down", Color32::from_rgb(0xB8, 0xB8, 0xB8));
        let _ = pr;
        egui::Popup::menu(&presp).show(|ui| {
            ui.set_min_width(220.0);
            // the original's menu starts with Home (capture t20_design_menu)
            if ui.button("Home").clicked() {
                self.want.push(Action::GoHome);
                ui.close();
            }
            ui.separator();
            ui.label(RichText::new("Projects").small().color(p.faint));
            let list: Vec<(usize, String)> = self.designs.iter().enumerate().map(|(i, d)| (i, d.name.clone())).collect();
            for (i, name) in list {
                if ui.selectable_label(Some(i) == self.cur, name).clicked() {
                    self.open_design(i);
                    ui.close();
                }
            }
            ui.separator();
            if ui.button("New Design").clicked() {
                let ctx = ui.ctx().clone();
                self.home_prompt.clear();
                self.create_design_from_home(&ctx, true);
                ui.close();
            }
            if ui.button("Rename").clicked() {
                self.renaming = Some((snap.id, snap.name.clone()));
                ui.close();
            }
            // back to the start page with this project's red "Delete" waiting in the list
            if ui.button("Delete Project…").clicked() {
                ui.ctx().data_mut(|m| m.insert_temp(egui::Id::new("home_del"), snap.id));
                self.want.push(Action::GoHome);
                ui.close();
            }
            if ui.button("Settings…").clicked() {
                self.want.push(Action::OpenSettings);
                ui.close();
            }
            let t = if self.settings.dark_ui { "Light interface" } else { "Dark interface" };
            if ui.button(t).clicked() {
                self.want.push(Action::ToggleAppDark);
                ui.close();
            }
        });
        if let Some((rid, text)) = self.renaming.clone() {
            if rid == snap.id {
                let mut t = text;
                let r = ui.add(egui::TextEdit::singleline(&mut t).desired_width(full.width() - 24.0));
                if r.lost_focus() {
                    self.renaming = None;
                    if let Some(d) = self.design_mut() {
                        if !t.trim().is_empty() {
                            d.name = t;
                        }
                    }
                } else {
                    r.request_focus();
                    self.renaming = Some((rid, t));
                }
            }
        }
        // separator at y 88, then the 26 px tab track at y 97 (x 6..253, #EFEFEF, radius 8) with an
        // 80 px white cell for the open tab; Lucide 16 px icons at x 48.5 / 129.5 / 210.5
        let used = ui.cursor().min.y - y0;
        ui.allocate_exact_size(vec2(full.width(), (88.0 - used).max(0.0)), Sense::hover());
        ui.painter().line_segment([pos2(full.min.x, y0 + 88.5), pos2(full.max.x, y0 + 88.5)], Stroke::new(1.0, p.border));
        ui.allocate_exact_size(vec2(full.width(), 9.0), Sense::hover());
        let (row, _) = ui.allocate_exact_size(vec2(full.width(), 26.0), Sense::hover());
        let tr = Rect::from_min_max(pos2(x0 + 6.0, row.min.y), pos2(x0 + 253.0, row.max.y));
        ui.painter().rect_filled(tr, 8, p.track);
        let cw = (tr.width() - 4.0) / 3.0;
        for (i, (name, tip)) in [("smartphone", "Frames"), ("component", "Components"), ("palette", "Theme")].iter().enumerate() {
            let cell = Rect::from_min_size(pos2(tr.min.x + 2.0 + i as f32 * cw, tr.min.y + 2.0), vec2(cw, 22.0));
            let resp = ui.interact(cell, ui.id().with(("ltab", i)), Sense::click());
            if self.left_tab == i {
                ui.painter().rect_filled(cell, 6, p.field);
            }
            let ic = if self.left_tab == i { tc } else { p.weak };
            icons::lucide(ui.painter(), pos2(x0 + 47.0 + 82.0 * i as f32, cell.center().y), 15.0, name, ic);
            if resp.on_hover_text(*tip).clicked() {
                self.left_tab = i;
            }
        }
        // the Frames header is centred at y 151
        ui.allocate_exact_size(vec2(full.width(), 13.0), Sense::hover());
        if self.studio.is_none() && self.left_tab == 0 {
            // as the original: the Frames list and the Layers header stay put, only the layer
            // rows scroll (a layer picked on the canvas is scrolled into view there)
            egui::Frame::new().inner_margin(egui::Margin { left: 8, right: 8, top: 0, bottom: 0 }).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                self.frames_block(ui, snap);
                // 16 px under the last row a separator (#E6E7E7), then the Layers header
                ui.add_space(16.0);
                let y = ui.cursor().min.y;
                if self.current_root().is_some() {
                    ui.painter().line_segment([pos2(full.min.x, y + 0.5), pos2(full.max.x, y + 0.5)], Stroke::new(1.0, Color32::from_rgb(0xE6, 0xE7, 0xE7)));
                }
                ui.add_space(10.0);
                self.layers_header(ui, snap);
            });
            if let Some(root) = self.current_root().cloned() {
                egui::ScrollArea::vertical().id_salt("layers_scroll").auto_shrink([false, false]).show(ui, |ui| {
                    egui::Frame::new().inner_margin(egui::Margin { left: 8, right: 8, top: 0, bottom: 0 }).show(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                        self.layer_rows_info.clear();
                        self.layer_rows(ui, &root, 0, true);
                        self.layer_drop(ui, &root);
                        ui.add_space(30.0);
                    });
                });
            }
            return;
        }
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(egui::Margin { left: 8, right: 8, top: 0, bottom: 0 }).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                if let Some(cid) = self.studio {
                    self.studio_left(ui, snap, cid);
                    ui.add_space(8.0);
                    self.layers_block(ui, snap);
                } else {
                    match self.left_tab {
                        1 => self.components_tab(ui, snap),
                        _ => {
                            // the original's Theme tab: content 10 px from the panel's edges
                            egui::Frame::new().inner_margin(egui::Margin { left: 2, right: 1, top: 0, bottom: 0 }).show(ui, |ui| self.theme_ui(ui, snap));
                        }
                    }
                }
                ui.add_space(30.0);
            });
        });
    }

    fn frames_block(&mut self, ui: &mut Ui, snap: &Design) {
        let p = pal(self.settings.dark_ui);
        let hr = header_count(ui, "Frames", snap.frames.len());
        let cr = Rect::from_center_size(pos2(hr.max.x - 7.5, hr.center().y), vec2(20.0, 22.0));
        let open_id = ui.id().with("frames_open");
        let mut open = ui.data_mut(|d| *d.get_temp_mut_or_insert_with(open_id, || true));
        let cresp = ui.interact(cr, open_id.with("btn"), Sense::click());
        icons::lucide(ui.painter(), cr.center() - vec2(0.0, 1.0), 12.0, if open { "chevron-down" } else { "chevron-right" }, Color32::from_rgb(0xA1, 0xA1, 0xA1));
        if cresp.clicked() {
            open = !open;
            ui.data_mut(|d| d.insert_temp(open_id, open));
        }
        let plus = Rect::from_center_size(pos2(hr.max.x - 32.0, hr.center().y), vec2(22.0, 22.0));
        let presp = ui.interact(plus, open_id.with("plus"), Sense::click());
        if presp.hovered() {
            icons::lucide(ui.painter(), plus.center(), 14.0, "plus", p.weak);
        }
        if presp.on_hover_text("Create Blank Frame").clicked() {
            self.want.push(Action::NewBlankFrame);
        }
        ui.add_space(3.0);
        if !open {
            return;
        }
        let frames: Vec<(u64, String)> = snap.frames.iter().map(|f| (f.id, f.name.clone())).collect();
        for (id, name) in frames {
            if let Some((rid, text)) = self.renaming.clone() {
                if rid == id {
                    let mut t = text;
                    let r = ui.add(egui::TextEdit::singleline(&mut t).desired_width(f32::INFINITY));
                    if r.lost_focus() {
                        self.renaming = None;
                        if let Some(f) = self.design_mut().and_then(|d| d.frame_mut(id)) {
                            if !t.trim().is_empty() {
                                f.name = t;
                            }
                        }
                    } else {
                        r.request_focus();
                        self.renaming = Some((rid, t));
                    }
                    continue;
                }
            }
            let selected = self.sel_frame == Some(id) && self.studio.is_none();
            let w = ui.available_width();
            let (rect, resp) = ui.allocate_exact_size(vec2(w, ROW_H), Sense::click());
            let also = self.extra_frames.contains(&id) && self.studio.is_none();
            if resp.hovered() {
                self.list_hover_frame = Some(id);
            }
            // highlight 1 px inside the 30 px row (x 8..251, y +1..+29, radius 6)
            let bg = rect.shrink2(vec2(0.0, 1.0));
            if selected || also {
                ui.painter().rect_filled(bg, 6, p.row_sel);
            } else if resp.hovered() || self.hover_frame == Some(id) {
                ui.painter().rect_filled(bg, 6, p.hover);
            }
            let tc = if self.settings.dark_ui { p.text } else { C_TEXT };
            icons::lucide(ui.painter(), pos2(rect.min.x + 14.5, rect.center().y), 12.0, "smartphone", if self.settings.dark_ui { p.weak } else { C_ROW_ICON });
            ui.painter().text(pos2(rect.min.x + 26.5, rect.center().y - 1.0), Align2::LEFT_CENTER, &name, icons::ui_font(ROW_FONT, 400), tc);
            let mut trash_hit = false;
            if selected || resp.hovered() {
                let tr = Rect::from_center_size(pos2(rect.max.x - 15.0, rect.center().y), vec2(20.0, 20.0));
                icons::lucide(ui.painter(), tr.center(), 13.0, "trash-2", C_TRASH);
                trash_hit = resp.clicked() && resp.interact_pointer_pos().map(|pp| tr.contains(pp)).unwrap_or(false);
            }
            if trash_hit {
                self.sel_frame = Some(id);
                self.sel_node = None;
                self.want.push(Action::Delete);
            } else if resp.clicked() {
                self.want.push(Action::SelectFrame(id));
            }
            if resp.double_clicked() {
                self.renaming = Some((id, name.clone()));
            }
            resp.context_menu(|ui| {
                if ui.button("Rename").clicked() {
                    self.renaming = Some((id, name.clone()));
                    ui.close();
                }
                if ui.button("Duplicate Frame").clicked() {
                    self.sel_frame = Some(id);
                    self.sel_node = None;
                    self.want.push(Action::Duplicate);
                    ui.close();
                }
                if ui.button("Move up").clicked() {
                    self.reorder_frame(id, -1);
                    ui.close();
                }
                if ui.button("Move down").clicked() {
                    self.reorder_frame(id, 1);
                    ui.close();
                }
                if ui.button("Delete Frame").clicked() {
                    self.sel_frame = Some(id);
                    self.sel_node = None;
                    self.want.push(Action::Delete);
                    ui.close();
                }
            });
        }
    }

    fn layers_block(&mut self, ui: &mut Ui, snap: &Design) {
        let Some(r) = self.current_root().cloned() else { return };
        self.layers_header(ui, snap);
        self.layer_rows_info.clear();
        // the screen's own body ("Scaffold") heads the tree, as in the original
        self.layer_rows(ui, &r, 0, true);
        self.layer_drop(ui, &r);
    }

    /// "Layers (n)" with its + (search to insert); nothing while no frame is selected.
    fn layers_header(&mut self, ui: &mut Ui, snap: &Design) {
        let p = pal(self.settings.dark_ui);
        let Some(r) = self.current_root().cloned() else { return };
        let hr = header_count(ui, "Layers", listed_count(&r));
        let plus = Rect::from_center_size(pos2(hr.max.x - 7.5, hr.center().y), vec2(22.0, 22.0));
        let resp = ui.interact(plus, ui.id().with("layers_plus"), Sense::click());
        if resp.hovered() {
            icons::lucide(ui.painter(), plus.center(), 14.0, "plus", p.weak);
        }
        let resp = resp.on_hover_text("Search node or component...");
        self.insert_popup(&resp, snap);
        ui.add_space(3.0);
    }

    /// While a layer is dragged in the list: where it would land (between rows = a line at
    /// that depth, on the middle of a box's row = inside it), a ghost label under the pointer,
    /// and the move itself when the button is released (captures e_mid2 / e_mid3).
    fn layer_drop(&mut self, ui: &mut Ui, root: &Node) {
        let Some(dragged) = self.layer_drag else { return };
        let p = pal(self.settings.dark_ui);
        let (pos, released) = ui.input(|i| (i.pointer.interact_pos(), i.pointer.any_released() || !i.pointer.any_down()));
        let mut spot: Option<(DropSpot, Option<(f32, f32, f32)>, Option<Rect>)> = None;
        if let Some(pp) = pos {
            let moving = root.find(dragged);
            let inside_dragged = |id: u64| moving.map(|m| m.find(id).is_some()).unwrap_or(false);
            if let Some((id, r, depth, container)) = self.layer_rows_info.iter().copied().find(|(_, r, _, _)| r.min.y <= pp.y && pp.y < r.max.y) {
                if !inside_dragged(id) {
                    let frac = (pp.y - r.min.y) / r.height();
                    let is_root = id == root.id;
                    let x0 = r.min.x + 12.0 + depth as f32 * INDENT + 12.0;
                    if container && (is_root || (0.25..0.75).contains(&frac)) {
                        let n = root.find(id).map(|n| n.children.len()).unwrap_or(0);
                        spot = Some((DropSpot { parent: id, index: n }, None, Some(r)));
                    } else if let Some(parent) = root.parent_of(id) {
                        let idx = root.find(parent).and_then(|pn| pn.children.iter().position(|c| c.id == id)).unwrap_or(0);
                        let (index, y) = if frac < 0.5 { (idx, r.min.y) } else { (idx + 1, r.max.y) };
                        let prow = self.layer_rows_info.iter().find(|x| x.0 == parent).map(|x| x.1);
                        spot = Some((DropSpot { parent, index }, Some((x0, r.max.x - 4.0, y)), prow));
                    }
                }
            }
        }
        let painter = ui.painter().clone();
        if let Some((_, line, row)) = &spot {
            if let Some(rr) = row {
                painter.rect_filled(*rr, 6, p.accent.gamma_multiply(0.12));
            }
            if let Some((x0, x1, y)) = line {
                painter.line_segment([pos2(*x0, *y), pos2(*x1, *y)], Stroke::new(2.0, p.accent));
            }
        }
        self.drop_spot = spot.map(|s| s.0);
        if let (Some(pp), Some(n)) = (pos, root.find(dragged)) {
            // ghost label: white chip with the layer's icon and name, floating over everything
            let lp = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("layer_ghost")));
            let g = lp.layout_no_wrap(n.name.clone(), FontId::proportional(13.0), p.text);
            let r = Rect::from_min_size(pp + vec2(12.0, -2.0), vec2(g.size().x + 40.0, 28.0));
            lp.add(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: Color32::from_black_alpha(30) }.as_shape(r, CornerRadius::same(6)));
            lp.rect_filled(r, 6, p.field);
            lp.rect_stroke(r, 6, Stroke::new(1.0, p.field_border), egui::StrokeKind::Inside);
            icons::paint_kind(&lp, Rect::from_center_size(pos2(r.min.x + 16.0, r.center().y), vec2(13.0, 13.0)), n.kind, p.text);
            lp.galley(pos2(r.min.x + 30.0, r.center().y - g.size().y / 2.0), g, p.text);
        }
        if released {
            if let Some(sp) = self.drop_spot.take() {
                self.move_node(dragged, sp.parent, sp.index);
            }
            self.layer_drag = None;
        }
    }

    fn layer_rows(&mut self, ui: &mut Ui, n: &Node, depth: usize, is_root: bool) {
        let p = pal(self.settings.dark_ui);
        // a column's automatic dividers aren't layers in the original
        if n.name == "$divider" {
            return;
        }
        // a margin wrapper isn't a layer in the original: its child takes its place
        if n.name == "Margin" && !is_root {
            for c in &n.children {
                self.layer_rows(ui, c, depth, false);
            }
            return;
        }
        // the frame's body row is selected while the frame itself is (original: "Scaffold")
        let selected = if is_root { self.sel_node.is_none() || self.sel_node == Some(n.id) } else { self.sel_node == Some(n.id) };
        let instance = n.kind == Kind::Instance;
        let icon_button = n.name == "IconButton" || n.name == "Icon Button";
        // an instance lists the layers placed in its slot (Bottom Nav → NavItem), as the original
        let has_kids = !n.children.is_empty() && !icon_button;
        let collapsed = self.collapsed.contains(&n.id);
        let dragging_me = self.layer_drag == Some(n.id);
        let w = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(vec2(w, ROW_H), Sense::click_and_drag());
        // a layer picked on the canvas is scrolled into view in the list, as the original does
        if selected && !is_root && self.scroll_layer == Some(n.id) {
            ui.scroll_to_rect(rect, Some(egui::Align::Center));
            self.scroll_layer = None;
        }
        let container = !instance && (n.kind.is_layout() || is_root);
        self.layer_rows_info.push((n.id, rect, depth, container));
        let painter = ui.painter().clone();
        let bg = rect.shrink2(vec2(0.0, 1.0));
        if selected && !dragging_me {
            // selected layer: indigo row, white text; an instance: pink (captures c_mid2, start.png)
            painter.rect_filled(bg, 6, if instance { p.pink } else { p.accent });
        } else if self.layer_drag.is_none() && (resp.hovered() || self.hover_node == Some(n.id)) {
            painter.rect_filled(bg, 6, p.hover);
        }
        let tc = if dragging_me {
            p.faint.gamma_multiply(0.6)
        } else if selected {
            Color32::WHITE
        } else if instance {
            p.pink
        } else if n.props.visible {
            if self.settings.dark_ui { p.text } else { C_TEXT }
        } else {
            p.faint
        };
        // chevron centre 12 px + 12 per level in, icon 20 px after it, name 33 px after it
        let xc = rect.min.x + 12.0 + depth as f32 * INDENT;
        let arrow_rect = Rect::from_center_size(pos2(xc, rect.center().y), vec2(16.0, ROW_H));
        if has_kids {
            let arrow = if collapsed { "chevron-right" } else { "chevron-down" };
            icons::lucide(&painter, arrow_rect.center(), 12.0, arrow, if selected { Color32::WHITE } else { tc });
        }
        let ic_col = if selected || instance || !n.props.visible { tc } else { p.weak };
        let ic_name = if is_root { "frame" } else { layer_icon(n) };
        icons::lucide(&painter, pos2(xc + 20.0, rect.center().y), 12.0, ic_name, ic_col);
        let label = match n.name.as_str() {
            "Icon Button" => "IconButton",
            "Sized Box" => "SizedBox",
            other => other,
        };
        painter.text(pos2(xc + 32.5, rect.center().y - 1.0), Align2::LEFT_CENTER, label, icons::ui_font(ROW_FONT, 400), tc);
        let eye = Rect::from_center_size(pos2(rect.max.x - 15.0, rect.center().y), vec2(18.0, 18.0));
        if !is_root && (!n.props.visible || resp.hovered()) {
            let ei = if n.props.visible { Ic::Eye } else { Ic::EyeOff };
            icons::paint(&painter, eye.shrink(2.0), ei, tc.gamma_multiply(0.6));
        }
        if resp.drag_started() && !is_root {
            self.layer_drag = Some(n.id);
            self.sel_node = Some(n.id);
        }
        if resp.clicked() {
            let pp = resp.interact_pointer_pos();
            if has_kids && pp.map(|pp| arrow_rect.contains(pp)).unwrap_or(false) {
                if collapsed {
                    self.collapsed.remove(&n.id);
                } else {
                    self.collapsed.insert(n.id);
                }
            } else if !is_root && pp.map(|pp| eye.contains(pp)).unwrap_or(false) && (resp.hovered() || !n.props.visible) {
                let id = n.id;
                if let Some(x) = self.current_root_mut().and_then(|r| r.find_mut(id)) {
                    x.props.visible = !x.props.visible;
                }
            } else {
                self.sel_node = if is_root { None } else { Some(n.id) };
                self.inline_edit = None;
            }
        }
        if resp.secondary_clicked() && !is_root {
            self.sel_node = Some(n.id);
        }
        if !is_root {
            resp.context_menu(|ui| self.layer_menu(ui));
        }
        if has_kids && !collapsed {
            for c in &n.children {
                self.layer_rows(ui, c, depth + 1, false);
            }
        }
        let _ = Ic::Frame;
    }

    /// Components list as in the original (capture o_comps): "Components (n)", then "Project"
    /// and "Standard" groups (26 px subheads, Geist 10.5 #8E8E93), each sorted by name with
    /// repeated names numbered "(1)", "(2)"; 30 px rows, Lucide component icon, name at x 35.
    fn components_tab(&mut self, ui: &mut Ui, snap: &Design) {
        let p = pal(self.settings.dark_ui);
        let hr = header_count(ui, "Components", snap.components.len());
        let plus = Rect::from_center_size(pos2(hr.max.x - 7.5, hr.center().y), vec2(22.0, 22.0));
        let resp = ui.interact(plus, ui.id().with("comp_plus"), Sense::click());
        if resp.hovered() {
            icons::lucide(ui.painter(), plus.center(), 14.0, "plus", p.weak);
        }
        if resp.on_hover_text("Create shared component from the selected layer").clicked() {
            self.want.push(Action::CreateComponent);
        }
        ui.add_space(3.0);
        let tc = if self.settings.dark_ui { p.text } else { C_TEXT };
        let mut project: Vec<(String, u64)> = Vec::new();
        let mut standard: Vec<(String, u64)> = Vec::new();
        for c in &snap.components {
            if STANDARD_COMPONENTS.contains(&c.name.as_str()) {
                standard.push((c.name.clone(), c.id));
            } else {
                project.push((c.name.clone(), c.id));
            }
        }
        for (title, list) in [("Project", &mut project), ("Standard", &mut standard)] {
            if list.is_empty() {
                continue;
            }
            list.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
            let (sr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
            ui.painter().text(pos2(sr.min.x + 4.0, sr.center().y + 1.5), Align2::LEFT_CENTER, title, icons::ui_font(10.5, 400), Color32::from_rgb(0x8E, 0x8E, 0x93));
            let names: Vec<String> = list.iter().map(|x| x.0.clone()).collect();
            for (i, (name, cid)) in list.iter().enumerate() {
                let same = names.iter().filter(|n| *n == name).count();
                let label = if same > 1 {
                    let k = names[..=i].iter().filter(|n| *n == name).count();
                    format!("{} ({})", name, k)
                } else {
                    name.clone()
                };
                let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
                if r.hovered() {
                    ui.painter().rect_filled(rect.shrink2(vec2(0.0, 1.0)), 6, p.hover);
                }
                icons::lucide(ui.painter(), pos2(rect.min.x + 14.5, rect.center().y), 12.5, "component", if self.settings.dark_ui { p.weak } else { C_ROW_ICON });
                ui.painter().text(pos2(rect.min.x + 26.5, rect.center().y - 1.0), Align2::LEFT_CENTER, &label, icons::ui_font(ROW_FONT, 400), tc);
                let cid = *cid;
                if r.clicked() {
                    self.want.push(Action::OpenStudio(cid));
                }
                r.context_menu(|ui| {
                    if ui.button("Open in Studio").clicked() {
                        self.want.push(Action::OpenStudio(cid));
                        ui.close();
                    }
                    if ui.button("Delete Component").clicked() {
                        if let Some(d) = self.design_mut() {
                            d.components.retain(|x| x.id != cid);
                        }
                        ui.close();
                    }
                });
            }
        }
        if snap.components.is_empty() {
            ui.label(RichText::new("No components yet").size(12.5).color(p.faint));
        }
    }

    // ============================================================ right panel

    pub fn right_panel(&mut self, ui: &mut Ui, snap: &Design) {
        let p = pal(self.settings.dark_ui);
        let target = self.target();
        let node = target.and_then(|t| self.read_target(t));
        // header 0..49 with its line at y 49: icon centre x +18 (Lucide 16), name at x +33
        // (Geist 500, 13 px), panel toggle centre 27.5 px from the right edge, all at y 24
        let full = ui.max_rect();
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let (hr, _) = ui.allocate_exact_size(vec2(full.width(), 50.0), Sense::hover());
        let n_frames = self.selected_frames().len();
        let (title, icon): (String, Option<&'static str>) = if let Some(n) = &node {
            (n.name.clone(), Some(layer_icon(n)))
        } else if let Some(c) = self.studio.and_then(|c| snap.component(c)) {
            (c.name.clone(), Some("diamond"))
        } else if n_frames > 1 {
            (format!("{} frames", n_frames), Some("frame"))
        } else if let Some(f) = self.sel_frame.and_then(|f| snap.frame(f)) {
            (f.name.clone(), Some("frame"))
        } else {
            // nothing selected: the original's header just says "Properties" (Geist 500 11.5)
            ("Properties".to_string(), None)
        };
        let title_size = if icon.is_none() { 11.5 } else { 13.0 };
        let tc = if self.settings.dark_ui { p.text } else { C_TEXT };
        let cy = hr.min.y + 24.0;
        let tx = match icon {
            Some(i) => {
                icons::lucide(ui.painter(), pos2(hr.min.x + 18.5, cy), 13.0, i, Color32::from_rgb(0x52, 0x52, 0x52));
                hr.min.x + 31.5
            }
            None => hr.min.x + 12.5,
        };
        ui.painter().text(pos2(tx, cy), Align2::LEFT_CENTER, &title, icons::ui_font(title_size, 500), tc);
        let tr = Rect::from_center_size(pos2(hr.max.x - 27.5, cy), vec2(26.0, 26.0));
        let tresp = ui.interact(tr, ui.id().with("hide_right"), Sense::click());
        if tresp.hovered() {
            ui.painter().rect_filled(tr, 6, p.hover);
        }
        icons::lucide(ui.painter(), tr.center(), 13.7, "panel-right", C_LIGHT_ICON);
        if tresp.on_hover_text("Hide right panel").clicked() {
            self.want.push(Action::ToggleRight);
        }
        ui.painter().line_segment([pos2(full.min.x, hr.min.y + 49.5), pos2(full.max.x, hr.min.y + 49.5)], Stroke::new(1.0, p.border));
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            // content 10 px in from each side (x 1181..1430 in the capture)
            egui::Frame::new().inner_margin(egui::Margin { left: 10, right: 10, top: 0, bottom: 0 }).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                if let (Some(t), Some(n)) = (target, node) {
                    if n.kind == Kind::Instance {
                        self.instance_props_ui(ui, t, n, snap);
                    } else {
                        self.node_props_ui(ui, t, n, snap);
                    }
                } else if let Some(cid) = self.studio {
                    ui.add_space(10.0);
                    self.component_props_ui(ui, snap, cid);
                } else if n_frames > 1 {
                    self.frames_multi_ui(ui, snap);
                } else if let Some(fid) = self.sel_frame {
                    self.frame_props_ui(ui, snap, fid);
                } else {
                    // centred "No selection" message, 20 px between its lines, in the middle of
                    // the panel under the header (capture o_nosel)
                    let area = ui.max_rect();
                    let cy = 50.0 + (ui.ctx().content_rect().height() - 50.0) / 2.0;
                    let x = area.center().x;
                    ui.painter().text(pos2(x, cy - 10.5), Align2::CENTER_CENTER, "No selection", icons::ui_font(11.5, 400), tc);
                    ui.painter().text(pos2(x, cy + 9.5), Align2::CENTER_CENTER, "Select a node to view properties", icons::ui_font(10.5, 400), p.weak);
                }
                ui.add_space(40.0);
            });
        });
    }

    /// Properties of a component instance, as in the capture: Edit / Detach, Layout
    /// (Dimensions W / H), Appearance (Visible, Opacity), Style Dimensions (variant axes) and
    /// Parameters.
    fn instance_props_ui(&mut self, ui: &mut Ui, t: Target, node: Node, snap: &Design) {
        let p = pal(self.settings.dark_ui);
        let Some(comp) = snap.component(node.props.component).cloned() else { return };
        let mut n = node.clone();
        ui.add_space(10.0);
        let mut detach = false;
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 8.0) / 2.0;
            if ui.add_sized([w, 30.0], egui::Button::new("Edit")).clicked() {
                self.want.push(Action::OpenStudio(comp.id));
            }
            if ui.add_sized([w, 30.0], egui::Button::new("Detach")).clicked() {
                detach = true;
            }
        });
        ui.add_space(10.0);
        let mut size_req: Option<(bool, Size)> = None;
        section(ui, "Layout", |ui| {
            ui.label(RichText::new("Dimensions").size(13.0).color(p.weak));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 8.0) / 2.0;
                for (is_w, prefix) in [(true, "W"), (false, "H")] {
                    let cur = if is_w { n.props.width } else { n.props.height };
                    if let Some(s) = dim_box(ui, prefix, cur, w) {
                        size_req = Some((is_w, s));
                    }
                }
            });
        });
        section(ui, "Appearance", |ui| {
            ui.label(RichText::new("Visible").size(13.0).color(p.weak));
            ui.add_space(4.0);
            bool_seg(ui, &mut n.props.visible);
            ui.add_space(8.0);
            ui.label(RichText::new("Opacity").size(13.0).color(p.weak));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let mut pct = (n.props.opacity * 100.0).round();
                let w = ui.available_width() - 104.0;
                opacity_slider(ui, &mut pct, w);
                ui.add_sized([90.0, 30.0], egui::DragValue::new(&mut pct).range(0.0..=100.0).suffix(" %"));
                n.props.opacity = pct / 100.0;
            });
        });
        if !comp.axes.is_empty() {
            section(ui, "Style Dimensions", |ui| {
                if n.props.variant.len() < comp.axes.len() {
                    n.props.variant = comp.default_choice();
                }
                for (ai, a) in comp.axes.iter().enumerate() {
                    ui.label(RichText::new(&a.name).size(13.0).color(p.weak));
                    ui.add_space(4.0);
                    let labels: Vec<String> = a
                        .options
                        .iter()
                        .map(|o| {
                            let mut c = o.chars();
                            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
                        })
                        .collect();
                    let refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
                    if refs.len() > 3 {
                        // many options don't fit side by side: a dropdown instead
                        let cur = refs.get(n.props.variant[ai]).copied().unwrap_or("");
                        let w = ui.available_width();
                        let resp = crate::ui_panels::drop_box(ui, &format!("axis{}", ai), cur, w);
                        egui::Popup::menu(&resp).show(|ui| {
                            for (oi, l) in refs.iter().enumerate() {
                                if ui.selectable_label(n.props.variant[ai] == oi, *l).clicked() {
                                    n.props.variant[ai] = oi;
                                    ui.close();
                                }
                            }
                        });
                    } else {
                        seg(ui, &mut n.props.variant[ai], &refs);
                    }
                    ui.add_space(8.0);
                }
            });
        }
        if !comp.params.is_empty() {
            section(ui, "Parameters", |ui| {
                for prm in &comp.params {
                    ui.label(RichText::new(&prm.name).size(13.0).color(p.weak));
                    ui.add_space(4.0);
                    let mut v = n
                        .props
                        .params
                        .iter()
                        .find(|(k, _)| k == &prm.name)
                        .map(|(_, v)| v.clone())
                        .unwrap_or_else(|| prm.preview.clone());
                    let r = ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut v).margin(vec2(8.0, 6.0)));
                    if r.changed() {
                        if let Some(e) = n.props.params.iter_mut().find(|(k, _)| k == &prm.name) {
                            e.1 = v;
                        } else {
                            n.props.params.push((prm.name.clone(), v));
                        }
                    }
                    ui.add_space(8.0);
                }
            });
        }
        if n != node {
            self.write_target(t, &n);
        }
        if let Some((is_w, s)) = size_req {
            if let Some(mut cur) = self.read_target(t) {
                self.apply_freeze(cur.id, is_w, s);
                if is_w {
                    cur.props.width = s;
                } else {
                    cur.props.height = s;
                }
                self.write_target(t, &cur);
            }
        }
        if detach {
            if let Target::FrameNode(fid, nid) = t {
                let mut r = comp.resolve(&n.props.variant, &n.props.params);
                r.reassign_ids();
                let new_sel = r.id;
                if let Some(x) = self.design_mut().and_then(|d| d.frame_mut(fid)).and_then(|f| f.root.find_mut(nid)) {
                    *x = r;
                }
                self.sel_node = Some(new_sel);
            }
        }
    }
}

/// Opacity slider as in the capture: dark 4 px rail, white knob with a dark ring.
pub fn opacity_slider(ui: &mut Ui, pct: &mut f32, w: f32) {
    let p = pal(ui.visuals().dark_mode);
    let (r, resp) = ui.allocate_exact_size(vec2(w.max(40.0), 30.0), Sense::click_and_drag());
    let x0 = r.min.x + 2.0;
    let x1 = r.max.x - 10.0;
    if let Some(pp) = resp.interact_pointer_pos() {
        if resp.dragged() || resp.clicked() {
            *pct = (((pp.x - x0) / (x1 - x0)).clamp(0.0, 1.0) * 100.0).round();
        }
    }
    let t = (*pct / 100.0).clamp(0.0, 1.0);
    let kx = x0 + (x1 - x0) * t;
    let y = r.center().y;
    ui.painter().line_segment([pos2(x0, y), pos2(x1, y)], Stroke::new(4.0, p.track));
    ui.painter().line_segment([pos2(x0, y), pos2(kx, y)], Stroke::new(4.0, Color32::from_rgb(0x2E, 0x2E, 0x30)));
    ui.painter().circle_filled(pos2(kx, y), 8.0, Color32::WHITE);
    ui.painter().circle_stroke(pos2(kx, y), 8.0, Stroke::new(1.5, Color32::from_rgb(0x2E, 0x2E, 0x30)));
}

/// "W  Hug ⌄" dimension picker from the capture; returns a new size when one is picked.
pub fn dim_box(ui: &mut Ui, prefix: &str, cur: Size, w: f32) -> Option<Size> {
    let p = pal(ui.visuals().dark_mode);
    let (r, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    ui.painter().rect_filled(r, 8, p.field);
    ui.painter().rect_stroke(r, 8, Stroke::new(1.0, p.field_border), egui::StrokeKind::Inside);
    ui.painter().text(pos2(r.min.x + 10.0, r.center().y), Align2::LEFT_CENTER, prefix, FontId::proportional(12.5), p.faint);
    let label = match cur {
        Size::Fixed(v) => format!("{:.0}", v),
        other => other.label().to_string(),
    };
    ui.painter().text(pos2(r.min.x + 27.0, r.center().y), Align2::LEFT_CENTER, label, FontId::proportional(14.0), p.text);
    icons::paint(ui.painter(), Rect::from_center_size(pos2(r.max.x - 14.0, r.center().y), vec2(11.0, 11.0)), Ic::ChevronDown, p.faint);
    let mut out = None;
    egui::Popup::menu(&resp).show(|ui| {
        for (l, s) in [("Hug", Size::Hug), ("Fill", Size::Fill), ("Fixed", Size::Fixed(match cur {
            Size::Fixed(v) => v,
            _ => 100.0,
        }))] {
            if ui.selectable_label(cur.label() == l, l).clicked() {
                out = Some(s);
                ui.close();
            }
        }
    });
    out
}
