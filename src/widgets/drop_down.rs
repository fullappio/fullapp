//! DropDown in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): FlutterFlowDropDown with its options
//! (crate::widgets::options), option labels, initial option, hint, multi select, search, text style (the text props
//! of crate::widgets::text) and the menu's style rows (spec rows, `ROWS`). The panel keeps Text Color's ⚙ under
//! "text_color" (the agent's under "color"), Max Height's under "max_height".

use super::panel::{Editor, PanelCtx, Row, Section};
use super::text::{BOLD, COLOR, FONT_FAMILY, FONT_SIZE, FONT_WEIGHT, ITALIC, LETTER_SPACING, LINE_HEIGHT, LINE_THROUGH, OVERFLOW, SHADOWS, THEME_STYLE, UNDERLINE};
use super::{from, options, spec_lines, spec_prop, set_spec_lines, PropSpec, PropType, SpecValue, WidgetSpec};
use crate::codegen::{color, dart_str, edge, Gen};
use crate::dart::Call;
use crate::form_kit as kit;
use crate::model::{ColorRef, Kind, Node, SizeMode, Trigger, VarType};
use crate::widget_specs::{h, head, r, F, R};
use egui::Ui;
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
    sections: &SECTIONS,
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
    // DropDown Label Text, while the menu isn't fixed under the field (70-dropdown/14-fix-position-bascule).
    r("Label Text", "label_text", F::Text("")),
    r("Theme Text Style", "label.style", F::Style("Label Medium")),
    h("Font Size", "label.size", F::Opt), h("Text Color", "label.color", F::Color("")),
];

static PROPS: [PropSpec; 40] = [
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
    spec_prop!("labelText", "Label Text", PropType::Text, SpecValue::Text, "label_text", Some("label_text"),
        "the field's label (labelText) while Fix Position is off; null or \"\": none"),
    spec_prop!("labelThemeStyle", "Label Theme Text Style", PropType::Text, SpecValue::Text, "label.style", None,
        "the label's theme text style (labelTextStyle, with the label's Font Size / Text Color…); null: Label Medium"),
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

/// The Define Options section of a DropDown (70-dropdown/03, 09), drawn at the original's pixel (crate::form_kit).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// The sections after it (70-dropdown/04…08, 10…14).
static SECTIONS: [Section; 9] = [
    Section::Titled("Initial Configuration", "initial option value hint text", &[Row::Editor(Editor::Custom(initial_rows))]),
    Section::Always(&[Row::Editor(Editor::Custom(disable_section))]),
    Section::Titled("DropDown Multi Select", "allow multi select", &[Row::Editor(Editor::Custom(multi_rows))]),
    Section::Titled("DropDown Search", "is searchable search hint text", &[Row::Editor(Editor::Custom(search_rows))]),
    Section::Titled("DropDown Text Style", "theme text style font family weight size color line height letter spacing shadows overflow", &[Row::Editor(Editor::Custom(text_rows))]),
    Section::Titled("DropDown Properties", "width height max height margin", &[Row::Editor(Editor::Custom(size_rows))]),
    Section::Titled("DropDown Style", "fill color menu elevation border width radius focus hides underline fix position menu offset", &[Row::Editor(Editor::Custom(style_rows))]),
    Section::Titled("Icon Properties", "icon size color", &[Row::Editor(Editor::Custom(icon_rows))]),
    // 70-dropdown/14-fix-position-bascule: under Icon Properties once Fix Position is off.
    Section::When(|p| !crate::widget_specs::on(p, Kind::DropDown, "fix_position"),
        &[Section::Titled("DropDown Label Text", "label text style", &[Row::Editor(Editor::Custom(label_rows))])]),
];

fn labels_on(p: &crate::model::WidgetProps) -> bool { p.spec.get("option_labels").is_some_and(|v| v == "true") }

/// Option Value Data Type (70-dropdown/09).
const DATA_TYPES: [&str; 3] = ["String", "Integer", "Double"];

/// The options (« Option N ⚙ » over each field), Add Option, Add Option Labels; with labels, the values without
/// their labels, Option Value Data Type, then Define Options Labels (« Label N ⚙ »).
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let labelled = labels_on(ctx.props);
    // The section's head: the options' ⚙, reset, options from a data type.
    let from_variable = options::options_from_variable(ui, ctx);
    if kit::head_icons(ui, egui::Id::new(("dd-head", id)), &[('\u{e148}', "lucide-light", "Reset options"), ('\u{e959}', "flutterflow-icons", "Generate options from a data type")]) == Some(0) {
        *ctx.props.options_mut() = vec!["Option 1".into(), "Option 2".into(), "Option 3".into()];
    }
    let n = if from_variable { 0 } else { ctx.props.options().len() };
    // From the body's top: the options, Add Option 11 under the last field, the switch 41 under it.
    let first = if labelled { 3.0 } else { kit::FIRST };
    let last_bottom = if n == 0 { first } else if labelled { first + (n as f32 - 1.0) * 40.0 + kit::FIELD } else { first + (n as f32 - 1.0) * kit::PITCH + kit::UNDER + kit::FIELD };
    let add = last_bottom + if labelled { 13.0 } else { 11.0 };
    let data_type = add + 28.0;
    let switch = if labelled { data_type + kit::UNDER + kit::FIELD + 30.0 } else { add + 41.0 };
    let labels_head = switch + 49.0;
    let h = if labelled { labels_head + 30.0 + (n.max(1) as f32 - 1.0) * kit::PITCH + kit::UNDER + kit::FIELD + kit::END_FIELD } else { switch + 38.0 };
    kit::body(ui, h, |ui, x, w, top| {
        let (theme, choices) = (ctx.theme, ctx.choices);
        let bindings = &mut *ctx.bindings;
        let p = &mut *ctx.props;
        let _ = theme;
        let mut opts = p.options().clone();
        let mut labels: Vec<String> = p.spec.get("option_label_list").map(|s| s.split('\n').map(str::to_string).collect()).unwrap_or_default();
        if n > 0 {
            let (_, remove) = if labelled { kit::options(ui, x, w, top + first, id, "dd", &mut opts, false, bindings, choices) } else { kit::options(ui, x, w, top + first, id, "dd", &mut opts, true, bindings, choices) };
            if let Some(i) = remove { opts.remove(i); if i < labels.len() { labels.remove(i); } }
        }
        if !from_variable && kit::link(ui, x, top + add, egui::Id::new(("dd-add", id)), "Add Option") { opts.push(format!("Option {}", opts.len() + 1)); }
        if opts != *p.options() { *p.options_mut() = opts; }
        if labelled {
            kit::label(ui, x, top + data_type, "Option Value Data Type");
            let shown = p.spec.get("option_type").cloned().unwrap_or_else(|| "String".into());
            if let Some(i) = kit::select(ui, kit::field(x, top + data_type, w), egui::Id::new(("dd-type", id)), &shown, &DATA_TYPES, DATA_TYPES.iter().position(|t| *t == shown), 3) {
                if i == 0 { p.spec.remove("option_type"); } else { p.spec.insert("option_type".into(), DATA_TYPES[i].into()); }
            }
        }
        let mut on = labelled;
        let mut none = crate::bindings::Bindings::new();
        if kit::switch(ui, x, w, top + switch, (id, "dd-labels"), "Add Option Labels", None, &mut none, choices, &mut on) {
            p.spec.insert("option_labels".into(), on.to_string());
            if on && labels.iter().all(|l| l.is_empty()) { labels = p.options().clone(); }
        }
        if labelled && on {
            let head = top + labels_head;
            let (_, t) = kit::sub_head(ui, x, w, head, egui::Id::new(("dd-labels-head", id)), "Define Options Labels");
            kit::gear(ui, t, "Define Options Labels", id, "option_labels", VarType::String, bindings, choices);
            let lucide = egui::FontId::new(15.0, egui::FontFamily::Name("lucide-light".into()));
            if crate::common_props::icon_button(ui, egui::pos2(x + w - 68.0, head + 5.0), '\u{e148}', lucide, egui::Id::new(("dd-labels-reset", id)), "Reset labels").clicked() { labels = p.options().clone(); }
            crate::common_props::icon_button(ui, egui::pos2(x + w - 40.0, head + 5.0), '\u{e959}', egui::FontId::new(15.0, egui::FontFamily::Name("flutterflow-icons".into())), egui::Id::new(("dd-labels-type", id)), "Generate labels from a data type");
            for i in 0..p.options().len() {
                while labels.len() <= i { labels.push(String::new()); }
                let li = head + 30.0 + i as f32 * kit::PITCH;
                let key: &'static str = ["label_0", "label_1", "label_2", "label_3", "label_4", "label_5", "label_6", "label_7", "label_8", "label_9"].get(i).copied().unwrap_or("label_n");
                kit::labelled(ui, x, li, &format!("Label {}", i + 1), Some((id, key, VarType::String)), bindings, choices);
                kit::text_field(ui, kit::field(x, li, w), egui::Id::new(("dd-label", id, i)), &mut labels[i], "");
            }
        }
        if p.spec.get("option_labels").is_some_and(|v| v == "true") {
            let joined = labels.join("\n");
            if p.spec.get("option_label_list") != Some(&joined) { p.spec.insert("option_label_list".into(), joined); }
        }
    });
}

