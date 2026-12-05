use crate::core::bindings::BindingDart;
use crate::export::codegen::{Gen, camel, dart_str};
use crate::core::dart::Call;
use crate::core::model::{Kind, Node, Project, VarType, WidgetProps};
use crate::editor::property::widget_specs::{F, R, h, r};
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::GoogleMap,
    label: "GoogleMap",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: Some("Google Map"),
    packages: &["google_maps_flutter"],
    stored: &[],
    description: "A Google map («google_map», over google_maps_flutter): its type and style, centre and zoom, gestures and controls, and markers typed as \"lat, lng\" \
        lines or read from an app state LatLng or data type variable (named in the marker source). Width and Height are the widget's stored width / height.",
    props: &PROPS,
    rules,
    icon: super::WidgetIcon::new("material", '\u{f1ae}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Center Map on Marker Tap", "Map Takes Gesture Preference", "Show Compass", "Show Map Toolbar", "Show Traffic on Map", "Show User Location"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    p.width_mode = SizeMode::Fill;
    p.height_mode = SizeMode::Fixed;
    p.height = 250.0;
    *p.radius_mut() = 0.0;
    *p.value_mut() = 12.0;
    *p.color_mut() = ColorRef::theme("Error");
    p.flex = 1;
}

pub static ROWS: &[R] = &[
    r("Num Markers", "markers", F::Choice(&["Multiple", "Single", "None"], "None")),
    r("Marker Type", "marker_type", F::Choice(&["Document", "LatLng", "Data Type"], "Document")).when("markers!=None"),
    r("Marker Document", "marker_document", F::Long("")).when("markers=Single&marker_type=Document"),
    r("Marker LatLng", "marker_latlng", F::Text("")).when("markers=Single&marker_type=LatLng"),
    r("Marker Data Type", "marker_data", F::Text("")).when("markers=Single&marker_type=Data Type"),
    r("Marker Documents", "marker_documents", F::Long("")).when("markers=Multiple&marker_type=Document"),
    r("Marker LatLngs", "marker_latlngs", F::Long("")).when("markers=Multiple&marker_type=LatLng"),
    r("Marker Data Types", "marker_datas", F::Long("")).when("markers=Multiple&marker_type=Data Type"),
    r("Marker Icon", "marker_icon", F::Choice(&["Default", "Image"], "Default")),
    r("Marker Image", "marker_image", F::Text("")).when("marker_icon!=Default"),
    r("Marker Color", "marker_color", F::Choice(&["Red", "Orange", "Yellow", "Green", "Cyan", "Azure", "Blue", "Violet", "Magenta", "Rose"], "Violet")),
    r("Map Type", "map_type", F::Choice(&["Roadmap", "Terrain", "Hybrid", "Satellite"], "Roadmap")),
    r("Map Style", "map_style", F::Choice(&["Standard", "Dark", "Night", "Silver", "Aubergine", "Retro"], "Standard")),
    h("Initial Map Center (Lat, Lng)", "lat", F::Dec("13.106061")), h(" ", "lng", F::Dec("-59.613158")),
    h("Initial Map Zoom", "zoom", F::Num(14.0)),
    r("Allow Interacting with the Map", "interact", F::Switch(true)),
    r("Allow Zooming the Map", "zooming", F::Switch(true)).when("interact"),
    r("Show Zoom Buttons on the Map", "zoom_buttons", F::Switch(true)).when("interact&zooming"),
    r("Map Takes Gesture Preference", "gestures", F::Switch(false)).when("interact&zooming"),
    r("Show User Location", "user_location", F::Switch(false)),
    r("Show Compass", "compass", F::Switch(false)),
    r("Show Map Toolbar", "toolbar", F::Switch(false)),
    r("Show Traffic on Map", "traffic", F::Switch(false)),
    r("Center Map on Marker Tap", "center_tap", F::Switch(true)),
    r("Update Page On Map Move", "update_move", F::Switch(false)),
];

const NUM_MARKERS: &[(&str, &str)] = &[("Multiple", "multiple"), ("Single", "single"), ("None", "none")];

const MARKER_TYPES: &[(&str, &str)] = &[("Document", "document"), ("LatLng", "latLng"), ("Data Type", "dataType")];

const MARKER_ICONS: &[(&str, &str)] = &[("Default", "default"), ("Image", "asset")];

const HUES: &[(&str, &str)] = &[("Red", "red"), ("Orange", "orange"), ("Yellow", "yellow"), ("Green", "green"), ("Cyan", "cyan"), ("Azure", "azure"),
    ("Blue", "blue"), ("Violet", "violet"), ("Magenta", "magenta"), ("Rose", "rose")];

