//! Web Deployment's Branding pickers as FlutterFlow Studio 7.2.44 draws them: the asset field (« Select asset », its
//! list, its upload button; 52-favicon-liste, 51-hover-envoi-favicon) and the colour field with its picker (swatch, hex
//! value, ×; Custom / Theme, the saturation square, hue and opacity, HEX, Recent and Project colors;
//! 53…56-status-bar-*).
use super::{get, key, normalize_hex, hex_valid, hex_char, tip, Place, STATUS_BAR_DEFAULT};
use crate::studio::FlowApp;
use crate::core::project_setting as setting;
use fullapp_ui::control::{self as kit, regular, bold, lucide, semibold, text, Border, BODY, FIELD_BORDER, MENU_HIGHLIGHT, MUTED, NOTE, PANEL, TEXT};
use egui::{pos2, vec2, Align2, Color32, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};

const IMAGE: char = '\u{e0f6}';
const PIPETTE: char = '\u{e13b}';
const ERASER: char = '\u{e28f}';
const TABS: Color32 = Color32::from_rgb(0x25, 0x29, 0x2F);
const DARK: Color32 = Color32::from_rgb(0x12, 0x14, 0x15);

// ------------------------------------------------------------------------------------------------ assets

/// « 🖼 Select asset ⌄ » (or the asset's name) and the upload button beside it; a click opens the project's images
/// (the empty state when it has none). `scoped`: the setting is per environment (Social Share Image), else the
/// app's own (Favicon, shared with App Assets).
pub fn asset_field(app: &mut FlowApp, ui: &mut Ui, rect: Rect, field: &setting::Key, scoped: bool, extensions: &[&str]) {
    let k = if scoped { key(&app.project, field) } else { field.clone() };
    let current = k.or(&app.project, "");
    let id = Id::new(("web-asset", field.name()));
    let open_id = id.with("open");
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    let resp = ui.interact(rect, id, Sense::click());
    kit::field_frame(ui, rect, false, Border::Normal);
    let p = ui.painter();
    p.text(pos2(rect.left() + 17.5, rect.center().y), Align2::CENTER_CENTER, IMAGE.to_string(), lucide(13.0), MUTED);
    let shown = if current.is_empty() { "Select asset".to_string() } else { crate::render::media::name(&current) };
    p.with_clip_rect(rect.shrink(1.0)).text(pos2(rect.left() + 33.0, rect.center().y), Align2::LEFT_CENTER, shown, regular(BODY), TEXT);
    p.text(pos2(rect.right() - 16.5, rect.center().y + 0.5), Align2::CENTER_CENTER, kit::icon::CHEVRON_DOWN.to_string(), lucide(13.0), MUTED);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { open = !open; }
    let mut upload = false;
    // The upload button, its tooltip under it.
    let up = Rect::from_center_size(pos2(rect.right() + 20.5, rect.center().y), vec2(28.0, 28.0));
    let ur = ui.interact(up, id.with("upload"), Sense::click());
    if ur.hovered() { ui.painter().rect_filled(up, 6, MENU_HIGHLIGHT); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    ui.painter().text(up.center(), Align2::CENTER_CENTER, kit::icon::UPLOAD.to_string(), lucide(14.0), if ur.hovered() { TEXT } else { MUTED });
    tip(ui, id.with("upload-tip"), up, "Upload asset", Place::Below(26.0));
    upload |= ur.clicked();
    let mut picked: Option<String> = None;
    if open {
        let images: Vec<String> = app.project.assets.iter().filter(|a| crate::render::media::asset_kind(a) == crate::render::media::AssetKind::Image).cloned().collect();
        let h = if images.is_empty() { 164.0 } else { 10.0 + 32.0 * (images.len() + usize::from(!current.is_empty())) as f32 };
        let menu = Rect::from_min_size(pos2(rect.left(), rect.bottom() + 5.0), vec2(rect.width() + 35.0, h));
        let area = egui::Area::new(id.with("menu")).order(egui::Order::Foreground).fixed_pos(menu.min).show(ui.ctx(), |ui| {
            let (m, _) = ui.allocate_exact_size(menu.size(), Sense::click());
            let p = ui.painter();
            p.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(80) }.as_shape(m, 8));
            p.rect(m, 8, PANEL, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
            if images.is_empty() {
                let cx = m.center().x;
                p.text(pos2(cx, m.top() + 38.5), Align2::CENTER_CENTER, IMAGE.to_string(), lucide(15.0), MUTED);
                p.text(pos2(cx, m.top() + 63.5), Align2::CENTER_CENTER, "No assets yet", bold(BODY), TEXT);
                p.text(pos2(cx, m.top() + 85.5), Align2::CENTER_CENTER, "Upload a file to use it here.", regular(NOTE), MUTED);
                let b = Rect::from_center_size(pos2(cx, m.top() + 119.5), vec2(128.0, 28.0));
                if kit::button_response(ui, b, kit::icon::UPLOAD, "Upload asset", id.with("menu-upload")).clicked() { upload = true; }
            } else {
                let mut rows: Vec<(String, String)> = vec![];
                if !current.is_empty() { rows.push((String::new(), "None".into())); }
                rows.extend(images.iter().map(|a| (a.clone(), crate::render::media::name(a))));
                for (i, (source, name)) in rows.iter().enumerate() {
                    let item = Rect::from_min_size(pos2(m.left() + 5.0, m.top() + 5.0 + i as f32 * 32.0), vec2(m.width() - 10.0, 32.0));
                    let r = ui.interact(item, id.with(("item", i)), Sense::click());
                    if r.hovered() || *source == current { ui.painter().rect_filled(item.shrink2(vec2(0.0, 1.0)), 4, MENU_HIGHLIGHT); }
                    ui.painter().text(pos2(item.left() + 8.0, item.center().y), Align2::LEFT_CENTER, name, regular(BODY), TEXT);
                    if *source == current && !current.is_empty() {
                        ui.painter().text(pos2(item.right() - 14.5, item.center().y), Align2::CENTER_CENTER, kit::icon::CHECK.to_string(), lucide(13.0), TEXT);
                    }
                    if r.clicked() { picked = Some(source.clone()); }
                }
            }
        });
        let outside = ui.input(|i| i.pointer.any_click()) && !resp.clicked()
            && !area.response.rect.contains(ui.input(|i| i.pointer.interact_pos().unwrap_or_default()));
        if picked.is_some() || upload || outside || ui.input(|i| i.key_pressed(Key::Escape)) { open = false; }
    }
    ui.ctx().data_mut(|d| d.insert_temp(open_id, open));
    if upload {
        let exts: Vec<String> = extensions.iter().map(|e| e.to_string()).collect();
        if let Some(path) = crate::studio::file_dialog::FileDialog::new().add_filter("Images", &exts).pick_file() {
            match crate::render::media::import_file(&path, &crate::render::media::storage_dir(app.path.as_deref())) {
                Ok(source) => {
                    if !app.project.assets.contains(&source) { app.project.scope().assets.push(source.clone()); }
                    picked = Some(source);
                }
                Err(error) => app.toast(error),
            }
        }
    }
    if let Some(source) = picked {
        if source.is_empty() { k.clear(app.project.scope()); } else { k.set(app.project.scope(), source); }
    }
}

