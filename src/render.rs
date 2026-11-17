//! Lays out and paints a page's widget tree inside the phone frame.
//! Everything is computed in screen points: logical sizes are multiplied by `s` (the zoom).

use crate::model::*;
use egui::{epaint, pos2, vec2, Align2, Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};
use std::collections::HashMap;
use std::sync::Arc;

/// DebugOverflowIndicatorMixin as compiled in the App: the marker is the last tenth of the box
/// (_calculateOverflowRegions 0xfeacc0, PP+0x4978), its label sits 8.5 from the edge (PP+0x1b2a58),
/// the stripes repeat every Offset(10, 10) (_indicatorPaint 0xfeb4ec, PP+0x1b2a78); the label's
/// size is a boxed double in the App (7.5 estimated).
pub use crate::canvas::{OVERFLOW_BAND_SHARE, OVERFLOW_LABEL_SIZE, OVERFLOW_STRIPE_END};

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
    /// Canvas Settings › Exact Layout: the phase 5 layout engine draws what it builds (crate::layout::canvas).
    pub exact_canvas: bool,
    pub vals: HashMap<u64, RtVal>,
    pub app_state: HashMap<String, String>,
    pub constants: HashMap<String, String>,
    /// The shown page's state variables.
    pub page_state: HashMap<String, String>,
    pub animation_starts: HashMap<u64, f64>,
}

impl Runtime {
    pub fn resolve(&self, text: &str) -> String {
        if let Some(binding) = crate::custom::decode(text) { return format!("ƒ {} · Dart Preview", binding.name); }
        let mut values = self.constants.clone();
        values.extend(self.page_state.clone());
        values.extend(self.app_state.clone());
        // The widgets' values an action reads ({{widget:57}}).
        if text.contains(crate::variable_sources::WIDGET_REF) {
            for id in self.vals.keys() {
                if let Some(v) = self.widget_value(*id) {
                    values.insert(format!("{}{id}", crate::variable_sources::WIDGET_REF), v);
                }
            }
        }
        crate::app::resolve_vars(text, &values)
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
        let environments=crate::project_settings::environments(p);
        let index=environments.iter().position(|n|n==crate::schema::env_name(&p.current_env)).unwrap_or(0);
        for value in &p.env_values {if !value.private {r.constants.insert(format!("env.{}",value.name),value.values.get(index).cloned().unwrap_or_default());}}
        r
    }
}

#[derive(Clone, Debug)]
pub struct Placed {
    pub id: u64,
    pub kind: Kind,
    pub rect: Rect,
    pub depth: usize,
    pub accepts: bool,
    /// The instance id when this node is drawn inside a component.
    pub in_component: Option<u64>,
    /// How far a scrollable can scroll, in logical pixels (0 for the others).
    pub scroll_extent: f32,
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
    comp_stack: Vec<u64>,
    /// While drawing a component instance: its filled child slots, by parameter name
    /// (the instance's PlaceholderWidget children, addChildSlotPlaceholders 0x54fb74).
    pub slots: Vec<(String, Node)>,
}

/// A text as the canvas shows it: a custom function's label, the preview language, {{variable}} replaced with its
/// value (app state, page state, constants), `[name]` for an unknown one.
pub fn resolve_text(project: &Project, rt: &Runtime, text: &str) -> String {
    if let Some(binding) = crate::custom::decode(text) { return format!("ƒ {} · Dart Preview", binding.name); }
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

/// Where a TabBar draws its bar, each tab and the shown page. Flutter's TabBar is 46
/// high (kTabHeight), 72 when a tab shows its icon above the label
/// (kTextAndIconTabHeight); the "Tab Bar Margin" goes around it.
pub fn tab_bar_geometry(n: &Node, rect: Rect, s: f32) -> (Rect, Vec<Rect>, Rect) {
    let t = &n.props.tab_bar;
    let (tabs, _) = tab_bar_parts(n);
    let tall = tabs.iter().any(|tab| !tab.props.icon.is_empty() && !tab.props.icon_inline);
    let pad = t.padding;
    let bar_h = ((if tall { 72.0 } else { 46.0 }) + pad[1] + pad[3]) * s;
    let bar = if t.at_bottom {
        Rect::from_min_max(pos2(rect.left(), rect.bottom() - bar_h), rect.max)
    } else {
        Rect::from_min_size(rect.min, vec2(rect.width(), bar_h))
    };
    let body = if t.at_bottom { Rect::from_min_max(rect.min, pos2(rect.right(), bar.top())) } else { Rect::from_min_max(pos2(rect.left(), bar.bottom()), rect.max) };
    let inner = Rect::from_min_max(bar.min + vec2(pad[0], pad[1]) * s, bar.max - vec2(pad[2], pad[3]) * s);
    let w = inner.width() / tabs.len().max(1) as f32;
    let tabs = (0..tabs.len()).map(|i| Rect::from_min_size(inner.min + vec2(w * i as f32, 0.0), vec2(w, inner.height()))).collect();
    (bar, tabs, body)
}

/// Glyph used to draw a named icon (Material icon names, drawn with the fonts we ship).
pub fn icon_glyph(name: &str) -> char {
    crate::icon_picker::glyph(name)
}

pub const ICON_NAMES: &[&str] = &[
    "home", "person", "settings_outlined", "search", "favorite", "favorite_border", "star", "star_border", "add", "close",
    "check", "arrow_back", "arrow_forward", "chevron_right", "chevron_left", "menu", "notifications", "mail",
    "shopping_cart", "calendar_today", "share", "more_vert", "play_arrow", "chat", "location_on", "camera_alt", "lock",
    "info", "logout", "delete", "edit", "phone", "image", "bookmark", "flight", "music_note", "timer", "light_mode",
    "dark_mode",
];

/// A Toggle Icon's default off icon: the outlined form of a Material icon (Font Awesome and custom
/// icons stay the same).
pub fn toggle_off_icon(on: &str) -> String {
    if on.starts_with("fa:") || on.starts_with("custom:") { on.to_string() } else { format!("{on}_border") }
}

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

/// Laid out along x: a Row, a horizontal Flex, or a ListView set to Is Horizontal.
/// Widgets whose padding the generated code puts around them (Padding(child: ...), codegen's
/// wrapper for all but Container, Card and Button, whose padding is their own) and that have a
/// size of their own; layouts measure the same either way.
fn padding_outside(kind: Kind) -> bool {
    matches!(kind, Kind::IconButton | Kind::Image | Kind::CircleImage | Kind::LottieAnimation | Kind::RiveAnimation
        | Kind::ProgressBar | Kind::TextField | Kind::CustomWidget | Kind::VideoPlayer | Kind::AudioPlayer | Kind::MediaDisplay
        | Kind::Chart | Kind::Barcode | Kind::DropDown | Kind::Slider | Kind::Switch | Kind::Checkbox | Kind::RatingBar
        | Kind::CountController | Kind::Badge | Kind::PinCode | Kind::Signature | Kind::WebView | Kind::ToggleIcon)
}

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
}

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
        _ => return None,
    })
}

/// The regular face of a bold font (a weight written below 600 over a bold theme style).
fn unbold(mut font: FontId) -> FontId {
    font.family = match &font.family {
        FontFamily::Name(name) if name.ends_with("-bold") => FontFamily::Name(name.trim_end_matches("-bold").to_string().into()),
        f if *f == bold_family() => FontFamily::Proportional,
        f => f.clone(),
    };
    font
}

fn expandable_header_padding(n: &Node) -> [f32; 4] {
    let v: Vec<f32> = n.props.spec.get("header_padding").map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default();
    if v.len() == 4 { [v[0], v[1], v[2], v[3]] } else { [0.0; 4] }
}

/// Main Axis Size set to min (the property panel's field, the original's minSizeValue).
fn main_axis_min(n: &Node) -> bool {
    n.inspector.widget_fields.get("mainAxisSize").is_some_and(|i| i.value == "min")
}

fn lays_out_across(n: &Node) -> bool {
    crate::model::lays_out_horizontally(n) || (n.kind == Kind::ListView && crate::model::list_horizontal(n))
}

pub fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

