//! Image and CircleImage in the widget registry (PLAN_MIGRATION.md, phase 4, family 2): a picture from the network,
//! an asset of the project or a variable. Image is clipped to its corners (ClipRRect), with Blur Hash (OctoImage) or
//! the device cache (CachedNetworkImage), and may open full screen (Make Expandable) or fly between pages (Hero);
//! CircleImage is a circle of one diameter (a Container clipped to a circle).
//!
//! The export is kept as it was (PLAN_MIGRATION.md, bugs): Mem Width / Height from a variable aren't written, nor
//! CircleImage's Cached and Make Expandable.

use super::container::BORDER_RADIUS;
use super::panel::{Editor, PanelCtx, Row};
use super::{from, set_width_value, width_value, PropSpec, PropType, WidgetSpec};
use crate::app::{MUTED, RED};
use crate::codegen::{dart_str, esc, Gen};
use crate::dart::Call;
use crate::model::{Align9, ImageFit, Kind, Node, Project, WidgetProps, SizeMode, VarType};
use egui::{pos2, vec2, Id, Rect, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Image,
    label: "Image",
    new: new_image_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    // Its panel's Image Type, Image Format, Cache Fade Duration, BlurHash, Image Alignment, Hero Tag and Set Dark Mode.
    // The template's network address (`network_url`) and Set Dark Mode's picture (`dark_path`), kept by the import.
    stored: &["image_seed", "spec.image_type", "spec.image_format", "spec.cache_fade", "spec.blur_hash_string", "spec.image_align", "spec.hero_tag", "spec.dark_mode",
        "spec.network_url", "spec.dark_path"],
    description: "A picture from the network, an asset of the project or a variable, clipped to its corners; its size is the common width / height.",
    props: &PROPS,
    rules: image_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e968}'),
    value: None,
    triggers: super::TAPS,
    advanced: super::image::ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::image::unwritten,
};

fn new_image_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // The original drops a 200 x 200 photo from picsum.photos (its new-image template
    // "https://picsum.photos/seed/${_random.nextInt(1000)}/600"; WidgetsTest captures).
    p.width_mode = SizeMode::Fixed;
    p.width = 200.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 200.0;
    *p.radius_mut() = 8.0;
    *p.image_path_mut() = default_photo();
}

pub static CIRCLE: WidgetSpec = WidgetSpec {
    kind: Kind::CircleImage,
    label: "CircleImage",
    new: new_circle_image_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(circle_code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    // Its panel's Image Type, Image Format, Cache Fade Duration, Hero Tag and Set Dark Mode.
    stored: &["image_seed", "spec.image_type", "spec.image_format", "spec.cache_fade", "spec.hero_tag", "spec.dark_mode", "spec.network_url", "spec.dark_path"],
    description: "A picture in a circle of one diameter, from the network, an asset of the project or a variable.",
    props: &CIRCLE_PROPS,
    rules: circle_rules,
    panel: &CIRCLE_PANEL,
    sections: &[],
    build: Some(build_circle),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e965}'),
    value: None,
    triggers: super::TAPS,
    advanced: super::image::ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::image::unwritten,
};

fn new_circle_image_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    p.width = 200.0;
    p.height = 200.0;
    p.width_mode = SizeMode::Fixed;
    p.height_mode = SizeMode::Fixed;
    *p.image_path_mut() = default_photo();
}

/// BoxFit's values, in the panel's order.
const FITS: &[&str] = &["fill", "contain", "cover", "fitWidth", "fitHeight", "none", "scaleDown"];
const FIT_VALUES: [ImageFit; 7] = [ImageFit::Fill, ImageFit::Contain, ImageFit::Cover, ImageFit::FitWidth, ImageFit::FitHeight, ImageFit::None, ImageFit::ScaleDown];
/// Alignment's constants, row by row (y = -1, 0, 1), each from left to right (x = -1, 0, 1).
const ALIGNMENTS: &[&str] = &["topLeft", "topCenter", "topRight", "centerLeft", "center", "centerRight", "bottomLeft", "bottomCenter", "bottomRight"];
const CACHED_HELP: &str = "Keep network images in the device cache (cached_network_image).";
const ERROR_ICON: &str = "(context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined))";

/// Mem Width / Mem Height (spec "mem_w" / "mem_h", as the panel's box writes them): a number, null when unset or
/// unreadable.
fn mem_value(p: &WidgetProps, key: &str) -> Value {
    match p.spec.get(key).and_then(|s| s.parse::<f32>().ok()) {
        Some(v) if v.is_finite() && v.fract() == 0.0 => json!(v as i64),
        Some(v) => json!(v),
        None => Value::Null,
    }
}

fn set_mem(p: &mut WidgetProps, name: &str, key: &str, v: Value) -> Result<(), String> {
    match from::<Option<f32>>(name, v)? {
        Some(v) => { p.spec.insert(key.into(), v.to_string()); }
        None => { p.spec.remove(key); }
    }
    Ok(())
}

/// Whether an image shows a Blur Hash placeholder (Use Blur Hash on or set from a variable).
pub fn uses_blur(p: &WidgetProps) -> bool {
    p.spec.get("blur_hash").is_some_and(|v| v == "true") || p.bindings.contains_key("use_blur_hash")
}

/// Whether any image uses Blur Hash (the export then depends on octo_image and flutter_blurhash).
pub fn uses_blur_hash(project: &Project) -> bool {
    fn walk(n: &Node) -> bool { (n.kind == Kind::Image && uses_blur(&n.props)) || n.children.iter().any(walk) }
    project.roots().into_iter().any(walk)
}

/// Whether any image keeps network pictures in the cache (the export then depends on cached_network_image).
pub fn uses_cached_images(project: &Project) -> bool {
    fn walk(n: &Node) -> bool {
        (matches!(n.kind, Kind::Image | Kind::CircleImage) && cached_widget(&n.props))
            // A MediaDisplay's Cached picture (crate::widgets::video_player::media_code).
            || crate::widgets::video_player::media_cached(n)
            // A Static Map with Cached on (crate::widgets::static_map).
            || (n.kind == Kind::StaticMap && crate::widget_specs::on(&n.props, n.kind, "cached"))
            // A Container's Cached network background (crate::widgets::container::background_code).
            || (n.kind == Kind::Container && crate::widgets::container::background_cached(&n.props))
            || n.children.iter().any(walk)
    }
    project.roots().into_iter().any(walk)
}

const PATH: PropSpec = PropSpec { name: "path", label: "Path", ty: PropType::Text, optional: false,
    help: "the picture: an http(s) URL, or an image asset of the project (\"Asset Image\"); empty for a sample photo", binding: Some("image_path"), fields: &["image_path"],
    get: |p| json!(p.image_path()), set: |p, v| { *p.image_path_mut() = from("path", v)?; Ok(()) }, ff: None, dart: None };

const FIT: PropSpec = PropSpec { name: "fit", label: "Box Fit", ty: PropType::Choice(FITS), optional: false, help: "how the picture fills its box (BoxFit)", binding: None, fields: &["image_fit"],
    get: |p| json!(p.image_fit().dart()),
    set: |p, v| {
        let s: String = from("fit", v)?;
        *p.image_fit_mut() = FIT_VALUES.into_iter().find(|f| f.dart() == s).ok_or_else(|| format!("\"fit\" is one of {}", FITS.join(", ")))?;
        Ok(())
    }, ff: None, dart: None };

// Flutter's cacheWidth / cacheHeight (memCacheWidth / memCacheHeight under Blur Hash).
const CACHE_WIDTH: PropSpec = PropSpec { name: "cacheWidth", label: "Mem Width", ty: PropType::Integer, optional: true,
    help: "the width the picture is decoded at (Image's cacheWidth, rounded); null for its own", binding: Some("mem_width"), fields: &["spec.mem_w"],
    get: |p| mem_value(p, "mem_w"), set: |p, v| set_mem(p, "cacheWidth", "mem_w", v), ff: None, dart: None };

const CACHE_HEIGHT: PropSpec = PropSpec { name: "cacheHeight", label: "Mem Height", ty: PropType::Integer, optional: true,
    help: "the height the picture is decoded at (Image's cacheHeight, rounded); null for its own", binding: Some("mem_height"), fields: &["spec.mem_h"],
    get: |p| mem_value(p, "mem_h"), set: |p, v| set_mem(p, "cacheHeight", "mem_h", v), ff: None, dart: None };

const CACHED: PropSpec = PropSpec { name: "cached", label: "Cached", ty: PropType::Bool, optional: false, help: "a network picture kept in the device cache (CachedNetworkImage)", binding: None, fields: &["form.cached"],
    get: |p| json!(p.form().cached), set: |p, v| { p.form_mut().cached = from("cached", v)?; Ok(()) }, ff: None, dart: None };

// Not `errorBuilder`: a switch, the builder being the broken-image icon.
const SHOW_ERROR_IMAGE: PropSpec = PropSpec { name: "showErrorImage", label: "Show Error Image on Failure", ty: PropType::Bool, optional: false,
    help: "a broken-image icon when the picture can't load (errorBuilder)", binding: Some("error_image"), fields: &["form.error_image"],
    get: |p| json!(p.form().error_image), set: |p, v| { p.form_mut().error_image = from("showErrorImage", v)?; Ok(()) }, ff: None, dart: None };

const EXPANDABLE: PropSpec = PropSpec { name: "expandable", label: "Make Expandable", ty: PropType::Bool, optional: false,
    help: "a tap opens the picture full screen, zoomable (InteractiveViewer)", binding: None, fields: &["form.expandable"],
    get: |p| json!(p.form().expandable), set: |p, v| { p.form_mut().expandable = from("expandable", v)?; Ok(()) }, ff: None, dart: None };