// ------------------------------------------------------------------------------------------------ colours

/// A colour as CSS writes it: `#rrggbb` or `#rrggbbaa` (`#rgb` too).
fn color_of(hex: &str) -> Option<Color32> {
    if !hex_valid(hex) { return None; }
    let h = normalize_hex(hex);
    let h = h.trim_start_matches('#');
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some(Color32::from_rgba_unmultiplied(byte(0)?, byte(2)?, byte(4)?, if h.len() == 8 { byte(6)? } else { 255 }))
}
fn hex_of(c: Color32) -> String {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    if a == 255 { format!("#{r:02x}{g:02x}{b:02x}") } else { format!("#{r:02x}{g:02x}{b:02x}{a:02x}") }
}
/// The checkerboard under a translucent swatch.
fn checker(p: &egui::Painter, rect: Rect) {
    p.rect_filled(rect, 4, Color32::from_gray(0xF4));
    let s = 4.0;
    let mut y = rect.top();
    let mut row = 0;
    while y < rect.bottom() {
        let mut x = rect.left() + if row % 2 == 0 { 0.0 } else { s };
        while x < rect.right() {
            p.rect_filled(Rect::from_min_max(pos2(x, y), pos2((x + s).min(rect.right()), (y + s).min(rect.bottom()))), 0, Color32::from_gray(0xD6));
            x += 2.0 * s;
        }
        y += s;
        row += 1;
    }
}
fn swatch(p: &egui::Painter, rect: Rect, c: Option<Color32>) {
    match c {
        Some(c) if c.a() == 255 => { p.rect_filled(rect, 4, c); }
        Some(c) => { checker(p, rect); p.rect_filled(rect, 4, c); }
        None => checker(p, rect),
    }
    p.rect_stroke(rect, 4, Stroke::new(1.0, Color32::from_white_alpha(18)), StrokeKind::Inside);
}

