//! Image and CircleImage in the widget registry (PLAN_MIGRATION.md, phase 4, family 2): a picture from the network,
//! an asset of the project or a variable. Image is clipped to its corners (ClipRRect), with Blur Hash (OctoImage) or
//! the device cache (CachedNetworkImage), and may open full screen (Make Expandable) or fly between pages (Hero);
//! CircleImage is a circle of one diameter (a Container clipped to a circle).
//!
//! The export is kept as it was (PLAN_MIGRATION.md, bugs): Mem Width / Height from a variable aren't written, nor
//! CircleImage's Cached and Make Expandable.

use super::container::BORDER_RADIUS;
use super::panel::{Cell, Editor, PanelCtx, Row};
use super::{from, set_width_value, width_value, PropSpec, PropType, WidgetSpec};
use crate::app::{MUTED, RED};
use crate::codegen::{dart_str, esc, Gen};
use crate::dart::Call;
use crate::model::{Align9, ImageFit, Kind, Node, Project, WidgetProps, SizeMode, VarType};
use crate::right::{align_grid_keyed, dropdown, lucide_text, seg_bar, toggle};
use egui::{vec2, RichText, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Image,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &["image_seed"],
    description: "A picture from the network, an asset of the project or a variable, clipped to its corners; its size is the common width / height.",
    props: &PROPS,
    rules: image_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

pub static CIRCLE: WidgetSpec = WidgetSpec {
    kind: Kind::CircleImage,
    code: |g, n, _| super::Code::Call(circle_code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &["image_seed"],
    description: "A picture in a circle of one diameter, from the network, an asset of the project or a variable.",
    props: &CIRCLE_PROPS,
    rules: circle_rules,
    panel: &CIRCLE_PANEL,
    sections: &[],
    build: Some(build_circle),
};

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
    project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)).any(walk)
}

/// Whether any image keeps network pictures in the cache (the export then depends on cached_network_image).
pub fn uses_cached_images(project: &Project) -> bool {
    fn walk(n: &Node) -> bool {
        (matches!(n.kind, Kind::Image | Kind::CircleImage) && n.props.form().cached && crate::media::is_remote(n.props.image_path().trim()))
            // A MediaDisplay's Cached picture (crate::widgets::video_player::media_code).
            || crate::widgets::video_player::media_cached(n)
            // A Static Map with Cached on (crate::widgets::static_map).
            || (n.kind == Kind::StaticMap && crate::widget_specs::on(&n.props, n.kind, "cached"))
            || n.children.iter().any(walk)
    }
    project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)).any(walk)
}

const PATH: PropSpec = PropSpec { name: "path", label: "Path", ty: PropType::Text, optional: false,
    help: "the picture: an http(s) URL, or an image asset of the project (\"Asset Image\"); empty for a sample photo", binding: Some("image_path"), fields: &["image_path"],
    get: |p| json!(p.image_path()), set: |p, v| { *p.image_path_mut() = from("path", v)?; Ok(()) } };

const FIT: PropSpec = PropSpec { name: "fit", label: "Box Fit", ty: PropType::Choice(FITS), optional: false, help: "how the picture fills its box (BoxFit)", binding: None, fields: &["image_fit"],
    get: |p| json!(p.image_fit().dart()),
    set: |p, v| {
        let s: String = from("fit", v)?;
        *p.image_fit_mut() = FIT_VALUES.into_iter().find(|f| f.dart() == s).ok_or_else(|| format!("\"fit\" is one of {}", FITS.join(", ")))?;
        Ok(())
    } };

// Flutter's cacheWidth / cacheHeight (memCacheWidth / memCacheHeight under Blur Hash).
const CACHE_WIDTH: PropSpec = PropSpec { name: "cacheWidth", label: "Mem Width", ty: PropType::Integer, optional: true,
    help: "the width the picture is decoded at (Image's cacheWidth, rounded); null for its own", binding: Some("mem_width"), fields: &["spec.mem_w"],
    get: |p| mem_value(p, "mem_w"), set: |p, v| set_mem(p, "cacheWidth", "mem_w", v) };

