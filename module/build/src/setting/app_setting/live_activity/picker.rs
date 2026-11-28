use super::{color, hex_text, parse_hex, LiveActivity};
use crate::studio::FlowApp;
use fullapp_ui::control::{self as kit, regular, icon, lucide, semibold};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color as tone, Role};

const TEXT: Role = Role::FormText;
const MUTED: Role = Role::FormTextMuted;
const PANEL: Role = Role::FormSurface;
const FIELD_BORDER: Role = Role::FormFieldEdge;
const ACCENT: Role = Role::FormAccent;
const MENU_HIGHLIGHT: Role = Role::FormHover;

const PIPETTE: char = '\u{e13b}';
const ERASER: char = '\u{e28f}';
const SEARCH: char = '\u{e151}';
const SAMPLER_ID: &str = "live-activities-accent";
const SEGMENT: Role = Role::FormHover;
const SWATCH_EDGE: Role = Role::BuildSettingLiveActivitySwatchEdge;
const WIDTH: f32 = 288.0;
const CUSTOM_HEIGHT: f32 = 507.0;
const THEME_HEIGHT: f32 = 415.0;
const RECENT: [u32; 16] = [0x182C4A, 0x696968, 0x121212, 0x8E8D8E, 0x8C7E8D, 0x4C4342, 0xFDF0C7, 0xFBE69E,
    0xF7C52F, 0xC1C1C0, 0x212121, 0x4BC250, 0xDE3B13, 0x000000, 0xFFFFFF, 0xFFFFFF];
pub const FORMATS: [&str; 3] = ["HEX", "RGB", "HSL"];

#[derive(Clone, Default)]
struct State {
    open: Option<usize>,
    theme: bool,
    format: usize,
    format_open: bool,
    hsva: [f32; 4],
    seen: Option<[u8; 4]>,
    drag: u8,
}
fn state_id() -> Id { Id::new("live-activities-picker") }
fn anchor_id(i: usize) -> Id { Id::new(("live-activity-accent-rect", i)) }
fn load(ui: &Ui) -> State { ui.ctx().data(|d| d.get_temp::<State>(state_id())).unwrap_or_default() }
fn save(ui: &Ui, s: State) { ui.ctx().data_mut(|d| d.insert_temp(state_id(), s)); }

pub fn open(ui: &Ui, i: usize) {
    let mut s = load(ui);
    s.open = Some(i);
    s.theme = false;
    s.format_open = false;
    s.seen = None;
    save(ui, s);
    ui.ctx().data_mut(|d| {
        d.remove::<f32>(Id::new("live-activities-theme-offset"));
        d.remove::<String>(Id::new("live-activities-theme-search").with("query"));
    });
}

