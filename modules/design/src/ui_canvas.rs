//! Editor layout, top bar, canvas (frames and component studio) and the prompt box.

use egui::{
    pos2, vec2, Align2, Color32, Context, CornerRadius, Id, Key, KeyboardShortcut, Modifiers, Painter,
    PointerButton, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui,
};

use crate::app::{pal, Action, App, CanvasDrag, DropSpot};
use crate::icons::{self, Ic};
use fullapp_kit::ui as kit;
use crate::layout::{self, Cx};
use crate::model::*;
use crate::render::{frame_background, paint_nodes, Paint};

/// What a click can hit on the canvas.
pub struct Hit {
    pub frame: u64,
    pub frame_rect: Rect,
    pub title_rect: Rect,
    pub origin: egui::Pos2,
    /// (pick id, own id, design rect)
    pub nodes: Vec<(u64, u64, Rect)>,
    pub cell: Option<(usize, usize)>,
}

impl App {
    // ------------------------------------------------------------ canvas

    pub fn canvas(&mut self, ui: &mut Ui, snap: &Design) {
        let p = pal(self.settings.dark_ui);
        let rect = ui.max_rect();
        let resp = ui.interact(rect, Id::new("design_canvas_area"), Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        // plain background (#F4F4F4 in the capture of the original, no grid)

        // zoom & pan from wheel / trackpad / pinch
        if resp.hovered() || resp.contains_pointer() {
            let (scroll, zd, ptr) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta(), i.pointer.hover_pos()));
            if (zd - 1.0).abs() > 1e-4 {
                if let Some(pp) = ptr {
                    // the person takes the camera back: any glide stops where it is
                    self.glide = None;
                    self.zoom_about(zd, pp);
                }
            } else if scroll != egui::Vec2::ZERO {
                self.glide = None;
                self.pan += scroll;
            }
        }
        if self.fit_pending {
            self.fit_pending = false;
            if self.studio.is_some() {
                self.zoom = 1.0;
                self.pan = vec2(80.0, 60.0);
            } else if let Some(r) = self.content_bounds() {
                self.fit_rect_now(r);
            }
        }

        let hits = if let Some(cid) = self.studio {
            self.studio_canvas(&painter, rect, snap, cid)
        } else {
            self.frames_canvas(&painter, rect, snap)
        };
        // Pixabay asks for a mention wherever its photos appear
        if self.photos.take_shown() {
            painter.text(rect.left_bottom() + egui::vec2(14.0, -12.0), Align2::LEFT_BOTTOM, "Photos: Pixabay", kit::body(kit::SMALL_SIZE), p.faint);
        }

        // hover
        let hover = resp.hover_pos().and_then(|pp| hit_test(&hits, pp, self.zoom));
        self.hover_node = hover.and_then(|h| h.1);
        if let Some((_, Some(nid), _)) = hover {
            if Some(nid) != self.sel_node && !self.comment_mode {
                if let Some(r) = node_screen_rect(&hits, nid, self.zoom) {
                    painter.rect_stroke(r, 0, Stroke::new(1.0, p.select.gamma_multiply(0.6)), StrokeKind::Outside);
                }
            }
        }

        // ---------------------------------------------------------- dragging
        // as observed on the original (shots/original/behaviour): from empty canvas a
        // selection rectangle; from a frame title the frame moves; from a handle of the
        // selected frame it resizes; from a layer inside a frame the layer moves, with the
        // target box tinted and a blue line where it will land. Space or the middle button pans.
        let space = ui.input(|i| i.key_down(Key::Space));
        if resp.drag_started() {
            self.drag_frame = None;
            self.drop_spot = None;
            self.canvas_drag = CanvasDrag::Pan;
            let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or(rect.center());
            let middle = ui.input(|i| i.pointer.button_down(PointerButton::Middle));
            if !(middle || space || self.studio.is_some() || self.comment_mode) {
                self.canvas_drag = self.start_canvas_drag(&hits, snap, origin);
            }
        }
        if resp.dragged() {
            let d = resp.drag_delta();
            let z = self.zoom;
            match self.canvas_drag.clone() {
                CanvasDrag::Pan | CanvasDrag::None => {
                    self.glide = None;
                    self.pan += d;
                }
                CanvasDrag::Frames(ids) => {
                    if let Some(dd) = self.design_mut() {
                        for f in dd.frames.iter_mut().filter(|f| ids.contains(&f.id)) {
                            f.x += d.x / z;
                            f.y += d.y / z;
                        }
                    }
                }
                CanvasDrag::Resize { frame, hx, hy, start } => {
                    let o = ui.input(|i| i.pointer.press_origin());
                    let cur = ui.input(|i| i.pointer.interact_pos());
                    if let (Some(o), Some(c)) = (o, cur) {
                        let dv = (c - o) / z;
                        let [sx, sy, sw, sh] = start;
                        let (mut x, mut y, mut w, mut h) = (sx, sy, sw, sh);
                        if hx == 0.0 {
                            w = (sw - dv.x).max(MIN_FRAME);
                            x = sx + sw - w;
                        } else if hx == 1.0 {
                            w = (sw + dv.x).max(MIN_FRAME);
                        }
                        if hy == 0.0 {
                            h = (sh - dv.y).max(MIN_FRAME);
                            y = sy + sh - h;
                        } else if hy == 1.0 {
                            h = (sh + dv.y).max(MIN_FRAME);
                        }
                        if let Some(f) = self.design_mut().and_then(|dd| dd.frame_mut(frame)) {
                            f.x = x.round();
                            f.y = y.round();
                            f.w = w.round();
                            f.h = h.round();
                        }
                    }
                }
                CanvasDrag::Node { frame, node } => {
                    let pp = ui.input(|i| i.pointer.interact_pos());
                    self.drop_spot = None;
                    if let (Some(pp), Some(h)) = (pp, hits.iter().find(|h| h.frame == frame)) {
                        if let Some(f) = snap.frame(frame) {
                            let lp = pos2((pp.x - h.origin.x) / z, (pp.y - h.origin.y) / z);
                            if let Some((spot, target, line)) = canvas_drop_spot(&f.root, h, lp, node) {
                                self.drop_spot = Some(spot);
                                let tr = Rect::from_min_size(h.origin + target.min.to_vec2() * z, target.size() * z);
                                painter.rect_filled(tr, 0, p.select.gamma_multiply(0.14));
                                painter.rect_stroke(tr, 0, Stroke::new(1.5, p.select), StrokeKind::Inside);
                                if let Some((a, b)) = line {
                                    let a = h.origin + a.to_vec2() * z;
                                    let b = h.origin + b.to_vec2() * z;
                                    painter.line_segment([a, b], Stroke::new(3.0, p.select));
                                }
                            }
                        }
                        // the dragged layer's ghost under the pointer
                        let g = Rect::from_center_size(pp, vec2(22.0, 18.0));
                        painter.rect_filled(g, 4, Color32::from_rgb(0xC6, 0xDA, 0xF9));
                        painter.rect_stroke(g, 4, Stroke::new(1.0, Color32::from_rgb(0x6C, 0xA2, 0xF8)), StrokeKind::Inside);
                    }
                }
                CanvasDrag::Marquee(start) => {
                    if let Some(pp) = ui.input(|i| i.pointer.interact_pos()) {
                        let m = Rect::from_two_pos(start, pp);
                        // frames the rectangle touches light up while dragging
                        for h in hits.iter().filter(|h| h.frame_rect.intersects(m)) {
                            painter.rect_stroke(h.frame_rect, 0, Stroke::new(2.0, p.select), StrokeKind::Outside);
                        }
                        painter.rect_filled(m, 0, p.select.gamma_multiply(0.07));
                        painter.rect_stroke(m, 0, Stroke::new(1.0, Color32::from_rgb(0x75, 0xA8, 0xF6)), StrokeKind::Inside);
                    }
                }
            }
        }
        if resp.drag_stopped() {
            match std::mem::replace(&mut self.canvas_drag, CanvasDrag::None) {
                CanvasDrag::Frames(ids) => {
                    if let Some(dd) = self.design_mut() {
                        for f in dd.frames.iter_mut().filter(|f| ids.contains(&f.id)) {
                            f.x = f.x.round();
                            f.y = f.y.round();
                        }
                    }
                }
                CanvasDrag::Resize { frame, .. } => {
                    if let Some(f) = self.design_mut().and_then(|dd| dd.frame_mut(frame)) {
                        let same = device(&f.device).map(|dv| dv.w == f.w && dv.h == f.h).unwrap_or(false);
                        if !same {
                            f.device = "custom".into();
                        }
                    }
                }
                CanvasDrag::Node { node, .. } => {
                    if let Some(spot) = self.drop_spot.take() {
                        self.move_node(node, spot.parent, spot.index);
                    }
                }
                CanvasDrag::Marquee(start) => {
                    let end = ui.input(|i| i.pointer.interact_pos()).unwrap_or(start);
                    let m = Rect::from_two_pos(start, end);
                    let picked: Vec<u64> = hits.iter().filter(|h| h.frame_rect.intersects(m)).map(|h| h.frame).collect();
                    self.sel_node = None;
                    self.sel_frame = picked.first().copied();
                    self.extra_frames = picked.into_iter().skip(1).collect();
                }
                _ => {}
            }
            self.drop_spot = None;
        }

