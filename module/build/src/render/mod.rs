//! What the canvas paints with: the preview's runtime values (`Runtime`), the boxes the editor hit-tests (`Placed`)
//! and the `Renderer`, the painter, zoom and theme a widget's own drawing uses (`widgets::<w>::paint`, the builder's
//! hints, the overflow band, `widgets::platform_paint`). The layout itself is the exact
//! engine's (`crate::render::layout`, doc/phase5/conception_mise_en_page.md): `Renderer::size` and `Renderer::draw` lay a
//! node out and draw it with it, outside a page (thumbnails, previews of a component or of a dragged item).

use crate::core::model::*;
use egui::{epaint, pos2, vec2, Align2, Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};
use std::collections::HashMap;
pub use crate::widget::toggle_icon::toggle_off_icon;

/// DebugOverflowIndicatorMixin as compiled in the App: the marker is the last tenth of the box
/// (_calculateOverflowRegions 0xfeacc0, PP+0x4978), its label sits 8.5 from the edge (PP+0x1b2a58),
/// the stripes repeat every Offset(10, 10) (_indicatorPaint 0xfeb4ec, PP+0x1b2a78); the label's
/// size is a boxed double in the App (7.5 estimated).
pub use crate::editor::canvas::{OVERFLOW_BAND_SHARE, OVERFLOW_LABEL_SIZE, OVERFLOW_STRIPE_END};

/// _formatPixels (0xfe9bf0): above 10 no decimals, above 1 one decimal, else three significant
/// digits (toStringAsPrecision(3)).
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

/// Live values of a running preview (what the user typed, toggled or picked).
#[derive(Clone, Default, Debug)]
pub struct RtVal {
    pub text: String,
    pub on: Option<bool>,
    pub num: Option<f32>,
    pub sel: Option<usize>,
    pub multi: Vec<usize>,
    /// Signature strokes, in 0..1 coordinates of the widget.
    pub points: Vec<Vec<(f32, f32)>>,
    /// Chat input being typed.
    pub draft: String,
    /// A scrollable's offset in logical pixels, or a Scroll To fraction of its furthest offset.
    pub scroll: f32,
    pub scroll_fraction: Option<f32>,
    /// A Swipeable Stack's card dragged down or up (the across drag is `num`).
    pub drag_y: f32,
}

#[derive(Clone, Default)]
pub struct Runtime {
    /// Canvas Settings › Adjust Text Sizing: the scale applied to text styles (none = 1).
    pub text_scale: Option<f32>,
    /// Canvas Settings › Show Overflows: Flutter's overflow bands on Rows and Columns.
    pub show_overflows: bool,
    /// The preview: its text fields are live egui text boxes over the canvas, which draws them without their text.
    pub live_inputs: bool,
    pub vals: HashMap<u64, RtVal>,
    pub app_state: HashMap<String, String>,
    pub constants: HashMap<String, String>,
    /// The shown page's state variables.
    pub page_state: HashMap<String, String>,
    pub animation_starts: HashMap<u64, f64>,
}

impl Runtime {
    pub fn resolve(&self, text: &str) -> String {
        if let Some(binding) = crate::editor::code::custom::decode(text) { return format!("ƒ {} · Dart Preview", binding.name); }
        let mut values = self.constants.clone();
        values.extend(self.page_state.clone());
        values.extend(self.app_state.clone());
        // The widgets' values an action reads ({{widget:57}}).
        if text.contains(crate::editor::data::variable_sources::WIDGET_REF) {
            for id in self.vals.keys() {
                if let Some(v) = self.widget_value(*id) {
                    values.insert(format!("{}{id}", crate::editor::data::variable_sources::WIDGET_REF), v);
                }
            }
        }
        crate::studio::resolve_vars(text, &values)
    }