const MAP_TYPES: &[(&str, &str)] = &[("Roadmap", "normal"), ("Terrain", "terrain"), ("Hybrid", "hybrid"), ("Satellite", "satellite")];

const MAP_STYLES: &[(&str, &str)] = &[("Standard", "standard"), ("Dark", "dark"), ("Night", "night"), ("Silver", "silver"), ("Aubergine", "aubergine"), ("Retro", "retro")];

static PROPS: [PropSpec; 26] = [
    spec_prop!("numMarkers", "Num Markers", PropType::Choice(&["multiple", "single", "none"]), SpecValue::Choice(NUM_MARKERS), "markers", None,
        "how many markers: none, a single one or several; null: none"),
    spec_prop!("markerType", "Marker Type", PropType::Choice(&["document", "latLng", "dataType"]), SpecValue::Choice(MARKER_TYPES), "marker_type", None,
        "where the markers come from: Firestore documents (their collection's first LatLng field), LatLngs, or a data type's LatLng field; null: document"),
    spec_prop!("markerDocument", "Marker Document", PropType::Text, SpecValue::Text, "marker_document", Some("marker_document"),
        "a single Document marker: only its ⚙ is read (as the original, a variable): a Firestore document (a Document from Reference or single Query Collection \
        Backend Query, a generated child's item of one, a Document variable); a typed text isn't read"),
    spec_prop!("markerLatLng", "Marker LatLng", PropType::Text, SpecValue::Text, "marker_latlng", Some("marker_latlng"),
        "a single LatLng marker: \"lat, lng\", or the name of an app state LatLng variable; null: none; its ⚙: a LatLng (or \"lat, lng\" text) variable"),
    spec_prop!("markerDataType", "Marker Data Type", PropType::Text, SpecValue::Text, "marker_data", Some("marker_data"),
        "a single Data Type marker: the name of an app state data type variable (its first LatLng field); null: none; its ⚙: a data type variable"),
    spec_prop!("markerDocuments", "Marker Documents", PropType::Text, SpecValue::Text, "marker_documents", Some("marker_documents"),
        "several Document markers: only its ⚙ is read (as the original, a variable): a list of Firestore documents (a Query Collection Backend Query, a list \
        Document variable); a typed text isn't read"),
    spec_prop!("markerLatLngs", "Marker LatLngs", PropType::Text, SpecValue::Text, "marker_latlngs", Some("marker_latlngs"),
        "several LatLng markers: \"lat, lng\" a line (lines that aren't one are left out), or the name of an app state LatLng list; null: none; its ⚙: a list of LatLngs"),
    spec_prop!("markerDataTypes", "Marker Data Types", PropType::Text, SpecValue::Text, "marker_datas", Some("marker_datas"),
        "several Data Type markers: the name of an app state list of a data type (its first LatLng field); null: none; its ⚙: a list of a data type"),
    spec_prop!("markerIcon", "Marker Icon", PropType::Choice(&["default", "asset"]), SpecValue::Choice(MARKER_ICONS), "marker_icon", None, "null: default; asset: the markerImage picture (BitmapDescriptor.asset), the default marker while it has none"),
    spec_prop!("markerImage", "Marker Image", PropType::Text, SpecValue::Text, "marker_image", None,
        "with markerIcon asset: the markers' picture, an image asset of the project (its path as the project's assets list it); null or \"\": none"),
    spec_prop!("markerHue", "Marker Color", PropType::Choice(&["red", "orange", "yellow", "green", "cyan", "azure", "blue", "violet", "magenta", "rose"]), SpecValue::Choice(HUES),
        "marker_color", None, "the markers' colour (BitmapDescriptor.hue<Name>); null: violet"),
    spec_prop!("mapType", "Map Type", PropType::Choice(&["normal", "terrain", "hybrid", "satellite"]), SpecValue::Choice(MAP_TYPES), "map_type", None,
        "MapType (normal: Roadmap); null: normal"),
    spec_prop!("mapStyle", "Map Style", PropType::Choice(&["standard", "dark", "night", "silver", "aubergine", "retro"]), SpecValue::Choice(MAP_STYLES), "map_style", None,
        "one of the original's styles («google_map»'s style); null: standard (none)"),
    spec_prop!("lat", "Initial Map Center (Lat, Lng)", PropType::Number, SpecValue::Decimal, "lat", Some("lat"),
        "the centre's latitude, kept as written; null, \"\" or not a number: 13.106061"),
    spec_prop!("lng", "Initial Map Center (Lat, Lng)", PropType::Number, SpecValue::Decimal, "lng", Some("lng"),
        "the centre's longitude, kept as written; null, \"\" or not a number: -59.613158"),
    spec_prop!("zoom", "Initial Map Zoom", PropType::Number, SpecValue::Number, "zoom", Some("zoom"), "null: 14; \"\": 0"),
    spec_prop!("interactive", "Allow Interacting with the Map", PropType::Bool, SpecValue::Bool, "interact", None, "scroll, rotate and tilt gestures; null: on"),
    spec_prop!("zooming", "Allow Zooming the Map", PropType::Bool, SpecValue::Bool, "zooming", None,
        "zoom gestures (while interactive); null: on (the panel has no ⚙ for it; the export reads one)"),
    spec_prop!("zoomButtons", "Show Zoom Buttons on the Map", PropType::Bool, SpecValue::Bool, "zoom_buttons", None,
        "null: on (the panel has no ⚙ for it; the export reads one)"),
    spec_prop!("gesturePreference", "Map Takes Gesture Preference", PropType::Bool, SpecValue::Bool, "gestures", Some("gestures"),
        "the map takes the gestures before a scrolling parent; null: off"),
    spec_prop!("myLocation", "Show User Location", PropType::Bool, SpecValue::Bool, "user_location", Some("user_location"), "null: off"),
    spec_prop!("compass", "Show Compass", PropType::Bool, SpecValue::Bool, "compass", Some("compass"), "null: off"),
    spec_prop!("toolbar", "Show Map Toolbar", PropType::Bool, SpecValue::Bool, "toolbar", Some("toolbar"), "null: off"),
    spec_prop!("traffic", "Show Traffic on Map", PropType::Bool, SpecValue::Bool, "traffic", Some("traffic"), "null: off"),
    spec_prop!("centerOnMarkerTap", "Center Map on Marker Tap", PropType::Bool, SpecValue::Bool, "center_tap", Some("center_tap"), "null: on"),
    spec_prop!("updatePageOnMapMove", "Update Page On Map Move", PropType::Bool, SpecValue::Bool, "update_move", None, "the page is rebuilt when the camera stops (onCameraIdle); null: off"),
];