        // clicks
        let title_btn = resp
            .interact_pointer_pos()
            .filter(|_| resp.clicked())
            .and_then(|pp| self.title_buttons.iter().find_map(|(f, regen, shot)| if regen.contains(pp) { Some((*f, true)) } else if shot.contains(pp) { Some((*f, false)) } else { None }));
        if let Some((fid, regen)) = title_btn {
            self.sel_frame = Some(fid);
            self.sel_node = None;
            if regen {
                let ctx = ui.ctx().clone();
                self.regenerate_frame(&ctx, fid);
            } else {
                self.want.push(Action::ExportPng(false));
            }
        } else if resp.clicked() {
            let pp = resp.interact_pointer_pos().unwrap_or(rect.center());
            if self.comment_mode && self.studio.is_none() {
                let dpos = (pp - rect.min - self.pan) / self.zoom;
                let id = new_id();
                if let Some(d) = self.design_mut() {
                    d.comments.push(Comment { id, x: dpos.x, y: dpos.y, text: String::new() });
                }
                self.open_comment = Some(id);
            } else if let Some(c) = self.comment_at(snap, pp) {
                self.open_comment = Some(c);
            } else {
                self.inline_edit = None;
                self.extra_frames.clear();
                match hit_test(&hits, pp, self.zoom) {
                    Some((fid, node, cell)) => {
                        if self.studio.is_some() {
                            if let Some(c) = cell {
                                self.editing = Some(c);
                            }
                            self.sel_node = node;
                        } else {
                            let on_title = hits.iter().any(|h| h.frame == fid && h.title_rect.contains(pp));
                            self.sel_frame = Some(fid);
                            self.sel_node = if on_title { None } else { node };
                            self.scroll_layer = self.sel_node;
                        }
                    }
                    None => {
                        self.sel_node = None;
                        if self.studio.is_none() {
                            self.sel_frame = None;
                        }
                    }
                }
            }
        }
        if resp.double_clicked() {
            if let Some(pp) = resp.interact_pointer_pos() {
                if let Some((fid, Some(nid), _)) = hit_test(&hits, pp, self.zoom) {
                    let node = if self.studio.is_some() {
                        self.current_root().and_then(|r| r.find(nid)).cloned()
                    } else {
                        snap.frame(fid).and_then(|f| f.root.find(nid)).cloned()
                    };
                    if let Some(n) = node {
                        if matches!(n.kind, Kind::Text | Kind::Button | Kind::Chip | Kind::Badge | Kind::TextField) {
                            if let Some(r) = node_screen_rect(&hits, nid, self.zoom) {
                                self.inline_edit = Some((nid, n.props.text.clone(), r));
                                self.sel_node = Some(nid);
                            }
                        }
                    }
                }
            }
        }
        if resp.secondary_clicked() {
            if let Some(pp) = resp.interact_pointer_pos() {
                if let Some((fid, node, cell)) = hit_test(&hits, pp, self.zoom) {
                    if self.studio.is_none() {
                        self.sel_frame = Some(fid);
                    } else if let Some(c) = cell {
                        self.editing = Some(c);
                    }
                    self.sel_node = node;
                }
            }
        }
        resp.context_menu(|ui| self.node_menu(ui));

        // a layer dragged in the layers list: its landing box is outlined on the canvas
        if self.layer_drag.is_some() {
            if let Some(r) = self.drop_spot.and_then(|sp| node_screen_rect(&hits, sp.parent, self.zoom)) {
                painter.rect_filled(r, 0, p.select.gamma_multiply(0.10));
                painter.rect_stroke(r, 0, Stroke::new(2.0, p.select), StrokeKind::Inside);
            }
        }

