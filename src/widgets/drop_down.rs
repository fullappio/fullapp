//! DropDown in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): FlutterFlowDropDown with its options
//! (crate::widgets::options), option labels, initial option, hint, multi select, search, text style (the text props
//! of crate::widgets::text) and the menu's style rows (spec rows, `ROWS`). The panel keeps Text Color's ⚙ under
//! "text_color" (the agent's under "color"), Max Height's under "max_height".

use super::panel::{Editor, PanelCtx, Row};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, THEME_STYLE, UNDERLINE};
use super::{from, options, spec_lines, spec_prop, set_spec_lines, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::app::{MUTED, TEXT};
use crate::codegen::{color, dart_str, edge, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, Kind, Node, TextOverflowMode, Trigger, VarType};
use crate::right::{color_chip, dropdown, font_weight_label, lucide_text, number_box, padding_editor_labeled, size_cell, size_pair, spec_cell, spec_ui, style_combo, sub_section, switch_line, value_box};
use crate::widget_specs::{h, head, r, F, R};
use egui::{FontId, RichText, Ui};
use serde_json::json;

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::DropDown,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: ROWS,
    title: None,
    packages: &[],
    stored: &[],
    description: "A dropdown menu of options, exported as Flutter's DropdownButtonFormField (DropdownMenu when searchable; «drop_down» for several choices) whose choice the page keeps; its On Selected actions run when one is picked. The options can come from a list variable (binding \"options\").",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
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

static PROPS: [PropSpec; 38] = [
    options::OPTIONS,
    spec_prop!("showOptionLabels", "Add Option Labels", PropType::Bool, SpecValue::Bool, "option_labels", None, "optionLabels is written while on; null: off"),
    PropSpec { name: "optionLabels", label: "Option N Label", ty: PropType::Object, optional: true,
        help: "Flutter's optionLabels: the text shown for each option, in order (exported while showOptionLabels is on); null: never written",
        binding: None, fields: &["spec.option_label_list"],
        get: |p| spec_lines(p, "option_label_list"), set: |p, v| set_spec_lines(p, "option_label_list", "optionLabels", v) },
    PropSpec { name: "initialOption", label: "Initial Option Value", ty: PropType::Text, optional: false, help: "the option chosen at the start; empty for none",
        binding: Some("initial_option"), fields: &["form.initial_option"],
        get: |p| json!(p.form().initial_option), set: |p, v| { p.form_mut().initial_option = from("initialOption", v)?; Ok(()) } },
    PropSpec { name: "hintText", label: "Hint Text", ty: PropType::Text, optional: false, help: "shown while nothing is chosen", binding: Some("hint"), fields: &["hint"],
        get: |p| json!(p.hint()), set: |p, v| { *p.hint_mut() = from("hintText", v)?; Ok(()) } },
    PropSpec { name: "disabled", label: "Disable Dropdown", ty: PropType::Bool, optional: false, help: "", binding: None, fields: &["form.disabled"],
        get: |p| json!(p.form().disabled), set: |p, v| { p.form_mut().disabled = from("disabled", v)?; Ok(()) } },
    spec_prop!("multiSelect", "Allow Multi Select", PropType::Bool, SpecValue::Bool, "multi", None, "several options can be chosen (onMultiChanged); null: off"),
    spec_prop!("searchable", "Is Searchable", PropType::Bool, SpecValue::Bool, "search", None, "a search field in the menu; null: off"),
    spec_prop!("searchHintText", "Search Hint Text", PropType::Text, SpecValue::Text, "search_hint", Some("search_hint"), "with searchable; null: \"Search...\""),
    spec_prop!("maxHeight", "Max Height", PropType::Number, SpecValue::Number, "max_h", Some("max_height"), "the menu's height limit (in % of the screen's height with maxHeightUnit); null or \"\": none"),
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
    PropSpec { help: "the options' text overflow (textOverflow)", ..OVERFLOW },
    spec_prop!("fillColor", "Fill Color", PropType::Color, SpecValue::Color, "fill", Some("fill"), "\"\": transparent; null: the stored fill (Secondary Background)"),
    // Not `elevation`: the stored `elevation` is another field (a widget's shadow).
    spec_prop!("menuElevation", "Menu Elevation", PropType::Number, SpecValue::Number, "elevation", Some("elevation"), "Flutter's elevation: the open menu's shadow; null: 2"),
    PropSpec { name: "borderColor", label: "Border Color", ty: PropType::Color, optional: true, help: "", binding: Some("border_color"), fields: &["border_color"],
        get: |p| super::color_value(p.border_color()), set: |p, v| { *p.border_color_mut() = super::color_from("borderColor", v)?; Ok(()) } },
    spec_prop!("borderWidth", "Border Width", PropType::Number, SpecValue::Number, "border_w", Some("border_w"), "null: 0"),
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false, help: "", binding: Some("radius"), fields: &["radius"],
        get: |p| json!(p.radius()), set: |p, v| { *p.radius_mut() = from("borderRadius", v)?; Ok(()) } },
    spec_prop!("focusBorderColor", "Focus Border Color", PropType::Color, SpecValue::Color, "focus_border", Some("focus_border"), "the border while focused; null or \"\": none"),
    spec_prop!("margin", "Margin", PropType::Object, SpecValue::Padding, "margin", None, "[start, top, end, bottom] inside the field; null: [12, 0, 12, 0]"),
    spec_prop!("hidesUnderline", "Hides Underline", PropType::Bool, SpecValue::Bool, "hides_underline", Some("hides_underline"), "null: off"),
    spec_prop!("fixPosition", "Fix Position", PropType::Bool, SpecValue::Bool, "fix_position", None, "the menu opens under the field (Flutter's isOverButton: false); null: off"),
    spec_prop!("menuOffsetX", "Horizontal", PropType::Number, SpecValue::Number, "offset_x", Some("offset_x"), "Flutter's menuOffset dx; null: 0"),
    spec_prop!("menuOffsetY", "Vertical", PropType::Number, SpecValue::Number, "offset_y", Some("offset_y"), "Flutter's menuOffset dy; null: 0"),
    // Not `icon`: the stored `icon` is another field.
    spec_prop!("dropdownIcon", "Icon", PropType::Text, SpecValue::Text, "icon", Some("icon"), "Flutter's icon: a Material icon name; \"\" for none; null: keyboard_arrow_down_rounded (a String variable on it keeps the icon)"),
    spec_prop!("iconSize", "Icon Size", PropType::Number, SpecValue::Number, "icon_size", Some("icon_size"), "null: 24"),
    spec_prop!("iconColor", "Icon Color", PropType::Color, SpecValue::Color, "icon_color", Some("icon_color"), "null: Secondary Text; \"\": Secondary Text"),
    PropSpec { name: "maxHeightUnit", label: "Max Height (%)", ty: PropType::Choice(&["%"]), optional: true, help: "\"%\": Max Height in % of the screen's height; null: pixels",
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

const THEME_STYLE_PROP: PropSpec = PropSpec { help: "a theme text style; empty for Body Medium", ..THEME_STYLE };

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
    for i in 0..if from_variable { 0 } else { ctx.props.options().len() } {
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
    if let Some(i) = remove { p.options_mut().remove(i); if i < option_labels.len() { option_labels.remove(i); } }
    if !from_variable && options::add_option_clicked(ui) { options::add_option(p); }
    let mut on = labels_on;
    if switch_line(ui, "Add Option Labels", false, &mut on).changed() { p.spec.insert("option_labels".into(), on.to_string()); }
    if labels_on { p.spec.insert("option_label_list".into(), option_labels.join("\n")); }
    if sub_section(ui, "", "Initial Configuration") {
        let f = p.form_mut();
        options::text_with_translate_labeled(ui, id, "Initial Option Value", "initial_option", bindings, choices, &mut f.initial_option);
        options::text_with_translate_labeled(ui, id, "Hint Text", "hint", bindings, choices, p.hint_mut());
    }
    ui.add_space(2.0);
    ui.separator();
    switch_line(ui, "Disable Dropdown", true, &mut p.form_mut().disabled);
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
            crate::bindings::row_keyed(&mut cols[0], "Border Color", id, "border_color", VarType::Color, bindings, choices, |ui| color_chip(ui, ("dd-border", id), p.border_color_mut(), theme, ColorRef::None));
            spec_cell(&mut cols[1], k, id, p, theme, bindings, choices, custom_icons, tokens, &ROWS[8]);
        });
        ui.columns(2, |cols| {
            crate::bindings::row_keyed(&mut cols[0], "Border Radius", id, "radius", VarType::Double, bindings, choices, |ui| { value_box(ui, ("dd-radius", id), p.radius_mut()); });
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
/// theme style shows as Body Medium (the export's) and stays empty until one is picked; Shadows (each one's x / y /
/// blur with ×, then "Add Shadow") and Text Overflow Replacement as the text block's (right::text_block).
fn text_look(ui: &mut Ui, id: u64, p: &mut crate::model::WidgetProps, theme: &crate::model::Theme, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice]) {
    ui.label(RichText::new("Theme Text Style").color(MUTED).size(12.5));
    let mut style = if p.style().is_empty() { "Body Medium".to_string() } else { p.style().clone() };
    let shown = style.clone();
    style_combo(ui, ("dd-style", id), &mut style, theme);
    if style != shown { *p.style_mut() = style; }
    let b = p.button_mut();
    ui.label(RichText::new("Font Family").color(MUTED).size(12.5));
    let family = if b.font_family.is_empty() { "Secondary Family".to_string() } else { b.font_family.clone() };
    dropdown(ui, &family, |ui| {
        for name in ["Primary Family", "Secondary Family"] { if ui.selectable_label(family == name, name).clicked() { b.font_family = if name == "Secondary Family" { String::new() } else { name.into() }; ui.close(); } }
        for name in crate::left::FONTS { if ui.selectable_label(b.font_family == *name, *name).clicked() { b.font_family = name.to_string(); ui.close(); } }
    });
    ui.label(RichText::new("Font Weight").color(MUTED).size(12.5));
    let weight = if p.bold() { 600 } else if p.button().font_weight == 0 { 400 } else { p.button().font_weight };
    dropdown(ui, &font_weight_label(weight), |ui| {
        for w in [100u16, 200, 300, 400, 500, 600, 700, 800, 900] { if ui.selectable_label(weight == w, font_weight_label(w)).clicked() { *p.bold_mut() = false; p.button_mut().font_weight = w; ui.close(); } }
    });
    let def_size = theme.styles.iter().find(|s| s.name == *p.style()).map(|s| s.size).unwrap_or(14.0);
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Font Size", id, "font_size", VarType::Double, bindings, choices, |ui| {
            let mut size = if p.font_size() > 0.0 { p.font_size() } else { def_size };
            if value_box(ui, ("dd-size", id), &mut size) { *p.font_size_mut() = size; }
        });
        crate::bindings::row_keyed(&mut cols[1], "Text Color", id, "text_color", VarType::Color, bindings, choices, |ui| {
            ui.data_mut(|d| d.insert_temp(egui::Id::new("color_chip_inherit"), true));
            let default = ColorRef::theme("Primary Text");
            let mut colour = if *p.color() == ColorRef::None { default.clone() } else { p.color().clone() };
            color_chip(ui, ("dd-color", id), &mut colour, theme, default.clone());
            if colour != default || *p.color() != ColorRef::None { *p.color_mut() = colour; }
            ui.data_mut(|d| d.remove::<bool>(egui::Id::new("color_chip_inherit")));
        });
    });
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Line Height", id, "line_height", VarType::Double, bindings, choices, |ui| { number_box(ui, ("dd-lh", id), &mut p.button_mut().line_height); });
        crate::bindings::row_keyed(&mut cols[1], "Letter Spacing", id, "letter_spacing", VarType::Double, bindings, choices, |ui| { number_box(ui, ("dd-ls", id), &mut p.button_mut().letter_spacing); });
    });
    ui.label(RichText::new("Shadows").font(FontId::new(13.0, crate::render::bold_family())).color(TEXT));
    let b = p.button_mut();
    let mut remove = None;
    for (i, shadow) in b.text_shadows.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            for (j, label) in ["x", "y", "blur"].iter().enumerate() {
                ui.label(RichText::new(*label).color(MUTED).size(11.0));
                ui.add(egui::DragValue::new(&mut shadow[j]).range(if j == 2 { 0.0..=100.0 } else { -50.0..=50.0 }));
            }
            if ui.small_button("×").clicked() { remove = Some(i); }
        });
    }
    if let Some(i) = remove { b.text_shadows.remove(i); }
    if crate::settings_ui::add_animated(ui, "Add Shadow", true).clicked() { b.text_shadows.push([2.0, 2.0, 4.0]); }
    ui.label(RichText::new("Text Overflow Replacement").color(MUTED).size(12.5));
    let shown = p.text_overflow().map(|m| m.label()).unwrap_or("Unspecified");
    dropdown(ui, shown, |ui| {
        if ui.selectable_label(p.text_overflow().is_none(), "Unspecified").clicked() { *p.text_overflow_mut() = None; ui.close(); }
        for mode in TextOverflowMode::ALL { if ui.selectable_label(p.text_overflow() == Some(mode), mode.label()).clicked() { *p.text_overflow_mut() = Some(mode); ui.close(); } }
    });
}