pub fn marker_image_source(p: &WidgetProps) -> Option<String> {
    use crate::editor::property::widget_specs::text;
    let image = text(p, Kind::GoogleMap, "marker_image").trim().to_string();
    (matches!(text(p, Kind::GoogleMap, "marker_icon").as_str(), "Image" | "Asset") && !image.is_empty()).then_some(image)
}

pub fn map_markers(p: &WidgetProps) -> Vec<(f64, f64)> {
    use crate::editor::property::widget_specs::text;
    let k = Kind::GoogleMap;
    if text(p, k, "marker_type") != "LatLng" { return vec![]; }
    let source = match text(p, k, "markers").as_str() { "Single" => text(p, k, "marker_latlng"), "Multiple" => text(p, k, "marker_latlngs"), _ => return vec![] };
    source.lines().filter_map(|line| {
        let (lat, lng) = line.split_once(',')?;
        let (lat, lng) = (lat.trim().parse::<f64>().ok()?, lng.trim().parse::<f64>().ok()?);
        ((-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lng)).then_some((lat, lng))
    }).take(if text(p, k, "markers") == "Single" { 1 } else { usize::MAX }).collect()
}

pub fn document_source(project: &Project, b: &crate::core::bindings::Binding) -> Result<(bool, String), String> {
    use crate::core::bindings::Source;
    use crate::editor::property::inspector::QueryKind;
    let node = |id: Option<u64>| id.and_then(|id| project.pages.iter().find_map(|pg| pg.find_any(id)).or_else(|| project.components.iter().find_map(|c| c.root.find(id))));
    match b.source {
        Source::BackendQuery => {
            let query = node(b.page).and_then(|n| n.inspector.backend.as_ref()).ok_or("its Backend Query no longer exists")?;
            if !matches!(query.kind, QueryKind::Collection | QueryKind::Document) {
                return Err("its Backend Query isn't a Firestore one (Query Collection or Document from Reference)".into());
            }
            Ok((query.kind == QueryKind::Collection && !query.single, query.source.clone()))
        }
        Source::DynamicItem if !b.name.contains('.') => {
            let value = node(b.page).and_then(|n| n.inspector.dynamic.as_ref()).and_then(|d| d.value.as_ref()).ok_or("its generated children have no list")?;
            match document_source(project, value)? {
                (true, collection) => Ok((false, collection)),
                _ => Err("its generated children aren't made from a list of Firestore documents".into()),
            }
        }
        _ => match crate::core::bindings::declared(project, b) {
            Some(v) if v.ty == VarType::Document => Ok((v.is_list, v.data_type.clone())),
            Some(v) if v.ty == VarType::DocumentReference => Err(format!("{} is a DocumentReference: read its document with a Document from Reference Backend Query", v.name)),
            _ => Err("it isn't a Firestore document".into()),
        },
    }
}

