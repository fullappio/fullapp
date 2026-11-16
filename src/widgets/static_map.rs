//! StaticMap in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): a Mapbox Static Images picture
//! (Image.network in a ClipRRect) whose URL is built from the panel: the style, a marker (an image URL, else a pin of
//! the marker colour), the location, zoom, rotation and tilt, the stored size (clamped to Mapbox's 1…1280) and the API
//! key. No package or helper class. Its rows are spec rows (`ROWS`); Width and Height are the widget's own stored
//! `width` / `height` (the size pair), common stored fields.
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): the size is exported as the stored numbers (in % or ∞ too) and its ⚙
//! isn't read; a variable on the zoom, rotation or tilt is written into the URL's text; the ⚙ of the key, the
//! location, the marker colour and URL aren't exported, nor Cached.

use super::panel::{spec_rows, Editor, Row};
use super::video_player::{FITS, FIT_NAMES};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{dart_str, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node};
use crate::widget_specs::{h, head, r, F, R};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::StaticMap,
    description: "A static map picture from Mapbox (Image.network of a Static Images URL in a ClipRRect): the API key, location, style, zoom, tilt, rotation, a \
        marker (a colour or an image URL), the corners and box fit. Width and Height are the widget's stored width / height (the picture's size in pixels).",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

/// The Static Map rows (right/strips/staticmap), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("Mapbox API Key", "key", F::Text("")),
    r("Get it from mapbox.com", "", F::Note),
    h("Location (Lat, Lng)", "lat", F::Dec("9.341465")), h(" ", "lng", F::Dec("-79.891704")),
    r("Map Style", "style", F::Choice(&["Light", "Dark", "Streets", "Outdoors", "Satellite"], "Light")),
    h("Map Zoom", "zoom", F::Int(12)), h("Map Tilt", "tilt", F::Num(0.0)),
    h("Map Rotation", "rotation", F::Num(0.0)),
    h("Map Marker Color", "marker_color", F::Color("")),
    r("Map Marker URL", "marker_url", F::Text("")),
    r("Marker will not be resized from URL", "", F::Note),
    head("Static Map Image"),
    r("", "", F::Size),
    r("Border Radius", "radius", F::Num(0.0)),
    r("Cached", "cached", F::Switch(false)),
    r("Box Fit", "fit", F::Fit("Cover")),
];

/// Map Style (label, the agent's name).
const STYLES: &[(&str, &str)] = &[("Light", "light"), ("Dark", "dark"), ("Streets", "streets"), ("Outdoors", "outdoors"), ("Satellite", "satellite")];

static PROPS: [PropSpec; 12] = [
    spec_prop!("apiKey", "Mapbox API Key", PropType::Text, SpecValue::Text, "key", Some("key"), "the access token (trimmed); null: none; its ⚙ isn't exported"),
    spec_prop!("lat", "Location (Lat, Lng)", PropType::Number, SpecValue::Decimal, "lat", Some("lat"), "the latitude, kept as written; null: 9.341465; its ⚙ isn't exported"),
    spec_prop!("lng", "Location (Lat, Lng)", PropType::Number, SpecValue::Decimal, "lng", Some("lng"), "the longitude, kept as written; null: -79.891704; its ⚙ isn't exported"),
    // Not `style`: the stored one is a text style.
    spec_prop!("mapStyle", "Map Style", PropType::Choice(&["light", "dark", "streets", "outdoors", "satellite"]), SpecValue::Choice(STYLES), "style", None,
        "the Mapbox style; null: light"),
    spec_prop!("zoom", "Map Zoom", PropType::Number, SpecValue::Number, "zoom", Some("zoom"), "null: 12; a variable is written into the URL's text"),
    spec_prop!("tilt", "Map Tilt", PropType::Number, SpecValue::Number, "tilt", Some("tilt"), "the pitch in degrees; null: 0; a variable is written into the URL's text"),
    spec_prop!("rotation", "Map Rotation", PropType::Number, SpecValue::Number, "rotation", Some("rotation"), "the bearing in degrees; null: 0; a variable is written into the URL's text"),
    spec_prop!("markerColor", "Map Marker Color", PropType::Color, SpecValue::Color, "marker_color", Some("marker_color"),
        "a pin of this colour at the location (a theme colour as the theme's light value); null or \"\": no pin; its ⚙ isn't exported"),
    spec_prop!("markerUrl", "Map Marker URL", PropType::Text, SpecValue::Text, "marker_url", Some("marker_url"),
        "an image marker at the location, before the colour; null: none; its ⚙ isn't exported"),
    // Not `radius`: the stored one is another field.
    spec_prop!("borderRadius", "Border Radius", PropType::Number, SpecValue::Number, "radius", Some("radius"), "the picture's corners (BorderRadius.circular); null or \"\": 0"),
    spec_prop!("cached", "Cached", PropType::Bool, SpecValue::Bool, "cached", None, "null: off; not exported"),
    spec_prop!("fit", "Box Fit", PropType::Choice(FIT_NAMES), SpecValue::Choice(FITS), "fit", None, "the picture's BoxFit; null: cover"),
];