/// The dropdown's code: Flutter's widgets (`standard_code`), else `FullDropDown` (`full_code`).
pub fn code(g: &Gen, n: &Node) -> Call {
    standard_code(g, n).unwrap_or_else(|| full_code(g, n))
}

/// The dropdown in the standard style (PLAN_CODE_PROPRE.md, lot 4e): what FullDropDown/FlutterFlowDropDown builds,
/// written out with Flutter's widgets — `SizedBox(width)` › `DropdownButtonFormField<String>` with its
/// `InputDecoration`, or a `DropdownMenu<String>` when it is searchable. Their own state keeps the choice, as the old
/// widget's did; the page keeps it in its values (onChanged). Kept as FullDropDown: multi select (Flutter has no
/// dropdown of several choices), and a hint, fill or border colour, or initial option from a variable (the old widget
/// read a null as no hint, grey, transparent; it read the initial option once only), or option labels over options
/// from a variable.
fn standard_code(g: &Gen, n: &Node) -> Option<Call> {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let bound = |key: &str| p.bindings.contains_key(key);
    let labelled = p.spec.get("option_labels").is_some_and(|v| v == "true");
    if ws::on(p, k, "multi") || ["hint", "fill", "border_color", "initial_option", "hides_underline"].iter().any(|key| bound(key)) || (labelled && bound("options")) { return None; }
    let (head, body) = options::on_changed(g, n);
    let initial = (!p.form().initial_option.trim().is_empty()).then(|| dart_str(g.names, p.form().initial_option.trim()));
    let width = g.dimension(p, "width", p.width_mode, p.width);
    let max_height = if bound("max_height") { Some(g.number(p, "max_height", 0.0).to_string()) } else {
        ws::opt(p, k, "max_h").map(|v| if p.spec.get("max_h_unit").is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).height * {:.2}", v / 100.0) } else { format!("{v:.1}") })
    };
    let text_style = g.text_style_code(&text_props(g, p), if p.style().is_empty() { "Body Medium" } else { p.style() });
    let overflow = p.text_overflow().map(|m| m.dart());
    // Each option (its label when it has one), or the options of a list variable.
    let written = written(g, p);
    let labels: Vec<String> = if labelled { p.spec.get("option_label_list").map(|s| s.split('\n').map(|l| g.text(l)).collect()).unwrap_or_default() } else { vec![] };
    let label = |i: usize, value: &str| labels.get(i).cloned().unwrap_or_else(|| value.to_string());
    let options = crate::bindings::dart_value(g.project, p, "options");
    if ws::on(p, k, "search") {
        let entries = match &options {
            Some(list) => format!("[for (final option in {list}) DropdownMenuEntry(value: option, label: option)]"),
            None => format!("[{}]", written.iter().enumerate().map(|(i, v)| format!("DropdownMenuEntry(value: {v}, label: {})", label(i, v))).collect::<Vec<_>>().join(", ")),
        };
        let mut c = Call::new("DropdownMenu<String>");
        if let Some(w) = &width { c = c.arg("width", w.clone()); }
        return Some(c.arg_if(p.form().disabled, "enabled", || "false".into())
            .arg("enableFilter", "true")
            .arg("enableSearch", "true")
            .arg("hintText", g.spec_text(p, k, "search_hint"))
            .arg_if(initial.is_some(), "initialSelection", || initial.clone().unwrap_or_default())
            .arg_if(max_height.is_some(), "menuHeight", || max_height.clone().unwrap_or_default())
            .arg("textStyle", text_style)
            .arg("dropdownMenuEntries", entries)
            .arg_callback("onSelected", head, body));
    }
    let item = |value: &str, label: &str| Call::new("DropdownMenuItem").one_line().arg("value", value).arg("child", match overflow {
        Some(o) => format!("Text({label}, overflow: {o})"),
        None => format!("Text({label})"),
    });
    // One item a line, or the items of a list variable.
    let items: Result<Vec<Call>, String> = match &options {
        Some(list) => Err(format!("[for (final option in {list}) {}]", item("option", "option").flat())),
        None => Ok(written.iter().enumerate().map(|(i, v)| item(v, &label(i, v))).collect()),
    };
    let elevation = if bound("elevation") { format!("({}).round()", g.number(p, "elevation", 0.0)) } else { format!("{}", ws::num(p, k, "elevation").round() as i64) };
    let border_width = ws::num(p, k, "border_w");
    let (border_w, focus_w) = if bound("border_w") {
        let w = g.number(p, "border_w", border_width).to_string();
        (w.clone(), format!("({w}).clamp(1, 100).toDouble()"))
    } else {
        (format!("{border_width:.1}"), format!("{:.1}", border_width.clamp(1.0, 100.0)))
    };
    let fill = if p.spec.contains_key("fill") { g.spec_color(p, k, "fill").unwrap_or_else(|| "Colors.transparent".into()) } else { color(g.names, p.fill()) };
    let margin = if p.spec.contains_key("margin") { ws::pad(p, k, "margin") } else { [12.0, 0.0, 12.0, 0.0] };
    let border = color(g.names, p.border_color());
    let focus = g.spec_color(p, k, "focus_border").unwrap_or_else(|| border.clone());
    let radius = format!("BorderRadius.circular({:.1})", g.number(p, "radius", p.radius()));
    let decoration = Call::new("InputDecoration")
        .arg("filled", "true")
        .arg("fillColor", fill)
        .arg("contentPadding", edge(&margin))
        .arg("enabledBorder", format!("OutlineInputBorder(borderSide: BorderSide(color: {border}, width: {border_w}), borderRadius: {radius})"))
        .arg("focusedBorder", format!("OutlineInputBorder(borderSide: BorderSide(color: {focus}, width: {focus_w}), borderRadius: {radius})"));
    let icon_name = ws::text(p, k, "icon");
    let mut field = Call::new("DropdownButtonFormField<String>")
        .arg_if(initial.is_some(), "initialValue", || initial.clone().unwrap_or_default())
        .arg("hint", format!("Text({})", g.bound_text(p, "hint", p.hint())))
        .arg("style", text_style)
        .arg("elevation", elevation)
        .arg_if(max_height.is_some(), "menuMaxHeight", || max_height.clone().unwrap_or_default())
        .arg_if(!icon_name.is_empty(), "icon", || format!("Icon({}, color: {}, size: {:.1})", g.bound_icon(p, "icon", &icon_name), g.spec_color(p, k, "icon_color").unwrap_or_else(|| color(g.names, &ColorRef::theme("Secondary Text"))), g.number(p, "icon_size", ws::num(p, k, "icon_size"))))
        ;
    field = match items { Ok(items) => field.arg_list("items", items), Err(items) => field.arg("items", items) };
    field = if p.form().disabled { field.arg("onChanged", "null") } else { field.arg_callback("onChanged", head, body) };
    let field = field.arg_call("decoration", decoration);
    Some(match width {
        Some(w) => Call::new("SizedBox").inline(format!("width: {w}")).child_open(field),
        None => field,
    })
}

