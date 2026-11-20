//! Left panel (window buttons, project, Frames / Components / Theme tabs, frames and layers)
//! and the right panel header, laid out after a capture of the original
//! (app/shots/original/start.png).

use egui::{pos2, vec2, Align2, Color32, CornerRadius, Rect, RichText, Sense, Stroke, Ui};
use fullapp_kit::chrome::{CONTROL_RADIUS, PANEL2};
use fullapp_kit::ui as kit;

use crate::app::{pal, Action, App, DropSpot};
use crate::icons::{self, Ic};
use crate::model::*;
use crate::ui_panels::{bool_switch, section, seg, Target};

/// Frame, layer and component rows: Build's widget tree rows (27 px, Inter 12).
const ROW_H: f32 = 27.0;
const INDENT: f32 = 12.0; // layer indent per level
/// The panels' inner margin (Build's left card).
pub const PANEL_MARGIN: i8 = 10;

/// A Lucide glyph of Design's icon font.
pub fn glyph_font(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("design:lucide".into()))
}

/// Build's frameless icon button with a Lucide glyph of Design's icon font.
pub fn icon_button(ui: &mut Ui, name: &str, tip: &str) -> egui::Response {
    kit::icon_button(ui, icons::lucide_char(name), glyph_font(16.0), tip)
}

/// A list head ("Frames (7)", "Layers (66)"): Build's bold section title, the count muted after
/// it. Returns the head's rect.
fn header_count(ui: &mut Ui, title: &str, count: usize) -> egui::Rect {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    paint_header_count(ui, r, title, count);
    r
}

fn paint_header_count(ui: &Ui, r: Rect, title: &str, count: usize) {
    let g = ui.painter().text(r.left_center(), Align2::LEFT_CENTER, title, kit::bold(kit::SECTION_SIZE), kit::tone(ui, fullapp_kit::chrome::TEXT));
    paint_count(ui, r, g.width(), count);
}

/// "(7)" after a head's title `title_w` wide.
fn paint_count(ui: &Ui, r: Rect, title_w: f32, count: usize) {
    ui.painter().text(pos2(r.min.x + title_w + 5.0, r.center().y), Align2::LEFT_CENTER, format!("({count})"), kit::body(kit::SECTION_SIZE), kit::tone(ui, fullapp_kit::chrome::MUTED));
}