/// The Static Map section: its rows.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(spec_rows))];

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
    let style_id = match ws::text(p, k, "style").as_str() { "Dark" => "dark-v11", "Streets" => "streets-v12", "Outdoors" => "outdoors-v12", "Satellite" => "satellite-v9", _ => "light-v11" };
    let (lat, lng) = (ws::text(p, k, "lat").trim().to_string(), ws::text(p, k, "lng").trim().to_string());
    let marker_url = ws::text(p, k, "marker_url");
    let marker = if !marker_url.trim().is_empty() {
        format!("url-{}({lng},{lat})/", percent_encode(marker_url.trim()))
    } else {
        match ws::color(p, k, "marker_color") {
            ColorRef::None => String::new(),
            c => {
                let v = match &c { ColorRef::Custom(v) => *v, ColorRef::Theme(name) => g.project.theme.color(name, false), ColorRef::None => [0, 0, 0, 255] };
                format!("pin-s+{:02x}{:02x}{:02x}({lng},{lat})/", v[0], v[1], v[2])
            }
        }
    };
    let (w, h) = (p.width.clamp(1.0, 1280.0) as i64, p.height.clamp(1.0, 1280.0) as i64);
    let url = format!("https://api.mapbox.com/styles/v1/mapbox/{style_id}/static/{marker}{lng},{lat},{},{},{}/{w}x{h}@2x?access_token={}",
        g.number(p, "zoom", ws::num(p, k, "zoom")), g.number(p, "rotation", ws::num(p, k, "rotation")), g.number(p, "tilt", ws::num(p, k, "tilt")), ws::text(p, k, "key").trim());
    let image = Call::new("Image.network")
        .inline(dart_str(&url))
        .arg("width", format!("{:.1}", p.width))
        .arg("height", format!("{:.1}", p.height))
        .arg("fit", format!("BoxFit.{}", crate::codegen::fit_dart(&ws::text(p, k, "fit"))));
    Call::new("ClipRRect").one_line().arg("borderRadius", format!("BorderRadius.circular({:.1})", g.number(p, "radius", ws::num(p, k, "radius")))).arg_call("child", image)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::StaticMap).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["mapStyle"]["choices"], &props["apiKey"]["bindable"]), (&json!(["light", "dark", "streets", "outdoors", "satellite"]), &json!("key")));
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
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/streets-v12/static/\
            pin-s+ff0000(2.352222,48.856613)/2.352222,48.856613,14,45,30/300x300@2x?access_token=pk.abc', width: 300.0, height: 300.0, fit: BoxFit.contain)),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["markerColor"], &view["props"]["lat"]), (&json!("#FF0000"), &json!(48.856613)));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "markerUrl": "https://example.com/pin.png" })).unwrap();
        assert!(crate::codegen::page_file(&p, &p.pages[0]).text.contains("/static/url-https%3A%2F%2Fexample.com%2Fpin.png(2.352222,48.856613)/2.352222,48.856613,"));
        set(&mut p, json!({ "apiKey": null, "lat": null, "lng": null, "mapStyle": null, "zoom": null, "tilt": null, "rotation": null, "markerColor": null, "markerUrl": null,
            "borderRadius": null, "fit": null, "cached": null })).unwrap();
        assert!(crate::codegen::page_file(&p, &p.pages[0]).text.contains("ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/\
            styles/v1/mapbox/light-v11/static/-79.891704,9.341465,12,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),"));
        let e = set(&mut p, json!({ "lat": "north" })).unwrap_err();
        assert!(e.contains("\"lat\" can't be \"north\""), "{e}");
    }
}
