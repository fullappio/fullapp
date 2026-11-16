//! DropDown in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): FlutterFlowDropDown with its options
//! (crate::widgets::options), option labels, initial option, hint, multi select, search, text style (the text props
//! of crate::widgets::text) and the menu's style rows (spec rows, `ROWS`).
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): the ⚙ of Initial Option Value, Text Color ("text_color"), Max
//! Height, Hides Underline, the menu offset and the icon, and Max Height in %, are shown and saved, never exported;
//! the width is written as a number whatever its mode.

use super::panel::{Editor, PanelCtx, Row};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, SHADOWS, THEME_STYLE, UNDERLINE};
use super::{from, options, spec_lines, spec_prop, set_spec_lines, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::app::{MUTED, TEXT};
use crate::codegen::{color, dart_str, edge, icon, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, VarType};
use crate::right::{color_chip, dropdown, font_weight_label, lucide_text, number_box, padding_editor_labeled, size_cell, size_pair, spec_cell, spec_ui, style_combo, sub_section, switch_line, value_box};
use crate::widget_specs::{h, head, r, F, R};
use egui::{FontId, RichText, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::DropDown,
    description: "A dropdown menu of options (FlutterFlowDropDown) whose choice the page keeps; its On Selected actions run when one is picked. The options can come from a list variable (binding \"options\").",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
};

/// The menu's rows (right/strips/dropdown), drawn by right::spec_ui in ranges: 0..5 after Disable Dropdown, then
/// Fill Color | Menu Elevation (6..8), Border Width and Focus Border Color beside Border Color and Border Radius
/// (8, 9), Hides Underline, Fix Position (10..12), the menu offset (12..14) and the icon (14..).
pub(crate) static ROWS: &[R] = &[
    head("DropDown Multi Select"),
    r("Allow Multi Select", "multi", F::Switch(false)),
    head("DropDown Search"),
    r("Is Searchable", "search", F::Switch(false)),
    r("Search Hint Text", "search_hint", F::Text("Search...")).when("search"),
    // 3..: drawn by right.rs after the text style (right/strips/dropdown).
    r("Max Height", "max_h", F::Opt),
    h("Fill Color", "fill", F::Color("Secondary Background")), h("Menu Elevation", "elevation", F::Num(2.0)),
    h("Border Width", "border_w", F::Num(0.0)), h("Focus Border Color", "focus_border", F::Color("")),
    r("Hides Underline", "hides_underline", F::Switch(false)),
    r("Fix Position", "fix_position", F::Switch(false)),
    h("Horizontal", "offset_x", F::Opt), h("Vertical", "offset_y", F::Opt),
    r("Icon", "icon", F::Icon("keyboard_arrow_down_rounded")),
    h("Icon Size", "icon_size", F::Num(24.0)), h("Icon Color", "icon_color", F::Color("Secondary Text")),
];

static PROPS: [PropSpec; 37] = [
    options::OPTIONS,
    spec_prop!("showOptionLabels", "Add Option Labels", PropType::Bool, SpecValue::Bool, "option_labels", None, "optionLabels is written while on; null: off"),
    PropSpec { name: "optionLabels", label: "Option N Label", ty: PropType::Object, optional: true,
        help: "Flutter's optionLabels: the text shown for each option, in order (exported while showOptionLabels is on); null: never written",
        binding: None, fields: &["spec.option_label_list"],
        get: |p| spec_lines(p, "option_label_list"), set: |p, v| set_spec_lines(p, "option_label_list", "optionLabels", v) },
    PropSpec { name: "initialOption", label: "Initial Option Value", ty: PropType::Text, optional: false, help: "the option chosen at the start; empty for none (its ⚙ isn't exported)",
        binding: Some("initial_option"), fields: &["form.initial_option"],
        get: |p| json!(p.form.initial_option), set: |p, v| { p.form.initial_option = from("initialOption", v)?; Ok(()) } },
    PropSpec { name: "hintText", label: "Hint Text", ty: PropType::Text, optional: false, help: "shown while nothing is chosen", binding: Some("hint"), fields: &["hint"],
        get: |p| json!(p.hint), set: |p, v| { p.hint = from("hintText", v)?; Ok(()) } },
    PropSpec { name: "disabled", label: "Disable Dropdown", ty: PropType::Bool, optional: false, help: "", binding: None, fields: &["form.disabled"],
        get: |p| json!(p.form.disabled), set: |p, v| { p.form.disabled = from("disabled", v)?; Ok(()) } },
    spec_prop!("multiSelect", "Allow Multi Select", PropType::Bool, SpecValue::Bool, "multi", None, "several options can be chosen (onMultiChanged); null: off"),
    spec_prop!("searchable", "Is Searchable", PropType::Bool, SpecValue::Bool, "search", None, "a search field in the menu; null: off"),
    spec_prop!("searchHintText", "Search Hint Text", PropType::Text, SpecValue::Text, "search_hint", Some("search_hint"), "with searchable; null: \"Search...\""),
    spec_prop!("maxHeight", "Max Height", PropType::Number, SpecValue::Number, "max_h", Some("max_height"), "the menu's height limit; null or \"\": none (its ⚙ and the panel's % aren't exported)"),
    THEME_STYLE_PROP,
    FONT_FAMILY,
    FONT_WEIGHT,
    BOLD,
    FONT_SIZE,
    COLOR,
    LINE_HEIGHT,
    LETTER_SPACING,
    ITALIC,
    UNDERLINE,
    LINE_THROUGH,
    SHADOWS,
    spec_prop!("fillColor", "Fill Color", PropType::Color, SpecValue::Color, "fill", Some("fill"), "\"\": transparent; null: the stored fill (Secondary Background)"),
    // Not `elevation`: the stored `elevation` is another field (a widget's shadow).
    spec_prop!("menuElevation", "Menu Elevation", PropType::Number, SpecValue::Number, "elevation", Some("elevation"), "Flutter's elevation: the open menu's shadow; null: 2"),
    PropSpec { name: "borderColor", label: "Border Color", ty: PropType::Color, optional: true, help: "", binding: Some("border_color"), fields: &["border_color"],
        get: |p| super::color_value(&p.border_color), set: |p, v| { p.border_color = super::color_from("borderColor", v)?; Ok(()) } },
    spec_prop!("borderWidth", "Border Width", PropType::Number, SpecValue::Number, "border_w", Some("border_w"), "null: 0"),
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "", binding: Some("radius"), fields: &["radius"],
        get: |p| json!(p.radius), set: |p, v| { p.radius = from("borderRadius", v)?; Ok(()) } },
    spec_prop!("focusBorderColor", "Focus Border Color", PropType::Color, SpecValue::Color, "focus_border", Some("focus_border"), "the border while focused; null or \"\": none"),
    spec_prop!("margin", "Margin", PropType::Object, SpecValue::Padding, "margin", None, "[start, top, end, bottom] inside the field; null: [12, 0, 12, 0]"),
    spec_prop!("hidesUnderline", "Hides Underline", PropType::Bool, SpecValue::Bool, "hides_underline", Some("hides_underline"), "null: off (its ⚙ isn't exported)"),
    spec_prop!("fixPosition", "Fix Position", PropType::Bool, SpecValue::Bool, "fix_position", None, "the menu opens under the field (Flutter's isOverButton: false); null: off"),
    spec_prop!("menuOffsetX", "Horizontal", PropType::Number, SpecValue::Number, "offset_x", Some("offset_x"), "Flutter's menuOffset dx; null: 0 (its ⚙ isn't exported)"),
    spec_prop!("menuOffsetY", "Vertical", PropType::Number, SpecValue::Number, "offset_y", Some("offset_y"), "Flutter's menuOffset dy; null: 0 (its ⚙ isn't exported)"),
    // Not `icon`: the stored `icon` is another field.
    spec_prop!("dropdownIcon", "Icon", PropType::Text, SpecValue::Text, "icon", Some("icon"), "Flutter's icon: a Material icon name; \"\" for none; null: keyboard_arrow_down_rounded (its ⚙ isn't exported)"),
    spec_prop!("iconSize", "Icon Size", PropType::Number, SpecValue::Number, "icon_size", Some("icon_size"), "null: 24"),
    spec_prop!("iconColor", "Icon Color", PropType::Color, SpecValue::Color, "icon_color", Some("icon_color"), "null: Secondary Text; \"\": Secondary Text"),
    PropSpec { name: "maxHeightUnit", label: "Max Height (%)", ty: PropType::Choice(&["%"]), optional: true, help: "\"%\": Max Height in % of the screen in the panel (not exported); null: pixels",
        binding: None, fields: &["spec.max_h_unit"],
        get: |p| p.spec.get("max_h_unit").map_or(serde_json::Value::Null, |u| json!(u)),
        set: |p, v| {
            match from::<Option<String>>("maxHeightUnit", v)? {
                Some(u) => { p.spec.insert("max_h_unit".into(), u); }
                None => { p.spec.remove("max_h_unit"); }
            }
            Ok(())
        } },
];