const CACHE_HEIGHT: PropSpec = PropSpec { name: "cacheHeight", label: "Mem Height", ty: PropType::Integer, optional: true,
    help: "the height the picture is decoded at (Image's cacheHeight, rounded); null for its own", binding: Some("mem_height"), fields: &["spec.mem_h"],
    get: |p| mem_value(p, "mem_h"), set: |p, v| set_mem(p, "cacheHeight", "mem_h", v) };

const CACHED: PropSpec = PropSpec { name: "cached", label: "Cached", ty: PropType::Bool, optional: false, help: "a network picture kept in the device cache (CachedNetworkImage)", binding: None, fields: &["form.cached"],
    get: |p| json!(p.form().cached), set: |p, v| { p.form_mut().cached = from("cached", v)?; Ok(()) } };

// Not `errorBuilder`: a switch, the builder being the broken-image icon.
const SHOW_ERROR_IMAGE: PropSpec = PropSpec { name: "showErrorImage", label: "Show Error Image on Failure", ty: PropType::Bool, optional: false,
    help: "a broken-image icon when the picture can't load (errorBuilder)", binding: Some("error_image"), fields: &["form.error_image"],
    get: |p| json!(p.form().error_image), set: |p, v| { p.form_mut().error_image = from("showErrorImage", v)?; Ok(()) } };

const EXPANDABLE: PropSpec = PropSpec { name: "expandable", label: "Make Expandable", ty: PropType::Bool, optional: false,
    help: "a tap opens the picture full screen, zoomable (InteractiveViewer)", binding: None, fields: &["form.expandable"],
    get: |p| json!(p.form().expandable), set: |p, v| { p.form_mut().expandable = from("expandable", v)?; Ok(()) } };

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
        } },
    PropSpec { name: "blurHash", label: "Blur Hash String", ty: PropType::Text, optional: true, help: "the BlurHash of the picture (at least 6 characters)", binding: Some("blur_hash_string"),
        fields: &["spec.blur_hash_string"],
        get: |p| p.spec.get("blur_hash_string").map_or(Value::Null, |s| json!(s)),
        set: |p, v| {
            match from::<Option<String>>("blurHash", v)? {
                Some(s) => { p.spec.insert("blur_hash_string".into(), s); }
                None => { p.spec.remove("blur_hash_string"); }
            }
            Ok(())
        } },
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
        } },
    EXPANDABLE,
    PropSpec { name: "hero", label: "Use Hero Animation", ty: PropType::Bool, optional: false, help: "a Hero (tag 'image<id>') flying the picture to the next page", binding: None, fields: &["form.hero"],
        get: |p| json!(p.form().hero), set: |p, v| { p.form_mut().hero = from("hero", v)?; Ok(()) } },
];

static CIRCLE_PROPS: [PropSpec; 8] = [
    PATH,
    // Not `width`: the circle's width and height, from the stored width (the panel keeps height equal to it).
    PropSpec { name: "diameter", label: "Diameter", ty: PropType::Number, optional: false,
        help: "the circle's width and height, a number or \"<n>%\" of the screen's width",
        binding: Some("width"), fields: &["width", "spec.width_unit"], get: width_value, set: |p, v| set_width_value(p, "diameter", v) },
    PropSpec { help: "how the picture fills the circle (BoxFit; not in the panel)", ..FIT },
    PropSpec { help: "not in the panel", ..CACHE_WIDTH },
    PropSpec { help: "not in the panel", ..CACHE_HEIGHT },
    CACHED,
    SHOW_ERROR_IMAGE,
    EXPANDABLE,
];