        // selection outline
        if let Some(sel) = self.sel_node {
            if let Some(r) = node_screen_rect(&hits, sel, self.zoom) {
                // the original outlines a component instance in pink, other layers in blue
                let is_instance = self.current_root().and_then(|x| x.find(sel)).map(|n| n.kind == Kind::Instance).unwrap_or(false);
                let c = if is_instance { p.pink } else { p.select };
                painter.rect_stroke(r, 0, Stroke::new(1.5, c), StrokeKind::Outside);
            }
        }
        // the selected frame keeps its blue outline (capture: 2 px #2B6DF9)
        if self.studio.is_none() {
            for fid in self.extra_frames.clone() {
                if let Some(h) = hits.iter().find(|h| h.frame == fid) {
                    painter.rect_stroke(h.frame_rect, 0, Stroke::new(2.0, p.select), StrokeKind::Outside);
                }
            }
            // the frame under the pointer is outlined too (original: hover shows the outline)
            if self.canvas_drag == CanvasDrag::None {
                if let Some(h) = self.hover_frame.filter(|f| Some(*f) != self.sel_frame).and_then(|fid| hits.iter().find(|h| h.frame == fid)) {
                    painter.rect_stroke(h.frame_rect, 0, Stroke::new(2.0, p.select), StrokeKind::Outside);
                }
            }
            if let Some(h) = self.sel_frame.and_then(|fid| hits.iter().find(|h| h.frame == fid)) {
                painter.rect_stroke(h.frame_rect, 0, Stroke::new(2.0, p.select), StrokeKind::Outside);
                let resizing = matches!(self.canvas_drag, CanvasDrag::Resize { .. } | CanvasDrag::Frames(_));
                if self.sel_node.is_none() && self.extra_frames.is_empty() && !resizing {
                    // resize handles at the corners and side middles: 7 px white squares with a
                    // blue ring (capture shots/original/views/reopened3.png)
                    let r = h.frame_rect.expand(1.0);
                    for (x, y) in HANDLES {
                        let c = pos2(r.min.x + r.width() * x, r.min.y + r.height() * y);
                        let hr = Rect::from_center_size(c, vec2(7.0, 7.0));
                        painter.rect_filled(hr, 1, Color32::WHITE);
                        painter.rect_stroke(hr, 1, Stroke::new(1.5, p.select), StrokeKind::Inside);
                    }
                }
            }
        }

        // comment pins
        if self.studio.is_none() {
            for (i, c) in snap.comments.iter().enumerate() {
                let sp = rect.min + self.pan + vec2(c.x, c.y) * self.zoom;
                let center = sp + vec2(0.0, -14.0);
                painter.circle_filled(center, 12.0, p.accent);
                painter.circle_stroke(center, 12.0, Stroke::new(2.0, Color32::WHITE));
                painter.text(center, Align2::CENTER_CENTER, format!("{}", i + 1), kit::body(kit::SMALL_SIZE), Color32::WHITE);
            }
        }
        if self.comment_mode {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        } else if matches!(self.canvas_drag, CanvasDrag::Pan | CanvasDrag::Frames(_) | CanvasDrag::Node { .. }) && resp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if let CanvasDrag::Resize { hx, hy, .. } = self.canvas_drag {
            ui.ctx().set_cursor_icon(resize_cursor(hx, hy));
        } else if let Some(pp) = resp.hover_pos() {
            if let Some((hx, hy)) = self.handle_at(&hits, pp) {
                ui.ctx().set_cursor_icon(resize_cursor(hx, hy));
            } else if space {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            }
        }
        // the frame under the pointer, or the one hovered in the frames list
        self.hover_frame = self.list_hover_frame.take().or_else(|| {
            resp.hover_pos().and_then(|pp| hits.iter().rev().find(|h| h.frame_rect.contains(pp) || h.title_rect.contains(pp)).map(|h| h.frame))
        });

