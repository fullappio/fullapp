use super::{ColorRef, TextLook, PROJECT_FORMAT};
use serde_json::{json, Value};

/// Bring a saved project's JSON to this build's layout in memory, in place: a newer format is refused, each format
/// step runs, then compact widget trees (format 2 and later) are filled back from their templates (crate::core::storage).
pub fn upgrade(v: &mut serde_json::Value) -> Result<(), String> {
    if upgrade_keeping_trees(v)? {
        crate::core::storage::expand_project(v)?;
    }
    Ok(())
}

/// `upgrade` without filling the widget trees back: says whether they are compact (format 2 and later), for a reader
/// that completes them itself (the agent's, which also reads the registry's prop names: ai_builder::fix_node).
pub fn upgrade_keeping_trees(v: &mut serde_json::Value) -> Result<bool, String> {
    let format = v.get("format_version").and_then(|f| f.as_u64()).unwrap_or(1);
    if format > PROJECT_FORMAT as u64 {
        return Err(format!("This project was saved by a newer version of FullApp (format {format}; this one reads up to {PROJECT_FORMAT})."));
    }
    // One step per format, oldest first, on the JSON as saved (widget trees still compact). Format 1 → 2: nothing
    // to convert (format 1 saved every widget whole). A step that changes a default of `widgets::template` must
    // write the old default into the compact widgets of older files first (golden/template/).
    // Format 2 → 3: a SlidableListTile takes the ListTile's props (its template is unchanged).
    if format < 3 {
        crate::core::storage::each_widget(v, &mut slidable_list_tile_to_format_3);
    }
    // Format 3 → 4: a new PaginatedDataTable is Expanded (flex 1, as FlutterFlow adds it); an older compact one that
    // left its flex out had the old default, 0.
    if (2..4).contains(&format) {
        crate::core::storage::each_widget(v, &mut data_table_to_format_4);
    }
    // Format 4 → 5: the stored fields of other kinds (an older format wrote every field of `Props` on every widget, a
    // PageView's dots on a Text) take a new widget's value, so that a widget holds only its kind's groups.
    if format < 5 && !SKIP_PROPS_STEP.with(|s| s.get()) {
        crate::core::storage::each_widget(v, &mut crate::core::storage::strip_foreign_props);
    }
    // Format 6 → 7: one code style (the setting « Style du code » of PLAN_CODE_PROPRE.md phase 4 is read and dropped),
    // and an older Barcode keeps the value it showed (a new one has FullApp's).
    if format < 7 {
        if let Some(settings) = v.get_mut("settings").and_then(|s| s.as_object_mut()) {
            settings.remove(OLD_CODE_STYLE_SETTING);
        }
        crate::core::storage::each_widget(v, &mut barcode_to_format_7);
    }
    // Format 7 → 8: the defaults and choice labels the « Widgets » parity took from the original; an older widget that
    // left one out keeps format 7's (crate::core::storage::upgrade_to_format_8).
    if format < 8 {
        crate::core::storage::each_widget(v, &mut |w| crate::core::storage::upgrade_to_format_8(w, format >= 2));
    }
    if format < 9 {
        crate::core::storage::each_widget(v, &mut fields_to_format_9);
    }
    if let Some(o) = v.as_object_mut() { o.insert("format_version".into(), PROJECT_FORMAT.into()); }
    Ok(format >= 2)
}

