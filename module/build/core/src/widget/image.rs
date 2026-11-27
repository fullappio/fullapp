use crate::export::codegen::{Gen, dart_str, esc};
use crate::core::dart::Call;
use crate::core::model::{Align9, ImageFit, Kind, Node, Project, SizeMode, WidgetProps};
use serde_json::{Value, json};
use super::container::BORDER_RADIUS;
use super::{PropSpec, PropType, WidgetSpec, from, set_width_value, width_value};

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
    stored: &["image_seed", "spec.image_type", "spec.image_format", "spec.cache_fade", "spec.blur_hash_string", "spec.image_align", "spec.hero_tag", "spec.dark_mode",
        "spec.network_url", "spec.dark_path"],
    description: "A picture from the network, an asset of the project or a variable, clipped to its corners; its size is the common width / height.",
    props: &PROPS,
    rules: image_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e968}'),
    value: None,
    triggers: super::TAPS,
    advanced: super::image::ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::image::unwritten,
    dart_new: &[("borderRadius", "0")],
};

fn new_image_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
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
    stored: &["image_seed", "spec.image_type", "spec.image_format", "spec.cache_fade", "spec.hero_tag", "spec.dark_mode", "spec.network_url", "spec.dark_path"],
    description: "A picture in a circle of one diameter, from the network, an asset of the project or a variable.",
    props: &CIRCLE_PROPS,
    rules: circle_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e965}'),
    value: None,
    triggers: super::TAPS,
    advanced: super::image::ADVANCED,
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::image::unwritten,
    dart_new: &[],
};

fn new_circle_image_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width = 200.0;
    p.height = 200.0;
    p.width_mode = SizeMode::Fixed;
    p.height_mode = SizeMode::Fixed;
    *p.image_path_mut() = default_photo();
}

const FITS: &[&str] = &["fill", "contain", "cover", "fitWidth", "fitHeight", "none", "scaleDown"];

pub(crate) const FIT_VALUES: [ImageFit; 7] = [ImageFit::Fill, ImageFit::Contain, ImageFit::Cover, ImageFit::FitWidth, ImageFit::FitHeight, ImageFit::None, ImageFit::ScaleDown];

const ALIGNMENTS: &[&str] = &["topLeft", "topCenter", "topRight", "centerLeft", "center", "centerRight", "bottomLeft", "bottomCenter", "bottomRight"];

const CACHED_HELP: &str = "Keep network images in the device cache (cached_network_image).";

const ERROR_ICON: &str = "(context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined))";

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

pub fn uses_blur(p: &WidgetProps) -> bool {
    p.spec.get("blur_hash").is_some_and(|v| v == "true") || p.bindings.contains_key("use_blur_hash")
}

pub fn uses_blur_hash(project: &Project) -> bool {
    fn walk(n: &Node) -> bool { (n.kind == Kind::Image && uses_blur(&n.props)) || n.children.iter().any(walk) }
    project.roots().into_iter().any(walk)
}