/// The Image section (right/strips/image): Width | Height with ⚙, PX | % and ∞; Mem Width ⚙ | Mem Height ⚙; the
/// corner editor; Image Type, Cached; Image Format; Show Error Image on Failure ⚙; Use Blur Hash ⚙ with its string;
/// Path ⚙ or Asset Image; Box Fit; Image Alignment; Make Expandable; Use Hero Animation; the picture's load error.
static PANEL: [Row; 14] = [
    Row::Editor(Editor::Size),
    Row::Columns([
        Cell::bound("Mem Width", "mem_width", VarType::Integer, Editor::OptionalBox("cacheWidth", "img-mem-w")),
        Cell::bound("Mem Height", "mem_height", VarType::Integer, Editor::OptionalBox("cacheHeight", "img-mem-h")),
    ]),
    Row::Editor(Editor::Radius("img-radius")),
    Row::Labeled("Image Type", "", Editor::Custom(image_type)),
    Row::Switch("cached", "Cached", CACHED_HELP),
    Row::Labeled("Image Format", "", Editor::Custom(image_format)),
    Row::BoundSwitch("Show Error Image on Failure", "error_image", VarType::Boolean, "showErrorImage"),
    Row::Editor(Editor::Custom(blur_hash)),
    Row::Editor(Editor::Custom(source)),
    Row::Labeled("Box Fit", "", Editor::Custom(box_fit)),
    Row::Labeled("Image Alignment", "", Editor::Custom(image_alignment)),
    Row::Switch("expandable", "Make Expandable", ""),
    Row::Switch("hero", "Use Hero Animation", ""),
    Row::Editor(Editor::Custom(load_error)),
];

/// The CircleImage section (right/strips/circleimage): Diameter ⚙ with PX | % and ∞; Image Type | Cached; Show Error
/// Image on Failure ⚙; Path ⚙ or Asset Image; Make Expandable; the picture's load error.
static CIRCLE_PANEL: [Row; 6] = [
    Row::Editor(Editor::Custom(diameter)),
    Row::Columns([Cell::new("Image Type", Editor::Custom(image_type)), Cell::new("Cached", Editor::Custom(cached_toggle))]),
    Row::BoundSwitch("Show Error Image on Failure", "error_image", VarType::Boolean, "showErrorImage"),
    Row::Editor(Editor::Custom(source)),
    Row::Switch("expandable", "Make Expandable", ""),
    Row::Editor(Editor::Custom(load_error)),
];

/// Diameter ⚙ with PX | % and ∞ (∞ isn't kept); the height follows it.
/// Diameter: the width; a new diameter is the height too. Drawing it changes nothing (a circle whose height differs,
/// from the agent or an import, keeps it until the diameter is changed).
fn diameter(ui: &mut Ui, ctx: &mut PanelCtx) {
    let before = ctx.props.width;
    super::panel::width_cell(ui, ctx, "img-diameter", "Diameter");
    if ctx.props.width != before {
        ctx.props.height = ctx.props.width;
    }
}

/// Network or Asset: Asset takes the project's first image asset, Network clears the path.
fn image_type(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    let asset = ctx.assets.contains(p.image_path());
    let mut chosen: Option<bool> = None;
    dropdown(ui, if asset { "Asset" } else { "Network" }, |ui| {
        if ui.selectable_label(!asset, "Network").clicked() { chosen = Some(false); ui.close(); }
        if ui.selectable_label(asset, "Asset").clicked() { chosen = Some(true); ui.close(); }
    });
    match chosen {
        Some(true) if !asset => { *p.image_path_mut() = ctx.assets.first().cloned().unwrap_or_default(); }
        Some(false) if asset => { p.image_path_mut().clear(); }
        _ => {}
    }
}

/// CircleImage's Cached, beside Image Type.
fn cached_toggle(ui: &mut Ui, ctx: &mut PanelCtx) {
    let f = ctx.props.form_mut();
    ui.horizontal(|ui| { toggle(ui, &mut f.cached).on_hover_text(CACHED_HELP); });
}

fn image_format(ui: &mut Ui, _: &mut PanelCtx) {
    ui.add_enabled_ui(false, |ui| dropdown(ui, "Auto", |_| {})).response.on_disabled_hover_text("Other formats aren't part of this version.");
}