static PROPS: [PropSpec; 12] = [
    PATH,
    FIT,
    PropSpec { help: "ClipRRect's: every corner, or {\"topLeft\": …, \"topRight\": …, \"bottomLeft\": …, \"bottomRight\": …} for each one", ..BORDER_RADIUS },
    CACHE_WIDTH,
    CACHE_HEIGHT,
    CACHED,
    SHOW_ERROR_IMAGE,
    // spec "blur_hash": "true" / "false" as the panel writes it, absent (null) until then.
    PropSpec { name: "useBlurHash", label: "Use Blur Hash", ty: PropType::Bool, optional: true,
        help: "a blurred preview from blurHash while a network picture loads (OctoImage); null is off", binding: Some("use_blur_hash"), fields: &["spec.blur_hash"],
        get: |p| p.spec.get("blur_hash").map_or(Value::Null, |v| json!(v == "true")),
        set: |p, v| {
            match from::<Option<bool>>("useBlurHash", v)? {
                Some(on) => { p.spec.insert("blur_hash".into(), on.to_string()); }
                None => { p.spec.remove("blur_hash"); }
            }
            Ok(())
        }, ff: None, dart: None },
    PropSpec { name: "blurHash", label: "Blur Hash String", ty: PropType::Text, optional: true, help: "the BlurHash of the picture (at least 6 characters)", binding: Some("blur_hash_string"),
        fields: &["spec.blur_hash_string"],
        get: |p| p.spec.get("blur_hash_string").map_or(Value::Null, |s| json!(s)),
        set: |p, v| {
            match from::<Option<String>>("blurHash", v)? {
                Some(s) => { p.spec.insert("blur_hash_string".into(), s); }
                None => { p.spec.remove("blur_hash_string"); }
            }
            Ok(())
        }, ff: None, dart: None },
    PropSpec { name: "alignment", label: "Image Alignment", ty: PropType::Choice(ALIGNMENTS), optional: false,
        help: "where the picture sits in its box (Alignment); {\"x\": …, \"y\": …} for another", binding: None, fields: &["form.image_align"],
        get: |p| {
            let a = p.form().image_align;
            if (-1..=1).contains(&a.x) && (-1..=1).contains(&a.y) { json!(ALIGNMENTS[((a.y + 1) * 3 + a.x + 1) as usize]) } else { json!(a) }
        },
        set: |p, v| {
            p.form_mut().image_align = match v.as_str() {
                Some(name) => {
                    let i = ALIGNMENTS.iter().position(|a| *a == name).ok_or_else(|| format!("\"alignment\" is one of {}", ALIGNMENTS.join(", ")))? as i8;
                    Align9 { x: i % 3 - 1, y: i / 3 - 1 }
                }
                None => from("alignment", v)?,
            };
            Ok(())
        }, ff: None, dart: None },
    EXPANDABLE,
    PropSpec { name: "hero", label: "Use Hero Animation", ty: PropType::Bool, optional: false, help: "a Hero (tag 'image<id>') flying the picture to the next page", binding: None, fields: &["form.hero"],
        get: |p| json!(p.form().hero), set: |p, v| { p.form_mut().hero = from("hero", v)?; Ok(()) }, ff: None, dart: None },
];

static CIRCLE_PROPS: [PropSpec; 8] = [
    PATH,
    // Not `width`: the circle's width and height, from the stored width (the panel keeps height equal to it).
    PropSpec { name: "diameter", label: "Diameter", ty: PropType::Number, optional: false,
        help: "the circle's width and height, a number or \"<n>%\" of the screen's width",
        binding: Some("width"), fields: &["width", "spec.width_unit"], get: width_value, set: |p, v| set_width_value(p, "diameter", v), ff: None, dart: None },
    PropSpec { help: "how the picture fills the circle (BoxFit; not in the panel)", ..FIT },
    PropSpec { help: "not in the panel", ..CACHE_WIDTH },
    PropSpec { help: "not in the panel", ..CACHE_HEIGHT },
    CACHED,
    SHOW_ERROR_IMAGE,
    EXPANDABLE,
];

/// The Image section as FlutterFlow 7.2.44 draws it (widgets/flutterflow/25-image): Width | Height, Mem Width |
/// Mem Height, Border Radius, Image Type (Network, Asset, Uploaded file) and what it shows (Cached and Cache Fade
/// Duration; Set Dark Mode, Asset Image; Uploaded File), Image Format, Show Error Image on Failure, Use Blur Hash and its
/// string, Path, Box Fit, Image Alignment, Make Expandable, Use Hero Animation and its Hero Tag.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(image_panel))];

/// The CircleImage section (26-circleimage): Diameter, Image Type | Cached, Cache Fade Duration, Show Error Image on
/// Failure, Path (or Asset Image, Uploaded File), Make Expandable.
static CIRCLE_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(circle_panel))];

/// Image Type's choices (spec "image_type"; Network when unset, Asset when the path is one of the project's assets).
pub const IMAGE_TYPES: [&str; 3] = ["Network", "Asset", "Uploaded file"];
/// Image Format's (spec "image_format").
pub const IMAGE_FORMATS: [&str; 3] = ["Auto", "Image", "SVG"];

/// The image's type: 0 Network, 1 Asset, 2 Uploaded file.
pub fn image_type_of(p: &WidgetProps, assets: &[String]) -> usize {
    match p.spec.get("image_type").map(String::as_str) {
        Some("Asset") => 1,
        Some("Uploaded file") => 2,
        Some(_) => 0,
        None => usize::from(assets.contains(p.image_path()) || (!p.image_path().trim().is_empty() && !crate::media::is_remote(p.image_path()))),
    }
}

/// Cache Fade Duration (ms), 500 unless set.
pub fn cache_fade(p: &WidgetProps) -> f32 { p.spec.get("cache_fade").and_then(|v| v.parse().ok()).unwrap_or(500.0) }

fn image_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD, HALF};
    let id = ctx.id;
    let mut f = Form::begin(ui);
    fr::stored_size(ui, ctx, &mut f, true);
    // Mem Width ⚙ | Mem Height ⚙ (64 under Width's capitals).
    let cap = f.line();
    for (c, (label, key, bind)) in [("Mem Width", "mem_w", "mem_width"), ("Mem Height", "mem_h", "mem_height")].into_iter().enumerate() {
        let x = if c == 0 { f.x } else { f.right_x() };
        fr::label_var(ui, x, cap, label, Some((bind, VarType::Integer)), id, ctx.bindings, ctx.choices);
        let cell = Rect::from_min_size(pos2(x, cap + 19.0), vec2(HALF, FIELD));
        if fr::bound_chip(ui, cell, bind, VarType::Integer, ctx.bindings) { continue; }
        let shown = ctx.props.spec.get(key).cloned().unwrap_or_default();
        if let Some(t) = fr::number_field(ui, cell, Id::new(("img-mem", id, key)), &shown, 0.0) {
            if t.is_empty() { ctx.props.spec.remove(key); } else { ctx.props.spec.insert(key.into(), t); }
        }
    }
    radius(ui, ctx, &mut f);
    let kind = image_type(ui, ctx, &mut f, None);
    if kind == 0 { cached_rows(ui, ctx, &mut f, false); }
    if kind == 1 {
        switch_row(ui, ctx, &mut f, "Set Dark Mode", None, "dark_mode");
        dark_rows(ui, ctx, &mut f);
    }
    // Image Format, 8 over what follows.
    let cap = f.line();
    fr::label(ui, f.x, cap, "Image Format", fr::MUTED);
    let format = ctx.props.spec.get("image_format").and_then(|v| IMAGE_FORMATS.iter().position(|x| x == v)).unwrap_or(0);
    if let Some(i) = fr::dropdown(ui, Id::new(("img-format", id)), f.full(cap + 19.0), &IMAGE_FORMATS, format) {
        if i == 0 { ctx.props.spec.remove("image_format"); } else { ctx.props.spec.insert("image_format".into(), IMAGE_FORMATS[i].into()); }
    }
    f.space(8.0);
    if kind == 0 && ctx.props.form().cached { cache_fade_row(ui, ctx, &mut f); }
    match kind {
        1 => asset_rows(ui, ctx, &mut f),
        2 => { uploaded_rows(ui, ctx, &mut f); error_switch(ui, ctx, &mut f); }
        _ => {
            error_switch(ui, ctx, &mut f);
            blur_rows(ui, ctx, &mut f);
            path_rows(ui, ctx, &mut f);
        }
    }
    // Box Fit: the bar 24 under the capitals.
    let cap = f.custom(12.0, 24.0 + 30.0, 11.0);
    fr::label(ui, f.x, cap, "Box Fit", fr::MUTED);
    let fit = FIT_VALUES.iter().position(|v| *v == ctx.props.image_fit()).unwrap_or(2);
    if let Some(i) = fr::fit_bar(ui, Id::new(("img-fit", id)), f.x, cap + 24.0, fit) { *ctx.props.image_fit_mut() = FIT_VALUES[i]; }
    // Image Alignment: X ⚙ / Y ⚙ and the grid, as the Alignment section's (15 under the capitals, 122 high).
    let cap = f.custom(13.0, 15.0 + 122.0, 10.0);
    fr::label(ui, f.x, cap, "Image Alignment", fr::MUTED);
    let area = Rect::from_min_size(pos2(f.x, cap + 15.0), vec2(f.w, 122.0));
    let mut value = image_alignment_value(ctx.props);
    let before = value;
    crate::common_props::alignment_area(ui, Id::new(("img-align", id)), area, &mut value);
    if value != before { set_image_alignment(ctx.props, value); }
    switch_row(ui, ctx, &mut f, "Make Expandable", None, "form.expandable");
    switch_row(ui, ctx, &mut f, "Use Hero Animation", None, "form.hero");
    if ctx.props.form().hero {
        // Hero Tag ⚙: « Unset » (a unique tag is made) until a value is given.
        let cap = f.line();
        fr::label_var(ui, f.x, cap, "Hero Tag", Some(("hero_tag", VarType::String)), id, ctx.bindings, ctx.choices);
        let cell = f.full(cap + 19.0);
        if !fr::bound_chip(ui, cell, "hero_tag", VarType::String, ctx.bindings) {
            let mut tag = ctx.props.spec.get("hero_tag").cloned().unwrap_or_default();
            if fr::text_field(ui, cell, Id::new(("img-hero-tag", id)), &mut tag, "Unset", 0.0).changed() {
                if tag.trim().is_empty() { ctx.props.spec.remove("hero_tag"); } else { ctx.props.spec.insert("hero_tag".into(), tag); }
            }
            ui.painter().text(pos2(cell.right() - 15.0, cell.center().y), egui::Align2::CENTER_CENTER, crate::setup_kit::icon::CHEVRON_DOWN.to_string(), fr::lucide(14.0), fr::MUTED);
        }
    }
    load_error_at(ui, ctx, &mut f);
    f.finish(ui);
}