/// Initial Configuration (70-dropdown/04, 11): Initial Option Value ⚙ (with multi select, Initial Option Values ⚙
/// from a list variable, « Unset » until one), Hint Text ⚙.
fn initial_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let multi = crate::widget_specs::on(ctx.props, Kind::DropDown, "multi");
    kit::body(ui, kit::FIRST + kit::PITCH + kit::UNDER + kit::FIELD + kit::END_FIELD, |ui, x, w, top| {
        let (id, choices) = (ctx.id, ctx.choices);
        let bindings = &mut *ctx.bindings;
        let p = &mut *ctx.props;
        let ink = top + kit::FIRST;
        if multi {
            kit::labelled(ui, x, ink, "Initial Option Values", Some((id, "initial_options", VarType::String)), bindings, choices);
            let r = kit::field(x, ink, w);
            if !kit::bound(ui, r, id, "initial_options", bindings) { kit::unset_box(ui, r, egui::Id::new(("dd-initial-values", id))); }
        } else {
            kit::labelled(ui, x, ink, "Initial Option Value", Some((id, "initial_option", VarType::String)), bindings, choices);
            let r = kit::field(x, ink, w);
            if !kit::bound(ui, r, id, "initial_option", bindings) { kit::text_field(ui, r, egui::Id::new(("dd-initial", id)), &mut p.form_mut().initial_option, ""); }
        }
        let ink = ink + kit::PITCH;
        kit::labelled(ui, x, ink, "Hint Text", Some((id, "hint", VarType::String)), bindings, choices);
        let r = kit::field(x, ink, w);
        if !kit::bound(ui, r, id, "hint", bindings) { kit::text_field(ui, r, egui::Id::new(("dd-hint", id)), p.hint_mut(), ""); }
    });
}

/// Disable Dropdown: a head of its own with its switch (70-dropdown/04); on, the condition « Unset » under it until a
/// variable is set (10).
fn disable_section(ui: &mut Ui, ctx: &mut PanelCtx) {
    let on = ctx.props.form().disabled;
    let saved = ui.spacing().item_spacing.y;
    // The head 22 under the previous rule, as a section's; folded, the rule 30 under its ink.
    let h = 22.0 + if on { 31.0 + kit::FIELD + 9.0 } else { 29.0 };
    kit::body(ui, h, |ui, x, w, top| {
        let (id, choices) = (ctx.id, ctx.choices);
        let ink = top + 21.0;
        let mut value = on;
        if kit::title_switch(ui, x, w, ink, (id, "dd-disable"), "Disable Dropdown", &mut value) { ctx.props.form_mut().disabled = value; }
        if on {
            let r = egui::Rect::from_min_size(egui::pos2(x, ink + 31.0), egui::vec2(w, kit::FIELD));
            if !kit::bound(ui, r, id, "disabled", ctx.bindings) {
                let resp = kit::unset_box(ui, r, egui::Id::new(("dd-disabled-var", id)));
                crate::page_panel::variable_popup(ui, &resp, r.left_center(), egui::Id::new(("dd-disabled-popup", id)), VarType::Boolean, "disabled", ctx.bindings, choices);
            }
        }
    });
    crate::right::section_rule(ui);
    ui.spacing_mut().item_spacing.y = saved;
}

