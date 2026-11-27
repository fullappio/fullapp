use super::{dropdown, frame, glyph, icon, pointer_tip, regular, segmented, semibold, text, tool_button, tooltip_under, width};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub fn parse_hex(v: &str) -> Option<Color32> {
    let h = v.trim().trim_start_matches('#');
    if !(h.len() == 6 || h.len() == 8) || !h.chars().all(|c| c.is_ascii_hexdigit()) { return None; }
    let n = u32::from_str_radix(h, 16).ok()?;
    let a = if h.len() == 8 { (n >> 24) as u8 } else { 255 };
    Some(Color32::from_rgba_unmultiplied((n >> 16) as u8, (n >> 8) as u8, n as u8, a))
}

pub fn hex8(c: Color32) -> String {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    format!("#{a:02X}{r:02X}{g:02X}{b:02X}")
}

fn theme_rgba(bytes: [u8; 4]) -> Color32 { Color32::from_rgba_unmultiplied(bytes[0], bytes[1], bytes[2], bytes[3]) }

pub fn named_color(theme: &[(String, [u8; 4])], value: &str) -> Option<Color32> {
    let v = value.trim();
    if v.is_empty() { return None; }
    if v == "Transparent" { return Some(Color32::TRANSPARENT); }
    if let Some((_, bytes)) = theme.iter().find(|(n, _)| n == v) { return Some(theme_rgba(*bytes)); }
    parse_hex(v)
}

pub fn color_label(theme: &[(String, [u8; 4])], value: &str, unset: &str) -> String {
    let v = value.trim();
    if v.is_empty() { return unset.to_string(); }
    if theme.iter().any(|(n, _)| n == v) { return v.to_string(); }
    match parse_hex(v).map(|c| c.to_srgba_unmultiplied()) {
        Some([_, _, _, 0]) => t!("color-transparent"),
        Some([255, 255, 255, 255]) => t!("color-white"),
        Some([0, 0, 0, 255]) => t!("color-black"),
        Some([r, g, b, 255]) => format!("#{r:02X}{g:02X}{b:02X}"),
        Some(c) => hex8(Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])),
        None => v.to_string(),
    }
}

pub fn swatch(ui: &Ui, rect: Rect, value: Option<Color32>, radius: f32) {
    let p = ui.painter();
    match value {
        Some(c) if c.a() == 255 => { p.rect_filled(rect, radius, c); }
        Some(c) if c.a() == 0 && radius < 4.0 => {}
        Some(c) => {
            p.rect_filled(rect, radius, color(ui, Role::SwatchBase));
            let check = color(ui, Role::SwatchCheck);
            let n = 4;
            let s = rect.width() / n as f32;
            for i in 0..n { for j in 0..n { if (i + j) % 2 == 1 {
                p.rect_filled(Rect::from_min_size(rect.min + vec2(s * i as f32, s * j as f32), vec2(s, s)), 0.0, check);
            }}}
            p.rect_filled(rect, radius, c);
        }
        None => {}
    }
    p.rect_stroke(rect, radius, Stroke::new(1.0, color(ui, Role::SwatchEdge)), StrokeKind::Inside);
}

fn hue_color(h: f32, s: f32, v: f32) -> Color32 { hsv_color(h, s.min(1.0), v.min(1.0), 1.0) }