/// Use Blur Hash ⚙ and, while on or from a variable, Blur Hash String ⚙ with the App's own checks.
fn blur_hash(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let (bindings, choices) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    let mut blur = p.spec.get("blur_hash").is_some_and(|v| v == "true");
    let before = blur;
    crate::bindings::row_inline(ui, "Use Blur Hash", id, "use_blur_hash", VarType::Boolean, bindings, choices, |ui| {
        toggle(ui, &mut blur).on_hover_text("Whether to show a blurred preview of the image while it loads, decoded from the Blur Hash String. Only applies to non-SVG network images, and requires an explicit width and height.");
    });
    if blur != before { p.spec.insert("blur_hash".into(), blur.to_string()); }
    if blur || bindings.contains_key("use_blur_hash") {
        let mut hash = p.spec.get("blur_hash_string").cloned().unwrap_or_default();
        crate::bindings::row_keyed(ui, "Blur Hash String", id, "blur_hash_string", VarType::String, bindings, choices, |ui| {
            if ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut hash).vertical_align(egui::Align::Center).id_salt(("blur-hash", id)))
                .on_hover_text("BlurHash helps you show a blurred preview of an image while it is loading.").changed() {
                p.spec.insert("blur_hash_string".into(), hash.clone());
            }
        });
        if !bindings.contains_key("blur_hash_string") && hash.trim().len() < 6 {
            ui.label(RichText::new("Blurhash should be at least 6 characters").color(RED).size(11.5));
        }
        if p.width_mode != SizeMode::Fixed || p.height_mode != SizeMode::Fixed {
            ui.label(RichText::new("Image using BlurHash should have an explicit width and height.").color(RED).size(11.5));
        }
    }
}

/// Asset Image (the project's image assets), or Path ⚙ on as many lines as it needs with 🔍 beside it to pick a
/// picture, copied into the project's media folder.
fn source(ui: &mut Ui, ctx: &mut PanelCtx) {
    let (kind, id, assets) = (ctx.kind, ctx.id, ctx.assets);
    let (bindings, choices) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    if assets.contains(p.image_path()) {
        crate::bindings::row(ui, "Asset Image", kind, id, bindings, choices, |ui| {
            let label = crate::media::name(p.image_path());
            dropdown(ui, &label, |ui| {
                for a in assets { if ui.selectable_label(*a == *p.image_path(), crate::media::name(a)).clicked() { *p.image_path_mut() = a.clone(); ui.close(); } }
            });
        });
        return;
    }
    let mut pick = false;
    let seed = p.image_seed();
    let path = p.image_path_mut();
    crate::bindings::row_keyed(ui, "Path", id, "image_path", VarType::ImagePath, bindings, choices, |ui| {
        ui.horizontal_top(|ui| {
            let mut text = if path.is_empty() { format!("https://picsum.photos/seed/{seed}/600") } else { path.clone() };
            if ui.add(egui::TextEdit::multiline(&mut text).desired_rows(1).desired_width(ui.available_width() - 30.0).id_salt(("img-path", id))).changed() {
                *path = text.replace(['\n', '\r'], "");
            }
            pick = ui.add(egui::Button::new(lucide_text('\u{e151}', 14.0).color(MUTED)).frame(false)).on_hover_text("Choose an image").clicked();
        });
    });
    if pick {
        if let Some(file) = crate::media::pick_files().and_then(|v| v.into_iter().next()) {
            let imported = crate::media::import_file(&file, ctx.media_directory);
            if let Ok(source) = &imported { *p.image_path_mut() = source.clone(); }
            ctx.imported = Some(imported);
        }
    }
}