pub fn document_markers(project: &Project, p: &WidgetProps) -> Option<Result<String, String>> {
    let n = &crate::export::codegen::Names::STANDARD;
    use crate::editor::property::widget_specs as ws;
    let k = Kind::GoogleMap;
    let multiple = match ws::text(p, k, "markers").as_str() { "Single" => false, "Multiple" => true, _ => return None };
    if ws::text(p, k, "marker_type") != "Document" { return None; }
    let (key, label) = if multiple { ("marker_documents", "Marker Documents") } else { ("marker_document", "Marker Document") };
    let Some(b) = p.bindings.get(key) else {
        return Some(Err(format!("Google Map's {label} is unset: set it from {} (a Backend Query, a Document variable).",
            if multiple { "a list of Firestore documents" } else { "a Firestore document" })));
    };
    let read = || -> Result<String, String> {
        let (is_list, collection) = document_source(project, b)?;
        let schema = project.collections.iter().find(|c| c.name == collection)
            .ok_or_else(|| if collection.is_empty() { "its collection isn't known".to_string() } else { format!("the collection {collection} doesn't exist") })?;
        let field = schema.fields.iter().find(|f| f.ty == VarType::LatLng && !f.is_list).ok_or_else(|| format!("the collection {collection} has no LatLng field"))?;
        let mut document = b.clone();
        document.ty.get_or_insert(VarType::Document);
        let value = document.dart(project);
        let read = format!("{lat_lng_of}(e is Map ? e[{}] : null)", crate::localization::dart_string(&field.name), lat_lng_of = n.lat_lng_of);
        let take = if is_list && !multiple { ".take(1)" } else { "" };
        Ok(if is_list { format!("(({value}) as List? ?? const []){take}.map((e) => {read}).whereType<LatLng>().toList()") }
            else { format!("[{value}].map((e) => {read}).whereType<LatLng>().toList()") })
    };
    Some(read().map_err(|why| format!("Google Map's {label} can't show markers: {why}. Documents must include a LatLng field.")))
}

pub fn uses_firestore(project: &Project) -> bool {
    crate::editor::property::inspector_export::nodes(project).iter().any(|n| n.kind == Kind::GoogleMap && matches!(document_markers(project, &n.props), Some(Ok(_))))
}

fn rules(project: &Project, n: &Node) -> Vec<(u8, String)> {
    let mut v = vec![];
    let missing: Vec<&str> = [(crate::core::project_setting::maps::ANDROID, "Android"), (crate::core::project_setting::maps::IOS, "iOS")].into_iter()
        .filter(|(key, _)| key.is_blank(project)).map(|(_, platform)| platform).collect();
    if crate::run::local_backend::services(project) && !missing.is_empty() {
        v.push((1, format!("Google Map shows a demonstration map: add a Google Maps API key for {} in Settings › Google Maps to show Google's map.", missing.join(" and "))));
    } else {
        for platform in missing {
            v.push((2, format!("Google Map requires a Google Maps API key for {platform}. Please add it in Settings › Google Maps, or remove the GoogleMap widget from your project.")));
        }
    }
    if let Some(Err(why)) = document_markers(project, &n.props) { v.push((2, why)); }
    v
}