fn circle_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD};
    let id = ctx.id;
    let mut f = Form::begin(ui);
    // Diameter ⚙ with PX | % and ∞ over the whole width; the height follows it.
    let cap = f.line_of(20.0, FIELD);
    fr::label_var(ui, f.x, cap, "Diameter", Some(("width", VarType::Double)), id, ctx.bindings, ctx.choices);
    let mut percent = ctx.props.spec.get("width_unit").is_some_and(|u| u == "%");
    if fr::units(ui, Id::new(("circle-units", id)), f.x + f.w, cap, &mut percent) {
        if percent { ctx.props.spec.insert("width_unit".into(), "%".into()); } else { ctx.props.spec.remove("width_unit"); }
    }
    let cell = f.full(cap + 20.0);
    if !fr::bound_chip(ui, cell, "width", VarType::Double, ctx.bindings) {
        let p = &mut *ctx.props;
        if let Some(Some(v)) = fr::size_field(ui, cell, Id::new(("circle-diameter", id)), Some(p.width), true, "Set to infinity (fill the available width)") {
            if v.is_finite() { p.width = v; p.height = v; }
        }
    }
    let kind = image_type(ui, ctx, &mut f, Some("Cached"));
    match kind {
        1 => asset_rows(ui, ctx, &mut f),
        2 => { uploaded_rows(ui, ctx, &mut f); error_switch(ui, ctx, &mut f); }
        // Cache Fade Duration under Show Error Image on Failure (26-circleimage/04-cached-on).
        _ => {
            error_switch(ui, ctx, &mut f);
            if ctx.props.form().cached { cache_fade_row(ui, ctx, &mut f); }
            path_rows_boxed(ui, ctx, &mut f, true);
        }
    }
    switch_row(ui, ctx, &mut f, "Make Expandable", None, "form.expandable");
    load_error_at(ui, ctx, &mut f);
    f.finish(ui);
}

/// Border Radius (the each-corner | all-corners pair, the slider and the value's box with its ⚙): the radius kept in
/// `radius` and, once the corners differ, spec "radii".
fn radius(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    const KEY: &str = "radius";
    let before = ctx.props.radius();
    ctx.props.spec.insert(KEY.into(), super::ff_rows::decimal(before as f64));
    super::ff_rows::border_radius(ui, ctx, f, KEY, true, true);
    let after = ctx.props.spec.remove(KEY).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
    if after != before { *ctx.props.radius_mut() = after; }
}

/// Image Type (the whole width, or a half with `beside`'s switch in the other: CircleImage's Cached); the type shown.
fn image_type(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form, beside: Option<&str>) -> usize {
    use super::ff_rows::{self as fr};
    let id = ctx.id;
    let kind = image_type_of(ctx.props, ctx.assets);
    let cap = f.line();
    fr::label(ui, f.x, cap, "Image Type", fr::MUTED);
    let rect = if beside.is_some() { f.left(cap + 19.0) } else { f.full(cap + 19.0) };
    if let Some(i) = fr::dropdown(ui, Id::new(("img-type", id)), rect, &IMAGE_TYPES, kind) {
        let p = &mut *ctx.props;
        p.spec.insert("image_type".into(), IMAGE_TYPES[i].into());
        match i {
            // Asset: the project's first image, or none until one is uploaded.
            1 => { *p.image_path_mut() = ctx.assets.first().cloned().unwrap_or_default(); }
            2 => { p.image_path_mut().clear(); ui.data_mut(|d| d.insert_temp(Id::new(("img-uploaded-open", id)), true)); }
            _ => { if !crate::media::is_remote(p.image_path()) { p.image_path_mut().clear(); } }
        }
    }
    if let Some(name) = beside {
        // Cached in the other half: its label over the switch (26-circleimage/03: the switch 34 under the capitals, its
        // right end 80 in).
        let x = f.right_x();
        fr::label(ui, x, cap, name, fr::MUTED);
        if kind == 0 {
            let mut on = ctx.props.form().cached;
            if fr::switch(ui, Id::new(("img-cached-beside", id)), x + 80.0, cap + 34.0, &mut on).changed() { ctx.props.form_mut().cached = on; }
        }
    }
    image_type_of(ctx.props, ctx.assets)
}