        // empty state
        if self.studio.is_none() && snap.frames.is_empty() {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Describe a screen below, or add a blank frame from the Frames list.",
                kit::body(kit::BODY_SIZE),
                p.weak,
            );
        }
    }

    /// Which drag a press at `origin` starts.
    fn start_canvas_drag(&mut self, hits: &[Hit], snap: &Design, origin: egui::Pos2) -> CanvasDrag {
        if let Some((hx, hy)) = self.handle_at(hits, origin) {
            if let Some(f) = self.sel_frame.and_then(|f| snap.frame(f)) {
                return CanvasDrag::Resize { frame: f.id, hx, hy, start: [f.x, f.y, f.w, f.h] };
            }
        }
        for h in hits.iter().rev() {
            if h.title_rect.contains(origin) {
                let mut ids = self.selected_frames();
                if !ids.contains(&h.frame) {
                    ids = vec![h.frame];
                    self.extra_frames.clear();
                    self.sel_frame = Some(h.frame);
                }
                self.sel_node = None;
                return CanvasDrag::Frames(ids);
            }
            if h.frame_rect.contains(origin) {
                let root_id = snap.frame(h.frame).map(|f| f.root.id);
                let node = hit_test(hits, origin, self.zoom).and_then(|x| x.1);
                self.extra_frames.clear();
                self.sel_frame = Some(h.frame);
                match node {
                    Some(n) if Some(n) != root_id => {
                        self.sel_node = Some(n);
                        return CanvasDrag::Node { frame: h.frame, node: n };
                    }
                    _ => {
                        self.sel_node = None;
                        return CanvasDrag::Frames(vec![h.frame]);
                    }
                }
            }
        }
        CanvasDrag::Marquee(origin)
    }

    /// The resize handle of the (single) selected frame under a screen point.
    fn handle_at(&self, hits: &[Hit], pp: egui::Pos2) -> Option<(f32, f32)> {
        if self.studio.is_some() || self.sel_node.is_some() || !self.extra_frames.is_empty() {
            return None;
        }
        let h = hits.iter().find(|h| Some(h.frame) == self.sel_frame)?;
        let r = h.frame_rect.expand(1.0);
        for (x, y) in HANDLES {
            let c = pos2(r.min.x + r.width() * x, r.min.y + r.height() * y);
            if Rect::from_center_size(c, vec2(12.0, 12.0)).contains(pp) {
                return Some((x, y));
            }
        }
        None
    }

    fn comment_at(&self, snap: &Design, pp: egui::Pos2) -> Option<u64> {
        if self.studio.is_some() {
            return None;
        }
        for c in &snap.comments {
            let sp = self.canvas_rect.min + self.pan + vec2(c.x, c.y) * self.zoom + vec2(0.0, -14.0);
            if sp.distance(pp) < 13.0 {
                return Some(c.id);
            }
        }
        None
    }

    fn frames_canvas(&mut self, painter: &Painter, rect: Rect, snap: &Design) -> Vec<Hit> {
        let p = pal(self.settings.dark_ui);
        let z = self.zoom;
        let mut hits = Vec::new();
        self.title_buttons.clear();
        let now = painter.ctx().input(|i| i.time);
        let busy = self.busy_frames();
        let mut animating = false;
        for f in &snap.frames {
            let origin = rect.min + self.pan + vec2(f.x, f.y) * z;
            let fr = Rect::from_min_size(origin, vec2(f.w, f.h) * z);
            // frame title: 13 px above the frame, blue when selected, with the export and
            // regenerate icons at the right of the selected frame (capture of the original)
            let title_font = kit::body(kit::BODY_SIZE);
            let selected = self.sel_frame == Some(f.id);
            // selected, also selected (selection rectangle) or under the pointer: blue title
            // with the picture / regenerate icons (original's hover and selection look)
            let lit = selected || self.extra_frames.contains(&f.id) || self.hover_frame == Some(f.id);
            let moving = matches!(&self.canvas_drag, CanvasDrag::Frames(ids) if ids.contains(&f.id));
            let tc = if lit { p.title_sel } else { p.weak };
            let tg = painter.layout_no_wrap(f.name.clone(), title_font.clone(), tc);
            let title_rect = Rect::from_min_size(origin - vec2(0.0, tg.size().y + 9.0), vec2(fr.width().max(tg.size().x), tg.size().y + 6.0));
            if !fr.expand(40.0).intersects(rect) {
                hits.push(Hit { frame: f.id, frame_rect: fr, title_rect, origin, nodes: vec![], cell: None });
                continue;
            }
            if moving {
                // while a frame is dragged its title sits on a light lilac label (capture b_mid2)
                let lr = Rect::from_min_size(title_rect.min - vec2(4.0, 2.0), vec2(fr.width().min(tg.size().x + 120.0).max(tg.size().x + 8.0), tg.size().y + 6.0));
                painter.rect_filled(lr, 2, Color32::from_rgb(0xE0, 0xE0, 0xEE));
            }
            painter.galley(title_rect.min, tg, tc);
            if lit && fr.width() > 90.0 {
                let y = title_rect.center().y - 2.0;
                let regen = Rect::from_center_size(pos2(fr.max.x - 12.0, y), vec2(18.0, 18.0));
                let shot = Rect::from_center_size(pos2(fr.max.x - 38.0, y), vec2(18.0, 18.0));
                icons::paint(painter, regen.shrink(2.0), Ic::Regenerate, p.weak);
                icons::paint(painter, shot.shrink(2.0), Ic::Image, p.weak);
                self.title_buttons.push((f.id, regen, shot));
            }
            if f.pending {
                // the agent is still making this screen: the original's pulsing skeleton
                let born = *self.skel_born.entry(f.id).or_insert(now);
                paint_skeleton(&painter.with_clip_rect(rect), fr, z, &f.name, f.w, f.h, now - born, self.settings.dark_ui);
                animating = true;
                hits.push(Hit { frame: f.id, frame_rect: fr, title_rect, origin, nodes: vec![], cell: None });
                continue;
            }
            let clip_r = fr.intersect(rect);
            let clip = painter.with_clip_rect(clip_r);
            let expanded = layout::expand(&f.root, &snap.components);
            let paint = Paint { painter: &clip, origin, zoom: z, theme: &snap.theme, dark: snap.dark, photos: &self.photos };
            let laid = crate::render::paint_frame(&paint, &expanded, vec2(f.w, f.h));
            // a frame (or one of its layers) the agent is changing
            for (bf, bn, running) in busy.iter().filter(|b| b.0 == f.id) {
                let area = match bn {
                    Some(nid) if *nid != f.root.id => laid
                        .iter()
                        .find(|l| l.node.id == *nid)
                        .map(|l| Rect::from_min_size(origin + l.rect.min.to_vec2() * z, l.rect.size() * z))
                        .unwrap_or(fr),
                    _ => fr,
                };
                let _ = bf;
                paint_regenerating(&clip, area, fr, now, *running);
                animating = true;
            }
            let nodes: Vec<(u64, u64, Rect)> = laid.iter().map(|l| (l.pick, l.node.id, l.rect)).collect();
            if selected {
                self.last_rects = nodes.iter().filter(|n| n.1 != 0).map(|n| (n.1, n.2)).collect();
            }
            hits.push(Hit { frame: f.id, frame_rect: fr, title_rect, origin, nodes, cell: None });
        }
        if animating {
            painter.ctx().request_repaint();
        }
        hits
    }

    fn studio_canvas(&mut self, painter: &Painter, rect: Rect, snap: &Design, cid: u64) -> Vec<Hit> {
        let p = pal(self.settings.dark_ui);
        let z = self.zoom;
        let mut hits = Vec::new();
        let Some(comp) = snap.component(cid) else { return hits };
        let cx = Cx { painter, theme: &snap.theme };
        let pan = self.pan;
        let to_screen = |x: f32, y: f32| rect.min + pan + vec2(x, y) * z;
        let has_bg = !comp.root.props.fill.is_empty();
        let card_pad = if has_bg { 0.0 } else { 28.0 };
        let mut y = 0.0f32;
        let mut max_w = 600.0f32;
        let mut rects = std::collections::HashMap::new();

        let groups: Vec<(Option<usize>, String, Vec<(usize, String, bool)>)> = if comp.axes.is_empty() {
            vec![(None, "Base".to_string(), vec![(0, "default".to_string(), true)])]
        } else {
            comp.axes
                .iter()
                .enumerate()
                .map(|(ai, a)| (Some(ai), a.name.clone(), a.options.iter().enumerate().map(|(oi, o)| (oi, o.clone(), oi == a.default)).collect()))
                .collect()
        };

        for (axis, gname, opts) in groups {
            // group label chip
            let lg = painter.layout_no_wrap(gname.clone(), crate::icons::ui_font(11.0 * z.max(0.6), 400), p.text);
            let lpos = to_screen(0.0, y);
            let lr = Rect::from_min_size(lpos, lg.size() + vec2(12.0, 6.0));
            painter.rect_filled(lr, 3, if self.settings.dark_ui { Color32::from_gray(50) } else { Color32::from_gray(222) });
            painter.galley(lr.min + vec2(6.0, 3.0), lg, p.text);
            y += 34.0;
            let top = y;
            let mut x = 16.0f32;
            let mut tallest = 0.0f32;
            for (oi, oname, is_default) in opts {
                let mut choice = comp.default_choice();
                if let Some(ai) = axis {
                    choice[ai] = oi;
                }
                let resolved = layout::expand(&comp.resolve(&choice, &[]), &snap.components);
                let (laid, size) = layout::layout_hug(&resolved, 560.0, &cx);
                // option label
                let editing = match (axis, self.editing) {
                    (Some(ai), Some(e)) => e == (ai, oi),
                    (None, _) => true,
                    _ => false,
                };
                let lpos = to_screen(x, y + 10.0);
                let lc = if editing { p.accent } else { p.weak };
                let lgal = painter.layout_no_wrap(oname.clone(), crate::icons::ui_font(11.0 * z.max(0.6), 400), lc);
                let lw = lgal.size().x;
                if editing {
                    painter.rect_filled(Rect::from_min_size(lpos - vec2(4.0, 2.0), lgal.size() + vec2(8.0, 4.0)), 3, p.accent.gamma_multiply(0.12));
                }
                painter.galley(lpos, lgal, lc);
                if is_default && axis.is_some() {
                    let bpos = lpos + vec2(lw + 8.0, -1.0);
                    let bg = painter.layout_no_wrap("default".into(), crate::icons::ui_font(10.0 * z.max(0.6), 400), Color32::WHITE);
                    let br = Rect::from_min_size(bpos, bg.size() + vec2(8.0, 3.0));
                    painter.rect_filled(br, 3, Color32::from_gray(70));
                    painter.galley(br.min + vec2(4.0, 1.5), bg, Color32::WHITE);
                }
                let card = Rect::from_min_size(pos2(x, y + 34.0), size + vec2(card_pad * 2.0, card_pad * 2.0));
                let card_s = Rect::from_min_size(to_screen(card.min.x, card.min.y), card.size() * z);
                if !has_bg {
                    painter.rect_filled(card_s, CornerRadius::same((10.0 * z).min(255.0) as u8), frame_background(&snap.theme, snap.dark));
                    painter.rect_stroke(card_s, CornerRadius::same((10.0 * z).min(255.0) as u8), Stroke::new(1.0, p.border), StrokeKind::Inside);
                }
                let origin = to_screen(card.min.x + card_pad, card.min.y + card_pad);
                paint_nodes(&Paint { painter, origin, zoom: z, theme: &snap.theme, dark: snap.dark, photos: &self.photos }, &laid);
                let nodes: Vec<(u64, u64, egui::Rect)> = laid.iter().map(|l| (l.pick, l.node.id, l.rect)).collect();
                if editing {
                    for n in &nodes {
                        if n.1 != 0 {
                            rects.insert(n.1, n.2);
                        }
                    }
                }
                hits.push(Hit {
                    frame: cid,
                    frame_rect: card_s,
                    title_rect: Rect::NOTHING,
                    origin,
                    nodes,
                    cell: axis.map(|ai| (ai, oi)),
                });
                x += card.width() + 32.0;
                tallest = tallest.max(card.height() + 34.0);
            }
            let group = Rect::from_min_max(to_screen(0.0, top), to_screen(x - 16.0, top + tallest + 16.0));
            dashed_rect(painter, group, p.weak.gamma_multiply(0.5));
            max_w = max_w.max(x);
            y = top + tallest + 16.0 + 32.0;
        }
        // Add variant / Add toggle bars
        for (i, label) in ["+  Add variant", "+  Add toggle"].iter().enumerate() {
            let r = Rect::from_min_size(to_screen(0.0, y + i as f32 * 46.0), vec2(max_w, 36.0) * z);
            let hovered = painter.ctx().pointer_hover_pos().map(|pp| r.contains(pp)).unwrap_or(false);
            let fill = if hovered { p.border } else { p.hover };
            painter.rect_filled(r, CornerRadius::same((8.0 * z).min(255.0) as u8), fill);
            painter.text(r.center(), Align2::CENTER_CENTER, *label, crate::icons::ui_font(12.0 * z.max(0.7), 400), p.weak);
            let clicked = painter.ctx().input(|inp| inp.pointer.primary_clicked()) && hovered && rect.contains(r.center());
            if clicked {
                let n = comp.axes.len() + 1;
                let axis = if i == 0 {
                    Axis { name: format!("Variant {}", n), options: vec!["default".into(), "alt".into()], default: 0, toggle: false }
                } else {
                    Axis { name: format!("Toggle {}", n), options: vec!["false".into(), "true".into()], default: 1, toggle: true }
                };
                if let Some(c) = self.design_mut().and_then(|d| d.component_mut(cid)) {
                    c.axes.push(axis);
                    let ai = c.axes.len() - 1;
                    let def = c.axes[ai].default;
                    self.editing = Some((ai, 1 - def.min(1)));
                }
            }
        }
        self.last_rects = rects;
        // the cell being edited answers first for selection outlines
        if let Some(e) = self.editing {
            if let Some(i) = hits.iter().position(|h| h.cell == Some(e)) {
                let h = hits.remove(i);
                hits.push(h);
            }
        }
        hits
    }

    fn node_menu(&mut self, ui: &mut Ui) {
        ui.set_min_width(190.0);
        let has_node = self.sel_node.is_some();
        if self.studio.is_none() && !has_node {
            if ui.button("Duplicate Frame   ⌘D").clicked() {
                self.want.push(Action::Duplicate);
                ui.close();
            }
            if ui.button("Delete Frame").clicked() {
                self.want.push(Action::Delete);
                ui.close();
            }
            if ui.button("Export as PNG").clicked() {
                self.want.push(Action::ExportPng(false));
                ui.close();
            }
            if ui.button("Focus Frame").clicked() {
                self.want.push(Action::FitSelection);
                ui.close();
            }
            return;
        }
        for (label, a) in [
            ("Copy            ⌘C", Action::Copy),
            ("Cut             ⌘X", Action::Cut),
            ("Duplicate       ⌘D", Action::Duplicate),
            ("Delete          ⌫", Action::Delete),
        ] {
            if ui.button(label).clicked() {
                self.want.push(a);
                ui.close();
            }
        }
        if self.clipboard.is_some() && ui.button("Paste Into").clicked() {
            let txt = self.clipboard.as_ref().and_then(|c| serde_json::to_string(c).ok()).map(|t| format!("SCREENDESIGNER:{}", t));
            if let Some(t) = txt {
                self.want.push(Action::PasteJson(t));
            }
            ui.close();
        }
        ui.separator();
        if ui.button("Wrap in Row").clicked() {
            self.want.push(Action::WrapIn(Kind::Row));
            ui.close();
        }
        if ui.button("Wrap in Column").clicked() {
            self.want.push(Action::WrapIn(Kind::Column));
            ui.close();
        }
        if ui.button("Wrap in Container").clicked() {
            self.want.push(Action::WrapIn(Kind::Container));
            ui.close();
        }
        if ui.button("Move Up").clicked() {
            self.want.push(Action::MoveSibling(-1));
            ui.close();
        }
        if ui.button("Move Down").clicked() {
            self.want.push(Action::MoveSibling(1));
            ui.close();
        }
        if self.studio.is_none() {
            ui.separator();
            if ui.button("Create Component").clicked() {
                self.want.push(Action::CreateComponent);
                ui.close();
            }
        }
        ui.separator();
        if ui.button("Copy Node DSL").clicked() {
            self.want.push(Action::CopyDsl);
            ui.close();
        }
    }

    // ------------------------------------------------------------ prompt box

    /// Prompt box as captured from the original: 578 × 92 px, centred 24 px above the bottom,
    /// "+" button, phone / desktop toggle, context chips, microphone and send button.
    pub fn prompt_bar(&mut self, ctx: &Context, snap: &Design) {
        let p = pal(self.settings.dark_ui);
        let cr = self.canvas_rect;
        let mut w = (cr.width() - 48.0).clamp(300.0, 578.0);
        // keep clear of the minimap at the bottom right (157 px wide, 13 px from the edge)
        if self.studio.is_none() && !snap.frames.is_empty() {
            let room = 2.0 * (cr.max.x - 13.0 - 157.0 - 10.0 - cr.center().x);
            w = w.min(room).max(300.0);
        }
        let pos = pos2(cr.center().x - w / 2.0, cr.max.y - 24.0 - 92.0);
        let frame_name = self.sel_frame.and_then(|f| snap.frame(f)).map(|f| f.name.clone());
        let node = self.sel_node.and_then(|n| self.current_root().and_then(|r| r.find(n))).cloned();
        let comp_name = self.studio.and_then(|c| snap.component(c)).map(|c| c.name.clone());
        // the original names a component instance as @snake_case
        let node_tag = node.as_ref().map(|n| {
            if n.kind == Kind::Instance {
                format!("@{}", n.name.to_lowercase().replace(' ', "_"))
            } else {
                n.name.clone()
            }
        });
        let n_frames = self.selected_frames().len();
        let hint = match (&comp_name, &frame_name, &node_tag) {
            (None, Some(_), None) if n_frames > 1 => format!("Describe changes to apply to {} frames...", n_frames),
            (Some(c), _, Some(n)) => format!("Describe changes to {} / {}...", c, n),
            (Some(c), _, None) => format!("Describe changes to {}...", c),
            (None, Some(f), Some(n)) => format!("Describe changes to {} / {}...", f, n),
            (None, Some(f), None) => format!("Describe changes to {}...", f),
            _ => "Describe a new screen to add or click a frame to edit...".to_string(),
        };
        let mut submit = false;
        let style = self.ui_style();
        egui::Area::new(Id::new("design_prompt_bar"))
            .fixed_pos(pos)
            .order(egui::Order::Middle)
            .show(ctx, |ui| {
                ui.set_style(style);
                // Build's floating card: the panel colour, its border, radius 12
                egui::Frame::new()
                    .fill(p.panel)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(fullapp_kit::chrome::PANEL_RADIUS)
                    .inner_margin(egui::Margin { left: 14, right: 10, top: 12, bottom: 10 })
                    .show(ui, |ui| {
                        ui.set_width(w - 24.0);
                        let te = egui::TextEdit::multiline(&mut self.prompt)
                            .hint_text(RichText::new(hint).font(kit::body(kit::BODY_SIZE)).color(p.weak))
                            .font(kit::body(kit::BODY_SIZE))
                            .desired_rows(1)
                            .frame(false)
                            .desired_width(f32::INFINITY)
                            .return_key(Some(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter)));
                        let r = ui.add(te);
                        if r.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            submit = true;
                        }
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let plus = crate::ui_left::icon_button(ui, "plus", "Add");
                            egui::Popup::menu(&plus).show(|ui| {
                                if ui.button("New Blank Frame").clicked() {
                                    self.want.push(Action::NewBlankFrame);
                                    ui.close();
                                }
                                if ui.button("Generate an app…").clicked() {
                                    self.show_generation = true;
                                    ui.close();
                                }
                                if ui.button("Browse recent edit prompts").clicked() {
                                    self.history_open = true;
                                    ui.close();
                                }
                            });
                            // phone / desktop: Build's segmented icons
                            let font = crate::ui_left::glyph_font(15.0);
                            let options = [(icons::lucide_char("smartphone"), font.clone(), "Mobile"), (icons::lucide_char("monitor"), font, "Desktop")];
                            let picked = ui.allocate_ui(vec2(70.0, kit::FIELD_HEIGHT), |ui| {
                                ui.set_width(70.0);
                                kit::segmented_icons(ui, "devtoggle", &options, self.generation_desktop as usize)
                            }).inner;
                            if let Some(i) = picked {
                                self.generation_desktop = i == 1;
                            }
                            let chip = |ui: &mut Ui, ic: Ic, t: &str| {
                                egui::Frame::new()
                                    .fill(p.band)
                                    .corner_radius(fullapp_kit::chrome::CONTROL_RADIUS)
                                    .inner_margin(egui::Margin::symmetric(8, 6))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 4.0;
                                            let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                                            match ic {
                                                Ic::Phone => icons::lucide(ui.painter(), r.center(), 12.0, "smartphone", p.weak),
                                                _ => icons::paint(ui.painter(), r, ic, p.weak),
                                            }
                                            // long names are cut so the generation picker keeps its place
                                            let short: String = if t.chars().count() > 16 { t.chars().take(15).collect::<String>() + "…" } else { t.to_string() };
                                            ui.label(RichText::new(short).size(kit::LABEL_SIZE).color(p.weak)).on_hover_text(t);
                                        });
                                    });
                            };
                            if let Some(c) = &comp_name {
                                chip(ui, Ic::Diamond, c);
                            } else if let (Some(f), true) = (&frame_name, n_frames <= 1) {
                                // several frames selected: no chip (original, capture m_after)
                                chip(ui, Ic::Phone, f);
                            }
                            if let (Some(n), Some(t)) = (&node, &node_tag) {
                                let ic = if n.kind == Kind::Instance { Ic::Diamond } else { Ic::Frame };
                                chip(ui, ic, t);
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                // send: Build's accent button once there is a prompt
                                let (sr, sresp) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
                                let has = !self.prompt.trim().is_empty();
                                let fill = if !has { p.band } else if sresp.hovered() { fullapp_kit::chrome::ACCENT_HI } else { p.dark_button };
                                ui.painter().rect_filled(sr, kit::FIELD_RADIUS, fill);
                                icons::lucide(ui.painter(), sr.center(), 16.0, "arrow-up", if has { p.dark_button_text } else { p.weak });
                                if sresp.on_hover_text("Send").clicked() {
                                    submit = true;
                                }
                                let (mr, mresp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
                                icons::lucide(ui.painter(), mr.center(), 16.0, "mic", p.faint);
                                mresp.on_hover_text("Voice input is not available in this version");
                                // what generates (Claude Code / Codex and their model), at the bottom
                                self.agent_chip(ui);
                            });
                        });
                    });
            });
        if submit {
            self.submit_prompt(ctx);
        }
        if self.studio.is_some() {
            let gpos = pos2(cr.min.x + 14.0, cr.max.y - 44.0);
            egui::Area::new(Id::new("design_studio_guide")).fixed_pos(gpos).show(ctx, |ui| {
                ui.set_style(self.ui_style());
                // Build's floating pill
                let font = kit::bold(kit::SECTION_SIZE);
                let tw = ui.painter().layout_no_wrap("Studio Guide".into(), font.clone(), p.text).size().x;
                let (pill, _) = ui.allocate_exact_size(vec2(tw + 32.0, crate::ui_toolbar::PILL_H), Sense::hover());
                kit::pill(ui, pill);
                let r = kit::pill_button(ui, pill.shrink(4.0), Id::new("design_studio_guide_button"), "Studio Guide", font);
                egui::Popup::menu(&r).show(|ui| {
                    ui.set_max_width(300.0);
                    ui.label(RichText::new("Variants & toggles").font(kit::bold(kit::SECTION_SIZE)));
                    ui.label("Each dashed group is one variant axis. Click a cell to edit that option: changes on a non-default option are stored as overrides, changes on the default option edit the base component.");
                    ui.label("Use “Add variant” for a choice between several options and “Add toggle” for an on/off state. Parameters in braces, like {name}, are filled from the preview values.");
                });
            });
        }
    }
}

