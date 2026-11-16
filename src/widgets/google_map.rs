//! GoogleMap in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): FFGoogleMap (a helper class of
//! flutter_flow_widgets.dart over google_maps_flutter, its controller kept in the helper's own state) with the map
//! type and style (the original's styles, `kFFMapStyles`), the centre, the zoom, the gestures and controls, and the
//! markers: LatLngs typed ("lat, lng" per line), an app state LatLng variable or list, or an app state data type
//! variable (or list) read through its first LatLng field (`ffLatLngOf` of lat_lng.dart). The helper class, its imports,
//! the package and lat_lng.dart stay in codegen.rs (`PACKAGES`, `widgets_file`, `all_files`); the Google Map action is
//! in actions.rs; the API keys (`maps.*` settings) aren't read by the export. Its rows are spec rows (`ROWS`); the
//! widget's Width and Height are its stored `width` / `height` (the size pair, ⚙ "width" / "height"), common stored
//! fields with no row in this section.
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): Document markers give none; the ⚙ of the marker sources, of the centre,
//! of the zoom, of Show Compass aren't exported, nor Marker Icon and Update Page On Map Move; a zoom that isn't exact
//! in 32 bits is written with its noise (11.3: 11.300000190734863).

use super::panel::{spec_rows, Editor, Row};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{camel, dart_str, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, Project, Props, VarType};
use crate::widget_specs::{h, r, F, R};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::GoogleMap,
    description: "A Google map (FFGoogleMap, over google_maps_flutter): its type and style, centre and zoom, gestures and controls, and markers typed as \"lat, lng\" \
        lines or read from an app state LatLng or data type variable (named in the marker source). Width and Height are the widget's stored width / height.",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

/// The Google Map rows (right/strips/googlemap), drawn by right::spec_ui.
pub(crate) static ROWS: &[R] = &[
    r("Num Markers", "markers", F::Choice(&["Multiple", "Single", "None"], "None")),
    r("Marker Type", "marker_type", F::Choice(&["Document", "LatLng", "Data Type"], "Document")).when("markers!=None"),
    r("Marker Document", "marker_document", F::Text("")).when("markers=Single&marker_type=Document"),
    r("Marker LatLng", "marker_latlng", F::Text("")).when("markers=Single&marker_type=LatLng"),
    r("Marker Data Type", "marker_data", F::Text("")).when("markers=Single&marker_type=Data Type"),
    r("Marker Documents", "marker_documents", F::Long("")).when("markers=Multiple&marker_type=Document"),
    r("Marker LatLngs", "marker_latlngs", F::Long("")).when("markers=Multiple&marker_type=LatLng"),
    r("Marker Data Types", "marker_datas", F::Long("")).when("markers=Multiple&marker_type=Data Type"),
    r("Marker Icon", "marker_icon", F::Choice(&["Default", "Asset"], "Default")),
    r("Marker Color", "marker_color", F::Choice(&["Violet", "Red", "Orange", "Yellow", "Green", "Cyan", "Azure", "Blue", "Magenta", "Rose"], "Violet")),
    r("Map Type", "map_type", F::Choice(&["Roadmap", "Satellite", "Terrain", "Hybrid"], "Roadmap")),
    r("Map Style", "map_style", F::Choice(&["Standard", "Silver", "Retro", "Dark", "Night", "Aubergine"], "Standard")),
    h("Initial Map Center (Lat, Lng)", "lat", F::Dec("13.106061")), h(" ", "lng", F::Dec("-59.613158")),
    r("Initial Map Zoom", "zoom", F::Num(14.0)),
    r("Allow Interacting with the Map", "interact", F::Switch(true)),
    r("Allow Zooming the Map", "zooming", F::Switch(true)),
    r("Show Zoom Buttons on the Map", "zoom_buttons", F::Switch(true)),
    r("Map Takes Gesture Preference", "gestures", F::Switch(false)),
    r("Show User Location", "user_location", F::Switch(false)),
    r("Show Compass", "compass", F::Switch(false)),
    r("Show Map Toolbar", "toolbar", F::Switch(false)),
    r("Show Traffic on Map", "traffic", F::Switch(false)),
    r("Center Map on Marker Tap", "center_tap", F::Switch(true)),
    r("Update Page On Map Move", "update_move", F::Switch(false)),
];

/// Num Markers, Marker Type, Marker Icon, Marker Color, Map Type and Map Style (label, the agent's name).
const NUM_MARKERS: &[(&str, &str)] = &[("Multiple", "multiple"), ("Single", "single"), ("None", "none")];
const MARKER_TYPES: &[(&str, &str)] = &[("Document", "document"), ("LatLng", "latLng"), ("Data Type", "dataType")];
const MARKER_ICONS: &[(&str, &str)] = &[("Default", "default"), ("Asset", "asset")];
const HUES: &[(&str, &str)] = &[("Violet", "violet"), ("Red", "red"), ("Orange", "orange"), ("Yellow", "yellow"), ("Green", "green"), ("Cyan", "cyan"), ("Azure", "azure"),
    ("Blue", "blue"), ("Magenta", "magenta"), ("Rose", "rose")];
