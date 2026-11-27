//! StaticMap in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): a Mapbox Static Images picture
//! (Image.network in a ClipRRect) whose URL is built from the panel: the style, a marker (an image URL, else a pin of
//! the marker colour), the location, zoom, rotation and tilt, the stored size (clamped to Mapbox's 1…1280) and the API
//! key; a value set from a variable (its ⚙) is interpolated in the URL (`${…}`). With Cached on, CachedNetworkImage
//! (cached_network_image, crate::widgets::image::uses_cached_images). Its rows are spec rows (`ROWS`); Width and Height
//! are the widget's own stored `width` / `height` (the size pair), common stored fields: the picture's size, and the
//! URL's in pixels (a share of the screen, the screen for ∞, or a variable, worked out at run time). Without an API
//! key the canvas says « Please enter a valid API Key » and the project lists no issue, as the original (38-staticmap).
//! The panel is drawn at the original's measures (crate::widgets::ff_rows), the picture's rows in Static Map Image.

use super::panel::{Editor, Row, Section};
use super::video_player::{FITS, FIT_NAMES};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{dart_str, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node};
use crate::widget_specs::{h, head, r, F, R};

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
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{f2a9}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // WidgetsTest captures: a static map 300 x 300.
    p.width_mode = SizeMode::Fixed;
    p.width = 300.0;
    p.height_mode = SizeMode::Fixed;
    p.height = 300.0;
    // FlutterFlowStaticMap template: borderRadius = BorderRadius.zero, zoom = 12 (0x3d3d744)
    *p.radius_mut() = 0.0;
    *p.value_mut() = 12.0;
    *p.color_mut() = ColorRef::theme("Error");
}

/// A cell of a row of three (Map Zoom | Map Tilt | Map Rotation: 60-wide fields after their labels).
const fn t(label: &'static str, key: &'static str, f: F) -> R { R { label, key, f, half: true, cols: 3, when: "" } }

/// The Static Map rows (38-staticmap), drawn by crate::widgets::ff_rows: the key's and the marker URL's hints in their
/// fields, Map Zoom | Map Tilt | Map Rotation in a row of three, the picture's own section.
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

/// Map Style (label, the agent's name).
const STYLES: &[(&str, &str)] = &[("Light", "light"), ("Dark", "dark"), ("Outdoors", "outdoors"), ("Streets", "streets"), ("Satellite", "satellite"),
    ("Detailed Satellite", "detailedSatellite")];

static PROPS: [PropSpec; 12] = [
    spec_prop!("apiKey", "Mapbox API Key", PropType::Text, SpecValue::Text, "key", Some("key"), "the access token (trimmed); null: none; without one (nor its ⚙) the project lists a warning").with_ff("staticMap.apiKeyValue"),
    spec_prop!("lat", "Location (Lat, Lng)", PropType::Number, SpecValue::Decimal, "lat", Some("lat"), "the latitude, kept as written; null: 9.341465; \"\": 9.341465"),
    spec_prop!("lng", "Location (Lat, Lng)", PropType::Number, SpecValue::Decimal, "lng", Some("lng"), "the longitude, kept as written; null: -79.891704; \"\": -79.891704"),
    // Not `style`: the stored one is a text style.
    spec_prop!("mapStyle", "Map Style", PropType::Choice(&["light", "dark", "outdoors", "streets", "satellite", "detailedSatellite"]), SpecValue::Choice(STYLES), "style", None,
        "the Mapbox style; null: light"),
    spec_prop!("zoom", "Map Zoom", PropType::Number, SpecValue::Number, "zoom", Some("zoom"), "null: 12; its variable is interpolated in the URL").with_ff("staticMap.zoomValue"),
    spec_prop!("tilt", "Map Tilt", PropType::Number, SpecValue::Number, "tilt", Some("tilt"), "the pitch in degrees; null: 0; its variable is interpolated in the URL").with_ff("staticMap.tiltValue"),
    spec_prop!("rotation", "Map Rotation", PropType::Number, SpecValue::Number, "rotation", Some("rotation"), "the bearing in degrees; null: 0; its variable is interpolated in the URL").with_ff("staticMap.rotationValue"),
    spec_prop!("markerColor", "Map Marker Color", PropType::Color, SpecValue::Color, "marker_color", Some("marker_color"),
        "a pin of this colour at the location (a theme colour as the theme's light value); null or \"\": no pin").with_ff("staticMap.markerColorValue"),
    spec_prop!("markerUrl", "Map Marker URL", PropType::Text, SpecValue::Text, "marker_url", Some("marker_url"),
        "an image marker at the location, before the colour; null: none"),
    // Not `radius`: the stored one is another field.
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "the picture's corners (BorderRadius.circular); null or \"\": 0"),
    spec_prop!("cached", "Cached", PropType::Bool, SpecValue::Bool, "cached", None, "the picture kept in the device cache (CachedNetworkImage); null: off"),
    spec_prop!("fit", "Box Fit", PropType::Choice(FIT_NAMES), SpecValue::Choice(FITS), "fit", None, "the picture's BoxFit; null: cover"),
];