/// The Status Bar Color field: its swatch (a click opens the picker), its hex value (clicked, all selected; only hex
/// digits are typed, « Hex value... » when empty; a valid value is kept when left, else the previous comes back) and ×,
/// which clears it.
pub fn color_field(app: &mut FlowApp, ui: &mut Ui, rect: Rect) {
    let saved = get(&app.project, &setting::web::STATUS_BAR_COLOR, STATUS_BAR_DEFAULT);
    let id = Id::new(setting::web::STATUS_BAR_COLOR.name());
    let e = super::field(ui, rect, id, &saved, "Hex value...", hex_char, super::Look { right: 34.0, select_all: true, ..Default::default() }.with_left(33.0));
    if (e.left || e.enter) && hex_valid(&e.text) && normalize_hex(&e.text) != saved {
        super::put(app.project.scope(), &setting::web::STATUS_BAR_COLOR, normalize_hex(&e.text));
    }
    let sw = Rect::from_center_size(pos2(rect.left() + 17.0, rect.center().y), vec2(16.0, 16.0));
    swatch(ui.painter(), sw, color_of(&saved));
    let open_id = id.with("picker-open");
    let sr = ui.interact(sw.expand(3.0), id.with("swatch"), Sense::click());
    if sr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    if sr.clicked() {
        open = !open;
        if open { ui.ctx().data_mut(|d| d.insert_temp(id.with("hsva"), hsv_of(color_of(&saved).unwrap_or(Color32::WHITE)))); }
    }
    let x = Rect::from_center_size(pos2(rect.right() - 17.0, rect.center().y), vec2(20.0, 20.0));
    let xr = ui.interact(x, id.with("clear"), Sense::click());
    ui.painter().text(x.center(), Align2::CENTER_CENTER, kit::icon::X.to_string(), lucide(13.0), if xr.hovered() { TEXT } else { MUTED });
    if xr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if xr.clicked() { super::put(app.project.scope(), &setting::web::STATUS_BAR_COLOR, ""); }
    if open {
        let keep = picker(app, ui, Rect::from_min_size(pos2(rect.right() + 6.0, rect.top() - 12.0), vec2(288.0, 508.0)), id, sr.clicked());
        if !keep {
            open = false;
            let v = get(&app.project, &setting::web::STATUS_BAR_COLOR, "");
            remember(app.project.scope(), &v);
        }
    }
    ui.ctx().data_mut(|d| d.insert_temp(open_id, open));
}

/// A colour picked goes first in Recent (16 at most).
fn remember(p: &mut crate::core::model::Project, hex: &str) {
    let Some(c) = color_of(hex) else { return };
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    let v = format!("#{r:02x}{g:02x}{b:02x}{a:02x}");
    let mut list: Vec<String> = setting::editor::RECENT_COLORS.or(p, "").split(',').filter(|s| !s.is_empty() && **s != v).map(String::from).collect();
    list.insert(0, v);
    list.truncate(16);
    setting::editor::RECENT_COLORS.set(p, list.join(","));
}

fn gradient(p: &egui::Painter, rect: Rect, cols: usize, rows: usize, color: impl Fn(f32, f32) -> Color32) {
    let mut mesh = egui::Mesh::default();
    for j in 0..=rows {
        for i in 0..=cols {
            let (u, v) = (i as f32 / cols as f32, j as f32 / rows as f32);
            mesh.colored_vertex(pos2(rect.left() + u * rect.width(), rect.top() + v * rect.height()), color(u, v));
        }
    }
    let w = cols as u32 + 1;
    for j in 0..rows as u32 {
        for i in 0..cols as u32 {
            let a = j * w + i;
            mesh.add_triangle(a, a + 1, a + w);
            mesh.add_triangle(a + 1, a + w + 1, a + w);
        }
    }
    p.add(egui::Shape::mesh(mesh));
}