pub fn rgb_to_hsv(c: [u8; 4]) -> [f32; 4] {
    let [r, g, b] = [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0];
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d == 0.0 { 0.0 } else if max == r { 60.0 * (((g - b) / d).rem_euclid(6.0)) } else if max == g { 60.0 * ((b - r) / d + 2.0) } else { 60.0 * ((r - g) / d + 4.0) };
    [h, if max == 0.0 { 0.0 } else { d / max }, max, c[3] as f32 / 255.0]
}
pub fn hsv_to_rgb(hsva: [f32; 4]) -> [u8; 4] {
    let [h, s, v, a] = hsva;
    let c = v * s;
    let hp = (h.rem_euclid(360.0)) / 60.0;
    let x = c * (1.0 - (hp.rem_euclid(2.0) - 1.0).abs());
    let (r, g, b) = match hp as u32 { 0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x), 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x) };
    let m = v - c;
    let to = |f: f32| ((f + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    [to(r), to(g), to(b), (a * 255.0).round().clamp(0.0, 255.0) as u8]
}
pub fn rgb_to_hsl(c: [u8; 4]) -> [u32; 3] {
    let [r, g, b] = [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0];
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let d = max - min;
    let s = if d == 0.0 { 0.0 } else { d / (1.0 - (2.0 * l - 1.0).abs()) };
    let h = rgb_to_hsv(c)[0];
    [h.round() as u32 % 360, (s * 100.0).round() as u32, (l * 100.0).round() as u32]
}
pub fn hsl_to_rgb(h: f32, s: f32, l: f32, a: u8) -> [u8; 4] {
    let (s, l) = (s / 100.0, l / 100.0);
    let v = l + s * l.min(1.0 - l);
    let sv = if v == 0.0 { 0.0 } else { 2.0 * (1.0 - l / v) };
    let mut c = hsv_to_rgb([h, sv, v, 1.0]);
    c[3] = a;
    c
}

pub fn field(ui: &mut Ui, rect: Rect, i: usize, a: &mut LiveActivity, rgba: Option<[u8; 4]>) {
    ui.ctx().data_mut(|d| d.insert_temp(anchor_id(i), rect));
    let id = Id::new(("live-activity-accent", i));
    let editing_id = id.with("editing");
    let editing = ui.ctx().data(|d| d.get_temp::<bool>(editing_id).unwrap_or(false));
    let swatch = Rect::from_min_size(pos2(rect.left() + 10.0, rect.center().y - 8.0), vec2(16.0, 16.0));
    if editing {
        let e = kit::edit_inset(ui, rect, id, "", &t!("build-setting-live-activity-hex-value"), kit::any, kit::Border::Normal, 33.0);
        draw_swatch(ui, swatch, rgba);
        if e.enter || e.left {
            if let Some(c) = parse_hex(&e.text) { a.accent = hex_text(c); }
            ui.ctx().data_mut(|d| { d.remove::<bool>(editing_id); d.remove::<String>(id.with("draft")); });
            if e.enter {
                ui.memory_mut(|m| m.surrender_focus(id));
                open(ui, i);
            }
        }
        return;
    }
    let resp = ui.interact(rect, id.with("field"), Sense::click());
    kit::field_frame(ui, rect, false, kit::Border::Normal);
    draw_swatch(ui, swatch, rgba);
    let set = !a.accent.is_empty();
    let shown = if set { a.accent.clone() } else { t!("build-setting-live-activity-unset") };
    kit::text(ui, pos2(rect.left() + 33.0, rect.center().y), Align2::LEFT_CENTER, &shown, regular(kit::BODY), if set { tone(ui, TEXT) } else { tone(ui, MUTED) });
    let swatch_resp = ui.interact(swatch.expand(3.0), id.with("swatch"), Sense::click());
    let mut cleared = false;
    if set {
        let c = pos2(rect.right() - 16.0, rect.center().y);
        let r = ui.interact(Rect::from_center_size(c, vec2(18.0, 18.0)), id.with("clear"), Sense::click());
        ui.painter().text(c, Align2::CENTER_CENTER, icon::X.to_string(), lucide(13.0), if r.hovered() { tone(ui, TEXT) } else { tone(ui, MUTED) });
        if r.clicked() { a.accent.clear(); cleared = true; }
    }
    if resp.hovered() || swatch_resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if swatch_resp.clicked() {
        open(ui, i);
    } else if resp.clicked() && !cleared {
        ui.ctx().data_mut(|d| d.insert_temp(editing_id, true));
        ui.memory_mut(|m| m.request_focus(id));
    }
}

fn draw_swatch(ui: &Ui, r: Rect, rgba: Option<[u8; 4]>) {
    let p = ui.painter();
    match rgba {
        Some(c) => {
            if c[3] < 255 { checker(ui, r, 3.0); }
            p.rect_filled(r, 3, color(c));
        }
        None => { p.rect_stroke(r, 3, Stroke::new(1.0, tone(ui, SWATCH_EDGE)), StrokeKind::Inside); }
    }
}
fn checker(ui: &Ui, r: Rect, radius: f32) {
    let p = ui.painter().with_clip_rect(r);
    p.rect_filled(r, radius, tone(ui, Role::BuildSettingLiveActivityCheckerBase));
    let n = 4.0;
    let mut y = r.top();
    let mut row = 0;
    while y < r.bottom() {
        let mut x = r.left() + if row % 2 == 0 { 0.0 } else { n };
        while x < r.right() {
            p.rect_filled(Rect::from_min_size(pos2(x, y), vec2(n, n)), 0, tone(ui, Role::BuildSettingLiveActivityCheckerSquare));
            x += 2.0 * n;
        }
        y += n;
        row += 1;
    }
}

pub fn show(app: &mut FlowApp, ui: &mut Ui) {
    let mut s = load(ui);
    let Some(i) = s.open else { return };
    let mut list = super::stored(&app.project);
    let anchor = ui.ctx().data(|d| d.get_temp::<Rect>(anchor_id(i)));
    let (Some(a), Some(anchor)) = (list.get(i).cloned(), anchor) else { s.open = None; save(ui, s); return };
    let current = super::accent_rgba(&app.project, &a.accent);
    let shown = current.unwrap_or([0x4B, 0x39, 0xEF, 0xFF]);
    if s.seen != Some(shown) && s.drag == 0 {
        let hsva = rgb_to_hsv(shown);
        s.hsva = if hsva[1] == 0.0 && s.seen.is_some() { [s.hsva[0], 0.0, hsva[2], hsva[3]] } else { hsva };
        s.seen = Some(shown);
    }
    let ctx = ui.ctx().clone();
    let screen = ctx.content_rect();
    let height = if s.theme { THEME_HEIGHT } else { CUSTOM_HEIGHT };
    let mut top = anchor.bottom() + 4.0;
    if top + height > screen.bottom() - 9.0 { top = screen.bottom() - 9.0 - height; }
    let origin = pos2(anchor.right() + 7.0, top.max(screen.top() + 4.0));
    let mut picked: Option<String> = None;
    let mut close = ctx.input(|inp| inp.key_pressed(egui::Key::Escape));
    let area = egui::Area::new(Id::new("live-activities-picker-area")).order(egui::Order::Foreground).fixed_pos(origin).show(&ctx, |ui| {
        let (panel, _) = ui.allocate_exact_size(vec2(WIDTH, height), Sense::click());
        let p = ui.painter();
        p.add(egui::epaint::Shadow { offset: [0, 6], blur: 18, spread: 0, color: tone(ui, Role::BuildSettingLiveActivityPickerShadow) }.as_shape(panel, 8));
        p.rect(panel, 8, tone(ui, PANEL), Stroke::new(1.0, tone(ui, FIELD_BORDER)), StrokeKind::Inside);
        let (x, y) = (panel.left(), panel.top());
        let seg = Rect::from_min_size(pos2(x + 12.0, y + 10.0), vec2(150.0, 32.0));
        ui.painter().rect(seg, 8, tone(ui, SEGMENT), Stroke::new(1.0, tone(ui, Role::BuildSettingLiveActivitySegmentEdge)), StrokeKind::Inside);
        for (k, (name, cx)) in [(t!("build-setting-live-activity-custom"), x + 51.0), (t!("build-setting-live-activity-theme"), x + 124.0)].into_iter().enumerate() {
            let chosen = s.theme == (k == 1);
            let tab = Rect::from_center_size(pos2(cx, y + 26.0), vec2(70.0, 24.0));
            let r = ui.interact(tab, Id::new(("live-activities-picker-tab", k)), Sense::click());
            if chosen { ui.painter().rect(tab, 5, tone(ui, PANEL), Stroke::new(1.0, tone(ui, Role::BuildSettingLiveActivityTabEdge)), StrokeKind::Inside); }
            ui.painter().text(tab.center(), Align2::CENTER_CENTER, &name, semibold(13.0), if chosen { tone(ui, TEXT) } else { tone(ui, MUTED) });
            if r.clicked() && !chosen {
                s.theme = k == 1;
                s.format_open = false;
                if s.theme { ui.ctx().data_mut(|d| d.insert_temp(Id::new("live-activities-theme-search").with("want-focus"), true)); }
            }
        }
        if !s.theme {
            let r = icon_button(ui, pos2(x + 202.0, y + 26.0), PIPETTE, Id::new("live-activities-pipette"), &t!("build-setting-live-activity-pick-from-screen"));
            let sample = Rect::from_center_size(r.rect.center(), vec2(24.0, 24.0));
            if let Some(c) = sampler(ui, sample, shown) { picked = Some(hex_text(c)); }
        }
        if icon_button(ui, pos2(x + 234.0, y + 26.0), ERASER, Id::new("live-activities-eraser"), &t!("build-setting-live-activity-clear")).clicked() {
            picked = Some(String::new());
            close = true;
        }
        if icon_button(ui, pos2(x + 266.0, y + 26.0), icon::X, Id::new("live-activities-picker-close"), "").clicked() { close = true; }
        if s.theme {
            if let Some(name) = theme_tab(ui, &app.project, x, y, &a.accent) { picked = Some(name); }
        } else if let Some(v) = custom_tab(ui, &app.project, &mut s, x, y, shown, &a.accent) {
            picked = Some(v);
        }
    });
    let pointer = ctx.input(|i| i.pointer.interact_pos());
    if ctx.input(|i| i.pointer.any_pressed()) && pointer.is_some_and(|p| !area.response.rect.contains(p) && !anchor.contains(p)) && s.drag == 0 {
        close = true;
    }
    if !ctx.input(|i| i.pointer.any_down()) { s.drag = 0; }
    if let Some(v) = picked {
        if let Some(c) = parse_hex(&v) { remember(&ctx, c); }
        list[i].accent = v;
        super::store(app.project.scope(), &list);
    }
    if close { s.open = None; s.format_open = false; }
    save(ui, s);
}

fn icon_button(ui: &mut Ui, c: egui::Pos2, glyph: char, id: Id, tooltip: &str) -> egui::Response {
    let r = kit::icon_box(ui, c, glyph, id, kit::IconLook::COLOR_PICKER, false);
    if !tooltip.is_empty() { super::tip_below_at(ui, id, Rect::from_center_size(c, vec2(26.0, 26.0)), tooltip, 13.0); }
    r
}

fn sampler(ui: &mut Ui, rect: Rect, current: [u8; 4]) -> Option<[u8; 4]> {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight)));
    child.set_opacity(0.0);
    let before = ui.ctx().style();
    ui.ctx().style_mut(|st| st.interaction.tooltip_delay = f32::INFINITY);
    let picked = fullapp_platform::color_sampler::button(&mut child, SAMPLER_ID, current);
    ui.ctx().set_style(before);
    picked
}