/// FullDropDown over several lines (right/strips/dropdown): the options, onChanged, width, hint, colours, border,
/// initial option, Disable, multi select, search, max height, elevation, border width, margin, underline, position,
/// focus colour, offset, icon, option labels and the text style. The export when Flutter has no equivalent (several
/// choices…); the canvas reads it for every dropdown (the drawing doesn't depend on which widget is exported).
pub fn full_code(g: &Gen, n: &Node) -> Call {
    use crate::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let bound = |key: &str| p.bindings.contains_key(key);
    let (head, body) = options::on_changed(g, n);
    let fill = if p.spec.contains_key("fill") { g.spec_color(p, k, "fill").unwrap_or_else(|| "Colors.transparent".into()) } else { g.bound_color(p, "fill", p.fill()) };
    let margin = if p.spec.contains_key("margin") { ws::pad(p, k, "margin") } else { [12.0, 0.0, 12.0, 0.0] };
    let icon_name = ws::text(p, k, "icon");
    let offset = ws::opt(p, k, "offset_x").is_some() || ws::opt(p, k, "offset_y").is_some();
    let multi = ws::on(p, k, "multi");
    let width = g.dimension(p, "width", p.width_mode, p.width);
    // Max Height in pixels or in % of the screen's height, or its variable (⚙ "max_height").
    let max_height = if bound("max_height") { Some(g.number(p, "max_height", 0.0).to_string()) } else {
        ws::opt(p, k, "max_h").map(|v| if p.spec.get("max_h_unit").is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).height * {:.2}", v / 100.0) } else { format!("{v:.1}") })
    };
    // The menu offset, `const` unless a variable gives one side.
    let menu_offset = if bound("offset_x") || bound("offset_y") {
        format!("Offset({:.1}, {:.1})", g.number(p, "offset_x", ws::opt(p, k, "offset_x").unwrap_or(0.0)), g.number(p, "offset_y", ws::opt(p, k, "offset_y").unwrap_or(0.0)))
    } else {
        format!("const Offset({:.1}, {:.1})", ws::opt(p, k, "offset_x").unwrap_or(0.0), ws::opt(p, k, "offset_y").unwrap_or(0.0))
    };
    // With multi select, onMultiChanged keeps the values then runs the On Selected actions, as onChanged does.
    let multi_changed = g.callback_body(n, &[Trigger::OnChanged, Trigger::OnSelected, Trigger::OnToggledOn, Trigger::OnToggledOff], "vals");
    let multi_actions = multi_changed.lines().count() > 1;
    let mut c = Call::new(&g.names.apply("«drop_down»<String>"))
        .arg("options", options::options_code(g, p, &written(g, p)))
        .arg_callback("onChanged", head, body)
        .arg_if(width.is_some(), "width", || width.clone().unwrap_or_default())
        .arg("hintText", g.bound_text(p, "hint", p.hint()))
        .arg("fillColor", fill)
        .arg("borderColor", g.bound_color(p, "border_color", p.border_color()))
        .arg("borderRadius", format!("{:.1}", g.number(p, "radius", p.radius())))
        .arg_if(!p.form().initial_option.trim().is_empty() || bound("initial_option"), "initialOption", || {
            crate::bindings::dart_value(g.project, p, "initial_option").unwrap_or_else(|| dart_str(g.names, p.form().initial_option.trim()))
        })
        .arg_if(p.form().disabled, "disabled", || "true".into())
        .arg_if(multi, "multiSelect", || "true".into())
        .arg_if(multi && !multi_actions, "onMultiChanged", || format!("(vals) => safeSetState(() {{ _ffValues['{}'] = vals; }})", n.id));
    if multi && multi_actions {
        c = c.arg_callback("onMultiChanged", "(vals) async {".into(), multi_changed.lines().map(String::from).collect());
    }
    c
        // Both on one line, as the export has always written them.
        .arg_if(ws::on(p, k, "search"), "searchable", || format!("true, searchHintText: {}", g.spec_text(p, k, "search_hint")))
        .arg_if(max_height.is_some(), "maxHeight", || max_height.clone().unwrap_or_default())
        .arg("elevation", format!("{:.1}", g.number(p, "elevation", ws::num(p, k, "elevation"))))
        .arg("borderWidth", format!("{:.1}", g.number(p, "border_w", ws::num(p, k, "border_w"))))
        .arg("margin", edge(&margin))
        .arg_if(ws::on(p, k, "hides_underline") || bound("hides_underline"), "hidesUnderline", || g.spec_on(p, k, "hides_underline"))
        .arg_if(ws::on(p, k, "fix_position"), "isOverButton", || "false".into())
        .arg_if(g.spec_color(p, k, "focus_border").is_some(), "focusBorderColor", || g.spec_color(p, k, "focus_border").unwrap_or_default())
        .arg_if(offset || bound("offset_x") || bound("offset_y"), "menuOffset", || menu_offset.clone())
        // An icon from a String variable keeps the icon set (Gen::bound_icon).
        .arg_if(!icon_name.is_empty(), "icon", || format!("Icon({}, color: {}, size: {:.1})", g.bound_icon(p, "icon", &icon_name), g.spec_color(p, k, "icon_color").unwrap_or_else(|| color(g.names, &ColorRef::theme("Secondary Text"))), g.number(p, "icon_size", ws::num(p, k, "icon_size"))))
        .arg_if(p.spec.get("option_labels").is_some_and(|v| v == "true"), "optionLabels", || {
            let labels: Vec<String> = p.spec.get("option_label_list").map(|s| s.split('\n').map(|l| g.text(l)).collect()).unwrap_or_default();
            format!("[{}]", labels.join(", "))
        })
        .arg_if(p.text_overflow().is_some(), "textOverflow", || p.text_overflow().map(|m| m.dart()).unwrap_or_default().to_string())
        .arg("textStyle", g.text_style_code(&text_props(g, p), if p.style().is_empty() { "Body Medium" } else { p.style() }))
}