const MAP_TYPES: &[(&str, &str)] = &[("Roadmap", "normal"), ("Satellite", "satellite"), ("Terrain", "terrain"), ("Hybrid", "hybrid")];
const MAP_STYLES: &[(&str, &str)] = &[("Standard", "standard"), ("Silver", "silver"), ("Retro", "retro"), ("Dark", "dark"), ("Night", "night"), ("Aubergine", "aubergine")];

static PROPS: [PropSpec; 25] = [
    spec_prop!("numMarkers", "Num Markers", PropType::Choice(&["multiple", "single", "none"]), SpecValue::Choice(NUM_MARKERS), "markers", None,
        "how many markers: none, a single one or several; null: none"),
    spec_prop!("markerType", "Marker Type", PropType::Choice(&["document", "latLng", "dataType"]), SpecValue::Choice(MARKER_TYPES), "marker_type", None,
        "where the markers come from: Firestore documents (none exported), LatLngs, or a data type's LatLng field; null: document"),
    spec_prop!("markerDocument", "Marker Document", PropType::Text, SpecValue::Text, "marker_document", Some("marker_document"),
        "a single Document marker; null: none; not exported (nor its ⚙)"),
    spec_prop!("markerLatLng", "Marker LatLng", PropType::Text, SpecValue::Text, "marker_latlng", Some("marker_latlng"),
        "a single LatLng marker: \"lat, lng\", or the name of an app state LatLng variable; null: none; its ⚙ isn't exported"),
    spec_prop!("markerDataType", "Marker Data Type", PropType::Text, SpecValue::Text, "marker_data", Some("marker_data"),
        "a single Data Type marker: the name of an app state data type variable (its first LatLng field); null: none; its ⚙ isn't exported"),
    spec_prop!("markerDocuments", "Marker Documents", PropType::Text, SpecValue::Text, "marker_documents", Some("marker_documents"),
        "several Document markers, one a line; null: none; not exported (nor its ⚙)"),
    spec_prop!("markerLatLngs", "Marker LatLngs", PropType::Text, SpecValue::Text, "marker_latlngs", Some("marker_latlngs"),
        "several LatLng markers: \"lat, lng\" a line (lines that aren't one are left out), or the name of an app state LatLng list; null: none; its ⚙ isn't exported"),
    spec_prop!("markerDataTypes", "Marker Data Types", PropType::Text, SpecValue::Text, "marker_datas", Some("marker_datas"),
        "several Data Type markers: the name of an app state list of a data type (its first LatLng field); null: none; its ⚙ isn't exported"),
    spec_prop!("markerIcon", "Marker Icon", PropType::Choice(&["default", "asset"]), SpecValue::Choice(MARKER_ICONS), "marker_icon", None, "null: default; not exported"),
    spec_prop!("markerHue", "Marker Color", PropType::Choice(&["violet", "red", "orange", "yellow", "green", "cyan", "azure", "blue", "magenta", "rose"]), SpecValue::Choice(HUES),
        "marker_color", None, "the markers' colour (BitmapDescriptor.hue<Name>); null: violet"),
    spec_prop!("mapType", "Map Type", PropType::Choice(&["normal", "satellite", "terrain", "hybrid"]), SpecValue::Choice(MAP_TYPES), "map_type", None,
        "MapType (normal: Roadmap); null: normal"),
    // Not `style`: the stored one is a text style.
    spec_prop!("mapStyle", "Map Style", PropType::Choice(&["standard", "silver", "retro", "dark", "night", "aubergine"]), SpecValue::Choice(MAP_STYLES), "map_style", None,
        "one of the original's styles (FFGoogleMap's style); null: standard (none)"),
    spec_prop!("lat", "Initial Map Center (Lat, Lng)", PropType::Number, SpecValue::Decimal, "lat", Some("lat"),
        "the centre's latitude, kept as written; null, \"\" or not a number: 13.106061; its ⚙ isn't exported"),
    spec_prop!("lng", "Initial Map Center (Lat, Lng)", PropType::Number, SpecValue::Decimal, "lng", Some("lng"),
        "the centre's longitude, kept as written; null, \"\" or not a number: -59.613158; its ⚙ isn't exported"),
    spec_prop!("zoom", "Initial Map Zoom", PropType::Number, SpecValue::Number, "zoom", Some("zoom"), "null: 14; \"\": 0; its ⚙ isn't exported"),
    spec_prop!("interactive", "Allow Interacting with the Map", PropType::Bool, SpecValue::Bool, "interact", None, "scroll, rotate and tilt gestures; null: on"),
    spec_prop!("zooming", "Allow Zooming the Map", PropType::Bool, SpecValue::Bool, "zooming", None,
        "zoom gestures (while interactive); null: on (the panel has no ⚙ for it; the export reads one)"),
    spec_prop!("zoomButtons", "Show Zoom Buttons on the Map", PropType::Bool, SpecValue::Bool, "zoom_buttons", None,
        "null: on (the panel has no ⚙ for it; the export reads one)"),
    spec_prop!("gesturePreference", "Map Takes Gesture Preference", PropType::Bool, SpecValue::Bool, "gestures", None,
        "the map takes the gestures before a scrolling parent; null: off (the panel has no ⚙ for it; the export reads one)"),
    spec_prop!("myLocation", "Show User Location", PropType::Bool, SpecValue::Bool, "user_location", Some("user_location"), "null: off"),
    spec_prop!("compass", "Show Compass", PropType::Bool, SpecValue::Bool, "compass", Some("compass"), "null: off; its ⚙ isn't exported"),
    spec_prop!("toolbar", "Show Map Toolbar", PropType::Bool, SpecValue::Bool, "toolbar", None, "null: off (the panel has no ⚙ for it; the export reads one)"),
    spec_prop!("traffic", "Show Traffic on Map", PropType::Bool, SpecValue::Bool, "traffic", Some("traffic"), "null: off"),
    spec_prop!("centerOnMarkerTap", "Center Map on Marker Tap", PropType::Bool, SpecValue::Bool, "center_tap", Some("center_tap"), "null: on"),
    spec_prop!("updatePageOnMapMove", "Update Page On Map Move", PropType::Bool, SpecValue::Bool, "update_move", None, "null: off; not exported"),
];

