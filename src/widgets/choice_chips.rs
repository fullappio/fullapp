//! ChoiceChips in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): FlutterFlowChoiceChips with its
//! options (crate::widgets::options) and their icons, initial option, Allow Multiselect, Require Selection, then its
//! own sections: Layout, Disable, and the Selected / Unselected Chip Style with their label text looks.
//!
//! Kept as it was (PLAN_MIGRATION.md, bugs): an unset Row Spacing follows the written Chip Spacing, not its variable.

use super::list_tile::{look_value, set_look};
use super::panel::{Editor, PanelCtx, Row, Section};
use super::{choice_from, choice_value, color_from, color_value, from, options, spec_lines, set_spec_lines, PropSpec, PropType, WidgetSpec};
use crate::app::MUTED;
use crate::codegen::{color, dart_str, edge, icon, Gen};
use super::code::text_look_style;
use crate::dart::Call;
use crate::model::{ChipLook, ColorRef, Kind, Node, VarType};
use crate::right::{color_chip, corner_radius_editor, dropdown, number_box, optional_box, padding_editor_labeled, sub_section, switch_line, text_look_block, toggle, value_box};
use egui::{RichText, Ui};
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ChoiceChips,
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "Chips, one per option («choice_chips»), whose choice the page keeps; its On Selected actions run when one is picked. The options can come from a list variable (binding \"options\"), each one from a variable (\"option_0\"…).",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
};

/// Wrap alignment: the panel's labels and Flutter's WrapAlignment.
const ALIGNMENTS: &[(&str, &str)] = &[("Start", "start"), ("Center", "center"), ("End", "end"), ("Space Between", "spaceBetween"), ("Space Around", "spaceAround"), ("Space Evenly", "spaceEvenly")];

const CHIP_KEYS: [&str; 9] = ["backgroundColor", "iconColor", "iconSize", "elevation", "borderColor", "borderWidth", "borderRadius", "labelPadding", "textStyle"];

static PROPS: [PropSpec; 12] = [
    options::OPTIONS,
    PropSpec { name: "optionIcons", label: "Option Icons", ty: PropType::Object, optional: true,
        help: "a Material icon name for each option, in order (each chip's icon, «chip_data»'s); \"\" for none; null: never written", binding: None, fields: &["spec.option_icons"],
        get: |p| spec_lines(p, "option_icons"), set: |p, v| set_spec_lines(p, "option_icons", "optionIcons", v) },
    PropSpec { name: "initialOption", label: "Initial Option", ty: PropType::Text, optional: false, help: "Flutter's initiallySelected: [it]; empty for none", binding: Some("initial_option"),
        fields: &["chips.initial_option"],
        get: |p| json!(p.chips().initial_option), set: |p, v| { p.chips_mut().initial_option = from("initialOption", v)?; Ok(()) } },
    PropSpec { name: "multiselect", label: "Allow Multiselect", ty: PropType::Bool, optional: false, help: "", binding: None, fields: &["chips.multiselect"],
        get: |p| json!(p.chips().multiselect), set: |p, v| { p.chips_mut().multiselect = from("multiselect", v)?; Ok(()) } },
    PropSpec { name: "requireSelection", label: "Require Selection", ty: PropType::Bool, optional: false, help: "", binding: Some("require_selection"), fields: &["chips.require_selection"],
        get: |p| json!(p.chips().require_selection), set: |p, v| { p.chips_mut().require_selection = from("requireSelection", v)?; Ok(()) } },
    // Flutter's chipSpacing, kept in the stored `spacing`.
    PropSpec { name: "chipSpacing", label: "Chip Spacing", ty: PropType::Number, optional: false, help: "", binding: Some("spacing"), fields: &["spacing"],
        get: |p| json!(p.spacing()), set: |p, v| { *p.spacing_mut() = from("chipSpacing", v)?; Ok(()) } },
    PropSpec { name: "rowSpacing", label: "Row Spacing", ty: PropType::Number, optional: true, help: "null: chipSpacing's value", binding: Some("row_spacing"), fields: &["chips.row_spacing"],
        get: |p| json!(p.chips().row_spacing), set: |p, v| { p.chips_mut().row_spacing = from("rowSpacing", v)?; Ok(()) } },
    PropSpec { name: "alignment", label: "Alignment", ty: PropType::Choice(&["start", "center", "end", "spaceBetween", "spaceAround", "spaceEvenly"]), optional: false,
        help: "WrapAlignment of the chips", binding: None, fields: &["chips.alignment"],
        get: |p| choice_value(ALIGNMENTS, &p.chips().alignment), set: |p, v| { p.chips_mut().alignment = choice_from("alignment", ALIGNMENTS, v)?; Ok(()) } },
    PropSpec { name: "disabled", label: "Disable", ty: PropType::Bool, optional: false, help: "onChanged null", binding: None, fields: &["chips.disabled"],
        get: |p| json!(p.chips().disabled), set: |p, v| { p.chips_mut().disabled = from("disabled", v)?; Ok(()) } },
    // The selected chips' background, kept in the stored `fill`.
    PropSpec { name: "selectedChipColor", label: "Selected Chip Style › Color", ty: PropType::Color, optional: true, help: "the selected chips' background (selectedChipStyle's backgroundColor)",
        binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("selectedChipColor", v)?; Ok(()) } },
    PropSpec { name: "selectedChipStyle", label: "Selected Chip Style", ty: PropType::Object, optional: false, help: CHIP_HELP, binding: None, fields: &["chips.selected"],
        get: |p| chip_value(&p.chips().selected), set: |p, v| set_chip(&mut p.chips_mut().selected, "selectedChipStyle", v) },
    PropSpec { name: "unselectedChipStyle", label: "Unselected Chip Style", ty: PropType::Object, optional: false, help: CHIP_HELP, binding: None, fields: &["chips.unselected"],
        get: |p| chip_value(&p.chips().unselected), set: |p, v| set_chip(&mut p.chips_mut().unselected, "unselectedChipStyle", v) },
];