/// The props the text style is written from: Text Color's variable as the panel keeps it ("text_color", the agent's
/// "color" first), "Primary Family" as the theme's primary font.
fn text_props(g: &Gen, p: &crate::model::WidgetProps) -> crate::model::WidgetProps {
    let mut look = p.clone();
    if let Some(b) = p.bindings.get("text_color").filter(|_| !p.bindings.contains_key("color")) { look.bindings.insert("color".into(), b.clone()); }
    if look.button().font_family == "Primary Family" { look.button_mut().font_family = g.project.theme.heading_font.clone(); }
    look
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::DropDown).unwrap();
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            FullDropDown<String>(\n              options: ['Small', 'Large'],\n              onChanged: (val) async {{\nsafeSetState(() {{ _ffValues['{id}'] = val; }});\n}},\n              width: 200.0,\n              hintText: 'Size',\n              fillColor: Colors.transparent,\n              borderColor: Color(0xFFFF5722),\n              borderRadius: 6.0,\n              initialOption: 'Large',\n              multiSelect: true,\n              onMultiChanged: (vals) => safeSetState(() {{ _ffValues['{id}'] = vals; }}),\n              searchable: true, searchHintText: 'Find',\n              maxHeight: 300.0,\n              elevation: 4.5,\n              borderWidth: 1.0,\n              margin: EdgeInsetsDirectional.fromSTEB(8.0, 0.0, 8.0, 0.0),\n              isOverButton: false,\n              focusBorderColor: AppTheme.of(context).primary,\n              menuOffset: const Offset(0.0, 6.0),\n              icon: Icon(Icons.expand_more, color: AppTheme.of(context).primary, size: 24.0),\n              optionLabels: ['S', 'L'],\n              textStyle: AppTheme.of(context).bodySmall.override(color: AppTheme.of(context).primaryText, fontSize: 15.0),\n            ),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["margin"], &view["props"]["fillColor"], &view["props"]["optionLabels"]), (&json!([8, 0, 8, 0]), &json!(""), &json!(["S", "L"])));
        assert!(view["props"].get("spec").is_none(), "{view}");
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "margin": [1, 2] }) }).is_err());
    }

    fn bind(n: &mut Node, key: &str, name: &str, ty: &str) {
        n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": name, "ty": ty })).unwrap());
    }

    fn bug_project(nodes: Vec<Node>) -> String {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        p.app_state.push(crate::model::Variable::new("name", crate::model::VarType::String, "Ada"));
        p.app_state.push(crate::model::Variable::new("tint", crate::model::VarType::Color, "#FF5722"));
        p.app_state.push(crate::model::Variable::new("flag", crate::model::VarType::Boolean, "true"));
        p.pages[0].root.children = nodes;
        crate::codegen::widgets_page_file(&p, &p.pages[0]).text
    }

    /// `bug_project`'s dropdowns as `FullDropDown` (`full_code`): what a multi-select dropdown exports and the canvas
    /// reads for every dropdown.
    fn full_project(nodes: Vec<Node>) -> String {
        let mut p = Project::blank("Bugs");
        for (name, ty, value) in [("value", crate::model::VarType::Double, "4"), ("name", crate::model::VarType::String, "Ada"), ("tint", crate::model::VarType::Color, "#FF5722"), ("flag", crate::model::VarType::Boolean, "true")] {
            p.app_state.push(crate::model::Variable::new(name, ty, value));
        }
        let g = crate::codegen::Gen::new(&p);
        let mut out = vec![];
        for n in &nodes { super::full_code(&g, n).lines(0, &mut out); }
        out.into_iter().map(|(ind, line)| format!("{}{line}", " ".repeat(ind))).collect::<Vec<_>>().join("\n")
    }

    /// Initial Option Value's ⚙ is exported (bug: shown and saved, never exported).
    #[test]
    fn the_initial_option_variable_is_exported() {
        let mut drop = Node::new(Kind::DropDown);
        bind(&mut drop, "initial_option", "name", "String");
        let code = bug_project(vec![drop]);
        assert!(code.contains("initialOption: AppState().name,"), "{code}");
    }

    /// With multi select, the On Selected actions run when the choice changes (bug: onMultiChanged only kept the
    /// values).
    #[test]
    fn multi_select_runs_the_on_selected_actions() {
        let mut drop = Node::new(Kind::DropDown);
        drop.props.spec.insert("multi".into(), "true".into());
        drop.flows.push(crate::model::ActionFlow { trigger: crate::model::Trigger::OnSelected, actions: vec![crate::model::Action::ShowSnackBar { message: "Picked".into(), millis: 4000 }] });
        let id = drop.id;
        let code = bug_project(vec![drop]);
        let multi = &code[code.find("onMultiChanged: ").expect(&code)..];
        assert!(multi.starts_with(&format!("onMultiChanged: (vals) async {{\nsafeSetState(() {{ _ffValues['{id}'] = vals; }});\n")), "{code}");
        assert!(multi[..multi.find("searchable").or(multi.find("elevation:")).unwrap()].contains("Picked"), "{code}");
    }

    /// Text Color's ⚙ (kept under "text_color" by the panel) colours the text (bug: the export read "color").
    #[test]
    fn the_text_color_variable_is_exported() {
        let mut drop = Node::new(Kind::DropDown);
        bind(&mut drop, "text_color", "tint", "Color");
        let code = full_project(vec![drop]);
        assert!(code.contains("textStyle: AppTheme.of(context).bodyMedium.override(color: AppState().tint),"), "{code}");
    }

    /// The ⚙ of Max Height, Hides Underline, the menu offset and the icon are exported, and Max Height in % is a
    /// share of the screen's height (bug: shown and saved, never exported; % written as pixels).
    #[test]
    fn the_menu_variables_and_max_height_in_percent_are_exported() {
        let mut drop = Node::new(Kind::DropDown);
        for (key, name, ty) in [("max_height", "value", "Double"), ("hides_underline", "flag", "Boolean"), ("offset_x", "value", "Double"), ("offset_y", "value", "Double")] {
            bind(&mut drop, key, name, ty);
        }
        let mut percent = Node::new(Kind::DropDown);
        percent.props.spec.insert("max_h".into(), "50".into());
        percent.props.spec.insert("max_h_unit".into(), "%".into());
        let code = full_project(vec![drop, percent]);
        for expected in ["maxHeight: (AppState().value).toDouble(),", "hidesUnderline: AppState().flag,", "menuOffset: Offset((AppState().value).toDouble(), (AppState().value).toDouble()),",
            "maxHeight: MediaQuery.sizeOf(context).height * 0.50,"] {
            assert!(code.contains(expected), "{expected}\n{code}");
        }
    }

    /// Width in %, ∞ or unset (Width of the panel's size pair) is exported as such (bug: always the number).
    #[test]
    fn the_width_follows_its_mode() {
        let mut percent = Node::new(Kind::DropDown);
        percent.props.width = 50.0;
        percent.props.spec.insert("width_unit".into(), "%".into());
        let mut fill = Node::new(Kind::DropDown);
        fill.props.width_mode = crate::model::SizeMode::Fill;
        let code = full_project(vec![percent, fill]);
        assert!(code.contains("width: MediaQuery.sizeOf(context).width * 0.50,") && code.contains("width: double.infinity,"), "{code}");
        let mut auto = Node::new(Kind::DropDown);
        auto.props.width_mode = crate::model::SizeMode::Auto;
        let code = full_project(vec![auto]);
        assert!(!code.contains("width:"), "{code}");
    }

    /// One frame of the DropDown's text style in the panel, the font set up as the editor's.
    fn look_frame(ctx: &egui::Context, props: &mut crate::model::WidgetProps, events: Vec<egui::Event>) -> egui::FullOutput {
        let theme = Project::blank("Look").theme;
        let mut bindings = crate::bindings::Bindings::new();
        ctx.run(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 1400.0))), events, ..Default::default() }, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| super::text_look(ui, 1, props, &theme, &mut bindings, &[]));
        })
    }

    /// Where `label` is drawn in a frame.
    fn find_text(output: &egui::FullOutput, label: &str) -> Option<egui::Pos2> {
        fn locate(shape: &egui::Shape, label: &str) -> Option<egui::Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label => Some(t.pos + t.galley.size() / 2.0),
                egui::Shape::Vec(shapes) => shapes.iter().find_map(|s| locate(s, label)),
                _ => None,
            }
        }
        output.shapes.iter().find_map(|s| locate(&s.shape, label))
    }

    /// "Primary Family" is the theme's primary font, and drawing the panel leaves an empty theme style as it is (bug:
    /// `fontFamily: 'Primary Family'`; the panel wrote Body Medium on each frame).
    #[test]
    fn primary_family_is_the_themes_and_the_panel_writes_nothing_when_drawn() {
        let mut drop = Node::new(Kind::DropDown);
        drop.props.button_mut().font_family = "Primary Family".into();
        let code = bug_project(vec![drop]);
        assert!(code.contains("fontFamily: 'Inter Tight'") && !code.contains("Primary Family"), "{code}");
        let ctx = egui::Context::default();
        let _app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        let mut props = Node::new(Kind::DropDown).props;
        props.style_mut().clear();
        let before = props.clone();
        for _ in 0..3 { look_frame(&ctx, &mut props, vec![]); }
        assert_eq!(props, before);
    }

    /// "Add Shadow" adds a shadow (exported in the text style) and Text Overflow Replacement is kept and exported
    /// (bug: both drawn, inert).
    #[test]
    fn add_shadow_and_text_overflow_work() {
        let ctx = egui::Context::default();
        let _app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        let mut props = Node::new(Kind::DropDown).props;
        for _ in 0..3 { look_frame(&ctx, &mut props, vec![]); }
        let at = find_text(&look_frame(&ctx, &mut props, vec![]), "Add Shadow").expect("Add Shadow");
        look_frame(&ctx, &mut props, vec![egui::Event::PointerMoved(at), egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE }]);
        look_frame(&ctx, &mut props, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE }]);
        assert_eq!(props.button().text_shadows.len(), 1);
        *props.text_overflow_mut() = Some(crate::model::TextOverflowMode::Ellipsis);
        assert!(find_text(&look_frame(&ctx, &mut props, vec![]), "Ellipsis").is_some());
        let mut drop = Node::new(Kind::DropDown);
        drop.props = props;
        let code = full_project(vec![drop]);
        assert!(code.contains("shadows: [Shadow(") && code.contains("textOverflow: TextOverflow.ellipsis,"), "{code}");
    }
}