pub fn dashed_rect(painter: &Painter, r: Rect, c: Color32) {
    let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    painter.extend(Shape::dashed_line(&pts, Stroke::new(1.0, c), 5.0, 4.0));
}

#[allow(dead_code)]
fn draw_selection(painter: &Painter, r: Rect, c: Color32) {
    painter.rect_stroke(r, 0, Stroke::new(1.5, c), StrokeKind::Outside);
    for pnt in [
        pos2(r.center().x, r.min.y - 10.0),
        pos2(r.center().x, r.max.y + 10.0),
        pos2(r.min.x - 10.0, r.center().y),
        pos2(r.max.x + 10.0, r.center().y),
    ] {
        painter.circle_filled(pnt, 3.2, c);
    }
}

/// The eight resize handles of a selected frame (corners and side middles).
const HANDLES: [(f32, f32); 8] = [(0.0, 0.0), (0.5, 0.0), (1.0, 0.0), (0.0, 0.5), (1.0, 0.5), (0.0, 1.0), (0.5, 1.0), (1.0, 1.0)];
/// Smallest frame a resize leaves (rebuild's choice).
const MIN_FRAME: f32 = 40.0;

fn resize_cursor(hx: f32, hy: f32) -> egui::CursorIcon {
    use egui::CursorIcon::*;
    match (hx, hy) {
        (0.5, _) => ResizeVertical,
        (_, 0.5) => ResizeHorizontal,
        (0.0, 0.0) | (1.0, 1.0) => ResizeNwSe,
        _ => ResizeNeSw,
    }
}