const CHIP_HELP: &str = "{\"backgroundColor\": colour or null (the unselected chips' background, Secondary Background when null; unused on the selected style, whose background is selectedChipColor), \"iconColor\": colour or null, \"iconSize\": number or null, \"elevation\": number, \"borderColor\": colour or null, \"borderWidth\": number or null, \"borderRadius\": number, \"labelPadding\": [start, top, end, bottom], \"textStyle\": the label's look (as a list tile's titleStyle)}; keys left out stay as they are. Bindings: \"fill\", \"chip_icon\", \"chip_icon_size\", \"chip_elevation\", \"chip_border\", \"chip_border_width\" (selected), \"chip_unselected\", \"chip_unsel_icon\", \"chip_unsel_icon_size\", \"chip_unsel_elevation\", \"chip_unsel_border\", \"chip_unsel_border_width\" (unselected)";

/// A chip look as the agent reads it: every key.
fn chip_value(l: &ChipLook) -> Value {
    json!({ "backgroundColor": color_value(&l.color), "iconColor": color_value(&l.icon_color), "iconSize": l.icon_size, "elevation": l.elevation, "borderColor": color_value(&l.border_color),
        "borderWidth": l.border_width, "borderRadius": l.radius, "labelPadding": l.padding, "textStyle": look_value(&l.text) })
}

/// The keys the agent wrote over a chip look.
fn set_chip(l: &mut ChipLook, name: &str, v: Value) -> Result<(), String> {
    let Value::Object(o) = v else { return Err(format!("\"{name}\" is an object of {}", CHIP_KEYS.join(", "))) };
    for (key, v) in o {
        let at = format!("{name}.{key}");
        match key.as_str() {
            "backgroundColor" => l.color = color_from(&at, v)?,
            "iconColor" => l.icon_color = color_from(&at, v)?,
            "iconSize" => l.icon_size = from(&at, v)?,
            "elevation" => l.elevation = from(&at, v)?,
            "borderColor" => l.border_color = color_from(&at, v)?,
            "borderWidth" => l.border_width = from(&at, v)?,
            "borderRadius" => l.radius = from(&at, v)?,
            "labelPadding" => l.padding = from(&at, v)?,
            "textStyle" => set_look(&mut l.text, &at, v)?,
            _ => return Err(format!("\"{name}\" has no \"{key}\"")),
        }
    }
    Ok(())
}

