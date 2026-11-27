//! ChoiceChips in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): FlutterFlowChoiceChips with its
//! options (crate::widgets::options) and their icons, initial option, Allow Multiselect, Require Selection, then its
//! own sections: Layout, Disable, and the Selected / Unselected Chip Style with their label text looks.
//!
//! Kept as it was (PLAN_MIGRATION.md, bugs): an unset Row Spacing follows the written Chip Spacing, not its variable.

use super::list_tile::{look_value, set_look};
use super::panel::{Editor, PanelCtx, Row, Section};
use super::{choice_from, choice_value, color_from, color_value, from, options, spec_lines, set_spec_lines, PropSpec, PropType, WidgetSpec};
use crate::codegen::{color, dart_str, edge, icon, Gen};
use super::code::text_look_style;
use crate::dart::Call;
use crate::model::{ChipLook, ColorRef, Kind, Node, VarType};
use egui::Ui;
use serde_json::{json, Value};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::ChoiceChips,
    label: "ChoiceChips",
    new: new_props,
    children: Vec::new,
    dropped: |_| {},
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
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e931}'),
    value: Some(super::WidgetValue { ty: crate::model::VarType::String, initial: Some(super::empty_value), focus: false }),
    triggers: &[crate::model::Trigger::OnSelected],
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    // 81-choicechips/03…07: Initial Option empty (the canvas shows the first chip chosen), Icon Color Info and
    // Secondary Text, Icon Size 16, no border on the unselected chips, Label Padding empty.
    *p.options_mut() = vec!["Option 1".into(), "Option 2".into(), "Option 3".into()];
    *p.fill_mut() = ColorRef::theme("Primary");
    *p.color_mut() = ColorRef::theme("Primary Text");
    *p.spacing_mut() = 8.0;
    let c = p.chips_mut();
    c.selected.icon_color = ColorRef::theme("Info");
    c.selected.icon_size = Some(16.0);
    c.selected.padding = [0.0; 4];
    c.unselected.icon_color = ColorRef::theme("Secondary Text");
    c.unselected.icon_size = Some(16.0);
    c.unselected.border_color = ColorRef::None;
    c.unselected.border_width = None;
    c.unselected.padding = [0.0; 4];
}

/// Wrap alignment: the panel's labels and Flutter's WrapAlignment.
const ALIGNMENTS: &[(&str, &str)] = &[("Start", "start"), ("Center", "center"), ("End", "end"), ("Space Between", "spaceBetween"), ("Space Around", "spaceAround"), ("Space Evenly", "spaceEvenly")];

const CHIP_KEYS: [&str; 9] = ["backgroundColor", "iconColor", "iconSize", "elevation", "borderColor", "borderWidth", "borderRadius", "labelPadding", "textStyle"];