/// A switch in white (the multi select's, the search's: 70-dropdown/04).
#[allow(clippy::too_many_arguments)]
fn bold_switch(ui: &mut Ui, x: f32, w: f32, ink: f32, id: u64, key: &str, name: &str, p: &mut crate::model::WidgetProps) -> bool {
    let mut on = crate::widget_specs::on(p, Kind::DropDown, key);
    let changed = kit::title_switch(ui, x, w, ink, (id, name), name, &mut on);
    if changed { p.spec.insert(key.into(), on.to_string()); }
    on
}

/// DropDown Multi Select: Allow Multi Select (70-dropdown/04, 11).
fn multi_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    kit::body(ui, 14.0 + kit::END_SWITCH, |ui, x, w, top| { bold_switch(ui, x, w, top + 14.0, ctx.id, "multi", "Allow Multi Select", ctx.props); });
}

/// DropDown Search: Is Searchable; on, Search Hint Text (Text ⚙ « Search... » and its style: 12).
fn search_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let on = crate::widget_specs::on(ctx.props, Kind::DropDown, "search");
    let shadows = kit::spec_style(ctx.props, Kind::DropDown, "search").button().text_shadows.len();
    let head = 14.0 + 39.0;
    let text = head + 30.0;
    let t = text + kit::PITCH + kit::UNDER;
    let h = if on { t + kit::style_group_height_with(shadows, false, false) + kit::END_FIELD } else { 14.0 + kit::END_SWITCH };
    kit::body(ui, h, |ui, x, w, top| {
        let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
        bold_switch(ui, x, w, top + 14.0, id, "search", "Is Searchable", ctx.props);
        if !on { return; }
        kit::sub_head(ui, x, w, top + head, egui::Id::new(("dd-search-head", id)), "Search Hint Text");
        kit::labelled(ui, x, top + text, "Text", Some((id, "search_hint", VarType::String)), ctx.bindings, choices);
        let r = kit::field(x, top + text, w);
        if !kit::bound(ui, r, id, "search_hint", ctx.bindings) {
            let mut hint = crate::widget_specs::text(ctx.props, Kind::DropDown, "search_hint");
            if kit::text_field(ui, r, egui::Id::new(("dd-search-hint", id)), &mut hint, "") { ctx.props.spec.insert("search_hint".into(), hint); }
        }
        let before = kit::spec_style(ctx.props, Kind::DropDown, "search");
        let mut after = before.clone();
        kit::style_group_with(ui, x, w, top + t, id, 5, &mut after, theme, ctx.bindings, choices, kit::prefixed("search"), false, false);
        kit::store_spec_style(ctx.props, "search", &before, &after);
    });
}

/// DropDown Label Text (70-dropdown/14): « Text ⚙ » and its field, then the label's text style group, as Search Hint
/// Text's (its ⚙ under « label_text », « label.size »…).
fn label_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let shadows = kit::spec_style(ctx.props, Kind::DropDown, "label").button().text_shadows.len();
    let text = kit::FIRST;
    let t = text + kit::PITCH + kit::UNDER;
    kit::body(ui, t + kit::style_group_height_with(shadows, false, false) + kit::END_FIELD, |ui, x, w, top| {
        let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
        kit::labelled(ui, x, top + text, "Text", Some((id, "label_text", VarType::String)), ctx.bindings, choices);
        let r = kit::field(x, top + text, w);
        if !kit::bound(ui, r, id, "label_text", ctx.bindings) {
            let mut label = crate::widget_specs::text(ctx.props, Kind::DropDown, "label_text");
            if kit::text_field(ui, r, egui::Id::new(("dd-label-text", id)), &mut label, "") { ctx.props.spec.insert("label_text".into(), label); }
        }
        let before = kit::spec_style(ctx.props, Kind::DropDown, "label");
        let mut after = before.clone();
        kit::style_group_with(ui, x, w, top + t, id, 6, &mut after, theme, ctx.bindings, choices, kit::prefixed("label"), false, false);
        kit::store_spec_style(ctx.props, "label", &before, &after);
    });
}

/// Whether the field writes its label (DropDown Label Text): Fix Position off, and a label or one of its variables.
pub(crate) fn writes_label(p: &crate::model::WidgetProps) -> bool {
    use crate::widget_specs as ws;
    !ws::on(p, Kind::DropDown, "fix_position")
        && (!ws::text(p, Kind::DropDown, "label_text").trim().is_empty() || p.bindings.keys().any(|k| k == "label_text" || k.starts_with("label.")))
}

/// The label's style: its theme style (Label Medium) in its Secondary Text unless coloured, as the TextField's.
fn label_style_code(g: &Gen, p: &crate::model::WidgetProps) -> String {
    let mut s = kit::spec_style(p, Kind::DropDown, "label");
    if *s.color() == ColorRef::None && !s.bindings.contains_key("color") && s.style().starts_with("Label") { *s.color_mut() = kit::style_color(s.style()); }
    let style = if s.style().is_empty() { "Label Medium".to_string() } else { s.style().clone() };
    g.text_style_code(&s, &style)
}

/// The options' text: the text style group without Styling nor Text Align (70-dropdown/05); Text Color's ⚙ is kept
/// under « text_color ».
const DD_KEYS: kit::StyleKeys = kit::StyleKeys { size: "font_size", color: "text_color", line_height: "line_height", letter_spacing: "letter_spacing" };