/// A "+" at the right of a list head: Build's icon button, muted until hovered.
fn head_plus(ui: &mut Ui, r: Rect, id: egui::Id, tip: &str) -> egui::Response {
    let resp = ui.interact(r, id, Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, CONTROL_RADIUS, kit::tone(ui, PANEL2));
    }
    let colour = kit::tone(ui, if resp.hovered() { fullapp_kit::chrome::TEXT } else { fullapp_kit::chrome::MUTED });
    ui.painter().text(r.center(), Align2::CENTER_CENTER, icons::lucide_char("plus"), glyph_font(16.0), colour);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip));
    resp.on_hover_text(tip)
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
        let inner = full.shrink(PANEL_MARGIN as f32);
        let mut top = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
        top.spacing_mut().item_spacing = vec2(2.0, 0.0);
        // Build's explorer tabs (Frames, Components, Theme) and, at the right, the search and
        // the panel toggle
        top.horizontal(|ui| {
            for (i, (name, tip)) in [("smartphone", "Frames"), ("component", "Components"), ("palette", "Theme")].iter().enumerate() {
                let on = self.left_tab == i;
                let (cell, resp) = ui.allocate_exact_size(vec2(32.0, 30.0), Sense::click());
                if on || resp.hovered() {
                    ui.painter().rect_filled(cell, CONTROL_RADIUS, kit::tone(ui, PANEL2));
                }
                let colour = kit::tone(ui, if on { fullapp_kit::chrome::TEXT } else { fullapp_kit::chrome::MUTED });
                ui.painter().text(cell.center(), Align2::CENTER_CENTER, icons::lucide_char(name), glyph_font(16.0), colour);
                resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, *tip));
                if resp.on_hover_text(*tip).clicked() {
                    self.left_tab = i;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(ui, "panel-left", "Hide left panel").clicked() {
                    self.want.push(Action::ToggleLeft);
                }
                if icon_button(ui, "search", "Search actions and frames (⌘K)").clicked() {
                    self.want.push(Action::OpenPalette);
                }
            });
        });
        top.add_space(8.0);
        // the design's name: Build's dropdown, its menu below it
        let renaming = self.renaming.clone().filter(|(rid, _)| *rid == snap.id);
        if let Some((rid, text)) = renaming {
            let mut t = text;
            let r = kit::text_field(&mut top, &mut t);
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
        } else {
            let (_, name) = kit::dropdown_button(&mut top, &snap.name);
            egui::Popup::menu(&name).show(|ui| {
                ui.set_style(self.ui_style());
                if ui.button("Rename").clicked() {
                    self.renaming = Some((snap.id, snap.name.clone()));
                    ui.close();
                }
                if ui.button("Import Design…").clicked() {
                    self.want.push(Action::ImportLegacy);
                    ui.close();
                }
                if ui.button("Settings…").clicked() {
                    self.want.push(Action::OpenSettings);
                    ui.close();
                }
            });
        }
        top.add_space(6.0);
        kit::separator(&mut top);
        let used = top.min_rect().bottom() - full.min.y;
        ui.allocate_exact_size(vec2(full.width(), used), Sense::hover());
        let margin = egui::Margin { left: PANEL_MARGIN, right: PANEL_MARGIN, top: 0, bottom: 0 };
        if self.studio.is_none() && self.left_tab == 0 {
            // as the original: the Frames list and the Layers header stay put, only the layer
            // rows scroll (a layer picked on the canvas is scrolled into view there)
            egui::Frame::new().inner_margin(margin).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                self.frames_block(ui, snap);
                if self.current_root().is_some() {
                    ui.add_space(6.0);
                    kit::separator(ui);
                }
                self.layers_header(ui, snap);
            });
            if let Some(root) = self.current_root().cloned() {
                egui::ScrollArea::vertical().id_salt("layers_scroll").auto_shrink([false, false]).show(ui, |ui| {
                    egui::Frame::new().inner_margin(margin).show(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                        self.layer_rows_info.clear();
                        self.layer_rows(ui, &root, 0, true);
                        self.layer_drop(ui, &root);
                        ui.add_space(30.0);
                    });
                });
            }
            let _ = p;
            return;
        }
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().inner_margin(margin).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                if let Some(cid) = self.studio {
                    ui.add_space(4.0);
                    self.studio_left(ui, snap, cid);
                    ui.add_space(8.0);
                    self.layers_block(ui, snap);
                } else {
                    match self.left_tab {
                        1 => self.components_tab(ui, snap),
                        _ => self.theme_ui(ui, snap),
                    }
                }
                ui.add_space(30.0);
            });
        });
    }

    fn frames_block(&mut self, ui: &mut Ui, snap: &Design) {
        let p = pal(self.settings.dark_ui);
        let open_id = ui.id().with("frames_open");
        let mut open = ui.data_mut(|d| *d.get_temp_mut_or_insert_with(open_id, || true));
        ui.add_space(4.0);
        // Build's section head (bold title, chevron at the right) with the count and a "+"
        let (head, hr, title_w) = kit::section_head(ui, "Frames", open);
        paint_count(ui, hr, title_w, snap.frames.len());
        let plus = Rect::from_center_size(pos2(hr.max.x - 34.0, hr.center().y), vec2(24.0, 24.0));
        let presp = head_plus(ui, plus, open_id.with("plus"), "Create Blank Frame");
        if presp.clicked() {
            self.want.push(Action::NewBlankFrame);
        } else if head.clicked() {
            open = !open;
            ui.data_mut(|d| d.insert_temp(open_id, open));
        }
        ui.add_space(2.0);
        if !open {
            return;
        }
        let frames: Vec<(u64, String)> = snap.frames.iter().map(|f| (f.id, f.name.clone())).collect();
        for (id, name) in frames {
            if let Some((rid, text)) = self.renaming.clone() {
                if rid == id {
                    let mut t = text;
                    let r = kit::text_field(ui, &mut t);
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
            // Build's tree row: a chip under the selected or hovered row
            if selected || also {
                ui.painter().rect_filled(rect, CONTROL_RADIUS, p.row_sel);
            } else if resp.hovered() || self.hover_frame == Some(id) {
                ui.painter().rect_filled(rect, CONTROL_RADIUS, p.band);
            }
            icons::lucide(ui.painter(), pos2(rect.min.x + 14.0, rect.center().y), 14.0, "smartphone", p.weak);
            ui.painter().text(pos2(rect.min.x + 28.0, rect.center().y), Align2::LEFT_CENTER, &name, kit::body(kit::ROW_SIZE), p.text);
            let mut trash_hit = false;
            if selected || resp.hovered() {
                let tr = Rect::from_center_size(pos2(rect.max.x - 15.0, rect.center().y), vec2(20.0, 20.0));
                let over = resp.hover_pos().is_some_and(|pp| tr.contains(pp));
                icons::lucide(ui.painter(), tr.center(), 14.0, "trash-2", if over { p.text } else { p.weak });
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
        let Some(r) = self.current_root().cloned() else { return };
        ui.add_space(4.0);
        let hr = header_count(ui, "Layers", listed_count(&r));
        let plus = Rect::from_center_size(pos2(hr.max.x - 10.0, hr.center().y), vec2(24.0, 24.0));
        let resp = head_plus(ui, plus, ui.id().with("layers_plus"), "Search node or component...");
        self.insert_popup(&resp, snap);
        ui.add_space(2.0);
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
            let g = lp.layout_no_wrap(n.name.clone(), fullapp_kit::ui::body(fullapp_kit::ui::BODY_SIZE), p.text);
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
        if selected && !dragging_me {
            // selected layer: Build's selected tree row; an instance keeps its pink
            painter.rect_filled(rect, CONTROL_RADIUS, p.row_sel);
        } else if self.layer_drag.is_none() && (resp.hovered() || self.hover_node == Some(n.id)) {
            painter.rect_filled(rect, CONTROL_RADIUS, p.band);
        }
        let tc = if dragging_me {
            p.faint.gamma_multiply(0.6)
        } else if instance {
            p.pink
        } else if n.props.visible {
            p.text
        } else {
            p.faint
        };
        // chevron centre 12 px + 12 per level in, icon 20 px after it, name 33 px after it
        let xc = rect.min.x + 12.0 + depth as f32 * INDENT;
        let arrow_rect = Rect::from_center_size(pos2(xc, rect.center().y), vec2(16.0, ROW_H));
        if has_kids {
            let arrow = if collapsed { "chevron-right" } else { "chevron-down" };
            icons::lucide(&painter, arrow_rect.center(), 12.0, arrow, p.weak);
        }
        let ic_col = if instance || !n.props.visible { tc } else { p.weak };
        let ic_name = if is_root { "frame" } else { layer_icon(n) };
        icons::lucide(&painter, pos2(xc + 20.0, rect.center().y), 14.0, ic_name, ic_col);
        let label = match n.name.as_str() {
            "Icon Button" => "IconButton",
            "Sized Box" => "SizedBox",
            other => other,
        };
        painter.text(pos2(xc + 33.0, rect.center().y), Align2::LEFT_CENTER, label, kit::body(kit::ROW_SIZE), tc);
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
        ui.add_space(4.0);
        let hr = header_count(ui, "Components", snap.components.len());
        let plus = Rect::from_center_size(pos2(hr.max.x - 10.0, hr.center().y), vec2(24.0, 24.0));
        if head_plus(ui, plus, ui.id().with("comp_plus"), "Create shared component from the selected layer").clicked() {
            self.want.push(Action::CreateComponent);
        }
        ui.add_space(2.0);
        let tc = p.text;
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
            // Build's group captions ("PAGE ELEMENTS"): small, muted, upper case
            let (sr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
            ui.painter().text(pos2(sr.min.x + 4.0, sr.center().y + 1.5), Align2::LEFT_CENTER, title.to_uppercase(), kit::body(kit::SMALL_SIZE), p.weak);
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
                    ui.painter().rect_filled(rect, CONTROL_RADIUS, p.band);
                }
                icons::lucide(ui.painter(), pos2(rect.min.x + 14.0, rect.center().y), 14.0, "component", p.weak);
                ui.painter().text(pos2(rect.min.x + 28.0, rect.center().y), Align2::LEFT_CENTER, &label, kit::body(kit::ROW_SIZE), tc);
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
            ui.label(RichText::new("No components yet").size(kit::BODY_SIZE).color(p.faint));
        }
    }

    // ============================================================ right panel

    pub fn right_panel(&mut self, ui: &mut Ui, snap: &Design) {
        let p = pal(self.settings.dark_ui);
        let target = self.target();
        let node = target.and_then(|t| self.read_target(t));
        // Build's panel title (icon, bold name) with the panel toggle at the right, a separator
        // under it; the properties scroll below
        let full = ui.max_rect().shrink(PANEL_MARGIN as f32);
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(full).layout(egui::Layout::top_down(egui::Align::Min)));
        let ui = &mut ui;
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let (hr, _) = ui.allocate_exact_size(vec2(full.width(), 30.0), Sense::hover());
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
            // nothing selected: the panel's title is just "Properties"
            ("Properties".to_string(), None)
        };
        let tc = p.text;
        let cy = hr.center().y;
        let tx = match icon {
            Some(i) => {
                icons::lucide(ui.painter(), pos2(hr.min.x + 8.0, cy), 15.0, i, p.weak);
                hr.min.x + 22.0
            }
            None => hr.min.x,
        };
        let clip = Rect::from_min_max(hr.min, pos2(hr.max.x - 32.0, hr.max.y));
        ui.painter().with_clip_rect(clip).text(pos2(tx, cy), Align2::LEFT_CENTER, &title, kit::bold(kit::HEADING_SIZE), tc);
        let mut toggle = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(hr.max.x - 28.0, hr.min.y), hr.max)).layout(egui::Layout::left_to_right(egui::Align::Center)));
        if icon_button(&mut toggle, "panel-right", "Hide right panel").clicked() {
            self.want.push(Action::ToggleRight);
        }
        ui.add_space(4.0);
        kit::separator(ui);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::new().show(ui, |ui| {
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
                    // centred "No selection" message in the middle of the panel
                    let area = ui.max_rect();
                    let cy = 50.0 + (ui.ctx().content_rect().height() - 50.0) / 2.0;
                    let x = area.center().x;
                    ui.painter().text(pos2(x, cy - 10.0), Align2::CENTER_CENTER, "No selection", kit::body(kit::BODY_SIZE), tc);
                    ui.painter().text(pos2(x, cy + 10.0), Align2::CENTER_CENTER, "Select a node to view properties", kit::body(kit::SMALL_SIZE), p.weak);
                }
                ui.add_space(40.0);
            });
        });
    }

    /// Properties of a component instance, as in the capture: Edit / Detach, Layout
    /// (Dimensions W / H), Appearance (Visible, Opacity), Style Dimensions (variant axes) and
    /// Parameters.
    fn instance_props_ui(&mut self, ui: &mut Ui, t: Target, node: Node, snap: &Design) {
        let Some(comp) = snap.component(node.props.component).cloned() else { return };
        let mut n = node.clone();
        ui.add_space(8.0);
        let mut detach = false;
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 8.0) / 2.0;
            if ui.allocate_ui(vec2(w, 34.0), |ui| kit::outline_button(ui, None, "Edit")).inner.clicked() {
                self.want.push(Action::OpenStudio(comp.id));
            }
            ui.add_space(8.0);
            if ui.allocate_ui(vec2(w, 34.0), |ui| kit::outline_button(ui, None, "Detach")).inner.clicked() {
                detach = true;
            }
        });
        let mut size_req: Option<(bool, Size)> = None;
        section(ui, "Layout", |ui| {
            kit::field_label(ui, "Dimensions");
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 8.0) / 2.0;
                for (is_w, prefix) in [(true, "W"), (false, "H")] {
                    let cur = if is_w { n.props.width } else { n.props.height };
                    if let Some(s) = dim_box(ui, prefix, cur, w) {
                        size_req = Some((is_w, s));
                    }
                    if is_w {
                        ui.add_space(8.0);
                    }
                }
            });
        });
        section(ui, "Appearance", |ui| {
            bool_switch(ui, "Visible", &mut n.props.visible);
            kit::field_label(ui, "Opacity");
            ui.horizontal(|ui| {
                let mut pct = (n.props.opacity * 100.0).round();
                let w = ui.available_width() - 104.0;
                opacity_slider(ui, &mut pct, w);
                ui.add_space(14.0);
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
                    kit::field_label(ui, &a.name);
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
                }
            });
        }
        if !comp.params.is_empty() {
            section(ui, "Parameters", |ui| {
                for prm in &comp.params {
                    kit::field_label(ui, &prm.name);
                    let mut v = n
                        .props
                        .params
                        .iter()
                        .find(|(k, _)| k == &prm.name)
                        .map(|(_, v)| v.clone())
                        .unwrap_or_else(|| prm.preview.clone());
                    let r = kit::text_field(ui, &mut v);
                    if r.changed() {
                        if let Some(e) = n.props.params.iter_mut().find(|(k, _)| k == &prm.name) {
                            e.1 = v;
                        } else {
                            n.props.params.push((prm.name.clone(), v));
                        }
                    }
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

/// Build's slider for an opacity in percent.
pub fn opacity_slider(ui: &mut Ui, pct: &mut f32, w: f32) {
    let (r, resp) = ui.allocate_exact_size(vec2(w.max(40.0), 30.0), Sense::click_and_drag());
    let x0 = r.min.x + 8.0;
    let x1 = r.max.x - 8.0;
    if let Some(pp) = resp.interact_pointer_pos() {
        if resp.dragged() || resp.clicked() {
            *pct = (((pp.x - x0) / (x1 - x0)).clamp(0.0, 1.0) * 100.0).round();
        }
    }
    kit::paint_slider(ui, r, *pct / 100.0);
}

/// "W  Hug ⌄" dimension picker in Build's dropdown; returns a new size when one is picked.
pub fn dim_box(ui: &mut Ui, prefix: &str, cur: Size, w: f32) -> Option<Size> {
    let p = pal(ui.visuals().dark_mode);
    let (r, resp) = ui.allocate_exact_size(vec2(w, kit::FIELD_HEIGHT), Sense::click());
    let edge = if resp.hovered() { kit::FIELD_EDGE_HOVER } else { kit::FIELD_EDGE };
    ui.painter().rect(r, kit::FIELD_RADIUS, Color32::TRANSPARENT, Stroke::new(1.0, kit::tone(ui, edge)), egui::StrokeKind::Inside);
    ui.painter().text(pos2(r.min.x + 10.0, r.center().y), Align2::LEFT_CENTER, prefix, kit::body(kit::LABEL_SIZE), p.weak);
    let label = match cur {
        Size::Fixed(v) => format!("{:.0}", v),
        other => other.label().to_string(),
    };
    ui.painter().text(pos2(r.min.x + 27.0, r.center().y), Align2::LEFT_CENTER, label, egui::FontId::proportional(kit::SECTION_SIZE), p.text);
    ui.painter().text(r.right_center() - vec2(16.0, 0.0), Align2::CENTER_CENTER, kit::LUCIDE_CHEVRON_DOWN.to_string(), kit::lucide(14.0), p.weak);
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