/// The variable keys of a chip style's Color, Icon Color, Icon Size, Elevation, Border Color and Border Width (the
/// selected style keeps the keys the export always read: fill, chip_icon, chip_border).
pub(crate) fn chip_keys(selected: bool) -> [&'static str; 6] {
    if selected { ["fill", "chip_icon", "chip_icon_size", "chip_elevation", "chip_border", "chip_border_width"] }
    else { ["chip_unselected", "chip_unsel_icon", "chip_unsel_icon_size", "chip_unsel_elevation", "chip_unsel_border", "chip_unsel_border_width"] }
}

/// The Define Options section of a ChoiceChips (right/strips/choicechips).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// After it: Layout, Disable (untitled), the Selected and Unselected Chip Styles (right/strips/choicechips).
static SECTIONS: [Section; 4] = [
    Section::Titled("Layout", "layout type chip spacing row spacing alignment", &[Row::Editor(Editor::Custom(layout))]),
    Section::Untitled("Disable", &[Row::Editor(Editor::Custom(disable))]),
    Section::Titled("Selected Chip Style", "color icon size elevation border radius label padding", &[Row::Editor(Editor::Custom(|ui, ctx| chip_style(ui, ctx, true)))]),
    Section::Titled("Unselected Chip Style", "color icon size elevation border radius label padding", &[Row::Editor(Editor::Custom(|ui, ctx| chip_style(ui, ctx, false)))]),
];

/// Each option as "Option N ⚙ 文A" over its field with ×, then its icon ("None"); Add Option; Initial Option ⚙ 文A;
/// Allow Multiselect; Require Selection ⚙.
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let mut icons: Vec<String> = ctx.props.spec.get("option_icons").map(|s| s.split('\n').map(str::to_string).collect()).unwrap_or_default();
    let before = icons.clone();
    if !options::options_from_variable(ui, ctx) {
        let mut remove = None;
        for i in 0..ctx.props.options().len() {
            if options::option_field(ui, ctx, i) { remove = Some(i); }
            while icons.len() <= i { icons.push(String::new()); }
            ui.add_space(4.0);
            crate::icon_picker::button_clearable_wide(ui, ("chip-option-icon", id, i), &mut icons[i], ctx.custom_icons);
            ui.add_space(4.0);
        }
        let p = &mut *ctx.props;
        if let Some(i) = remove { p.options_mut().remove(i); if i < icons.len() { icons.remove(i); } }
        if options::add_option_clicked(ui) { options::add_option(p); }
    }
    let p = &mut *ctx.props;
    icons.truncate(p.options().len());
    // The fields padded with empty icons are no edit: drawing the panel of new chips must not write "\n\n".
    let set = |v: &[String]| v[..v.iter().rposition(|s| !s.is_empty()).map_or(0, |i| i + 1)].to_vec();
    if set(&icons) != set(&before) { p.spec.insert("option_icons".into(), icons.join("\n")); }
    ui.separator();
    let c = p.chips_mut();
    options::text_with_translate_labeled(ui, id, "Initial Option", "initial_option", ctx.bindings, ctx.choices, &mut c.initial_option);
    switch_line(ui, "Allow Multiselect", false, &mut c.multiselect);
    // Require Selection carries ⚙ (right/strips/choicechips).
    crate::bindings::row_inline(ui, "Require Selection", id, "require_selection", VarType::Boolean, ctx.bindings, ctx.choices, |ui| { toggle(ui, &mut c.require_selection); });
}