    /// A widget's value in the preview, as an action reads it (`{{widget:57}}`): its state, number or text.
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

/// A variable's value before anything sets it, as the generated app starts it: its default, else for a number or a
/// Boolean the type's zero (`int _userCredits = 0;`). The exact canvas had an empty text where the app shows « 0 »
/// (VocoStar's Remaining Credits); the editor keeps the empty value (a bound size keeps the widget's own).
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
    /// The (outermost) component when this node is drawn inside a component instance: the editor hits the instance.
    pub in_component: Option<u64>,
    /// How far a scrollable can scroll, in logical pixels (0 for the others).
    pub scroll_extent: f32,
    /// A scrollable along the horizontal axis (the wheel's sideways delta moves it).
    pub scroll_horizontal: bool,
    /// The parts of the widget the preview hits, by index (a chip, a radio, a star, a counter's button…), cut like
    /// `rect`: the exact engine's boxes (`layout::BuildCx::part`).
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
    /// When the shown page appeared (for page-load animations in the preview).
    pub anim_t0: f64,
    /// Logical app viewport, independent of widget width and editor zoom.
    pub viewport: Vec2,
    /// What is painted behind the root (the page's background): where a backdrop filter starts from.
    pub backdrop: Option<Color32>,
}

/// A text as the canvas shows it: a custom function's label, the preview language, {{variable}} replaced with its
/// value (app state, page state, constants), `[name]` for an unknown one.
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

/// A font for egui text drawn on the canvas, no larger than egui's font atlas can hold: a glyph wider than the atlas
/// panics in egui (« Tried to allocate a … wide glyph »), and an Icon Size or a font size typed as 100000 must not
/// close the builder. What such a glyph would show is far larger than the screen anyway.
pub fn atlas_safe_font(ctx: &egui::Context, font: egui::FontId) -> egui::FontId {
    let max = ctx.fonts(|f| f.max_texture_side()) as f32 / ctx.pixels_per_point().max(0.1) / 2.0;
    let size = if font.size.is_finite() { font.size.clamp(0.0, max) } else { 0.0 };
    egui::FontId { size, ..font }
}

/// Glyph used to draw a named icon (Material icon names, drawn with the fonts we ship).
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


