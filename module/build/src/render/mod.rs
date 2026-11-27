use crate::core::model::*;
use egui::{epaint, pos2, vec2, Align2, Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};
use std::collections::HashMap;
pub use crate::widget::toggle_icon::toggle_off_icon;

pub use crate::editor::canvas::{OVERFLOW_BAND_SHARE, OVERFLOW_LABEL_SIZE, OVERFLOW_STRIPE_END};

pub fn overflow_pixels(value: f32) -> String {
    if value > 10.0 {
        format!("{value:.0}")
    } else if value > 1.0 {
        format!("{value:.1}")
    } else {
        let decimals = (2 - value.abs().log10().floor() as i32).max(0) as usize;
        format!("{value:.decimals$}")
    }
}

#[derive(Clone, Default, Debug)]
pub struct RtVal {
    pub text: String,
    pub on: Option<bool>,
    pub num: Option<f32>,
    pub sel: Option<usize>,
    pub multi: Vec<usize>,
    pub points: Vec<Vec<(f32, f32)>>,
    pub draft: String,
    pub scroll: f32,
    pub scroll_fraction: Option<f32>,
    pub drag_y: f32,
}

#[derive(Clone, Default)]
pub struct Runtime {
    pub text_scale: Option<f32>,
    pub show_overflows: bool,
    pub live_inputs: bool,
    pub vals: HashMap<u64, RtVal>,
    pub app_state: HashMap<String, String>,
    pub constants: HashMap<String, String>,
    pub page_state: HashMap<String, String>,
    pub animation_starts: HashMap<u64, f64>,
}

impl Runtime {
    pub fn resolve(&self, text: &str) -> String {
        if let Some(binding) = crate::editor::code::custom::decode(text) { return format!("ƒ {} · Dart Preview", binding.name); }
        let mut values = self.constants.clone();
        values.extend(self.page_state.clone());
        values.extend(self.app_state.clone());
        if text.contains(crate::editor::data::variable_sources::WIDGET_REF) {
            for id in self.vals.keys() {
                if let Some(v) = self.widget_value(*id) {
                    values.insert(format!("{}{id}", crate::editor::data::variable_sources::WIDGET_REF), v);
                }
            }
        }
        crate::studio::resolve_vars(text, &values)
    }

    pub fn widget_value(&self, id: u64) -> Option<String> {
        let v = self.vals.get(&id)?;
        Some(match (v.on, v.num) {
            (Some(on), _) => on.to_string(),
            (None, Some(num)) => num.to_string(),
            _ => v.text.clone(),
        })
    }

    pub fn from_project(p: &Project) -> Runtime {
        let mut r = Runtime::default();
        r.constants.insert("__random_seed".into(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos().to_string());
        for v in &p.app_state {
            r.app_state.insert(v.name.clone(), v.default.clone());
        }
        for v in &p.constants { r.constants.insert(v.name.clone(), v.default.clone()); }
        let environments=crate::setting::project_setup::environment::model::environments(p);
        let index=environments.iter().position(|n|n==crate::editor::data::schema::env_name(&p.current_env)).unwrap_or(0);
        for value in &p.env_values {if !value.private {r.constants.insert(format!("env.{}",value.name),value.values.get(index).cloned().unwrap_or_default());}}
        r
    }
}

pub fn initial_value(v: &crate::core::model::Variable) -> String {
    use crate::core::model::VarType;
    if !v.default.trim().is_empty() || v.is_list { return v.default.clone(); }
    match v.ty { VarType::Integer => "0".into(), VarType::Double => "0.0".into(), VarType::Boolean => "false".into(), _ => v.default.clone() }
}

#[derive(Clone, Debug)]
pub struct Placed {
    pub id: u64,
    pub kind: Kind,
    pub rect: Rect,
    pub depth: usize,
    pub in_component: Option<u64>,
    pub scroll_extent: f32,
    pub scroll_horizontal: bool,
    pub parts: Vec<Rect>,
}

pub struct Renderer<'a> {
    pub project: &'a Project,
    pub rt: &'a Runtime,
    pub painter: Painter,
    pub dark: bool,
    pub s: f32,
    pub preview: bool,
    pub time: f64,
    pub out: Vec<Placed>,
    pub anim_t0: f64,
    pub viewport: Vec2,
    pub backdrop: Option<Color32>,
}