/// Layout Type (Wrap, the only one), Chip Spacing ⚙ | Row Spacing ⚙, Alignment.
fn layout(ui: &mut Ui, ctx: &mut PanelCtx) {
    let id = ctx.id;
    let p = &mut *ctx.props;
    ui.label(RichText::new("Layout Type").color(MUTED).size(12.5));
    dropdown(ui, "Wrap", |ui| { if ui.selectable_label(true, "Wrap").clicked() { ui.close(); } });
    // Both with ⚙ (right/strips/choicechips).
    // Edited as copies (two of the kind's values at once), written back when changed.
    let (mut spacing_v, mut row_spacing_v) = (p.spacing(), p.chips().row_spacing);
    let (spacing, row_spacing) = (&mut spacing_v, &mut row_spacing_v);
    let (bindings, choices) = (&mut *ctx.bindings, ctx.choices);
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Chip Spacing", id, "spacing", VarType::Double, bindings, choices, |ui| { number_box(ui, ("chip-spacing", id), spacing); });
        crate::bindings::row_keyed(&mut cols[1], "Row Spacing", id, "row_spacing", VarType::Double, bindings, choices, |ui| { optional_box(ui, ("row-spacing", id), row_spacing); });
    });
    if spacing_v != p.spacing() { *p.spacing_mut() = spacing_v; }
    if row_spacing_v != p.chips().row_spacing { p.chips_mut().row_spacing = row_spacing_v; }
    ui.label(RichText::new("Alignment").color(MUTED).size(12.5));
    let current = p.chips().alignment.clone();
    dropdown(ui, &current, |ui| {
        for a in ["Start", "Center", "End", "Space Between", "Space Around", "Space Evenly"] {
            if ui.selectable_label(current == a, a).clicked() { p.chips_mut().alignment = a.into(); ui.close(); }
        }
    });
}

/// "Disable" in bold between two lines.
fn disable(ui: &mut Ui, ctx: &mut PanelCtx) {
    ui.add_space(6.0);
    switch_line(ui, "Disable", true, &mut ctx.props.chips_mut().disabled);
    ui.add_space(6.0);
    ui.separator();
}

/// A chip style: every row with ⚙ (the keys of `chip_keys`, read by the export) and the radius editor, Label
/// Padding, then its label's text look, a sub-section of its own, folded at first.
fn chip_style(ui: &mut Ui, ctx: &mut PanelCtx, selected: bool) {
    let (id, theme) = (ctx.id, ctx.theme);
    let p = &mut *ctx.props;
    // Edited as copies (the fill and the chips' group at once), written back when changed.
    let (mut fill_v, mut chips_v) = (p.fill().clone(), p.chips().clone());
    let fill = &mut fill_v;
    let look = if selected { &mut chips_v.selected } else { &mut chips_v.unselected };
    let [kc, ki, ks, ke, kb, kw] = chip_keys(selected);
    let (b, ch) = (&mut *ctx.bindings, ctx.choices);
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Color", id, kc, VarType::Color, b, ch, |ui| {
            if selected { color_chip(ui, ("chip-sel", id), fill, theme, ColorRef::None); }
            else { color_chip(ui, ("chip-unsel", id), &mut look.color, theme, ColorRef::None); }
        });
        crate::bindings::row_keyed(&mut cols[1], "Icon Color", id, ki, VarType::Color, b, ch, |ui| color_chip(ui, ("chip-icon", id, selected), &mut look.icon_color, theme, ColorRef::None));
    });
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Icon Size", id, ks, VarType::Double, b, ch, |ui| optional_box(ui, ("chip-icon-size", id, selected), &mut look.icon_size));
        crate::bindings::row_keyed(&mut cols[1], "Elevation", id, ke, VarType::Double, b, ch, |ui| { value_box(ui, ("chip-elevation", id, selected), &mut look.elevation); });
    });
    ui.columns(2, |cols| {
        crate::bindings::row_keyed(&mut cols[0], "Border Color", id, kb, VarType::Color, b, ch, |ui| color_chip(ui, ("chip-border", id, selected), &mut look.border_color, theme, ColorRef::None));
        crate::bindings::row_keyed(&mut cols[1], "Border Width", id, kw, VarType::Double, b, ch, |ui| optional_box(ui, ("chip-border-width", id, selected), &mut look.border_width));
    });
    let mut radius = Some([look.radius; 4]);
    corner_radius_editor(ui, (if selected { "chip-radius-sel" } else { "chip-radius-unsel" }, id), &mut radius);
    if let Some(r) = radius { look.radius = r[0]; }
    padding_editor_labeled(ui, Some("Label\nPadding"), &mut look.padding, ctx.spacing_tokens);
    // Its label's text style, a section of its own (right/strips/choicechips).
    if sub_section(ui, "", if selected { "Selected Text Style" } else { "Unselected Text Style" }) {
        text_look_block(ui, ("chip-text", id, if selected { "sel" } else { "unsel" }), &mut look.text, theme);
    }
    let p = &mut *ctx.props;
    if fill_v != *p.fill() { *p.fill_mut() = fill_v; }
    if chips_v != *p.chips() { *p.chips_mut() = chips_v; }
}