/// BoxFit as icons: fill, contain, cover, fitWidth, fitHeight, none, scaleDown (the glyphs of
/// widget_specs::FIT_ICONS).
fn box_fit(ui: &mut Ui, ctx: &mut PanelCtx) {
    let p = &mut *ctx.props;
    let fits = [(ImageFit::Fill, '\u{e121}', "Fill"), (ImageFit::Contain, '\u{e167}', "Contain"), (ImageFit::Cover, '\u{e257}', "Cover"),
        (ImageFit::FitWidth, '\u{e1c6}', "Fit Width"), (ImageFit::FitHeight, '\u{e1c7}', "Fit Height"), (ImageFit::None, '\u{e1b2}', "None"), (ImageFit::ScaleDown, '\u{e220}', "Scale Down")];
    ui.allocate_ui(vec2(214.0, 32.0), |ui| {
        let options: Vec<(char, &str)> = fits.iter().map(|(_, g, t)| (*g, *t)).collect();
        let at = fits.iter().position(|(fit, _, _)| *fit == p.image_fit()).unwrap_or(2);
        if let Some(i) = seg_bar(ui, ("box-fit", ctx.id), &options, at) { *p.image_fit_mut() = fits[i].0; }
    });
}

fn image_alignment(ui: &mut Ui, ctx: &mut PanelCtx) {
    align_grid_keyed(ui, "image-align-dot", &mut ctx.props.form_mut().image_align);
}

/// The picture's load error, if it has one.
fn load_error(ui: &mut Ui, ctx: &mut PanelCtx) {
    let path = ctx.props.image_path();
    if !path.is_empty() {
        if let crate::media::ImageState::Error(e) = crate::media::load(ui.ctx(), path.trim()) {
            ui.label(RichText::new(e).size(11.5).color(RED));
        }
    }
}

/// An Image wider than most screens: a warning.
fn image_rules(_: &Project, n: &Node) -> Vec<(u8, String)> {
    let mut v = vec![];
    if n.props.width_mode == SizeMode::Fixed && n.props.width > 1000.0 {
        v.push((1, "Image is wider than most screens".into()));
    }
    v.extend(missing_file(n));
    v
}

fn circle_rules(_: &Project, n: &Node) -> Vec<(u8, String)> {
    missing_file(n).into_iter().collect()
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

/// The picture: `Image(image: …)` from a variable (network or asset), else `Image.network('…'` (the sample photo
/// when there is no path) or `Image.asset('…'`, with Mem Width / Height (cacheWidth, cacheHeight) set.
fn picture(g: &Gen, p: &WidgetProps) -> Call {
    if let Some(source) = crate::bindings::dart_value(g.project, p, "image_path") {
        // Through the CORS proxy on the web when Platforms sets one (crate::platform_settings::web_image_url).
        let network = crate::platform_settings::web_image_url(g.project, &source);
        return Call::new("Image").inline(format!("image: ({source}).startsWith('http') ? NetworkImage({network}) : AssetImage({source}) as ImageProvider"));
    }
    let source = p.image_path().trim();
    let mut c = if source.is_empty() { Call::new("Image.network").inline(crate::platform_settings::web_image_url(g.project, &format!("'{}'", sample_photo(p)))) }
        else if crate::media::is_remote(source) { Call::new("Image.network").inline(crate::platform_settings::web_image_url(g.project, &dart_str(source))) }
        else { Call::new("Image.asset").inline(format!("'{}'", esc(&crate::media::export_path(source)))) };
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
    let network = !p.bindings.contains_key("image_path") && (path.is_empty() || crate::media::is_remote(path));
    let blur = uses_blur(p) && network;
    // Cached: CachedNetworkImage for a network path (its error image is errorWidget).
    let cached = !blur && f.cached && crate::media::is_remote(path);
    // A path from a variable gives an Image, not a CachedNetworkImage.
    let cached_widget = cached && !p.bindings.contains_key("image_path");
    if blur {
        let url = crate::platform_settings::web_image_url(g.project, &if path.is_empty() { format!("'{}'", sample_photo(p)) } else { dart_str(path) });
        let hash = crate::bindings::dart_value(g.project, p, "blur_hash_string").unwrap_or_else(|| dart_str(p.spec.get("blur_hash_string").map(|s| s.trim()).unwrap_or("")));
        let provider = if f.cached { "CachedNetworkImageProvider" } else { "NetworkImage" };
        let mut octo = Call::new("OctoImage")
            .inline(format!("placeholderBuilder: (context) => {hash}.length < 6 ? const SizedBox.shrink() : SizedBox.expand(child: Image(image: BlurHashImage({hash}), fit: BoxFit.cover))"))
            .inline(format!("image: {provider}({url})"));
        for mem in image.inline.into_iter().skip(1) { octo = octo.inline(mem); }
        image = octo;
    } else if cached_widget {
        image = cached_network(g, image, path);
    }
    if let Some(w) = g.dimension(p, "width", p.width_mode, p.width) { image = image.arg("width", w); }
    if let Some(h) = g.dimension(p, "height", p.height_mode, p.height) { image = image.arg("height", h); }
    image = image.arg("fit", format!("BoxFit.{}", p.image_fit().dart()));
    let a = f.image_align;
    image = image.arg_if(a.x != 0 || a.y != 0, "alignment", || format!("Alignment({:.1}, {:.1})", a.x as f32, a.y as f32));
    image = error_image(g, p, image, cached_widget);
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
        c = Call::new("Hero").inline(format!("tag: 'image{}'", n.id)).inline("transitionOnUserGestures: true").child_same(c);
    }
    expandable(g, p, c)
}