fn text_rows(ui: &mut Ui, ctx: &mut PanelCtx) { text_look(ui, ctx.id, ctx.props, ctx.theme, ctx.bindings, ctx.choices); }

/// The group from the cursor: an empty theme style reads Body Medium (the export's) and stays empty until one is
/// picked.
fn text_look(ui: &mut Ui, id: u64, p: &mut crate::model::WidgetProps, theme: &crate::model::Theme, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice]) {
    let t = kit::FIRST + kit::UNDER;
    let h = t + kit::style_group_height_with(p.button().text_shadows.len(), false, false) + kit::END_FIELD;
    kit::body(ui, h, |ui, x, w, top| {
        let unset = p.style().is_empty();
        if unset { *p.style_mut() = "Body Medium".into(); }
        kit::style_group_with(ui, x, w, top + t, id, 0, p, theme, bindings, choices, DD_KEYS, false, false);
        if unset && p.style() == "Body Medium" { p.style_mut().clear(); }
    });
}

/// DropDown Properties (70-dropdown/05, 06): Width ⚙ | Height ⚙ (PX | %, ∞), Max Height ⚙, Margin.
fn size_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let max = kit::FIRST + 64.0;
    let margin = max + 66.0;
    let frame = margin + 21.0;
    let tokens = ctx.spacing_tokens;
    kit::body(ui, frame + 130.0 + 10.0, |ui, x, w, top| {
        let (id, choices) = (ctx.id, ctx.choices);
        let bindings = &mut *ctx.bindings;
        let p = &mut *ctx.props;
        for (col, (name, key)) in [("Width", "width"), ("Height", "height")].into_iter().enumerate() {
            let (mode, v) = if col == 0 { (p.width_mode, p.width) } else { (p.height_mode, p.height) };
            let mut value = match mode { SizeMode::Auto => None, SizeMode::Fixed => Some(v), SizeMode::Fill => Some(f32::INFINITY) };
            let unit = format!("{key}_unit");
            let mut pct = p.spec.get(&unit).is_some_and(|u| u == "%");
            if kit::size_cell(ui, x + col as f32 * kit::RIGHT, kit::HALF, top + kit::FIRST, id, name, key, &mut value, &mut pct, true, bindings, choices) {
                let (m, val) = match value { None => (SizeMode::Auto, v), Some(x) if x.is_infinite() => (SizeMode::Fill, v), Some(x) => (SizeMode::Fixed, x) };
                if col == 0 { p.width_mode = m; p.width = val; } else { p.height_mode = m; p.height = val; }
                if pct { p.spec.insert(unit, "%".into()); } else { p.spec.remove(&unit); }
            }
        }
        let mut value = crate::widget_specs::opt(p, Kind::DropDown, "max_h");
        let mut pct = p.spec.get("max_h_unit").is_some_and(|u| u == "%");
        if kit::size_cell(ui, x, w, top + max, id, "Max Height", "max_height", &mut value, &mut pct, false, bindings, choices) {
            p.spec.insert("max_h".into(), value.map(|v| v.to_string()).unwrap_or_default());
            if pct { p.spec.insert("max_h_unit".into(), "%".into()); } else { p.spec.remove("max_h_unit"); }
        }
        // Margin: its label, the bar on its row, the frame under it (12 left and right by default).
        kit::label(ui, x, top + margin, "Margin");
        let mut pad = if p.spec.contains_key("margin") { crate::widget_specs::pad(p, Kind::DropDown, "margin") } else { [12.0, 0.0, 12.0, 0.0] };
        let before = pad;
        let pid = egui::Id::new(("dd-margin", id));
        let bar = egui::Rect::from_min_size(egui::pos2(x, top + margin - 7.0), egui::vec2(w, 24.0));
        let uniform = crate::common_props::padding_bar(ui, pid, bar, x + 60.0, &mut pad, tokens);
        let fr = egui::Rect::from_min_size(egui::pos2(x, top + frame), egui::vec2(w, if uniform { kit::FIELD } else { 130.0 }));
        if uniform { crate::common_props::padding_uniform(ui, pid, fr, &mut pad); } else { crate::common_props::padding_frame(ui, pid, fr, &mut pad); }
        if pad != before { p.spec.insert("margin".into(), format!("{},{},{},{}", pad[0], pad[1], pad[2], pad[3])); }
    });
}

/// A spec colour cell (Fill Color, Focus Border Color, Icon Color) in `r`.
#[allow(clippy::too_many_arguments)]
fn spec_color(ui: &mut Ui, r: egui::Rect, id: u64, key: &str, p: &mut crate::model::WidgetProps, theme: &crate::model::Theme, bindings: &mut crate::bindings::Bindings) {
    if kit::bound(ui, r, id, key, bindings) { return; }
    let mut c = crate::widget_specs::color(p, Kind::DropDown, key);
    let before = c.clone();
    kit::color(ui, r, ("dd-color", id, key.to_string()), &mut c, theme, ColorRef::None, false);
    if c != before { p.spec.insert(key.into(), crate::widget_specs::encode_color(&c)); }
}

/// A spec number cell (Menu Elevation, Border Width, the menu offset, Icon Size) in `r`.
fn spec_number(ui: &mut Ui, r: egui::Rect, id: u64, key: &str, bind: &str, p: &mut crate::model::WidgetProps, bindings: &mut crate::bindings::Bindings) {
    if kit::bound(ui, r, id, bind, bindings) { return; }
    if let Some(v) = kit::number(ui, r, egui::Id::new(("dd-number", id, key.to_string())), crate::widget_specs::opt(p, Kind::DropDown, key)) {
        p.spec.insert(key.into(), v.map(|v| v.to_string()).unwrap_or_default());
    }
}