/// A switch row on a bool of the props ("form.cached", "form.expandable", "form.hero", "form.error_image") or of the
/// spec ("dark_mode"), with its ⚙ when `bind` names one.
fn switch_row(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form, label: &str, bind: Option<(&'static str, VarType)>, field: &str) {
    use super::ff_rows::{self as fr};
    let id = ctx.id;
    let cap = f.switch();
    fr::label_var(ui, f.x, cap, label, bind, id, ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    let mut on = match field {
        "form.cached" => p.form().cached,
        "form.expandable" => p.form().expandable,
        "form.hero" => p.form().hero,
        "form.error_image" => p.form().error_image,
        key => p.spec.get(key).is_some_and(|v| v == "true"),
    };
    if fr::switch(ui, Id::new(("img-switch", id, field)), f.x + f.w, cap + 4.5, &mut on).changed() {
        match field {
            "form.cached" => p.form_mut().cached = on,
            "form.expandable" => p.form_mut().expandable = on,
            "form.hero" => p.form_mut().hero = on,
            "form.error_image" => p.form_mut().error_image = on,
            key => { if on { p.spec.insert(key.into(), "true".into()); } else { p.spec.remove(key); } }
        }
    }
}

fn cached_rows(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form, _circle: bool) {
    switch_row(ui, ctx, f, "Cached", None, "form.cached");
}

/// Cache Fade Duration (ms): a slider (0 … 3000) and the value's box (10-cached-on).
fn cache_fade_row(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    use super::ff_rows::{self as fr, FIELD};
    let id = ctx.id;
    let cap = f.line();
    fr::label(ui, f.x, cap, "Cache Fade Duration (ms)", fr::MUTED);
    let v = cache_fade(ctx.props);
    if let Some(n) = fr::slider(ui, Id::new(("img-fade-slider", id)), f.x + 9.0, 152.0, cap + 19.0 + FIELD / 2.0, v, 0.0..=3000.0) {
        ctx.props.spec.insert("cache_fade".into(), fr::decimal((n / 50.0).round() as f64 * 50.0));
    }
    let cell = Rect::from_min_size(pos2(f.x + f.w - 96.0, cap + 19.0), vec2(96.0, FIELD));
    if let Some(t) = fr::number_field(ui, cell, Id::new(("img-fade", id)), &fr::decimal(v as f64), 0.0) {
        if t.is_empty() { ctx.props.spec.remove("cache_fade"); } else { ctx.props.spec.insert("cache_fade".into(), t); }
    }
}

fn error_switch(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    switch_row(ui, ctx, f, "Show Error Image on Failure", Some(("error_image", VarType::Boolean)), "form.error_image");
}

/// Use Blur Hash ⚙ and, while on, Blur Hash String ⚙ with the App's own checks.
fn blur_rows(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    use super::ff_rows::{self as fr};
    let id = ctx.id;
    switch_row(ui, ctx, f, "Use Blur Hash", Some(("use_blur_hash", VarType::Boolean)), "blur_hash");
    let on = ctx.props.spec.get("blur_hash").is_some_and(|v| v == "true");
    if !(on || ctx.bindings.contains_key("use_blur_hash")) { return; }
    let cap = f.line();
    fr::label_var(ui, f.x, cap, "Blur Hash String", Some(("blur_hash_string", VarType::String)), id, ctx.bindings, ctx.choices);
    let cell = f.full(cap + 19.0);
    if fr::bound_chip(ui, cell, "blur_hash_string", VarType::String, ctx.bindings) { return; }
    let mut hash = ctx.props.spec.get("blur_hash_string").cloned().unwrap_or_default();
    if fr::text_field(ui, cell, Id::new(("img-blur-hash", id)), &mut hash, "", 0.0).changed() { ctx.props.spec.insert("blur_hash_string".into(), hash); }
}

/// Path ⚙: the URL on as many lines as it needs (40 high for two), 🔍 after it to pick a picture from the disk.
fn path_rows(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) { path_rows_boxed(ui, ctx, f, false) }

/// Path; CircleImage's 🔍 is a button 32 wide beside the field (26-circleimage/03), the Image's the icon alone.
fn path_rows_boxed(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form, boxed: bool) {
    use super::ff_rows::{self as fr};
    let id = ctx.id;
    let w = f.w - if boxed { 44.0 } else { 41.0 };
    let seed = ctx.props.image_seed();
    let mut text = if ctx.props.image_path().is_empty() { format!("https://picsum.photos/seed/{seed}/600") } else { ctx.props.image_path().clone() };
    // Wrapped as the original's (« https://picsum.photos/seed/ » on the first line): 52 short of the field.
    let galley = ui.painter().layout(text.clone(), fr::font(13.0), fr::TEXT, w - 52.0);
    let h = (galley.size().y + 8.0).max(32.0).round();
    let cap = f.line_of(19.0, h);
    fr::label_var(ui, f.x, cap, "Path", Some(("image_path", VarType::ImagePath)), id, ctx.bindings, ctx.choices);
    let cell = Rect::from_min_size(pos2(f.x, cap + 19.0), vec2(w, h));
    if fr::bound_chip(ui, cell, "image_path", VarType::ImagePath, ctx.bindings) { return; }
    let edit_id = Id::new(("img-path", id));
    let focused = ui.memory(|m| m.has_focus(edit_id));
    fr::frame(ui, cell, egui::Color32::TRANSPARENT, focused);
    let inner = Rect::from_min_max(pos2(cell.left() + 10.0, cell.top() + 4.0), pos2(cell.left() + 10.0 + w - 52.0, cell.bottom() - 4.0));
    if ui.put(inner, egui::TextEdit::multiline(&mut text).id(edit_id).frame(false).font(fr::font(13.0)).text_color(fr::TEXT).margin(egui::Margin::ZERO).desired_rows(1).desired_width(w - 52.0)).changed() {
        *ctx.props.image_path_mut() = text.replace(['\n', '\r'], "");
    }
    let c = pos2(f.x + f.w - 16.5, cell.center().y);
    let pick = ui.interact(Rect::from_center_size(c, vec2(24.0, 24.0)), Id::new(("img-pick", id)), egui::Sense::click()).on_hover_text("Choose an image");
    if boxed {
        let b = Rect::from_min_max(pos2(f.x + f.w - 32.0, cell.top()), pos2(f.x + f.w, cell.bottom()));
        fr::frame(ui, b, egui::Color32::TRANSPARENT, false);
        ui.painter().text(b.center(), egui::Align2::CENTER_CENTER, '\u{e151}'.to_string(), fr::lucide(16.0), if pick.hovered() { fr::TEXT } else { fr::MUTED });
    } else {
    ui.painter().text(c, egui::Align2::CENTER_CENTER, '\u{e151}'.to_string(), fr::lucide(14.0), if pick.hovered() { fr::TEXT } else { fr::MUTED });
    }
    if pick.clicked() {
        if let Some(file) = crate::media::pick_files().and_then(|v| v.into_iter().next()) {
            let imported = crate::media::import_file(&file, ctx.media_directory);
            if let Ok(source) = &imported { *ctx.props.image_path_mut() = source.clone(); }
            ctx.imported = Some(imported);
        }
    }
}

/// Asset Image: the project's image (its name), or « Upload image » and the upload icon at the end (13-type-asset).
fn asset_rows(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    use super::ff_rows::{self as fr, FIELD};
    let id = ctx.id;
    let cap = f.line();
    fr::label(ui, f.x, cap, "Asset Image", fr::MUTED);
    let top = cap + 19.0;
    if ctx.assets.contains(ctx.props.image_path()) {
        let names: Vec<String> = ctx.assets.iter().map(|a| crate::media::name(a)).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let at = ctx.assets.iter().position(|a| a == ctx.props.image_path()).unwrap_or(0);
        if let Some(i) = fr::dropdown(ui, Id::new(("img-asset", id)), f.full(top), &refs, at) { *ctx.props.image_path_mut() = ctx.assets[i].clone(); }
        return;
    }
    // « ⤒ Upload image », an outlined button of 140, and the upload icon at the content's end.
    let button = Rect::from_min_size(pos2(f.x, top), vec2(140.0, FIELD - 1.0));
    let response = ui.interact(button, Id::new(("img-upload", id)), egui::Sense::click());
    ui.painter().rect(button, 8, if response.hovered() { egui::Color32::from_rgb(0x1B, 0x1E, 0x22) } else { egui::Color32::TRANSPARENT }, egui::Stroke::new(1.0, fr::EDGE), egui::StrokeKind::Inside);
    ui.painter().text(pos2(button.left() + 22.0, button.center().y), egui::Align2::CENTER_CENTER, '\u{e19e}'.to_string(), fr::lucide(14.0), fr::TEXT);
    ui.painter().text(pos2(button.left() + 38.0, button.center().y), egui::Align2::LEFT_CENTER, "Upload image", fr::font(13.0), fr::TEXT);
    let c = pos2(f.x + f.w - 15.5, button.center().y);
    let other = ui.interact(Rect::from_center_size(c, vec2(24.0, 24.0)), Id::new(("img-upload-icon", id)), egui::Sense::click());
    ui.painter().text(c, egui::Align2::CENTER_CENTER, '\u{e19e}'.to_string(), fr::lucide(14.0), if other.hovered() { fr::TEXT } else { fr::MUTED });
    if response.clicked() || other.clicked() {
        if let Some(file) = crate::media::pick_files().and_then(|v| v.into_iter().next()) {
            let imported = crate::media::import_file(&file, ctx.media_directory);
            if let Ok(source) = &imported { *ctx.props.image_path_mut() = source.clone(); }
            ctx.imported = Some(imported);
        }
    }
}

/// Set Dark Mode's picture (FlutterFlow's `darkModePath`): « Dark Mode Image », one of the project's images (None:
/// the same picture in the dark), shown while the app is dark.
fn dark_rows(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    use super::ff_rows::{self as fr};
    if !ctx.props.spec.get("dark_mode").is_some_and(|v| v == "true") { return; }
    let id = ctx.id;
    let cap = f.line();
    fr::label(ui, f.x, cap, "Dark Mode Image", fr::MUTED);
    let current = ctx.props.spec.get("dark_path").cloned().unwrap_or_default();
    let mut choices: Vec<String> = ctx.assets.to_vec();
    if !current.is_empty() && !choices.contains(&current) { choices.push(current.clone()); }
    let names: Vec<String> = std::iter::once("None".to_string()).chain(choices.iter().map(|a| crate::media::name(a))).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let at = choices.iter().position(|a| *a == current).map_or(0, |i| i + 1);
    if let Some(i) = fr::dropdown(ui, Id::new(("img-dark", id)), f.full(cap + 19.0), &refs, at) {
        if i == 0 { ctx.props.spec.remove("dark_path"); } else { ctx.props.spec.insert("dark_path".into(), choices[i - 1].clone()); }
    }
}

/// The picture Set Dark Mode shows in the dark (`dark_path`, with Set Dark Mode on): `dark_path`'s.
pub fn dark_picture(p: &WidgetProps) -> Option<&str> { dark_path(p) }

/// Uploaded File: the bytes of an uploaded file, only from a variable (« UNSET » in red until then, the pencil to set
/// it).
fn uploaded_rows(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    use super::ff_rows::{self as fr};
    let id = ctx.id;
    let cap = f.line();
    fr::label(ui, f.x, cap, "Uploaded File", fr::MUTED);
    let cell = f.full(cap + 19.0);
    if fr::bound_chip(ui, cell, "uploaded_file", VarType::UploadedFile, ctx.bindings) { return; }
    // The whole box opens « Set Variable » (Type: Uploaded File (Bytes)); it opens by itself once the type is chosen
    // (25-image/14-type-uploaded-file).
    let response = ui.interact(cell, Id::new(("img-uploaded", id)), egui::Sense::click());
    fr::frame(ui, cell, egui::Color32::TRANSPARENT, false);
    ui.painter().text(pos2(cell.left() + 16.0, cell.center().y), egui::Align2::CENTER_CENTER, '\u{e0c9}'.to_string(), fr::lucide(13.0), fr::MUTED);
    ui.painter().text(pos2(cell.left() + 32.0, cell.center().y), egui::Align2::LEFT_CENTER, "UNSET", crate::setup_kit::semibold(13.0), super::fine::ORANGE);
    ui.painter().text(pos2(cell.right() - 16.0, cell.center().y), egui::Align2::CENTER_CENTER, '\u{e1f9}'.to_string(), fr::lucide(14.0), if response.hovered() { fr::TEXT } else { fr::MUTED });
    if ui.data_mut(|d| d.remove_temp::<bool>(Id::new(("img-uploaded-open", id)))).unwrap_or(false) {
        egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&response));
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("variable_search_autofocus"), true));
    }
    crate::bindings::variable_popup(ui, &response, id, "uploaded_file", VarType::UploadedFile, ctx.bindings, ctx.choices);
}

/// Image Alignment: the fields' values (spec "image_align", exact) or the grid's point (form.image_align); None while
/// unset.
fn image_alignment_value(p: &WidgetProps) -> Option<(f32, f32)> {
    p.spec.get("image_align").and_then(|v| v.split_once(',')).and_then(|(x, y)| Some((x.trim().parse().ok()?, y.trim().parse().ok()?)))
        .or_else(|| { let a = p.form().image_align; (a.x != 0 || a.y != 0).then_some((a.x as f32, a.y as f32)) })
}

pub(crate) fn set_image_alignment(p: &mut WidgetProps, value: Option<(f32, f32)>) {
    match value {
        Some((x, y)) => {
            p.spec.insert("image_align".into(), format!("{x},{y}"));
            p.form_mut().image_align = Align9 { x: x.round().clamp(-1.0, 1.0) as i8, y: y.round().clamp(-1.0, 1.0) as i8 };
        }
        None => { p.spec.remove("image_align"); p.form_mut().image_align = Align9 { x: 0, y: 0 }; }
    }
}

/// The picture's load error, if it has one, under the last row.
fn load_error_at(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    let path = ctx.props.image_path().trim().to_string();
    if path.is_empty() { return; }
    if let crate::media::ImageState::Error(e) = crate::media::load(ui.ctx(), &path) {
        let cap = f.custom(12.0, 14.0, 10.0);
        ui.painter().text(pos2(f.x, cap - 3.0), egui::Align2::LEFT_TOP, e, egui::FontId::proportional(11.5), RED);
    }
}