/// The Google Map section: its rows.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(spec_rows))];

/// The LatLng markers typed in the marker source (widget_specs.rs before the registry) ("lat, lng" a line, in range), by Num Markers and Marker Type: the
/// first one only for a single marker.
pub fn map_markers(p: &Props) -> Vec<(f64, f64)> {
    use crate::widget_specs::text;
    let k = Kind::GoogleMap;
    if text(p, k, "marker_type") != "LatLng" { return vec![]; }
    let source = match text(p, k, "markers").as_str() { "Single" => text(p, k, "marker_latlng"), "Multiple" => text(p, k, "marker_latlngs"), _ => return vec![] };
    source.lines().filter_map(|line| {
        let (lat, lng) = line.split_once(',')?;
        let (lat, lng) = (lat.trim().parse::<f64>().ok()?, lng.trim().parse::<f64>().ok()?);
        ((-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lng)).then_some((lat, lng))
    }).take(if text(p, k, "markers") == "Single" { 1 } else { usize::MAX }).collect()
}

/// The markers as a List<LatLng> expression: typed coordinates, an app state LatLng variable, or an app state data type
/// variable's first LatLng field.
fn markers_code(project: &Project, p: &Props) -> String {
    use crate::widget_specs as ws;
    let k = Kind::GoogleMap;
    let literal = || format!("[{}]", map_markers(p).iter().map(|(lat, lng)| format!("LatLng({lat:?}, {lng:?})")).collect::<Vec<_>>().join(", "));
    let multiple = ws::text(p, k, "markers") == "Multiple";
    let source = match (ws::text(p, k, "marker_type").as_str(), multiple) {
        ("LatLng", false) => ws::text(p, k, "marker_latlng"),
        ("LatLng", true) => ws::text(p, k, "marker_latlngs"),
        ("Data Type", false) => ws::text(p, k, "marker_data"),
        ("Data Type", true) => ws::text(p, k, "marker_datas"),
        _ => return "<LatLng>[]".into(),
    };
    if ws::text(p, k, "markers") == "None" { return "<LatLng>[]".into(); }
    let Some(var) = project.app_state.iter().find(|v| v.name == source.trim()) else { return literal() };
    let name = camel(&var.name);
    match var.ty {
        VarType::LatLng if var.is_list => format!("FFAppState().{name}"),
        VarType::LatLng => format!("[FFAppState().{name}]"),
        VarType::DataType => {
            let Some(field) = project.data_types.iter().find(|d| d.name == var.data_type).and_then(|d| d.fields.iter().find(|f| f.ty == VarType::LatLng && !f.is_list)) else { return "<LatLng>[]".into() };
            let read = format!("ffLatLngOf(e is Map ? e[{}] : e.{})", crate::localization::dart_string(&field.name), camel(&field.name));
            if var.is_list { format!("(FFAppState().{name} as List).map((e) => {read}).whereType<LatLng>().toList()") }
            else { format!("[FFAppState().{name}].map((e) => {read}).whereType<LatLng>().toList()") }
        }
        _ => literal(),
    }
}

