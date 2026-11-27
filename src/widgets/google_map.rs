//! GoogleMap in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): FullGoogleMap (a helper class of
//! widgets.dart over google_maps_flutter, its controller kept in the helper's own state) with the map
//! type and style (the original's styles, `kFFMapStyles`), the centre, the zoom, the gestures and controls, and the
//! markers: LatLngs typed ("lat, lng" per line), an app state LatLng variable or list, or an app state data type
//! variable (or list) read through its first LatLng field (`latLngOf` of lat_lng.dart). The helper class, its imports,
//! the package and lat_lng.dart come from the registry entry (`packages`) and crate::widgets::support (`helpers`) and codegen::all_files; the Google Map action is
//! in actions.rs; the API keys (`maps.*` settings) aren't read by the export. Its rows are spec rows (`ROWS`); the
//! widget's Width and Height are its stored `width` / `height` (the size pair, ⚙ "width" / "height"), common stored
//! fields with no row in this section.
//!
//! The ⚙ of the marker sources, of the centre, of the zoom and of Show Compass are exported; Update Page On Map Move
//! rebuilds the page when the camera stops. Document markers, as the original (round16/googlemap-single.png: Marker
//! Document is a box, "Unset" in red, no text field): Marker Document(s) is a variable only (`document_box`), Firestore
//! documents (a Firestore Backend Query of the map or a parent, an item of children generated from one, a Document
//! variable), read through their collection's first LatLng field; unset or unreadable, an error of the widget (`rules`)
//! and no marker. Firestore's packages and initialisation come with them (`uses_firestore`).
//! Decided 17/11: Marker Icon's Asset has a Marker Image row right after it (the project's image assets, drawn here by
//! `rows`), exported as FullGoogleMap's markerImage (BitmapDescriptor.asset) with the project's assets (`media::sources`).

use crate::bindings::BindingDart;
use super::panel::{Editor, PanelCtx, Row};
use super::{spec_prop, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{camel, dart_str, Gen};
use crate::dart::Call;
use crate::model::{Kind, Node, Project, WidgetProps, VarType};
use egui::{RichText, Ui};
use crate::widget_specs::{h, r, F, R};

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
    panel: &PANEL,
    sections: &[],
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{f1ae}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Center Map on Marker Tap", "Map Takes Gesture Preference", "Show Compass", "Show Map Toolbar", "Show Traffic on Map", "Show User Location"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // WidgetsTest captures: a static map 300 x 300.
    p.width_mode = SizeMode::Fill;
    p.height_mode = SizeMode::Fixed;
    p.height = 250.0;
    // FlutterFlowStaticMap template: borderRadius = BorderRadius.zero, zoom = 12 (0x3d3d744)
    *p.radius_mut() = 0.0;
    *p.value_mut() = 12.0;
    *p.color_mut() = ColorRef::theme("Error");
    // Exported in Expanded when added to a page (round19/code, round20/code/DataTable.dart).
    p.flex = 1;
}