/// A widget's own alignment ("align_self": the Align the original wraps it in), x and y in -1..1.
pub fn align_self(n: &Node) -> Option<(f32, f32)> {
    let (x, y) = n.props.spec.get("align_self")?.split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

/// FlutterFlow's builder shows a generated vertical list that has no data as its template this
/// many times, the copies faded to this opacity (measured on two captures of the original's
/// HomePage: rubriques20261114/orig/09-finish/19-open-homepage, original-screens20261113/right/listview/lv-0).
pub const BUILDER_COPIES: usize = 4;
pub const BUILDER_COPY_OPACITY: f32 = 0.55;

const HINT_FONT: f32 = 14.0;
/// Flutter's Colors.grey (#9E9E9E): the builder's hint text (raw #939393 in the captures).
const HINT_GREY: Color32 = Color32::from_rgb(0x9E, 0x9E, 0x9E);
/// The builder's orange hint for Blur, Shader Wrapper and Aspect Ratio (raw #E08959 → sRGB).
const HINT_ORANGE: Color32 = Color32::from_rgb(0xEF, 0x8B, 0x5F);

/// What the original's builder shows in an empty widget (its WidgetsTest page, one widget dropped
/// at a time, 2026-11-16).
pub enum Hint {
    /// "Example", an arrow, the widget: down (Column, ListView, vertical Flex) or across (Row);
    /// the bool says it spans the width (ListView).
    Example(&'static str, bool, bool),
    /// Stack: "Top Start" and "Bottom End".
    Corners,
    /// GridView: GridView → GridView / → GridView →.
    Grid,
    /// A wrapper's own sentence, centred (orange or grey, its size).
    Lines(&'static str, bool, f32),
    /// StaggeredView: its sample photos faded in two columns under « Drag Widgets Here ».
    Staggered,
}

/// The sample tiles of an empty StaggeredView (18-staggeredview/01-ajout): in each column (10 and 210 in, 170 wide)
/// from 41 under its top, 31 apart, their heights and the faded photos' average colours.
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

/// Laid out along x: a Row, a horizontal Flex, or a ListView set to Is Horizontal.
fn lays_out_across(n: &Node) -> bool {
    crate::core::model::lays_out_horizontally(n) || (n.kind == Kind::ListView && crate::core::model::list_horizontal(n))
}

pub fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

/// Inter Tight, the theme's default heading font: the font picker draws a family's name in that family
/// (the Theme panel's "Inter Tight" is narrower than Inter, capture 15-theme/00-page).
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

/// A rounded rectangle filled with a vertical gradient (a fan of triangles from its centre).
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

    /// A property-sheet colour (widget_specs), its default when unset.
    pub fn sc(&self, p: &WidgetProps, k: Kind, key: &str) -> Color32 {
        self.color(&crate::editor::property::widget_specs::color(p, k, key))
    }

    /// Replace {{variable}} with the app state value.
    pub fn resolve(&self, text: &str) -> String {
        resolve_text(self.project, self.rt, text)
    }

    pub(crate) fn rt(&self, id: u64) -> Option<&RtVal> {
        self.rt.vals.get(&id)
    }

    // ------------------------------------------------------------ the exact engine outside a page

    /// The size (points) the exact engine gives `n` in loose room of `max_w` × `max_h` points (a maximum may be
    /// infinite), in the editor's Builder mode or the preview's Exact mode.
    pub fn size(&mut self, n: &Node, max_w: f32, max_h: f32) -> Vec2 {
        crate::render::layout::canvas::measure(self, n, max_w, max_h)
    }

    /// Lays `n` out in `rect` (tight: the caller chose its size, usually with `size`) and draws it, its `Placed`
    /// added to `out`.
    pub fn draw(&mut self, n: &Node, rect: Rect, depth: usize) {
        crate::render::layout::canvas::draw_in(self, n, rect, depth)
    }


    pub(crate) fn text_color(&self, c: &ColorRef, style: &str) -> Color32 {
        match c {
            ColorRef::None => self.tc(Theme::style_default_color(style)),
            other => self.color(other),
        }
    }

    /// "Preview in UI Builder" of … Disable Options: the disabled colour in `slot` when it is set.
    pub(crate) fn preview_disabled(&self, p: &WidgetProps, slot: usize) -> Option<Color32> {
        let f = p.form();
        (f.disable_options && f.disable_preview && f.disabled_colors[slot] != ColorRef::None).then(|| self.color(&f.disabled_colors[slot]))
    }

    /// A check box in the panel's look: Check Border Color, Check Color, Circular Check (right/strips/checkbox).
    pub(crate) fn draw_check_with(&self, c: Pos2, on: bool, col: Color32, form: Option<&crate::core::model::FormExtras>) {
        let s = self.s;
        // 18 dp square, as in the original's builder (calendar-0.png).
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

    /// A switch in the panel's look: Active Color for the thumb when on, Active / Inactive Track
    /// Color, Inactive Thumb Color (right/strips/switch).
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

    /// Flutter's debug overflow indicator (DebugOverflowIndicatorMixin): black and yellow
    /// stripes along the overflowing edge, a tenth of the box deep, labelled
    /// "BOTTOM/RIGHT OVERFLOWED BY <n> PIXELS" in dark red 7.5 px heavy text.
    pub(crate) fn overflow_band(&self, inner: Rect, overflow: f32, bottom: bool) {
        let s = self.s;
        // _calculateOverflowRegions: from 0.9 of the box to its end.
        let band = if bottom {
            Rect::from_min_max(pos2(inner.left(), inner.top() + inner.height() * (1.0 - OVERFLOW_BAND_SHARE)), inner.max)
        } else {
            Rect::from_min_max(pos2(inner.left() + inner.width() * (1.0 - OVERFLOW_BAND_SHARE), inner.top()), inner.max)
        };
        let clip = self.painter.clip_rect();
        let painter = self.painter.with_clip_rect(band.intersect(clip));
        // _indicatorPaint: black where (x + y) / 20 is within a quarter of a whole number,
        // yellow in between; both at alpha 0xBF.
        painter.rect_filled(band, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0x00, 0xBF));
        let step = 2.0 * OVERFLOW_STRIPE_END * s;
        let black = Stroke::new(OVERFLOW_STRIPE_END * s / std::f32::consts::SQRT_2, Color32::from_rgba_unmultiplied(0, 0, 0, 0xBF));
        let mut c = ((band.left() + band.top()) / step).floor() * step;
        while c <= band.right() + band.bottom() + step {
            // The line x + y = c across the band.
            painter.line_segment([pos2(c - band.top(), band.top()), pos2(c - band.bottom(), band.bottom())], black);
            c += step;
        }
        let label = format!("{} OVERFLOWED BY {} PIXELS", if bottom { "BOTTOM" } else { "RIGHT" }, overflow_pixels(overflow / s));
        let painter = self.painter.with_clip_rect(clip);
        let galley = painter.layout_no_wrap(label, FontId::new(OVERFLOW_LABEL_SIZE * s, bold_family()), Color32::from_rgb(0x90, 0x00, 0x00));
        let (w, h) = (galley.size().x, galley.size().y);
        // paintOverflowIndicator: the label over a white box, centred on the marker, 8.5 from the
        // edge (Offset PP+0x1b2a58 / PP+0x1b2a20).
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

    /// The size the original's builder gives an empty widget with a hint (see `builder_hint`).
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
                    // A Row takes the width it's given (Main Axis Size max): « Example → Row » at its start
                    // (widgets/flutterflow/03-row/01-ajout).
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

    /// Paint an empty widget's hint as the original's builder does (WidgetsTest captures:
    /// "Example ↓ Column", "Top Start … Bottom End", "Add child here to make it draggable"…, grey
    /// #9E9E9E, orange #EF8B5F where it's the wrapper's own colour).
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
                    // The arrow 20 high in a list, 13 in a Column (07-listview/01-ajout, 04-column/01-ajout).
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
                    // The arrow 13 wide, 8 after « Example », the label 8 after it (03-row/01-ajout).
                    p.text(pos2(ax + 10.0 * s, first.center().y + 1.0 * s), Align2::CENTER_CENTER, icon_glyph(arrow), crate::render::nav_icons::font(20.0 * s), grey);
                    p.text(pos2(ax + 24.0 * s, y), Align2::LEFT_TOP, label, font, grey);
                }
            }
            Hint::Corners => {
                p.text(pos2(r.left() + 19.0 * s, r.top()), Align2::LEFT_TOP, "Top Start", font.clone(), grey);
                p.text(pos2(r.right() - 18.0 * s, r.top()), Align2::RIGHT_TOP, "Bottom End", font, grey);
            }
            Hint::Grid => {
                // Three rows (08-gridview/01-ajout), as far as the grid goes; a horizontal one in three rows the
                // grid's height, its square cells along it (08-gridview/04-is-horizontal-on).
                let horizontal = crate::widget::field::of(&n).get("scrollDirection").is_some_and(|i| i.value == "horizontal");
                let (cw, ch, gap) = if horizontal { let c = (r.height() - 24.0 * s) / 3.0; (c + 12.0 * s, c, 12.0 * s) } else { (r.width() / 3.0, 129.0 * s, 12.0 * s) };
                let cells = [["GridView", "→", "GridView"], ["→", "GridView", "→"], ["GridView", "→", "GridView"]];
                let p = &p.with_clip_rect(r.intersect(p.clip_rect()));
                for (row, labels) in cells.iter().enumerate() {
                    for (col, t) in labels.iter().enumerate() {
                        let c = pos2(r.left() + cw * (col as f32 + 0.5) - if horizontal { gap / 2.0 } else { 0.0 }, r.top() + ch / 2.0 + row as f32 * (ch + gap));
                        // 20 wide (08-gridview/01-ajout).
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
                    // The Blur blurs its own hint on the original's canvas: the text spread over
                    // its neighbourhood at low strength.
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
            // The texts the exact engine painted (SkParagraph textures).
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
