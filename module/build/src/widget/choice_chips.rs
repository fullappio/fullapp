use crate::export::codegen::{Gen, color, dart_str, edge, icon};
use crate::core::dart::Call;
use crate::core::model::{ChipLook, ColorRef, Kind, Node};
use serde_json::{Value, json};
use super::code::text_look_style;
use super::list_tile::{look_value, set_look};
use super::{PropSpec, PropType, WidgetSpec, choice_from, choice_value, color_from, color_value, from, options, set_spec_lines, spec_lines};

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
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e931}'),
    value: Some(super::WidgetValue { ty: crate::core::model::VarType::String, initial: Some(super::empty_value), focus: false }),
    triggers: &[crate::core::model::Trigger::OnSelected],
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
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

pub(crate) const ALIGNMENTS: &[(&str, &str)] = &[("Start", "start"), ("Center", "center"), ("End", "end"), ("Space Between", "spaceBetween"), ("Space Around", "spaceAround"), ("Space Evenly", "spaceEvenly")];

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
    PropSpec { name: "chipSpacing", label: "Chip Spacing", ty: PropType::Number, optional: false, help: "", binding: Some("spacing"), fields: &["spacing"],
        get: |p| json!(p.spacing()), set: |p, v| { *p.spacing_mut() = from("chipSpacing", v)?; Ok(()) }, ff: Some("choiceChips.chipSpacingValue"), dart: None },
    PropSpec { name: "rowSpacing", label: "Row Spacing", ty: PropType::Number, optional: true, help: "null: chipSpacing's value", binding: Some("row_spacing"), fields: &["chips.row_spacing"],
        get: |p| json!(p.chips().row_spacing), set: |p, v| { p.chips_mut().row_spacing = from("rowSpacing", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "alignment", label: "Alignment", ty: PropType::Choice(&["start", "center", "end", "spaceBetween", "spaceAround", "spaceEvenly"]), optional: false,
        help: "WrapAlignment of the chips", binding: None, fields: &["chips.alignment"],
        get: |p| choice_value(ALIGNMENTS, &p.chips().alignment), set: |p, v| { p.chips_mut().alignment = choice_from("alignment", ALIGNMENTS, v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "disabled", label: "Disable", ty: PropType::Bool, optional: false, help: "onChanged null", binding: None, fields: &["chips.disabled"],
        get: |p| json!(p.chips().disabled), set: |p, v| { p.chips_mut().disabled = from("disabled", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "selectedChipColor", label: "Selected Chip Style › Color", ty: PropType::Color, optional: true, help: "the selected chips' background (selectedChipStyle's backgroundColor)",
        binding: Some("fill"), fields: &["fill"],
        get: |p| color_value(p.fill()), set: |p, v| { *p.fill_mut() = color_from("selectedChipColor", v)?; Ok(()) }, ff: None, dart: None },
    PropSpec { name: "selectedChipStyle", label: "Selected Chip Style", ty: PropType::Object, optional: false, help: CHIP_HELP, binding: None, fields: &["chips.selected"],
        get: |p| chip_value(&p.chips().selected), set: |p, v| set_chip(&mut p.chips_mut().selected, "selectedChipStyle", v), ff: None, dart: None },
    PropSpec { name: "unselectedChipStyle", label: "Unselected Chip Style", ty: PropType::Object, optional: false, help: CHIP_HELP, binding: None, fields: &["chips.unselected"],
        get: |p| chip_value(&p.chips().unselected), set: |p, v| set_chip(&mut p.chips_mut().unselected, "unselectedChipStyle", v), ff: None, dart: None },
];

const CHIP_HELP: &str = "{\"backgroundColor\": colour or null (the unselected chips' background, Secondary Background when null; unused on the selected style, whose background is selectedChipColor), \"iconColor\": colour or null, \"iconSize\": number or null, \"elevation\": number, \"borderColor\": colour or null, \"borderWidth\": number or null, \"borderRadius\": number, \"labelPadding\": [start, top, end, bottom], \"textStyle\": the label's look (as a list tile's titleStyle)}; keys left out stay as they are. Bindings: \"fill\", \"chip_icon\", \"chip_icon_size\", \"chip_elevation\", \"chip_border\", \"chip_border_width\" (selected), \"chip_unselected\", \"chip_unsel_icon\", \"chip_unsel_icon_size\", \"chip_unsel_elevation\", \"chip_unsel_border\", \"chip_unsel_border_width\" (unselected)";

fn chip_value(l: &ChipLook) -> Value {
    json!({ "backgroundColor": color_value(&l.color), "iconColor": color_value(&l.icon_color), "iconSize": l.icon_size, "elevation": l.elevation, "borderColor": color_value(&l.border_color),
        "borderWidth": l.border_width, "borderRadius": l.radius, "labelPadding": l.padding, "textStyle": look_value(&l.text) })
}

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

pub(crate) fn chip_keys(selected: bool) -> [&'static str; 6] {
    if selected { ["fill", "chip_icon", "chip_icon_size", "chip_elevation", "chip_border", "chip_border_width"] }
    else { ["chip_unselected", "chip_unsel_icon", "chip_unsel_icon_size", "chip_unsel_elevation", "chip_unsel_border", "chip_unsel_border_width"] }
}

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let icons: Vec<String> = p.spec.get("option_icons").map(|s| s.split('\n').map(str::to_string).collect()).unwrap_or_default();
    let opts: Vec<String> = p.options().iter().enumerate().map(|(i, o)| {
        let label = crate::core::bindings::dart_value(g.project, p, &format!("option_{i}")).unwrap_or_else(|| g.text(o));
        match icons.get(i).filter(|name| !name.is_empty()) { Some(name) => format!("{}({label}, {})", g.names.chip_data, icon(name)), None => format!("{}({label})", g.names.chip_data) }
    }).collect();
    let c = p.chips();
    let look = |l: &ChipLook, bg: String, selected: bool| {
        let [_, ki, ks, ke, kb, kw] = chip_keys(selected);
        let bound = |key: &str| crate::core::bindings::dart_value(g.project, p, key);
        let mut parts = vec![format!("backgroundColor: {bg}")];
        if let Some(v) = bound(ki).or_else(|| (l.icon_color != ColorRef::None).then(|| color(&l.icon_color))) { parts.push(format!("iconColor: {v}")); }
        if let Some(v) = bound(ks).or_else(|| l.icon_size.map(|s| format!("{s:.1}"))) { parts.push(format!("iconSize: {v}")); }
        parts.push(format!("elevation: {}", bound(ke).unwrap_or_else(|| format!("{:.1}", l.elevation))));
        if let Some(v) = bound(kb).or_else(|| (l.border_color != ColorRef::None).then(|| color(&l.border_color))) { parts.push(format!("borderColor: {v}")); }
        if let Some(v) = bound(kw).or_else(|| l.border_width.map(|w| format!("{w:.1}"))) { parts.push(format!("borderWidth: {v}")); }
        parts.push(format!("borderRadius: BorderRadius.circular({})", bound("radius").map(|v| format!("({v}).toDouble()")).unwrap_or_else(|| format!("{:.1}", l.radius))));
        if l.padding.iter().any(|v| *v != 0.0) { parts.push(format!("labelPadding: {}", edge(&l.padding))); }
        parts.push(format!("textStyle: {}", text_look_style(&l.text)));
        format!("{}({})", g.names.chip_style, parts.join(", "))
    };
    let condition = if c.disabled { crate::core::bindings::dart_value(g.project, p, "disabled") } else { None };
    let disabled_color = (c.disabled && (p.spec.get("disabled_color").is_some_and(|v| !v.is_empty()) || p.bindings.contains_key("disabled_color")))
        .then(|| g.bound_color(p, "disabled_color", &crate::editor::property::widget_specs::spec_color(p, "disabled_color", ColorRef::None)));
    let tint = |bg: String| match (&disabled_color, &condition) { (Some(d), Some(cond)) => format!("({cond}) ? {d} : {bg}"), (Some(d), None) => d.clone(), _ => bg };
    let selected = look(&c.selected, tint(g.bound_color(p, "fill", p.fill())), true);
    let unselected_color = if c.unselected.color == ColorRef::None { crate::export::codegen::theme_color("secondaryBackground") } else { g.bound_color(p, "chip_unselected", &c.unselected.color) };
    let unselected = look(&c.unselected, tint(unselected_color), false);
    let alignment = match c.alignment.as_str() { "Center" => "center", "End" => "end", "Space Between" => "spaceBetween", "Space Around" => "spaceAround", "Space Evenly" => "spaceEvenly", _ => "start" };
    let several: Vec<String> = p.spec.get("initial").map(|s| s.split('\n').filter(|s| !s.is_empty()).map(dart_str).collect()).unwrap_or_default();
    let initial = match crate::core::bindings::dart_value(g.project, p, "initial_option") {
        Some(v) if c.multiselect => v,
        Some(v) => format!("[{v}]"),
        None if c.multiselect && !several.is_empty() => format!("[{}]", several.join(", ")),
        None if c.initial_option.trim().is_empty() => "null".to_string(),
        None => format!("[{}]", dart_str(c.initial_option.trim())),
    };
    let chip_options = crate::core::bindings::dart_value(g.project, p, "options").map(|v| format!("{v}.map((label) => {}(label)).toList()", g.names.chip_data)).unwrap_or_else(|| format!("[{}]", opts.join(", ")));
    let call = Call::new(g.names.choice_chips).one_line().arg("options", chip_options);
    let call = if c.disabled && condition.is_none() {
        call.arg("onChanged", "null")
    } else {
        let (head, body) = options::on_changed(g, n);
        let head = match &condition { Some(cond) => format!("({cond}) ? null : {head}"), None => head };
        call.arg_callback("onChanged", head, body)
    };
    let row_spacing = if c.row_spacing.is_some() || p.bindings.contains_key("row_spacing") { g.number(p, "row_spacing", c.row_spacing.unwrap_or(p.spacing())) } else { g.number(p, "spacing", p.spacing()) };
    let call = call.arg("chipSpacing", format!("{:.1}", g.number(p, "spacing", p.spacing())))
        .arg("rowSpacing", format!("{row_spacing:.1}"))
        .arg("multiselect", c.multiselect.to_string())
        .arg("requireSelection", if c.multiselect { "false".to_string() } else { crate::core::bindings::dart_value(g.project, p, "require_selection").unwrap_or_else(|| c.require_selection.to_string()) })
        .arg("initiallySelected", initial)
        .arg("alignment", format!("WrapAlignment.{alignment}"))
        .arg("selectedChipStyle", selected)
        .arg("unselectedChipStyle", unselected);
    if p.spec.get("layout_type").is_some_and(|t| t == "Row") {
        Call::new("SingleChildScrollView").one_line().arg("scrollDirection", "Axis.horizontal").child_inline(call)
    } else {
        call
    }
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::ChoiceChips).unwrap();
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
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.chips().alignment.as_str(), n.props.chips().row_spacing, n.props.spec.get("option_icons").map(String::as_str)), ("Space Between", None, Some("today\n")));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            FullChoiceChips(options: [FullChipData('Day', Icons.today), FullChipData('Week')], onChanged: (val) async {{\nsafeSetState(() {{ _values['{id}'] = val; }});\n}}, chipSpacing: 4.0, rowSpacing: 4.0, multiselect: true, requireSelection: false, initiallySelected: null, alignment: WrapAlignment.spaceBetween, selectedChipStyle: FullChipStyle(backgroundColor: Color(0xFFFF5722), iconColor: context.appColors.info, iconSize: 16.0, elevation: 2.0, borderRadius: BorderRadius.circular(16.0), textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.info, fontWeight: FontWeight.w600)), unselectedChipStyle: FullChipStyle(backgroundColor: context.appColors.secondaryBackground, iconColor: context.appColors.secondaryText, iconSize: 16.0, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText))),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["alignment"], &view["props"]["optionIcons"], &view["props"]["rowSpacing"]), (&json!("spaceBetween"), &json!(["today", ""]), &json!(null)));
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "selectedChipStyle": { "shape": 1 } }) }).is_err());
    }

    #[test]
    fn unset_row_spacing_follows_the_chip_spacing_variable() {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "4"));
        let mut chips = Node::new(Kind::ChoiceChips);
        chips.props.chips_mut().row_spacing = None;
        chips.props.bindings.insert("spacing".into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
        p.pages[0].root.children.push(chips);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("chipSpacing: (value).toDouble(), rowSpacing: (value).toDouble(),"), "{code}");
    }
}