static PROPS: [PropSpec; 12] = [
    options::OPTIONS,
    PropSpec { name: "optionIcons", label: "Option Icons", ty: PropType::Object, optional: true,
        help: "a Material icon name for each option, in order (each chip's icon, «chip_data»'s); \"\" for none; null: never written", binding: None, fields: &["spec.option_icons"],
        get: |p| spec_lines(p, "option_icons"), set: |p, v| set_spec_lines(p, "option_icons", "optionIcons", v), ff: None, dart: None },
    PropSpec { name: "initialOption", label: "Initial Option", ty: PropType::Text, optional: false, help: "Flutter's initiallySelected: [it]; empty for none", binding: Some("initial_option"),
        fields: &["chips.initial_option"],
        get: |p| json!(p.chips().initial_option), set: |p, v| { p.chips_mut().initial_option = from("initialOption", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "multiselect", label: "Allow Multiselect", ty: PropType::Bool, optional: false, help: "", binding: None, fields: &["chips.multiselect"],
        get: |p| json!(p.chips().multiselect), set: |p, v| { p.chips_mut().multiselect = from("multiselect", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "requireSelection", label: "Require Selection", ty: PropType::Bool, optional: false, help: "", binding: Some("require_selection"), fields: &["chips.require_selection"],
        get: |p| json!(p.chips().require_selection), set: |p, v| { p.chips_mut().require_selection = from("requireSelection", v)?; Ok(()) }, ff: None, dart: None },
    // Flutter's chipSpacing, kept in the stored `spacing`.
    PropSpec { name: "chipSpacing", label: "Chip Spacing", ty: PropType::Number, optional: false, help: "", binding: Some("spacing"), fields: &["spacing"],
        get: |p| json!(p.spacing()), set: |p, v| { *p.spacing_mut() = from("chipSpacing", v)?; Ok(()) }, ff: Some("choiceChips.chipSpacingValue"), dart: None },
    PropSpec { name: "rowSpacing", label: "Row Spacing", ty: PropType::Number, optional: true, help: "null: chipSpacing's value", binding: Some("row_spacing"), fields: &["chips.row_spacing"],
        get: |p| json!(p.chips().row_spacing), set: |p, v| { p.chips_mut().row_spacing = from("rowSpacing", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "alignment", label: "Alignment", ty: PropType::Choice(&["start", "center", "end", "spaceBetween", "spaceAround", "spaceEvenly"]), optional: false,
        help: "WrapAlignment of the chips", binding: None, fields: &["chips.alignment"],
        get: |p| choice_value(ALIGNMENTS, &p.chips().alignment), set: |p, v| { p.chips_mut().alignment = choice_from("alignment", ALIGNMENTS, v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "disabled", label: "Disable", ty: PropType::Bool, optional: false, help: "onChanged null", binding: None, fields: &["chips.disabled"],
        get: |p| json!(p.chips().disabled), set: |p, v| { p.chips_mut().disabled = from("disabled", v)?; Ok(()) }, ff: None, dart: None },
    // The selected chips' background, kept in the stored `fill`.
    PropSpec { name: "selectedChipColor", label: "Selected Chip Style › Color", ty: PropType::Color, optional: true, help: "the selected chips' background (selectedChipStyle's backgroundColor)",
        binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("selectedChipColor", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "selectedChipStyle", label: "Selected Chip Style", ty: PropType::Object, optional: false, help: CHIP_HELP, binding: None, fields: &["chips.selected"],
        get: |p| chip_value(&p.chips().selected), set: |p, v| set_chip(&mut p.chips_mut().selected, "selectedChipStyle", v), ff: None, dart: None },
    PropSpec { name: "unselectedChipStyle", label: "Unselected Chip Style", ty: PropType::Object, optional: false, help: CHIP_HELP, binding: None, fields: &["chips.unselected"],
        get: |p| chip_value(&p.chips().unselected), set: |p, v| set_chip(&mut p.chips_mut().unselected, "unselectedChipStyle", v), ff: None, dart: None },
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

/// The Define Options section of a ChoiceChips (81-choicechips/02, 03).
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];

/// After it (81-choicechips/03…07): Initial Option and the switches (untitled), Layout, Disable, the Selected and
/// Unselected Chip Styles, each with its text style folded in a section of its own.
static SECTIONS: [Section; 7] = [
    Section::Untitled("initial option multiselect require selection", &[Row::Editor(Editor::Custom(selection))]),
    Section::Titled("Layout", "layout type chip spacing row spacing alignment", &[Row::Editor(Editor::Custom(layout))]),
    Section::Untitled("Disable", &[Row::Editor(Editor::Custom(disable))]),
    Section::Titled("Selected Chip Style", "color icon size elevation border radius label padding", &[Row::Editor(Editor::Custom(|ui, ctx| chip_style(ui, ctx, true)))]),
    Section::Titled("Selected Text Style", "folded selected text style font", &[Row::Editor(Editor::Custom(|ui, ctx| chip_text(ui, ctx, true)))]),
    Section::Titled("Unselected Chip Style", "color icon size elevation border radius label padding", &[Row::Editor(Editor::Custom(|ui, ctx| chip_style(ui, ctx, false)))]),
    Section::Titled("Unselected Text Style", "folded unselected text style font", &[Row::Editor(Editor::Custom(|ui, ctx| chip_text(ui, ctx, false)))]),
];

/// Each option as « Option N ⚙ » over its field with ×, its icon (« None ») under it; Add Option.
fn panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    if options::options_from_variable(ui, ctx) { return; }
    let id = ctx.id;
    let mut icons: Vec<String> = ctx.props.spec.get("option_icons").map(|s| s.split('\n').map(str::to_string).collect()).unwrap_or_default();
    let before = icons.clone();
    super::fine::body(ui, |ui, lay| {
        let mut remove = None;
        for i in 0..ctx.props.options().len() {
            if super::form_b::option_row(ui, lay, ctx, i) { remove = Some(i); }
            while icons.len() <= i { icons.push(String::new()); }
            let r = egui::Rect::from_min_size(egui::pos2(lay.x, lay.y - 9.0), egui::vec2(lay.w, 32.0));
            super::form_b::icon(ui, r, ("chip-option-icon", id, i), &mut icons[i], ctx.custom_icons, true);
            lay.next(29.0);
        }
        if let Some(i) = remove { ctx.props.options_mut().remove(i); if i < icons.len() { icons.remove(i); } }
        if super::form_b::link(ui, lay.x + 8.0, lay.y + 2.0, egui::Id::new(("chip-add-option", id)), "Add Option") { options::add_option(ctx.props); }
        lay.next(16.0);
    });
    let p = &mut *ctx.props;
    icons.truncate(p.options().len());
    // The fields padded with empty icons are no edit: drawing the panel of new chips must not write "\n\n".
    let set = |v: &[String]| v[..v.iter().rposition(|s| !s.is_empty()).map_or(0, |i| i + 1)].to_vec();
    if set(&icons) != set(&before) { p.spec.insert("option_icons".into(), icons.join("\n")); }
}

/// Initial Option ⚙ (Initially Selected ⚙ and Add Selected while multiselect), Allow Multiselect, Require Selection ⚙
/// (hidden while multiselect): 81-choicechips/03, 08, 09.
fn selection(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::ROW;
    use super::form_b as b;
    let id = ctx.id;
    b::untitled(ui, |ui, lay| {
        let multiselect = ctx.props.chips().multiselect;
        if multiselect {
            // 81-choicechips/08: the head 51 under Add Option, Add Selected 34 under it, Allow Multiselect 41 under that.
            lay.y += 6.0;
            b::bold_head(ui, lay, ctx, "Initially Selected", Some(("initial_option", VarType::String)));
            lay.next(25.0);
            let mut picked: Vec<String> = ctx.props.spec.get("initial").map(|s| s.split('\n').filter(|s| !s.is_empty()).map(String::from).collect()).unwrap_or_default();
            let before = picked.clone();
            let options = ctx.props.options().clone();
            let mut drop = None;
            for (i, value) in picked.iter_mut().enumerate() {
                let r = egui::Rect::from_min_size(egui::pos2(lay.x, lay.y), egui::vec2(lay.w - 30.0, 32.0));
                let labels: Vec<&str> = options.iter().map(String::as_str).collect();
                let at = labels.iter().position(|o| *o == value.as_str()).unwrap_or(0);
                if let Some(k) = b::list(ui, egui::Id::new(("chip-initial", id, i)), r, &labels, at) { *value = labels[k].to_string(); }
                if b::x_button(ui, egui::pos2(lay.x + lay.w - 12.0, r.center().y), egui::Id::new(("chip-initial-x", id, i))) { drop = Some(i); }
                lay.next(32.0);
            }
            if let Some(i) = drop { picked.remove(i); }
            if b::link(ui, lay.x + 8.0, lay.y, egui::Id::new(("chip-add-selected", id)), "Add Selected") {
                if let Some(first) = options.iter().find(|o| !picked.contains(o)) { picked.push(first.clone()); }
            }
            if picked != before { ctx.props.spec.insert("initial".into(), picked.join("\n")); }
            lay.next(24.0);
        } else {
            super::fine::label(ui, ctx, lay.x, lay.y, "Initial Option", Some(("initial_option", VarType::String)));
            let r = b::field(lay, lay.x, lay.w);
            if !crate::text_panel::bound_chip(ui, r, (id, "initial_option"), ctx.bindings, "initial_option") {
                let current = ctx.props.chips().initial_option.clone();
                if let Some(t) = super::fine::text_field(ui, r, egui::Id::new(("chip-initial-option", id)), &current, "") { ctx.props.chips_mut().initial_option = t; }
            }
            lay.next(ROW);
        }
        let mut on = ctx.props.chips().multiselect;
        if b::switch(ui, lay, ctx, "Allow Multiselect", None, &mut on) { ctx.props.chips_mut().multiselect = on; }
        lay.space(2.0);
        if !multiselect {
            let mut on = ctx.props.chips().require_selection;
            if b::switch(ui, lay, ctx, "Require Selection", Some(("require_selection", VarType::Boolean)), &mut on) { ctx.props.chips_mut().require_selection = on; }
        } else {
            // Layout 52 under Allow Multiselect.
            lay.space(10.0);
        }
    });
}

/// Layout Type (Wrap, Row), Chip Spacing ⚙ | Row Spacing ⚙, Alignment (81-choicechips/04, 11).
fn layout(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::fine::{HALF, ROW};
    use super::form_b as b;
    super::fine::body(ui, |ui, lay| {
        let row = ctx.props.spec.get("layout_type").is_some_and(|t| t == "Row");
        if let Some(i) = b::list_row(ui, lay, ctx, "Layout Type", None, &["Wrap", "Row"], usize::from(row)) {
            if i == 1 { ctx.props.spec.insert("layout_type".into(), "Row".into()); } else { ctx.props.spec.remove("layout_type"); }
        }
        let r = b::right(lay);
        let spacing = ctx.props.spacing();
        if let Some(Some(v)) = b::number(ui, lay, ctx, lay.x, HALF, "Chip Spacing", Some(("spacing", VarType::Double)), Some(spacing), false) { *ctx.props.spacing_mut() = v; }
        let rs = ctx.props.chips().row_spacing;
        if let Some(v) = b::number(ui, lay, ctx, r, HALF, "Row Spacing", Some(("row_spacing", VarType::Double)), rs, false) { ctx.props.chips_mut().row_spacing = v; }
        lay.next(ROW);
        let current = ctx.props.chips().alignment.clone();
        let labels: Vec<&str> = ALIGNMENTS.iter().map(|(l, _)| *l).collect();
        let at = labels.iter().position(|l| *l == current).unwrap_or(0);
        if let Some(i) = b::list_row(ui, lay, ctx, "Alignment", None, &labels, at) { ctx.props.chips_mut().alignment = labels[i].into(); }
    });
}

/// Disable (81-choicechips/10): the switch; on, its condition and Disabled Color ⚙.
fn disable(ui: &mut Ui, ctx: &mut PanelCtx) {
    let mut on = ctx.props.chips().disabled;
    super::form_b::switch_section(ui, ctx, "Disable", "disabled", &mut on, |ui, ctx, top| {
        let mut lay = super::fine::Lay::new(ui);
        lay.y = top + 2.0;
        let mut c = crate::layout_props::spec_color(ctx.props, "disabled_color", ColorRef::None);
        if super::form_b::color(ui, &lay, ctx, lay.x, "Disabled Color", Some(("disabled_color", VarType::Color)), &mut c) { crate::layout_props::set_spec_color(ctx.props, "disabled_color", &c); }
        lay.next(super::fine::ROW);
        lay.y - top + 1.0
    });
    if on != ctx.props.chips().disabled { ctx.props.chips_mut().disabled = on; }
}

/// A chip style (81-choicechips/05…07): Color ⚙ | Icon Color ⚙, Icon Size ⚙ | Elevation ⚙, Border Color ⚙ | Border
/// Width ⚙ (the keys of `chip_keys`, read by the export), Border Radius, Label Padding.
fn chip_style(ui: &mut Ui, ctx: &mut PanelCtx, selected: bool) {
    use super::fine::{HALF, ROW};
    use super::form_b as b;
    let [kc, ki, ks, ke, kb, kw] = chip_keys(selected);
    // Each style in a scope of its own: their fields keep their ids apart.
    ui.push_id(("chip-style", selected), |ui| super::fine::body(ui, |ui, lay| {
        let r = b::right(lay);
        let mut chips = ctx.props.chips().clone();
        let mut fill = ctx.props.fill().clone();
        let look = if selected { &mut chips.selected } else { &mut chips.unselected };
        if selected { b::color(ui, lay, ctx, lay.x, "Color", Some((kc, VarType::Color)), &mut fill); }
        else { b::color(ui, lay, ctx, lay.x, "Color", Some((kc, VarType::Color)), &mut look.color); }
        b::color(ui, lay, ctx, r, "Icon Color", Some((ki, VarType::Color)), &mut look.icon_color);
        lay.next(ROW);
        if let Some(v) = b::number(ui, lay, ctx, lay.x, HALF, "Icon Size", Some((ks, VarType::Double)), look.icon_size, false) { look.icon_size = v; }
        if let Some(v) = b::number(ui, lay, ctx, r, HALF, "Elevation", Some((ke, VarType::Double)), Some(look.elevation), false) { look.elevation = v.unwrap_or(0.0); }
        lay.next(ROW);
        b::color(ui, lay, ctx, lay.x, "Border Color", Some((kb, VarType::Color)), &mut look.border_color);
        if let Some(v) = b::number(ui, lay, ctx, r, HALF, "Border Width", Some((kw, VarType::Double)), look.border_width, false) { look.border_width = v; }
        lay.next(ROW);
        // Border Radius: its own props (radius and « radii » of a copy), the chip's radius written back.
        let mut tmp = crate::model::WidgetProps::default();
        *tmp.radius_mut() = look.radius;
        let mut none = Default::default();
        b::apart(ui, ctx, if selected { 5 } else { 6 }, &mut tmp, &mut none, |ui, ctx| b::radius(ui, lay, ctx));
        look.radius = tmp.radius();
        let mut pad = look.padding;
        if b::padding(ui, lay, ctx, &["Label", "Padding"], if selected { "chip-pad-sel" } else { "chip-pad-unsel" }, &mut pad) { look.padding = pad; }
        // 81-choicechips/05: the next title 92 under the frame's R.
        lay.space(-10.0);
        if selected && fill != *ctx.props.fill() { *ctx.props.fill_mut() = fill; }
        if chips != *ctx.props.chips() { *ctx.props.chips_mut() = chips; }
    }));
}

/// Selected / Unselected Text Style (folded): the chip's label look as the text block.
fn chip_text(ui: &mut Ui, ctx: &mut PanelCtx, selected: bool) {
    let mut chips = ctx.props.chips().clone();
    let look = if selected { &mut chips.selected.text } else { &mut chips.unselected.text };
    let mut tmp = super::text_rows::look_props(look);
    let default = if selected { "Info" } else { "Secondary Text" };
    // A chip's label look takes no variable: its ⚙ bind nothing of the widget.
    let mut bindings = Default::default();
    super::form_b::apart(ui, ctx, if selected { 3 } else { 4 }, &mut tmp, &mut bindings, |ui, ctx| {
        super::fine::body(ui, |ui, lay| super::fine::text_block(ui, lay, ctx, super::fine::TextBlock { styling: true, color: default }));
    });
    super::text_rows::set_look(look, &tmp);
    if chips != *ctx.props.chips() { *ctx.props.chips_mut() = chips; }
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
        if let Some(v) = bound(ki).or_else(|| (l.icon_color != ColorRef::None).then(|| color(&l.icon_color))) { parts.push(format!("iconColor: {v}")); }
        if let Some(v) = bound(ks).or_else(|| l.icon_size.map(|s| format!("{s:.1}"))) { parts.push(format!("iconSize: {v}")); }
        parts.push(format!("elevation: {}", bound(ke).unwrap_or_else(|| format!("{:.1}", l.elevation))));
        if let Some(v) = bound(kb).or_else(|| (l.border_color != ColorRef::None).then(|| color(&l.border_color))) { parts.push(format!("borderColor: {v}")); }
        if let Some(v) = bound(kw).or_else(|| l.border_width.map(|w| format!("{w:.1}"))) { parts.push(format!("borderWidth: {v}")); }
        // Border Radius, or the variable on its ⚙ (« radius », both styles').
        parts.push(format!("borderRadius: BorderRadius.circular({})", bound("radius").map(|v| format!("({v}).toDouble()")).unwrap_or_else(|| format!("{:.1}", l.radius))));
        // Label Padding left empty: Flutter's own (81-choicechips/05).
        if l.padding.iter().any(|v| *v != 0.0) { parts.push(format!("labelPadding: {}", edge(&l.padding))); }
        // The label's text look (Selected / Unselected Text Style).
        parts.push(format!("textStyle: {}", text_look_style(&l.text)));
        format!("{}({})", g.names.chip_style, parts.join(", "))
    };
    // Disable's condition (a Boolean variable; none set, always disabled) and its Disabled Color on both styles.
    let condition = if c.disabled { crate::bindings::dart_value(g.project, p, "disabled") } else { None };
    let disabled_color = (c.disabled && (p.spec.get("disabled_color").is_some_and(|v| !v.is_empty()) || p.bindings.contains_key("disabled_color")))
        .then(|| g.bound_color(p, "disabled_color", &crate::layout_props::spec_color(p, "disabled_color", ColorRef::None)));
    let tint = |bg: String| match (&disabled_color, &condition) { (Some(d), Some(cond)) => format!("({cond}) ? {d} : {bg}"), (Some(d), None) => d.clone(), _ => bg };
    let selected = look(&c.selected, tint(g.bound_color(p, "fill", p.fill())), true);
    let unselected_color = if c.unselected.color == ColorRef::None { crate::codegen::theme_color("secondaryBackground") } else { g.bound_color(p, "chip_unselected", &c.unselected.color) };
    let unselected = look(&c.unselected, tint(unselected_color), false);
    let alignment = match c.alignment.as_str() { "Center" => "center", "End" => "end", "Space Between" => "spaceBetween", "Space Around" => "spaceAround", "Space Evenly" => "spaceEvenly", _ => "start" };
    // Allow Multiselect: the options Initially Selected (81-choicechips/08), else the Initial Option.
    let several: Vec<String> = p.spec.get("initial").map(|s| s.split('\n').filter(|s| !s.is_empty()).map(dart_str).collect()).unwrap_or_default();
    let initial = match crate::bindings::dart_value(g.project, p, "initial_option") {
        Some(v) if c.multiselect => v,
        Some(v) => format!("[{v}]"),
        None if c.multiselect && !several.is_empty() => format!("[{}]", several.join(", ")),
        None if c.initial_option.trim().is_empty() => "null".to_string(),
        None => format!("[{}]", dart_str(c.initial_option.trim())),
    };
    // Options from a list variable become chips of its values.
    let chip_options = crate::bindings::dart_value(g.project, p, "options").map(|v| format!("{v}.map((label) => {}(label)).toList()", g.names.chip_data)).unwrap_or_else(|| format!("[{}]", opts.join(", ")));
    let call = Call::new(g.names.choice_chips).one_line().arg("options", chip_options);
    let call = if c.disabled && condition.is_none() {
        call.arg("onChanged", "null")
    } else {
        let (head, body) = options::on_changed(g, n);
        let head = match &condition { Some(cond) => format!("({cond}) ? null : {head}"), None => head };
        call.arg_callback("onChanged", head, body)
    };
    // Row Spacing, or its variable; unset, Chip Spacing's (its variable included).
    let row_spacing = if c.row_spacing.is_some() || p.bindings.contains_key("row_spacing") { g.number(p, "row_spacing", c.row_spacing.unwrap_or(p.spacing())) } else { g.number(p, "spacing", p.spacing()) };
    let call = call.arg("chipSpacing", format!("{:.1}", g.number(p, "spacing", p.spacing())))
        .arg("rowSpacing", format!("{row_spacing:.1}"))
        .arg("multiselect", c.multiselect.to_string())
        .arg("requireSelection", if c.multiselect { "false".to_string() } else { crate::bindings::dart_value(g.project, p, "require_selection").unwrap_or_else(|| c.require_selection.to_string()) })
        .arg("initiallySelected", initial)
        .arg("alignment", format!("WrapAlignment.{alignment}"))
        .arg("selectedChipStyle", selected)
        .arg("unselectedChipStyle", unselected);
    // Layout Type › Row (81-choicechips/11): the chips on one line that scrolls sideways.
    if p.spec.get("layout_type").is_some_and(|t| t == "Row") {
        Call::new("SingleChildScrollView").one_line().arg("scrollDirection", "Axis.horizontal").child_inline(call)
    } else {
        call
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::ChoiceChips).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["initialOption"]["default"], json!(""));
        assert_eq!(props["rowSpacing"]["default"], json!(8.0));
        assert_eq!(props["selectedChipColor"]["default"], json!("Primary"));
        assert_eq!(props["unselectedChipStyle"]["default"]["borderWidth"], json!(null));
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            FullChoiceChips(options: [FullChipData('Day', Icons.today), FullChipData('Week')], onChanged: (val) async {{\nsafeSetState(() {{ _values['{id}'] = val; }});\n}}, chipSpacing: 4.0, rowSpacing: 4.0, multiselect: true, requireSelection: false, initiallySelected: null, alignment: WrapAlignment.spaceBetween, selectedChipStyle: FullChipStyle(backgroundColor: Color(0xFFFF5722), iconColor: context.appColors.info, iconSize: 16.0, elevation: 2.0, borderRadius: BorderRadius.circular(16.0), textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.info, fontWeight: FontWeight.w600)), unselectedChipStyle: FullChipStyle(backgroundColor: context.appColors.secondaryBackground, iconColor: context.appColors.secondaryText, iconSize: 16.0, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText))),\n");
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
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("chipSpacing: (value).toDouble(), rowSpacing: (value).toDouble(),"), "{code}");
    }
}

/// `code()` lowered (conception § 3.5, step 6): FullChoiceChips as widgets.dart builds it,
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
    let whole = Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    // Layout Type › Row: the chips' call inside its SingleChildScrollView.
    let d = whole.find(Gen::new(cx.project).names.choice_chips).unwrap_or(whole);
    let options = d.get("options").and_then(|v| f::dart_texts(cx, v)).unwrap_or_else(|| n.props.options().clone());
    let rt = f::rt_val(cx, n);
    let picked: Vec<usize> = match rt {
        Some(v) if v.sel.is_some() => v.sel.into_iter().collect(),
        Some(v) if !v.multi.is_empty() => v.multi.clone(),
        _ => {
            let initial = d.get("initiallySelected").and_then(|v| f::dart_texts(cx, v)).unwrap_or_default();
            // 81-choicechips/01: the editor shows the first chip chosen while none is initially.
            if initial.is_empty() && !cx.preview() { vec![0] } else { options.iter().enumerate().filter(|(_, o)| initial.contains(o)).map(|(i, _)| i).collect() }
        }
    };
    let selected_style = d.call("selectedChipStyle").unwrap_or_default();
    let unselected_style = d.call("unselectedChipStyle").unwrap_or_default();
    // 81-choicechips/01: compact chips, 24 high, without the tap target's padding.
    let min = 0.0;
    let mut chips = Vec::new();
    for (i, o) in options.iter().enumerate() {
        let on = picked.contains(&i);
        let style = if on { &selected_style } else { &unselected_style };
        let span = crate::layout::style::dart_span(cx, style.get("textStyle").unwrap_or(""), o.clone(), crate::layout::style::LABEL_LARGE);
        let label = f::text(cx, span, crate::layout::text::TextAlign::Start, Some(1), false, TextOverflow::Fade);
        let label_padding = style.get("labelPadding").and_then(f::dart_edges).unwrap_or(Edges::ltrb(8.0, 0.0, 8.0, 0.0));
        let chip = compose::single(&mut cx.tree, Prim::Chip(ChipSpec { padding: Edges::ltrb(4.0, 2.0, 4.0, 2.0), label_padding, density_dy: 0.0 }), Some(label), "ChoiceChip");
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

#[cfg(test)]
mod parity_tests {
    use crate::model::{ColorRef, Kind, Node, Project};

    fn page_code(n: Node) -> String {
        let mut p = Project::blank("Chips");
        p.pages[0].root.children = vec![n];
        crate::codegen::widgets_page_file(&p, &p.pages[0]).text
    }

    /// 81-choicechips/03…07: a new ChoiceChips has no initial option, Icon Color Info / Secondary Text and Icon Size
    /// 16, no border on the unselected chips and no Label Padding (not written).
    #[test]
    fn a_new_choice_chips_has_the_originals_defaults() {
        let n = Node::new(Kind::ChoiceChips);
        let c = n.props.chips();
        assert_eq!((c.initial_option.as_str(), &c.selected.icon_color, c.selected.icon_size, &c.unselected.border_color, c.unselected.border_width), ("", &ColorRef::theme("Info"), Some(16.0), &ColorRef::None, None));
        let code = page_code(n);
        assert!(!code.contains("labelPadding") && code.contains("initiallySelected: null"), "{code}");
    }

    /// 81-choicechips/08: Allow Multiselect writes the options Initially Selected, Require Selection off.
    #[test]
    fn multiselect_writes_the_options_initially_selected() {
        let mut n = Node::new(Kind::ChoiceChips);
        n.props.chips_mut().multiselect = true;
        n.props.chips_mut().require_selection = true;
        n.props.spec.insert("initial".into(), "Option 2\nOption 3".into());
        let code = page_code(n);
        assert!(code.contains("multiselect: true, requireSelection: false, initiallySelected: ['Option 2', 'Option 3']"), "{code}");
    }

    /// 81-choicechips/11: Layout Type › Row puts the chips on one line that scrolls sideways; 10: Disable's colour.
    #[test]
    fn a_row_scrolls_sideways() {
        let mut n = Node::new(Kind::ChoiceChips);
        n.props.spec.insert("layout_type".into(), "Row".into());
        n.props.chips_mut().disabled = true;
        crate::layout_props::set_spec_color(&mut n.props, "disabled_color", &ColorRef::theme("Alternate"));
        let code = page_code(n);
        assert!(code.contains("SingleChildScrollView(scrollDirection: Axis.horizontal, child: FullChoiceChips("), "{code}");
        assert!(code.contains("onChanged: null") && code.contains("backgroundColor: context.appColors.alternate"), "{code}");
    }
}