fn hsv_color(h: f32, s: f32, v: f32, a: f32) -> Color32 {
    let h6 = (h.rem_euclid(1.0)) * 6.0;
    let c = v * s;
    let x = c * (1.0 - ((h6 % 2.0) - 1.0).abs());
    let (r, g, b) = match h6 as u32 { 0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x), 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x) };
    let m = v - c;
    let q = |f: f32| ((f + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(q(r), q(g), q(b), (a * 255.0).round().clamp(0.0, 255.0) as u8)
}

fn hsv_of(c: Color32) -> (f32, f32, f32) {
    let [r, g, b, _] = c.to_srgba_unmultiplied().map(|x| x as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = (if d == 0.0 { 0.0 } else if max == r { ((g - b) / d).rem_euclid(6.0) } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 }) / 6.0;
    (h, if max == 0.0 { 0.0 } else { d / max }, max)
}

fn hsl(c: Color32) -> (u32, u32, u32) {
    let [r, g, b, _] = c.to_srgba_unmultiplied().map(|x| x as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let l = (max + min) / 2.0;
    let d = max - min;
    let s = if d == 0.0 { 0.0 } else { d / (1.0 - (2.0 * l - 1.0).abs()) };
    let h = if d == 0.0 { 0.0 } else if max == r { 60.0 * (((g - b) / d) % 6.0) } else if max == g { 60.0 * ((b - r) / d + 2.0) } else { 60.0 * ((r - g) / d + 4.0) };
    (((h + 360.0) % 360.0).round() as u32, (s * 100.0).round() as u32, (l * 100.0).round() as u32)
}

pub type Sampler<'a> = &'a mut dyn FnMut(&mut Ui, Id, [u8; 4], bool) -> Option<[u8; 4]>;

#[derive(Default)]
pub struct ColorChoice { pub set: Option<String>, pub remember: Vec<Color32> }

#[allow(clippy::too_many_arguments)]
pub fn color_field(ui: &mut Ui, id: Id, rect: Rect, value: &str, unset: &str, clear: bool, popup_right: f32, theme: &[(String, [u8; 4])], recent: &[Color32], sample: Sampler) -> ColorChoice {
    let mut out = ColorChoice::default();
    let (ink, muted) = (color(ui, Role::FormText), color(ui, Role::FormTextMuted));
    let named = named_color(theme, value);
    let editing_id = id.with("editing");
    let editing = ui.data(|d| d.get_temp::<bool>(editing_id).unwrap_or(false));
    let panel = ui.data(|d| d.get_temp::<bool>(Id::new("color_field_panel"))).unwrap_or(false);
    let hovered = panel && ui.rect_contains_pointer(rect);
    frame(ui, rect, editing || hovered, false);
    if hovered && !editing {
        let hex = named.map(|c| { let [r, g, b, a] = c.to_srgba_unmultiplied(); if a == 255 { format!("#{r:02X}{g:02X}{b:02X}") } else { hex8(c) } }).unwrap_or_default();
        if ui.input(|i| i.pointer.time_since_last_movement()) >= 0.35 && !hex.is_empty() {
            tooltip_under(ui, rect.translate(vec2(0.0, 3.0)), id.with("panel-hover"), &hex);
        } else { ui.ctx().request_repaint_after(std::time::Duration::from_millis(60)); }
    }
    let sw = Rect::from_center_size(pos2(rect.left() + 17.0, rect.center().y), vec2(14.0, 14.0));
    swatch(ui, sw, named.or(Some(Color32::TRANSPARENT)).filter(|_| named.is_some()), 3.0);
    if named.is_none() { ui.painter().rect_stroke(sw, 3.0, Stroke::new(1.0, color(ui, Role::SwatchEdge)), StrokeKind::Inside); }
    let swatch_response = ui.interact(sw.expand(4.0), id.with("swatch"), Sense::click());
    if !panel { pointer_tip(ui, &swatch_response, &named.map(hex8).unwrap_or_default()); }
    let name_rect = Rect::from_min_max(pos2(rect.left() + 32.0, rect.top() + 1.0), pos2(rect.right() - if clear { 28.0 } else { 8.0 }, rect.bottom() - 1.0));
    if editing {
        let buf_id = id.with("buffer");
        let mut buffer = ui.data(|d| d.get_temp::<String>(buf_id)).unwrap_or_default();
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(name_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let edited = egui::TextEdit::singleline(&mut buffer).id(id.with("hex")).frame(false).font(regular(13.0)).text_color(ink)
            .hint_text(egui::RichText::new(t!("color-hex-value")).font(regular(13.0)).color(muted)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center)
            .desired_width(name_rect.width()).show(&mut child);
        let filtered: String = buffer.chars().filter(|c| c.is_ascii_hexdigit() || *c == '#').collect();
        let mut buffer = filtered;
        if !edited.response.has_focus() && !ui.data(|d| d.get_temp::<bool>(id.with("focused")).unwrap_or(false)) {
            edited.response.request_focus();
            let mut state = edited.state.clone();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(buffer.chars().count()))));
            state.store(ui.ctx(), edited.response.id);
            ui.data_mut(|d| d.insert_temp(id.with("focused"), true));
        } else if (edited.response.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter))) && ui.data(|d| d.get_temp::<bool>(id.with("focused")).unwrap_or(false)) {
            let hex = buffer.trim_start_matches('#');
            if let Some(c) = parse_hex(hex) {
                out.set = Some(hex8(c));
                out.remember.push(c);
            }
            ui.data_mut(|d| { d.remove::<bool>(editing_id); d.remove::<bool>(id.with("focused")); d.remove::<String>(buf_id); });
            ui.memory_mut(|m| m.surrender_focus(id.with("hex")));
            buffer.clear();
        }
        ui.data_mut(|d| d.insert_temp(buf_id, buffer));
    } else {
        let mut shown = color_label(theme, value, unset);
        let name_width = |ui: &Ui, s: &str| width(ui, s, regular(13.0));
        if panel && name_width(ui, &shown) > name_rect.width() {
            while shown.chars().count() > 1 && name_width(ui, &format!("{shown}...")) > name_rect.width() { shown.pop(); }
            shown = format!("{}...", shown.trim_end());
        }
        let clip = ui.painter().with_clip_rect(name_rect);
        clip.text(pos2(name_rect.left(), rect.center().y - 0.5), Align2::LEFT_CENTER, &shown, regular(13.0), if value.trim().is_empty() { muted } else { ink });
        let name_response = ui.interact(name_rect, id.with("name"), Sense::click());
        if name_response.clicked() {
            let start = match named.map(|c| c.to_srgba_unmultiplied()) {
                Some([r, g, b, 255]) if panel => format!("#{r:02x}{g:02x}{b:02x}"),
                _ => named.map(hex8).unwrap_or_else(|| "#00000000".into()),
            };
            ui.data_mut(|d| { d.insert_temp(editing_id, true); d.insert_temp(id.with("buffer"), start); d.remove::<bool>(id.with("focused")); });
        }
    }
    if clear && !value.trim().is_empty() {
        let x = tool_button(ui, pos2(rect.right() - 15.0, rect.center().y), icon::X, id.with("clear"), "");
        if x.clicked() { out.set = Some(String::new()); }
    }
    let popup_id = id.with("popup");
    if swatch_response.clicked() { ui.data_mut(|d| { let open = d.get_temp::<bool>(popup_id).unwrap_or(false); d.insert_temp(popup_id, !open); }); }
    if ui.data(|d| d.get_temp::<bool>(popup_id).unwrap_or(false)) {
        let open = color_popup(ui, popup_id, rect, value, popup_right, theme, recent, sample, &mut out);
        if !open { ui.data_mut(|d| d.remove::<bool>(popup_id)); }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn color_popup(ui: &mut Ui, id: Id, field: Rect, value: &str, popup_right: f32, theme: &[(String, [u8; 4])], recent: &[Color32], sample: Sampler, out: &mut ColorChoice) -> bool {
    let tab_id = id.with("tab");
    let panel = ui.data(|d| d.get_temp::<bool>(Id::new("color_field_panel"))).unwrap_or(false);
    let first = if panel && theme.iter().any(|(n, _)| n == value) { 1 } else { 0 };
    let mut tab = ui.data(|d| d.get_temp::<usize>(tab_id).unwrap_or(first));
    let current = named_color(theme, value).unwrap_or(Color32::TRANSPARENT);
    let hsv_id = id.with("hsv");
    let last_id = Id::new("ff_color_last");
    let start = if value.trim().is_empty() { ui.data(|d| d.get_temp::<Color32>(last_id)).unwrap_or(current) } else { current };
    let (mut h, mut s, mut v) = ui.data(|d| d.get_temp::<(f32, f32, f32)>(hsv_id)).unwrap_or_else(|| hsv_of(start));
    let mut alpha = current.a();
    let theme_rows = if panel {
        let q = ui.data(|d| d.get_temp::<String>(id.with("theme_q"))).unwrap_or_default().to_lowercase();
        theme.iter().filter(|(n, _)| n.to_lowercase().contains(&q)).count()
    } else { 16 };
    let size = if tab == 0 { vec2(288.0, 506.0) } else { vec2(288.0, (95.0 + 32.0 * theme_rows as f32).min(416.0)) };
    let screen = ui.ctx().content_rect();
    let beside = popup_right > field.right();
    let top = if panel { (field.top() - 13.0).min(screen.bottom() - 10.0 - size.y) }
        else if beside { field.top() - 55.0 } else { (field.top() - 12.0).min(screen.bottom() - 58.0 - size.y) };
    let pos = pos2(popup_right - size.x, top);
    let mut keep = true;
    let mut chosen: Option<String> = None;
    let mut dragged = false;
    let (ink, muted, panel_fill, highlight, accent, knob) =
        (color(ui, Role::FormText), color(ui, Role::FormTextMuted), color(ui, Role::FormSurface), color(ui, Role::FormHover), color(ui, Role::FormAccent), color(ui, Role::Knob));
    let tab_names = [t!("color-custom"), t!("color-theme")];
    let area = egui::Area::new(id.with("area")).order(egui::Order::Foreground).fixed_pos(pos).show(ui.ctx(), |ui| {
        let (r, _) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter().rect(r, 8.0, panel_fill, Stroke::new(1.0, color(ui, Role::FormPopupEdge)), StrokeKind::Inside);
        let tabs = Rect::from_min_size(r.min + vec2(12.0, 10.0), vec2(150.0, 30.0));
        if let Some(t) = segmented(ui, id.with("tabs"), tabs, &[tab_names[0].as_str(), tab_names[1].as_str()], tab, semibold(13.0)) { tab = t; }
        if tab == 0 {
            let pip = tool_button(ui, pos2(r.left() + 234.0, r.top() + 25.0), icon::PIPETTE, id.with("pipette"), &t!("color-pick-from-screen"));
            if let Some(c) = sample(ui, id.with("sample"), current.to_srgba_unmultiplied(), pip.clicked()) {
                chosen = Some(hex8(Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])));
            }
        }
        if panel && tab == 1 && tool_button(ui, pos2(r.left() + 234.0, r.top() + 25.0), icon::ERASER, id.with("clear"), &t!("color-clear")).clicked() {
            chosen = Some(String::new());
        }
        if tool_button(ui, pos2(r.left() + 266.0, r.top() + 25.0), icon::X, id.with("close"), "").clicked() { keep = false; }
        if tab == 0 {
            let sq = Rect::from_min_size(r.min + vec2(12.0, 48.0), vec2(264.0, 167.0));
            let mut mesh = egui::Mesh::default();
            let n = 16;
            for j in 0..=n { for i in 0..=n {
                let (fs, fv) = (i as f32 / n as f32, 1.0 - j as f32 / n as f32);
                let c = hue_color(h, fs, fv);
                mesh.colored_vertex(pos2(sq.left() + sq.width() * fs, sq.top() + sq.height() * (1.0 - fv)), c);
            }}
            for j in 0..n { for i in 0..n {
                let a = (j * (n + 1) + i) as u32;
                mesh.add_triangle(a, a + 1, a + n as u32 + 1);
                mesh.add_triangle(a + 1, a + n as u32 + 2, a + n as u32 + 1);
            }}
            ui.painter().add(egui::Shape::mesh(mesh));
            ui.painter().rect_stroke(sq.expand(3.0), 9.0, Stroke::new(6.0, panel_fill), StrokeKind::Middle);
            let sr = ui.interact(sq, id.with("sv"), Sense::click_and_drag());
            if let Some(p) = sr.interact_pointer_pos().filter(|_| sr.dragged() || sr.clicked()) {
                s = ((p.x - sq.left()) / sq.width()).clamp(0.0, 1.0);
                v = 1.0 - ((p.y - sq.top()) / sq.height()).clamp(0.0, 1.0);
                dragged = true;
                if alpha == 0 { alpha = 255; }
                chosen = Some(hex8(hsv_color(h, s, v, alpha as f32 / 255.0)));
            }
            let knob_at = pos2(sq.left() + sq.width() * s, sq.top() + sq.height() * (1.0 - v));
            ui.painter().with_clip_rect(sq).circle_stroke(knob_at, 7.0, Stroke::new(2.0, knob));
            let sw = Rect::from_min_size(r.min + vec2(13.0, 231.0), vec2(30.0, 30.0));
            swatch(ui, sw, Some(current), 5.0);
            let hue_bar = Rect::from_min_size(r.min + vec2(53.0, 229.0), vec2(223.0, 12.0));
            let mut mesh = egui::Mesh::default();
            for i in 0..=12 { let f = i as f32 / 12.0; let c = hue_color(f, 1.09, 1.1);
                mesh.colored_vertex(pos2(hue_bar.left() + hue_bar.width() * f, hue_bar.top()), c);
                mesh.colored_vertex(pos2(hue_bar.left() + hue_bar.width() * f, hue_bar.bottom()), c); }
            for i in 0..12u32 { mesh.add_triangle(2 * i, 2 * i + 1, 2 * i + 2); mesh.add_triangle(2 * i + 1, 2 * i + 3, 2 * i + 2); }
            ui.painter().add(egui::Shape::mesh(mesh));
            let hr = ui.interact(hue_bar.expand(4.0), id.with("hue"), Sense::click_and_drag());
            if let Some(p) = hr.interact_pointer_pos().filter(|_| hr.dragged() || hr.clicked()) {
                h = ((p.x - hue_bar.left()) / hue_bar.width()).clamp(0.0, 1.0);
                dragged = true;
                if alpha == 0 { alpha = 255; }
                chosen = Some(hex8(hsv_color(h, s, v, alpha as f32 / 255.0)));
            }
            ui.painter().circle(pos2(hue_bar.left() + hue_bar.width() * h, hue_bar.center().y), 6.0, hue_color(h, 1.09, 1.1), Stroke::new(2.0, knob));
            let op = Rect::from_min_size(r.min + vec2(53.0, 249.0), vec2(223.0, 12.0));
            ui.painter().rect_filled(op, 6.0, color(ui, Role::SwatchRail));
            let rail_check = color(ui, Role::SwatchRailCheck);
            for k in 0..(op.width() / 6.0) as usize { for j in 0..2 { if (k + j) % 2 == 0 {
                ui.painter().with_clip_rect(op).rect_filled(Rect::from_min_size(pos2(op.left() + 6.0 * k as f32, op.top() + 6.0 * j as f32), vec2(6.0, 6.0)), 0.0, rail_check);
            }}}
            let opaque = hsv_color(h, s, v, 1.0);
            let mut mesh = egui::Mesh::default();
            mesh.colored_vertex(op.left_top(), Color32::TRANSPARENT); mesh.colored_vertex(op.left_bottom(), Color32::TRANSPARENT);
            mesh.colored_vertex(op.right_top(), opaque); mesh.colored_vertex(op.right_bottom(), opaque);
            mesh.add_triangle(0, 1, 2); mesh.add_triangle(1, 3, 2);
            ui.painter().add(egui::Shape::mesh(mesh));
            let or = ui.interact(op.expand(4.0), id.with("opacity"), Sense::click_and_drag());
            if let Some(p) = or.interact_pointer_pos().filter(|_| or.dragged() || or.clicked()) {
                alpha = (((p.x - op.left()) / op.width()).clamp(0.0, 1.0) * 255.0).round() as u8;
                dragged = true;
                chosen = Some(hex8(Color32::from_rgba_unmultiplied(opaque.r(), opaque.g(), opaque.b(), alpha)));
            }
            ui.painter().circle(pos2(op.left() + op.width() * alpha as f32 / 255.0, op.center().y), 6.0, if alpha == 0 { color(ui, Role::SwatchKnobEmpty) } else { opaque }, Stroke::new(2.0, knob));
            let fmt_id = id.with("format");
            let format = ui.data(|d| d.get_temp::<String>(fmt_id)).unwrap_or_else(|| "HEX".into());
            let fr = Rect::from_min_size(r.min + vec2(12.0, 276.0), vec2(72.0, 30.0));
            if panel { ui.data_mut(|d| d.insert_temp(Id::new("dropdown_list_width"), 119.0_f32)); }
            if let Some(f) = dropdown(ui, id.with("fmt"), fr, &format, "", &["HEX".into(), "RGB".into(), "HSL".into()], None) { ui.data_mut(|d| d.insert_temp(fmt_id, f)); }
            ui.data_mut(|d| d.remove::<f32>(Id::new("dropdown_list_width")));
            let vr = Rect::from_min_size(r.min + vec2(91.0, 276.0), vec2(125.0, 30.0));
            frame(ui, vr, false, false);
            let [cr, cg, cb, _] = current.to_srgba_unmultiplied();
            let shown = match format.as_str() {
                "RGB" => format!("{cr}, {cg}, {cb}"),
                "HSL" => { let (hh, ss, ll) = hsl(current); format!("{hh}, {ss}%, {ll}%") }
                _ => format!("{cr:02X}{cg:02X}{cb:02X}"),
            };
            if format == "HEX" { text(ui, pos2(vr.left() + 10.0, vr.center().y), Align2::LEFT_CENTER, "#", regular(13.0), muted); }
            text(ui, pos2(vr.left() + if format == "HEX" { 19.0 } else { 10.0 }, vr.center().y), Align2::LEFT_CENTER, &shown, regular(13.0), ink);
            let pr = Rect::from_min_size(r.min + vec2(223.0, 276.0), vec2(53.0, 30.0));
            frame(ui, pr, false, false);
            text(ui, pos2(pr.left() + 9.0, pr.center().y), Align2::LEFT_CENTER, &format!("{}", (alpha as f32 / 255.0 * 100.0).round() as u32), regular(13.0), ink);
            text(ui, pos2(pr.right() - 13.0, pr.center().y), Align2::CENTER_CENTER, "%", regular(12.0), muted);
            text(ui, pos2(r.left() + 12.0, r.top() + 326.0), Align2::LEFT_CENTER, &t!("color-recent"), regular(12.0), muted);
            for (i, c) in recent.iter().enumerate() {
                let cell = Rect::from_center_size(pos2(r.left() + 25.0 + 33.0 * (i % 8) as f32, r.top() + 353.0 + 33.0 * (i / 8) as f32), vec2(20.0, 20.0));
                let cr = ui.interact(cell.expand(3.0), id.with(("recent", i)), Sense::click());
                swatch(ui, cell, Some(*c), 4.0);
                if *c == current && value.starts_with('#') { ui.painter().rect_stroke(cell.expand(3.0), 6.0, Stroke::new(1.5, accent), StrokeKind::Inside); }
                if cr.clicked() { chosen = Some(hex8(*c)); }
            }
            text(ui, pos2(r.left() + 12.0, r.top() + 421.0), Align2::LEFT_CENTER, &t!("color-project-colors"), regular(12.0), muted);
            for (i, (name, bytes)) in theme.iter().take(16).enumerate() {
                let c = theme_rgba(*bytes);
                let cell = Rect::from_center_size(pos2(r.left() + 25.0 + 33.0 * (i % 8) as f32, r.top() + 449.0 + 33.0 * (i / 8) as f32), vec2(20.0, 20.0));
                let cr = ui.interact(cell.expand(3.0), id.with(("project", i)), Sense::click());
                swatch(ui, cell, Some(c), 4.0);
                if name == value { ui.painter().rect_stroke(cell.expand(3.0), 6.0, Stroke::new(1.5, accent), StrokeKind::Inside); }
                pointer_tip(ui, &cr, name);
                if cr.clicked() { chosen = Some(name.clone()); }
            }
        } else {
            let qid = id.with("theme_q");
            let mut query = ui.data(|d| d.get_temp::<String>(qid)).unwrap_or_default();
            let sr = Rect::from_min_size(r.min + vec2(12.0, 48.0), vec2(264.0, 32.0));
            frame(ui, sr, true, false);
            glyph(ui, pos2(sr.left() + 18.0, sr.center().y), icon::SEARCH, 13.0, muted);
            let inner = Rect::from_min_max(sr.min + vec2(36.0, 1.0), sr.max - vec2(8.0, 1.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
            let edit = child.add_sized(inner.size(), egui::TextEdit::singleline(&mut query).id(id.with("theme_search")).frame(false).font(regular(13.0))
                .text_color(ink).hint_text(egui::RichText::new(t!("color-search-theme")).font(regular(13.0)).color(muted)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
            let focus_once = id.with("theme_focus");
            if !ui.data(|d| d.get_temp::<bool>(focus_once).unwrap_or(false)) { edit.request_focus(); ui.data_mut(|d| d.insert_temp(focus_once, true)); }
            ui.data_mut(|d| d.insert_temp(qid, query.clone()));
            let list = Rect::from_min_max(r.min + vec2(4.0, 86.0), r.max - vec2(4.0, 6.0));
            let colors: Vec<&(String, [u8; 4])> = theme.iter().filter(|(n, _)| n.to_lowercase().contains(&query.to_lowercase())).collect();
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list).layout(egui::Layout::top_down(egui::Align::Min)));
            child.set_clip_rect(list);
            egui::ScrollArea::vertical().id_salt(id.with("theme_list")).max_height(list.height()).auto_shrink([false, true]).show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                for (i, (name, bytes)) in colors.into_iter().enumerate() {
                    let c = theme_rgba(*bytes);
                    let (row, rr) = ui.allocate_exact_size(vec2(list.width() - 8.0, 32.0), Sense::click());
                    let first = panel && i == 0 && !query.is_empty();
                    if rr.hovered() || name == value || first { ui.painter().rect_filled(row, 4.0, highlight); }
                    if first && ui.input(|i| i.key_pressed(egui::Key::Enter)) { chosen = Some(name.clone()); }
                    swatch(ui, Rect::from_center_size(pos2(row.left() + 27.0, row.center().y), vec2(14.0, 14.0)), Some(c), 3.0);
                    text(ui, pos2(row.left() + 44.0, row.center().y), Align2::LEFT_CENTER, name, regular(13.0), ink);
                    let [cr, cg, cb, _] = theme.iter().find(|(t, _)| t == name).map(|(_, b)| *b).unwrap_or_else(|| c.to_srgba_unmultiplied());
                    let picked = panel && name == value;
                    text(ui, pos2(row.right() - if picked { 25.0 } else { 7.0 }, row.center().y), Align2::RIGHT_CENTER, &format!("#{cr:02X}{cg:02X}{cb:02X}"), regular(12.0), muted);
                    if picked { glyph(ui, pos2(row.right() - 12.0, row.center().y), icon::CHECK, 12.0, color(ui, Role::PickerCheck)); }
                    if rr.clicked() { chosen = Some(name.clone()); }
                }
            });
        }
    });
    ui.data_mut(|d| { d.insert_temp(tab_id, tab); d.insert_temp(hsv_id, (h, s, v)); });
    if chosen.is_some() && !dragged { ui.data_mut(|d| d.remove::<(f32, f32, f32)>(hsv_id)); }
    if let Some(c) = chosen {
        if let Some(col) = named_color(theme, &c) {
            if c.starts_with('#') { out.remember.push(col); }
            ui.data_mut(|d| d.insert_temp(last_id, col));
        }
        out.set = Some(c);
    }
    let pointer = ui.input(|i| i.pointer.interact_pos());
    let pressed_outside = ui.input(|i| i.pointer.any_pressed()) && pointer.is_some_and(|p| !area.response.rect.contains(p) && !field.contains(p));
    if pressed_outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) { keep = false; }
    if !keep { ui.data_mut(|d| { d.remove::<usize>(tab_id); d.remove::<(f32, f32, f32)>(hsv_id); d.remove::<bool>(id.with("theme_focus")); d.remove::<String>(id.with("theme_q")); }); }
    keep
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_read_and_name_like_the_original() {
        let theme = vec![("Primary".to_string(), [0x4B, 0x39, 0xEF, 0xFF])];
        assert_eq!(color_label(&theme, "#00000000", "Unset"), "Transparent");
        assert_eq!(color_label(&theme, "", "Unset"), "Unset");
        assert_eq!(color_label(&theme, "#FFFFFFFF", "Unset"), "White");
        assert_eq!(color_label(&theme, "Primary", "Unset"), "Primary");
        assert_eq!(color_label(&theme, "#FFFF0000", "Unset"), "#FF0000");
        assert_eq!(named_color(&theme, "Primary"), Some(Color32::from_rgb(0x4B, 0x39, 0xEF)));
        assert_eq!(parse_hex("FF0000"), Some(Color32::from_rgb(255, 0, 0)));
        assert_eq!(parse_hex("12"), None);
        assert_eq!(hex8(Color32::from_rgb(255, 0, 0)), "#FFFF0000");
        for c in [Color32::from_rgb(0x4B, 0x39, 0xEF), Color32::from_rgb(0xE1, 0x3C, 0x13), Color32::WHITE, Color32::BLACK] {
            let (h, s, v) = hsv_of(c);
            assert_eq!(hsv_color(h, s, v, 1.0), c);
        }
    }
}