/// The Static Map section and Static Map Image (crate::widgets::ff_rows).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static IMAGE: [Row; 1] = [Row::Editor(Editor::Custom(image_panel))];
pub(crate) static SECTIONS: [Section; 1] = [Section::Titled("Static Map Image", "width height border radius cached box fit", &IMAGE)];

fn panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) { super::ff_rows::group(ui, ctx, 0); }

/// Static Map Image: Width | Height, Border Radius (each corner, a ⚙ in each), Cached, Box Fit.
fn image_panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    use super::ff_rows as ff;
    let mut f = ff::Form::begin(ui);
    ff::stored_size(ui, ctx, &mut f, true);
    ff::border_radius(ui, ctx, &mut f, "radius", false, false);
    let rows = crate::widget_specs::rows(ctx.kind);
    let tail: Vec<R> = rows.iter().filter(|r| matches!(r.key, "cached" | "fit")).copied().collect();
    ff::rows_in(ui, ctx, &mut f, &tail);
    f.finish(ui);
}

/// A URL component, percent-encoded (Mapbox marker URLs).
fn percent_encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// `ClipRRect(borderRadius: BorderRadius.circular(…), child: Image.network('https://api.mapbox.com/…', width: …,
/// height: …, fit: BoxFit.…))` on one line.
pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    // The URL's text, a value set from a variable (its ⚙) interpolated in it: `${…}` (`{{…}}` until written, as dart_str
    // reads the text typed).
    let var = |key: &str| crate::bindings::dart_value(g.project, p, key).map(|v| format!("\u{0}{v}\u{1}"));
    let style_id = match ws::text(p, k, "style").as_str() { "Dark" => "dark-v11", "Streets" => "streets-v12", "Outdoors" => "outdoors-v12", "Satellite" => "satellite-v9",
        "Detailed Satellite" => "satellite-streets-v12", _ => "light-v11" };
    // A coordinate emptied is the row's default.
    let coordinate = |key: &str| var(key).unwrap_or_else(|| Some(ws::text(p, k, key).trim().to_string()).filter(|s| !s.is_empty())
        .unwrap_or_else(|| ws::raw(&crate::model::WidgetProps::default(), k, key)));
    let (lat, lng) = (coordinate("lat"), coordinate("lng"));
    let marker_url = ws::text(p, k, "marker_url");
    let marker = if let Some(url) = crate::bindings::dart_value(g.project, p, "marker_url") {
        format!("url-\u{0}Uri.encodeComponent(({url}).toString().trim())\u{1}({lng},{lat})/")
    } else if !marker_url.trim().is_empty() {
        format!("url-{}({lng},{lat})/", percent_encode(marker_url.trim()))
    } else if let Some(c) = crate::bindings::dart_value(g.project, p, "marker_color") {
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
    // The picture's size in pixels (Mapbox: 1…1280): the number set, else worked out at run time from the share of the
    // screen (%), the screen (∞) or the variable.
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
    // The text typed as dart_str writes it, each variable as `${…}`.
    let text = |s: &str| { let quoted = dart_str(s); quoted[1..quoted.len() - 1].to_string() };
    let url = url.split('\u{0}').enumerate().map(|(i, part)| match part.split_once('\u{1}') {
        Some((expr, rest)) if i > 0 => format!("${{{expr}}}{}", text(rest)),
        _ => text(part),
    }).collect::<String>();
    // Cached: the device keeps the picture (CachedNetworkImage, cached_network_image).
    let image = if ws::on(p, k, "cached") { Call::new("CachedNetworkImage").inline(format!("imageUrl: '{url}'")) } else { Call::new("Image.network").inline(format!("'{url}'")) };
    let image = image
        .arg("width", width.unwrap_or_else(|| format!("{:.1}", p.width)))
        .arg("height", height.unwrap_or_else(|| format!("{:.1}", p.height)))
        .arg("fit", format!("BoxFit.{}", crate::codegen::fit_dart(&ws::text(p, k, "fit"))));
    let all = format!("{:.1}", g.number(p, "radius", ws::num(p, k, "radius")));
    Call::new("ClipRRect").one_line().arg("borderRadius", super::ff_rows::radius_dart(g, p, k, "radius", &all)).arg_call("child", image)
}