/// FlutterFlowChoiceChips on one line (right/strips/choicechips): the chips (each option's text or its variable and
/// its icon, or a list variable's values), onChanged (null while disabled), the spacing, Allow Multiselect, Require
/// Selection, the initial option, the alignment and both chip styles.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    // Each option's text (or its variable) and icon (right/strips/choicechips).
    let icons: Vec<String> = p.spec.get("option_icons").map(|s| s.split('\n').map(str::to_string).collect()).unwrap_or_default();
    let opts: Vec<String> = p.options().iter().enumerate().map(|(i, o)| {
        let label = crate::bindings::dart_value(g.project, p, &format!("option_{i}")).unwrap_or_else(|| g.text(o));
        match icons.get(i).filter(|name| !name.is_empty()) { Some(name) => format!("{}({label}, {})", g.names.chip_data, icon(name)), None => format!("{}({label})", g.names.chip_data) }
    }).collect();
    let c = p.chips();
    let look = |l: &ChipLook, bg: String, selected: bool| {
        let [_, ki, ks, ke, kb, kw] = chip_keys(selected);
        let bound = |key: &str| crate::bindings::dart_value(g.project, p, key);
        let mut parts = vec![format!("backgroundColor: {bg}")];
        if let Some(v) = bound(ki).or_else(|| (l.icon_color != ColorRef::None).then(|| color(g.names, &l.icon_color))) { parts.push(format!("iconColor: {v}")); }
        if let Some(v) = bound(ks).or_else(|| l.icon_size.map(|s| format!("{s:.1}"))) { parts.push(format!("iconSize: {v}")); }
        parts.push(format!("elevation: {}", bound(ke).unwrap_or_else(|| format!("{:.1}", l.elevation))));
        if let Some(v) = bound(kb).or_else(|| (l.border_color != ColorRef::None).then(|| color(g.names, &l.border_color))) { parts.push(format!("borderColor: {v}")); }
        if let Some(v) = bound(kw).or_else(|| l.border_width.map(|w| format!("{w:.1}"))) { parts.push(format!("borderWidth: {v}")); }
        parts.push(format!("borderRadius: BorderRadius.circular({:.1})", l.radius));
        parts.push(format!("labelPadding: {}", edge(&l.padding)));
        // The label's text look (Selected / Unselected Text Style).
        parts.push(format!("textStyle: {}", text_look_style(g.names, &l.text)));
        format!("{}({})", g.names.chip_style, parts.join(", "))
    };
    let selected = look(&c.selected, g.bound_color(p, "fill", p.fill()), true);
    let unselected_color = if c.unselected.color == ColorRef::None { g.names.apply("«theme».of(context).secondaryBackground") } else { g.bound_color(p, "chip_unselected", &c.unselected.color) };
    let unselected = look(&c.unselected, unselected_color, false);
    let alignment = match c.alignment.as_str() { "Center" => "center", "End" => "end", "Space Between" => "spaceBetween", "Space Around" => "spaceAround", "Space Evenly" => "spaceEvenly", _ => "start" };
    let initial = match crate::bindings::dart_value(g.project, p, "initial_option") {
        Some(v) => format!("[{v}]"),
        None if c.initial_option.trim().is_empty() => "null".to_string(),
        None => format!("[{}]", dart_str(g.names, c.initial_option.trim())),
    };
    // Options from a list variable become chips of its values.
    let chip_options = crate::bindings::dart_value(g.project, p, "options").map(|v| format!("{v}.map((label) => {}(label)).toList()", g.names.chip_data)).unwrap_or_else(|| format!("[{}]", opts.join(", ")));
    let call = Call::new(g.names.choice_chips).one_line().arg("options", chip_options);
    let call = if c.disabled {
        call.arg("onChanged", "null")
    } else {
        let (head, body) = options::on_changed(g, n);
        call.arg_callback("onChanged", head, body)
    };
    // Row Spacing, or its variable; unset, Chip Spacing's (its variable included).
    let row_spacing = if c.row_spacing.is_some() || p.bindings.contains_key("row_spacing") { g.number(p, "row_spacing", c.row_spacing.unwrap_or(p.spacing())) } else { g.number(p, "spacing", p.spacing()) };
    call.arg("chipSpacing", format!("{:.1}", g.number(p, "spacing", p.spacing())))
        .arg("rowSpacing", format!("{row_spacing:.1}"))
        .arg("multiselect", c.multiselect.to_string())
        .arg("requireSelection", crate::bindings::dart_value(g.project, p, "require_selection").unwrap_or_else(|| c.require_selection.to_string()))
        .arg("initiallySelected", initial)
        .arg("alignment", format!("WrapAlignment.{alignment}"))
        .arg("selectedChipStyle", selected)
        .arg("unselectedChipStyle", unselected)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::FLUTTERFLOW, Kind::ChoiceChips).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["initialOption"]["default"], json!("Option 1"));
        assert_eq!(props["rowSpacing"]["default"], json!(8.0));
        assert_eq!(props["selectedChipColor"]["default"], json!("Primary"));
        assert_eq!(props["unselectedChipStyle"]["default"]["borderWidth"], json!(1.0));
        assert_eq!(props["unselectedChipStyle"]["default"]["textStyle"]["color"], json!("Secondary Text"));
        assert_eq!(props["alignment"]["default"], json!("start"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("ChoiceChips");
        let chips = Node::new(Kind::ChoiceChips);
        let id = chips.id;
        p.pages[0].root.children.push(chips);
        let set = json!({ "options": ["Day", "Week"], "optionIcons": ["today", ""], "initialOption": "", "multiselect": true, "requireSelection": true, "chipSpacing": 4, "rowSpacing": null,
            "alignment": "spaceBetween", "selectedChipColor": "#FF5722", "selectedChipStyle": { "elevation": 2, "borderRadius": 16, "textStyle": { "fontWeight": 600 } },
            "unselectedChipStyle": { "backgroundColor": null, "borderWidth": null, "labelPadding": [8, 4, 8, 4] } });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.chips().alignment.as_str(), n.props.chips().row_spacing, n.props.spec.get("option_icons").map(String::as_str)), ("Space Between", None, Some("today\n")));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        let expected = format!("            FlutterFlowChoiceChips(options: [ChipData('Day', Icons.today), ChipData('Week')], onChanged: (val) async {{\nsafeSetState(() {{ _ffValues['{id}'] = val; }});\n}}, chipSpacing: 4.0, rowSpacing: 4.0, multiselect: true, requireSelection: true, initiallySelected: null, alignment: WrapAlignment.spaceBetween, selectedChipStyle: ChipStyle(backgroundColor: Color(0xFFFF5722), elevation: 2.0, borderRadius: BorderRadius.circular(16.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).info, fontWeight: FontWeight.w600)), unselectedChipStyle: ChipStyle(backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, elevation: 0.0, borderColor: FlutterFlowTheme.of(context).alternate, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).secondaryText))),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["alignment"], &view["props"]["optionIcons"], &view["props"]["rowSpacing"]), (&json!("spaceBetween"), &json!(["today", ""]), &json!(null)));
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "selectedChipStyle": { "shape": 1 } }) }).is_err());
    }

    /// Row Spacing left unset follows Chip Spacing, its variable included (bug: the written Chip Spacing).
    #[test]
    fn unset_row_spacing_follows_the_chip_spacing_variable() {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::model::Variable::new("value", crate::model::VarType::Double, "4"));
        let mut chips = Node::new(Kind::ChoiceChips);
        chips.props.chips_mut().row_spacing = None;
        chips.props.bindings.insert("spacing".into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
        p.pages[0].root.children.push(chips);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("chipSpacing: (FFAppState().value).toDouble(), rowSpacing: (FFAppState().value).toDouble(),"), "{code}");
    }
}

