use crate::export::codegen::{Gen, dart_str};
use crate::core::dart::Call;
use crate::core::model::{ColorRef, Kind, Node};
use crate::editor::property::widget_specs::{F, R, h, head, r};
use super::video_player::{FITS, FIT_NAMES};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::StaticMap,
    label: "StaticMap",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Static Map"),
    packages: &[],
    stored: &[],
    description: "A static map picture from Mapbox (Image.network of a Static Images URL in a ClipRRect): the API key, location, style, zoom, tilt, rotation, a \
        marker (a colour or an image URL), the corners and box fit. Width and Height are the widget's stored width / height (the picture's size in pixels).",
    props: &PROPS,
    rules,
    icon: super::WidgetIcon::new("material", '\u{f2a9}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fixed;
    p.width = 300.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 300.0;
    *p.radius_mut() = 0.0;
    *p.value_mut() = 12.0;
    *p.color_mut() = ColorRef::theme("Error");
}

const fn t(label: &'static str, key: &'static str, f: F) -> R { R { label, key, f, half: true, cols: 3, when: "" } }

pub(crate) static ROWS: &[R] = &[
    r("Mapbox API Key", "key", F::Text("")),
    h("Location (Lat, Lng)", "lat", F::Dec("9.341465")), h(" ", "lng", F::Dec("-79.891704")),
    r("Map Style", "style", F::Choice(&["Light", "Dark", "Outdoors", "Streets", "Satellite", "Detailed Satellite"], "Light")),
    t("Map Zoom", "zoom", F::Int(12)), t("Map Tilt", "tilt", F::Dec("0")), t("Map Rotation", "rotation", F::Dec("0")),
    r("Map Marker Color", "marker_color", F::Color("")),
    r("Map Marker URL", "marker_url", F::Text("")),
    head("Static Map Image"),
    r("", "", F::Size),
    r("Border Radius", "radius", F::Opt),
    r("Cached", "cached", F::Switch(false)),
    r("Box Fit", "fit", F::Fit("Cover")),
];

const STYLES: &[(&str, &str)] = &[("Light", "light"), ("Dark", "dark"), ("Outdoors", "outdoors"), ("Streets", "streets"), ("Satellite", "satellite"),
    ("Detailed Satellite", "detailedSatellite")];

static PROPS: [PropSpec; 12] = [
    spec_prop!("apiKey", "Mapbox API Key", PropType::Text, SpecValue::Text, "key", Some("key"), "the access token (trimmed); null: none; without one (nor its ⚙) the project lists a warning").with_ff("staticMap.apiKeyValue"),
    spec_prop!("lat", "Location (Lat, Lng)", PropType::Number, SpecValue::Decimal, "lat", Some("lat"), "the latitude, kept as written; null: 9.341465; \"\": 9.341465"),
    spec_prop!("lng", "Location (Lat, Lng)", PropType::Number, SpecValue::Decimal, "lng", Some("lng"), "the longitude, kept as written; null: -79.891704; \"\": -79.891704"),
    spec_prop!("mapStyle", "Map Style", PropType::Choice(&["light", "dark", "outdoors", "streets", "satellite", "detailedSatellite"]), SpecValue::Choice(STYLES), "style", None,
        "the Mapbox style; null: light"),
    spec_prop!("zoom", "Map Zoom", PropType::Number, SpecValue::Number, "zoom", Some("zoom"), "null: 12; its variable is interpolated in the URL").with_ff("staticMap.zoomValue"),
    spec_prop!("tilt", "Map Tilt", PropType::Number, SpecValue::Number, "tilt", Some("tilt"), "the pitch in degrees; null: 0; its variable is interpolated in the URL").with_ff("staticMap.tiltValue"),
    spec_prop!("rotation", "Map Rotation", PropType::Number, SpecValue::Number, "rotation", Some("rotation"), "the bearing in degrees; null: 0; its variable is interpolated in the URL").with_ff("staticMap.rotationValue"),
    spec_prop!("markerColor", "Map Marker Color", PropType::Color, SpecValue::Color, "marker_color", Some("marker_color"),
        "a pin of this colour at the location (a theme colour as the theme's light value); null or \"\": no pin").with_ff("staticMap.markerColorValue"),
    spec_prop!("markerUrl", "Map Marker URL", PropType::Text, SpecValue::Text, "marker_url", Some("marker_url"),
        "an image marker at the location, before the colour; null: none"),
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "the picture's corners (BorderRadius.circular); null or \"\": 0"),
    spec_prop!("cached", "Cached", PropType::Bool, SpecValue::Bool, "cached", None, "the picture kept in the device cache (CachedNetworkImage); null: off"),
    spec_prop!("fit", "Box Fit", PropType::Choice(FIT_NAMES), SpecValue::Choice(FITS), "fit", None, "the picture's BoxFit; null: cover"),
];