/// An Image wider than most screens: a warning.
/// An Uploaded file image without its variable: FlutterFlow can't generate the project (25-image/15: « 1 Error »).
fn uploaded_unset(n: &Node) -> Option<(u8, String)> {
    (n.props.spec.get("image_type").is_some_and(|t| t == "Uploaded file") && !n.props.bindings.contains_key("uploaded_file"))
        .then(|| (2, "Uploaded File: the image's file must be set from a variable".into()))
}

/// SVG images in the project (flutter_svg).
pub fn uses_svg(project: &Project) -> bool {
    fn walk(n: &Node) -> bool {
        (matches!(n.kind, Kind::Image | Kind::CircleImage) && is_svg(&n.props)) || n.children.iter().any(walk)
    }
    project.roots().into_iter().any(walk)
}

fn image_rules(_: &Project, n: &Node) -> Vec<(u8, String)> {
    let mut v = vec![];
    v.extend(uploaded_unset(n));
    if n.props.width_mode == SizeMode::Fixed && n.props.width > 1000.0 {
        v.push((1, "Image is wider than most screens".into()));
    }
    v.extend(missing_file(n));
    v
}

fn circle_rules(_: &Project, n: &Node) -> Vec<(u8, String)> {
    uploaded_unset(n).into_iter().chain(missing_file(n)).collect()
}

/// A picture on the disk that isn't there any more: an error.
fn missing_file(n: &Node) -> Option<(u8, String)> {
    let source = n.props.image_path().trim();
    (!source.is_empty() && !crate::media::is_remote(source) && !crate::media::local_path(source).is_file())
        .then(|| (2, format!("Image file is missing: {}", crate::media::name(source))))
}

/// The photo an Image without a path shows (the panel's Path shows it too): picsum.photos with its stored seed.
pub fn sample_photo(p: &WidgetProps) -> String {
    format!("https://picsum.photos/seed/{}/600", p.image_seed())
}

/// Image Type as kept (spec "image_type": "Network", "Asset", "Uploaded file"), None while unset (an image of the
/// editor whose type the path tells).
fn kept_type(p: &WidgetProps) -> Option<&str> { p.spec.get("image_type").map(String::as_str) }

/// The address FlutterFlow loads a network picture from: the template's own (spec "network_url", kept by the import
/// when the picture is a file of the marketplace's local cache), else the path when it is one; None for an asset.
pub fn network_url(p: &WidgetProps) -> Option<String> {
    if kept_type(p) != Some("Asset") {
        if let Some(url) = p.spec.get("network_url").map(|u| u.trim()).filter(|u| crate::media::is_remote(u)) { return Some(url.to_string()); }
    }
    let path = p.image_path().trim();
    crate::media::is_remote(path).then(|| path.to_string())
}

/// Image Format › SVG, or Auto with an .svg file: FlutterFlow's Auto tells the format by the file's extension.
pub fn is_svg(p: &WidgetProps) -> bool {
    match p.spec.get("image_format").map(String::as_str) {
        Some("SVG") => true,
        Some("Image") => false,
        _ if p.bindings.contains_key("image_path") => false,
        _ => {
            let file = network_url(p).unwrap_or_else(|| p.image_path().trim().to_string()).to_ascii_lowercase();
            !file.starts_with("data:") && file.split(['?', '#']).next().unwrap_or_default().ends_with(".svg")
        }
    }
}

/// A path from a variable with the Network or Asset type FlutterFlow kept (the import's): FlutterFlow's own
/// `Image.network` / `Image.asset` of it. None while the type is unset (the address tells at run time).
fn bound_type(p: &WidgetProps) -> Option<&'static str> {
    if !p.bindings.contains_key("image_path") { return None; }
    match kept_type(p) { Some("Network") => Some("Network"), Some("Asset") => Some("Asset"), _ => None }
}

/// Set Dark Mode's picture (spec "dark_path", with Set Dark Mode on): the file shown while the app is dark.
fn dark_path(p: &WidgetProps) -> Option<&str> {
    p.spec.get("dark_path").map(|d| d.trim()).filter(|d| !d.is_empty() && p.spec.get("dark_mode").is_some_and(|v| v == "true"))
}

/// `light`, or `Theme.of(context).brightness == Brightness.dark ? <dark> : light` with a dark picture of the same
/// kind (both network addresses or both assets), as FlutterFlow writes Set Dark Mode.
fn with_dark(p: &WidgetProps, light: String, remote: bool, place: impl Fn(&str) -> String) -> String {
    match dark_path(p).filter(|d| crate::media::is_remote(d) == remote) {
        Some(dark) => format!("Theme.of(context).brightness == Brightness.dark ? {} : {light}", place(dark)),
        None => light,
    }
}

/// The network address the picture is cached from, as Dart: its variable's (a Network image's), else its own with
/// Set Dark Mode's; None when it isn't a network picture.
fn network_code(g: &Gen, p: &WidgetProps) -> Option<String> {
    if bound_type(p) == Some("Network") { return crate::bindings::dart_value(g.project, p, "image_path"); }
    if p.bindings.contains_key("image_path") { return None; }
    let url = network_url(p)?;
    Some(with_dark(p, dart_str(&url), true, dart_str))
}

/// Whether the picture is a CachedNetworkImage: Cached on a network picture (its own address or, with FlutterFlow's
/// Network type, a variable's), not an uploaded file, an SVG or a Blur Hash.
fn cached_widget(p: &WidgetProps) -> bool {
    let special = kept_type(p) == Some("Uploaded file") || is_svg(p);
    let network = if p.bindings.contains_key("image_path") { bound_type(p) == Some("Network") } else { network_url(p).is_some() };
    let blur = uses_blur(p) && !special && !p.bindings.contains_key("image_path") && (p.image_path().trim().is_empty() || network_url(p).is_some());
    p.form().cached && network && !special && !blur
}

/// The picture: `Image(image: …)` from a variable (network or asset; FlutterFlow's `Image.network` / `Image.asset`
/// when its type is kept), else `Image.network('…'` (the template's address, the sample photo when there is no path)
/// or `Image.asset('…'`, the dark picture of Set Dark Mode with it, with Mem Width / Height (cacheWidth, cacheHeight)
/// set.
fn picture(g: &Gen, p: &WidgetProps) -> Call {
    // Uploaded file: the bytes of its variable (Image.memory), an empty list until it is set (the project then has an
    // error: image_rules).
    if kept_type(p) == Some("Uploaded file") {
        // An upload's output may be kept as its address (the export's uploads keep their URLs): shown from it then.
        if let Some(v) = crate::bindings::dart_value(g.project, p, "uploaded_file") {
            return Call::new("Image").inline(format!("image: (() {{ final Object? file = {v}; return file is String ? (file.isEmpty ? MemoryImage(Uint8List.fromList([])) as ImageProvider : NetworkImage(file)) : MemoryImage((file as dynamic)?.bytes as Uint8List? ?? Uint8List.fromList([])) as ImageProvider; }})()"));
        }
        return Call::new("Image.memory").inline("Uint8List.fromList([])");
    }
    if let Some(source) = crate::bindings::dart_value(g.project, p, "image_path") {
        // Through the CORS proxy on the web when Platforms sets one (crate::platform_settings::web_image_url).
        let network = crate::platform_settings::web_image_url(g.project, &source);
        return match bound_type(p) {
            Some("Network") => Call::new("Image.network").inline(network),
            Some(_) => Call::new("Image.asset").inline(source),
            None => Call::new("Image").inline(format!("image: ({source}).startsWith('http') ? NetworkImage({network}) : AssetImage({source}) as ImageProvider")),
        };
    }
    let source = p.image_path().trim();
    let url = network_url(p);
    let remote = url.is_some() || source.is_empty();
    let asset = |path: &str| format!("'{}'", esc(&crate::media::export_path(path)));
    let address = |path: &str| crate::platform_settings::web_image_url(g.project, &dart_str(path));
    let place = match &url {
        Some(url) => with_dark(p, address(url.as_str()), true, address),
        None if source.is_empty() => address(&sample_photo(p)),
        None => with_dark(p, asset(source), false, asset),
    };
    // Image Format › SVG (or Auto with an .svg file): flutter_svg's SvgPicture (network or asset).
    if is_svg(p) {
        return Call::new(if remote { "SvgPicture.network" } else { "SvgPicture.asset" }).inline(place);
    }
    let mut c = Call::new(if remote { "Image.network" } else { "Image.asset" }).inline(place);
    // Its ⚙ (mem_width / mem_height), else the value typed.
    for (key, binding, arg) in [("mem_w", "mem_width", "cacheWidth"), ("mem_h", "mem_height", "cacheHeight")] {
        if p.bindings.contains_key(binding) { c = c.inline(format!("{arg}: {}", g.integer(p, binding, 0))); }
        else if let Some(v) = p.spec.get(key).and_then(|v| v.parse::<f32>().ok()).filter(|v| *v > 0.0) { c = c.inline(format!("{arg}: {}", v.round() as i64)); }
    }
    c
}