fn markers_code(project: &Project, p: &WidgetProps) -> String {
    let n = &crate::export::codegen::Names::STANDARD;
    use crate::editor::property::widget_specs as ws;
    let k = Kind::GoogleMap;
    let literal = || format!("[{}]", map_markers(p).iter().map(|(lat, lng)| format!("LatLng({lat:?}, {lng:?})")).collect::<Vec<_>>().join(", "));
    let multiple = ws::text(p, k, "markers") == "Multiple";
    let key = match (ws::text(p, k, "marker_type").as_str(), multiple) {
        ("LatLng", false) => "marker_latlng",
        ("LatLng", true) => "marker_latlngs",
        ("Data Type", false) => "marker_data",
        ("Data Type", true) => "marker_datas",
        _ => return document_markers(project, p).and_then(Result::ok).unwrap_or_else(|| "<LatLng>[]".into()),
    };
    if ws::text(p, k, "markers") == "None" { return "<LatLng>[]".into(); }
    if let Some(b) = p.bindings.get(key) {
        let value = b.dart(project);
        let declared = crate::core::bindings::declared(project, b);
        let is_list = declared.map(|v| v.is_list).unwrap_or(multiple);
        let read = match declared.filter(|v| v.ty == VarType::DataType) {
            Some(var) => {
                let Some(field) = project.data_types.iter().find(|d| d.name == var.data_type).and_then(|d| d.fields.iter().find(|f| f.ty == VarType::LatLng && !f.is_list)) else { return "<LatLng>[]".into() };
                format!("{lat_lng_of}(e is Map ? e[{}] : e.{})", crate::localization::dart_string(&field.name), camel(&field.name), lat_lng_of = n.lat_lng_of)
            }
            None => n.apply("«lat_lng_of»(e)"),
        };
        return if is_list { format!("(({value}) as List? ?? const []).map((e) => {read}).whereType<LatLng>().toList()") }
            else { format!("[{value}].map((e) => {read}).whereType<LatLng>().toList()") };
    }
    let source = ws::text(p, k, key);
    let Some(var) = project.app_state.iter().find(|v| v.name == source.trim()) else { return literal() };
    let name = camel(&var.name);
    match var.ty {
        VarType::LatLng if var.is_list => crate::export::codegen::app_state_value(&name),
        VarType::LatLng => format!("[{}]", crate::export::codegen::app_state_value(&name)),
        VarType::DataType => {
            let Some(field) = project.data_types.iter().find(|d| d.name == var.data_type).and_then(|d| d.fields.iter().find(|f| f.ty == VarType::LatLng && !f.is_list)) else { return "<LatLng>[]".into() };
            let read = format!("{lat_lng_of}(e is Map ? e[{}] : e.{})", crate::localization::dart_string(&field.name), camel(&field.name), lat_lng_of = n.lat_lng_of);
            if var.is_list { format!("({} as List).map((e) => {read}).whereType<LatLng>().toList()", crate::export::codegen::app_state_value(&name)) }
            else { format!("[{}].map((e) => {read}).whereType<LatLng>().toList()", crate::export::codegen::app_state_value(&name)) }
        }
        _ => literal(),
    }
}

pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let num = |key: &str, d: f64| ws::text(p, k, key).trim().parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(d);
    let map_type = match ws::text(p, k, "map_type").as_str() { "Satellite" => "satellite", "Terrain" => "terrain", "Hybrid" => "hybrid", _ => "normal" };
    let style = match ws::text(p, k, "map_style").as_str() { "Standard" | "" => "null".to_string(), s => dart_str(s) };
    let w = g.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
    let h = g.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into());
    let hue = match ws::text(p, k, "marker_color").as_str() {
        "Red" => "hueRed", "Orange" => "hueOrange", "Yellow" => "hueYellow", "Green" => "hueGreen", "Cyan" => "hueCyan",
        "Azure" => "hueAzure", "Blue" => "hueBlue", "Magenta" => "hueMagenta", "Rose" => "hueRose", _ => "hueViolet",
    };
    let c = Call::new(g.names.google_map)
        .one_line()
        .arg_if(crate::action::export::targets(g.project, &["google_map"]).contains(&n.id), "mapId", || format!("'{}'", n.id))
        .arg("lat", g.number(p, "lat", format!("{:?}", num("lat", 13.106061))).to_string())
        .arg("lng", g.number(p, "lng", format!("{:?}", num("lng", -59.613158))).to_string())
        .arg("zoom", g.number(p, "zoom", format!("{:?}", ws::num(p, k, "zoom"))).to_string())
        .arg("mapType", format!("MapType.{map_type}"))
        .arg("style", style)
        .arg("width", w)
        .arg("height", h)
        .arg("interactive", ws::on(p, k, "interact").to_string())
        .arg("zooming", g.spec_on(p, k, "zooming"))
        .arg("zoomButtons", g.spec_on(p, k, "zoom_buttons"))
        .arg("gesturePreference", g.spec_on(p, k, "gestures"))
        .arg("myLocation", g.spec_on(p, k, "user_location"))
        .arg("compass", g.spec_on(p, k, "compass"))
        .arg("toolbar", g.spec_on(p, k, "toolbar"))
        .arg("traffic", g.spec_on(p, k, "traffic"))
        .arg("markers", markers_code(g.project, p))
        .arg("markerHue", format!("BitmapDescriptor.{hue}"))
        .arg_if(marker_image_source(p).is_some(), "markerImage", || format!("'{}'", crate::render::media::export_path(&marker_image_source(p).unwrap_or_default())))
        .arg("centerOnMarkerTap", g.spec_on(p, k, "center_tap"));
    let body = g.callback_body(n, &[crate::core::model::Trigger::OnSelected], "");
    let c = if body.is_empty() { c } else { c.arg_callback("onMarkerTap", "(marker) async {".into(), body.lines().map(String::from).collect()) };
    if ws::on(p, k, "update_move") { c.arg("onCameraIdle", "() => safeSetState(() {})") } else { c }
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::GoogleMap).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["mapType"]["choices"], &props["markerLatLngs"]["bindable"]), (&json!(["normal", "terrain", "hybrid", "satellite"]), &json!("marker_latlngs")));
        assert_eq!(props["lat"]["type"], json!("number"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Map");
        let map = Node::new(Kind::GoogleMap);
        let id = map.id;
        p.pages[0].root.children.push(map);
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "numMarkers": "multiple", "markerType": "latLng", "markerLatLngs": "48.856613, 2.352222\n51.5, -0.12", "mapType": "hybrid", "mapStyle": "night",
            "lat": 48.856613, "lng": 2.352222, "zoom": 11, "interactive": false, "compass": true, "markerHue": "azure", "centerOnMarkerTap": false })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullGoogleMap(lat: 48.856613, lng: 2.352222, zoom: 11.0, mapType: MapType.hybrid, style: 'Night', width: double.infinity, height: 250.0, \
            interactive: false, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: true, toolbar: false, traffic: false, \
            markers: [LatLng(48.856613, 2.352222), LatLng(51.5, -0.12)], markerHue: BitmapDescriptor.hueAzure, centerOnMarkerTap: false),"), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["lat"], &view["props"]["mapType"]), (&json!(48.856613), &json!("hybrid")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "numMarkers": null, "markerType": null, "markerLatLngs": null, "mapType": null, "mapStyle": null, "lat": null, "lng": null, "zoom": null,
            "interactive": null, "compass": null, "markerHue": null, "centerOnMarkerTap": null })).unwrap();
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, \
            width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, \
            traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),"));
        let e = set(&mut p, json!({ "mapType": "space" })).unwrap_err();
        assert!(e.contains("\"mapType\" is one of normal, terrain, hybrid, satellite"), "{e}");
    }

    #[test]
    fn variables_zoom_and_map_move_are_exported() {
        use crate::core::model::{DataType, VarType, Variable};
        let mut p = Project::blank("Map");
        p.app_state.push(Variable::new("value", VarType::Double, "4"));
        p.app_state.push(Variable::new("flag", VarType::Boolean, "true"));
        p.app_state.push(Variable::new("spot", VarType::LatLng, ""));
        let mut spots = Variable::new("spots", VarType::LatLng, "");
        spots.is_list = true;
        p.app_state.push(spots);
        p.data_types.push(DataType { name: "Place".into(), fields: vec![Variable::new("where", VarType::LatLng, "")], folder: String::new() });
        let mut shop = Variable::new("shop", VarType::DataType, "");
        shop.data_type = "Place".into();
        p.app_state.push(shop);
        let bind = |n: &mut Node, key: &str, name: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name })).unwrap()); };
        let mut map = Node::new(Kind::GoogleMap);
        for (key, value) in [("markers", "Multiple"), ("marker_type", "LatLng"), ("marker_latlngs", "1, 2"), ("zoom", "11.3"), ("update_move", "true")] {
            map.props.spec.insert(key.into(), value.into());
        }
        for (key, name) in [("lat", "value"), ("lng", "value"), ("compass", "flag"), ("marker_latlngs", "spots")] { bind(&mut map, key, name); }
        let mut single = Node::new(Kind::GoogleMap);
        for (key, value) in [("markers", "Single"), ("marker_type", "Data Type"), ("marker_data", "nothing")] { single.props.spec.insert(key.into(), value.into()); }
        bind(&mut single, "marker_data", "shop");
        bind(&mut single, "zoom", "value");
        let mut one = Node::new(Kind::GoogleMap);
        for (key, value) in [("markers", "Single"), ("marker_type", "LatLng")] { one.props.spec.insert(key.into(), value.into()); }
        bind(&mut one, "marker_latlng", "spot");
        p.pages[0].root.children.extend([map, single, one]);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullGoogleMap(lat: (value).toDouble(), lng: (value).toDouble(), zoom: 11.3, mapType: MapType.normal, style: null, \
            width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: flag, \
            toolbar: false, traffic: false, markers: ((spots) as List? ?? const []).map((e) => latLngOf(e)).whereType<LatLng>().toList(), \
            markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true, onCameraIdle: () => safeSetState(() {})),"), "{code}");
        assert!(code.contains("zoom: (value).toDouble(), mapType:") && code.contains("markers: [shop].map((e) => latLngOf(e is Map ? e['where'] : e.where)).whereType<LatLng>().toList(),"), "{code}");
        assert!(code.contains("markers: [spot].map((e) => latLngOf(e)).whereType<LatLng>().toList(),"), "{code}");
    }

    #[test]
    fn document_markers_read_their_collections_latlng_field() {
        use crate::core::bindings::{Binding, Source};
        use crate::editor::property::inspector::{BackendQuery, DynamicChildren, QueryKind};
        use crate::core::model::{DataType, VarType, Variable};
        let mut p = Project::blank("Map");
        p.collections.push(DataType { name: "places".into(), fields: vec![Variable::new("title", VarType::String, ""), Variable::new("where", VarType::LatLng, "")], folder: String::new() });
        p.collections.push(DataType { name: "notes".into(), fields: vec![Variable::new("title", VarType::String, "")], folder: String::new() });
        let map = |markers: &str, key: &str, b: Option<Binding>| {
            let mut n = Node::new(Kind::GoogleMap);
            n.props.spec.insert("markers".into(), markers.into());
            n.props.spec.insert(key.into(), "places/one".into());
            if let Some(b) = b { n.props.bindings.insert(key.into(), b); }
            n
        };
        let query = |kind: QueryKind, source: &str, children: Vec<Node>| {
            let mut n = Node::new(Kind::Column);
            n.inspector.backend = Some(BackendQuery { kind, source: source.into(), ..Default::default() });
            n.children = children;
            n
        };
        let bound = |source: Source, name: String, page: u64| { let mut b = Binding::new(source, name); b.page = Some(page); b };
        let mut list = query(QueryKind::Collection, "places", vec![]);
        list.children.push(map("Multiple", "marker_documents", Some(bound(Source::BackendQuery, format!("query{}", list.id), list.id))));
        let mut one = query(QueryKind::Document, "places", vec![]);
        one.children.push(map("Single", "marker_document", Some(bound(Source::BackendQuery, format!("query{}", one.id), one.id))));
        let mut rows = query(QueryKind::Collection, "places", vec![]);
        rows.inspector.dynamic = Some(DynamicChildren { variable: "place".into(), value: Some(bound(Source::BackendQuery, format!("query{}", rows.id), rows.id)), max_items: 0 });
        rows.children.push(map("Single", "marker_document", Some(bound(Source::DynamicItem, "place".into(), rows.id))));
        let unset = map("Single", "marker_document", None);
        let unset_id = unset.id;
        let mut api = query(QueryKind::Api, "GetPlaces", vec![]);
        api.children.push(map("Multiple", "marker_documents", Some(bound(Source::BackendQuery, format!("query{}", api.id), api.id))));
        let mut notes = query(QueryKind::Collection, "notes", vec![]);
        notes.children.push(map("Multiple", "marker_documents", Some(bound(Source::BackendQuery, format!("query{}", notes.id), notes.id))));
        let (list_id, one_id) = (list.id, one.id);
        p.pages[0].root.children = vec![list, one, rows, unset, api, notes];
        for key in [crate::core::project_setting::maps::ANDROID, crate::core::project_setting::maps::IOS] { key.set(&mut p, "key"); }
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("markers: ((query{list_id}) as List? ?? const []).map((e) => latLngOf(e is Map ? e['where'] : null)).whereType<LatLng>().toList(),")), "{code}");
        assert!(code.contains(&format!("markers: [query{one_id}].map((e) => latLngOf(e is Map ? e['where'] : null)).whereType<LatLng>().toList(),")), "{code}");
        assert!(code.contains("markers: [place].map((e) => latLngOf(e is Map ? e['where'] : null)).whereType<LatLng>().toList(),"), "{code}");
        assert_eq!(code.matches("markers: <LatLng>[],").count(), 3, "{code}");
        assert!(!code.contains("places/one"), "{code}");
        let issues: Vec<(u8, String)> = crate::editor::property::inspector_export::nodes(&p).into_iter().filter(|n| n.kind == Kind::GoogleMap).flat_map(|n| super::rules(&p, n)).collect();
        assert_eq!(issues, vec![
            (2, "Google Map's Marker Document is unset: set it from a Firestore document (a Backend Query, a Document variable).".into()),
            (2, "Google Map's Marker Documents can't show markers: its Backend Query isn't a Firestore one (Query Collection or Document from Reference). Documents must include a LatLng field.".into()),
            (2, "Google Map's Marker Documents can't show markers: the collection notes has no LatLng field. Documents must include a LatLng field.".into()),
        ]);
        assert!(super::rules(&p, p.pages[0].root.find(unset_id).unwrap()).len() == 1);

        let mut q = Project::blank("Map");
        q.collections = p.collections.clone();
        q.settings = p.settings.clone();
        crate::setting::project_setup::firebase::export::connect_for_tests(&mut q, "map-demo");
        let mut spot = Variable::new("spot", VarType::Document, "");
        spot.data_type = "places".into();
        q.app_state.push(spot);
        let mut reference = Variable::new("spotRef", VarType::DocumentReference, "");
        reference.data_type = "places".into();
        q.app_state.push(reference);
        assert!(!crate::editor::property::inspector_export::uses_firestore(&q));
        q.pages[0].root.children.push(map("Single", "marker_document", Some(Binding::new(Source::AppState, "spotRef"))));
        assert!(!crate::editor::property::inspector_export::uses_firestore(&q) && !crate::export::codegen::pubspec(&q).text.contains("cloud_firestore"));
        let why = super::rules(&q, &q.pages[0].root.children[0]);
        assert!(why[0].1.contains("spotRef is a DocumentReference: read its document with a Document from Reference Backend Query"), "{why:?}");
        q.pages[0].root.children[0] = map("Single", "marker_document", Some(Binding::new(Source::AppState, "spot")));
        assert!(super::rules(&q, &q.pages[0].root.children[0]).is_empty());
        assert!(crate::export::codegen::widgets_page_file(&q, &q.pages[0]).text.contains("markers: [spot].map((e) => latLngOf(e is Map ? e['where'] : null)).whereType<LatLng>().toList(),"));
        assert!(crate::editor::property::inspector_export::uses_firestore(&q));
        let pubspec = crate::export::codegen::pubspec(&q).text;
        assert!(pubspec.contains("cloud_firestore") && pubspec.contains("firebase_core"), "{pubspec}");
        assert!(crate::editor::data::variable_sources::export_file(&q).text.contains("await Firebase.initializeApp()"));
        q.pages[0].root.children[0].props.spec.insert("markers".into(), "None".into());
        assert!(super::rules(&q, &q.pages[0].root.children[0]).is_empty() && !crate::editor::property::inspector_export::uses_firestore(&q));
    }

    #[test]
    fn lat_lng_of_reads_a_firestore_geopoint() {
        let file = crate::export::codegen::Names::STANDARD.apply(crate::widget::dart_helpers::LAT_LNG_FILE);
        assert!(file.contains("  try {\n    final lat = value.latitude;\n    final lng = value.longitude;\n    if (lat is num && lng is num) return LatLng(lat.toDouble(), lng.toDouble());\n  } on NoSuchMethodError {"), "{file}");
        assert!(file.contains("if (value is num || value is bool || value is Iterable) return null;"));
    }

    #[test]
    fn an_asset_marker_icon_exports_its_image() {
        use crate::editor::property::widget_specs as ws;
        let rows = super::ROWS;
        let at = rows.iter().position(|r| r.key == "marker_icon").unwrap();
        assert_eq!((rows[at + 1].label, rows[at + 1].key), ("Marker Image", "marker_image"));
        let mut n = Node::new(Kind::GoogleMap);
        assert!(!ws::visible(&n.props, Kind::GoogleMap, &rows[at + 1]));
        n.props.spec.insert("marker_icon".into(), "Asset".into());
        assert!(ws::visible(&n.props, Kind::GoogleMap, &rows[at + 1]));

        let mut p = Project::blank("Map");
        let image = "/tmp/media/pin_0123456789abcdef.png".to_string();
        p.assets.push(image.clone());
        let map = Node::new(Kind::GoogleMap);
        let id = map.id;
        p.pages[0].root.children = vec![map, n];
        let set = |p: &mut Project, props: Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "markerIcon": "asset", "markerImage": image })).unwrap();
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let path = crate::render::media::export_path(&image);
        assert!(path.starts_with("assets/images/pin_"), "{path}");
        assert!(code.contains(&format!("markerHue: BitmapDescriptor.hueViolet, markerImage: '{path}', centerOnMarkerTap: true),")), "{code}");
        assert_eq!(code.matches("markerImage:").count(), 1, "{code}");
        let widgets = crate::export::codegen::widgets_file(&p).text;
        assert!(widgets.contains("gm.BitmapDescriptor.asset(const ImageConfiguration(size: Size.square(48)), image)") && widgets.contains("final String? markerImage;"), "{widgets}");
        assert!(crate::export::codegen::pubspec(&p).text.contains(&format!("    - {path}\n")));
        p.assets.clear();
        assert!(crate::render::media::sources(&p).contains(&image));
        set(&mut p, json!({ "markerIcon": null })).unwrap();
        assert!(!crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("markerImage:"));
        assert!(!crate::render::media::sources(&p).contains(&image));
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::GoogleMap).unwrap();
        assert_eq!(schema["props"]["markerImage"]["type"], json!("string"));
    }
}