fn percent_encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let var = |key: &str| crate::core::bindings::dart_value(g.project, p, key).map(|v| format!("\u{0}{v}\u{1}"));
    let style_id = match ws::text(p, k, "style").as_str() { "Dark" => "dark-v11", "Streets" => "streets-v12", "Outdoors" => "outdoors-v12", "Satellite" => "satellite-v9",
        "Detailed Satellite" => "satellite-streets-v12", _ => "light-v11" };
    let coordinate = |key: &str| var(key).unwrap_or_else(|| Some(ws::text(p, k, key).trim().to_string()).filter(|s| !s.is_empty())
        .unwrap_or_else(|| ws::raw(&crate::core::model::WidgetProps::default(), k, key)));
    let (lat, lng) = (coordinate("lat"), coordinate("lng"));
    let marker_url = ws::text(p, k, "marker_url");
    let marker = if let Some(url) = crate::core::bindings::dart_value(g.project, p, "marker_url") {
        format!("url-\u{0}Uri.encodeComponent(({url}).toString().trim())\u{1}({lng},{lat})/")
    } else if !marker_url.trim().is_empty() {
        format!("url-{}({lng},{lat})/", percent_encode(marker_url.trim()))
    } else if let Some(c) = crate::core::bindings::dart_value(g.project, p, "marker_color") {
        format!("pin-s+\u{0}({c}).toARGB32().toRadixString(16).padLeft(8, '0').substring(2)\u{1}({lng},{lat})/")
    } else {
        match ws::color(p, k, "marker_color") {
            ColorRef::None => String::new(),
            c => {
                let v = match &c { ColorRef::Custom(v) => *v, ColorRef::Theme(name) => g.project.theme.color(name, false), ColorRef::None => [0, 0, 0, 255] };
                format!("pin-s+{:02x}{:02x}{:02x}({lng},{lat})/", v[0], v[1], v[2])
            }
        }
    };
    let (width, height) = (g.dimension(p, "width", p.width_mode, p.width), g.dimension(p, "height", p.height_mode, p.height));
    let pixels = |size: &Option<String>, stored: f32, axis: &str| match size.as_deref() {
        Some(fixed) if fixed.parse::<f32>().is_ok() => (stored.clamp(1.0, 1280.0) as i64).to_string(),
        Some("double.infinity") => format!("\u{0}MediaQuery.sizeOf(context).{axis}.clamp(1, 1280).toInt()\u{1}"),
        Some(expr) => format!("\u{0}({expr}).clamp(1, 1280).toInt()\u{1}"),
        None => (stored.clamp(1.0, 1280.0) as i64).to_string(),
    };
    let (w, h) = (pixels(&width, p.width, "width"), pixels(&height, p.height, "height"));
    let number = |key: &str| var(key).unwrap_or_else(|| ws::num(p, k, key).to_string());
    let key = var("key").unwrap_or_else(|| ws::text(p, k, "key").trim().to_string());
    let url = format!("https://api.mapbox.com/styles/v1/mapbox/{style_id}/static/{marker}{lng},{lat},{},{},{}/{w}x{h}@2x?access_token={key}",
        number("zoom"), number("rotation"), number("tilt"));
    let text = |s: &str| { let quoted = dart_str(s); quoted[1..quoted.len() - 1].to_string() };
    let url = url.split('\u{0}').enumerate().map(|(i, part)| match part.split_once('\u{1}') {
        Some((expr, rest)) if i > 0 => format!("${{{expr}}}{}", text(rest)),
        _ => text(part),
    }).collect::<String>();
    let image = if ws::on(p, k, "cached") { Call::new("CachedNetworkImage").inline(format!("imageUrl: '{url}'")) } else { Call::new("Image.network").inline(format!("'{url}'")) };
    let image = image
        .arg("width", width.unwrap_or_else(|| format!("{:.1}", p.width)))
        .arg("height", height.unwrap_or_else(|| format!("{:.1}", p.height)))
        .arg("fit", format!("BoxFit.{}", crate::export::codegen::fit_dart(&ws::text(p, k, "fit"))));
    let all = format!("{:.1}", g.number(p, "radius", ws::num(p, k, "radius")));
    Call::new("ClipRRect").one_line().arg("borderRadius", super::code::radius_dart(g, p, k, "radius", &all)).arg_call("child", image)
}

pub(crate) fn rules(_: &crate::core::model::Project, _: &Node) -> Vec<(u8, String)> {
    vec![]
}

pub(crate) fn picture_url(call: &str) -> String {
    let after = |marker: &str| call.split_once(marker).map(|(_, rest)| rest.to_string());
    let url = after("Image.network('").or_else(|| after("imageUrl: '")).and_then(|rest| rest.split_once('\'').map(|(u, _)| u.to_string())).unwrap_or_default();
    url.replace("${", "{{").replace('}', "}}").replace("}}}}", "}}")
}