/// `ClipRRect(borderRadius: …, child: <picture>,` with the size, fit, alignment and error image, in a Hero and the
/// InkWell of Make Expandable when they are on.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    let path = p.image_path().trim();
    let mut image = picture(g, p);
    // Use Blur Hash (right/strips/image; the App's placeholder template): OctoImage with a BlurHashImage placeholder
    // over the network picture (cached or not).
    let special = kept_type(p) == Some("Uploaded file") || is_svg(p);
    let network = !special && !p.bindings.contains_key("image_path") && (path.is_empty() || network_url(p).is_some());
    let blur = uses_blur(p) && network;
    // Cached: CachedNetworkImage for a network picture (its error image is errorWidget); a path from a variable too
    // when its type is FlutterFlow's Network (else an Image, the address telling at run time).
    let cached_widget = cached_widget(p);
    if blur {
        let url = crate::platform_settings::web_image_url(g.project, &match network_url(p) { Some(url) => dart_str(&url), None => format!("'{}'", sample_photo(p)) });
        let hash = crate::bindings::dart_value(g.project, p, "blur_hash_string").unwrap_or_else(|| dart_str(p.spec.get("blur_hash_string").map(|s| s.trim()).unwrap_or("")));
        let provider = if f.cached { "CachedNetworkImageProvider" } else { "NetworkImage" };
        let mut octo = Call::new("OctoImage")
            .inline(format!("placeholderBuilder: (context) => {hash}.length < 6 ? const SizedBox.shrink() : SizedBox.expand(child: Image(image: BlurHashImage({hash}), fit: BoxFit.cover))"))
            .inline(format!("image: {provider}({url})"));
        for mem in image.inline.into_iter().skip(1) { octo = octo.inline(mem); }
        image = octo;
    } else if let Some(url) = network_code(g, p).filter(|_| cached_widget) {
        image = cached_network(g, image, &url, cache_fade(p));
    }
    if let Some(w) = g.dimension(p, "width", p.width_mode, p.width) { image = image.arg("width", w); }
    if let Some(h) = g.dimension(p, "height", p.height_mode, p.height) { image = image.arg("height", h); }
    image = image.arg("fit", format!("BoxFit.{}", p.image_fit().dart()));
    let a = f.image_align;
    image = image.arg_if(a.x != 0 || a.y != 0, "alignment", || format!("Alignment({:.1}, {:.1})", a.x as f32, a.y as f32));
    if !is_svg(p) { image = error_image(g, p, image, cached_widget); }
    if blur {
        // OctoImage's own names, as the text the export wrote was rewritten.
        let mem = |s: String| s.replace("cacheWidth:", "memCacheWidth:").replace("cacheHeight:", "memCacheHeight:");
        image.inline = image.inline.into_iter().map(mem).collect();
        for (_, arg) in image.args.iter_mut() {
            if let crate::dart::Arg::Code(code) = arg { *code = mem(std::mem::take(code)); }
        }
    }
    let mut c = Call::new("ClipRRect").inline(format!("borderRadius: {}", g.radius_code(p))).child_open(image);
    if f.hero {
        // Hero Tag: its variable or the text given, else a tag of the widget's own.
        let tag = crate::bindings::dart_value(g.project, p, "hero_tag")
            .or_else(|| p.spec.get("hero_tag").filter(|t| !t.trim().is_empty()).map(|t| dart_str(t.trim())))
            .unwrap_or_else(|| format!("'image{}'", n.id));
        c = Call::new("Hero").inline(format!("tag: {tag}")).inline("transitionOnUserGestures: true").child_same(c);
    }
    expandable(g, p, c)
}

/// The network picture `image` (`Image.network(url, cacheWidth…`) as a CachedNetworkImage of `url` (Dart: a text, a
/// variable, Set Dark Mode's choice).
fn cached_network(g: &Gen, image: Call, url: &str, fade: f32) -> Call {
    let fade_ms = |_: &Gen| (fade.max(0.0).round() as i64).to_string();
    let mut c = Call::new("CachedNetworkImage").inline(format!("fadeInDuration: Duration(milliseconds: {})", fade_ms(g)))
        .inline(format!("fadeOutDuration: Duration(milliseconds: {})", fade_ms(g))).inline(format!("imageUrl: {}", crate::platform_settings::web_image_url(g.project, url)));
    // CachedNetworkImage's names for Mem Width / Height.
    for mem in image.inline.into_iter().skip(1) { c = c.inline(mem.replacen("cacheWidth:", "memCacheWidth:", 1).replacen("cacheHeight:", "memCacheHeight:", 1)); }
    c
}

/// Show Error Image on Failure: the broken-image icon (under its ⚙'s condition), as a CachedNetworkImage's
/// errorWidget or an Image's errorBuilder.
fn error_image(g: &Gen, p: &WidgetProps, image: Call, cached_widget: bool) -> Call {
    let arg = if cached_widget { "errorWidget" } else { "errorBuilder" };
    // App Assets › Error Image: the project's placeholder, at the picture's size and fit (crate::app_assets).
    let builder = match error_image_path(g.project) {
        Some(path) => {
            let mut a = vec![dart_str(&path)];
            for name in ["width", "height", "fit"] {
                if let Some((_, crate::dart::Arg::Code(v))) = image.args.iter().find(|(n, _)| n == name) { a.push(format!("{name}: {v}")); }
            }
            format!("(context, error, stackTrace) => Image.asset({})", a.join(", "))
        }
        None => ERROR_ICON.to_string(),
    };
    if let Some(v) = crate::bindings::dart_value(g.project, p, "error_image") {
        image.arg(arg, format!("({v}) ? {builder} : null"))
    } else if p.form().error_image {
        image.arg(arg, builder)
    } else {
        image
    }
}

/// Make Expandable: `c` in an InkWell opening the picture full screen.
fn expandable(g: &Gen, p: &WidgetProps, c: Call) -> Call {
    if !p.form().expandable {
        return c;
    }
    // The full screen viewer shows the picture as it is (not through OctoImage or the cache).
    let viewer = picture(g, p).arg("fit", "BoxFit.contain").flat();
    Call::new("InkWell").inline("splashColor: Colors.transparent")
        .inline("onTap: () => Navigator.push(context, MaterialPageRoute(builder: (context) => Scaffold(backgroundColor: Colors.black, body: GestureDetector(onTap: () => Navigator.pop(context), child: Center(child: InteractiveViewer(child:")
        .continued(vec![(Some(0), format!("{viewer})))))),")), (Some(0), "child:".into())], c)
}

/// `Container(width: d, height: d, …circle…,` and the picture filling it as its child, on one line: a
/// CachedNetworkImage when Cached and the path is a URL, the broken-image icon with Show Error Image on Failure, in
/// the InkWell of Make Expandable when it is on.
pub fn circle_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    // Diameter: its ⚙, a share of the screen's width in %, or pixels.
    let d = g.dimension(p, "width", SizeMode::Fixed, p.width).unwrap_or_default();
    let cached_widget = cached_widget(p);
    let mut image = picture(g, p);
    if let Some(url) = network_code(g, p).filter(|_| cached_widget) {
        image = cached_network(g, image, &url, cache_fade(p));
    }
    image = image.arg("width", "double.infinity").arg("height", "double.infinity").arg("fit", format!("BoxFit.{}", p.image_fit().dart()));
    image = error_image(g, p, image, cached_widget);
    let c = Call::new("Container").inline(format!("width: {d}")).inline(format!("height: {d}")).inline("clipBehavior: Clip.antiAlias").inline("decoration: BoxDecoration(shape: BoxShape.circle)")
        .arg("child", image.flat());
    expandable(g, p, c)
}

/// `RenderImage._sizeForConstraints` (rendering/image.dart): `tightFor(width, height).enforce(constraints)`, then
/// the picture's own size (pixels at scale 1) kept in proportion within it; before the picture has loaded, the
/// smallest size.
pub(crate) struct ImageBox {
    pub(crate) width: Option<f64>,
    pub(crate) height: Option<f64>,
    pub(crate) natural: Option<crate::layout::Size>,
}

impl ImageBox {
    fn size_for(&self, c: crate::layout::Constraints) -> crate::layout::Size {
        let c = crate::layout::Constraints::tight_for(self.width, self.height).enforce(c);
        match self.natural {
            Some(s) => c.constrain_size_and_attempt_to_preserve_aspect_ratio(s),
            None => c.smallest(),
        }
    }
}

impl crate::layout::prim::CustomBox for ImageBox {
    fn name(&self) -> &'static str {
        "RenderImage"
    }
    fn dry_layout(&self, c: crate::layout::Constraints) -> crate::layout::Size {
        self.size_for(c)
    }
    fn intrinsic(&self, dim: crate::layout::prim::Intrinsic, extent: f64) -> f64 {
        use crate::layout::prim::Intrinsic;
        // `computeMinIntrinsicWidth(height)` = `_sizeForConstraints(BoxConstraints.tightForFinite(height: height))`.
        let c = |w: f64, h: f64| crate::layout::Constraints::tight_for_finite(w, h);
        match dim {
            Intrinsic::MinWidth | Intrinsic::MaxWidth => self.size_for(c(f64::INFINITY, extent)).w,
            Intrinsic::MinHeight | Intrinsic::MaxHeight => self.size_for(c(extent, f64::INFINITY)).h,
        }
    }
}