/// The network picture `image` (`Image.network(url, cacheWidth…`) as a CachedNetworkImage of `path`.
fn cached_network(g: &Gen, image: Call, path: &str) -> Call {
    let mut c = Call::new("CachedNetworkImage").inline("fadeInDuration: Duration.zero").inline("fadeOutDuration: Duration.zero").inline(format!("imageUrl: {}", crate::platform_settings::web_image_url(g.project, &dart_str(path))));
    // CachedNetworkImage's names for Mem Width / Height.
    for mem in image.inline.into_iter().skip(1) { c = c.inline(mem.replacen("cacheWidth:", "memCacheWidth:", 1).replacen("cacheHeight:", "memCacheHeight:", 1)); }
    c
}

/// Show Error Image on Failure: the broken-image icon (under its ⚙'s condition), as a CachedNetworkImage's
/// errorWidget or an Image's errorBuilder.
fn error_image(g: &Gen, p: &WidgetProps, image: Call, cached_widget: bool) -> Call {
    let arg = if cached_widget { "errorWidget" } else { "errorBuilder" };
    // App Assets › Error Image: the project's placeholder, at the picture's size and fit (crate::app_assets).
    let builder = match crate::app_assets::error_image_path(g.project) {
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
    let path = p.image_path().trim();
    let cached_widget = p.form().cached && crate::media::is_remote(path) && !p.bindings.contains_key("image_path");
    let mut image = picture(g, p);
    if cached_widget {
        image = cached_network(g, image, path);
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
        assert!(code.contains("child: CachedNetworkImage(fadeInDuration: Duration.zero, fadeOutDuration: Duration.zero, imageUrl: 'https://example.com/c.png', width: double.infinity, height: double.infinity, fit: BoxFit.cover, errorWidget: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined))),"), "{code}");
        assert!(code.contains("InkWell(splashColor: Colors.transparent, onTap: () => Navigator.push(") && code.contains("Image.network('https://example.com/c.png', fit: BoxFit.contain)"), "{code}");
        assert!(code.contains("child: Image.network('https://example.com/p.png', width: double.infinity, height: double.infinity, fit: BoxFit.cover),"), "{code}");
        assert!(code.contains("child: Image.network('https://example.com/b.png', width: double.infinity, height: double.infinity, fit: BoxFit.cover, errorBuilder: (flag) ? (context"), "{code}");
        assert!(crate::codegen::pubspec(&p).text.contains("cached_network_image"));
    }
}