const THEME_STYLE_PROP: PropSpec = PropSpec { help: "a theme text style; empty for Body Medium (the panel writes Body Medium)", ..THEME_STYLE };

/// The Define Options section of a DropDown (right/strips/dropdown).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// The options (each with its label while Add Option Labels is on), Initial Configuration, Disable Dropdown, multi
/// select and search, the text style, the size, max height and margin, the style rows and the icon.
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let k = Kind::DropDown;
    let id = ctx.id;
    let from_variable = options::options_from_variable(ui, ctx);
    let mut remove = None;
    let labels_on = ctx.props.spec.get("option_labels").is_some_and(|v| v == "true");
    let mut option_labels: Vec<String> = ctx.props.spec.get("option_label_list").map(|s| s.split('\n').map(str::to_string).collect()).unwrap_or_default();
    for i in 0..if from_variable { 0 } else { ctx.props.options.len() } {
        if options::option_field(ui, ctx, i) { remove = Some(i); }
        if labels_on {
            while option_labels.len() <= i { option_labels.push(String::new()); }
            ui.label(RichText::new(format!("Option {} Label", i + 1)).color(MUTED).size(12.5));
            ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut option_labels[i]).vertical_align(egui::Align::Center).id_salt(("dd-label", id, i)));
        }
    }
    let (theme, custom_icons, tokens) = (ctx.theme, ctx.custom_icons, ctx.spacing_tokens);
    let (bindings, choices) = (&mut *ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    if let Some(i) = remove { p.options.remove(i); if i < option_labels.len() { option_labels.remove(i); } }
    if !from_variable && options::add_option_clicked(ui) { options::add_option(p); }
    let mut on = labels_on;
    if switch_line(ui, "Add Option Labels", false, &mut on).changed() { p.spec.insert("option_labels".into(), on.to_string()); }
    if labels_on { p.spec.insert("option_label_list".into(), option_labels.join("\n")); }
    if sub_section(ui, "", "Initial Configuration") {
        let f = &mut p.form;
        options::text_with_translate_labeled(ui, id, "Initial Option Value", "initial_option", bindings, choices, &mut f.initial_option);
        options::text_with_translate_labeled(ui, id, "Hint Text", "hint", bindings, choices, &mut p.hint);
    }
    ui.add_space(2.0);
    ui.separator();
    switch_line(ui, "Disable Dropdown", true, &mut p.form.disabled);
    spec_ui(ui, k, id, p, theme, bindings, choices, custom_icons, tokens, 0..5);
    if sub_section(ui, "", "DropDown Text Style") {
        text_look(ui, id, p, theme, bindings, choices);
    }
    if sub_section(ui, "", "DropDown Properties") {
        size_pair(ui, k, id, p, bindings, choices);
        let mut max = crate::widget_specs::opt(p, k, "max_h");
        let mut pct = p.spec.get("max_h_unit").is_some_and(|u| u == "%");
        if size_cell(ui, ("dd-max", id), "Max Height", &mut max, &mut pct, |ui| crate::bindings::variable_button(ui, "Max Height", id, "max_height", VarType::Double, bindings, choices)) {
            p.spec.insert("max_h".into(), max.map(|v| v.to_string()).unwrap_or_default());
            if pct { p.spec.insert("max_h_unit".into(), "%".into()); } else { p.spec.remove("max_h_unit"); }
        }
        let mut margin = crate::widget_specs::pad(p, k, "margin");
        if p.spec.get("margin").is_none() { margin = [12.0, 0.0, 12.0, 0.0]; }
        let before = margin;
        padding_editor_labeled(ui, Some("Margin"), &mut margin, tokens);
        if margin != before { p.spec.insert("margin".into(), format!("{},{},{},{}", margin[0], margin[1], margin[2], margin[3])); }
    }
    if sub_section(ui, "", "DropDown Style") {
        spec_ui(ui, k, id, p, theme, bindings, choices, custom_icons, tokens, 6..8);
        ui.columns(2, |cols| {
            crate::bindings::row_keyed(&mut cols[0], "Border Color", id, "border_color", VarType::Color, bindings, choices, |ui| color_chip(ui, ("dd-border", id), &mut p.border_color, theme, ColorRef::None));
            spec_cell(&mut cols[1], k, id, p, theme, bindings, choices, custom_icons, tokens, &ROWS[8]);
        });
        ui.columns(2, |cols| {
            crate::bindings::row_keyed(&mut cols[0], "Border Radius", id, "radius", VarType::Double, bindings, choices, |ui| { value_box(ui, ("dd-radius", id), &mut p.radius); });
            spec_cell(&mut cols[1], k, id, p, theme, bindings, choices, custom_icons, tokens, &ROWS[9]);
        });
        spec_ui(ui, k, id, p, theme, bindings, choices, custom_icons, tokens, 10..12);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Menu Offset").color(MUTED).size(12.5));
            if ui.add(egui::Button::new(lucide_text('\u{e148}', 13.0).color(MUTED)).frame(false)).on_hover_text("Reset Menu Offset").clicked() { p.spec.remove("offset_x"); p.spec.remove("offset_y"); }
        });
        spec_ui(ui, k, id, p, theme, bindings, choices, custom_icons, tokens, 12..14);
    }
    if sub_section(ui, "", "Icon Properties") {
        spec_ui(ui, k, id, p, theme, bindings, choices, custom_icons, tokens, 14..usize::MAX);
    }
}