/// The picker beside the field; false when it closes (×, Escape or a click outside).
fn picker(app: &mut FlowApp, ui: &mut Ui, rect: Rect, id: Id, opening: bool) -> bool {
    let hsva_id = id.with("hsva");
    let tab_id = id.with("tab");
    let mut hsva = ui.ctx().data(|d| d.get_temp::<egui::ecolor::HsvaGamma>(hsva_id)).unwrap_or_else(|| hsv_of(Color32::WHITE));
    let mut tab = ui.ctx().data(|d| d.get_temp::<u8>(tab_id).unwrap_or(0));
    let mut keep = true;
    let mut set: Option<String> = None;
    let recent: Vec<String> = setting::editor::RECENT_COLORS.or(&app.project, "").split(',').filter(|s| !s.is_empty()).map(String::from).collect();
    let project: Vec<(String, Color32)> = app.project.theme.colors.iter().map(|c| (c.name.clone(), Color32::from_rgba_unmultiplied(c.light[0], c.light[1], c.light[2], c.light[3]))).collect();
    let area = egui::Area::new(id.with("picker")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ui.ctx(), |ui| {
        let (m, _) = ui.allocate_exact_size(rect.size(), Sense::click());
        let p = ui.painter().clone();
        p.add(egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(100) }.as_shape(m, 10));
        p.rect(m, 10, PANEL, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
        let (x, y) = (m.left(), m.top());
        // Custom | Theme
        let group = Rect::from_min_size(pos2(x + 12.0, y + 10.0), vec2(150.0, 31.5));
        p.rect_filled(group, 8, TABS);
        for (i, name) in ["Custom", "Theme"].into_iter().enumerate() {
            let t = Rect::from_min_size(pos2(group.left() + 2.0 + i as f32 * 73.0, group.top() + 2.0), vec2(72.0, 27.5));
            if tab == i as u8 { p.rect_filled(t, 6, PANEL); }
            p.text(t.center() + vec2(if i == 0 { 2.0 } else { 0.0 }, 0.0), Align2::CENTER_CENTER, name, if tab == i as u8 { semibold(BODY) } else { regular(BODY) }, if tab == i as u8 { TEXT } else { MUTED });
            if ui.interact(t, id.with(("tab", i)), Sense::click()).clicked() { tab = i as u8; }
        }
        for (i, glyph) in [PIPETTE, ERASER, kit::icon::X].into_iter().enumerate() {
            let c = pos2(x + 202.5 + i as f32 * 32.0, y + 25.5);
            let r = ui.interact(Rect::from_center_size(c, vec2(24.0, 24.0)), id.with(("tool", i)), Sense::click());
            p.text(c, Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), if r.hovered() { TEXT } else { MUTED });
            if r.clicked() {
                match i {
                    // The screen's colour under the pointer is a macOS service (color_sampler): elsewhere the pipette
                    // takes the swatch's colour back.
                    0 => set = Some(hex_of(rgb(hsva))),
                    1 => set = Some(String::new()),
                    _ => keep = false,
                }
            }
        }
        if tab == 0 {
            // The saturation / value square.
            let sv = Rect::from_min_size(pos2(x + 12.0, y + 47.0), vec2(264.0, 167.0));
            let h = hsva.h;
            gradient(&p, sv, 24, 12, |u, v| rgb(hg(h, u, 1.0 - v, 1.0)));
            p.rect_stroke(sv, 6, Stroke::new(6.0, PANEL), StrokeKind::Outside);
            let r = ui.interact(sv, id.with("sv"), Sense::click_and_drag());
            if let Some(pt) = r.interact_pointer_pos().filter(|_| r.dragged() || r.clicked()) {
                hsva.s = ((pt.x - sv.left()) / sv.width()).clamp(0.0, 1.0);
                hsva.v = 1.0 - ((pt.y - sv.top()) / sv.height()).clamp(0.0, 1.0);
                set = Some(hex_of(rgb(hsva)));
            }
            let k = pos2(sv.left() + hsva.s * sv.width(), sv.top() + (1.0 - hsva.v) * sv.height());
            p.circle_stroke(k, 6.5, Stroke::new(2.0, Color32::WHITE));
            // The colour, then hue and opacity.
            let prev = Rect::from_min_size(pos2(x + 13.0, y + 231.0), vec2(30.0, 30.0));
            swatch(&p, prev, Some(rgb(hsva)));
            let hue = Rect::from_min_size(pos2(x + 54.0, y + 228.0), vec2(222.0, 12.0));
            gradient(&p, hue, 36, 1, |u, _| rgb(hg(u, 1.0, 1.0, 1.0)));
            let alpha = Rect::from_min_size(pos2(x + 54.0, y + 250.0), vec2(222.0, 12.0));
            checker(&p, alpha);
            let opaque: Color32 = rgb(egui::ecolor::HsvaGamma { a: 1.0, ..hsva });
            gradient(&p, alpha, 12, 1, |u, _| opaque.gamma_multiply(u));
            // Round ends, as the original's sliders.
            for bar in [hue, alpha] { p.rect_stroke(bar.expand(4.0), 10, Stroke::new(4.0, PANEL), StrokeKind::Inside); }
            for (bar, value, hid) in [(hue, hsva.h, "hue"), (alpha, hsva.a, "alpha")] {
                let r = ui.interact(bar.expand(4.0), id.with(hid), Sense::click_and_drag());
                if let Some(pt) = r.interact_pointer_pos().filter(|_| r.dragged() || r.clicked()) {
                    let t = ((pt.x - bar.left()) / bar.width()).clamp(0.0, 1.0);
                    if hid == "hue" { hsva.h = t; } else { hsva.a = t; }
                    set = Some(hex_of(rgb(hsva)));
                }
                let k = pos2(bar.left() + value * bar.width(), bar.center().y);
                p.circle_filled(k, 7.0, Color32::WHITE);
                let inner: Color32 = if hid == "hue" { rgb(hg(hsva.h, 1.0, 1.0, 1.0)) } else { Color32::WHITE };
                p.circle_filled(k, 5.0, inner);
            }
            // HEX ⌄ | # value | 100 %
            let fmt = Rect::from_min_size(pos2(x + 12.5, y + 275.5), vec2(71.0, 30.0));
            let hexr = Rect::from_min_size(pos2(x + 90.5, y + 275.5), vec2(125.0, 30.0));
            let pct = Rect::from_min_size(pos2(x + 222.5, y + 275.5), vec2(53.0, 30.0));
            for r in [fmt, hexr, pct] { p.rect(r, 6, DARK, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside); }
            p.text(pos2(fmt.left() + 11.0, fmt.center().y), Align2::LEFT_CENTER, "HEX", regular(BODY), TEXT);
            p.text(pos2(fmt.right() - 16.0, fmt.center().y), Align2::CENTER_CENTER, kit::icon::CHEVRON_DOWN.to_string(), lucide(12.0), MUTED);
            let hash = text(ui, pos2(hexr.left() + 9.0, hexr.center().y), Align2::LEFT_CENTER, "#", regular(BODY), MUTED);
            let c: Color32 = rgb(hsva);
            let [r8, g8, b8, _] = c.to_srgba_unmultiplied();
            let hid = id.with("picker-hex");
            let e = super::field(ui, Rect::from_min_max(pos2(hash.right() - 8.0, hexr.top()), hexr.max), hid, &format!("{r8:02X}{g8:02X}{b8:02X}"), "", hex_char,
                super::Look { ring: false, ..Default::default() }.frameless());
            if (e.left || e.enter) && hex_valid(&e.text) {
                if let Some(c) = color_of(&e.text) { hsva = hsv_of(c); set = Some(hex_of(c)); }
            }
            p.text(pos2(pct.right() - 26.0, pct.center().y), Align2::RIGHT_CENTER, &format!("{}", (hsva.a * 100.0).round() as i32), regular(BODY), TEXT);
            p.text(pos2(pct.right() - 10.0, pct.center().y), Align2::RIGHT_CENTER, "%", regular(NOTE), MUTED);
            // Recent, then the project's colours.
            let grid = |ui: &mut Ui, top: f32, colors: &[(String, Color32)], tag: &str| -> Option<Color32> {
                let mut picked = None;
                for (i, (name, c)) in colors.iter().take(16).enumerate() {
                    let cell = Rect::from_center_size(pos2(x + 26.5 + (i % 8) as f32 * 33.0, top + (i / 8) as f32 * 33.0), vec2(20.0, 20.0));
                    swatch(ui.painter(), cell, Some(*c));
                    let r = ui.interact(cell.expand(2.0), id.with((tag, i)), Sense::click());
                    if r.hovered() { ui.painter().rect_stroke(cell.expand(2.0), 5, Stroke::new(1.0, MUTED), StrokeKind::Inside); }
                    if !name.is_empty() { r.clone().on_hover_text(name); }
                    if r.clicked() { picked = Some(*c); }
                }
                picked
            };
            text(ui, pos2(x + 12.5, y + 326.5), Align2::LEFT_CENTER, "Recent", semibold(NOTE), MUTED);
            let recent: Vec<(String, Color32)> = recent.iter().filter_map(|h| color_of(h).map(|c| (String::new(), c))).collect();
            let a = grid(ui, y + 353.5, &recent, "recent");
            text(ui, pos2(x + 12.5, y + 421.5), Align2::LEFT_CENTER, "Project colors", semibold(NOTE), MUTED);
            let b = grid(ui, y + 449.5, &project, "project");
            if let Some(c) = a.or(b) { hsva = hsv_of(c); set = Some(hex_of(c)); }
        } else {
            // Theme: the project's colours by name.
            for (i, (name, c)) in project.iter().enumerate() {
                let item = Rect::from_min_size(pos2(x + 7.0, y + 50.0 + i as f32 * 28.0), vec2(m.width() - 14.0, 28.0));
                if item.bottom() > m.bottom() - 6.0 { break; }
                let r = ui.interact(item, id.with(("theme", i)), Sense::click());
                if r.hovered() { ui.painter().rect_filled(item, 4, MENU_HIGHLIGHT); }
                swatch(ui.painter(), Rect::from_center_size(pos2(item.left() + 16.0, item.center().y), vec2(16.0, 16.0)), Some(*c));
                text(ui, pos2(item.left() + 32.0, item.center().y), Align2::LEFT_CENTER, name, regular(BODY), TEXT);
                if r.clicked() { hsva = hsv_of(*c); set = Some(hex_of(*c)); }
            }
        }
    });
    let outside = !opening && ui.input(|i| i.pointer.any_click())
        && !area.response.rect.contains(ui.input(|i| i.pointer.interact_pos().unwrap_or_default()));
    if outside || ui.input(|i| i.key_pressed(Key::Escape)) { keep = false; }
    if let Some(v) = set { super::put(app.project.scope(), &setting::web::STATUS_BAR_COLOR, v); }
    ui.ctx().data_mut(|d| { d.insert_temp(hsva_id, hsva); d.insert_temp(tab_id, tab); });
    keep
}