/// A static map without a Mapbox API Key shows no map: the canvas says so (« Please enter a valid API Key »), the
/// project's issues don't (38-staticmap: « No issues » with the key left empty).
fn rules(_: &crate::model::Project, _: &Node) -> Vec<(u8, String)> {
    vec![]
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `ClipRRect(borderRadius:) ›
/// Image.network(<Mapbox URL>, width:, height:, fit:)`, the size always written (the stored one when automatic): the
/// very picture the app loads (the URL `code()` writes, a variable's value read in the runtime), clipped to the radius.
/// Without a key the editor shows the original builder's message instead (`platform_paint`); the app, a picture that
/// doesn't load.
/// The picture's address in `code()`'s flat text, a variable's `${…}` as `{{…}}` (its value in the runtime, as a
/// text field reads it).
fn picture_url(call: &str) -> String {
    let after = |marker: &str| call.split_once(marker).map(|(_, rest)| rest.to_string());
    let url = after("Image.network('").or_else(|| after("imageUrl: '")).and_then(|rest| rest.split_once('\'').map(|(u, _)| u.to_string())).unwrap_or_default();
    url.replace("${", "{{").replace('}', "}}").replace("}}}}", "}}")
}

pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::model::ImageFit as Fit;
    let p = &n.props;
    let (w, h) = crate::layout::reserved::dims(cx, p);
    let (w, h) = (w.unwrap_or(p.width as f64), h.unwrap_or(p.height as f64));
    if cx.mode == crate::layout::Mode::Builder && crate::widget_specs::text(p, n.kind, "key").trim().is_empty() && !p.bindings.contains_key("key") {
        return crate::layout::reserved::painted_sized(cx, n, Some(w), Some(h), crate::layout::prim::LeafRule::Biggest);
    }
    let call = code(&Gen::new(cx.project), n).flat();
    let after = |marker: &str| call.split_once(marker).map(|(_, rest)| rest.to_string());
    let url = picture_url(&call);
    let radius = after("BorderRadius.circular(").and_then(|r| r.split_once(')').and_then(|(v, _)| v.trim().parse::<f64>().ok())).unwrap_or(0.0);
    let fit_name = after("fit: BoxFit.").map(|f| f.chars().take_while(|c| c.is_alphanumeric()).collect::<String>()).unwrap_or_else(|| "cover".into());
    let fit = [Fit::Cover, Fit::Contain, Fit::Fill, Fit::FitWidth, Fit::FitHeight, Fit::None, Fit::ScaleDown].into_iter().find(|f| f.dart() == fit_name).unwrap_or(Fit::Cover);
    crate::layout::reserved::image(cx, &url, Some(w), Some(h), fit, radius)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    /// A map whose picture fails to load (a wrong key: Mapbox answers 401) is, in the app in debug (the preview, T6),
    /// `Image`'s `_debugBuildErrorWidget`: the dark red Placeholder and the error's text in a FittedBox, instead of the
    /// picture's box; still loading, nothing (as `Image.network`); in the editor, the picture's box.
    #[test]
    fn a_map_that_fails_to_load_shows_the_image_error() {
        use crate::layout::Mode;
        let mut p = Project::blank("Static");
        let mut map = Node::new(Kind::StaticMap);
        map.props.spec.insert("key".into(), "pk.wrong".into());
        p.pages[0].root.children.push(map.clone());
        let url = super::picture_url(&super::code(&crate::codegen::Gen::new(&p), &map).flat());
        assert!(url.starts_with("https://api.mapbox.com/") && url.ends_with("access_token=pk.wrong"), "{url}");
        let rt = crate::canvas::editor_runtime(&p);
        let ctx = egui::Context::default();
        crate::media::preset(&ctx, &url, crate::media::ImageState::Loading);
        let (_, _, names) = crate::layout::built_in(&ctx, &p, &rt, Mode::Exact);
        assert!(names.contains(&"RenderImage") && !names.contains(&"Placeholder"), "{names:?}");
        crate::media::preset(&ctx, &url, crate::media::ImageState::Error("Could not download image.".into()));
        let (texts, _, names) = crate::layout::built_in(&ctx, &p, &rt, Mode::Exact);
        assert!(names.contains(&"Placeholder") && names.contains(&"FittedBox") && !names.contains(&"RenderImage"), "{names:?}");
        assert_eq!(texts, ["Could not download image."]);
        let (_, _, names) = crate::layout::built_in(&ctx, &p, &rt, Mode::Builder);
        assert!(!names.contains(&"Placeholder"), "{names:?}");
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::StaticMap).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["mapStyle"]["choices"], &props["apiKey"]["bindable"]), (&json!(["light", "dark", "outdoors", "streets", "satellite", "detailedSatellite"]), &json!("key")));
    }

    /// The agent's key, location, style, numbers and marker reach the Mapbox URL; null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Static");
        let map = Node::new(Kind::StaticMap);
        let id = map.id;
        p.pages[0].root.children.push(map);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "apiKey": "pk.abc", "lat": 48.856613, "lng": 2.352222, "mapStyle": "streets", "zoom": 14, "tilt": 30, "rotation": 45, "markerColor": "#FF0000",
            "borderRadius": 12, "fit": "contain", "cached": true })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ClipRRect(borderRadius: BorderRadius.circular(12.0), child: CachedNetworkImage(imageUrl: 'https://api.mapbox.com/styles/v1/mapbox/streets-v12/static/\
            pin-s+ff0000(2.352222,48.856613)/2.352222,48.856613,14,45,30/300x300@2x?access_token=pk.abc', width: 300.0, height: 300.0, fit: BoxFit.contain)),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["markerColor"], &view["props"]["lat"]), (&json!("#FF0000"), &json!(48.856613)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "markerUrl": "https://example.com/pin.png" })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("/static/url-https%3A%2F%2Fexample.com%2Fpin.png(2.352222,48.856613)/2.352222,48.856613,"));
        set(&mut p, json!({ "apiKey": null, "lat": null, "lng": null, "mapStyle": null, "zoom": null, "tilt": null, "rotation": null, "markerColor": null, "markerUrl": null,
            "borderRadius": null, "fit": null, "cached": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/\
            styles/v1/mapbox/light-v11/static/-79.891704,9.341465,12,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),"));
        let e = set(&mut p, json!({ "lat": "north" })).unwrap_err();
        assert!(e.contains("\"lat\" can't be \"north\""), "{e}");
    }

    /// Variables on the key, location, zoom, rotation, tilt, marker colour and URL are interpolated in the URL; a size in %,
    /// ∞ or from a variable gives the URL's pixels at run time; an emptied latitude is the default one; no key: no issue (the canvas says it).
    #[test]
    fn variables_sizes_and_key_reach_the_url() {
        use crate::model::{SizeMode, VarType, Variable};
        let mut p = Project::blank("Static");
        for (name, ty) in [("value", VarType::Double), ("token", VarType::String), ("tint", VarType::Color)] { p.app_state.push(Variable::new(name, ty, "")); }
        let bind = |n: &mut Node, key: &str, name: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name })).unwrap()); };
        let mut map = Node::new(Kind::StaticMap);
        for (key, name) in [("key", "token"), ("lat", "value"), ("zoom", "value"), ("rotation", "value"), ("tilt", "value"), ("marker_color", "tint"), ("height", "value")] { bind(&mut map, key, name); }
        map.props.width = 80.0;
        map.props.spec.insert("width_unit".into(), "%".into());
        let mut plain = Node::new(Kind::StaticMap);
        plain.props.spec.insert("lat".into(), String::new());
        plain.props.width_mode = SizeMode::Fill;
        let mut url = Node::new(Kind::StaticMap);
        bind(&mut url, "marker_url", "token");
        url.props.spec.insert("key".into(), "pk".into());
        p.pages[0].root.children.extend([map, plain, url]);
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/pin-s+${(tint).toARGB32().toRadixString(16).padLeft(8, '0').substring(2)}\
            (-79.891704,$value)/-79.891704,$value,$value,$value,$value/\
            ${(MediaQuery.sizeOf(context).width * 0.80).clamp(1, 1280).toInt()}x${((value).toDouble()).clamp(1, 1280).toInt()}@2x?access_token=$token', \
            width: MediaQuery.sizeOf(context).width * 0.80, height: (value).toDouble(), fit: BoxFit.cover)),"), "{code}");
        assert!(code.contains("static/-79.891704,9.341465,12,0,0/${MediaQuery.sizeOf(context).width.clamp(1, 1280).toInt()}x300@2x?access_token=', width: double.infinity, height: 300.0,"), "{code}");
        assert!(code.contains("static/url-${Uri.encodeComponent((token).toString().trim())}(-79.891704,9.341465)/-79.891704,9.341465,12,0,0/300x300@2x?access_token=pk',"), "{code}");
        let issues: Vec<_> = p.pages[0].root.children.iter().map(|n| super::rules(&p, n).len()).collect();
        assert_eq!(issues, [0, 0, 0]);
    }
}