/// DropDown Style (70-dropdown/07, 13, 14): Fill Color ⚙ | Menu Elevation ⚙, Border Color ⚙ | Border Width ⚙,
/// Border Radius ⚙ | Focus Border Color ⚙, Hides Underline ⚙, Fix Position; while fixed, Menu Offset (reset),
/// Horizontal ⚙ | Vertical ⚙.
fn style_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    let fixed = crate::widget_specs::on(ctx.props, Kind::DropDown, "fix_position");
    let rows = [kit::FIRST, kit::FIRST + kit::PITCH, kit::FIRST + 2.0 * kit::PITCH];
    let hides = rows[2] + kit::UNDER + kit::FIELD + 27.0;
    let fix = hides + kit::SWITCH_PITCH;
    let offset = fix + 37.0;
    let cells = offset + 25.0;
    let h = if fixed { cells + kit::UNDER + kit::FIELD + kit::END_FIELD } else { fix + kit::END_SWITCH };
    kit::body(ui, h, |ui, x, _w, top| {
        let (id, theme, choices) = (ctx.id, ctx.theme, ctx.choices);
        let bindings = &mut *ctx.bindings;
        let p = &mut *ctx.props;
        let right = x + kit::RIGHT;
        let w = _w;
        kit::labelled(ui, x, top + rows[0], "Fill Color", Some((id, "fill", VarType::Color)), bindings, choices);
        spec_color(ui, kit::field(x, top + rows[0], kit::HALF), id, "fill", p, theme, bindings);
        kit::labelled(ui, right, top + rows[0], "Menu Elevation", Some((id, "elevation", VarType::Double)), bindings, choices);
        spec_number(ui, kit::field(right, top + rows[0], kit::HALF), id, "elevation", "elevation", p, bindings);
        kit::labelled(ui, x, top + rows[1], "Border Color", Some((id, "border_color", VarType::Color)), bindings, choices);
        let r = kit::field(x, top + rows[1], kit::HALF);
        if !kit::bound(ui, r, id, "border_color", bindings) { kit::color(ui, r, ("dd-border", id), p.border_color_mut(), theme, ColorRef::None, false); }
        kit::labelled(ui, right, top + rows[1], "Border Width", Some((id, "border_w", VarType::Double)), bindings, choices);
        spec_number(ui, kit::field(right, top + rows[1], kit::HALF), id, "border_w", "border_w", p, bindings);
        kit::labelled(ui, x, top + rows[2], "Border Radius", Some((id, "radius", VarType::Double)), bindings, choices);
        let r = kit::field(x, top + rows[2], kit::HALF);
        if !kit::bound(ui, r, id, "radius", bindings) {
            if let Some(v) = kit::number(ui, r, egui::Id::new(("dd-radius", id)), Some(p.radius())) { *p.radius_mut() = v.unwrap_or(0.0).max(0.0); }
        }
        kit::labelled(ui, right, top + rows[2], "Focus Border Color", Some((id, "focus_border", VarType::Color)), bindings, choices);
        spec_color(ui, kit::field(right, top + rows[2], kit::HALF), id, "focus_border", p, theme, bindings);
        let mut on = crate::widget_specs::on(p, Kind::DropDown, "hides_underline");
        if kit::switch(ui, x, w, top + hides, (id, "dd-hides"), "Hides Underline", Some((id, "hides_underline", VarType::Boolean)), bindings, choices, &mut on) { p.spec.insert("hides_underline".into(), on.to_string()); }
        let mut on = fixed;
        let mut none = crate::bindings::Bindings::new();
        if kit::switch(ui, x, w, top + fix, (id, "dd-fix"), "Fix Position", None, &mut none, choices, &mut on) { p.spec.insert("fix_position".into(), on.to_string()); }
        if fixed {
            let l = kit::label(ui, x, top + offset, "Menu Offset");
            if crate::common_props::icon_button(ui, egui::pos2(l.right() + 13.0, l.center().y), '\u{e148}', egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), egui::Id::new(("dd-offset-reset", id)), "Reset Menu Offset").clicked() {
                p.spec.remove("offset_x");
                p.spec.remove("offset_y");
            }
            kit::labelled(ui, x, top + cells, "Horizontal", Some((id, "offset_x", VarType::Double)), bindings, choices);
            spec_number(ui, kit::field(x, top + cells, kit::HALF), id, "offset_x", "offset_x", p, bindings);
            kit::labelled(ui, right, top + cells, "Vertical", Some((id, "offset_y", VarType::Double)), bindings, choices);
            spec_number(ui, kit::field(right, top + cells, kit::HALF), id, "offset_y", "offset_y", p, bindings);
        }
    });
}

/// Icon Properties ⚙ (70-dropdown/08): Icon, Icon Size ⚙ | Icon Color ⚙.
fn icon_rows(ui: &mut Ui, ctx: &mut PanelCtx) {
    if let Some((r, w)) = ui.data(|d| d.get_temp::<(egui::Rect, f32)>(egui::Id::new("section_head"))) {
        let after = egui::Rect::from_min_size(egui::pos2(r.left(), r.top()), egui::vec2(w, r.height()));
        kit::gear(ui, after, "Icon Properties", ctx.id, "icon", VarType::String, ctx.bindings, ctx.choices);
    }
    let size = kit::FIRST + 67.0;
    kit::body(ui, size + kit::UNDER + kit::FIELD + kit::END_FIELD, |ui, x, _w, top| {
        let (id, theme, choices, custom) = (ctx.id, ctx.theme, ctx.choices, ctx.custom_icons);
        let bindings = &mut *ctx.bindings;
        let p = &mut *ctx.props;
        kit::label(ui, x, top + kit::FIRST, "Icon");
        let mut icon = crate::widget_specs::text(p, Kind::DropDown, "icon");
        let before = icon.clone();
        kit::icon_chip(ui, kit::field(x, top + kit::FIRST, kit::HALF), ("dd-icon", id), &mut icon, custom);
        if icon != before { p.spec.insert("icon".into(), icon); }
        kit::labelled(ui, x, top + size, "Icon Size", Some((id, "icon_size", VarType::Double)), bindings, choices);
        spec_number(ui, kit::field(x, top + size, kit::HALF), id, "icon_size", "icon_size", p, bindings);
        kit::labelled(ui, x + kit::RIGHT, top + size, "Icon Color", Some((id, "icon_color", VarType::Color)), bindings, choices);
        spec_color(ui, kit::field(x + kit::RIGHT, top + size, kit::HALF), id, "icon_color", p, theme, bindings);
    });
}