/// `code()` lowered (conception § 3.5, step 6): FlutterFlowChoiceChips as flutter_flow_widgets.dart builds it,
/// `Wrap(spacing: chipSpacing, runSpacing: rowSpacing, alignment)` of ChoiceChips; a chip is RawChip's
/// `ConstrainedBox(min 48 × 48 on a phone)` › `Center(widthFactor: 1, heightFactor: 1)` › Material / Ink (its colour
/// and shape) › `_RenderChip` (Material 3: padding 8, the style's labelPadding) › the label (`labelLarge` merged
/// with the style's text style, one line, faded). A chip's icon (avatar) is not laid out yet.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::compose;
    use crate::layout::forms::{self as f, Dart};
    use crate::layout::geom::{Alignment, Constraints, Edges};
    use crate::layout::prim::{forms::ChipSpec, Prim, TextOverflow};
    use crate::layout::tree::{Border, BorderSide, Decoration, DecorationPosition, Paint};
    let d = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let options = d.get("options").and_then(|v| f::dart_texts(cx.project, v)).unwrap_or_else(|| n.props.options().clone());
    let rt = f::rt_val(cx, n);
    let picked: Vec<usize> = match rt {
        Some(v) if v.sel.is_some() => v.sel.into_iter().collect(),
        Some(v) if !v.multi.is_empty() => v.multi.clone(),
        _ => {
            let initial = d.get("initiallySelected").and_then(|v| f::dart_texts(cx.project, v)).unwrap_or_default();
            options.iter().enumerate().filter(|(_, o)| initial.contains(o)).map(|(i, _)| i).collect()
        }
    };
    let selected_style = d.call("selectedChipStyle").unwrap_or_default();
    let unselected_style = d.call("unselectedChipStyle").unwrap_or_default();
    let min = if f::tap_target_padded(cx) { 48.0 } else { 0.0 };
    let mut chips = Vec::new();
    for (i, o) in options.iter().enumerate() {
        let on = picked.contains(&i);
        let style = if on { &selected_style } else { &unselected_style };
        let span = crate::layout::style::dart_span(cx, style.get("textStyle").unwrap_or(""), o.clone(), crate::layout::style::LABEL_LARGE);
        let label = f::text(cx, span, crate::layout::text::TextAlign::Start, Some(1), false, TextOverflow::Fade);
        let label_padding = style.get("labelPadding").and_then(f::dart_edges).unwrap_or(Edges::ltrb(8.0, 0.0, 8.0, 0.0));
        let chip = compose::single(&mut cx.tree, Prim::Chip(ChipSpec { padding: Edges::all(8.0), label_padding, density_dy: 0.0 }), Some(label), "ChoiceChip");
        let side = style.get("borderColor").and_then(|c| crate::layout::style::dart_color(cx, c)).map(|c| BorderSide::solid(style.num("borderWidth").unwrap_or(1.0), c));
        let fill = if on { selected_style.get("backgroundColor") } else { unselected_style.get("backgroundColor") };
        let decoration = Decoration {
            color: fill.and_then(|c| crate::layout::style::dart_color(cx, c)),
            border: side.map(|s| Border { left: s, top: s, right: s, bottom: s }),
            border_radius: Some(style.get("borderRadius").and_then(f::dart_radius).unwrap_or([8.0; 4])),
            ..Decoration::default()
        };
        // `Ink(decoration: ShapeDecoration(shape))` pads its child by the shape's side (`ShapeDecoration.padding`): the
        // style's border, else Material 3's default side of width 1 (transparent when selected).
        let inset = compose::padding(&mut cx.tree, Edges::all(side.map_or(1.0, |s| s.width)), Some(chip));
        let ink = compose::proxy(&mut cx.tree, Paint::Decoration(decoration, DecorationPosition::Background), Some(inset), "Ink");
        let centered = compose::align_factors(&mut cx.tree, Alignment::CENTER, Some(1.0), Some(1.0), Some(ink));
        let chip = compose::constrained_box(&mut cx.tree, Constraints::new(min, f64::INFINITY, min, f64::INFINITY), Some(centered));
        // The chip the preview's tap picks (its tap target).
        cx.part(n.id, chip);
        chips.push(chip);
    }
    f::wrap(cx, false, d.get("alignment").unwrap_or(""), d.num("chipSpacing").unwrap_or(8.0), d.num("rowSpacing").unwrap_or(8.0), &chips)
}