/// The DropDown's text style (right/strips/dropdown): no Styling or Text Align, the weight full width; an empty
/// theme style is written Body Medium; Shadows and Text Overflow Replacement are drawn, inert.
fn text_look(ui: &mut Ui, id: u64, p: &mut crate::model::Props, theme: &crate::model::Theme, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice]) {
    if p.style.is_empty() { p.style = "Body Medium".into(); }
    ui.label(RichText::new("Theme Text Style").color(MUTED).size(12.5));
    style_combo(ui, ("dd-style", id), &mut p.style, theme);
    let b = &mut p.button;
    ui.label(RichText::new("Font Family").color(MUTED).size(12.5));
    let family = if b.font_family.is_empty() { "Secondary Family".to_string() } else { b.font_family.clone() };
    dropdown(ui, &family, |ui| {
        for name in ["Primary Family", "Secondary Family"] { if ui.selectable_label(family == name, name).clicked() { b.font_family = if name == "Secondary Family" { String::new() } else { name.into() }; ui.close(); } }
        for name in crate::left::FONTS { if ui.selectable_label(b.font_family == *name, *name).clicked() { b.font_family = name.to_string(); ui.close(); } }
    });
    ui.label(RichText::new("Font Weight").color(MUTED).size(12.5));
    let weight = if p.bold { 600 } else if p.button.font_weight == 0 { 400 } else { p.button.font_weight };
    dropdown(ui, &font_weight_label(weight), |ui| {
        for w in [100u16, 200, 300, 400, 500, 600, 700, 800, 900] { if ui.selectable_label(weight == w, font_weight_label(w)).clicked() { p.bold = false; p.button.font_weight = w; ui.close(); } }
    });
    let def_size = theme.styles.iter().find(|s| s.name == p.style).map(|s| s.size).unwrap_or(14.0);
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Font Size", id, "font_size", VarType::Double, bindings, choices, |ui| {
            let mut size = if p.font_size > 0.0 { p.font_size } else { def_size };
            if value_box(ui, ("dd-size", id), &mut size) { p.font_size = size; }
        });
        crate::bindings::row_keyed(&mut cols[1], "Text Color", id, "text_color", VarType::Color, bindings, choices, |ui| {
            ui.data_mut(|d| d.insert_temp(egui::Id::new("color_chip_inherit"), true));
            let default = ColorRef::theme("Primary Text");
            let mut colour = if p.color == ColorRef::None { default.clone() } else { p.color.clone() };
            color_chip(ui, ("dd-color", id), &mut colour, theme, default.clone());
            if colour != default || p.color != ColorRef::None { p.color = colour; }
            ui.data_mut(|d| d.remove::<bool>(egui::Id::new("color_chip_inherit")));
        });
    });
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Line Height", id, "line_height", VarType::Double, bindings, choices, |ui| { number_box(ui, ("dd-lh", id), &mut p.button.line_height); });
        crate::bindings::row_keyed(&mut cols[1], "Letter Spacing", id, "letter_spacing", VarType::Double, bindings, choices, |ui| { number_box(ui, ("dd-ls", id), &mut p.button.letter_spacing); });
    });
    ui.label(RichText::new("Shadows").font(FontId::new(13.0, crate::render::bold_family())).color(TEXT));
    let _ = crate::settings_ui::add_animated(ui, "Add Shadow", true);
    ui.label(RichText::new("Text Overflow Replacement").color(MUTED).size(12.5));
    dropdown(ui, "Unspecified", |ui| { let _ = ui.selectable_label(true, "Unspecified"); });
}