fn remember(ctx: &egui::Context, c: [u8; 4]) {
    let id = Id::new("live-activities-recent");
    let mut recent = ctx.data(|d| d.get_temp::<Vec<[u8; 4]>>(id)).unwrap_or_else(default_recent);
    recent.retain(|r| *r != c);
    recent.insert(0, c);
    recent.truncate(16);
    ctx.data_mut(|d| d.insert_temp(id, recent));
}
fn default_recent() -> Vec<[u8; 4]> {
    RECENT.iter().enumerate().map(|(k, v)| [(v >> 16) as u8, (v >> 8) as u8, *v as u8, if k == 15 { 0 } else { 255 }]).collect()
}

fn swatches(ui: &mut Ui, x: f32, cy: f32, colors: &[[u8; 4]], ring: Option<usize>, id: Id) -> Option<usize> {
    let mut clicked = None;
    for (k, c) in colors.iter().enumerate() {
        let r = Rect::from_center_size(pos2(x + 25.0 + 33.0 * k as f32, cy), vec2(19.0, 19.0));
        let resp = ui.interact(r.expand(4.0), id.with(k), Sense::click());
        if c[3] < 255 { checker(ui, r, 4.0); }
        ui.painter().rect(r, 4, color(*c), Stroke::new(1.0, tone(ui, Role::BuildSettingLiveActivitySwatchRim)), StrokeKind::Inside);
        if ring == Some(k) { ui.painter().rect_stroke(r.expand(4.0), 6, Stroke::new(1.5, tone(ui, ACCENT)), StrokeKind::Inside); }
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() { clicked = Some(k); }
    }
    clicked
}