/// The Google Map rows (39-googlemap), drawn by crate::widgets::ff_rows: the lists in the original's order, Allow Zooming
/// under Allow Interacting, Show Zoom Buttons and Map Takes Gesture Preference under Allow Zooming.
pub(crate) static ROWS: &[R] = &[
    r("Num Markers", "markers", F::Choice(&["Multiple", "Single", "None"], "None")),
    r("Marker Type", "marker_type", F::Choice(&["Document", "LatLng", "Data Type"], "Document")).when("markers!=None"),
    r("Marker Document", "marker_document", F::Long("")).when("markers=Single&marker_type=Document"),
    r("Marker LatLng", "marker_latlng", F::Text("")).when("markers=Single&marker_type=LatLng"),
    r("Marker Data Type", "marker_data", F::Text("")).when("markers=Single&marker_type=Data Type"),
    r("Marker Documents", "marker_documents", F::Long("")).when("markers=Multiple&marker_type=Document"),
    r("Marker LatLngs", "marker_latlngs", F::Long("")).when("markers=Multiple&marker_type=LatLng"),
    r("Marker Data Types", "marker_datas", F::Long("")).when("markers=Multiple&marker_type=Data Type"),
    // « Image » (39-googlemap/19; « Asset » in an older project): an asset picker (`marker_image`) under it.
    r("Marker Icon", "marker_icon", F::Choice(&["Default", "Image"], "Default")),
    r("Marker Image", "marker_image", F::Text("")).when("marker_icon!=Default"),
    r("Marker Color", "marker_color", F::Choice(&["Red", "Orange", "Yellow", "Green", "Cyan", "Azure", "Blue", "Violet", "Magenta", "Rose"], "Violet")),
    r("Map Type", "map_type", F::Choice(&["Roadmap", "Terrain", "Hybrid", "Satellite"], "Roadmap")),
    r("Map Style", "map_style", F::Choice(&["Standard", "Dark", "Night", "Silver", "Aubergine", "Retro"], "Standard")),
    h("Initial Map Center (Lat, Lng)", "lat", F::Dec("13.106061")), h(" ", "lng", F::Dec("-59.613158")),
    // Half wide (39-googlemap/04).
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

/// Num Markers, Marker Type, Marker Icon, Marker Color, Map Type and Map Style (label, the agent's name).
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
    // Not `style`: the stored one is a text style.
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

/// The Google Map section: its rows.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(rows))];

/// The rows at the original's measures (crate::widgets::ff_rows), with Marker Image drawn as an asset picker (the
/// project's image assets) and Marker Document(s) as a variable box (`document_box`) where their rows are.
fn rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows as ff;
    let mut f = ff::Form::begin(ui);
    let mut from = 0;
    for (at, row) in ROWS.iter().enumerate() {
        if !matches!(row.key, "marker_image" | "marker_document" | "marker_documents") { continue; }
        ff::rows_in(ui, ctx, &mut f, &ROWS[from..at]);
        from = at + 1;
        if !crate::widget_specs::visible(ctx.props, ctx.kind, row) { continue; }
        let cap = f.line();
        ff::label(ui, f.x, cap, row.label, ff::MUTED);
        let cell = f.full(cap + 19.0);
        if row.key == "marker_image" { marker_image(ui, ctx, cell); } else { document_box(ui, ctx, row, cell); }
    }
    ff::rows_in(ui, ctx, &mut f, &ROWS[from..]);
    f.finish(ui);
}

/// Whether a variable can be Marker Document (`list` false) or Marker Documents: a Backend Query's result (a list for
/// Multiple), an item of generated children (Single), or a Document variable (a list for Multiple). The export checks
/// that it is Firestore's (`document_source`).
fn document_choice(c: &crate::bindings::Choice, list: bool) -> bool {
    use crate::bindings::Source;
    match c.binding.source {
        Source::BackendQuery => c.is_list == list,
        Source::DynamicItem => !list && !c.binding.name.contains('.') && c.ty == VarType::DataType,
        _ => c.ty == VarType::Document && c.is_list == list,
    }
}

/// Marker Document(s) (39-googlemap/18, round16/googlemap-single.png): a box in `rect` showing its variable, or « Unset »
/// in red while it has none (no text field, as the original's); a click lists the documents it can show.
fn document_box(ui: &mut Ui, ctx: &mut PanelCtx, row: &R, rect: egui::Rect) {
    use egui::{vec2, Align2, Color32, FontId, Sense, Stroke, StrokeKind};
    let key = row.key;
    let list = key == "marker_documents";
    let bound = ctx.bindings.get(key).cloned();
    let response = ui.interact(rect, egui::Id::new(("marker-document", ctx.id, key)), Sense::click());
    let edge = if response.hovered() { Color32::from_rgb(0x45, 0x4D, 0x55) } else { super::ff_rows::VARIABLE_EDGE };
    ui.painter().rect_stroke(rect, 8, Stroke::new(1.0, edge), StrokeKind::Inside);
    let (text, color) = match &bound {
        Some(b) => {
            let name = ctx.choices.iter().find(|c| c.binding.source == b.source && c.binding.name == b.name && c.binding.page == b.page)
                .map(|c| c.label.clone()).unwrap_or_else(|| b.name.clone());
            (format!("{} · {name}", b.source.label()), crate::app::ACCENT_HI)
        }
        None => ("Unset".to_string(), super::ff_rows::UNSET_RED),
    };
    ui.painter().text(rect.left_center() + vec2(11.0, -1.0), Align2::LEFT_CENTER, &text, FontId::proportional(13.0), color);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{}: {text}", row.label)));
    if bound.is_some() {
        let x = egui::Rect::from_center_size(rect.right_center() - vec2(16.0, 0.0), vec2(20.0, 20.0));
        let remove = ui.interact(x, egui::Id::new(("marker-document-remove", ctx.id, key)), Sense::click());
        ui.painter().text(x.center(), Align2::CENTER_CENTER, "×", FontId::proportional(15.0), crate::app::MUTED);
        if remove.on_hover_text("Remove Variable").clicked() { ctx.bindings.remove(key); return; }
    }
    egui::Popup::menu(&response).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        let documents: Vec<&crate::bindings::Choice> = ctx.choices.iter().filter(|c| c.available && document_choice(c, list)).collect();
        if documents.is_empty() {
            ui.label(RichText::new(if list { "No Firestore documents: add a Query Collection Backend Query to the map or a parent, or a Documents list variable." }
                else { "No Firestore document: add a Document from Reference Backend Query to the map or a parent, or a Document variable." }).color(crate::app::MUTED).size(12.0));
        }
        for c in documents {
            if ui.button(format!("{} · {}", c.binding.source.label(), c.label)).clicked() {
                let mut b = c.binding.clone();
                b.ty = Some(VarType::Document);
                ctx.bindings.insert(key.into(), b);
                ui.close();
            }
        }
    });
}