pub fn uses_cached_images(project: &Project) -> bool {
    fn walk(n: &Node) -> bool {
        (matches!(n.kind, Kind::Image | Kind::CircleImage) && cached_widget(&n.props))
            || crate::widget::video_player::media_cached(n)
            || (n.kind == Kind::StaticMap && crate::editor::property::widget_specs::on(&n.props, n.kind, "cached"))
            || (n.kind == Kind::Container && crate::widget::container::background_cached(&n.props))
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

const CACHE_WIDTH: PropSpec = PropSpec { name: "cacheWidth", label: "Mem Width", ty: PropType::Integer, optional: true,
    help: "the width the picture is decoded at (Image's cacheWidth, rounded); null for its own", binding: Some("mem_width"), fields: &["spec.mem_w"],
    get: |p| mem_value(p, "mem_w"), set: |p, v| set_mem(p, "cacheWidth", "mem_w", v), ff: None, dart: None };

const CACHE_HEIGHT: PropSpec = PropSpec { name: "cacheHeight", label: "Mem Height", ty: PropType::Integer, optional: true,
    help: "the height the picture is decoded at (Image's cacheHeight, rounded); null for its own", binding: Some("mem_height"), fields: &["spec.mem_h"],
    get: |p| mem_value(p, "mem_h"), set: |p, v| set_mem(p, "cacheHeight", "mem_h", v), ff: None, dart: None };

const CACHED: PropSpec = PropSpec { name: "cached", label: "Cached", ty: PropType::Bool, optional: false, help: "a network picture kept in the device cache (CachedNetworkImage)", binding: None, fields: &["form.cached"],
    get: |p| json!(p.form().cached), set: |p, v| { p.form_mut().cached = from("cached", v)?; Ok(()) }, ff: None, dart: None };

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

pub const IMAGE_TYPES: [&str; 3] = ["Network", "Asset", "Uploaded file"];

pub const IMAGE_FORMATS: [&str; 3] = ["Auto", "Image", "SVG"];

pub fn image_type_of(p: &WidgetProps, assets: &[String]) -> usize {
    match p.spec.get("image_type").map(String::as_str) {
        Some("Asset") => 1,
        Some("Uploaded file") => 2,
        Some(_) => 0,
        None => usize::from(assets.contains(p.image_path()) || (!p.image_path().trim().is_empty() && !crate::render::media::is_remote(p.image_path()))),
    }
}

pub fn cache_fade(p: &WidgetProps) -> f32 { p.spec.get("cache_fade").and_then(|v| v.parse().ok()).unwrap_or(500.0) }

pub fn dark_picture(p: &WidgetProps) -> Option<&str> { dark_path(p) }

pub(crate) fn image_alignment_value(p: &WidgetProps) -> Option<(f32, f32)> {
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

fn uploaded_unset(n: &Node) -> Option<(u8, String)> {
    (n.props.spec.get("image_type").is_some_and(|t| t == "Uploaded file") && !n.props.bindings.contains_key("uploaded_file"))
        .then(|| (2, "Uploaded File: the image's file must be set from a variable".into()))
}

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

fn missing_file(n: &Node) -> Option<(u8, String)> {
    let source = n.props.image_path().trim();
    (!source.is_empty() && !crate::render::media::is_remote(source) && !crate::render::media::local_path(source).is_file())
        .then(|| (2, format!("Image file is missing: {}", crate::render::media::name(source))))
}

pub fn sample_photo(p: &WidgetProps) -> String {
    format!("https://picsum.photos/seed/{}/600", p.image_seed())
}

fn kept_type(p: &WidgetProps) -> Option<&str> { p.spec.get("image_type").map(String::as_str) }

pub fn network_url(p: &WidgetProps) -> Option<String> {
    if kept_type(p) != Some("Asset") {
        if let Some(url) = p.spec.get("network_url").map(|u| u.trim()).filter(|u| crate::render::media::is_remote(u)) { return Some(url.to_string()); }
    }
    let path = p.image_path().trim();
    crate::render::media::is_remote(path).then(|| path.to_string())
}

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

fn bound_type(p: &WidgetProps) -> Option<&'static str> {
    if !p.bindings.contains_key("image_path") { return None; }
    match kept_type(p) { Some("Network") => Some("Network"), Some("Asset") => Some("Asset"), _ => None }
}

fn dark_path(p: &WidgetProps) -> Option<&str> {
    p.spec.get("dark_path").map(|d| d.trim()).filter(|d| !d.is_empty() && p.spec.get("dark_mode").is_some_and(|v| v == "true"))
}

fn with_dark(p: &WidgetProps, light: String, remote: bool, place: impl Fn(&str) -> String) -> String {
    match dark_path(p).filter(|d| crate::render::media::is_remote(d) == remote) {
        Some(dark) => format!("Theme.of(context).brightness == Brightness.dark ? {} : {light}", place(dark)),
        None => light,
    }
}

fn network_code(g: &Gen, p: &WidgetProps) -> Option<String> {
    if bound_type(p) == Some("Network") { return crate::core::bindings::dart_value(g.project, p, "image_path"); }
    if p.bindings.contains_key("image_path") { return None; }
    let url = network_url(p)?;
    Some(with_dark(p, dart_str(&url), true, dart_str))
}

fn cached_widget(p: &WidgetProps) -> bool {
    let special = kept_type(p) == Some("Uploaded file") || is_svg(p);
    let network = if p.bindings.contains_key("image_path") { bound_type(p) == Some("Network") } else { network_url(p).is_some() };
    let blur = uses_blur(p) && !special && !p.bindings.contains_key("image_path") && (p.image_path().trim().is_empty() || network_url(p).is_some());
    p.form().cached && network && !special && !blur
}

fn picture(g: &Gen, p: &WidgetProps) -> Call {
    if kept_type(p) == Some("Uploaded file") {
        if let Some(v) = crate::core::bindings::dart_value(g.project, p, "uploaded_file") {
            return Call::new("Image").inline(format!("image: (() {{ final Object? file = {v}; return file is String ? (file.isEmpty ? MemoryImage(Uint8List.fromList([])) as ImageProvider : NetworkImage(file)) : MemoryImage((file as dynamic)?.bytes as Uint8List? ?? Uint8List.fromList([])) as ImageProvider; }})()"));
        }
        return Call::new("Image.memory").inline("Uint8List.fromList([])");
    }
    if let Some(source) = crate::core::bindings::dart_value(g.project, p, "image_path") {
        let network = crate::setting::platform_settings::web_image_url(g.project, &source);
        return match bound_type(p) {
            Some("Network") => Call::new("Image.network").inline(network),
            Some(_) => Call::new("Image.asset").inline(source),
            None => Call::new("Image").inline(format!("image: ({source}).startsWith('http') ? NetworkImage({network}) : AssetImage({source}) as ImageProvider")),
        };
    }
    let source = p.image_path().trim();
    let url = network_url(p);
    let remote = url.is_some() || source.is_empty();
    let asset = |path: &str| format!("'{}'", esc(&crate::render::media::export_path(path)));
    let address = |path: &str| crate::setting::platform_settings::web_image_url(g.project, &dart_str(path));
    let place = match &url {
        Some(url) => with_dark(p, address(url.as_str()), true, address),
        None if source.is_empty() => address(&sample_photo(p)),
        None => with_dark(p, asset(source), false, asset),
    };
    if is_svg(p) {
        return Call::new(if remote { "SvgPicture.network" } else { "SvgPicture.asset" }).inline(place);
    }
    let mut c = Call::new(if remote { "Image.network" } else { "Image.asset" }).inline(place);
    for (key, binding, arg) in [("mem_w", "mem_width", "cacheWidth"), ("mem_h", "mem_height", "cacheHeight")] {
        if p.bindings.contains_key(binding) { c = c.inline(format!("{arg}: {}", g.integer(p, binding, 0))); }
        else if let Some(v) = p.spec.get(key).and_then(|v| v.parse::<f32>().ok()).filter(|v| *v > 0.0) { c = c.inline(format!("{arg}: {}", v.round() as i64)); }
    }
    c
}

pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    let path = p.image_path().trim();
    let mut image = picture(g, p);
    let special = kept_type(p) == Some("Uploaded file") || is_svg(p);
    let network = !special && !p.bindings.contains_key("image_path") && (path.is_empty() || network_url(p).is_some());
    let blur = uses_blur(p) && network;
    let cached_widget = cached_widget(p);
    if blur {
        let url = crate::setting::platform_settings::web_image_url(g.project, &match network_url(p) { Some(url) => dart_str(&url), None => format!("'{}'", sample_photo(p)) });
        let hash = crate::core::bindings::dart_value(g.project, p, "blur_hash_string").unwrap_or_else(|| dart_str(p.spec.get("blur_hash_string").map(|s| s.trim()).unwrap_or("")));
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
        let mem = |s: String| s.replace("cacheWidth:", "memCacheWidth:").replace("cacheHeight:", "memCacheHeight:");
        image.inline = image.inline.into_iter().map(mem).collect();
        for (_, arg) in image.args.iter_mut() {
            if let crate::core::dart::Arg::Code(code) = arg { *code = mem(std::mem::take(code)); }
        }
    }
    let mut c = Call::new("ClipRRect").inline(format!("borderRadius: {}", g.radius_code(p))).child_open(image);
    if f.hero {
        let tag = crate::core::bindings::dart_value(g.project, p, "hero_tag")
            .or_else(|| p.spec.get("hero_tag").filter(|t| !t.trim().is_empty()).map(|t| dart_str(t.trim())))
            .unwrap_or_else(|| format!("'image{}'", n.id));
        c = Call::new("Hero").inline(format!("tag: {tag}")).inline("transitionOnUserGestures: true").child_same(c);
    }
    expandable(g, p, c)
}

fn cached_network(g: &Gen, image: Call, url: &str, fade: f32) -> Call {
    let fade_ms = |_: &Gen| (fade.max(0.0).round() as i64).to_string();
    let mut c = Call::new("CachedNetworkImage").inline(format!("fadeInDuration: Duration(milliseconds: {})", fade_ms(g)))
        .inline(format!("fadeOutDuration: Duration(milliseconds: {})", fade_ms(g))).inline(format!("imageUrl: {}", crate::setting::platform_settings::web_image_url(g.project, url)));
    for mem in image.inline.into_iter().skip(1) { c = c.inline(mem.replacen("cacheWidth:", "memCacheWidth:", 1).replacen("cacheHeight:", "memCacheHeight:", 1)); }
    c
}

pub(crate) fn error_image(g: &Gen, p: &WidgetProps, image: Call, cached_widget: bool) -> Call {
    let arg = if cached_widget { "errorWidget" } else { "errorBuilder" };
    let builder = match error_image_path(g.project) {
        Some(path) => {
            let mut a = vec![dart_str(&path)];
            for name in ["width", "height", "fit"] {
                if let Some((_, crate::core::dart::Arg::Code(v))) = image.args.iter().find(|(n, _)| n == name) { a.push(format!("{name}: {v}")); }
            }
            format!("(context, error, stackTrace) => Image.asset({})", a.join(", "))
        }
        None => ERROR_ICON.to_string(),
    };
    if let Some(v) = crate::core::bindings::dart_value(g.project, p, "error_image") {
        image.arg(arg, format!("({v}) ? {builder} : null"))
    } else if p.form().error_image {
        image.arg(arg, builder)
    } else {
        image
    }
}

pub(crate) fn expandable(g: &Gen, p: &WidgetProps, c: Call) -> Call {
    if !p.form().expandable {
        return c;
    }
    let viewer = picture(g, p).arg("fit", "BoxFit.contain").flat();
    Call::new("InkWell").inline("splashColor: Colors.transparent")
        .inline("onTap: () => Navigator.push(context, MaterialPageRoute(builder: (context) => Scaffold(backgroundColor: Colors.black, body: GestureDetector(onTap: () => Navigator.pop(context), child: Center(child: InteractiveViewer(child:")
        .continued(vec![(Some(0), format!("{viewer})))))),")), (Some(0), "child:".into())], c)
}

pub fn circle_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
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

pub const ADVANCED: &[super::Field] = &[
    super::Field::new("filterQuality", "Filter Quality", crate::core::model::VarType::String, "medium", &["none", "low", "medium", "high"], "FilterQuality"),
    super::Field::new("gaplessPlayback", "Gapless Playback", crate::core::model::VarType::Boolean, "false", &[], ""),
];

pub fn unwritten(n: &crate::core::model::Node, setting: &str) -> Option<&'static str> {
    let p = &n.props;
    if setting == "image.cacheFadeDuration" && (!p.form().cached || (p.spec.get("image_type").is_some_and(|t| t == "Asset") && !p.bindings.contains_key("image_path"))) {
        return Some("the picture isn't a cached network picture (an asset, or cached off): FlutterFlow writes no fade");
    }
    if setting == "image.type" && !p.bindings.contains_key("image_path") && !crate::render::media::is_remote(p.image_path().trim()) {
        return Some("the measured picture's path is one of the project's assets, not an address: as Network it has nothing to load");
    }
    None
}

pub fn error_image_path(p: &crate::core::model::Project) -> Option<String> {
    let s = crate::core::project_setting::assets::ERROR_IMAGE.get(p);
    (!s.trim().is_empty() && !crate::render::media::is_remote(&s)).then(|| crate::render::media::export_path(&s))
}