fn custom_tab(ui: &mut Ui, p: &crate::core::model::Project, s: &mut State, x: f32, y: f32, shown: [u8; 4], accent: &str) -> Option<String> {
    let mut out = None;
    let hue_rgb = hsv_to_rgb([s.hsva[0], 1.0, 1.0, 1.0]);
    let sv = Rect::from_min_size(pos2(x + 12.0, y + 48.0), vec2(264.0, 168.0));
    let n = 24;
    let mut mesh = egui::Mesh::default();
    for row in 0..=n {
        for col in 0..=n {
            let (fs, fv) = (col as f32 / n as f32, 1.0 - row as f32 / n as f32);
            let c = hsv_to_rgb([s.hsva[0], fs, fv, 1.0]);
            mesh.colored_vertex(pos2(sv.left() + sv.width() * col as f32 / n as f32, sv.top() + sv.height() * row as f32 / n as f32), color(c));
        }
    }
    for row in 0..n {
        for col in 0..n {
            let a = (row * (n + 1) + col) as u32;
            mesh.add_triangle(a, a + 1, a + n as u32 + 2);
            mesh.add_triangle(a, a + n as u32 + 2, a + n as u32 + 1);
        }
    }
    let _ = hue_rgb;
    ui.painter().add(egui::Shape::mesh(mesh));
    ui.painter().rect_stroke(sv.expand(2.0), 8, Stroke::new(4.0, tone(ui, PANEL)), StrokeKind::Inside);
    let sv_resp = ui.interact(sv, Id::new("live-activities-sv"), Sense::click_and_drag());
    let hue = Rect::from_min_size(pos2(x + 54.0, y + 228.0), vec2(222.0, 14.0));
    let alpha = Rect::from_min_size(pos2(x + 54.0, y + 250.0), vec2(222.0, 14.0));
    let hue_resp = ui.interact(hue.expand2(vec2(0.0, 3.0)), Id::new("live-activities-hue"), Sense::click_and_drag());
    let alpha_resp = ui.interact(alpha.expand2(vec2(0.0, 3.0)), Id::new("live-activities-alpha"), Sense::click_and_drag());
    let pointer = ui.input(|i| i.pointer.interact_pos());
    if sv_resp.is_pointer_button_down_on() { s.drag = 1; }
    if hue_resp.is_pointer_button_down_on() { s.drag = 2; }
    if alpha_resp.is_pointer_button_down_on() { s.drag = 3; }
    let mut changed = false;
    if let (Some(pt), true) = (pointer, s.drag != 0 && ui.input(|i| i.pointer.any_down())) {
        match s.drag {
            1 => { s.hsva[1] = ((pt.x - sv.left()) / sv.width()).clamp(0.0, 1.0); s.hsva[2] = 1.0 - ((pt.y - sv.top()) / sv.height()).clamp(0.0, 1.0); }
            2 => { s.hsva[0] = ((pt.x - hue.left()) / hue.width()).clamp(0.0, 1.0) * 360.0; }
            _ => { s.hsva[3] = ((pt.x - alpha.left()) / alpha.width()).clamp(0.0, 1.0); }
        }
        changed = true;
    }
    let knob = |ui: &Ui, c: egui::Pos2, fill: Color32| {
        ui.painter().circle(c, 8.0, fill, Stroke::new(2.0, tone(ui, Role::Knob)));
    };
    let sv_knob = pos2(sv.left() + s.hsva[1] * sv.width(), sv.top() + (1.0 - s.hsva[2]) * sv.height());
    knob(ui, sv_knob, color(hsv_to_rgb([s.hsva[0], s.hsva[1], s.hsva[2], 1.0])));
    let mut mesh = egui::Mesh::default();
    let steps = 36;
    let inner = hue.shrink2(vec2(7.0, 0.0));
    for k in 0..=steps {
        let f = k as f32 / steps as f32;
        let c = color(hsv_to_rgb([f * 360.0, 1.0, 1.0, 1.0]));
        let xx = inner.left() + inner.width() * f;
        mesh.colored_vertex(pos2(xx, inner.top()), c);
        mesh.colored_vertex(pos2(xx, inner.bottom()), c);
    }
    for k in 0..steps as u32 { mesh.add_triangle(2 * k, 2 * k + 1, 2 * k + 2); mesh.add_triangle(2 * k + 1, 2 * k + 3, 2 * k + 2); }
    ui.painter().rect_filled(Rect::from_min_max(hue.min, pos2(inner.left() + 1.0, hue.bottom())), egui::CornerRadius { nw: 7, sw: 7, ne: 0, se: 0 }, color([255, 0, 0, 255]));
    ui.painter().rect_filled(Rect::from_min_max(pos2(inner.right() - 1.0, hue.top()), hue.max), egui::CornerRadius { nw: 0, sw: 0, ne: 7, se: 7 }, color([255, 0, 0, 255]));
    ui.painter().add(egui::Shape::mesh(mesh));
    knob(ui, pos2(inner.left() + inner.width() * s.hsva[0] / 360.0, hue.center().y), color(hue_rgb));
    checker(ui, alpha, 7.0);
    let opaque = hsv_to_rgb([s.hsva[0], s.hsva[1], s.hsva[2], 1.0]);
    let mut mesh = egui::Mesh::default();
    let ai = alpha.shrink2(vec2(7.0, 0.0));
    for (k, f) in [0.0f32, 1.0].into_iter().enumerate() {
        let c = Color32::from_rgba_unmultiplied(opaque[0], opaque[1], opaque[2], (f * 255.0) as u8);
        let xx = ai.left() + ai.width() * f;
        mesh.colored_vertex(pos2(xx, ai.top()), c);
        mesh.colored_vertex(pos2(xx, ai.bottom()), c);
        let _ = k;
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    ui.painter().add(egui::Shape::mesh(mesh));
    ui.painter().rect_filled(Rect::from_min_max(pos2(ai.right() - 1.0, alpha.top()), alpha.max), egui::CornerRadius { nw: 0, sw: 0, ne: 7, se: 7 }, color(opaque));
    knob(ui, pos2(ai.left() + ai.width() * s.hsva[3], alpha.center().y), color(opaque));
    let sw = Rect::from_min_size(pos2(x + 12.0, y + 230.0), vec2(31.0, 31.0));
    if shown[3] < 255 { checker(ui, sw, 6.0); }
    ui.painter().rect_filled(sw, 6, color(shown));
    if changed {
        let c = hsv_to_rgb(s.hsva);
        s.seen = Some(c);
        out = Some(hex_text(c));
    }
    let fy = y + 276.0;
    let fmt = Rect::from_min_size(pos2(x + 12.0, fy), vec2(71.0, 30.0));
    let fr = ui.interact(fmt, Id::new("live-activities-format"), Sense::click());
    kit::field_frame(ui, fmt, false, kit::Border::Normal);
    ui.painter().text(pos2(fmt.left() + 11.0, fmt.center().y), Align2::LEFT_CENTER, FORMATS[s.format], regular(kit::BODY), tone(ui, TEXT));
    ui.painter().text(pos2(fmt.right() - 15.0, fmt.center().y + 0.5), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide(12.0), tone(ui, MUTED));
    if fr.clicked() { s.format_open = !s.format_open; }
    let opacity = Rect::from_min_size(pos2(x + 222.0, fy), vec2(54.0, 30.0));
    let cur = if changed { hsv_to_rgb(s.hsva) } else { shown };
    match s.format {
        0 => {
            let f = Rect::from_min_size(pos2(x + 90.0, fy), vec2(126.0, 30.0));
            let hex = format!("{:02X}{:02X}{:02X}", cur[0], cur[1], cur[2]);
            let e = kit::edit_inset(ui, f, Id::new("live-activities-hex"), &hex, "", |c| c.is_ascii_hexdigit(), kit::Border::Normal, 18.0);
            ui.painter().text(pos2(f.left() + 8.0, f.center().y), Align2::LEFT_CENTER, "#", regular(kit::BODY), tone(ui, MUTED));
            if e.changed && e.text.len() == 6 {
                if let Some(mut c) = parse_hex(&e.text) { c[3] = cur[3]; out = Some(hex_text(c)); }
            }
        }
        k => {
            let values: [u32; 3] = if k == 1 { [cur[0] as u32, cur[1] as u32, cur[2] as u32] } else { rgb_to_hsl(cur) };
            let max = if k == 1 { [255, 255, 255] } else { [359, 100, 100] };
            let mut v = values;
            for j in 0..3 {
                let f = Rect::from_min_size(pos2(x + 90.0 + 43.5 * j as f32, fy), vec2(38.0, 30.0));
                let e = kit::edit_inset(ui, f, Id::new(("live-activities-channel-value", k, j)), &values[j].to_string(), "", kit::digits, kit::Border::Normal, 7.0);
                if e.changed { if let Ok(n) = e.text.parse::<u32>() { v[j] = n.min(max[j]); } }
            }
            if v != values {
                let c = if k == 1 { [v[0] as u8, v[1] as u8, v[2] as u8, cur[3]] } else { hsl_to_rgb(v[0] as f32, v[1] as f32, v[2] as f32, cur[3]) };
                out = Some(hex_text(c));
            }
        }
    }
    let percent = ((cur[3] as f32 / 255.0) * 100.0).round() as u32;
    let e = kit::edit_inset(ui, opacity, Id::new("live-activities-opacity"), &percent.to_string(), "", kit::digits, kit::Border::Normal, 9.0);
    ui.painter().text(pos2(opacity.right() - 8.0, opacity.center().y), Align2::RIGHT_CENTER, "%", regular(kit::BODY), tone(ui, MUTED));
    if e.changed {
        if let Ok(n) = e.text.parse::<u32>() {
            let mut c = cur;
            c[3] = ((n.min(100) as f32 / 100.0) * 255.0).round() as u8;
            out = Some(hex_text(c));
        }
    }
    kit::text(ui, pos2(x + 12.0, y + 326.0), Align2::LEFT_CENTER, &t!("build-setting-live-activity-recent"), regular(12.0), tone(ui, MUTED));
    let recent = ui.ctx().data(|d| d.get_temp::<Vec<[u8; 4]>>(Id::new("live-activities-recent"))).unwrap_or_else(default_recent);
    for (row, cy) in [y + 354.0, y + 387.0].into_iter().enumerate() {
        let part: Vec<[u8; 4]> = recent.iter().skip(row * 8).take(8).copied().collect();
        if let Some(k) = swatches(ui, x, cy, &part, None, Id::new(("live-activities-recent", row))) { out = Some(hex_text(part[k])); }
    }
    kit::text(ui, pos2(x + 12.0, y + 421.0), Align2::LEFT_CENTER, &t!("build-setting-live-activity-project-colors"), regular(12.0), tone(ui, MUTED));
    let theme = super::theme_colors(p);
    for (row, cy) in [y + 449.0, y + 482.0].into_iter().enumerate() {
        let part: Vec<(String, [u8; 4])> = theme.iter().skip(row * 8).take(8).cloned().collect();
        let colors: Vec<[u8; 4]> = part.iter().map(|(_, c)| *c).collect();
        let ring = part.iter().position(|(n, _)| n == accent);
        if let Some(k) = swatches(ui, x, cy, &colors, ring, Id::new(("live-activities-project", row))) { out = Some(part[k].0.clone()); }
    }
    if s.format_open {
        let menu = Rect::from_min_size(pos2(fmt.left(), fmt.bottom() + 5.0), vec2(119.0, 3.0 * 32.0 + 8.0));
        let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new("live-activities-format-menu")));
        painter.rect(menu, 8, tone(ui, PANEL), Stroke::new(1.0, tone(ui, FIELD_BORDER)), StrokeKind::Inside);
        let hovered_any = (0..3).any(|k| ui.rect_contains_pointer(Rect::from_min_size(pos2(menu.left() + 4.0, menu.top() + 4.0 + 32.0 * k as f32), vec2(menu.width() - 8.0, 32.0))));
        let mut chosen = None;
        for (k, name) in FORMATS.iter().enumerate() {
            let item = Rect::from_min_size(pos2(menu.left() + 4.0, menu.top() + 4.0 + 32.0 * k as f32), vec2(menu.width() - 8.0, 32.0));
            let r = ui.interact(item, Id::new(("live-activities-format-item", k)), Sense::click());
            let lit = if hovered_any { r.hovered() } else { k == s.format };
            if lit { painter.rect_filled(item.shrink2(vec2(0.0, 1.0)), 6, tone(ui, MENU_HIGHLIGHT)); }
            painter.text(pos2(item.left() + 9.0, item.center().y), Align2::LEFT_CENTER, *name, regular(kit::BODY), tone(ui, TEXT));
            if k == s.format { painter.text(pos2(item.right() - 15.0, item.center().y), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(13.0), tone(ui, TEXT)); }
            if r.clicked() { chosen = Some(k); }
        }
        if let Some(k) = chosen { s.format = k; s.format_open = false; }
        else if ui.input(|i| i.pointer.any_click()) && !fr.clicked() && !menu.contains(pointer.unwrap_or_default()) { s.format_open = false; }
    }
    out
}