/// Marker Image: None or one of the project's image assets (as an Image's Asset Image), in a list in `rect`.
fn marker_image(ui: &mut Ui, ctx: &mut PanelCtx, rect: egui::Rect) {
    let images: Vec<String> = ctx.assets.iter().filter(|a| crate::media::asset_kind(a) == crate::media::AssetKind::Image).cloned().collect();
    let p = &mut *ctx.props;
    let current = crate::widget_specs::text(p, Kind::GoogleMap, "marker_image");
    let mut names = vec!["None".to_string()];
    names.extend(images.iter().map(|a| crate::media::name(a)));
    let options: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let at = images.iter().position(|a| *a == current).map_or(0, |i| i + 1);
    if let Some(i) = super::ff_rows::dropdown(ui, egui::Id::new(("marker-image", ctx.id)), rect, &options, at) {
        if i == 0 { p.spec.remove("marker_image"); } else { p.spec.insert("marker_image".into(), images[i - 1].clone()); }
    }
}

/// The markers' picture with Marker Icon "Asset" (none while it has no image): a project asset.
pub fn marker_image_source(p: &WidgetProps) -> Option<String> {
    use crate::widget_specs::text;
    let image = text(p, Kind::GoogleMap, "marker_image").trim().to_string();
    (matches!(text(p, Kind::GoogleMap, "marker_icon").as_str(), "Image" | "Asset") && !image.is_empty()).then_some(image)
}