/// Where a layer dragged over a frame would land: the deepest Column, Row, Wrap, Stack or
/// empty Container under the point (never the dragged layer itself, its insides or a
/// component's insides), the child index before which it goes, the target box and the
/// insertion line, all in frame coordinates.
pub fn canvas_drop_spot(root: &Node, h: &Hit, lp: egui::Pos2, dragged: u64) -> Option<(DropSpot, Rect, Option<(egui::Pos2, egui::Pos2)>)> {
    let rects: std::collections::HashMap<u64, Rect> = h.nodes.iter().filter(|n| n.1 != 0).map(|n| (n.1, n.2)).collect();
    fn visit(
        n: &Node,
        rects: &std::collections::HashMap<u64, Rect>,
        lp: egui::Pos2,
        dragged: u64,
    ) -> Option<(DropSpot, Rect, Option<(egui::Pos2, egui::Pos2)>)> {
        if n.id == dragged || n.kind == Kind::Instance || !n.props.visible {
            return None;
        }
        let r = *rects.get(&n.id)?;
        if !r.contains(lp) {
            return None;
        }
        for c in &n.children {
            if let Some(x) = visit(c, rects, lp, dragged) {
                return Some(x);
            }
        }
        let accepts = matches!(n.kind, Kind::Column | Kind::Row | Kind::Wrap | Kind::Stack)
            || (n.kind == Kind::Container && n.children.is_empty());
        if !accepts {
            return None;
        }
        let kids: Vec<(usize, Rect)> = n
            .children
            .iter()
            .enumerate()
            .filter(|(_, c)| c.id != dragged && c.props.visible)
            .filter_map(|(i, c)| rects.get(&c.id).map(|r| (i, *r)))
            .collect();
        let inner = Rect::from_min_max(
            pos2(r.min.x + n.props.padding[0], r.min.y + n.props.padding[1]),
            pos2(r.max.x - n.props.padding[2], r.max.y - n.props.padding[3]),
        );
        let (index, line) = match n.kind {
            Kind::Column => {
                let after = kids.iter().find(|(_, cr)| cr.center().y > lp.y);
                match after {
                    Some((i, cr)) => {
                        let prev = kids.iter().rev().find(|(j, _)| j < i).map(|(_, p)| p.max.y);
                        let y = prev.map(|py| (py + cr.min.y) / 2.0).unwrap_or(cr.min.y);
                        (*i, Some((pos2(inner.min.x, y), pos2(inner.max.x, y))))
                    }
                    None => {
                        let y = kids.last().map(|(_, cr)| cr.max.y).unwrap_or(inner.min.y);
                        (n.children.len(), Some((pos2(inner.min.x, y), pos2(inner.max.x, y))))
                    }
                }
            }
            Kind::Row | Kind::Wrap => {
                let after = kids.iter().find(|(_, cr)| lp.y < cr.min.y || (lp.y <= cr.max.y && cr.center().x > lp.x));
                match after {
                    Some((i, cr)) => {
                        let prev = kids.iter().rev().find(|(j, pr)| j < i && (pr.center().y - cr.center().y).abs() < cr.height()).map(|(_, p)| p.max.x);
                        let x = prev.map(|px| (px + cr.min.x) / 2.0).unwrap_or(cr.min.x);
                        (*i, Some((pos2(x, cr.min.y), pos2(x, cr.max.y))))
                    }
                    None => {
                        let line = kids.last().map(|(_, cr)| (pos2(cr.max.x, cr.min.y), pos2(cr.max.x, cr.max.y)));
                        (n.children.len(), line)
                    }
                }
            }
            _ => (n.children.len(), None),
        };
        Some((DropSpot { parent: n.id, index }, r, line))
    }
    visit(root, &rects, lp, dragged)
}