/// The picture the canvas shows for an Image (its source as `media::load` reads it) and its own size once loaded:
/// the path (from its variable, resolved), in the editor a variable's UI Builder image. A network picture not yet
/// downloaded has no size (Flutter's 0 × 0 before it loads); in the editor it takes the old canvas's 200 × 140
/// placeholder until then, so that it can be seen and picked.
fn picture_source(cx: &crate::layout::BuildCx, p: &WidgetProps) -> (Option<String>, Option<crate::layout::Size>) {
    let label = |v: &str| v.trim().starts_with('[') && v.trim().ends_with(']');
    let builder = cx.mode == crate::layout::Mode::Builder;
    let mut shown = if (p.image_path().trim().is_empty() || label(p.image_path())) && builder { p.spec.get("builder_image").cloned().unwrap_or_default() } else { p.image_path().clone() };
    // An imported image without a path (spec "image_unset", FlutterFlow's empty network image): the original's builder
    // draws nothing (VocoStar index, compared with FlutterFlow).
    if builder && shown.trim().is_empty() && p.spec.contains_key("image_unset") {
        return (None, None);
    }
    // No path and no variable: the sample photo the export writes (`picture`), not an empty box (travel_app's cards).
    // (A resolved image has lost its bindings: `IMAGE_FROM_VARIABLE` says its path came from one, empty when the app runs.)
    if shown.trim().is_empty() && p.image_path().trim().is_empty() && !p.bindings.contains_key("image_path") && !p.spec.contains_key(crate::layout::build::IMAGE_FROM_VARIABLE) {
        shown = sample_photo(p);
    }
    // Set Dark Mode: its picture while the canvas (or the preview) is dark.
    if cx.dark {
        // A network picture's dark one is an address too, an asset's a file (`with_dark`).
        if let Some(dark) = dark_picture(p).filter(|d| crate::media::is_remote(d) == crate::media::is_remote(shown.trim())) { shown = dark.to_string(); }
    }
    let source = cx.rt.resolve(&shown).trim().to_string();
    if source.is_empty() || label(&source) {
        return (None, None);
    }
    let natural = match crate::media::load(&cx.ctx, &source) {
        crate::media::ImageState::Ready(_, [w, h]) if w > 0 && h > 0 => Some(crate::layout::Size::new(w as f64, h as f64)),
        _ if builder => Some(crate::layout::Size::new(200.0, 140.0)),
        _ => None,
    };
    (Some(source), natural)
}

fn image_leaf(cx: &mut crate::layout::BuildCx, p: &WidgetProps, width: Option<f64>, height: Option<f64>, radius: f64) -> crate::layout::BoxId {
    // Uploaded file in the editor (25-image/14): the box crossed by its diagonals in the primary colour, « Uploaded
    // File Image Placeholder » in its middle.
    if p.spec.get("image_type").is_some_and(|t| t == "Uploaded file") && cx.mode == crate::layout::Mode::Builder {
        return uploaded_placeholder(cx, width, height);
    }
    let (source, natural) = picture_source(cx, p);
    // A picture that failed to load: the errorBuilder's broken-image icon, or Flutter's debug error widget.
    if let Some(error) = source.as_deref().and_then(|s| crate::layout::reserved::image_error(cx, s, p.form().error_image)) {
        return error;
    }
    // A path from a variable that is empty when the app runs: the export's `AssetImage('')` fails with Flutter's debug
    // error (VocoStar's cards in a list without data: 90 × 17 in the app, an empty 90 × 90 here before).
    let unset = |v: &str| v.trim().is_empty() || (v.trim().starts_with('[') && v.trim().ends_with(']'));
    if source.is_none() && cx.preview() && p.spec.contains_key(crate::layout::build::IMAGE_FROM_VARIABLE) && unset(p.image_path()) {
        if p.form().error_image {
            let icon = crate::widgets::icon::icon_box(cx, "broken_image_outlined", 24.0, 0xDD00_0000);
            return crate::layout::compose::center(&mut cx.tree, Some(icon));
        }
        return crate::layout::reserved::error_box(cx, "Unable to load asset: \"\".\nThe asset does not exist or has empty data.".into());
    }
    let b = crate::layout::compose::single(&mut cx.tree, crate::layout::Prim::Custom(std::rc::Rc::new(ImageBox { width, height, natural })), None, "Image");
    if let Some(source) = source {
        cx.special.insert(b, crate::layout::build::Special::Image { source, fit: p.image_fit(), radius });
    }
    b
}

fn uploaded_placeholder(cx: &mut crate::layout::BuildCx, width: Option<f64>, height: Option<f64>) -> crate::layout::BoxId {
    use crate::layout::{compose, sketch::{self, Cap, Path, SketchPaint}};
    let primary = 0xFF4B_39EF;
    let lines = compose::leaf(&mut cx.tree, crate::layout::prim::LeafRule::Biggest);
    let cross: crate::layout::sketch::SketchFn = std::rc::Rc::new(move |r: crate::layout::geom::Rect| {
        let mut path = Path::new();
        path.add_rect(r).move_to(r.right(), r.y).line_to(r.x, r.bottom()).move_to(r.x, r.y).line_to(r.right(), r.bottom());
        vec![sketch::path(path, SketchPaint::stroke(primary, 1.5, Cap::Butt))]
    });
    cx.special.insert(lines, crate::layout::build::Special::Sketch(cross));
    let lines = compose::positioned(&mut cx.tree, crate::layout::tree::Positioned::FILL, lines);
    let span = crate::layout::text::Span { text: "Uploaded File Image Placeholder".into(), font_family: "Inter".into(), font_size: 12.0, font_weight: 400, color: Some(primary), ..Default::default() };
    let label = crate::layout::forms::text(cx, span, crate::layout::text::TextAlign::Center, None, true, crate::layout::prim::TextOverflow::Clip);
    let stack = compose::stack(&mut cx.tree, crate::layout::prim::StackSpec { alignment: crate::layout::geom::Alignment::CENTER, ..Default::default() }, &[lines, label]);
    compose::sized_box(&mut cx.tree, width.filter(|w| w.is_finite()).or(Some(200.0)), height.filter(|h| h.is_finite()).or(Some(200.0)), Some(stack))
}

/// Make Expandable's `InkWell` › [`Hero`] › `ClipRRect(radius)` › the picture (`Image` / `CachedNetworkImage` /
/// `OctoImage`, all a `RenderImage` at rest) with its width, height, fit and alignment.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::tree::Paint;
    let p = &n.props;
    let (width, height) = (cx.dimension(p, "width", p.width_mode, p.width), cx.dimension(p, "height", p.height_mode, p.height));
    let radius = super::container::radii(p);
    let image = image_leaf(cx, p, width, height, radius[0]);
    let mut b = compose::proxy(&mut cx.tree, Paint::Clip { radius: Some(radius), oval: false }, Some(image), "ClipRRect");
    if p.form().hero {
        b = compose::proxy(&mut cx.tree, Paint::None, Some(b), "Hero");
    }
    if p.form().expandable {
        b = compose::proxy(&mut cx.tree, Paint::None, Some(b), "InkWell");
    }
    b
}

/// `Container(width: d, height: d, clipBehavior: antiAlias, decoration: BoxDecoration(shape: circle), child: <picture
/// width: ∞, height: ∞>)` in Make Expandable's `InkWell`.
pub fn build_circle(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose::{self, ContainerSpec};
    use crate::layout::tree::{BoxShape, Decoration};
    let p = &n.props;
    let d = cx.dimension(p, "width", SizeMode::Fixed, p.width).unwrap_or(0.0);
    let image = image_leaf(cx, p, Some(f64::INFINITY), Some(f64::INFINITY), f64::INFINITY);
    let decoration = Decoration { shape: BoxShape::Circle, ..Decoration::default() };
    let mut b = compose::container(&mut cx.tree, ContainerSpec { width: Some(d), height: Some(d), decoration: Some(decoration), clip: true, child: Some(image), ..ContainerSpec::default() });
    if p.form().expandable {
        b = compose::proxy(&mut cx.tree, crate::layout::tree::Paint::None, Some(b), "InkWell");
    }
    b
}

pub const ADVANCED: &[super::AdvancedField] = &[
    ("filterQuality", "Filter Quality", crate::model::VarType::String, "medium", &["none", "low", "medium", "high"], "FilterQuality"),
    ("gaplessPlayback", "Gapless Playback", crate::model::VarType::Boolean, "false", &[], ""),
];

pub fn unwritten(n: &crate::model::Node, setting: &str) -> Option<&'static str> {
    let p = &n.props;
    if setting == "image.cacheFadeDuration" && (!p.form().cached || (p.spec.get("image_type").is_some_and(|t| t == "Asset") && !p.bindings.contains_key("image_path"))) {
        return Some("the picture isn't a cached network picture (an asset, or cached off): FlutterFlow writes no fade");
    }
    if setting == "image.type" && !p.bindings.contains_key("image_path") && !crate::media::is_remote(p.image_path().trim()) {
        return Some("the measured picture's path is one of the project's assets, not an address: as Network it has nothing to load");
    }
    None
}

#[cfg(test)]
mod tests {
    use crate::model::{ImageFit, Kind, Node, Project};
    use serde_json::json;

    /// An Image whose network picture fails: Flutter's debug error widget in the preview (`_debugBuildErrorWidget`:
    /// Placeholder, FittedBox › Text of `NetworkImageLoadException`, with the server's status when there is one), or
    /// with Show Error Image on Failure its errorBuilder, `Center(child: Icon(Icons.broken_image_outlined))`.
    #[test]
    fn a_picture_that_fails_to_load_shows_its_error() {
        use crate::layout::Mode;
        let url = "https://pictures.test/missing-picture.png";
        let mut p = Project::blank("Pictures");
        let mut image = Node::new(Kind::Image);
        *image.props.image_path_mut() = url.into();
        p.pages[0].root.children.push(image);
        let rt = crate::canvas::editor_runtime(&p);
        // The server answered 404.
        let ctx = egui::Context::default();
        crate::media::preset(&ctx, url, crate::media::ImageState::Error("Could not download image.".into()));
        crate::media::preset_status(url, Some(404));
        let (texts, _, names) = crate::layout::built_in(&ctx, &p, &rt, Mode::Exact);
        assert!(names.contains(&"Placeholder") && names.contains(&"FittedBox"), "{names:?}");
        assert_eq!(texts, [format!("HTTP request failed, statusCode: 404, {url}")]);
        p.pages[0].root.children[0].props.form_mut().error_image = true;
        let (texts, icons, names) = crate::layout::built_in(&ctx, &p, &rt, Mode::Exact);
        assert!(texts.is_empty() && icons == ["broken_image_outlined"] && !names.contains(&"Placeholder"), "{texts:?} {icons:?} {names:?}");
    }