/// `code()` lowered (conception § 3.5, step 6): FullDropDown as widgets.dart builds it,
/// `SizedBox(width)` › DropdownButtonFormField › its InputDecorator (`_decoration`: filled, `contentPadding: margin`,
/// the outline border) with the button's suffix icon (`Padding(end: 12)` › the icon, at least 24 + 12 wide and 24
/// high, drawn by `paint`) and, as its input, the dense button (dropdown.dart: `SizedBox(height: max(font size ×
/// height, icon size, 24))` › `Row(min)` › the picked option or the hint, `DefaultTextStyle` of the text style, the
/// hint in `hintColor`). A hint makes the field non-empty (`isEmpty` false): no decoration hint.
/// The options as written (`options::written`); with Add Option Labels the values are keys, written as they are (the
/// labels are the translated texts: VocoStar's « fr » for « French »).
fn written(g: &Gen, p: &crate::model::WidgetProps) -> Vec<String> {
    if p.spec.get("option_labels").is_some_and(|v| v == "true") {
        return p.options().iter().enumerate().map(|(i, o)| crate::bindings::dart_value(g.project, p, &format!("option_{i}")).unwrap_or_else(|| crate::codegen::state_literal(crate::model::VarType::String, o))).collect();
    }
    options::written(g, p)
}

pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::forms::{self as f, Dart, Field, FieldBorder};
    use crate::layout::geom::{Alignment, Constraints, Edges, Size};
    use crate::layout::prim::{StackFit, StackSpec};
    use crate::layout::tree::BorderSide;
    let d = Dart::parse(&full_code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let project = cx.project;
    let options = d.get("options").and_then(|v| f::dart_texts(project, v)).unwrap_or_else(|| n.props.options().clone());
    // Add Option Labels: each option shows its label (VocoStar's languages: « French » for « fr »).
    let labels = d.get("optionLabels").and_then(|v| f::dart_texts(project, v)).unwrap_or_default();
    let picked = f::rt_val(cx, n).and_then(|v| v.sel).or_else(|| {
        let initial = d.get("initialOption").and_then(|v| f::dart_shown(project, v))?;
        options.iter().position(|o| *o == initial)
    });
    let hint = d.get("hintText").and_then(|v| f::dart_shown(project, v));
    let style = d.get("textStyle").unwrap_or("").to_string();
    // DefaultTextStyle(style: textStyle): the theme style alone, without Material's height and spacing.
    let mut span = crate::layout::style::dart_span(cx, &style, String::new(), crate::layout::style::BODY_MEDIUM);
    span.letter_spacing = None;
    span.height = None;
    let line = span.font_size * cx.media.text_scale;
    let icon = d.call("icon");
    let icon_size = icon.as_ref().and_then(|i| i.num("size")).unwrap_or(24.0);
    let button_h = line.max(icon_size).max(24.0);
    let shown = match (picked, &hint) {
        (Some(i), _) => labels.get(i).filter(|l| !l.is_empty()).or(options.get(i)).cloned(),
        (None, Some(h)) => {
            span.color = Some(0x9900_0000);
            Some(h.clone())
        }
        (None, None) => None,
    };
    let kids: Vec<_> = shown.map(|t| {
        span.text = t;
        f::text(cx, span.clone(), crate::layout::text::TextAlign::Start, None, true, crate::layout::prim::TextOverflow::Clip)
    }).into_iter().collect();
    let indexed = compose::stack(&mut cx.tree, StackSpec { alignment: Alignment::new(-1.0, 0.0), fit: StackFit::Loose, clip: false }, &kids);
    let row = f::row_min(cx, &[indexed]);
    let input = compose::sized_box(&mut cx.tree, None, Some(button_h), Some(row));
    // The suffix icon in its constraints (min 24 + 12 wide, 24 high).
    let glyph = f::painted_leaf(cx, n, Size::new(icon_size, icon_size), 0, "Icon");
    let padded = compose::padding(&mut cx.tree, Edges::ltrb(0.0, 0.0, 12.0, 0.0), Some(glyph));
    let suffix = compose::constrained_box(&mut cx.tree, Constraints::new(icon_size + 12.0, f64::INFINITY, icon_size, f64::INFINITY), Some(padded));
    let border_color = d.get("borderColor").and_then(|c| crate::layout::style::dart_color(cx, c)).unwrap_or(0xFF9E_9E9E);
    let decorator = f::input_decorator(cx, Field {
        input: Some(input),
        label: None,
        hint: None,
        suffix_icon: Some(suffix),
        content_padding: d.get("margin").and_then(f::dart_edges),
        dense: false,
        filled: true,
        fill: d.get("fillColor").and_then(|c| crate::layout::style::dart_color(cx, c)),
        border: FieldBorder::Outline(BorderSide::solid(d.num("borderWidth").unwrap_or(2.0), border_color), d.num("borderRadius").unwrap_or(8.0), 4.0),
        is_empty: false,
        error: None,
    });
    let w = d.get("width").and_then(|v| f::dart_len(cx, v));
    compose::sized_box(&mut cx.tree, w, None, Some(decorator))
}

/// The DropDown's icon in its box (its name, colour and size from the property sheet, right/strips/dropdown).
pub fn paint(r: &crate::render::Renderer, n: &Node, _part: u8, rect: egui::Rect) {
    use crate::widget_specs as ws;
    let p = &n.props;
    let icon = ws::text(p, Kind::DropDown, "icon");
    super::list_tile::paint_icon(r, &icon, rect, r.sc(p, Kind::DropDown, "icon_color"));
}