pub fn resolve_text(project: &Project, rt: &Runtime, text: &str) -> String {
    if let Some(binding) = crate::editor::code::custom::decode(text) { return format!("ƒ {} · Dart Preview", binding.name); }
    let localized = crate::localization::preview_text(project,text);
    let text = localized.as_str();
    if !text.contains("{{") {
        return text.to_string();
    }
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find("{{") {
        out.push_str(&rest[..i]);
        if let Some(j) = rest[i..].find("}}") {
            let key = rest[i + 2..i + j].trim();
            match rt.app_state.get(key).or_else(|| rt.page_state.get(key))
                .or_else(|| rt.constants.get(key)) {
                Some(v) => out.push_str(v),
                None => {
                    out.push('[');
                    out.push_str(key);
                    out.push(']');
                }
            }
            rest = &rest[i + j + 2..];
        } else {
            out.push_str(&rest[i..]);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

pub fn c32(c: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

pub fn atlas_safe_font(ctx: &egui::Context, font: egui::FontId) -> egui::FontId {
    let max = ctx.fonts(|f| f.max_texture_side()) as f32 / ctx.pixels_per_point().max(0.1) / 2.0;
    let size = if font.size.is_finite() { font.size.clamp(0.0, max) } else { 0.0 };
    egui::FontId { size, ..font }
}

pub fn icon_glyph(name: &str) -> char {
    crate::editor::property::icon_picker::glyph(name)
}

pub const ICON_NAMES: &[&str] = &[
    "home", "person", "settings_outlined", "search", "favorite", "favorite_border", "star", "star_border", "add", "close",
    "check", "arrow_back", "arrow_forward", "chevron_right", "chevron_left", "menu", "notifications", "mail",
    "shopping_cart", "calendar_today", "share", "more_vert", "play_arrow", "chat", "location_on", "camera_alt", "lock",
    "info", "logout", "delete", "edit", "phone", "image", "bookmark", "flight", "music_note", "timer", "light_mode",
    "dark_mode",
];

pub fn align_self(n: &Node) -> Option<(f32, f32)> {
    let (x, y) = n.props.spec.get("align_self")?.split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

pub const BUILDER_COPIES: usize = 4;
pub const BUILDER_COPY_OPACITY: f32 = 0.55;

const HINT_FONT: f32 = 14.0;
const HINT_GREY: Color32 = Color32::from_rgb(0x9E, 0x9E, 0x9E);
const HINT_ORANGE: Color32 = Color32::from_rgb(0xEF, 0x8B, 0x5F);

pub enum Hint {
    Example(&'static str, bool, bool),
    Corners,
    Grid,
    Lines(&'static str, bool, f32),
    Staggered,
}

const STAGGERED_TILES: [(usize, f32, [u8; 3]); 7] = [
    (0, 255.0, [0x77, 0x82, 0x80]), (0, 255.0, [0x82, 0x7C, 0x77]), (0, 112.0, [0x89, 0x76, 0x77]),
    (1, 128.0, [0x72, 0x7C, 0x6E]), (1, 254.0, [0x63, 0x68, 0x6A]), (1, 128.0, [0x70, 0x73, 0x6E]), (1, 254.0, [0xAA, 0x9E, 0x90]),
];

pub fn builder_hint(n: &Node) -> Option<Hint> {
    if !n.children.is_empty() { return None; }
    Some(match n.kind {
        Kind::Column => Hint::Example("Column", true, false),
        Kind::Row => Hint::Example("Row", false, false),
        Kind::Flex if lays_out_across(n) => Hint::Example("Horizontal Flex", false, false),
        Kind::Flex => Hint::Example("Vertical Flex", true, false),
        Kind::ListView if !lays_out_across(n) => Hint::Example("List", true, true),
        Kind::Stack => Hint::Corners,
        Kind::GridView => Hint::Grid,
        Kind::Draggable => Hint::Lines("Add child here\nto make it\ndraggable", false, 14.0),
        Kind::DragTarget => Hint::Lines("Add child here\nto receive\ndraggables", false, 14.0),
        Kind::MouseRegion => Hint::Lines("Add child here\nto change\nmouse cursor", false, 14.0),
        Kind::Transform => Hint::Lines("Add child here\nto transform", false, 14.0),
        Kind::Tooltip => Hint::Lines("Add child here", false, 14.0),
        Kind::Blur => Hint::Lines("Add child\nhere\nto blur", true, 20.0),
        Kind::ShaderWrapper => Hint::Lines("Add child\nhere\nfor shader", true, 20.0),
        Kind::AspectRatio => Hint::Lines("Add child", true, 20.0),
        Kind::StaggeredView => Hint::Staggered,
        _ => return None,
    })
}

fn lays_out_across(n: &Node) -> bool {
    crate::core::model::lays_out_horizontally(n) || (n.kind == Kind::ListView && crate::core::model::list_horizontal(n))
}

pub fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn inter_tight_family() -> FontFamily {
    FontFamily::Name("inter-tight".into())
}

pub fn hsv(h: f32, s: f32, v: f32) -> Color32 {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Color32::from_rgb(((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8)
}

pub fn gradient_rrect(painter: &Painter, rect: Rect, radius: f32, top: Color32, bottom: Color32) {
    let r = radius.min(rect.width() / 2.0).min(rect.height() / 2.0).max(0.0);
    let mut pts = vec![];
    let corners = [
        (pos2(rect.right() - r, rect.top() + r), -90.0f32),
        (pos2(rect.right() - r, rect.bottom() - r), 0.0),
        (pos2(rect.left() + r, rect.bottom() - r), 90.0),
        (pos2(rect.left() + r, rect.top() + r), 180.0),
    ];
    for (c, start) in corners {
        for i in 0..=8 {
            let a = (start + 90.0 * i as f32 / 8.0).to_radians();
            pts.push(c + vec2(a.cos(), a.sin()) * r);
        }
    }
    let col = |p: Pos2| {
        let t = ((p.y - rect.top()) / rect.height().max(1.0)).clamp(0.0, 1.0);
        lerp_color(top, bottom, t)
    };
    let mut mesh = epaint::Mesh::default();
    let center = rect.center();
    mesh.colored_vertex(center, col(center));
    for p in &pts {
        mesh.colored_vertex(*p, col(*p));
    }
    let n = pts.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    painter.add(egui::Shape::mesh(mesh));
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgba_premultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

impl<'a> Renderer<'a> {
    pub fn new(project: &'a Project, rt: &'a Runtime, painter: Painter, dark: bool, s: f32, preview: bool, time: f64) -> Self {
        Renderer { project, rt, painter, dark, s, preview, time, out: vec![], anim_t0: 0.0, viewport: vec2(402.0, 874.0), backdrop: None }
    }

    pub fn color(&self, c: &ColorRef) -> Color32 {
        match c {
            ColorRef::Theme(n) => c32(self.project.theme.color(n, self.dark)),
            ColorRef::Custom(v) => c32(*v),
            ColorRef::None => Color32::TRANSPARENT,
        }
    }

    pub fn tc(&self, name: &str) -> Color32 {
        c32(self.project.theme.color(name, self.dark))
    }

    pub fn sc(&self, p: &WidgetProps, k: Kind, key: &str) -> Color32 {
        self.color(&crate::editor::property::widget_specs::color(p, k, key))
    }

    pub fn resolve(&self, text: &str) -> String {
        resolve_text(self.project, self.rt, text)
    }

    pub(crate) fn rt(&self, id: u64) -> Option<&RtVal> {
        self.rt.vals.get(&id)
    }

    pub fn size(&mut self, n: &Node, max_w: f32, max_h: f32) -> Vec2 {
        crate::render::layout::canvas::measure(self, n, max_w, max_h)
    }

    pub fn draw(&mut self, n: &Node, rect: Rect, depth: usize) {
        crate::render::layout::canvas::draw_in(self, n, rect, depth)
    }

    pub(crate) fn text_color(&self, c: &ColorRef, style: &str) -> Color32 {
        match c {
            ColorRef::None => self.tc(Theme::style_default_color(style)),
            other => self.color(other),
        }
    }

    pub(crate) fn preview_disabled(&self, p: &WidgetProps, slot: usize) -> Option<Color32> {
        let f = p.form();
        (f.disable_options && f.disable_preview && f.disabled_colors[slot] != ColorRef::None).then(|| self.color(&f.disabled_colors[slot]))
    }

    pub(crate) fn draw_check_with(&self, c: Pos2, on: bool, col: Color32, form: Option<&crate::core::model::FormExtras>) {
        let s = self.s;
        let r = Rect::from_center_size(c, Vec2::splat(18.0 * s));
        let circular = form.is_some_and(|f| f.circular_check);
        let cr = if circular { CornerRadius::same((9.0 * s) as u8) } else { CornerRadius::same((form.map(|f| f.check_radius).filter(|v| *v > 0.0).unwrap_or(4.0) * s) as u8) };
        let check = form.map(|f| &f.check_color).filter(|c| **c != ColorRef::None).map(|c| self.color(c)).unwrap_or(Color32::WHITE);
        let border = form.map(|f| &f.check_border_color).filter(|c| **c != ColorRef::None).map(|c| self.color(c)).unwrap_or_else(|| self.tc("Secondary Text"));
        if on {
            self.painter.rect_filled(r, cr, col);
            self.painter.add(egui::Shape::line(
                vec![r.left_center() + vec2(4.0 * s, 0.0), r.center_bottom() + vec2(-1.0 * s, -5.0 * s), r.right_top() + vec2(-4.0 * s, 5.0 * s)],
                Stroke::new(2.0 * s, check),
            ));
        } else {
            self.painter.rect_stroke(r, cr, Stroke::new(2.0 * s, border), StrokeKind::Inside);
        }
    }

    pub(crate) fn draw_switch_with(&self, rect: Rect, on: bool, col: Color32, form: Option<&crate::core::model::FormExtras>) {
        let s = self.s;
        let cr = CornerRadius::same((rect.height() / 2.0) as u8);
        let pick = |c: Option<&ColorRef>| c.filter(|c| **c != ColorRef::None).map(|c| self.color(c));
        let track = if on { pick(form.map(|f| &f.active_track_color)).unwrap_or(col) } else { pick(form.map(|f| &f.inactive_track_color)).unwrap_or_else(|| self.tc("Alternate")) };
        self.painter.rect_filled(rect, cr, track);
        let thumb = if on { if pick(form.map(|f| &f.active_track_color)).is_some() { col } else { Color32::WHITE } } else { pick(form.map(|f| &f.inactive_thumb_color)).unwrap_or(Color32::WHITE) };
        let kx = if on { rect.right() - rect.height() / 2.0 } else { rect.left() + rect.height() / 2.0 };
        self.painter.circle_filled(pos2(kx, rect.center().y), rect.height() / 2.0 - 3.0 * s, thumb);
    }

    pub(crate) fn overflow_band(&self, inner: Rect, overflow: f32, bottom: bool) {
        let s = self.s;
        let band = if bottom {
            Rect::from_min_max(pos2(inner.left(), inner.top() + inner.height() * (1.0 - OVERFLOW_BAND_SHARE)), inner.max)
        } else {
            Rect::from_min_max(pos2(inner.left() + inner.width() * (1.0 - OVERFLOW_BAND_SHARE), inner.top()), inner.max)
        };
        let clip = self.painter.clip_rect();
        let painter = self.painter.with_clip_rect(band.intersect(clip));
        painter.rect_filled(band, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0x00, 0xBF));
        let step = 2.0 * OVERFLOW_STRIPE_END * s;
        let black = Stroke::new(OVERFLOW_STRIPE_END * s / std::f32::consts::SQRT_2, Color32::from_rgba_unmultiplied(0, 0, 0, 0xBF));
        let mut c = ((band.left() + band.top()) / step).floor() * step;
        while c <= band.right() + band.bottom() + step {
            painter.line_segment([pos2(c - band.top(), band.top()), pos2(c - band.bottom(), band.bottom())], black);
            c += step;
        }
        let label = format!("{} OVERFLOWED BY {} PIXELS", if bottom { "BOTTOM" } else { "RIGHT" }, overflow_pixels(overflow / s));
        let painter = self.painter.with_clip_rect(clip);
        let galley = painter.layout_no_wrap(label, FontId::new(OVERFLOW_LABEL_SIZE * s, bold_family()), Color32::from_rgb(0x90, 0x00, 0x00));
        let (w, h) = (galley.size().x, galley.size().y);
        let label_offset = std::hint::black_box(crate::editor::canvas::OVERFLOW_LABEL_OFFSET) as f32 * s;
        if bottom {
            let top_left = pos2(band.center().x - w / 2.0, band.bottom() - label_offset);
            painter.rect_filled(Rect::from_min_size(top_left, vec2(w, h)), CornerRadius::ZERO, Color32::WHITE);
            painter.galley(top_left, galley, Color32::from_rgb(0x90, 0x00, 0x00));
        } else {
            let origin = pos2(band.right() - label_offset, band.center().y);
            painter.rect_filled(Rect::from_min_max(pos2(origin.x - h, origin.y - w / 2.0), pos2(origin.x, origin.y + w / 2.0)), CornerRadius::ZERO, Color32::WHITE);
            painter.add(epaint::TextShape::new(pos2(origin.x, origin.y - w / 2.0), galley, Color32::from_rgb(0x90, 0x00, 0x00)).with_angle(std::f32::consts::FRAC_PI_2));
        }
    }

    pub fn hint_size(&self, n: &Node, w: f32) -> Option<Vec2> {
        let s = self.s;
        let wf = if w.is_finite() { w } else { 412.0 * s };
        Some(match builder_hint(n)? {
            Hint::Example(label, down, full) => {
                let font = FontId::proportional(HINT_FONT * s);
                let tw = |t: &str| self.painter.layout_no_wrap(t.to_string(), font.clone(), Color32::WHITE).size().x;
                if down {
                    let width = if full { wf } else { tw("Example").max(tw(label)) + 18.0 * s };
                    vec2(width, if full { 87.0 } else { 77.0 } * s)
                } else if matches!(n.kind, Kind::Row | Kind::Flex) && !n.props.scroll().scrollable && crate::widget::field::of(&n).get("mainAxisSize").is_none_or(|i| i.value != "min") {
                    vec2(wf, 33.0 * s)
                } else { vec2(tw("Example") + tw(label) + (18.0 + 30.0) * s, 33.0 * s) }
            }
            Hint::Corners => vec2(wf, 17.0 * s),
            Hint::Grid => vec2(wf, (129.0 * 2.0 + 12.0) * s),
            Hint::Staggered => vec2(wf, 700.0 * s),
            Hint::Lines(_, _, _) if n.kind == Kind::AspectRatio => vec2(wf, wf / n.props.aspect().max(0.1)),
            Hint::Lines(..) => Vec2::splat(100.0 * s),
        })
    }

    pub fn draw_hint(&self, n: &Node, r: Rect) -> bool {
        let Some(hint) = builder_hint(n) else { return false };
        let s = self.s;
        let grey = HINT_GREY;
        let font = FontId::proportional(HINT_FONT * s);
        let p = &self.painter;
        match hint {
            Hint::Example(label, down, full) => {
                let arrow = if down { "arrow_downward" } else { "arrow_forward" };
                if down {
                    let icon = if full { 32.0 } else { 20.0 } * s;
                    let cx = r.center().x;
                    p.text(pos2(cx, r.top() + 8.0 * s), Align2::CENTER_TOP, "Example", font.clone(), grey);
                    let iy = r.top() + if full { 42.0 } else { 37.0 } * s;
                    p.text(pos2(cx, iy), Align2::CENTER_CENTER, icon_glyph(arrow), crate::render::nav_icons::font(icon), grey);
                    p.text(pos2(cx, r.top() + if full { 62.0 } else { 52.0 } * s), Align2::CENTER_TOP, label, font, grey);
                } else {
                    let y = r.top() + 8.0 * s;
                    let first = p.text(pos2(r.left() + 9.0 * s, y), Align2::LEFT_TOP, "Example", font.clone(), grey);
                    let ax = first.right() + 6.0 * s;
                    p.text(pos2(ax + 10.0 * s, first.center().y + 1.0 * s), Align2::CENTER_CENTER, icon_glyph(arrow), crate::render::nav_icons::font(20.0 * s), grey);
                    p.text(pos2(ax + 24.0 * s, y), Align2::LEFT_TOP, label, font, grey);
                }
            }
            Hint::Corners => {
                p.text(pos2(r.left() + 19.0 * s, r.top()), Align2::LEFT_TOP, "Top Start", font.clone(), grey);
                p.text(pos2(r.right() - 18.0 * s, r.top()), Align2::RIGHT_TOP, "Bottom End", font, grey);
            }
            Hint::Grid => {
                let horizontal = crate::widget::field::of(&n).get("scrollDirection").is_some_and(|i| i.value == "horizontal");
                let (cw, ch, gap) = if horizontal { let c = (r.height() - 24.0 * s) / 3.0; (c + 12.0 * s, c, 12.0 * s) } else { (r.width() / 3.0, 129.0 * s, 12.0 * s) };
                let cells = [["GridView", "→", "GridView"], ["→", "GridView", "→"], ["GridView", "→", "GridView"]];
                let p = &p.with_clip_rect(r.intersect(p.clip_rect()));
                for (row, labels) in cells.iter().enumerate() {
                    for (col, t) in labels.iter().enumerate() {
                        let c = pos2(r.left() + cw * (col as f32 + 0.5) - if horizontal { gap / 2.0 } else { 0.0 }, r.top() + ch / 2.0 + row as f32 * (ch + gap));
                        if *t == "→" { p.text(c, Align2::CENTER_CENTER, icon_glyph("arrow_forward"), crate::render::nav_icons::font(32.0 * s), grey); }
                        else { p.text(c, Align2::CENTER_CENTER, *t, font.clone(), grey); }
                    }
                }
            }
            Hint::Staggered => {
                let clip = p.with_clip_rect(r.intersect(p.clip_rect()));
                let mut y = [r.top() + 41.0 * s; 2];
                for (column, height, [red, green, blue]) in STAGGERED_TILES {
                    let tile = Rect::from_min_size(pos2(r.left() + (10.0 + 200.0 * column as f32) * s, y[column]), vec2(170.0 * s, height * s));
                    clip.rect_filled(tile, CornerRadius::same((16.0 * s) as u8), Color32::from_rgb(red, green, blue));
                    y[column] += (height + 31.0) * s;
                }
                clip.text(pos2(r.right() - 22.0 * s, r.top() + 1.0 * s), Align2::RIGHT_TOP, "Drag Widgets Here", FontId::proportional(18.0 * s), grey);
            }
            Hint::Lines(text, orange, size) => {
                let col = if orange { HINT_ORANGE } else { grey };
                let mut job = egui::text::LayoutJob::simple(text.to_string(), FontId::proportional(size * s), col, f32::INFINITY);
                job.halign = egui::Align::Center;
                let g = p.layout_job(job);
                let at = pos2(r.center().x, r.center().y - g.size().y / 2.0);
                if n.kind == Kind::Blur {
                    for (dx, dy) in [(-2.0, 0.0), (2.0, 0.0), (0.0, -2.0), (0.0, 2.0), (-1.5, -1.5), (1.5, 1.5), (-1.5, 1.5), (1.5, -1.5), (0.0, 0.0)] {
                        p.galley_with_override_text_color(at + vec2(dx, dy) * s, g.clone(), col.gamma_multiply(0.3));
                    }
                } else {
                    p.galley(at, g, col);
                }
            }
        }
        true
    }

    pub(crate) fn empty_hint(&self, r: Rect, what: &str) {
        if r.height() < 30.0 || r.width() < 60.0 {
            let rr = if r.height() < 30.0 { Rect::from_min_size(r.min, vec2(r.width().max(60.0), 40.0 * self.s)) } else { r };
            self.painter.rect_stroke(rr, CornerRadius::same(4), Stroke::new(1.0, self.tc("Alternate")), StrokeKind::Inside);
            return;
        }
        let s = self.s;
        let c = r.center();
        let box_r = Rect::from_center_size(c - vec2(0.0, 22.0 * s), Vec2::splat(46.0 * s));
        let col = self.tc("Secondary Text");
        self.painter.rect_stroke(box_r, CornerRadius::same((9.0 * s) as u8), Stroke::new(2.5 * s, col), StrokeKind::Inside);
        self.painter.text(box_r.center(), Align2::CENTER_CENTER, "+", FontId::proportional(30.0 * s), col);
        let mut job = egui::text::LayoutJob::simple(format!("Drag Widgets Into\n{what}"), FontId::proportional(15.0 * s), col, 220.0 * s);
        job.halign = egui::Align::Center;
        let g = self.painter.layout_job(job);
        self.painter.galley(pos2(c.x, box_r.bottom() + 14.0 * s), g, col);
    }
}

#[cfg(test)]
mod component_parameter_tests {
    use crate::core::bindings::BindingDart;
    use super::*;
    use crate::core::bindings::{Binding, Source};

    #[test]
    fn defaults_instances_and_nested_arguments_drive_paint_and_layout_without_scope_leaks() {
        let fixture=crate::gate::audit::component_parameters_fixture();
        let project:Project=serde_json::from_str(&serde_json::to_string(&fixture).unwrap()).unwrap();
        let mut runtime=Runtime::from_project(&project);
        runtime.constants.insert("parameter.title".into(),"Page argument".into());
        let mut parameter=Binding::new(Source::ComponentParameter,"title");
        parameter.page=Some(project.components[0].id);
        assert_eq!(crate::editor::data::variable_sources::evaluate(&parameter,Some(&project),&runtime,vec2(600.0,800.0),false).as_deref(),Some("Default component"));
        let box_id=project.components[0].root.children[1].id;
        let ctx=egui::Context::default();crate::setup_style(&ctx);
        for preview in [false,true] {
            let mut boxes=vec![];
            let output=ctx.run(egui::RawInput { screen_rect:Some(Rect::from_min_size(Pos2::ZERO,vec2(600.0,800.0))),..Default::default() },|ctx| {
                let painter=ctx.layer_painter(egui::LayerId::background());
                let mut renderer=Renderer::new(&project,&runtime,painter,false,1.0,preview,0.0);
                let root=&project.pages[0].root;
                let size=renderer.size(root,600.0,800.0);
                renderer.draw(root,Rect::from_min_size(Pos2::ZERO,size),0);
                boxes=renderer.out.iter().filter(|node|node.id==box_id).map(|node|node.rect.size()).collect();
            });
            let _=output;
            let painted=crate::render::layout::paint::painted_texts(&ctx);
            let text:Vec<&str>=painted.iter().map(|(t,_)|t.as_str()).collect();
            for label in ["First component","App driven component","Default component","Nested component"] {
                assert_eq!(text.iter().filter(|&&s|s==label).count(),1,"Missing or repeated {label}: {text:?}");
            }
            assert!(!text.contains(&"Unresolved parameter"));
            assert_eq!(boxes,vec![vec2(140.0,24.0),vec2(230.0,24.0),vec2(170.0,24.0),vec2(260.0,24.0)]);
        }
        assert_eq!(runtime.constants.get("parameter.title").unwrap(),"Page argument");
        assert!(!runtime.constants.keys().any(|key|key.starts_with("component.")));
        assert_eq!(project,fixture);
        let expression=project.components[0].root.children[1].props.bindings["height"].dart(&project);
        assert!(expression.contains("listItem(<int>[12, 24, 48], 1)"),"{expression}");
        let page=crate::export::codegen::page_file(&project,&project.pages[0]).text;
        assert!(page.contains("ParameterCard(title: 'First component', cardWidth: 140.0)"),"{page}");
        assert!(page.contains("context.select<AppState, String>((s) => s.caption)"),"{page}");
        let nested=crate::export::codegen::component_file(&project,&project.components[1]).text;
        assert!(nested.contains("widget.title"));
        assert!(nested.contains("import '/components/parameter_card.dart';"));
        assert!(!nested.contains("import '/components/nested_parameter_card.dart';"));
    }
}

pub mod fa_renamed;
#[allow(dead_code, unused_imports)]
pub mod layout;
pub mod lottie;
pub mod media;
pub mod nav_icons;
pub mod pdf;
pub mod rive;
pub mod shader_canvas;
pub mod shaders;
pub mod status_rules;
pub mod text_engine;
pub mod video;
pub mod widget_icons;