/// Topmost node under a screen point → (frame or component id, node id, studio cell).
pub fn hit_test(hits: &[Hit], pp: egui::Pos2, zoom: f32) -> Option<(u64, Option<u64>, Option<(usize, usize)>)> {
    for h in hits.iter().rev() {
        if h.title_rect.contains(pp) {
            return Some((h.frame, None, h.cell));
        }
        if !h.frame_rect.contains(pp) {
            continue;
        }
        let local = (pp - h.origin) / zoom;
        let lp = pos2(local.x, local.y);
        let mut found = None;
        for (pick, _, r) in h.nodes.iter() {
            if r.contains(lp) {
                found = Some(*pick);
            }
        }
        return Some((h.frame, found, h.cell));
    }
    None
}

pub fn node_screen_rect(hits: &[Hit], id: u64, zoom: f32) -> Option<Rect> {
    for h in hits.iter().rev() {
        // in the studio, prefer the cell being edited (last match wins otherwise)
        if let Some((_, _, r)) = h.nodes.iter().find(|n| n.1 == id) {
            return Some(Rect::from_min_size(h.origin + r.min.to_vec2() * zoom, r.size() * zoom));
        }
    }
    None
}

// ---------------------------------------------------------------- generation animations

/// Skeleton entry (filmed on the original at 60 fps): the card grows from 90 % to full
/// size, decelerating, while it fades in.
pub const SKELETON_ENTER_SECS: f64 = 0.40;
pub const SKELETON_FADE_SECS: f64 = 0.36;
pub const SKELETON_START_SCALE: f32 = 0.90;
/// Then its blocks breathe: full grey, to 30 % and back, 1.5 s each way, eased; the first
/// lightening starts 0.7 s after it appeared.
pub const SKELETON_PULSE_HALF: f64 = 1.5;
pub const SKELETON_PULSE_DELAY: f64 = 0.7;
pub const SKELETON_PULSE_MIN: f32 = 0.30;