fn hash_hue(seed: u32) -> f32 {
    ((seed.wrapping_mul(2654435761) >> 8) % 360) as f32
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
        Renderer { project, rt, painter, dark, s, preview, time, out: vec![], anim_t0: 0.0, viewport: vec2(402.0, 874.0), comp_stack: vec![], slots: vec![] }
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
    pub fn sc(&self, p: &Props, k: Kind, key: &str) -> Color32 {
        self.color(&crate::widget_specs::color(p, k, key))
    }

    /// A text look from the property sheet: "<prefix>.style" / ".size" / ".color", used when
    /// `custom` is on (or there's no switch): its font and colour, else the defaults.
    pub(crate) fn spec_text_look(&self, p: &Props, k: Kind, prefix: &str, custom: bool, size: f32, color: Color32) -> (FontId, Color32) {
        use crate::widget_specs as ws;
        if !custom { return (FontId::proportional(size * self.s), color); }
        let style = ws::text(p, k, &format!("{prefix}.style"));
        let def = self.project.theme.style(&style);
        let px = ws::opt(p, k, &format!("{prefix}.size")).unwrap_or(if style.is_empty() { size } else { def.size });
        let c = match ws::color(p, k, &format!("{prefix}.color")) { ColorRef::None => color, c => self.color(&c) };
        (if def.bold { FontId::new(px * self.s, bold_family()) } else { FontId::proportional(px * self.s) }, c)
    }

    /// Replace {{variable}} with the app state value.
    pub fn resolve(&self, text: &str) -> String {
        resolve_text(self.project, self.rt, text)
    }

    /// The component instance being drawn, if any (its nodes' `Placed::in_component`).
    pub(crate) fn in_component(&self) -> Option<u64> {
        self.comp_stack.first().copied()
    }

    pub(crate) fn font(&self, style: &str, override_size: f32, bold: bool) -> (FontId, bool) {
        let st = self.project.theme.style(style);
        let size = if override_size > 0.0 { override_size } else { st.size };
        let b = bold || st.bold;
        // The theme's own font when it was found and loaded (icon_picker::register_project_fonts).
        let theme_font = if st.heading_font { &self.project.theme.heading_font } else { &self.project.theme.body_font };
        let fam = crate::icon_picker::text_family(theme_font, b).unwrap_or(if b { bold_family() } else { FontFamily::Proportional });
        // egui panics on a glyph size of 0 (a theme style of size 0, a text scale of 0): drawn tiny instead.
        let size = size * self.s * self.rt.text_scale.unwrap_or(1.0);
        (FontId::new(if size.is_finite() { size.max(0.1) } else { 0.1 }, fam), b)
    }

    /// Text laid out with the Text / Button extras: weight, italic, underline, strikethrough,
    /// letter spacing and line height (Props.button, shared by both widgets).
    fn styled_galley(&self, text: &str, p: &Props, font: FontId, color: Color32, wrap: f32) -> Arc<egui::Galley> {
        let x = &p.button;
        let mut font = font;
        if p.spec.contains_key("weight_regular") { font = unbold(font); }
        if !p.bold {
            if x.font_weight >= 700 { font.family = bold_family(); }
            else if x.font_weight >= 600 { font.family = FontFamily::Name("storyboard-bold".into()); }
        }
        let plain = !p.italic && !p.underline && !x.strikethrough && x.letter_spacing == 0.0 && x.line_height <= 0.0;
        if plain { return self.galley(text, font, color, wrap); }
        let size = font.size;
        let mut format = egui::TextFormat::simple(font, color);
        format.italics = p.italic;
        if p.underline { format.underline = Stroke::new((size / 14.0).max(1.0), color); }
        if x.strikethrough { format.strikethrough = Stroke::new((size / 14.0).max(1.0), color); }
        format.extra_letter_spacing = x.letter_spacing * self.s;
        if x.line_height > 0.0 { format.line_height = Some(size * x.line_height); }
        let mut job = egui::text::LayoutJob::single_section(crate::localization::preview_text(self.project, text).to_string(), format);
        job.wrap.max_width = wrap.max(1.0);
        self.painter.layout_job(job)
    }

    /// A galley laid out again with one section per character, coloured by the text gradient at
    /// the character's place in the first layout.
    fn gradient_galley(&self, g: &Arc<egui::Galley>, gradient: &crate::model::TextGradient) -> Arc<egui::Galley> {
        let colors: Vec<Color32> = gradient.colors.iter().map(|c| self.color(c)).collect();
        if colors.len() < 2 { return g.clone(); }
        let size = g.size().max(vec2(1.0, 1.0));
        let at = |t: f32| -> Color32 {
            let t = t.clamp(0.0, 1.0) * (colors.len() - 1) as f32;
            let i = (t.floor() as usize).min(colors.len() - 2);
            let f = t - i as f32;
            let (a, b) = (colors[i], colors[i + 1]);
            let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * f).round() as u8;
            Color32::from_rgba_unmultiplied(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()), mix(a.a(), b.a()))
        };
        // The gradient's value for each glyph, in reading order.
        let mut ts = Vec::new();
        for row in &g.rows {
            for glyph in &row.glyphs {
                let c = glyph.pos + vec2(glyph.advance_width / 2.0, row.pos.y + row.height() / 2.0 - glyph.pos.y);
                let t = if gradient.radial {
                    let half = size.length() / 2.0 * gradient.radius.max(0.01);
                    (c.to_vec2() - size / 2.0).length() / half
                } else {
                    match gradient.direction {
                        crate::model::GradientDirection::Ltr => c.x / size.x,
                        crate::model::GradientDirection::Rtl => 1.0 - c.x / size.x,
                        crate::model::GradientDirection::Ttb => c.y / size.y,
                        crate::model::GradientDirection::Btt => 1.0 - c.y / size.y,
                    }
                };
                ts.push(t);
            }
        }
        let job = &g.job;
        let mut next = egui::text::LayoutJob { text: job.text.clone(), wrap: job.wrap.clone(), halign: job.halign, justify: job.justify, ..Default::default() };
        let mut glyph = 0;
        for (start, ch) in job.text.char_indices() {
            let section = job.sections.iter().find(|s| s.byte_range.contains(&start)).or(job.sections.last());
            let Some(section) = section else { return g.clone() };
            let mut format = section.format.clone();
            if !ch.is_whitespace() || ch == ' ' {
                format.color = at(ts.get(glyph).copied().unwrap_or(glyph as f32 / ts.len().max(1) as f32));
                glyph += 1;
            }
            next.sections.push(egui::text::LayoutSection { leading_space: 0.0, byte_range: start..start + ch.len_utf8(), format });
        }
        self.painter.layout_job(next)
    }

    /// The exported text shadows (black at 25 %), drawn under a galley.
    fn text_shadows(&self, p: &Props, at: Pos2, galley: &Arc<egui::Galley>) {
        for shadow in &p.button.text_shadows {
            let offset = vec2(shadow[0], shadow[1]) * self.s;
            let blur = (shadow[2] * self.s).max(0.0);
            let layers = if blur > 1.0 { 3 } else { 1 };
            for i in 0..layers {
                let spread = blur * i as f32 / 3.0;
                for d in [vec2(spread, 0.0), vec2(-spread, 0.0), vec2(0.0, spread), vec2(0.0, -spread)].iter().take(if i == 0 { 1 } else { 4 }) {
                    self.painter.galley_with_override_text_color(at + offset + *d, galley.clone(), Color32::from_black_alpha(if layers == 1 { 64 } else { 24 }));
                }
            }
        }
    }

    fn galley(&self, text: &str, font: FontId, color: Color32, wrap: f32) -> Arc<egui::Galley> {
        self.painter.layout(crate::localization::preview_text(self.project,text), font, color, wrap.max(1.0))
    }

    fn rt(&self, id: u64) -> Option<&RtVal> {
        self.rt.vals.get(&id)
    }

    pub fn is_visible(&self, n: &Node) -> bool {
        if !n.props.bindings.is_empty() {
            let mut resolved = n.clone();
            resolved.props = crate::bindings::resolve_in(&n.props, Some(self.project), self.rt, self.viewport, self.dark);
            return self.is_visible(&resolved);
        }
        if !n.props.responsive_visibility.allows(self.project.theme.breakpoints, self.viewport.x) { return false; }
        if !self.preview && !n.props.visible_if.is_empty() && !n.props.show_in_builder { return false; }
        if !n.props.visible {
            return !self.preview;
        }
        if !n.props.visible_if.is_empty() && self.preview {
            let v = self.rt.app_state.get(&n.props.visible_if).or_else(|| self.rt.page_state.get(&n.props.visible_if)).or_else(|| self.rt.constants.get(&n.props.visible_if)).map(|s| s.as_str()).unwrap_or("false");
            return !(v == "false" || v == "0" || v.is_empty());
        }
        true
    }

    /// An imported Expandable's header text laid out and the header's height (its padding
    /// around the text, at least the 40 dp of the expand icon); None for the palette's own.
    fn expandable_header(&self, n: &Node, w: f32) -> Option<(Arc<egui::Galley>, f32)> {
        n.props.spec.get("header_padding")?;
        let s = self.s;
        let hp = expandable_header_padding(n);
        let (font, _) = self.font(&n.props.style, n.props.font_size, n.props.bold);
        let font = if n.props.spec.contains_key("weight_regular") { unbold(font) } else { font };
        let wrap = (w - (hp[0] + hp[2] + 40.0) * s).max(10.0);
        let g = self.galley(&self.resolve(&n.props.text), font, Color32::WHITE, wrap);
        let h = (g.size().y + (hp[1] + hp[3]) * s).max(40.0 * s);
        Some((g, h))
    }

    /// The padding around a widget rather than inside it (see `padding_outside`), and a
    /// Button's own outer padding (its inner one is `padding`), scaled.
    fn outer_pad(&self, n: &Node) -> [f32; 4] {
        if padding_outside(n.kind) { return self.pad(n); }
        let Some(spec) = n.props.spec.get("outer_padding").filter(|_| n.kind == Kind::Button) else { return [0.0; 4] };
        let v: Vec<f32> = spec.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if v.len() != 4 { return [0.0; 4]; }
        [v[0] * self.s, v[1] * self.s, v[2] * self.s, v[3] * self.s]
    }

    fn pad(&self, n: &Node) -> [f32; 4] {
        let p = n.props.padding;
        [p[0] * self.s, p[1] * self.s, p[2] * self.s, p[3] * self.s]
    }

    fn component_root(&self, n: &Node) -> Option<&'a Node> {
        let project: &'a Project = self.project;
        if self.comp_stack.contains(&n.props.component) {
            return None;
        }
        project.component(n.props.component).map(|c| &c.root)
    }

    /// Resolve instance arguments in their caller's scope, then use the same
    /// isolated values for both layout and paint. Never mutate shared Runtime.
    fn with_component<T>(&mut self, instance: &Node,
        draw: impl FnOnce(&mut Renderer<'_>, &Node) -> T) -> Option<T> {
        let root = self.component_root(instance)?;
        let mut runtime = self.rt.clone();
        for parameter in &root.inspector.component_parameters {
            let value = instance.inspector.component_arguments.get(&parameter.name)
                .and_then(|input| match &input.variable {
                    // In the editor a variable passed in shows as the original's builder labels it
                    // ("[vocalName]", or its UI Builder value), kept with the import.
                    Some(_) if !self.preview && input.value.starts_with('[') && input.value.ends_with(']') => Some(input.value.clone()),
                    Some(binding) => crate::variable_sources::evaluate(binding, Some(self.project), self.rt, self.viewport, self.dark),
                    None => Some(self.rt.resolve(&input.value)),
                }).unwrap_or_else(|| parameter.default.clone());
            runtime.constants.insert(format!("component.{}.parameter.{}", instance.props.component, parameter.name), value);
        }
        let mut renderer = Renderer::new(self.project, &runtime, self.painter.clone(), self.dark, self.s, self.preview, self.time);
        renderer.anim_t0 = self.anim_t0;
        renderer.viewport = self.viewport;
        renderer.comp_stack = self.comp_stack.clone();
        renderer.comp_stack.push(instance.props.component);
        renderer.slots = instance.children.iter().filter(|c| c.kind == Kind::PlaceholderWidget).map(|c| (c.name.clone(), c.clone())).collect();
        let result = draw(&mut renderer, root);
        self.out.extend(renderer.out);
        Some(result)
    }

    // ------------------------------------------------------------ measure

    /// Size of a node given the most width and height it may take (height may be infinite).
    pub fn size(&mut self, n: &Node, max_w: f32, max_h: f32) -> Vec2 {
        // A migrated widget, with the exact canvas on: the new engine lays it out (crate::layout::canvas).
        if crate::layout::canvas::routes(self, n) { return crate::layout::canvas::bridge_size(self, n, max_w, max_h); }
        if n.props.spec.contains_key("generator") {
            if let Some(copies) = self.builder_copies(n) { return self.size(&copies, max_w, max_h); }
        }
        if let Some(expanded) = crate::inspector::expand_dynamic(n, self.project, self.rt) {
            return self.size(&expanded, max_w, max_h);
        }
        if let Some(copies) = self.builder_copies(n) {
            return self.size(&copies, max_w, max_h);
        }
        if !n.props.bindings.is_empty() {
            let mut resolved = n.clone();
            resolved.props = crate::bindings::resolve_in(&n.props, Some(self.project), self.rt, self.viewport, self.dark);
            return self.size(&resolved, max_w, max_h);
        }
        if !self.is_visible(n) {
            return Vec2::ZERO;
        }
        let s = self.s;
        let p = &n.props;
        let pad = self.pad(n);
        // A widget other than a box takes its padding outside its own size, as the generated
        // Padding(child: ...) does: a 300 dp Lottie with 50 above takes 350 (VocoStar UserUpload).
        let out_pad = self.outer_pad(n);
        let outer = out_pad.iter().any(|v| *v != 0.0);
        let (max_w, max_h) = if outer { ((max_w - out_pad[0] - out_pad[2]).max(0.0), (max_h - out_pad[1] - out_pad[3]).max(0.0)) } else { (max_w, max_h) };
        let pad = if padding_outside(n.kind) { [0.0; 4] } else { pad };
        let pct = |key: &str| p.spec.get(key).is_some_and(|u| u == "%");
        let fixed_w = match p.width_mode {
            // A percentage is of the screen (MediaQuery, as the generated code writes it), never
            // wider than the room the parent gives.
            SizeMode::Fixed if pct("width_unit") => Some((self.viewport.x * s * p.width / 100.0).min(max_w)),
            SizeMode::Fixed => Some((p.width * s).min(max_w)),
            SizeMode::Fill if max_w.is_finite() => Some(max_w),
            _ => None,
        };
        let fixed_h = match p.height_mode {
            SizeMode::Fixed if pct("height_unit") => Some((self.viewport.y * s * p.height / 100.0).min(max_h)),
            // A fixed height never goes past the room the parent gives (Flutter's constraints).
            SizeMode::Fixed => Some((p.height * s).min(max_h)),
            SizeMode::Fill if max_h.is_finite() => Some(max_h),
            _ => None,
        };
        // A sheet's own Width / Height (Chart, Barcode, Place Picker, Lottie, Rive), once edited:
        // pixels, a percentage of the room, "inf" to fill it, or empty for the usual size.
        let sheet = |key: &str, room: f32| -> Option<f32> {
            if !crate::widget_specs::has_row(n.kind, key) { return None; }
            let raw = p.spec.get(key)?.trim().to_string();
            if raw == "inf" { return room.is_finite().then_some(room); }
            let v: f32 = raw.parse().ok()?;
            Some(if pct(&format!("{key}_unit")) && room.is_finite() { room * v / 100.0 } else { (v * s).min(room) })
        };
        let fixed_w = sheet("w", max_w).or(fixed_w);
        // A circular progress bar is its diameter across (the original's canvas: the ring at the
        // start, WidgetsTest capture), whatever its Width.
        let ring = n.kind == Kind::ProgressBar && p.circular;
        let fixed_w = if ring { None } else { fixed_w };
        // Flutter's Column takes all the height it may (MainAxisSize.max) unless set to min: in
        // a Stack or a sized box its End/Center children sit at the bottom or middle (VocoStar
        // UserPlayerMedia's controls, at the bottom in the original's builder).
        let column_max = n.kind == Kind::Column && p.height_mode == SizeMode::Auto && max_h.is_finite() && !p.scroll.scrollable && !main_axis_min(n);
        let fixed_h = sheet("h", max_h).or(fixed_h).or(column_max.then_some(max_h));
        let inner_w = fixed_w.unwrap_or(max_w) - pad[0] - pad[2];
        // A Row, Stack or Container without a height hands the room it's given to its children
        // (Flutter's loose constraints): a Column in it then takes that height. VocoStar's Header:
        // its logo column fills the 60 dp bar and centres the logo.
        let passes_room = matches!(n.kind, Kind::Row | Kind::Stack | Kind::Container) && !p.scroll.scrollable;
        let inner_h = fixed_h.map(|h| h - pad[1] - pad[3])
            .unwrap_or(if passes_room && max_h.is_finite() { (max_h - pad[1] - pad[3]).max(0.0) } else { f32::INFINITY });
        let content = self.content_size(n, inner_w.max(0.0), inner_h);
        let w = fixed_w.unwrap_or_else(|| (content.x + pad[0] + pad[2]).min(max_w));
        // Never taller than the room the parent gives (Flutter's constraints); what's inside may overflow.
        let h = fixed_h.unwrap_or((content.y + pad[1] + pad[3]).min(max_h));
        vec2(w + out_pad[0] + out_pad[2], h + out_pad[1] + out_pad[3])
    }

    fn content_size(&mut self, n: &Node, w: f32, h: f32) -> Vec2 {
        let s = self.s;
        let p = &n.props;
        if !self.preview && n.children.is_empty() {
            if let Some(size) = self.hint_size(n, w) { return size; }
        }
        match n.kind {
            Kind::Text | Kind::Timer => {
                // Measured as it is drawn (weight, spacing, line height), so it never wraps
                // narrower than it was measured.
                let t = if n.kind == Kind::Timer { self.timer_text(n) } else { self.resolve(&p.text) };
                let (f, _) = self.font(&p.style, p.font_size, p.bold);
                // A parent measuring again with the width it was given (less a rounding error)
                // gets the same single line back.
                let natural = self.styled_galley(&t, p, f.clone(), Color32::WHITE, f32::INFINITY);
                if natural.size().x <= w + 1.5 { natural.size() } else { self.styled_galley(&t, p, f, Color32::WHITE, w).size() }
            }
            Kind::Button => {
                let (f, _) = self.font(&p.style, p.font_size, p.bold);
                let g = self.galley(&p.text, f, Color32::WHITE, f32::INFINITY);
                let icon = if p.icon.is_empty() { 0.0 } else { (p.icon_size + 8.0) * s };
                vec2(g.size().x + icon, g.size().y)
            }
            Kind::Icon => Vec2::splat(p.icon_size * s),
            // An icon button around the icon: 40 tall for a 24 icon in the original's builder
            // (original-screens20261113/right/calendar/calendar-0.png, ModulesTest).
            Kind::ToggleIcon => Vec2::splat((p.icon_size + 16.0) * s),
            Kind::IconButton => Vec2::splat(p.width.max(p.icon_size + 8.0) * s),
            // A picture keeps its proportions: given a width, its height follows; given neither,
            // its own size (narrowed to the room). Until it has loaded, a placeholder size.
            Kind::Image => {
                // Sized from the picture it shows (its UI Builder value in the editor, as drawn).
                let label = p.image_path.trim().starts_with('[') && p.image_path.trim().ends_with(']');
                let shown = if (p.image_path.trim().is_empty() || label) && !self.preview { p.spec.get("builder_image").cloned().unwrap_or_default() } else { p.image_path.clone() };
                let natural = if shown.trim().is_empty() { None } else {
                    match crate::media::load(self.painter.ctx(), self.rt.resolve(&shown).trim()) {
                        crate::media::ImageState::Ready(_, [iw, ih]) if iw > 0 && ih > 0 => Some(vec2(iw as f32, ih as f32)),
                        _ => None,
                    }
                };
                match natural {
                    Some(nat) => {
                        let aspect = nat.y / nat.x;
                        if p.width_mode != SizeMode::Auto && w.is_finite() { vec2(w, w * aspect) }
                        else if p.height_mode != SizeMode::Auto && h.is_finite() { vec2(h / aspect, h) }
                        else { let own = nat * s; if own.x > w { vec2(w, w * aspect) } else { own } }
                    }
                    None => vec2(w.min(200.0 * s), 140.0 * s),
                }
            }
            Kind::CircleImage => Vec2::splat(p.width * s),
            // A height equal to the thickness is left out of the generated Divider (as the
            // original's code does), so Flutter gives it its default 16 dp.
            Kind::Divider => vec2(w, if p.height == p.border_width { 16.0f32.max(p.border_width) } else { p.height.max(p.border_width) } * s),
            // Flutter's VerticalDivider takes 16 dp across (its Width) with the line in the middle,
            // as the original's builder draws it (36-booking-menu.png: line 8 dp into the card).
            Kind::VerticalDivider => vec2(p.form.line_width.unwrap_or(16.0).max(p.border_width) * s, 40.0 * s),
            Kind::Spacer => Vec2::ZERO,
            Kind::ProgressBar => {
                // Circular: its Diameter (120 for a new one, as the original's panel).
                if p.circular {
                    Vec2::splat(if p.form.diameter > 0.0 { p.form.diameter } else { 60.0 } * s).min(Vec2::splat(w.max(1.0)))
                } else {
                    vec2(w.min(300.0 * s), p.height * s)
                }
            }
            // In the editor the original shows a Badge over its "Add Here" hint, 70 x 26 (WidgetsTest).
            Kind::Badge if !self.preview => vec2(70.0 * s, 26.0 * s),
            Kind::Badge => {
                let g = self.galley(&p.text, FontId::new(12.0 * s, bold_family()), Color32::WHITE, f32::INFINITY);
                vec2((g.size().x + 14.0 * s).max(22.0 * s), 22.0 * s)
            }
            // A failed validation's message adds a line under the field.
            Kind::TextField => vec2(w.min(300.0 * s), if self.field_error(n.id).is_some() { 72.0 } else { 50.0 } * s),
            // Measured in the original's builder (calendar-0.png, ModulesTest, Pixel 9): a compact
            // checkbox takes 32 dp, a switch 48 dp around its 52x32 track, a tile with a subtitle
            // 64 dp, a slider 48 dp.
            Kind::Checkbox => Vec2::splat(if p.form.density == "Standard" { 40.0 } else { 32.0 } * s),
            Kind::Switch => vec2(52.0 * s, 48.0 * s),
            Kind::CheckboxListTile | Kind::SwitchListTile => vec2(w.min(320.0 * s), if p.label.is_empty() { 48.0 } else { 64.0 } * s),
            Kind::ListTile => vec2(w.min(320.0 * s), if p.label.is_empty() { 52.0 } else { 64.0 } * s),
            Kind::Slider => vec2(w.min(300.0 * s), 48.0 * s),
            Kind::DropDown => vec2(w.min(200.0 * s), 50.0 * s),
            Kind::RadioButton => {
                // Option Height / Width / Spacing and Axis from the property sheet (right/strips/radiobutton).
                use crate::widget_specs as ws;
                let k = Kind::RadioButton;
                let oh = ws::num(p, k, "height").max(16.0) * s;
                let gap = ws::opt(p, k, "spacing").unwrap_or(0.0) * s;
                let widths: Vec<f32> = p.options.iter().map(|o| ws::opt(p, k, "width").map(|w| w * s)
                    .unwrap_or_else(|| self.galley(o, FontId::proportional(14.0 * s), Color32::WHITE, f32::INFINITY).size().x + 36.0 * s)).collect();
                let n = p.options.len() as f32;
                if ws::text(p, k, "axis") == "Horizontal" { vec2(widths.iter().sum::<f32>() + gap * (n - 1.0).max(0.0), oh) }
                else { vec2(widths.iter().copied().fold(0.0, f32::max), n * oh + gap * (n - 1.0).max(0.0)) }
            }
            Kind::ChoiceChips => {
                let sizes: Vec<Vec2> = p.options.iter().map(|o| self.chip_size(o)).collect();
                flow_size(&sizes, w, p.spacing * s, p.spacing * s)
            }
            // The stars side by side with no gap (WidgetsTest capture: 5 x 24 = 120).
            Kind::RatingBar => vec2(p.max.max(1.0) * p.icon_size * s, p.icon_size * s),
            Kind::CountController => vec2(140.0 * s, 46.0 * s),
            Kind::PinCode => {
                // Field Width / Height from the property sheet; spread alignments take the row's width.
                use crate::widget_specs as ws;
                let k = Kind::PinCode;
                let c = p.columns.max(1) as f32;
                let (fw, fh) = (ws::num(p, k, "field_w").max(8.0) * s, ws::num(p, k, "field_h").max(8.0) * s);
                let spread = ws::text(p, k, "align").starts_with("Space");
                vec2(if spread { w.max(c * fw) } else { c * fw + (c - 1.0) * 10.0 * s }, fh + 4.0 * s)
            }
            // A Card keeps Flutter's 4 dp margin on every side (the generated Card() has it, and
            // the original's builder shows it: 36-booking-menu.png, ModulesTest).
            Kind::Card => {
                let m = 8.0 * s;
                // An empty one is 100 x 100 on the original's canvas (WidgetsTest capture).
                let empty = if self.preview { Vec2::ZERO } else { Vec2::splat(100.0 * s) };
                n.children.first().map(|c| self.size(c, (w - m).max(0.0), (h - m).max(0.0))).unwrap_or(empty) + Vec2::splat(m)
            }
            Kind::Container | Kind::Tooltip => {
                if let Some(c) = n.children.first() {
                    self.size(c, w, h)
                } else if n.kind == Kind::Container {
                    Vec2::ZERO
                } else {
                    vec2(0.0, 0.0)
                }
            }
            Kind::CustomWidget => vec2(220.0 * s, 100.0 * s),
            Kind::ComponentRef => {
                self.with_component(n, |renderer, root| renderer.size(root, w, h))
                    .unwrap_or_else(|| vec2(120.0 * s, 40.0 * s))
            }
            Kind::Column | Kind::ListView | Kind::Flex if !lays_out_across(n) => {
                let (sizes, total, _) = self.column_sizes(n, w, h);
                let mw = sizes.iter().fold(0.0f32, |a, b| a.max(b.x));
                let width = if n.kind == Kind::ListView || p.cross_axis == CrossAxis::Stretch { w } else { mw };
                vec2(if width.is_finite() { width } else { mw }, total)
            }
            Kind::Row | Kind::Flex | Kind::ListView if lays_out_across(n) => {
                let (sizes, total, _) = self.row_sizes(n, w, h);
                let mh = sizes.iter().fold(0.0f32, |a, b| a.max(b.y));
                vec2(if w.is_finite() && !main_axis_min(n) { w } else { total }, mh.min(h))
            }
            Kind::Stack => {
                let mut sz = Vec2::ZERO;
                for c in &n.children {
                    let cs = self.size(c, w, h);
                    sz = sz.max(cs);
                }
                sz
            }
            Kind::GridView => {
                let (cw, ch) = self.grid_cell(n, w);
                let cols = p.columns.max(1) as usize;
                let rows = n.children.len().div_ceil(cols).max(1);
                vec2(w, rows as f32 * ch + (rows as f32 - 1.0) * p.spacing * s).max(vec2(cw, 0.0))
            }
            // An empty Wrap is a blank 100 x 100 on the original's canvas (WidgetsTest capture).
            Kind::Wrap if n.children.is_empty() && !self.preview => Vec2::splat(100.0 * s),
            Kind::Wrap => {
                let sizes: Vec<Vec2> = n.children.iter().map(|c| self.size(c, w, f32::INFINITY)).collect();
                flow_size(&sizes, w, p.spacing * s, p.spacing * s)
            }
            Kind::PageView => {
                let child_h = if h.is_finite() { h } else { 300.0 * s };
                vec2(w, child_h)
            }
            Kind::TabBar => {
                let (bar, _, _) = tab_bar_geometry(n, Rect::from_min_size(Pos2::ZERO, vec2(w, 0.0)), s);
                let head = bar.height();
                let (_, pages) = tab_bar_parts(n);
                let body = pages
                    .get(self.tab_index(n))
                    .and_then(|page| page.children.first())
                    .map(|c| self.size(c, w, if h.is_finite() { h - head } else { h }).y)
                    .unwrap_or(80.0 * s);
                vec2(w, head + body)
            }
            Kind::Expandable => {
                let head = self.expandable_header(n, w).map(|(_, h)| h).unwrap_or(48.0 * s);
                let open = self.expanded(n);
                let mut body = 0.0;
                if open {
                    for c in &n.children {
                        body += self.size(c, w, f32::INFINITY).y + 6.0 * s;
                    }
                }
                vec2(w, head + body)
            }
            _ => crate::extra::content_size(self, n, w, h),
        }
    }

    /// In the editor the Expandable shows its "Active View"; the preview starts from "Initially
    /// Expanded" until tapped.
    fn expanded(&self, n: &Node) -> bool {
        use crate::widget_specs as ws;
        if self.preview {
            self.rt(n.id).and_then(|r| r.on).unwrap_or_else(|| ws::on(&n.props, Kind::Expandable, "initial"))
        } else {
            n.kind != Kind::Expandable || ws::text(&n.props, Kind::Expandable, "view") == "Expanded" || !n.props.spec.contains_key("view")
        }
    }

    fn chip_size(&self, t: &str) -> Vec2 {
        let g = self.galley(t, FontId::proportional(13.0 * self.s), Color32::WHITE, f32::INFINITY);
        vec2(g.size().x + 28.0 * self.s, 34.0 * self.s)
    }

    fn timer_text(&self, n: &Node) -> String {
        let total = self.rt(n.id).and_then(|r| r.num).unwrap_or(n.props.value).max(0.0) as i64;
        // Its Format (mm:ss for a new one: "01:00" in the WidgetsTest capture).
        match n.props.form.timer_format.as_str() {
            "HH:mm:ss" => format!("{:02}:{:02}:{:02}", total / 3600, (total / 60) % 60, total % 60),
            "ss" => format!("{:02}", total),
            _ => format!("{:02}:{:02}", total / 60, total % 60),
        }
    }

    fn grid_cell(&self, n: &Node, w: f32) -> (f32, f32) {
        let c = n.props.columns.max(1) as f32;
        let sp = n.props.spacing * self.s;
        let cw = ((w - sp * (c - 1.0)) / c).max(1.0);
        (cw, cw / n.props.aspect.max(0.1))
    }

    fn flex_of(&self, c: &Node) -> u32 {
        if c.props.bindings.contains_key("flex") {
            let mut resolved = c.clone();
            resolved.props = crate::bindings::resolve_in(&c.props, Some(self.project), self.rt, self.viewport, self.dark);
            return self.flex_of(&resolved);
        }
        if c.kind == Kind::Spacer || (c.props.flexible && c.props.flex == 0) {
            c.props.flex.max(1)
        } else {
            c.props.flex
        }
    }

    /// Child sizes of a column, its total height and leftover space.
    /// A ListView's gap between items, its start and end padding and its separator component
    /// (ListViewCodeGen 0x45b400): the component's Height (or its own height) replaces the spacing.
    fn list_layout(&mut self, n: &Node, w: f32) -> (f32, f32, f32, Option<Node>) {
        let s = self.s;
        let (lead, trail) = crate::model::list_padding(self.project, n);
        let Some(component) = crate::model::list_separator_component(self.project, n) else {
            return (n.props.spacing * s, lead * s, trail * s, None);
        };
        let mut separator = Node::new(Kind::ComponentRef);
        separator.id = n.id;
        separator.props.component = component.id;
        let height = match n.props.list_view.separator_height {
            Some(h) => h * s,
            None => self.size(&separator, w, f32::INFINITY).y,
        };
        (height, lead * s, trail * s, Some(separator))
    }

    fn column_sizes(&mut self, n: &Node, w: f32, h: f32) -> (Vec<Vec2>, f32, f32) {
        let s = self.s;
        let (sp, ends) = if n.kind == Kind::ListView {
            let (gap, lead, trail, _) = self.list_layout(n, w);
            (gap, lead + trail)
        } else {
            let (lead, trail) = crate::model::list_padding(self.project, n);
            (n.props.spacing * s, (lead + trail) * s)
        };
        let kids: Vec<&Node> = n.children.iter().filter(|c| self.is_visible(c)).collect();
        let stretch = n.props.cross_axis == CrossAxis::Stretch || n.kind == Kind::ListView;
        let mut sizes = vec![Vec2::ZERO; kids.len()];
        let mut used = 0.0;
        let mut flex_total = 0;
        for (i, c) in kids.iter().enumerate() {
            let f = if h.is_finite() { self.flex_of(c) } else { 0 };
            if f > 0 {
                flex_total += f;
                continue;
            }
            let mut sz = self.size(c, w, f32::INFINITY);
            if stretch && w.is_finite() && c.props.width_mode != SizeMode::Fixed {
                sz.x = w;
            }
            used += sz.y;
            sizes[i] = sz;
        }
        let gaps = sp * (kids.len().saturating_sub(1)) as f32 + ends;
        let free = if h.is_finite() { (h - used - gaps).max(0.0) } else { 0.0 };
        if flex_total > 0 {
            for (i, c) in kids.iter().enumerate() {
                let f = self.flex_of(c);
                if f > 0 {
                    let ch = free * f as f32 / flex_total as f32;
                    let mut sz = self.size(c, w, ch);
                    // Flexible (loose): its own height, at most its share; Expanded: the share.
                    sz.y = if c.props.flexible { sz.y.min(ch) } else { ch };
                    if stretch && w.is_finite() {
                        sz.x = w;
                    }
                    sizes[i] = sz;
                }
            }
            (sizes, used + gaps + free, 0.0)
        } else {
            (sizes, used + gaps, free)
        }
    }

    /// `h` is the most height the row may take: its children can't be taller (Flutter's
    /// constraints).
    fn row_sizes(&mut self, n: &Node, w: f32, h: f32) -> (Vec<Vec2>, f32, f32) {
        let s = self.s;
        let sp = n.props.spacing * s;
        let kids: Vec<&Node> = n.children.iter().filter(|c| self.is_visible(c)).collect();
        let mut sizes = vec![Vec2::ZERO; kids.len()];
        let mut used = 0.0;
        let mut flex_total = 0;
        let (lead, trail) = crate::model::list_padding(self.project, n);
        let gaps = sp * (kids.len().saturating_sub(1)) as f32 + (lead + trail) * s;
        // A horizontal list (or a scrolling row) gives each child its natural width and scrolls,
        // as Flutter's ListView does; a plain row shares out its width.
        let scrolls = n.kind == Kind::ListView || n.props.scroll.scrollable;
        for (i, c) in kids.iter().enumerate() {
            let f = if w.is_finite() && !scrolls { self.flex_of(c) } else { 0 };
            if f > 0 {
                flex_total += f;
                continue;
            }
            let avail = if w.is_finite() && !scrolls { (w - used - gaps).max(0.0) } else { f32::INFINITY };
            let sz = self.size(c, avail, h);
            used += sz.x;
            sizes[i] = sz;
        }
        let free = if w.is_finite() { (w - used - gaps).max(0.0) } else { 0.0 };
        if flex_total > 0 {
            for (i, c) in kids.iter().enumerate() {
                let f = self.flex_of(c);
                if f > 0 {
                    let cw = free * f as f32 / flex_total as f32;
                    let mut sz = self.size(c, cw, h);
                    sz.x = if c.props.flexible { sz.x.min(cw) } else { cw };
                    sizes[i] = sz;
                }
            }
            (sizes, used + gaps + free, 0.0)
        } else {
            (sizes, used + gaps, free)
        }
    }

    // ------------------------------------------------------------ paint

    /// Lay out and paint `n` into `rect` (already sized by `size`).
    /// In the editor, generated children: the template, then faded copies (BUILDER_COPIES,
    /// BUILDER_COPY_OPACITY), as the original's builder shows them — in a list either way, a
    /// grid, a column or a row (VocoStar UserVocals, UserClone, onboard02 captures, 2026-11-15).
    /// An imported generator ("generator") always shows its template: the builder runs no data.
    fn builder_copies(&self, n: &Node) -> Option<Node> {
        if self.preview || n.children.len() != 1 || !matches!(n.kind, Kind::ListView | Kind::GridView | Kind::Column | Kind::Row | Kind::Wrap) { return None; }
        let imported = n.props.spec.contains_key("generator");
        if !imported && (n.kind != Kind::ListView || crate::model::list_horizontal(n)) { return None; }
        if !imported && n.inspector.dynamic.is_none() { return None; }
        let mut copies = n.clone();
        copies.inspector.dynamic = None;
        copies.props.spec.remove("generator");
        copies.children = (0..BUILDER_COPIES).map(|i| {
            let mut c = n.children[0].clone();
            if i > 0 { c.props.opacity.value = crate::bindings::Input::literal(VarType::Double, BUILDER_COPY_OPACITY.to_string()); }
            c
        }).collect();
        Some(copies)
    }

    pub fn draw(&mut self, n: &Node, rect: Rect, depth: usize) {
        if crate::layout::canvas::routes(self, n) { return crate::layout::canvas::bridge_draw(self, n, rect, depth); }
        if n.props.spec.contains_key("generator") {
            if let Some(copies) = self.builder_copies(n) { return self.draw(&copies, rect, depth); }
        }
        if let Some(expanded) = crate::inspector::expand_dynamic(n, self.project, self.rt) {
            return self.draw(&expanded, rect, depth);
        }
        if let Some(copies) = self.builder_copies(n) {
            return self.draw(&copies, rect, depth);
        }
        if !n.props.bindings.is_empty() {
            let mut resolved = n.clone();
            resolved.props = crate::bindings::resolve_in(&n.props, Some(self.project), self.rt, self.viewport, self.dark);
            return self.draw(&resolved, rect, depth);
        }
        if !self.is_visible(n) {
            return;
        }
        let saved_opacity = self.painter.opacity();
        let opacity = crate::opacity::native(&n.props.opacity, self.painter.ctx(), egui::Id::new(("node-opacity", n.id)), self.project, self.rt, self.viewport, self.dark, self.preview, self.time);
        self.painter.multiply_opacity(opacity);
        let rect = self.animate(n, rect);
        self.draw_inner(n, rect, depth);
        self.painter.set_opacity(saved_opacity);
    }

    /// Page-load animations: how far each effect has run moves, fades or shakes the widget.
    fn animate(&mut self, n: &Node, mut rect: Rect) -> Rect {
        if !self.preview || n.animations.is_empty() {
            return rect;
        }
        let s = self.s;
        let mut op = 1.0;
        for a in &n.animations {
            let action = a.trigger == AnimTrigger::OnActionTrigger;
            let options = &n.inspector.animation_options[usize::from(action)];
            // Not triggered yet: "Apply Initial State" holds the effect at its start.
            let started = if action { self.rt.animation_starts.get(&n.id).copied() } else { Some(self.anim_t0) };
            if started.is_none() && !(action && options.apply_initial) { continue; }
            let number = |key, default| crate::inspector::animation_number(a, key, default, self.project, self.rt);
            let ms = match started { Some(start) => (self.time - start) * 1000.0 - number("delay", a.delay_ms as f32) as f64, None => -1.0 };
            if ms < 0.0 && options.hide_before { op = 0.0; continue; }
            let elapsed = (ms / number("duration", a.duration_ms as f32).max(1.0) as f64).max(0.0) as f32;
            let t = if options.looping { let t = elapsed % if options.reverse { 2.0 } else { 1.0 }; if options.reverse && t > 1.0 { 2.0 - t } else { t } }
                else if options.reverse { if elapsed > 1.0 { (2.0 - elapsed).clamp(0.0, 1.0) } else { elapsed } } else { elapsed.min(1.0) };
            let e = crate::inspector::curve(&a.settings.curve, t);
            match a.effect {
                Effect::Fade => op *= number("begin", 0.0) + (number("end", 1.0) - number("begin", 0.0)) * e,
                Effect::Slide => rect = rect.translate(vec2(number("beginX", 0.0) + (number("endX", 0.0) - number("beginX", 0.0)) * e,
                    number("beginY", 0.0) + (number("endY", 0.0) - number("beginY", 0.0)) * e) * s),
                Effect::Shake => { let wave = (ms as f32 / 1000.0 * number("hz", 10.0) * std::f32::consts::TAU).sin() * (1.0 - t);
                    rect = rect.translate(vec2(wave * number("offsetX", 0.0), wave * number("offsetY", 0.0)) * s); },
                Effect::Scale => {
                    let x=number("beginX",1.0)+(number("endX",1.0)-number("beginX",1.0))*e;
                    let y=number("beginY",1.0)+(number("endY",1.0)-number("beginY",1.0))*e;
                    rect=Rect::from_center_size(rect.center(),vec2(rect.width()*x.max(0.0),rect.height()*y.max(0.0)));
                }
                Effect::Flip | Effect::Tilt | Effect::Rotate => {
                    op *= e;
                    rect = rect.translate(vec2(0.0, (1.0 - e) * 10.0 * s));
                }
                _ => op *= e,
            }
        }
        self.painter.multiply_opacity(op);
        rect
    }

    fn draw_inner(&mut self, n: &Node, rect: Rect, depth: usize) {
        self.out.push(Placed {
            id: n.id,
            kind: n.kind,
            rect,
            depth,
            accepts: n.can_take_child(),
            in_component: self.comp_stack.first().copied(),
            scroll_extent: 0.0,
        });
        let dim = !n.props.visible && !self.preview;
        let s = self.s;
        let rect = if n.kind == Kind::Card { rect.shrink(4.0 * s) } else { rect };
        let p = &n.props;
        let pad = self.pad(n);
        // Padding outside the widget (see `size`): it draws in the box inside it.
        let out_pad = self.outer_pad(n);
        let rect = Rect::from_min_max(rect.min + vec2(out_pad[0], out_pad[1]), rect.max - vec2(out_pad[2], out_pad[3]));
        let pad = if padding_outside(n.kind) { [0.0; 4] } else { pad };
        let inner = Rect::from_min_max(rect.min + vec2(pad[0], pad[1]), rect.max - vec2(pad[2], pad[3]));
        let radius = CornerRadius::same((p.radius * s).round().clamp(0.0, 255.0) as u8);
        let painter = self.painter.clone();

        // Decoration shared by boxes.
        if matches!(n.kind, Kind::Container | Kind::Card) {
            if p.elevation > 0.0 {
                let sh = epaint::Shadow {
                    offset: [0, (p.elevation * s).round().min(40.0) as i8],
                    blur: (p.elevation * 3.0 * s).min(60.0) as u8,
                    spread: 0,
                    color: Color32::from_black_alpha(if self.dark { 90 } else { 30 }),
                };
                painter.add(sh.as_shape(rect, radius));
            }
            let fill = self.color(&p.fill);
            if p.gradient {
                gradient_rrect(&painter, rect, p.radius * s, fill, self.color(&p.gradient_to));
            } else {
                painter.rect_filled(rect, radius, fill);
            }
            if p.border_width > 0.0 {
                painter.rect_stroke(rect, radius, Stroke::new(p.border_width * s, self.color(&p.border_color)), StrokeKind::Inside);
            }
        }

        match n.kind {
            Kind::Text | Kind::Timer => {
                let t = if n.kind == Kind::Timer { self.timer_text(n) } else { self.resolve(&p.text) };
                let (f, b) = self.font(&p.style, p.font_size, p.bold);
                let col = self.text_color(&p.color, &p.style);
                // A text that fits on its line as measured stays on it: the layout may want a
                // fraction of a pixel more than the measured width and would wrap the last letter.
                let natural = self.styled_galley(&t, p, f.clone(), col, f32::INFINITY);
                let wrap = if natural.size().x <= inner.width() + 1.5 { f32::INFINITY } else { inner.width() + 0.5 };
                let g = if wrap.is_infinite() { natural } else { self.styled_galley(&t, p, f, col, wrap) };
                let x = match p.text_align {
                    TextAlignment::Start => inner.left(),
                    TextAlignment::Center => inner.center().x - g.size().x / 2.0,
                    TextAlignment::End => inner.right() - g.size().x,
                    TextAlignment::Justify => inner.left(),
                };
                let _ = b;
                self.text_shadows(p, pos2(x, inner.top()), &g);
                // GradientText: each glyph takes the gradient's colour at its place (linear in the
                // chosen direction, or radial from the centre over Radius × the half diagonal).
                let g = match &p.text_gradient { Some(gradient) if n.kind == Kind::Text => self.gradient_galley(&g, gradient), _ => g };
                painter.galley(pos2(x, inner.top()), g, col);
            }
            Kind::Button => {
                if p.elevation > 0.0 {
                    let sh = epaint::Shadow { offset: [0, 2], blur: (p.elevation * 3.0 * s) as u8, spread: 0, color: Color32::from_black_alpha(40) };
                    painter.add(sh.as_shape(rect, radius));
                }
                // Button Disable Options › Preview in UI Builder: the disabled colours.
                let preview_disabled = p.button.disable_options && p.button.disable_preview;
                let fill = if preview_disabled && p.button.disabled_color != ColorRef::None { self.color(&p.button.disabled_color) } else { self.color(&p.fill) };
                painter.rect_filled(rect, radius, fill);
                if p.border_width > 0.0 {
                    painter.rect_stroke(rect, radius, Stroke::new(p.border_width * s, self.color(&p.border_color)), StrokeKind::Inside);
                }
                let (f, _) = self.font(&p.style, p.font_size, p.bold);
                let col = if preview_disabled && p.button.disabled_text_color != ColorRef::None { self.color(&p.button.disabled_text_color) } else { self.color(&p.color) };
                let g = self.styled_galley(&p.text, p, f.clone(), col, f32::INFINITY);
                // Icon colour, padding and position from Icon Properties.
                let icon_pad = p.button.icon_padding;
                let icon_col = if p.button.icon_color == ColorRef::None { col } else { self.color(&p.button.icon_color) };
                let icon_w = if p.icon.is_empty() { 0.0 } else { (p.icon_size + 8.0 + icon_pad[0] + icon_pad[2]) * s };
                let total = g.size().x + icon_w;
                let mut x = rect.center().x - total / 2.0;
                let draw_icon = |x: f32| {
                    painter.text(pos2(x + icon_pad[0] * s, rect.center().y + (icon_pad[1] - icon_pad[3]) * s / 2.0), Align2::LEFT_CENTER,
                        icon_glyph(&p.icon), crate::icon_picker::font(&p.icon, p.icon_size * s), icon_col);
                };
                if !p.icon.is_empty() && !p.button.icon_trailing {
                    draw_icon(x);
                    x += icon_w;
                }
                let at = pos2(x, rect.center().y - g.size().y / 2.0);
                let text_w = g.size().x;
                self.text_shadows(p, at, &g);
                painter.galley(at, g, col);
                if !p.icon.is_empty() && p.button.icon_trailing {
                    draw_icon(x + text_w + 8.0 * s);
                }
            }
            Kind::Icon => {
                let col = self.color(&p.color);
                painter.text(rect.center(), Align2::CENTER_CENTER, icon_glyph(&p.icon), crate::icon_picker::font(&p.icon, p.icon_size * s), col);
            }
            Kind::ToggleIcon => {
                // The Off Icon Properties' icon, colour and size when off.
                let on = self.rt(n.id).and_then(|r| r.on).unwrap_or(p.checked);
                let f = &p.form;
                let off = if f.off_icon.is_empty() { toggle_off_icon(&p.icon) } else { f.off_icon.clone() };
                let (name, col, size) = if on { (p.icon.clone(), self.color(&p.color), p.icon_size) }
                    else { (off, if f.off_icon_color == ColorRef::None { self.tc("Secondary Text") } else { self.color(&f.off_icon_color) }, f.off_icon_size.unwrap_or(p.icon_size)) };
                painter.text(rect.center(), Align2::CENTER_CENTER, icon_glyph(&name), crate::icon_picker::font(&name, size * s), col);
            }
            Kind::IconButton => {
                let r = CornerRadius::same((p.radius * s).min(rect.width() / 2.0) as u8);
                painter.rect_filled(rect, r, self.color(&p.fill));
                if p.border_width > 0.0 {
                    painter.rect_stroke(rect, r, Stroke::new(p.border_width * s, self.color(&p.border_color)), StrokeKind::Inside);
                }
                painter.text(rect.center(), Align2::CENTER_CENTER, icon_glyph(&p.icon), crate::icon_picker::font(&p.icon, p.icon_size * s), self.color(&p.color));
            }
            Kind::Image | Kind::CircleImage => {
                // In the editor an image from a variable shows its UI Builder value.
                // A variable's label ("[vocalImage]", passed by a caller) isn't an image: the
                // widget's own UI Builder image if it has one (VocoStar CardVocalList's photos),
                // else nothing, as the original's builder.
                let label = |v: &str| v.trim().starts_with('[') && v.trim().ends_with(']');
                let shown = if (p.image_path.trim().is_empty() || label(&p.image_path)) && !self.preview { p.spec.get("builder_image").cloned().unwrap_or_default() } else { p.image_path.clone() };
                if !self.preview && label(&shown) { return; }
                if !shown.trim().is_empty() {
                    let source = self.rt.resolve(&shown);
                    let radius = if n.kind == Kind::CircleImage { rect.width().min(rect.height()) / 2.0 } else { p.radius * s };
                    crate::media::paint_on_canvas(&painter, source.trim(), rect, p.image_fit, radius);
                    if dim { painter.rect_filled(rect, radius.min(255.0) as u8, Color32::from_rgba_unmultiplied(128,128,128,90)); }
                    return;
                }
                // No path: nothing, as the original's builder (no picture of our own).
            }
            Kind::Divider => {
                let y = rect.center().y;
                painter.line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], Stroke::new(p.border_width.max(0.5) * s, self.color(&p.color)));
            }
            Kind::VerticalDivider => {
                let x = rect.center().x;
                painter.line_segment([pos2(x, rect.top()), pos2(x, rect.bottom())], Stroke::new(p.border_width.max(0.5) * s, self.color(&p.color)));
            }
            Kind::ProgressBar => {
                let v = self.rt(n.id).and_then(|r| r.num).unwrap_or(p.value).clamp(0.0, 1.0);
                if p.circular {
                    // The ring is the bar's Height thick, the value text in the middle.
                    let line = (p.height.max(1.0) * s).min(rect.width() / 2.0);
                    let c = rect.center();
                    let r = rect.width().min(rect.height()) / 2.0 - line / 2.0;
                    // Centred on the same radius as the value arc, as in the original's builder
                    // (calendar-0.png: both rings 12 dp wide, 120 dp across).
                    let ring: Vec<Pos2> = (0..96).map(|i| c + Vec2::angled(std::f32::consts::TAU * i as f32 / 96.0) * r).collect();
                    painter.add(egui::Shape::closed_line(ring, Stroke::new(line, self.color(&p.fill))));
                    let pts: Vec<Pos2> = (0..=48)
                        .map(|i| {
                            let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * v * i as f32 / 48.0;
                            c + vec2(a.cos(), a.sin()) * r
                        })
                        .collect();
                    painter.add(egui::Shape::line(pts, Stroke::new(line, self.color(&p.color))));
                    if !p.text.is_empty() {
                        let (font, _) = self.font(&p.style, p.font_size, p.bold);
                        // Its own Text Color (spec "text_color"), not the Progress Color.
                        let text_color = crate::widget_specs::decode_color(p.spec.get("text_color").map(String::as_str).unwrap_or(""));
                        painter.text(c, Align2::CENTER_CENTER, self.resolve(&p.text), font, self.text_color(&text_color, &p.style));
                    }
                } else {
                    // The bar keeps its own thickness, centred, in a taller box (as Flutter's
                    // LinearPercentIndicator does: VocoStar's onboarding bar is 7 dp).
                    let bar = Rect::from_center_size(rect.center(), vec2(rect.width(), (p.height.max(1.0) * s).min(rect.height())));
                    let r = CornerRadius::same((bar.height() / 2.0) as u8);
                    painter.rect_filled(bar, r, self.color(&p.fill));
                    let mut f = bar;
                    f.set_width(bar.width() * v);
                    painter.rect_filled(f, r, self.color(&p.color));
                }
            }
            // The original's editor: its child hint "Add Here" in grey with the badge over its end.
            Kind::Badge if !self.preview => {
                painter.text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, "Add Here", FontId::proportional(HINT_FONT * s), HINT_GREY);
                let g = self.galley(&self.resolve(&p.text), FontId::new(12.0 * s, bold_family()), Color32::WHITE, f32::INFINITY);
                let pill = Rect::from_center_size(pos2(rect.left() + 59.0 * s, rect.top() + 11.0 * s), vec2((g.size().x + 10.0 * s).max(22.0 * s), 22.0 * s));
                painter.rect_filled(pill, CornerRadius::same((pill.height() / 2.0) as u8), self.color(&p.fill));
                painter.text(pill.center(), Align2::CENTER_CENTER, self.resolve(&p.text), FontId::new(12.0 * s, bold_family()), self.color(&p.color));
            }
            Kind::Badge => {
                painter.rect_filled(rect, CornerRadius::same((rect.height() / 2.0) as u8), self.color(&p.fill));
                let px = if p.font_size > 0.0 { p.font_size } else { 12.0 };
                painter.text(rect.center(), Align2::CENTER_CENTER, self.resolve(&p.text), FontId::new(px * s, bold_family()), self.color(&p.color));
            }
            Kind::TextField => self.draw_input_box(n, rect, &self.resolve(&p.label), true),
            Kind::DropDown => {
                use crate::widget_specs as ws;
                let k = Kind::DropDown;
                // Allow Multi Select: the picked options joined by commas.
                let picked: Vec<String> = if ws::on(p, k, "multi") { self.rt(n.id).map(|r| r.multi.iter().filter_map(|i| p.options.get(*i).cloned()).collect()).unwrap_or_default() } else { vec![] };
                let sel = if picked.is_empty() { self.rt(n.id).and_then(|r| r.sel) } else { Some(0) };
                // In the editor an imported initial option labelled as the original's builder does.
                let initial = p.spec.get("initial_label").filter(|_| !self.preview && sel.is_none());
                let text = if picked.is_empty() { sel.and_then(|i| p.options.get(i)).cloned().or_else(|| initial.cloned()).unwrap_or(p.hint.clone()) } else { picked.join(", ") };
                // Fill Color, Border Width and the icon from the property sheet (right/strips/dropdown).
                let r = CornerRadius::same((p.radius * s).clamp(0.0, 255.0) as u8);
                painter.rect_filled(rect, r, self.sc(p, k, "fill"));
                let bw = ws::num(p, k, "border_w");
                let open = self.rt.constants.get(&format!("menu.{}", n.id)).is_some_and(|v| v == "true");
                // Focus Border Color while its menu is open.
                let focus = ws::color(p, k, "focus_border");
                if open && focus != ColorRef::None { painter.rect_stroke(rect, r, Stroke::new(bw.max(1.0) * s, self.color(&focus)), StrokeKind::Inside); }
                else if bw > 0.0 { painter.rect_stroke(rect, r, Stroke::new(bw * s, self.color(&p.border_color)), StrokeKind::Inside); }
                let font = FontId::proportional(if p.font_size > 0.0 { p.font_size } else { 14.0 } * s);
                let col = if sel.is_none() && initial.is_none() { self.tc("Secondary Text") } else if p.color == ColorRef::None { self.tc("Primary Text") } else { self.color(&p.color) };
                painter.text(pos2(rect.left() + 14.0 * s, rect.center().y), Align2::LEFT_CENTER, &text, font, col);
                let icon = ws::text(p, k, "icon");
                let isz = ws::num(p, k, "icon_size").max(8.0) * s;
                painter.text(pos2(rect.right() - 8.0 * s - isz / 2.0, rect.center().y), Align2::CENTER_CENTER, icon_glyph(&icon), crate::icon_picker::font(&icon, isz), self.sc(p, k, "icon_color"));
            }
            Kind::Checkbox => {
                let on = self.rt(n.id).and_then(|r| r.on).unwrap_or(p.checked);
                self.draw_check_with(rect.center(), on, self.preview_disabled(p, 0).unwrap_or_else(|| self.color(&p.color)), Some(&p.form));
            }
            Kind::Switch => {
                let on = self.rt(n.id).and_then(|r| r.on).unwrap_or(p.checked);
                // The 52x32 track centred in its 48 dp box (calendar-0.png).
                let track = Rect::from_center_size(rect.center(), vec2(52.0 * s, 32.0 * s).min(rect.size()));
                self.draw_switch_with(track, on, self.preview_disabled(p, 1).unwrap_or_else(|| self.color(&p.color)), Some(&p.form));
            }
            Kind::CheckboxListTile | Kind::SwitchListTile => {
                // round13/swlt, right/checkboxlisttile: tile colour and corners, the control at
                // the end (or the start with Leading), title and subtitle in their own colours.
                let lt = &p.list_tile;
                let corners = lt.radius.map(|r| CornerRadius { nw: (r[0] * s) as u8, ne: (r[1] * s) as u8, sw: (r[2] * s) as u8, se: (r[3] * s) as u8 }).unwrap_or_default();
                painter.rect_filled(rect, corners, self.color(&p.fill));
                let pad = lt.content_padding.map(|v| v[0]).unwrap_or(16.0) * s;
                let control_w = if n.kind == Kind::SwitchListTile { 52.0 * s } else { 28.0 * s };
                let tx = if lt.leading { rect.left() + pad + control_w + 12.0 * s } else { rect.left() + pad };
                let look_color = |c: &ColorRef, fallback: &str| if *c == ColorRef::None { self.tc(fallback) } else { self.color(c) };
                let title_col = look_color(&lt.title.color, "Primary Text");
                let sub_col = look_color(&lt.subtitle.color, "Secondary Text");
                let dense = if lt.dense { 0.9 } else { 1.0 };
                let tf = FontId::new(if lt.title.size > 0.0 { lt.title.size } else { 16.0 } * s * dense, FontFamily::Proportional);
                let sf = FontId::new(if lt.subtitle.size > 0.0 { lt.subtitle.size } else { 13.0 } * s * dense, FontFamily::Proportional);
                if p.label.is_empty() {
                    painter.text(pos2(tx, rect.center().y), Align2::LEFT_CENTER, self.resolve(&p.text), tf, title_col);
                } else {
                    painter.text(pos2(tx, rect.center().y - 1.0 * s), Align2::LEFT_BOTTOM, self.resolve(&p.text), tf, title_col);
                    painter.text(pos2(tx, rect.center().y + 3.0 * s), Align2::LEFT_TOP, self.resolve(&p.label), sf, sub_col);
                }
                let at = if lt.leading { pos2(rect.left() + pad + control_w / 2.0, rect.center().y) } else { pos2(rect.right() - pad - control_w / 2.0, rect.center().y) };
                let on = self.rt(n.id).and_then(|r| r.on).unwrap_or(p.checked);
                if n.kind == Kind::CheckboxListTile {
                    self.draw_check_with(at, on, self.preview_disabled(p, 0).unwrap_or_else(|| self.color(&p.color)), Some(&p.form));
                } else {
                    let col = self.preview_disabled(p, 1).unwrap_or_else(|| self.color(&p.color));
                    self.draw_switch_with(Rect::from_center_size(at, vec2(46.0 * s, 28.0 * s)), on, col, Some(&p.form));
                }
            }
            Kind::ListTile => {
                painter.rect_filled(rect, radius, self.color(&p.fill));
                let tx = rect.left() + 16.0 * s;
                let title_col = self.tc("Primary Text");
                let sub_col = self.tc("Secondary Text");
                let tf = FontId::new(16.0 * s, FontFamily::Proportional);
                let sf = FontId::new(13.0 * s, FontFamily::Proportional);
                if p.label.is_empty() {
                    painter.text(pos2(tx, rect.center().y), Align2::LEFT_CENTER, self.resolve(&p.text), tf, title_col);
                } else {
                    painter.text(pos2(tx, rect.center().y - 1.0 * s), Align2::LEFT_BOTTOM, self.resolve(&p.text), tf, title_col);
                    painter.text(pos2(tx, rect.center().y + 3.0 * s), Align2::LEFT_TOP, self.resolve(&p.label), sf, sub_col);
                }
                let right = pos2(rect.right() - 28.0 * s, rect.center().y);
                match n.kind {
                    Kind::CheckboxListTile => {
                        let on = self.rt(n.id).and_then(|r| r.on).unwrap_or(p.checked);
                        self.draw_check_with(right, on, self.color(&p.color), Some(&p.form));
                    }
                    Kind::SwitchListTile => {
                        let on = self.rt(n.id).and_then(|r| r.on).unwrap_or(p.checked);
                        let r = Rect::from_center_size(right - vec2(4.0 * s, 0.0), vec2(46.0 * s, 28.0 * s));
                        self.draw_switch_with(r, on, self.color(&p.color), Some(&p.form));
                    }
                    _ => {
                        painter.text(right, Align2::CENTER_CENTER, icon_glyph(&p.icon), crate::icon_picker::font(&p.icon, 18.0 * s), sub_col);
                    }
                }
            }
            Kind::Slider => {
                let v = self.rt(n.id).and_then(|r| r.num).unwrap_or(p.value);
                let t = ((v - p.min) / (p.max - p.min).max(0.0001)).clamp(0.0, 1.0);
                // Measured in the original's builder (calendar-0.png): the track starts 24 dp in
                // from each side, 4 dp tall after the thumb and 6 dp before it, thumb 20 dp across.
                let y = rect.center().y;
                let inset = (24.0 * s).min(rect.width() / 2.0);
                let l = rect.left() + inset;
                let r = rect.right() - inset;
                let col = self.color(&p.color);
                let inactive = if p.form.inactive_color == ColorRef::None { col.gamma_multiply(0.3) } else { self.color(&p.form.inactive_color) };
                let x = l + (r - l) * t;
                let round = |h: f32| CornerRadius::same((h / 2.0) as u8);
                painter.rect_filled(Rect::from_min_max(pos2(x, y - 2.0 * s), pos2(r, y + 2.0 * s)), round(4.0 * s), inactive);
                painter.rect_filled(Rect::from_min_max(pos2(l, y - 3.0 * s), pos2(x, y + 3.0 * s)), round(6.0 * s), col);
                painter.circle_filled(pos2(x, y), 10.0 * s, col);
            }
            Kind::RadioButton => {
                use crate::widget_specs as ws;
                let k = Kind::RadioButton;
                let sel = self.rt(n.id).and_then(|r| r.sel).or_else(|| p.options.iter().position(|o| !p.form.initial_option.is_empty() && *o == p.form.initial_option));
                let selected = self.sc(p, k, "selected_color");
                let unselected = self.sc(p, k, "unselected_color");
                let oh = ws::num(p, k, "height").max(16.0) * s;
                let gap = ws::opt(p, k, "spacing").unwrap_or(0.0) * s;
                let horizontal = ws::text(p, k, "axis") == "Horizontal";
                let right = ws::text(p, k, "position") == "Right";
                let dim = if ws::on(p, k, "disable") { 0.45 } else { 1.0 };
                // Option labels in the primary text colour (Props.color is the legacy active colour).
                let base = (FontId::proportional(if p.font_size > 0.0 { p.font_size } else { 14.0 } * s), self.tc("Primary Text"));
                // Alignment: where the options sit across the widget (each row when vertical, the
                // whole line when horizontal); Option Width fixes each option's width.
                let shift = match ws::text(p, k, "align").as_str() { "Center" => 0.5, "End" => 1.0, _ => 0.0 };
                // The others in Secondary Text, as the original's canvas shows a new one (WidgetsTest).
                let other = (base.0.clone(), self.tc("Secondary Text"));
                let looks: Vec<(FontId, Color32)> = p.options.iter().enumerate().map(|(i, _)| if sel == Some(i) { self.spec_text_look(p, k, "selected", ws::on(p, k, "selected.custom"), 14.0, base.1) } else if sel.is_some() { other.clone() } else { base.clone() }).collect();
                let widths: Vec<f32> = p.options.iter().zip(&looks).map(|(o, (font, _))| ws::opt(p, k, "width").map(|w| w * s).unwrap_or_else(|| self.galley(o, font.clone(), Color32::WHITE, f32::INFINITY).size().x + 36.0 * s)).collect();
                let line = widths.iter().sum::<f32>() + gap * (widths.len() as f32 - 1.0).max(0.0);
                let mut x = rect.left() + if horizontal { ((rect.width() - line) * shift).max(0.0) } else { 0.0 };
                let mut y = rect.top();
                for (i, o) in p.options.iter().enumerate() {
                    let on = sel == Some(i);
                    let (font, tcol) = looks[i].clone();
                    let w = widths[i];
                    let fixed = shift > 0.0 || p.spec.contains_key("width");
                    let row = if horizontal { Rect::from_min_size(pos2(x, rect.top()), vec2(w, oh)) }
                        else if fixed { Rect::from_min_size(pos2(rect.left() + ((rect.width() - w) * shift).max(0.0), y), vec2(w.min(rect.width()), oh)) }
                        else { Rect::from_min_size(pos2(rect.left(), y), vec2(rect.width(), oh)) };
                    let c = if right { pos2(row.right() - 11.0 * s, row.center().y) } else { pos2(row.left() + 11.0 * s, row.center().y) };
                    let col = if on { selected } else { unselected };
                    painter.circle_stroke(c, 9.0 * s, Stroke::new(2.0 * s, col.gamma_multiply(dim)));
                    if on { painter.circle_filled(c, 5.0 * s, col.gamma_multiply(dim)); }
                    let tx = if right { row.left() } else { row.left() + 30.0 * s };
                    painter.text(pos2(tx, row.center().y), Align2::LEFT_CENTER, o, font, tcol.gamma_multiply(dim));
                    x += w + gap;
                    y += oh + gap;
                }
            }
            Kind::ChoiceChips => {
                let sel = self.rt(n.id).and_then(|r| r.sel);
                let sizes: Vec<Vec2> = p.options.iter().map(|o| self.chip_size(o)).collect();
                let rects = flow_rects(&sizes, rect, p.spacing * s, p.chips.row_spacing.unwrap_or(p.spacing) * s);
                let initial = p.chips.initial_option.trim();
                for (i, (o, r)) in p.options.iter().zip(rects).enumerate() {
                    let on = sel == Some(i) || (sel.is_none() && !initial.is_empty() && o == initial);
                    let look = if on { &p.chips.selected } else { &p.chips.unselected };
                    let cr = CornerRadius::same((look.radius * s).clamp(0.0, 255.0) as u8);
                    let fill = if on { self.color(&p.fill) } else if look.color == ColorRef::None { self.tc("Secondary Background") } else { self.color(&look.color) };
                    painter.rect_filled(r, cr, fill);
                    if look.border_color != ColorRef::None {
                        painter.rect_stroke(r, cr, Stroke::new(look.border_width.unwrap_or(1.0) * s, self.color(&look.border_color)), StrokeKind::Inside);
                    }
                    let tc = if on { Color32::WHITE } else { self.color(&p.color) };
                    painter.text(r.center(), Align2::CENTER_CENTER, o, FontId::proportional(13.0 * s), tc);
                }
            }
            Kind::RatingBar => {
                let v = self.rt(n.id).and_then(|r| r.num).unwrap_or(p.value);
                // Its icon, rated in its colour, the rest in Accent 1 (the capture's light primary).
                let step = p.icon_size * s;
                let icon = if p.icon.is_empty() { "star_rounded" } else { p.icon.as_str() };
                for i in 0..(p.max.max(1.0) as usize) {
                    let c = pos2(rect.left() + step * (i as f32 + 0.5), rect.center().y);
                    let on = (i as f32) < v;
                    painter.text(c, Align2::CENTER_CENTER, icon_glyph(icon), crate::icon_picker::font(icon, p.icon_size * s), if on { self.color(&p.color) } else { self.tc("Accent 1") });
                }
            }
            Kind::CountController => {
                let v = self.rt(n.id).and_then(|r| r.num).unwrap_or(p.value);
                painter.rect_filled(rect, radius, self.color(&p.fill));
                painter.rect_stroke(rect, radius, Stroke::new(p.border_width * s, self.color(&p.border_color)), StrokeKind::Inside);
                let sub = self.tc("Secondary Text");
                painter.text(pos2(rect.left() + 25.0 * s, rect.center().y), Align2::CENTER_CENTER, "−", FontId::proportional(20.0 * s), sub);
                painter.text(pos2(rect.right() - 25.0 * s, rect.center().y), Align2::CENTER_CENTER, "+", FontId::proportional(20.0 * s), self.color(&p.color));
                painter.text(rect.center(), Align2::CENTER_CENTER, format!("{}", v as i64), FontId::new(16.0 * s, bold_family()), self.tc("Primary Text"));
            }
            Kind::PinCode => {
                // Shape, field size, radius, border width, active / inactive / selected colours,
                // background, hint and obscuring characters (right/strips/pincode).
                use crate::widget_specs as ws;
                let k = Kind::PinCode;
                let typed = self.rt(n.id).map(|r| r.text.clone()).unwrap_or_default();
                let count = p.columns.max(1) as usize;
                let (fw, fh) = (ws::num(p, k, "field_w").max(8.0) * s, ws::num(p, k, "field_h").max(8.0) * s);
                let bw = ws::num(p, k, "border_w").max(0.0) * s;
                let radius = CornerRadius::same((ws::num(p, k, "radius") * s).clamp(0.0, 255.0) as u8);
                let shape = ws::text(p, k, "shape");
                let align = ws::text(p, k, "align");
                let total = count as f32 * fw;
                let free = (rect.width() - total).max(0.0);
                let (start, gap) = match align.as_str() {
                    "Start" => (0.0, 10.0 * s),
                    "End" => (free - 10.0 * s * (count as f32 - 1.0), 10.0 * s),
                    "Center" => ((free - 10.0 * s * (count as f32 - 1.0)) / 2.0, 10.0 * s),
                    "Space Between" => (0.0, if count > 1 { free / (count as f32 - 1.0) } else { 0.0 }),
                    "Space Around" => (free / count as f32 / 2.0, free / count as f32),
                    _ => (free / (count as f32 + 1.0), free / (count as f32 + 1.0)),
                };
                let background = ws::color(p, k, "background");
                let font_px = if p.font_size > 0.0 { p.font_size } else { 20.0 } * s;
                let text_col = if p.color == ColorRef::None { self.tc("Primary Text") } else { self.color(&p.color) };
                for i in 0..count {
                    let r = Rect::from_min_size(pos2(rect.left() + start.max(0.0) + i as f32 * (fw + gap), rect.top()), vec2(fw, fh));
                    let ch = typed.chars().nth(i);
                    // In the editor no field is focused (WidgetsTest capture: six plain boxes).
                    let focused = i == typed.chars().count() && self.preview;
                    let col = if focused { self.sc(p, k, "selected") } else if ch.is_some() { self.sc(p, k, "active") } else { self.sc(p, k, "inactive") };
                    let fill = if background != ColorRef::None { Some(self.color(&background)) }
                        else if ws::on(p, k, "active_fill") && ch.is_some() { Some(col.gamma_multiply(0.15)) } else { None };
                    match shape.as_str() {
                        "Circle" => {
                            let rr = fw.min(fh) / 2.0;
                            if let Some(f) = fill { painter.circle_filled(r.center(), rr, f); }
                            painter.circle_stroke(r.center(), rr - bw / 2.0, Stroke::new(bw, col));
                        }
                        "Underline" => {
                            if let Some(f) = fill { painter.rect_filled(r, CornerRadius::ZERO, f); }
                            painter.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(bw.max(1.0), col));
                        }
                        _ => {
                            if let Some(f) = fill { painter.rect_filled(r, radius, f); }
                            painter.rect_stroke(r, radius, Stroke::new(bw, col), StrokeKind::Inside);
                        }
                    }
                    let shown = match ch {
                        Some(_) if ws::on(p, k, "obscure") => Some(ws::text(p, k, "obscuring")),
                        Some(c) => Some(c.to_string()),
                        None if ws::on(p, k, "hint") => Some(ws::text(p, k, "hint_char")),
                        None => None,
                    };
                    if let Some(t) = shown {
                        let c = if ch.is_some() { text_col } else { self.tc("Secondary Text") };
                        painter.text(r.center(), Align2::CENTER_CENTER, t, FontId::new(font_px, bold_family()), c);
                    }
                    // Show Cursor: the field being typed in blinks a caret (Cursor Color, else the
                    // Selected Color), unless the code is Read Only.
                    if self.preview && focused && ch.is_none() && ws::on(p, k, "cursor") && !ws::on(p, k, "read_only") {
                        painter.ctx().request_repaint_after(std::time::Duration::from_millis(250));
                        if (self.time * 2.0) as i64 % 2 == 0 {
                            let caret = match ws::color(p, k, "cursor_color") { ColorRef::None => self.sc(p, k, "selected"), c => self.color(&c) };
                            painter.line_segment([r.center() - vec2(0.0, font_px * 0.6), r.center() + vec2(0.0, font_px * 0.6)], Stroke::new(2.0 * s, caret));
                        }
                    }
                }
            }
            Kind::Container | Kind::Card | Kind::Tooltip => {
                if let Some(c) = n.children.first() {
                    let mut sz = self.size(c, inner.width(), inner.height());
                    if n.kind == Kind::Container && p.spec.contains_key("fill_child") && align_self(c).is_none() {
                        if p.width_mode != SizeMode::Auto { sz.x = inner.width(); }
                        if p.height_mode != SizeMode::Auto && inner.height().is_finite() { sz.y = inner.height(); }
                    }
                    let free = inner.size() - sz;
                    let (ax, ay) = align_self(c).unwrap_or((p.align.x as f32, p.align.y as f32));
                    let off = vec2(free.x * (ax + 1.0) / 2.0, free.y * (ay + 1.0) / 2.0);
                    let off = if n.kind == Kind::Container || align_self(c).is_some() { off } else { Vec2::ZERO };
                    self.draw(c, Rect::from_min_size(inner.min + off.max(Vec2::ZERO), sz), depth + 1);
                } else if !self.preview && n.kind == Kind::Tooltip {
                    self.draw_hint(n, rect);
                } else if !self.preview && n.kind != Kind::Tooltip && rect.width() > 30.0 && rect.height() > 20.0 && n.props.fill == ColorRef::None {
                    painter.rect_stroke(rect, radius, Stroke::new(1.0, self.tc("Alternate")), StrokeKind::Inside);
                }
            }
            Kind::CustomWidget => {
                // The original's builder: its own sentence, centred in Primary ("Placeholder for " …
                // ". Compile & Preview in the code editor to preview it." in its binary; VocoStar
                // SettingsTicket capture, 2026-11-15).
                painter.rect_filled(rect, 0.0, crate::extra::BUILDER_PLACEHOLDER_BACKGROUND);
                let text = format!("Placeholder for {}. Compile & Preview in the code editor to preview it.", p.custom_name);
                let mut job = egui::text::LayoutJob::simple(text, FontId::new(13.0 * s, bold_family()), crate::extra::BUILDER_PLACEHOLDER_BLUE, (rect.width() - 16.0 * s).max(10.0));
                job.halign = egui::Align::Center;
                let g = painter.layout_job(job);
                painter.with_clip_rect(rect.intersect(painter.clip_rect())).galley(pos2(rect.center().x, rect.center().y - g.size().y / 2.0), g, Color32::WHITE);
            }
            Kind::ComponentRef => {
                if self.with_component(n, |renderer, root| {
                    let sz = renderer.size(root, inner.width(), inner.height());
                    renderer.draw(root, Rect::from_min_size(inner.min, sz), depth + 1);
                }).is_none() {
                    painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, self.tc("Error")), StrokeKind::Inside);
                    painter.text(rect.center(), Align2::CENTER_CENTER, "Missing component", FontId::proportional(12.0 * s), self.tc("Error"));
                }
            }
            Kind::Row | Kind::Flex | Kind::ListView if lays_out_across(n) => self.draw_row(n, inner, depth),
            Kind::Column | Kind::ListView | Kind::Flex => self.draw_column(n, inner, depth),
            Kind::Row => self.draw_row(n, inner, depth),
            Kind::Stack => {
                // Flutter's Stack clips what passes its edges (Clip.hardEdge): VocoStar onboard03's
                // texts 450 dp down its Stack don't show in the original's builder.
                let saved_clip = self.painter.clip_rect();
                self.painter.set_clip_rect(saved_clip.intersect(rect));
                for c in &n.children {
                    let sz = self.size(c, inner.width(), inner.height());
                    let free = inner.size() - sz;
                    // A child's own alignment places it in the Stack; else the Stack's.
                    let (ax, ay) = align_self(c).unwrap_or((p.align.x as f32, p.align.y as f32));
                    let off = vec2(free.x * (ax + 1.0) / 2.0, free.y * (ay + 1.0) / 2.0);
                    self.draw(c, Rect::from_min_size(inner.min + off.max(Vec2::ZERO), sz), depth + 1);
                }
                if n.children.is_empty() && !self.preview { self.draw_hint(n, inner); }
                self.painter.set_clip_rect(saved_clip);
            }
            Kind::GridView => {
                let (cw, ch) = self.grid_cell(n, inner.width());
                let cols = p.columns.max(1) as usize;
                let sp = p.spacing * s;
                for (i, c) in n.children.iter().enumerate() {
                    let x = inner.left() + (i % cols) as f32 * (cw + sp);
                    let y = inner.top() + (i / cols) as f32 * (ch + sp);
                    let cell = Rect::from_min_size(pos2(x, y), vec2(cw, ch));
                    let sz = self.size(c, cw, ch);
                    self.draw(c, Rect::from_min_size(cell.min, sz.min(cell.size())), depth + 1);
                }
                if n.children.is_empty() && !self.preview { self.draw_hint(n, inner); }
            }
            Kind::Wrap => {
                let sizes: Vec<Vec2> = n.children.iter().map(|c| self.size(c, inner.width(), f32::INFINITY)).collect();
                let rects = flow_rects(&sizes, inner, p.spacing * s, p.spacing * s);
                for (c, r) in n.children.iter().zip(rects) {
                    self.draw(c, r, depth + 1);
                }
            }
            // The page in its margin, then the expanding-dots indicator placed by its
            // alignment and padding (PageViewCodeGen 0x463644).
            Kind::PageView => {
                let v = &p.page_view;
                let initial = v.initial_index as usize;
                let active = if self.preview { None } else { p.spec.get("active_page").and_then(|v| v.parse::<usize>().ok()) };
                let idx = self.rt(n.id).and_then(|r| r.sel).or(active).unwrap_or(initial).min(n.children.len().saturating_sub(1));
                let m = v.margin;
                let area = Rect::from_min_max(inner.min + vec2(m[0], m[1]) * s, inner.max - vec2(m[2], m[3]) * s);
                if let Some(c) = n.children.get(idx) {
                    // Flutter gives a page exactly the PageView's size (tight constraints): a page
                    // without a size of its own fills it, so an Expanded child pushes the rest down
                    // (VocoStar onboard00: "Continue" at the bottom, 2026-11-15).
                    let mut page = c.clone();
                    if page.props.width_mode == SizeMode::Auto { page.props.width_mode = SizeMode::Fill; }
                    if page.props.height_mode == SizeMode::Auto { page.props.height_mode = SizeMode::Fill; }
                    let sz = self.size(&page, area.width(), area.height());
                    self.draw(&page, Rect::from_min_size(area.min, sz.min(area.size())), depth + 1);
                } else if !self.preview {
                    painter.rect_stroke(rect, CornerRadius::ZERO, Stroke::new(1.0, self.tc("Alternate")), StrokeKind::Inside);
                }
                if v.show_indicator && !n.children.is_empty() {
                    let count = n.children.len();
                    let (dw, dh, gap) = (v.dot_width * s, v.dot_height * s, v.spacing * s);
                    // ExpandingDotsEffect stretches the active dot; SlideEffect (factor 1 or less) does not.
                    let factor = if v.expansion_factor > 1.0 { v.expansion_factor } else { 1.0 };
                    let (along, across) = if v.vertical { (dh, dw) } else { (dw, dh) };
                    let active_along = along * factor;
                    let total = along * (count - 1) as f32 + active_along + gap * (count - 1) as f32;
                    let size = if v.vertical { vec2(across, total) } else { vec2(total, across) };
                    let pad = v.indicator_padding;
                    let bounds = Rect::from_min_max(rect.min + vec2(pad[0], pad[1]) * s, rect.max - vec2(pad[2], pad[3]) * s);
                    let free = (bounds.size() - size).max(Vec2::ZERO);
                    let origin = bounds.min + vec2(free.x * (v.indicator_x + 1.0) / 2.0, free.y * (v.indicator_y + 1.0) / 2.0);
                    let mut at = 0.0;
                    for i in 0..count {
                        let length = if i == idx { active_along } else { along };
                        let dot = if v.vertical { Rect::from_min_size(origin + vec2(0.0, at), vec2(across, length)) } else { Rect::from_min_size(origin + vec2(at, 0.0), vec2(length, across)) };
                        let corner = CornerRadius::same((v.radius * s).min(dot.height().min(dot.width()) / 2.0) as u8);
                        let colour = self.color(if i == idx { &v.active_color } else { &v.inactive_color });
                        if v.outline {
                            painter.rect_stroke(dot, corner, Stroke::new(1.0 * s, colour), StrokeKind::Inside);
                        } else {
                            painter.rect_filled(dot, corner, colour);
                        }
                        at += length + gap;
                    }
                }
            }
            Kind::TabBar => {
                let t = &p.tab_bar;
                let (tabs, pages) = tab_bar_parts(n);
                let idx = self.tab_index(n);
                let (bar, rects, body) = tab_bar_geometry(n, inner, s);
                let selected = self.text_color(&p.color, &p.style);
                let idle = self.color(&t.unselected_label_color);
                let idle_style = if t.custom_unselected_style { t.unselected_style.as_str() } else { p.style.as_str() };
                let last = rects.len().saturating_sub(1);
                match t.style {
                    TabBarStyle::Indicator => {
                        painter.line_segment([bar.left_bottom(), bar.right_bottom()], Stroke::new(1.0, self.tc("Alternate")));
                        if let Some(r) = rects.get(idx) {
                            let weight = if t.indicator_weight > 0.0 { t.indicator_weight } else { 2.0 } * s;
                            painter.line_segment([pos2(r.left(), r.bottom() - weight / 2.0), pos2(r.right(), r.bottom() - weight / 2.0)], Stroke::new(weight, self.color(&t.indicator_color)));
                        }
                    }
                    TabBarStyle::Button | TabBarStyle::ToggleButton => {
                        let toggle = t.style == TabBarStyle::ToggleButton;
                        let radius = (t.border_radius * s).clamp(0.0, 255.0) as u8;
                        for (i, r) in rects.iter().enumerate() {
                            let on = i == idx;
                            let m = t.button_margin;
                            let r = if toggle { *r } else { Rect::from_min_max(r.min + vec2(m[0], m[1]) * s, r.max - vec2(m[2], m[3]) * s) };
                            let corners = if !toggle {
                                CornerRadius::same(radius)
                            } else {
                                CornerRadius { nw: if i == 0 { radius } else { 0 }, sw: if i == 0 { radius } else { 0 }, ne: if i == last { radius } else { 0 }, se: if i == last { radius } else { 0 } }
                            };
                            painter.rect_filled(r, corners, self.color(if on { &t.fill_color } else { &t.idle_fill_color }));
                            if t.border_width > 0.0 {
                                painter.rect_stroke(r, corners, Stroke::new(t.border_width * s, self.color(if on { &t.border_color } else { &t.idle_border_color })), StrokeKind::Inside);
                            }
                        }
                    }
                }
                for (i, (tab, r)) in tabs.iter().zip(&rects).enumerate() {
                    let on = i == idx;
                    let col = if on { selected } else { idle };
                    let (font, _) = self.font(if on { p.style.as_str() } else { idle_style }, 0.0, false);
                    let label = self.galley(&self.resolve(&tab.props.text), font, col, f32::INFINITY);
                    if tab.props.icon.is_empty() {
                        painter.galley(r.center() - label.size() / 2.0, label, col);
                        continue;
                    }
                    let icon_col = if tab.props.color == ColorRef::None { col } else { self.color(&tab.props.color) };
                    let icon_size = tab.props.icon_size * s;
                    if tab.props.icon_inline {
                        let total = icon_size + 8.0 * s + label.size().x;
                        let x = r.center().x - total / 2.0;
                        painter.text(pos2(x + icon_size / 2.0, r.center().y), Align2::CENTER_CENTER, icon_glyph(&tab.props.icon), crate::nav_icons::font(icon_size), icon_col);
                        painter.galley(pos2(x + icon_size + 8.0 * s, r.center().y - label.size().y / 2.0), label, col);
                    } else {
                        // Flutter's Tab puts 10 below the icon by default.
                        let gap = if tab.props.padding == [0.0; 4] { 10.0 } else { tab.props.padding[3] } * s;
                        let total = icon_size + gap + label.size().y;
                        let y = r.center().y - total / 2.0;
                        painter.text(pos2(r.center().x, y + icon_size / 2.0), Align2::CENTER_CENTER, icon_glyph(&tab.props.icon), crate::nav_icons::font(icon_size), icon_col);
                        painter.galley(pos2(r.center().x - label.size().x / 2.0, y + icon_size + gap), label, col);
                    }
                }
                if let Some(c) = pages.get(idx).and_then(|page| page.children.first()) {
                    let sz = self.size(c, body.width(), body.height());
                    self.draw(c, Rect::from_min_size(body.min, sz), depth + 1);
                }
            }
            Kind::Expandable => {
                // Background Color, Header Alignment and the icons from the property sheet (right/strips/expandable).
                use crate::widget_specs as ws;
                let k = Kind::Expandable;
                // An imported header: its text as written (style, colour, padding), the expand icon
                // in a 40 dp square at the end (ExpandableIcon: 24 with 8 around), no background
                // unless set.
                if let Some((galley, hh)) = self.expandable_header(n, inner.width()) {
                    let head = Rect::from_min_size(inner.min, vec2(inner.width(), hh));
                    if let c @ (ColorRef::Theme(_) | ColorRef::Custom(_)) = ws::color(p, k, "background") { painter.rect_filled(head, CornerRadius::ZERO, self.color(&c)); }
                    let hp = expandable_header_padding(n);
                    painter.galley_with_override_text_color(pos2(head.left() + hp[0] * s, head.center().y - galley.size().y / 2.0), galley, self.color(&p.color));
                    let open = self.expanded(n);
                    if ws::on(p, k, "has_icon") {
                        let isz = ws::opt(p, k, "icon_size").unwrap_or(24.0) * s;
                        let icon = ws::text(p, k, if open { "expanded_icon" } else { "collapsed_icon" });
                        let col = match ws::color(p, k, "icon_color") { ColorRef::None => self.tc("Secondary Text"), c => self.color(&c) };
                        painter.text(head.right_center() - vec2(20.0 * s, 0.0), Align2::CENTER_CENTER, icon_glyph(&icon), crate::icon_picker::font(&icon, isz), col);
                    }
                    if open {
                        let mut y = head.bottom();
                        for c in &n.children {
                            let sz = self.size(c, inner.width(), f32::INFINITY);
                            self.draw(c, Rect::from_min_size(pos2(inner.left(), y), sz), depth + 1);
                            y += sz.y;
                        }
                    }
                    return;
                }
                let head = Rect::from_min_size(inner.min, vec2(inner.width(), 48.0 * s));
                let bg = match ws::color(p, k, "background") { ColorRef::None => self.tc("Secondary Background"), c => self.color(&c) };
                painter.rect_filled(head, CornerRadius::same((8.0 * s) as u8), bg);
                let open = self.expanded(n);
                let has_icon = ws::on(p, k, "has_icon");
                let isz = ws::opt(p, k, "icon_size").unwrap_or(24.0) * s;
                let room = if has_icon { isz + 16.0 * s } else { 0.0 };
                let font = FontId::new(15.0 * s, bold_family());
                let title = self.resolve(&p.text);
                let tw = painter.layout_no_wrap(title.clone(), font.clone(), Color32::WHITE).size().x;
                let x = match ws::text(p, k, "header_align").as_str() {
                    "Start" => head.left() + 12.0 * s,
                    "End" => head.right() - room - 12.0 * s - tw,
                    _ => head.center().x - room / 2.0 - tw / 2.0,
                };
                painter.text(pos2(x, head.center().y), Align2::LEFT_CENTER, title, font, self.tc("Primary Text"));
                if has_icon {
                    let icon = ws::text(p, k, if open { "expanded_icon" } else { "collapsed_icon" });
                    let col = match ws::color(p, k, "icon_color") { ColorRef::None => self.tc("Secondary Text"), c => self.color(&c) };
                    painter.text(head.right_center() - vec2(8.0 * s + isz / 2.0, 0.0), Align2::CENTER_CENTER, icon_glyph(&icon), crate::icon_picker::font(&icon, isz), col);
                }
                if open {
                    let mut y = head.bottom() + 6.0 * s;
                    for c in &n.children {
                        let sz = self.size(c, inner.width(), f32::INFINITY);
                        self.draw(c, Rect::from_min_size(pos2(inner.left(), y), sz), depth + 1);
                        y += sz.y + 6.0 * s;
                    }
                }
            }
            Kind::Spacer => {}
            _ => crate::extra::draw(self, n, rect, inner, depth),
        }

        if dim {
            painter.rect_filled(rect, radius, Color32::from_rgba_unmultiplied(128, 128, 128, 90));
        }
    }

    /// The tab a TabBar shows: the one tapped in the preview (or its "Initial Tab
    /// Index"), the "Active Tab" in the editor.
    pub(crate) fn tab_index(&self, n: &Node) -> usize {
        let count = tab_bar_parts(n).0.len().max(1);
        let t = &n.props.tab_bar;
        let idx = if self.preview { self.rt(n.id).and_then(|r| r.sel).unwrap_or(t.initial_index as usize) } else { t.active };
        idx.min(count - 1)
    }

    pub(crate) fn text_color(&self, c: &ColorRef, style: &str) -> Color32 {
        match c {
            ColorRef::None => self.tc(Theme::style_default_color(style)),
            other => self.color(other),
        }
    }

    /// The message of a field that failed Validate Form, until it's typed in.
    pub(crate) fn field_error(&self, id: u64) -> Option<String> {
        self.rt.constants.get(&format!("error.{id}")).cloned()
    }

    fn draw_input_box(&self, n: &Node, rect: Rect, text: &str, is_hint: bool) {
        let s = self.s;
        let p = &n.props;
        let r = CornerRadius::same((p.radius * s) as u8);
        let painter = &self.painter;
        // A failed field: the box keeps its height, its border turns to Error and the message
        // sits under it in the Custom Error Style (Body Small in Error until set).
        let error = if n.kind == Kind::TextField { self.field_error(n.id) } else { None };
        let rect = if error.is_some() { Rect::from_min_size(rect.min, vec2(rect.width(), rect.height() - 22.0 * s)) } else { rect };
        painter.rect_filled(rect, r, self.color(&p.fill));
        let border = if error.is_some() { self.tc("Error") } else { self.color(&p.border_color) };
        painter.rect_stroke(rect, r, Stroke::new(p.border_width.max(1.0) * s, border), StrokeKind::Inside);
        if let Some(message) = &error {
            use crate::widget_specs as ws;
            let k = Kind::TextField;
            let style = self.project.theme.style("Body Small");
            let (font, colour) = self.spec_text_look(p, k, "error", ws::on(p, k, "error.custom"), style.size, self.tc("Error"));
            painter.text(pos2(rect.left() + 12.0 * s, rect.bottom() + 4.0 * s), Align2::LEFT_TOP, message, font, colour);
        }
        let mut x = rect.left() + 14.0 * s;
        if n.kind == Kind::TextField && !p.icon.is_empty() && p.icon != "star" {
            painter.text(pos2(x + 6.0 * s, rect.center().y), Align2::CENTER_CENTER, icon_glyph(&p.icon), crate::icon_picker::font(&p.icon, 16.0 * s), self.tc("Secondary Text"));
            x += 24.0 * s;
        }
        if n.kind == Kind::TextField && self.preview {
            return; // the live text box is drawn over this frame
        }
        if n.kind == Kind::TextField {
            // The label in its look (Custom Label Style), the hint under it in its own look
            // (right/strips/textfield: Label Text, Hint Text).
            use crate::widget_specs as ws;
            let k = Kind::TextField;
            let base = self.tc("Secondary Text");
            let (lf, lc) = self.spec_text_look(p, k, "label", ws::on(p, k, "label.custom"), if p.font_size > 0.0 { p.font_size } else { 14.0 }, base);
            if !p.hint.is_empty() && !text.is_empty() {
                let (hf, hc) = self.spec_text_look(p, k, "hint", ws::on(p, k, "hint.custom"), 12.0, base);
                painter.text(pos2(x, rect.center().y - 7.0 * s), Align2::LEFT_CENTER, text, lf, lc);
                painter.text(pos2(x, rect.center().y + 9.0 * s), Align2::LEFT_CENTER, self.resolve(&p.hint), hf, hc);
            } else if text.is_empty() {
                let (hf, hc) = self.spec_text_look(p, k, "hint", ws::on(p, k, "hint.custom"), if p.font_size > 0.0 { p.font_size } else { 14.0 }, base);
                painter.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, self.resolve(&p.hint), hf, hc);
            } else {
                painter.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, text, lf, lc);
            }
            return;
        }
        let col = if is_hint { self.tc("Secondary Text") } else { self.color(&p.color) };
        painter.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, text, FontId::proportional(if p.font_size > 0.0 { p.font_size } else { 14.0 } * s), col);
    }

    /// "Preview in UI Builder" of … Disable Options: the disabled colour in `slot` when it is set.
    fn preview_disabled(&self, p: &Props, slot: usize) -> Option<Color32> {
        let f = &p.form;
        (f.disable_options && f.disable_preview && f.disabled_colors[slot] != ColorRef::None).then(|| self.color(&f.disabled_colors[slot]))
    }

    fn draw_check(&self, c: Pos2, on: bool, col: Color32) { self.draw_check_with(c, on, col, None); }

    /// A check box in the panel's look: Check Border Color, Check Color, Circular Check (right/strips/checkbox).
    fn draw_check_with(&self, c: Pos2, on: bool, col: Color32, form: Option<&crate::model::FormExtras>) {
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

    fn draw_switch(&self, rect: Rect, on: bool, col: Color32) { self.draw_switch_with(rect, on, col, None); }

    /// A switch in the panel's look: Active Color for the thumb when on, Active / Inactive Track
    /// Color, Inactive Thumb Color (right/strips/switch).
    fn draw_switch_with(&self, rect: Rect, on: bool, col: Color32, form: Option<&crate::model::FormExtras>) {
        let s = self.s;
        let cr = CornerRadius::same((rect.height() / 2.0) as u8);
        let pick = |c: Option<&ColorRef>| c.filter(|c| **c != ColorRef::None).map(|c| self.color(c));
        let track = if on { pick(form.map(|f| &f.active_track_color)).unwrap_or(col) } else { pick(form.map(|f| &f.inactive_track_color)).unwrap_or_else(|| self.tc("Alternate")) };
        self.painter.rect_filled(rect, cr, track);
        let thumb = if on { if pick(form.map(|f| &f.active_track_color)).is_some() { col } else { Color32::WHITE } } else { pick(form.map(|f| &f.inactive_thumb_color)).unwrap_or(Color32::WHITE) };
        let kx = if on { rect.right() - rect.height() / 2.0 } else { rect.left() + rect.height() / 2.0 };
        self.painter.circle_filled(pos2(kx, rect.center().y), rect.height() / 2.0 - 3.0 * s, thumb);
    }

    fn main_offsets(&self, ma: MainAxis, free: f32, count: usize) -> (f32, f32) {
        // (start offset, extra gap between children)
        let n = count as f32;
        match ma {
            MainAxis::Start => (0.0, 0.0),
            MainAxis::Center => (free / 2.0, 0.0),
            MainAxis::End => (free, 0.0),
            MainAxis::SpaceBetween => (0.0, if count > 1 { free / (n - 1.0) } else { 0.0 }),
            MainAxis::SpaceAround => (free / n / 2.0, free / n),
            MainAxis::SpaceEvenly => (free / (n + 1.0), free / (n + 1.0)),
        }
    }

    fn draw_column(&mut self, n: &Node, inner: Rect, depth: usize) {
        // An Auto column given more room than its content (Expanded in its parent, or its
        // MainAxisSize.max in a bounded box) shares that room among its Expanded children, as
        // Flutter does (VocoStar onboard03: Continue at the bottom of the lower half).
        let bounded = n.props.height_mode != SizeMode::Auto || n.kind == Kind::ListView || (n.kind == Kind::Column && !main_axis_min(n) && !n.props.scroll.scrollable
            && inner.height().is_finite() && n.children.iter().any(|c| self.flex_of(c) > 0) && {
                let (_, total, _) = self.column_sizes(n, inner.width(), f32::INFINITY);
                inner.height() > total + 0.5
            });
        let h = if bounded { inner.height() } else { f32::INFINITY };
        let (sizes, _, _) = self.column_sizes(n, inner.width(), if h.is_finite() { h } else { f32::INFINITY });
        let kids: Vec<&Node> = n.children.iter().filter(|c| self.is_visible(c)).collect();
        let (edge_lead, edge_trail) = if n.kind == Kind::ListView { (0.0, 0.0) } else { crate::model::list_padding(self.project, n) };
        let total: f32 = sizes.iter().map(|s| s.y).sum::<f32>() + n.props.spacing * self.s * kids.len().saturating_sub(1) as f32 + (edge_lead + edge_trail) * self.s;
        let free = (inner.height() - total).max(0.0);
        let (gap, lead, _, separator) = if n.kind == Kind::ListView { self.list_layout(n, inner.width()) } else { (n.props.spacing * self.s, 0.0, 0.0, None) };
        let (start, extra) = if n.kind == Kind::ListView { (lead, 0.0) } else { let (a, e) = self.main_offsets(n.props.main_axis, free, kids.len()); (a + edge_lead * self.s, e) };
        let last = kids.len().saturating_sub(1);
        let mut y = inner.top() + start;
        // A scrollable taller inside than its box: its own offset, its children clipped to it.
        let scrollable = (n.kind == Kind::ListView || n.props.scroll.scrollable) && h.is_finite();
        let extent = if scrollable { (total - inner.height()).max(0.0) } else { 0.0 };
        let saved_clip = self.painter.clip_rect();
        if extent > 0.0 {
            let state = self.rt.vals.get(&n.id);
            let offset = state.and_then(|v| v.scroll_fraction.map(|f| f * extent)).or_else(|| state.map(|v| v.scroll * self.s)).unwrap_or(0.0).clamp(0.0, extent);
            y -= offset;
            self.painter.set_clip_rect(saved_clip.intersect(inner));
            if let Some(placed) = self.out.iter_mut().rev().find(|p| p.id == n.id) { placed.scroll_extent = extent / self.s; }
        }
        // Flutter's ReorderableListView on desktop and web: default drag handles are a
        // drag_handle icon (24) aligned at the item's end, 8 from the edge.
        let handles = n.kind == Kind::ListView && n.props.list_view.reorderable && n.props.list_view.drag_handle == DragHandle::Default;
        for (i, (c, sz)) in kids.iter().zip(sizes).enumerate() {
            let x = match (align_self(c), n.props.cross_axis) {
                // An Align around the child spans the column and places it.
                (Some((ax, _)), _) => inner.left() + (inner.width() - sz.x).max(0.0) * (ax + 1.0) / 2.0,
                (None, CrossAxis::Start | CrossAxis::Stretch) => inner.left(),
                (None, CrossAxis::Center) => inner.center().x - sz.x / 2.0,
                (None, CrossAxis::End) => inner.right() - sz.x,
            };
            // Expanded around an Align: the child keeps its own height, placed in its share.
            let (top, sz_drawn) = match align_self(c) {
                Some((_, ay)) if h.is_finite() && self.flex_of(c) > 0 => {
                    let natural = self.size(c, inner.width(), sz.y).y.min(sz.y);
                    (y + (sz.y - natural) * (ay + 1.0) / 2.0, vec2(sz.x, natural))
                }
                _ => (y, sz),
            };
            self.draw(c, Rect::from_min_size(pos2(x, top), sz_drawn), depth + 1);
            if let Some(separator) = separator.as_ref().filter(|_| i < last) {
                let width = n.props.list_view.separator_width.map(|w| w * self.s).unwrap_or(inner.width());
                self.draw(separator, Rect::from_min_size(pos2(inner.left(), y + sz.y), vec2(width, gap)), depth + 1);
            }
            if handles {
                let colour = self.color(&ColorRef::theme("Primary Text"));
                self.painter.text(pos2(inner.right() - 20.0 * self.s, y + sz.y / 2.0), Align2::CENTER_CENTER, icon_glyph("drag_handle"), crate::nav_icons::font(24.0 * self.s), colour);
            }
            y += sz.y + gap + extra;
        }
        if extent > 0.0 { self.painter.set_clip_rect(saved_clip); }
        if self.rt.show_overflows && h.is_finite() && n.kind != Kind::ListView && !n.props.scroll.scrollable && total > inner.height() + 0.5 {
            self.overflow_band(inner, total - inner.height(), true);
        }
        if kids.is_empty() && !self.preview && (depth == 0 || !self.draw_hint(n, inner)) {
            self.empty_hint(inner, n.kind.label());
        }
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
        let label_offset = std::hint::black_box(crate::canvas::OVERFLOW_LABEL_OFFSET) as f32 * s;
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

    fn draw_row(&mut self, n: &Node, inner: Rect, depth: usize) {
        let saved_clip = self.painter.clip_rect();
        if n.kind == Kind::ListView { self.painter.set_clip_rect(saved_clip.intersect(inner)); }
        let (sizes, total, _) = self.row_sizes(n, inner.width(), inner.height());
        let kids: Vec<&Node> = n.children.iter().filter(|c| self.is_visible(c)).collect();
        let free = (inner.width() - total).max(0.0);
        let (start, extra) = self.main_offsets(n.props.main_axis, free, kids.len());
        let mut x = inner.left() + start + crate::model::list_padding(self.project, n).0 * self.s;
        for (c, mut sz) in kids.iter().zip(sizes) {
            if n.props.cross_axis == CrossAxis::Stretch {
                sz.y = inner.height();
            }
            let y = match (align_self(c), n.props.cross_axis) {
                (Some((_, ay)), _) => inner.top() + (inner.height() - sz.y).max(0.0) * (ay + 1.0) / 2.0,
                (None, CrossAxis::Start | CrossAxis::Stretch) => inner.top(),
                (None, CrossAxis::Center) => inner.center().y - sz.y / 2.0,
                (None, CrossAxis::End) => inner.bottom() - sz.y,
            };
            // Expanded around an Align: the child keeps its own width, placed in its share
            // (VocoStar ButtonSettings: the chevron at 0.9 across the row's rest).
            let (left, drawn) = match align_self(c) {
                Some((ax, _)) if self.flex_of(c) > 0 && !c.props.flexible => {
                    let natural = self.size(c, sz.x, inner.height()).x.min(sz.x);
                    (x + (sz.x - natural) * (ax + 1.0) / 2.0, vec2(natural, sz.y))
                }
                _ => (x, sz),
            };
            self.draw(c, Rect::from_min_size(pos2(left, y), drawn), depth + 1);
            x += sz.x + n.props.spacing * self.s + extra;
        }
        // A horizontal list scrolls: what doesn't fit is cut at its edge, without an overflow band.
        if n.kind == Kind::ListView { self.painter.set_clip_rect(saved_clip); }
        if n.kind != Kind::ListView && self.rt.show_overflows && !n.props.scroll.scrollable && total > inner.width() + 0.5 {
            self.overflow_band(inner, total - inner.width(), false);
        }
        if kids.is_empty() && !self.preview && !self.draw_hint(n, inner) {
            self.empty_hint(inner, "Row");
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
                } else { vec2(tw("Example") + tw(label) + (18.0 + 28.0) * s, 33.0 * s) }
            }
            Hint::Corners => vec2(wf, 17.0 * s),
            Hint::Grid => vec2(wf, (129.0 * 2.0 + 12.0) * s),
            Hint::Lines(_, _, _) if n.kind == Kind::AspectRatio => vec2(wf, wf / n.props.aspect.max(0.1)),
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
                    let icon = if full { 24.0 } else { 16.0 } * s;
                    let cx = r.center().x;
                    p.text(pos2(cx, r.top() + 8.0 * s), Align2::CENTER_TOP, "Example", font.clone(), grey);
                    let iy = r.top() + if full { 42.0 } else { 37.0 } * s;
                    p.text(pos2(cx, iy), Align2::CENTER_CENTER, icon_glyph(arrow), crate::nav_icons::font(icon), grey);
                    p.text(pos2(cx, r.top() + if full { 62.0 } else { 52.0 } * s), Align2::CENTER_TOP, label, font, grey);
                } else {
                    let y = r.top() + 8.0 * s;
                    let first = p.text(pos2(r.left() + 9.0 * s, y), Align2::LEFT_TOP, "Example", font.clone(), grey);
                    let ax = first.right() + 6.0 * s;
                    p.text(pos2(ax + 8.0 * s, first.center().y + 1.0 * s), Align2::CENTER_CENTER, icon_glyph(arrow), crate::nav_icons::font(16.0 * s), grey);
                    p.text(pos2(ax + 22.0 * s, y), Align2::LEFT_TOP, label, font, grey);
                }
            }
            Hint::Corners => {
                p.text(pos2(r.left() + 19.0 * s, r.top()), Align2::LEFT_TOP, "Top Start", font.clone(), grey);
                p.text(pos2(r.right() - 18.0 * s, r.top()), Align2::RIGHT_TOP, "Bottom End", font, grey);
            }
            Hint::Grid => {
                let (cw, ch) = (r.width() / 3.0, 129.0 * s);
                let cells = [["GridView", "→", "GridView"], ["→", "GridView", "→"]];
                for (row, labels) in cells.iter().enumerate() {
                    for (col, t) in labels.iter().enumerate() {
                        let c = pos2(r.left() + cw * (col as f32 + 0.5), r.top() + ch / 2.0 + row as f32 * (ch + 12.0 * s));
                        if *t == "→" { p.text(c, Align2::CENTER_CENTER, icon_glyph("arrow_forward"), crate::nav_icons::font(24.0 * s), grey); }
                        else { p.text(c, Align2::CENTER_CENTER, *t, font.clone(), grey); }
                    }
                }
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

fn flow_size(sizes: &[Vec2], w: f32, sx: f32, sy: f32) -> Vec2 {
    let mut x: f32 = 0.0;
    let mut y: f32 = 0.0;
    let mut line_h: f32 = 0.0;
    let mut maxw: f32 = 0.0;
    for s in sizes {
        if x > 0.0 && x + s.x > w {
            y += line_h + sy;
            x = 0.0;
            line_h = 0.0;
        }
        x += s.x + sx;
        maxw = maxw.max(x - sx);
        line_h = line_h.max(s.y);
    }
    vec2(maxw, y + line_h)
}

fn flow_rects(sizes: &[Vec2], area: Rect, sx: f32, sy: f32) -> Vec<Rect> {
    let mut out = vec![];
    let mut x: f32 = 0.0;
    let mut y: f32 = 0.0;
    let mut line_h: f32 = 0.0;
    for s in sizes {
        if x > 0.0 && x + s.x > area.width() {
            y += line_h + sy;
            x = 0.0;
            line_h = 0.0;
        }
        out.push(Rect::from_min_size(area.min + vec2(x, y), *s));
        x += s.x + sx;
        line_h = line_h.max(s.y);
    }
    out
}

/// Which rect a chip of a ChoiceChips occupies (used by the preview for taps).
pub fn chip_rects(r: &Renderer, n: &Node, rect: Rect) -> Vec<Rect> {
    let sizes: Vec<Vec2> = n.props.options.iter().map(|o| r.chip_size(o)).collect();
    flow_rects(&sizes, rect, n.props.spacing * r.s, n.props.spacing * r.s)
}

#[cfg(test)]
mod component_parameter_tests {
    use super::*;
    use crate::bindings::{Binding, Source};

    #[test]
    fn defaults_instances_and_nested_arguments_drive_paint_and_layout_without_scope_leaks() {
        let fixture=crate::audit::component_parameters_fixture();
        let project:Project=serde_json::from_str(&serde_json::to_string(&fixture).unwrap()).unwrap();
        let mut runtime=Runtime::from_project(&project);
        runtime.constants.insert("parameter.title".into(),"Page argument".into());
        let mut parameter=Binding::new(Source::ComponentParameter,"title");
        parameter.page=Some(project.components[0].id);
        assert_eq!(crate::variable_sources::evaluate(&parameter,Some(&project),&runtime,vec2(600.0,800.0),false).as_deref(),Some("Default component"));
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
            let text:Vec<_>=output.shapes.iter().filter_map(|shape|match &shape.shape {
                egui::Shape::Text(text)=>Some(text.galley.job.text.as_str()),_=>None,
            }).collect();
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
        assert!(expression.contains("ffListItem(<int>[12, 24, 48], 1)"),"{expression}");
        let page=crate::codegen::page_file(&project,&project.pages[0]).text;
        assert!(page.contains("ParameterCardWidget(title: 'First component', cardWidth: 140.0)"),"{page}");
        assert!(page.contains("FFAppState().caption"));
        let nested=crate::codegen::component_file(&project,&project.components[1]).text;
        assert!(nested.contains("widget.title"));
        assert!(nested.contains("import '/components/parameter_card_widget.dart';"));
        assert!(!nested.contains("import '/components/nested_parameter_card_widget.dart';"));
    }
}