/// What the palette's DropDown has in FlutterFlow (70-dropdown/01…08): 200 × 40, no border (Transparent, 0 wide),
/// the underline hidden and the position fixed.
pub fn palette_defaults(n: &mut Node) {
    let p = &mut n.props;
    p.height_mode = SizeMode::Fixed;
    p.height = 40.0;
    *p.border_color_mut() = ColorRef::Custom([0, 0, 0, 0]);
    *p.border_width_mut() = 0.0;
    p.spec.insert("border_w".into(), "0".into());
    p.spec.insert("hides_underline".into(), "true".into());
    p.spec.insert("fix_position".into(), "true".into());
}

/// The dropdown's code: Flutter's widgets (`standard_code`), else `FullDropDown` (`full_code`).
pub fn code(g: &Gen, n: &Node) -> Call {
    let call = standard_code(g, n).unwrap_or_else(|| full_code(g, n));
    // A fixed height (70-dropdown/06: 40.0) is a SizedBox around it.
    match g.dimension(&n.props, "height", n.props.height_mode, n.props.height) {
        Some(h) if n.props.height_mode == SizeMode::Fixed => Call::new("SizedBox").inline(format!("height: {h}")).child_open(call),
        _ => call,
    }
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
    let initial = (!p.form().initial_option.trim().is_empty()).then(|| dart_str(p.form().initial_option.trim()));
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
    let elevation = if bound("elevation") { format!("({}).round()", g.number(p, "elevation", 0.0)) } else { format!("{}", ws::num(p, k, "elevation").round() as i64) };
    let border_width = ws::num(p, k, "border_w");
    let (border_w, focus_w) = if bound("border_w") {
        let w = g.number(p, "border_w", border_width).to_string();
        (w.clone(), format!("({w}).clamp(1, 100).toDouble()"))
    } else {
        (format!("{border_width:.1}"), format!("{:.1}", border_width.clamp(1.0, 100.0)))
    };
    let fill = if p.spec.contains_key("fill") { g.spec_color(p, k, "fill").unwrap_or_else(|| "Colors.transparent".into()) } else { color(p.fill()) };
    let margin = if p.spec.contains_key("margin") { ws::pad(p, k, "margin") } else { [12.0, 0.0, 12.0, 0.0] };
    let border = color(p.border_color());
    let focus = g.spec_color(p, k, "focus_border").unwrap_or_else(|| border.clone());
    let radius = format!("BorderRadius.circular({:.1})", g.number(p, "radius", p.radius()));
    let enabled_border = format!("OutlineInputBorder(borderSide: BorderSide(color: {border}, width: {border_w}), borderRadius: {radius})");
    let focused_border = format!("OutlineInputBorder(borderSide: BorderSide(color: {focus}, width: {focus_w}), borderRadius: {radius})");
    let icon_name = ws::text(p, k, "icon");
    let icon = (!icon_name.is_empty()).then(|| format!("Icon({}, color: {}, size: {:.1})", g.bound_icon(p, "icon", &icon_name), g.spec_color(p, k, "icon_color").unwrap_or_else(|| color(&ColorRef::theme("Secondary Text"))), g.number(p, "icon_size", ws::num(p, k, "icon_size"))));
    if ws::on(p, k, "search") {
        let entries = match &options {
            Some(list) => format!("[for (final option in {list}) DropdownMenuEntry(value: option, label: option)]"),
            None => format!("[{}]", written.iter().enumerate().map(|(i, v)| format!("DropdownMenuEntry(value: {v}, label: {})", label(i, v))).collect::<Vec<_>>().join(", ")),
        };
        let mut c = Call::new("DropdownMenu<String>");
        if let Some(w) = &width { c = c.arg("width", w.clone()); }
        // The box FlutterFlowDropDown draws (fill, margin, border, corners), the menu's elevation and the icon.
        let theme = format!("InputDecorationTheme(filled: true, fillColor: {fill}, contentPadding: {}, enabledBorder: {enabled_border}, focusedBorder: {focused_border})", edge(&margin));
        return Some(c.arg_if(p.form().disabled, "enabled", || "false".into())
            .arg("enableFilter", "true")
            .arg("enableSearch", "true")
            .arg("hintText", g.spec_text(p, k, "search_hint"))
            .arg_if(initial.is_some(), "initialSelection", || initial.clone().unwrap_or_default())
            .arg_if(max_height.is_some(), "menuHeight", || max_height.clone().unwrap_or_default())
            .arg("textStyle", text_style)
            .arg("inputDecorationTheme", theme)
            .arg("menuStyle", format!("MenuStyle(elevation: WidgetStatePropertyAll(({elevation}).toDouble()))"))
            .arg_if(icon.is_some(), "trailingIcon", || icon.clone().unwrap_or_default())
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
    // Hides Underline off (a template's « false »): FlutterFlowDropDown's own box — DecoratedBox (corners, border,
    // fill) › Padding (margin) › the DropdownButton, its underline shown.
    if p.spec.get("hides_underline").is_some_and(|v| v == "false") && !writes_label(p) {
        let mut button = Call::new("DropdownButton<String>")
            .arg("value", format!("_values['{}'] as String? ?? {}", n.id, initial.clone().unwrap_or_else(|| "null".into())))
            .arg("hint", format!("Text({}, style: {text_style})", g.bound_text(p, "hint", p.hint())))
            .arg("style", text_style.clone())
            .arg("elevation", elevation.clone())
            .arg_if(max_height.is_some(), "menuMaxHeight", || max_height.clone().unwrap_or_default())
            .arg_if(icon.is_some(), "icon", || icon.clone().unwrap_or_default())
            .arg("isExpanded", "true")
            .arg("dropdownColor", fill.clone())
            .arg("focusColor", "Colors.transparent");
        button = match items { Ok(items) => button.arg_list("items", items), Err(items) => button.arg("items", items) };
        button = if p.form().disabled { button.arg("onChanged", "null") } else { button.arg_callback("onChanged", head, body) };
        let boxed = Call::new("DecoratedBox").inline(format!("decoration: BoxDecoration(borderRadius: {radius}, border: Border.all(color: {border}, width: {border_w}), color: {fill})"))
            .child_open(Call::new("Padding").inline(format!("padding: {}", edge(&margin))).child_open(button));
        return Some(match width {
            Some(w) => Call::new("SizedBox").inline(format!("width: {w}")).child_open(boxed),
            None => boxed,
        });
    }
    let decoration = Call::new("InputDecoration")
        .arg("filled", "true")
        .arg("fillColor", fill)
        .arg("contentPadding", edge(&margin))
        .arg("enabledBorder", enabled_border)
        .arg("focusedBorder", focused_border)
        // DropDown Label Text (70-dropdown/14).
        .arg_if(writes_label(p), "labelText", || g.spec_text(p, k, "label_text"))
        .arg_if(writes_label(p), "labelStyle", || label_style_code(g, p));
    let mut field = Call::new("DropdownButtonFormField<String>")
        .arg_if(initial.is_some(), "initialValue", || initial.clone().unwrap_or_default())
        // The hint in the options' style (70-dropdown/01: « Select... » as dark as an option).
        .arg("hint", format!("Text({}, style: {text_style})", g.bound_text(p, "hint", p.hint())))
        .arg("style", text_style)
        .arg("elevation", elevation)
        .arg_if(max_height.is_some(), "menuMaxHeight", || max_height.clone().unwrap_or_default())
        .arg_if(icon.is_some(), "icon", || icon.clone().unwrap_or_default());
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
            crate::bindings::dart_value(g.project, p, "initial_option").unwrap_or_else(|| dart_str(p.form().initial_option.trim()))
        })
        .arg_if(p.form().disabled, "disabled", || "true".into())
        .arg_if(multi, "multiSelect", || "true".into())
        .arg_if(multi && !multi_actions, "onMultiChanged", || format!("(vals) => safeSetState(() {{ _values['{}'] = vals; }})", n.id));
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
        .arg_if(!icon_name.is_empty(), "icon", || format!("Icon({}, color: {}, size: {:.1})", g.bound_icon(p, "icon", &icon_name), g.spec_color(p, k, "icon_color").unwrap_or_else(|| color(&ColorRef::theme("Secondary Text"))), g.number(p, "icon_size", ws::num(p, k, "icon_size"))))
        .arg_if(p.spec.get("option_labels").is_some_and(|v| v == "true"), "optionLabels", || {
            let labels: Vec<String> = p.spec.get("option_label_list").map(|s| s.split('\n').map(|l| g.text(l)).collect()).unwrap_or_default();
            format!("[{}]", labels.join(", "))
        })
        .arg_if(p.text_overflow().is_some(), "textOverflow", || p.text_overflow().map(|m| m.dart()).unwrap_or_default().to_string())
        // DropDown Label Text (70-dropdown/14): the field's label and its style.
        .arg_if(writes_label(p), "labelText", || g.spec_text(p, k, "label_text"))
        .arg_if(writes_label(p), "labelTextStyle", || label_style_code(g, p))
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
        let expected = format!("            FullDropDown<String>(\n              options: ['Small', 'Large'],\n              onChanged: (val) async {{\nsafeSetState(() {{ _values['{id}'] = val; }});\n}},\n              width: 200.0,\n              hintText: 'Size',\n              fillColor: Colors.transparent,\n              borderColor: Color(0xFFFF5722),\n              borderRadius: 6.0,\n              initialOption: 'Large',\n              multiSelect: true,\n              onMultiChanged: (vals) => safeSetState(() {{ _values['{id}'] = vals; }}),\n              searchable: true, searchHintText: 'Find',\n              maxHeight: 300.0,\n              elevation: 4.5,\n              borderWidth: 1.0,\n              margin: EdgeInsetsDirectional.fromSTEB(8.0, 0.0, 8.0, 0.0),\n              isOverButton: false,\n              focusBorderColor: context.appColors.primary,\n              menuOffset: const Offset(0.0, 6.0),\n              icon: Icon(Icons.expand_more, color: context.appColors.primary, size: 24.0),\n              optionLabels: ['S', 'L'],\n              textStyle: context.appTextStyles.bodySmall.override(color: context.appColors.primaryText, fontSize: 15.0),\n            ),\n");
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
        assert!(code.contains("initialOption: name,"), "{code}");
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
        assert!(multi.starts_with(&format!("onMultiChanged: (vals) async {{\nsafeSetState(() {{ _values['{id}'] = vals; }});\n")), "{code}");
        assert!(multi[..multi.find("searchable").or(multi.find("elevation:")).unwrap()].contains("Picked"), "{code}");
    }

    /// Text Color's ⚙ (kept under "text_color" by the panel) colours the text (bug: the export read "color").
    #[test]
    fn the_text_color_variable_is_exported() {
        let mut drop = Node::new(Kind::DropDown);
        bind(&mut drop, "text_color", "tint", "Color");
        let code = full_project(vec![drop]);
        assert!(code.contains("textStyle: context.appTextStyles.bodyMedium.override(color: AppState.instance.tint),"), "{code}");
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
        for expected in ["maxHeight: (AppState.instance.value).toDouble(),", "hidesUnderline: AppState.instance.flag,", "menuOffset: Offset((AppState.instance.value).toDouble(), (AppState.instance.value).toDouble()),",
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
        assert!(find_text(&look_frame(&ctx, &mut props, vec![]), "Ellipsis (...)").is_some());
        let mut drop = Node::new(Kind::DropDown);
        drop.props = props;
        let code = full_project(vec![drop]);
        assert!(code.contains("shadows: [Shadow(") && code.contains("textOverflow: TextOverflow.ellipsis,"), "{code}");
    }
    /// The palette's DropDown (70-dropdown/01…08): 200 × 40, no border, the underline hidden and the position fixed;
    /// its height is written and the hint takes the options' style; it is saved and read back.
    #[test]
    fn the_palette_dropdown_is_flutterflows() {
        let mut p = Project::blank("Palette");
        let mut dd = Node::new(Kind::DropDown);
        super::palette_defaults(&mut dd);
        let id = dd.id;
        p.pages[0].root.children.push(dd);
        let back: Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        let n = back.pages[0].root.find(id).unwrap();
        assert!(crate::widget_specs::on(&n.props, Kind::DropDown, "hides_underline") && crate::widget_specs::on(&n.props, Kind::DropDown, "fix_position"));
        assert_eq!((n.props.height, n.props.border_width()), (40.0, 0.0));
        let code = crate::codegen::widgets_page_file(&back, &back.pages[0]).text;
        assert!(code.contains("SizedBox(height: 40.0") && code.contains("hint: Text('Select...', style: context.appTextStyles.bodyMedium"), "{code}");
    }

    /// DropDown Label Text (70-dropdown/14): shown in the panel once Fix Position is off, saved and read back, written
    /// into the field's decoration (FullDropDown taking it too); nothing while the menu is fixed or the label empty.
    #[test]
    fn the_label_text_is_saved_and_exported_while_the_position_is_not_fixed() {
        let mut p = Project::blank("Label");
        let mut dd = Node::new(Kind::DropDown);
        super::palette_defaults(&mut dd);
        let id = dd.id;
        p.pages[0].root.children.push(dd);
        let set = |p: &mut Project, props: serde_json::Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props }).unwrap();
        set(&mut p, json!({ "labelText": "Size" }));
        let fixed = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(!fixed.contains("labelText:"), "{fixed}");
        set(&mut p, json!({ "fixPosition": false }));
        let back = crate::model::project_from_json(&crate::model::project_to_json(&p)).unwrap();
        let n = back.pages[0].root.find(id).unwrap();
        assert_eq!(crate::widget_specs::text(&n.props, Kind::DropDown, "label_text"), "Size");
        let code = crate::codegen::widgets_page_file(&back, &back.pages[0]).text;
        assert!(code.contains("labelText: 'Size',") && code.contains("labelStyle: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),"), "{code}");
        // FullDropDown (several choices) takes the label too, and widgets.dart's FullDropDown reads it.
        let mut multi = back.clone();
        multi.pages[0].root.find_mut(id).unwrap().props.spec.insert("multi".into(), "true".into());
        let code = crate::codegen::widgets_page_file(&multi, &multi.pages[0]).text;
        assert!(code.contains("labelText: 'Size',") && code.contains("labelTextStyle: context.appTextStyles.labelMedium"), "{code}");
        let widgets = crate::codegen::widgets_file(&multi).text;
        assert!(widgets.contains("this.labelText, this.labelTextStyle});") && widgets.contains("labelText: widget.labelText,"), "{widgets}");
        assert!(!crate::codegen::widgets_file(&Project::blank("None")).text.contains("labelTextStyle"));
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
    let _project = cx.project;
    let options = d.get("options").and_then(|v| f::dart_texts(cx, v)).unwrap_or_else(|| n.props.options().clone());
    // Add Option Labels: each option shows its label (VocoStar's languages: « French » for « fr »).
    let labels = d.get("optionLabels").and_then(|v| f::dart_texts(cx, v)).unwrap_or_default();
    let picked = f::rt_val(cx, n).and_then(|v| v.sel).or_else(|| {
        let initial = d.get("initialOption").and_then(|v| f::dart_shown(cx, v))?;
        options.iter().position(|o| *o == initial)
    });
    let hint = d.get("hintText").and_then(|v| f::dart_shown(cx, v));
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
        // The hint in the options' style (70-dropdown/01: as dark as an option).
        (None, Some(h)) => Some(h.clone()),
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
    // DropDown Label Text: the label floats over the outline once an option or the hint shows.
    let label = d.get("labelText").and_then(|v| f::dart_shown(cx, v)).filter(|t| !t.is_empty())
        .map(|t| crate::layout::style::dart_span(cx, d.get("labelTextStyle").unwrap_or(""), t, crate::layout::style::BODY_MEDIUM));
    let decorator = f::input_decorator(cx, Field {
        input: Some(input),
        label,
        hint: None,
        prefix_icon: None,
        suffix_icon: Some(suffix),
        content_padding: d.get("margin").and_then(f::dart_edges),
        dense: false,
        filled: true,
        fill: d.get("fillColor").and_then(|c| crate::layout::style::dart_color(cx, c)),
        border: FieldBorder::Outline(BorderSide::solid(d.num("borderWidth").unwrap_or(2.0), border_color), [d.num("borderRadius").unwrap_or(8.0); 4], 4.0),
        is_empty: false,
        error: None,
        density_dy: 0.0,
    });
    let w = d.get("width").and_then(|v| f::dart_len(cx, v));
    let h = (n.props.height_mode == SizeMode::Fixed).then_some(n.props.height as f64);
    compose::sized_box(&mut cx.tree, w, h, Some(decorator))
}

/// The DropDown's icon in its box (its name, colour and size from the property sheet, right/strips/dropdown).
pub fn paint(r: &crate::render::Renderer, n: &Node, _part: u8, rect: egui::Rect) {
    use crate::widget_specs as ws;
    let p = &n.props;
    let icon = ws::text(p, Kind::DropDown, "icon");
    super::list_tile::paint_icon(r, &icon, rect, r.sc(p, Kind::DropDown, "icon_color"));
}