/// A colour by hue, saturation, value and opacity in the picker's (perceptual) space.
fn hg(h: f32, s: f32, v: f32, a: f32) -> egui::ecolor::HsvaGamma { egui::ecolor::HsvaGamma { h, s, v, a } }

/// HSV (sRGB, as colour pickers show it) to a colour.
fn rgb(c: egui::ecolor::HsvaGamma) -> Color32 {
    let h = (c.h.rem_euclid(1.0)) * 6.0;
    let (s, v) = (c.s.clamp(0.0, 1.0), c.v.clamp(0.0, 1.0));
    let f = h - h.floor();
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    let (r, g, b) = match h as i32 % 6 { 0 => (v, t, p), 1 => (q, v, p), 2 => (p, v, t), 3 => (p, q, v), 4 => (t, p, v), _ => (v, p, q) };
    let u = |x: f32| (x * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(u(r), u(g), u(b), u(c.a.clamp(0.0, 1.0)))
}
/// A colour to HSV (sRGB).
fn hsv_of(c: Color32) -> egui::ecolor::HsvaGamma {
    let [r, g, b, a] = c.to_srgba_unmultiplied().map(|x| x as f32 / 255.0);
    let max = r.max(g).max(b);
    let d = max - r.min(g).min(b);
    let sector = if d == 0.0 { 0.0 } else if max == r { ((g - b) / d).rem_euclid(6.0) } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    let h = sector / 6.0;
    hg(h, if max == 0.0 { 0.0 } else { d / max }, max, a)
}