#[cfg(test)]
mod parity_tests {
    use crate::core::model::{ColorRef, Kind, Node, Project};

    fn page_code(n: Node) -> String {
        let mut p = Project::blank("Chips");
        p.pages[0].root.children = vec![n];
        crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text
    }

    #[test]
    fn a_new_choice_chips_has_the_originals_defaults() {
        let n = Node::new(Kind::ChoiceChips);
        let c = n.props.chips();
        assert_eq!((c.initial_option.as_str(), &c.selected.icon_color, c.selected.icon_size, &c.unselected.border_color, c.unselected.border_width), ("", &ColorRef::theme("Info"), Some(16.0), &ColorRef::None, None));
        let code = page_code(n);
        assert!(!code.contains("labelPadding") && code.contains("initiallySelected: null"), "{code}");
    }

    #[test]
    fn multiselect_writes_the_options_initially_selected() {
        let mut n = Node::new(Kind::ChoiceChips);
        n.props.chips_mut().multiselect = true;
        n.props.chips_mut().require_selection = true;
        n.props.spec.insert("initial".into(), "Option 2\nOption 3".into());
        let code = page_code(n);
        assert!(code.contains("multiselect: true, requireSelection: false, initiallySelected: ['Option 2', 'Option 3']"), "{code}");
    }

    #[test]
    fn a_row_scrolls_sideways() {
        let mut n = Node::new(Kind::ChoiceChips);
        n.props.spec.insert("layout_type".into(), "Row".into());
        n.props.chips_mut().disabled = true;
        crate::editor::property::widget_specs::set_spec_color(&mut n.props, "disabled_color", &ColorRef::theme("Alternate"));
        let code = page_code(n);
        assert!(code.contains("SingleChildScrollView(scrollDirection: Axis.horizontal, child: FullChoiceChips("), "{code}");
        assert!(code.contains("onChanged: null") && code.contains("backgroundColor: context.appColors.alternate"), "{code}");
    }
}