/// `FFGoogleMap(lat: …, lng: …, zoom: …, mapType: …, style: …, width: …, height: …, interactive: …, zooming: …,
/// zoomButtons: …, gesturePreference: …, myLocation: …, compass: …, toolbar: …, traffic: …, markers: …, markerHue: …,
/// centerOnMarkerTap: …)` on one line.
pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let num = |key: &str, d: f64| ws::text(p, k, key).trim().parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(d);
    let map_type = match ws::text(p, k, "map_type").as_str() { "Satellite" => "satellite", "Terrain" => "terrain", "Hybrid" => "hybrid", _ => "normal" };
    let style = match ws::text(p, k, "map_style").as_str() { "Standard" | "" => "null".to_string(), s => dart_str(s) };
    let w = g.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
    let h = g.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into());
    // Markers: the LatLng ones, coloured with the marker colour's hue.
    let hue = match ws::text(p, k, "marker_color").as_str() {
        "Red" => "hueRed", "Orange" => "hueOrange", "Yellow" => "hueYellow", "Green" => "hueGreen", "Cyan" => "hueCyan",
        "Azure" => "hueAzure", "Blue" => "hueBlue", "Magenta" => "hueMagenta", "Rose" => "hueRose", _ => "hueViolet",
    };
    Call::new("FFGoogleMap")
        .one_line()
        .arg("lat", format!("{:?}", num("lat", 13.106061)))
        .arg("lng", format!("{:?}", num("lng", -59.613158)))
        .arg("zoom", format!("{:?}", ws::num(p, k, "zoom") as f64))
        .arg("mapType", format!("MapType.{map_type}"))
        .arg("style", style)
        .arg("width", w)
        .arg("height", h)
        .arg("interactive", ws::on(p, k, "interact").to_string())
        .arg("zooming", g.spec_on(p, k, "zooming"))
        .arg("zoomButtons", g.spec_on(p, k, "zoom_buttons"))
        .arg("gesturePreference", g.spec_on(p, k, "gestures"))
        .arg("myLocation", g.spec_on(p, k, "user_location"))
        .arg("compass", ws::on(p, k, "compass").to_string())
        .arg("toolbar", g.spec_on(p, k, "toolbar"))
        .arg("traffic", g.spec_on(p, k, "traffic"))
        .arg("markers", markers_code(g.project, p))
        .arg("markerHue", format!("BitmapDescriptor.{hue}"))
        .arg("centerOnMarkerTap", g.spec_on(p, k, "center_tap"))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::GoogleMap).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["mapType"]["choices"], &props["markerLatLngs"]["bindable"]), (&json!(["normal", "satellite", "terrain", "hybrid"]), &json!("marker_latlngs")));
        assert_eq!(props["lat"]["type"], json!("number"));
    }

    /// The agent's markers, map type, style, centre and switches reach FFGoogleMap; a coordinate keeps all its digits;
    /// null gives the rows' defaults back.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Map");
        let map = Node::new(Kind::GoogleMap);
        let id = map.id;
        p.pages[0].root.children.push(map);
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "numMarkers": "multiple", "markerType": "latLng", "markerLatLngs": "48.856613, 2.352222\n51.5, -0.12", "mapType": "hybrid", "mapStyle": "night",
            "lat": 48.856613, "lng": 2.352222, "zoom": 11, "interactive": false, "compass": true, "markerHue": "azure", "centerOnMarkerTap": false })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FFGoogleMap(lat: 48.856613, lng: 2.352222, zoom: 11.0, mapType: MapType.hybrid, style: 'Night', width: double.infinity, height: 250.0, \
            interactive: false, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: true, toolbar: false, traffic: false, \
            markers: [LatLng(48.856613, 2.352222), LatLng(51.5, -0.12)], markerHue: BitmapDescriptor.hueAzure, centerOnMarkerTap: false),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["lat"], &view["props"]["mapType"]), (&json!(48.856613), &json!("hybrid")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "numMarkers": null, "markerType": null, "markerLatLngs": null, "mapType": null, "mapStyle": null, "lat": null, "lng": null, "zoom": null,
            "interactive": null, "compass": null, "markerHue": null, "centerOnMarkerTap": null })).unwrap();
        assert!(crate::codegen::page_file(&p, &p.pages[0]).text.contains("FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, \
            width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, \
            traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),"));
        let e = set(&mut p, json!({ "mapType": "space" })).unwrap_err();
        assert!(e.contains("\"mapType\" is one of normal, satellite, terrain, hybrid"), "{e}");
    }
}