/// How strongly the skeleton's blocks show `t` seconds after it appeared (1 = full grey).
pub fn skeleton_pulse(t: f64) -> f32 {
    let u = t - SKELETON_PULSE_DELAY;
    if u <= 0.0 {
        return 1.0;
    }
    let phase = (u % (2.0 * SKELETON_PULSE_HALF)) / SKELETON_PULSE_HALF;
    let tri = if phase <= 1.0 { phase } else { 2.0 - phase };
    let e = (1.0 - (std::f64::consts::PI * tri).cos()) / 2.0;
    1.0 - (1.0 - SKELETON_PULSE_MIN) * e as f32
}

/// The card's scale and opacity `t` seconds after it appeared.
pub fn skeleton_entry(t: f64) -> (f32, f32) {
    let k = (t / SKELETON_ENTER_SECS).clamp(0.0, 1.0) as f32;
    let eased = 1.0 - (1.0 - k) * (1.0 - k);
    let scale = SKELETON_START_SCALE + (1.0 - SKELETON_START_SCALE) * eased;
    let alpha = (t / SKELETON_FADE_SECS).clamp(0.0, 1.0) as f32;
    (scale, alpha)
}

/// Blocks of the original's frame skeleton, in frame units (measured on a 440 × 956 frame
/// at 73 %): a header bar, a large picture block, two text lines (the second half as
/// long), two buttons side by side and a bar at the bottom.
pub fn skeleton_blocks(w: f32, h: f32) -> Vec<Rect> {
    let inner = (w - 32.0).max(8.0);
    let half = ((w - 44.0) / 2.0).max(4.0);
    let mut out = vec![
        Rect::from_min_size(pos2(16.0, 52.0), vec2(inner, 42.0)),
        Rect::from_min_size(pos2(16.0, 120.0), vec2(inner, 178.0)),
        Rect::from_min_size(pos2(16.0, 316.0), vec2(inner, 16.0)),
        Rect::from_min_size(pos2(16.0, 340.0), vec2(inner * 0.49, 16.0)),
        Rect::from_min_size(pos2(16.0, 380.0), vec2(half, 46.0)),
        Rect::from_min_size(pos2(16.0 + half + 12.0, 380.0), vec2(half, 46.0)),
    ];
    if h > 560.0 {
        out.push(Rect::from_min_size(pos2(16.0, h - 79.0), vec2(inner, 44.0)));
    }
    out.retain(|r| r.max.y <= h - 8.0);
    out
}

/// Draw a skeleton frame `t` seconds after it appeared: its card, the screen's name in
/// light grey and the breathing blocks.
#[allow(clippy::too_many_arguments)]
pub fn paint_skeleton(painter: &Painter, fr: Rect, z: f32, name: &str, w: f32, h: f32, t: f64, dark_ui: bool) {
    let (scale, alpha) = skeleton_entry(t);
    let card = Rect::from_center_size(fr.center(), fr.size() * scale);
    let (card_c, block_c, label_c) = if dark_ui {
        (Color32::from_gray(0x24), Color32::from_gray(0x3A), Color32::from_gray(0x55))
    } else {
        // card #FCFCFC, blocks #E3E3E3, name #CECECE (pixels of the original)
        (Color32::from_gray(0xFC), Color32::from_gray(0xE3), Color32::from_gray(0xCE))
    };
    painter.rect_filled(card, 0, card_c.gamma_multiply(alpha));
    let pulse = skeleton_pulse(t);
    let k = z * scale;
    let at = |x: f32, y: f32| card.min + vec2(x, y) * k;
    let fade = |c: Color32| {
        let a = pulse;
        Color32::from_rgb(
            (card_c.r() as f32 + (c.r() as f32 - card_c.r() as f32) * a) as u8,
            (card_c.g() as f32 + (c.g() as f32 - card_c.g() as f32) * a) as u8,
            (card_c.b() as f32 + (c.b() as f32 - card_c.b() as f32) * a) as u8,
        )
        .gamma_multiply(alpha)
    };
    if k * 13.0 >= 4.0 {
        painter.text(at(16.0, 18.0), Align2::LEFT_TOP, name, icons::ui_font(13.0 * k, 400), fade(label_c));
    }
    let radius = CornerRadius::same((8.0 * k).clamp(0.0, 255.0) as u8);
    for b in skeleton_blocks(w, h) {
        let r = Rect::from_min_max(at(b.min.x, b.min.y), at(b.max.x, b.max.y));
        painter.rect_filled(r, radius, fade(block_c));
    }
}

/// A frame or layer the agent is changing: a breathing white veil and a dark
/// "Regenerating..." label with a spinner (the original's RegeneratingOverlay; queued
/// changes say "Waiting..."). Look estimated: not filmed.
pub fn paint_regenerating(painter: &Painter, area: Rect, frame: Rect, now: f64, running: bool) {
    let pulse = skeleton_pulse(now % (2.0 * SKELETON_PULSE_HALF) + SKELETON_PULSE_DELAY);
    let veil = if running { 0.30 + 0.30 * (1.0 - pulse) / (1.0 - SKELETON_PULSE_MIN) } else { 0.25 };
    painter.rect_filled(area, 0, Color32::from_white_alpha((veil * 255.0) as u8));
    if area != frame {
        painter.rect_stroke(area, 0, Stroke::new(1.5, Color32::from_rgb(0x4F, 0x46, 0xE5)), StrokeKind::Outside);
    }
    let text = if running { "Regenerating..." } else { "Waiting..." };
    let galley = painter.layout_no_wrap(text.to_string(), kit::semibold(kit::LABEL_SIZE), Color32::WHITE);
    let spin = if running { 18.0 } else { 0.0 };
    let size = vec2(galley.size().x + 24.0 + spin, 28.0);
    let visible = area.intersect(painter.clip_rect());
    if visible.width() < size.x || visible.height() < 20.0 {
        return;
    }
    let center = if area == frame { pos2(visible.center().x, visible.min.y + 40.0) } else { visible.center() };
    let pill = Rect::from_center_size(center, size);
    painter.rect_filled(pill, CornerRadius::same(14), Color32::from_rgba_unmultiplied(0x18, 0x18, 0x1B, 235));
    if running {
        let c = pos2(pill.min.x + 18.0, pill.center().y);
        let start = (now * 5.0) as f32;
        let pts: Vec<egui::Pos2> = (0..=20)
            .map(|i| {
                let a = start + i as f32 / 20.0 * 4.7;
                c + vec2(a.cos(), a.sin()) * 5.5
            })
            .collect();
        painter.add(Shape::line(pts, Stroke::new(1.6, Color32::WHITE)));
    }
    painter.galley(pos2(pill.min.x + 12.0 + spin, pill.center().y - galley.size().y / 2.0), galley, Color32::WHITE);
}