fn theme_tab(ui: &mut Ui, p: &crate::core::model::Project, x: f32, y: f32, accent: &str) -> Option<String> {
    let search = Rect::from_min_size(pos2(x + 12.0, y + 48.0), vec2(264.0, 32.0));
    let id = Id::new("live-activities-theme-search");
    if ui.ctx().data(|d| d.get_temp::<bool>(id.with("want-focus")).unwrap_or(false)) {
        if ui.memory(|m| m.has_focus(id)) { ui.ctx().data_mut(|d| d.remove::<bool>(id.with("want-focus"))); } else { ui.memory_mut(|m| m.request_focus(id)); }
    }
    let saved = ui.ctx().data(|d| d.get_temp::<String>(id.with("query"))).unwrap_or_default();
    let e = kit::edit_inset(ui, search, id, &saved, &t!("build-setting-live-activity-search-theme-colors"), kit::any, kit::Border::Normal, 33.0);
    if e.changed { ui.ctx().data_mut(|d| d.insert_temp(id.with("query"), e.text.clone())); }
    ui.painter().text(pos2(search.left() + 19.0, search.center().y), Align2::CENTER_CENTER, SEARCH.to_string(), lucide(13.0), tone(ui, MUTED));
    let query = e.text.to_lowercase();
    let colors: Vec<(String, [u8; 4])> = super::theme_colors(p).into_iter().filter(|(n, _)| n.to_lowercase().contains(&query)).collect();
    let list = Rect::from_min_max(pos2(x + 1.0, y + 86.0), pos2(x + WIDTH - 1.0, y + THEME_HEIGHT - 8.0));
    let mut out = None;
    let offset_id = Id::new("live-activities-theme-offset");
    let mut offset = ui.ctx().data(|d| d.get_temp::<f32>(offset_id)).unwrap_or(0.0);
    let panel = Rect::from_min_size(pos2(x, y), vec2(WIDTH, THEME_HEIGHT));
    if ui.rect_contains_pointer(panel) { offset -= ui.input(|i| i.smooth_scroll_delta.y); }
    offset = offset.clamp(0.0, (colors.len() as f32 * 32.0 - list.height()).max(0.0));
    ui.ctx().data_mut(|d| d.insert_temp(offset_id, offset));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list));
    child.set_clip_rect(list);
    {
        let ui = &mut child;
        for (k, (name, c)) in colors.iter().enumerate() {
            let row = Rect::from_min_size(pos2(list.left(), list.top() - 1.0 + k as f32 * 32.0 - offset), vec2(list.width(), 32.0));
            if row.bottom() < list.top() || row.top() > list.bottom() { continue; }
            let resp = ui.interact(row.intersect(list), Id::new(("live-activities-theme-row", k)), Sense::click());
            let item = Rect::from_min_max(pos2(row.left() + 7.0, row.top()), pos2(row.right() - 7.0, row.bottom()));
            if resp.hovered() || name == accent { ui.painter().rect_filled(item, 6, tone(ui, MENU_HIGHLIGHT)); }
            let sw = Rect::from_center_size(pos2(row.left() + 27.0, row.center().y), vec2(13.0, 13.0));
            if c[3] < 255 { checker(ui, sw, 3.0); }
            ui.painter().rect(sw, 3, color(*c), Stroke::new(1.0, tone(ui, Role::BuildSettingLiveActivitySwatchRimSoft)), StrokeKind::Inside);
            ui.painter().text(pos2(row.left() + 45.0, row.center().y), Align2::LEFT_CENTER, name, regular(kit::BODY), tone(ui, TEXT));
            let chosen = name == accent;
            if chosen { ui.painter().text(pos2(row.right() - 22.0, row.center().y), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(13.0), tone(ui, super::LAVENDER_ROLE)); }
            ui.painter().text(pos2(row.right() - if chosen { 41.0 } else { 21.0 }, row.center().y), Align2::RIGHT_CENTER, format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]), regular(12.0), tone(ui, MUTED));
            if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
            if resp.clicked() { out = Some(name.clone()); }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_spaces_round_trip_as_the_original_shows_them() {
        assert_eq!(rgb_to_hsl([0xFF, 0x59, 0x63, 255]), [356, 100, 67]);
        assert_eq!(hsv_to_rgb(rgb_to_hsv([0x4B, 0x39, 0xEF, 255])), [0x4B, 0x39, 0xEF, 255]);
        assert_eq!(hsl_to_rgb(0.0, 100.0, 50.0, 255), [255, 0, 0, 255]);
        assert_eq!(hsv_to_rgb([120.0, 1.0, 1.0, 0.5]), [0, 255, 0, 128]);
    }
}