    /// A picture of the project that isn't on the disk: the export can't copy it, the app's `Image.asset` fails with
    /// `Unable to load asset: "<its exported path>".` (medica's photos, VocoStar's logo), the text the preview's error
    /// widget shows too (its width follows the text).
    #[test]
    fn a_missing_picture_shows_the_apps_asset_error() {
        use crate::layout::Mode;
        let path = "assets/images/doctor-nobody.jpg";
        let mut p = Project::blank("Pictures");
        let mut image = Node::new(Kind::Image);
        *image.props.image_path_mut() = path.into();
        p.pages[0].root.children.push(image);
        let rt = crate::canvas::editor_runtime(&p);
        let ctx = egui::Context::default();
        let (texts, _, _) = crate::layout::built_in(&ctx, &p, &rt, Mode::Exact);
        assert_eq!(texts, [format!("Unable to load asset: \"{}\".\nThe asset does not exist or has empty data.", crate::media::export_path(path))]);
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains(&format!("Image.asset('{}'", crate::media::export_path(path))));
    }

    /// An Image without a path shows the sample photo of its seed, as the export writes it (`Image.network(
    /// 'https://picsum.photos/seed/<seed>/600')`): travel_app's cards had an empty box in its place.
    #[test]
    fn an_image_without_a_path_shows_its_sample_photo() {
        use crate::layout::Mode;
        let mut p = Project::blank("Pictures");
        let mut image = Node::new(Kind::Image);
        *image.props.image_path_mut() = String::new();
        *image.props.image_seed_mut() = 42;
        p.pages[0].root.children.push(image.clone());
        let url = super::sample_photo(&image.props);
        assert_eq!(url, "https://picsum.photos/seed/42/600");
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("Image.network('{url}'")), "{code}");
        // The canvas loads that address: here it fails, and the preview shows Flutter's error for it.
        let rt = crate::canvas::editor_runtime(&p);
        let ctx = egui::Context::default();
        crate::media::preset(&ctx, &url, crate::media::ImageState::Error("Could not download image.".into()));
        crate::media::preset_status(&url, Some(404));
        let (texts, _, _) = crate::layout::built_in(&ctx, &p, &rt, Mode::Exact);
        assert_eq!(texts, [format!("HTTP request failed, statusCode: 404, {url}")]);
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Image).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["fit"]["default"], json!("cover"));
        assert_eq!(props["fit"]["choices"], json!(["fill", "contain", "cover", "fitWidth", "fitHeight", "none", "scaleDown"]));
        assert_eq!(props["path"]["bindable"], json!("image_path"));
        assert_eq!(props["borderRadius"]["default"], json!(8.0));
        assert_eq!(props["cacheWidth"]["default"], serde_json::Value::Null);
        assert_eq!(props["useBlurHash"]["nullable"], json!(true));
        assert_eq!(props["alignment"]["default"], json!("center"));
        assert_eq!(props["hero"]["default"], json!(false));
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::CircleImage).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::CIRCLE.props.len());
        assert_eq!(props["diameter"]["default"], json!(200.0));
        assert_eq!(props["diameter"]["bindable"], json!("width"));
        assert!(!props.contains_key("hero") && !props.contains_key("borderRadius"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Image");
        let image = Node::new(Kind::Image);
        let circle = Node::new(Kind::CircleImage);
        let (id, circle_id) = (image.id, circle.id);
        p.pages[0].root.children = vec![image, circle];
        let set = |p: &mut Project, id: u64, props: serde_json::Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, id, json!({ "path": "https://example.com/a.png", "fit": "contain", "borderRadius": 12, "cacheWidth": 300, "cacheHeight": 150.5, "useBlurHash": true,
            "blurHash": "LEHV6nWB2yk8", "alignment": "bottomLeft", "showErrorImage": true, "hero": true, "width": 120.0 })).unwrap();
        set(&mut p, circle_id, json!({ "path": "https://example.com/b.png", "diameter": "40%", "fit": "fitHeight", "cacheWidth": 64 })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.image_fit(), n.props.spec.get("mem_h").map(String::as_str), n.props.form().image_align), (ImageFit::Contain, Some("150.5"), crate::model::Align9 { x: -1, y: 1 }));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "            Hero(tag: 'image{id}', transitionOnUserGestures: true, child:
            ClipRRect(borderRadius: BorderRadius.circular(12.0), child: OctoImage(placeholderBuilder: (context) => 'LEHV6nWB2yk8'.length < 6 ? const SizedBox.shrink() : SizedBox.expand(child: Image(image: BlurHashImage('LEHV6nWB2yk8'), fit: BoxFit.cover)), image: NetworkImage('https://example.com/a.png'), memCacheWidth: 300, memCacheHeight: 151,
              width: 120.0,
              height: 200.0,
              fit: BoxFit.contain,
              alignment: Alignment(-1.0, 1.0),
              errorBuilder: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined)),
            )),
            ),
            Container(width: MediaQuery.sizeOf(context).width * 0.40, height: MediaQuery.sizeOf(context).width * 0.40, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),
              child: Image.network('https://example.com/b.png', cacheWidth: 64, width: double.infinity, height: double.infinity, fit: BoxFit.fitHeight),
            ),
".replace("{id}", &id.to_string());
        assert!(code.contains(&expected), "{code}");
        // The agent reads back what it wrote.
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["cacheHeight"], &view["props"]["useBlurHash"], &view["props"]["alignment"]), (&json!(150.5), &json!(true), &json!("bottomLeft")));
        assert!(view["props"].get("spec").is_none() && view["props"].get("form").is_none(), "{view}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(circle_id).unwrap());
        assert_eq!((&view["props"]["diameter"], &view["props"]["cacheWidth"]), (&json!("40%"), &json!(64)));
        // Unset again: no spec entries left.
        set(&mut p, id, json!({ "cacheWidth": null, "cacheHeight": null, "useBlurHash": null, "blurHash": null })).unwrap();
        assert!(p.pages[0].root.find(id).unwrap().props.spec.is_empty());
        let e = set(&mut p, id, json!({ "fit": "stretch" })).unwrap_err();
        assert!(e.contains("\"fit\" is one of fill, contain"), "{e}");
        let e = set(&mut p, id, json!({ "alignment": "middle" })).unwrap_err();
        assert!(e.contains("\"alignment\" is one of topLeft"), "{e}");
    }

    /// A CircleImage's Diameter in % is a share of the screen's width, its width and its height.
    #[test]
    fn a_percent_diameter_is_exported() {
        let mut p = Project::blank("Circle");
        let mut circle = Node::new(Kind::CircleImage);
        circle.props.width = 30.0;
        circle.props.spec.insert("width_unit".into(), "%".into());
        p.pages[0].root.children.push(circle);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Container(width: MediaQuery.sizeOf(context).width * 0.30, height: MediaQuery.sizeOf(context).width * 0.30, clipBehavior"), "{code}");
    }

    /// Mem Width and Mem Height from variables (their ⚙) are the picture's cacheWidth / cacheHeight, as whole numbers.
    #[test]
    fn bound_memory_sizes_are_exported() {
        let mut p = Project::blank("Image");
        p.app_state.push(crate::model::Variable::new("w", crate::model::VarType::Integer, "64"));
        let mut image = Node::new(Kind::Image);
        *image.props.image_path_mut() = "https://example.com/a.png".into();
        image.props.spec.insert("mem_h".into(), "32".into());
        for key in ["mem_width", "mem_height"] {
            image.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": "w", "ty": "Integer" })).unwrap());
        }
        p.pages[0].root.children.push(image);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Image.network('https://example.com/a.png', cacheWidth: (w).toInt(), cacheHeight: (w).toInt(),"), "{code}");
    }

    /// A CircleImage's Cached (a URL: CachedNetworkImage), Show Error Image on Failure (and its ⚙) and Make Expandable
    /// are exported as an Image's are; without Show Error Image on Failure there is no error icon.
    #[test]
    fn circle_settings_are_exported() {
        let mut p = Project::blank("Circle");
        p.app_state.push(crate::model::Variable::new("flag", crate::model::VarType::Boolean, "true"));
        let mut cached = Node::new(Kind::CircleImage);
        *cached.props.image_path_mut() = "https://example.com/c.png".into();
        cached.props.form_mut().cached = true;
        cached.props.form_mut().error_image = true;
        cached.props.form_mut().expandable = true;
        let mut plain = Node::new(Kind::CircleImage);
        *plain.props.image_path_mut() = "https://example.com/p.png".into();
        let mut bound = Node::new(Kind::CircleImage);
        *bound.props.image_path_mut() = "https://example.com/b.png".into();
        bound.props.bindings.insert("error_image".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        p.pages[0].root.children.extend([cached, plain, bound]);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("child: CachedNetworkImage(fadeInDuration: Duration(milliseconds: 500), fadeOutDuration: Duration(milliseconds: 500), imageUrl: 'https://example.com/c.png', width: double.infinity, height: double.infinity, fit: BoxFit.cover, errorWidget: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined))),"), "{code}");
        assert!(code.contains("InkWell(splashColor: Colors.transparent, onTap: () => Navigator.push(") && code.contains("Image.network('https://example.com/c.png', fit: BoxFit.contain)"), "{code}");
        assert!(code.contains("child: Image.network('https://example.com/p.png', width: double.infinity, height: double.infinity, fit: BoxFit.cover),"), "{code}");
        assert!(code.contains("child: Image.network('https://example.com/b.png', width: double.infinity, height: double.infinity, fit: BoxFit.cover, errorBuilder: (flag) ? (context"), "{code}");
        assert!(crate::codegen::pubspec(&p).text.contains("cached_network_image"));
    }
}

pub fn error_image_path(p: &crate::model::Project) -> Option<String> {
    let s = crate::settings::get(p, "assets.error_image", "");
    (!s.trim().is_empty() && !crate::media::is_remote(&s)).then(|| crate::media::export_path(&s))
}