/// The LatLng markers typed in the marker source (widget_specs.rs before the registry) ("lat, lng" a line, in range), by Num Markers and Marker Type: the
/// first one only for a single marker.
pub fn map_markers(p: &WidgetProps) -> Vec<(f64, f64)> {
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

/// Where Document markers come from: whether the documents are a list, and their collection (`collections`).
pub(crate) fn document_source(project: &Project, b: &crate::bindings::Binding) -> Result<(bool, String), String> {
    use crate::bindings::Source;
    use crate::inspector::QueryKind;
    let node = |id: Option<u64>| id.and_then(|id| project.pages.iter().find_map(|pg| pg.find_any(id)).or_else(|| project.components.iter().find_map(|c| c.root.find(id))));
    match b.source {
        Source::BackendQuery => {
            let query = node(b.page).and_then(|n| n.inspector.backend.as_ref()).ok_or("its Backend Query no longer exists")?;
            if !matches!(query.kind, QueryKind::Collection | QueryKind::Document) {
                return Err("its Backend Query isn't a Firestore one (Query Collection or Document from Reference)".into());
            }
            Ok((query.kind == QueryKind::Collection && !query.single, query.source.clone()))
        }
        // The whole item of children generated from a list of Firestore documents: one document.
        Source::DynamicItem if !b.name.contains('.') => {
            let value = node(b.page).and_then(|n| n.inspector.dynamic.as_ref()).and_then(|d| d.value.as_ref()).ok_or("its generated children have no list")?;
            match document_source(project, value)? {
                (true, collection) => Ok((false, collection)),
                _ => Err("its generated children aren't made from a list of Firestore documents".into()),
            }
        }
        _ => match crate::bindings::declared(project, b) {
            Some(v) if v.ty == VarType::Document => Ok((v.is_list, v.data_type.clone())),
            Some(v) if v.ty == VarType::DocumentReference => Err(format!("{} is a DocumentReference: read its document with a Document from Reference Backend Query", v.name)),
            _ => Err("it isn't a Firestore document".into()),
        },
    }
}

/// Document markers (Marker Type Document, Num Markers not None): the List<LatLng> expression of the bound documents,
/// read through the first LatLng field of their collection (a Firestore GeoPoint, `latLngOf`); Err(the widget's error)
/// when unset or unreadable; None for markers of another type or none.
pub fn document_markers(project: &Project, p: &WidgetProps) -> Option<Result<String, String>> {
    let n = &crate::codegen::Names::STANDARD;
    use crate::widget_specs as ws;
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
        // A document as it is (a generated child's item isn't made a String).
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

/// Whether a map of the project shows Firestore documents (the app then needs Firestore, as for a Firestore query).
pub fn uses_firestore(project: &Project) -> bool {
    crate::inspector_export::nodes(project).iter().any(|n| n.kind == Kind::GoogleMap && matches!(document_markers(project, &n.props), Some(Ok(_))))
}

/// A Google Map's errors: the Google Maps API keys of Android and iOS left empty (Settings › Google Maps: the map
/// can't load there; 39-googlemap: « 2 Errors » as soon as the map is placed), and Document markers unset or that
/// can't be read (the original shows "Unset" in red: « 3 Errors »).
fn rules(project: &Project, n: &Node) -> Vec<(u8, String)> {
    let mut v = vec![];
    let missing: Vec<&str> = [("maps.android", "Android"), ("maps.ios", "iOS")].into_iter()
        .filter(|(key, _)| crate::settings::get(project, key, "").trim().is_empty()).map(|(_, platform)| platform).collect();
    if crate::local_backend::services(project) && !missing.is_empty() {
        // On the local backend the map is a demonstration map until a key is given (crate::local_backend).
        v.push((1, format!("Google Map shows a demonstration map: add a Google Maps API key for {} in Settings › Google Maps to show Google's map.", missing.join(" and "))));
    } else {
        for platform in missing {
            v.push((2, format!("Google Map requires a Google Maps API key for {platform}. Please add it in Settings › Google Maps, or remove the GoogleMap widget from your project.")));
        }
    }
    if let Some(Err(why)) = document_markers(project, &n.props) { v.push((2, why)); }
    v
}

/// The markers as a List<LatLng> expression: typed coordinates, an app state LatLng variable, an app state data type
/// variable's first LatLng field, or Firestore documents (`document_markers`).
fn markers_code(project: &Project, p: &WidgetProps) -> String {
    let n = &crate::codegen::Names::STANDARD;
    use crate::widget_specs as ws;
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
    // The marker source set from a variable (its ⚙): a LatLng (or "lat, lng" text) or a list of them, or a data type
    // (or a list of one) read through its first LatLng field; a list or not as the variable is declared, else as the
    // row (Marker LatLngs: a list).
    if let Some(b) = p.bindings.get(key) {
        let value = b.dart(project);
        let declared = crate::bindings::declared(project, b);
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
        VarType::LatLng if var.is_list => crate::codegen::app_state_value(&name),
        VarType::LatLng => format!("[{}]", crate::codegen::app_state_value(&name)),
        VarType::DataType => {
            let Some(field) = project.data_types.iter().find(|d| d.name == var.data_type).and_then(|d| d.fields.iter().find(|f| f.ty == VarType::LatLng && !f.is_list)) else { return "<LatLng>[]".into() };
            let read = format!("{lat_lng_of}(e is Map ? e[{}] : e.{})", crate::localization::dart_string(&field.name), camel(&field.name), lat_lng_of = n.lat_lng_of);
            if var.is_list { format!("({} as List).map((e) => {read}).whereType<LatLng>().toList()", crate::codegen::app_state_value(&name)) }
            else { format!("[{}].map((e) => {read}).whereType<LatLng>().toList()", crate::codegen::app_state_value(&name)) }
        }
        _ => literal(),
    }
}

/// `FullGoogleMap(lat: …, lng: …, zoom: …, mapType: …, style: …, width: …, height: …, interactive: …, zooming: …,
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
    let c = Call::new(g.names.google_map)
        .one_line()
        // A map the Google Map action moves: its id, which keeps its controller (crate::action_exports).
        .arg_if(crate::action_exports::targets(g.project, &["google_map"]).contains(&n.id), "mapId", || format!("'{}'", n.id))
        .arg("lat", g.number(p, "lat", format!("{:?}", num("lat", 13.106061))).to_string())
        .arg("lng", g.number(p, "lng", format!("{:?}", num("lng", -59.613158))).to_string())
        // The zoom as typed (its f32's shortest digits: 11.3, not 11.300000190734863), or its variable.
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
        // Marker Icon "Asset": the chosen image, as the app's asset (media::export_path).
        .arg_if(marker_image_source(p).is_some(), "markerImage", || format!("'{}'", crate::media::export_path(&marker_image_source(p).unwrap_or_default())))
        .arg("centerOnMarkerTap", g.spec_on(p, k, "center_tap"));
    // On Marker Tap (`Trigger::OnSelected`, an import's): its actions, the marker's position given to them.
    let body = g.callback_body(n, &[crate::model::Trigger::OnSelected], "");
    let c = if body.is_empty() { c } else { c.arg_callback("onMarkerTap", "(marker) async {".into(), body.lines().map(String::from).collect()) };
    // Update Page On Map Move: the page is rebuilt each time the camera stops (onCameraIdle).
    if ws::on(p, k, "update_move") { c.arg("onCameraIdle", "() => safeSetState(() {})") } else { c }
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): `FullGoogleMap` = `SizedBox(width:,
/// height:)` around google_maps_flutter's platform view, which takes the room it is given (rendering/platform_view.
/// dart:144-155). The map is reserved.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::{prim::LeafRule, reserved};
    let (w, h) = reserved::dims(cx, &n.props);
    reserved::painted_sized(cx, n, w, h, LeafRule::Biggest)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::{json, Value};

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::GoogleMap).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!((&props["mapType"]["choices"], &props["markerLatLngs"]["bindable"]), (&json!(["normal", "terrain", "hybrid", "satellite"]), &json!("marker_latlngs")));
        assert_eq!(props["lat"]["type"], json!("number"));
    }

    /// The agent's markers, map type, style, centre and switches reach FullGoogleMap; a coordinate keeps all its digits;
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullGoogleMap(lat: 48.856613, lng: 2.352222, zoom: 11.0, mapType: MapType.hybrid, style: 'Night', width: double.infinity, height: 250.0, \
            interactive: false, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: true, toolbar: false, traffic: false, \
            markers: [LatLng(48.856613, 2.352222), LatLng(51.5, -0.12)], markerHue: BitmapDescriptor.hueAzure, centerOnMarkerTap: false),"), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["lat"], &view["props"]["mapType"]), (&json!(48.856613), &json!("hybrid")));
        assert!(!view["props"].as_object().unwrap().contains_key("spec"), "{view}");
        set(&mut p, json!({ "numMarkers": null, "markerType": null, "markerLatLngs": null, "mapType": null, "mapStyle": null, "lat": null, "lng": null, "zoom": null,
            "interactive": null, "compass": null, "markerHue": null, "centerOnMarkerTap": null })).unwrap();
        assert!(crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, \
            width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, \
            traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),"));
        let e = set(&mut p, json!({ "mapType": "space" })).unwrap_err();
        assert!(e.contains("\"mapType\" is one of normal, terrain, hybrid, satellite"), "{e}");
    }

    /// The ⚙ of the centre, the zoom, Show Compass and the marker sources reach FullGoogleMap (not the typed text); a zoom
    /// keeps the digits typed; Update Page On Map Move rebuilds the page when the camera stops.
    #[test]
    fn variables_zoom_and_map_move_are_exported() {
        use crate::model::{DataType, VarType, Variable};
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FullGoogleMap(lat: (value).toDouble(), lng: (value).toDouble(), zoom: 11.3, mapType: MapType.normal, style: null, \
            width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: flag, \
            toolbar: false, traffic: false, markers: ((spots) as List? ?? const []).map((e) => latLngOf(e)).whereType<LatLng>().toList(), \
            markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true, onCameraIdle: () => safeSetState(() {})),"), "{code}");
        assert!(code.contains("zoom: (value).toDouble(), mapType:") && code.contains("markers: [shop].map((e) => latLngOf(e is Map ? e['where'] : e.where)).whereType<LatLng>().toList(),"), "{code}");
        assert!(code.contains("markers: [spot].map((e) => latLngOf(e)).whereType<LatLng>().toList(),"), "{code}");
    }

    /// Document markers (round16/googlemap-single.png: a variable, "Unset" in red): a Firestore Backend Query of a parent
    /// (Query Collection: a list; Document from Reference: one), the item of children generated from one, a Document
    /// variable, each read through its collection's first LatLng field (a GeoPoint, `latLngOf`); a typed text isn't
    /// read; unset, another query or a collection without a LatLng field: an error of the widget and no marker. The
    /// app then has Firestore (packages, initialisation), as with a Firestore query.
    #[test]
    fn document_markers_read_their_collections_latlng_field() {
        use crate::bindings::{Binding, Source};
        use crate::inspector::{BackendQuery, DynamicChildren, QueryKind};
        use crate::model::{DataType, VarType, Variable};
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
        // Query Collection → Marker Documents; Document from Reference → Marker Document.
        let mut list = query(QueryKind::Collection, "places", vec![]);
        list.children.push(map("Multiple", "marker_documents", Some(bound(Source::BackendQuery, format!("query{}", list.id), list.id))));
        let mut one = query(QueryKind::Document, "places", vec![]);
        one.children.push(map("Single", "marker_document", Some(bound(Source::BackendQuery, format!("query{}", one.id), one.id))));
        // Children generated from a Query Collection: each child's map shows its document.
        let mut rows = query(QueryKind::Collection, "places", vec![]);
        rows.inspector.dynamic = Some(DynamicChildren { variable: "place".into(), value: Some(bound(Source::BackendQuery, format!("query{}", rows.id), rows.id)), max_items: 0 });
        rows.children.push(map("Single", "marker_document", Some(bound(Source::DynamicItem, "place".into(), rows.id))));
        // Errors: unset; an API query; a collection without a LatLng field.
        let unset = map("Single", "marker_document", None);
        let unset_id = unset.id;
        let mut api = query(QueryKind::Api, "GetPlaces", vec![]);
        api.children.push(map("Multiple", "marker_documents", Some(bound(Source::BackendQuery, format!("query{}", api.id), api.id))));
        let mut notes = query(QueryKind::Collection, "notes", vec![]);
        notes.children.push(map("Multiple", "marker_documents", Some(bound(Source::BackendQuery, format!("query{}", notes.id), notes.id))));
        let (list_id, one_id) = (list.id, one.id);
        p.pages[0].root.children = vec![list, one, rows, unset, api, notes];
        // The Google Maps API keys set: only the markers' problems (39-googlemap: 2 errors without the keys).
        for key in ["maps.android", "maps.ios"] { p.settings.insert(key.into(), "key".into()); }
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("markers: ((query{list_id}) as List? ?? const []).map((e) => latLngOf(e is Map ? e['where'] : null)).whereType<LatLng>().toList(),")), "{code}");
        assert!(code.contains(&format!("markers: [query{one_id}].map((e) => latLngOf(e is Map ? e['where'] : null)).whereType<LatLng>().toList(),")), "{code}");
        assert!(code.contains("markers: [place].map((e) => latLngOf(e is Map ? e['where'] : null)).whereType<LatLng>().toList(),"), "{code}");
        assert_eq!(code.matches("markers: <LatLng>[],").count(), 3, "{code}");
        assert!(!code.contains("places/one"), "{code}");
        let issues: Vec<(u8, String)> = crate::inspector_export::nodes(&p).into_iter().filter(|n| n.kind == Kind::GoogleMap).flat_map(|n| super::rules(&p, n)).collect();
        assert_eq!(issues, vec![
            (2, "Google Map's Marker Document is unset: set it from a Firestore document (a Backend Query, a Document variable).".into()),
            (2, "Google Map's Marker Documents can't show markers: its Backend Query isn't a Firestore one (Query Collection or Document from Reference). Documents must include a LatLng field.".into()),
            (2, "Google Map's Marker Documents can't show markers: the collection notes has no LatLng field. Documents must include a LatLng field.".into()),
        ]);
        assert!(super::rules(&p, p.pages[0].root.find(unset_id).unwrap()).len() == 1);

        // A Document variable (no query): Firestore comes with the map.
        let mut q = Project::blank("Map");
        q.collections = p.collections.clone();
        q.settings = p.settings.clone();
        let mut spot = Variable::new("spot", VarType::Document, "");
        spot.data_type = "places".into();
        q.app_state.push(spot);
        let mut reference = Variable::new("spotRef", VarType::DocumentReference, "");
        reference.data_type = "places".into();
        q.app_state.push(reference);
        assert!(!crate::inspector_export::uses_firestore(&q));
        q.pages[0].root.children.push(map("Single", "marker_document", Some(Binding::new(Source::AppState, "spotRef"))));
        assert!(!crate::inspector_export::uses_firestore(&q) && !crate::codegen::pubspec(&q).text.contains("cloud_firestore"));
        let why = super::rules(&q, &q.pages[0].root.children[0]);
        assert!(why[0].1.contains("spotRef is a DocumentReference: read its document with a Document from Reference Backend Query"), "{why:?}");
        q.pages[0].root.children[0] = map("Single", "marker_document", Some(Binding::new(Source::AppState, "spot")));
        assert!(super::rules(&q, &q.pages[0].root.children[0]).is_empty());
        assert!(crate::codegen::widgets_page_file(&q, &q.pages[0]).text.contains("markers: [spot].map((e) => latLngOf(e is Map ? e['where'] : null)).whereType<LatLng>().toList(),"));
        assert!(crate::inspector_export::uses_firestore(&q));
        let pubspec = crate::codegen::pubspec(&q).text;
        assert!(pubspec.contains("cloud_firestore") && pubspec.contains("firebase_core"), "{pubspec}");
        assert!(crate::variable_sources::export_file(&q).text.contains("await Firebase.initializeApp()"));
        // Marker Type Document with no markers: nothing to say.
        q.pages[0].root.children[0].props.spec.insert("markers".into(), "None".into());
        assert!(super::rules(&q, &q.pages[0].root.children[0]).is_empty() && !crate::inspector_export::uses_firestore(&q));
    }

    /// A Firestore document's LatLng field is a GeoPoint (latitude / longitude): `latLngOf` reads it, as any object
    /// with them, and still refuses what isn't a point.
    #[test]
    fn lat_lng_of_reads_a_firestore_geopoint() {
        let file = crate::codegen::Names::STANDARD.apply(crate::widgets::dart_helpers::LAT_LNG_FILE);
        assert!(file.contains("  try {\n    final lat = value.latitude;\n    final lng = value.longitude;\n    if (lat is num && lng is num) return LatLng(lat.toDouble(), lng.toDouble());\n  } on NoSuchMethodError {"), "{file}");
        assert!(file.contains("if (value is num || value is bool || value is Iterable) return null;"));
    }

    /// Decided 17/11: Marker Icon "Asset" has a Marker Image row right after it (shown only with Asset); the image is
    /// FullGoogleMap's markerImage (BitmapDescriptor.asset), exported with the project's assets; the agent sets it as
    /// markerImage. Default, or Asset without an image, keeps the hue's default marker.
    #[test]
    fn an_asset_marker_icon_exports_its_image() {
        use crate::widget_specs as ws;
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
        let set = |p: &mut Project, props: Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, json!({ "markerIcon": "asset", "markerImage": image })).unwrap();
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let path = crate::media::export_path(&image);
        assert!(path.starts_with("assets/images/pin_"), "{path}");
        assert!(code.contains(&format!("markerHue: BitmapDescriptor.hueViolet, markerImage: '{path}', centerOnMarkerTap: true),")), "{code}");
        // Asset without an image: the default marker, as before.
        assert_eq!(code.matches("markerImage:").count(), 1, "{code}");
        let widgets = crate::codegen::widgets_file(&p).text;
        assert!(widgets.contains("gm.BitmapDescriptor.asset(const ImageConfiguration(size: Size.square(48)), image)") && widgets.contains("final String? markerImage;"), "{widgets}");
        assert!(crate::codegen::pubspec(&p).text.contains(&format!("    - {path}\n")));
        // An image only on the map (not in the project's assets) is exported too.
        p.assets.clear();
        assert!(crate::media::sources(&p).contains(&image));
        // Default: no markerImage.
        set(&mut p, json!({ "markerIcon": null })).unwrap();
        assert!(!crate::codegen::widgets_page_file(&p, &p.pages[0]).text.contains("markerImage:"));
        assert!(!crate::media::sources(&p).contains(&image));
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::GoogleMap).unwrap();
        assert_eq!(schema["props"]["markerImage"]["type"], json!("string"));
    }
}