/// FlutterFlowDropDown over several lines (right/strips/dropdown): the options, onChanged, width, hint, colours,
/// border, initial option, Disable, multi select, search, max height, elevation, border width, margin, underline,
/// position, focus colour, offset, icon, option labels and the text style.
pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let (head, body) = options::on_changed(g, n);
    let fill = if p.spec.contains_key("fill") { g.spec_color(p, k, "fill").unwrap_or_else(|| "Colors.transparent".into()) } else { g.bound_color(p, "fill", &p.fill) };
    let margin = if p.spec.contains_key("margin") { ws::pad(p, k, "margin") } else { [12.0, 0.0, 12.0, 0.0] };
    let icon_name = ws::text(p, k, "icon");
    let offset = ws::opt(p, k, "offset_x").is_some() || ws::opt(p, k, "offset_y").is_some();
    let multi = ws::on(p, k, "multi");
    Call::new("FlutterFlowDropDown<String>")
        .arg("options", options::options_code(g, p, &options::written(g, p)))
        .arg_callback("onChanged", head, body)
        .arg("width", format!("{:.1}", g.number(p, "width", p.width)))
        .arg("hintText", g.bound_text(p, "hint", &p.hint))
        .arg("fillColor", fill)
        .arg("borderColor", g.bound_color(p, "border_color", &p.border_color))
        .arg("borderRadius", format!("{:.1}", g.number(p, "radius", p.radius)))
        .arg_if(!p.form.initial_option.trim().is_empty(), "initialOption", || dart_str(p.form.initial_option.trim()))
        .arg_if(p.form.disabled, "disabled", || "true".into())
        .arg_if(multi, "multiSelect", || "true".into())
        .arg_if(multi, "onMultiChanged", || format!("(vals) => safeSetState(() {{ _ffValues['{}'] = vals; }})", n.id))
        // Both on one line, as the export has always written them.
        .arg_if(ws::on(p, k, "search"), "searchable", || format!("true, searchHintText: {}", g.spec_text(p, k, "search_hint")))
        .arg_if(ws::opt(p, k, "max_h").is_some(), "maxHeight", || format!("{:.1}", ws::opt(p, k, "max_h").unwrap_or_default()))
        .arg("elevation", format!("{:.1}", g.number(p, "elevation", ws::num(p, k, "elevation"))))
        .arg("borderWidth", format!("{:.1}", g.number(p, "border_w", ws::num(p, k, "border_w"))))
        .arg("margin", edge(&margin))
        .arg_if(ws::on(p, k, "hides_underline"), "hidesUnderline", || "true".into())
        .arg_if(ws::on(p, k, "fix_position"), "isOverButton", || "false".into())
        .arg_if(g.spec_color(p, k, "focus_border").is_some(), "focusBorderColor", || g.spec_color(p, k, "focus_border").unwrap_or_default())
        .arg_if(offset, "menuOffset", || format!("const Offset({:.1}, {:.1})", ws::opt(p, k, "offset_x").unwrap_or(0.0), ws::opt(p, k, "offset_y").unwrap_or(0.0)))
        .arg_if(!icon_name.is_empty(), "icon", || format!("Icon({}, color: {}, size: {:.1})", icon(&icon_name), g.spec_color(p, k, "icon_color").unwrap_or_else(|| color(&ColorRef::theme("Secondary Text"))), g.number(p, "icon_size", ws::num(p, k, "icon_size"))))
        .arg_if(p.spec.get("option_labels").is_some_and(|v| v == "true"), "optionLabels", || {
            let labels: Vec<String> = p.spec.get("option_label_list").map(|s| s.split('\n').map(|l| g.text(l)).collect()).unwrap_or_default();
            format!("[{}]", labels.join(", "))
        })
        .arg("textStyle", g.text_style_code(p, if p.style.is_empty() { "Body Medium" } else { &p.style }))
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(Kind::DropDown).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["options"]["default"], json!(["Option 1", "Option 2", "Option 3"]));
        assert_eq!(props["options"]["bindable"], json!("options"));
        assert_eq!(props["hintText"]["default"], json!("Select..."));
        assert_eq!(props["multiSelect"]["default"], json!(null));
        assert_eq!(props["borderRadius"]["default"], json!(8.0));
        assert_eq!(props["menuElevation"]["bindable"], json!("elevation"));
        assert_eq!(props["margin"]["type"], json!("object"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("DropDown");
        let drop = Node::new(Kind::DropDown);
        let id = drop.id;
        p.pages[0].root.children.push(drop);
        let set = json!({ "options": ["Small", "Large"], "initialOption": "Large", "hintText": "Size", "multiSelect": true, "searchable": true, "searchHintText": "Find",
            "maxHeight": 300, "fillColor": "", "menuElevation": 4.5, "borderColor": "#FF5722", "borderWidth": 1, "borderRadius": 6, "focusBorderColor": "Primary",
            "margin": [8, 0, 8, 0], "fixPosition": true, "menuOffsetY": 6, "dropdownIcon": "expand_more", "iconColor": "Primary", "showOptionLabels": true, "optionLabels": ["S", "L"],
            "fontSize": 15, "themeStyle": "Body Small" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.spec.get("margin").map(String::as_str), n.props.spec.get("fill").map(String::as_str), n.props.spec.get("option_label_list").map(String::as_str)), (Some("8,0,8,0"), Some(""), Some("S\nL")));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = format!("            FlutterFlowDropDown<String>(\n              options: ['Small', 'Large'],\n              onChanged: (val) async {{\nsafeSetState(() {{ _ffValues['{id}'] = val; }});\n}},\n              width: 200.0,\n              hintText: 'Size',\n              fillColor: Colors.transparent,\n              borderColor: Color(0xFFFF5722),\n              borderRadius: 6.0,\n              initialOption: 'Large',\n              multiSelect: true,\n              onMultiChanged: (vals) => safeSetState(() {{ _ffValues['{id}'] = vals; }}),\n              searchable: true, searchHintText: 'Find',\n              maxHeight: 300.0,\n              elevation: 4.5,\n              borderWidth: 1.0,\n              margin: EdgeInsetsDirectional.fromSTEB(8.0, 0.0, 8.0, 0.0),\n              isOverButton: false,\n              focusBorderColor: FlutterFlowTheme.of(context).primary,\n              menuOffset: const Offset(0.0, 6.0),\n              icon: Icon(Icons.expand_more, color: FlutterFlowTheme.of(context).primary, size: 24.0),\n              optionLabels: ['S', 'L'],\n              textStyle: FlutterFlowTheme.of(context).bodySmall.override(color: FlutterFlowTheme.of(context).primaryText, fontSize: 15.0),\n            ),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["margin"], &view["props"]["fillColor"], &view["props"]["optionLabels"]), (&json!([8, 0, 8, 0]), &json!(""), &json!(["S", "L"])));
        assert!(view["props"].get("spec").is_none(), "{view}");
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "margin": [1, 2] }) }).is_err());
    }
}