thread_local! {
    /// Tests: read files without the props-by-kind step, to compare with what it gives.
    pub(crate) static SKIP_PROPS_STEP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The project setting that held the code style of phase 4 (« FlutterFlow » or « Standard »): an older project's
/// value is read and dropped when it is opened (crate::core::model, format step 6 → 7).
pub const OLD_CODE_STYLE_SETTING: &str = "export.code_style";

/// The bindings a SlidableListTile of format 1 or 2 kept without showing or exporting them, which the ListTile's
/// panel and code read: Icon Color's, Dense's, the icons', the corners', the looks' (right::look_keys).
const SLIDABLE_UNREAD_BEFORE_FORMAT_3: [&str; 16] = ["color", "dense", "leading_icon", "trailing_icon", "radius_tl", "radius_tr", "radius_bl", "radius_br",
    "title_font_size", "title_text_color", "title_line_height", "title_letter_spacing", "subtitle_font_size", "subtitle_text_color", "subtitle_line_height", "subtitle_letter_spacing"];

/// A SlidableListTile used to export its title and subtitle in the theme styles `style` and `subtitle_style` (Title
/// Large and Label Medium when left out), its trailing icon without colour or size, Color and Border Radius, and
/// nothing else it kept (a ListTile made slidable keeps its props). It becomes the ListTile showing the same: those
/// theme styles in the looks of its title and subtitle, which are otherwise a new tile's (Primary Text, Secondary
/// Text), and what it neither showed nor exported back to a new tile's: Dense off, Content Padding and the corners
/// unset, no leading icon, the trailing icon's size 24 and colour unset, none of their variables. A tile without
/// actions (saved when the action was built in) keeps its icon and colour for slidable_list_tile::upgrade_slidable_tiles, which
/// moves them into an action. Other widgets are left as they are.
pub fn slidable_list_tile_to_format_3(node: &mut Value) {
    if node.get("kind").and_then(Value::as_str) != Some("SlidableListTile") {
        return;
    }
    let built_in_action = node.get("children").and_then(Value::as_array).is_some_and(|c| c.is_empty());
    let Some(o) = node.as_object_mut() else { return };
    let props = o.entry("props").or_insert_with(|| json!({}));
    let Some(p) = props.as_object_mut() else { return };
    let style = |p: &serde_json::Map<String, Value>, key: &str, old_default: &str| p.get(key).and_then(Value::as_str).unwrap_or(old_default).to_string();
    let (title, subtitle) = (style(p, "style", "Title Large"), style(p, "subtitle_style", "Label Medium"));
    let list_tile = p.entry("list_tile").or_insert_with(|| json!({}));
    if !list_tile.is_object() { *list_tile = json!({}); }
    list_tile["title"] = json!(TextLook::new(&title, "Primary Text"));
    list_tile["subtitle"] = json!(TextLook::new(&subtitle, "Secondary Text"));
    list_tile["dense"] = json!(false);
    list_tile["content_padding"] = Value::Null;
    list_tile["radius"] = Value::Null;
    // No longer read: a new tile's, which the saved file leaves out.
    p.insert("style".into(), json!("Title Large"));
    p.insert("subtitle_style".into(), json!("Label Medium"));
    p.insert("icon_size".into(), json!(24.0));
    if !built_in_action { p.insert("color".into(), json!(ColorRef::None)); }
    if let Some(spec) = p.get_mut("spec").and_then(Value::as_object_mut) { spec.remove("leading_icon"); }
    if let Some(bindings) = p.get_mut("bindings").and_then(Value::as_object_mut) {
        bindings.retain(|k, _| !SLIDABLE_UNREAD_BEFORE_FORMAT_3.contains(&k.as_str()));
    }
}

/// Format 3 → 4 (`model::upgrade`): a PaginatedDataTable saved compact before its template became Expanded (flex 1)
/// and that left its flex out had the old default, 0, written back so that it keeps it. Other widgets are left as
/// they are.
pub fn data_table_to_format_4(node: &mut serde_json::Value) {
    if node.get("kind").and_then(serde_json::Value::as_str) != Some("PaginatedDataTable") {
        return;
    }
    let Some(o) = node.as_object_mut() else { return };
    let props = o.entry("props").or_insert_with(|| serde_json::json!({}));
    if let Some(p) = props.as_object_mut() {
        p.entry("flex").or_insert(serde_json::json!(0));
    }
}

/// The stored text of a new Barcode (Node::new), not shown by the panel nor the canvas.
pub const BARCODE_NEW_TEXT: &str = "123456789012";
/// A Barcode's value until format 7, the original's: written into the older Barcodes that had no value of their own.
const BARCODE_OLD_VALUE: &str = "https://flutterflow.io/";

/// Format 6 → 7 (crate::core::model::upgrade), on a widget as saved: a Barcode that showed the old default value (no
/// Barcode Value of its own, none from a variable, no older Data read instead) keeps it, written into its own value;
/// a new Barcode starts with `NEW_VALUE`.
pub fn barcode_to_format_7(node: &mut serde_json::Value) {
    if node.get("kind").and_then(serde_json::Value::as_str) != Some("Barcode") { return; }
    let Some(o) = node.as_object_mut() else { return };
    let props = o.entry("props").or_insert_with(|| serde_json::json!({}));
    let Some(p) = props.as_object_mut() else { return };
    let bound = |key: &str| p.get("bindings").and_then(|b| b.get(key)).is_some_and(|b| !b.is_null());
    let text = p.get("text").and_then(serde_json::Value::as_str).unwrap_or(BARCODE_NEW_TEXT);
    let old_data = bound("text") || (!text.is_empty() && text != BARCODE_NEW_TEXT);
    if p.get("spec").and_then(|s| s.get("value")).is_some() || bound("value") || old_data { return; }
    let spec = p.entry("spec").or_insert_with(|| serde_json::json!({}));
    if let Some(spec) = spec.as_object_mut() { spec.insert("value".into(), BARCODE_OLD_VALUE.into()); }
}

pub fn fields_to_format_9(node: &mut Value) {
    let kind = node.get("kind").and_then(|k| serde_json::from_value::<crate::core::model::Kind>(k.clone()).ok());
    let Some(o) = node.as_object_mut() else { return };
    let Some(Value::Object(fields)) = o.get_mut("inspector").and_then(Value::as_object_mut).and_then(|i| i.remove("widget_fields")) else { return };
    if fields.is_empty() { return; }
    let props = o.entry("props").or_insert_with(|| json!({}));
    if !props.is_object() { *props = json!({}); }
    let Some(p) = props.as_object_mut() else { return };
    for (key, input) in fields {
        if !key.starts_with("sem_") && kind.is_some_and(|k| crate::widget::field::find(k, &key).is_none()) { continue; }
        let value = input.get("value").and_then(Value::as_str).unwrap_or_default().to_string();
        let spec = p.entry("spec").or_insert_with(|| json!({}));
        if !spec.is_object() { *spec = json!({}); }
        spec[key.as_str()] = value.into();
        if let Some(variable) = input.get("variable").filter(|v| !v.is_null()) {
            let bindings = p.entry("bindings").or_insert_with(|| json!({}));
            if !bindings.is_object() { *bindings = json!({}); }
            bindings[key.as_str()] = variable.clone();
        }
    }
}

pub fn widget_to_current(node: &mut Value) {
    fields_to_format_9(node);
    for c in node.get_mut("children").and_then(Value::as_array_mut).into_iter().flatten() {
        widget_to_current(c);
    }
}
