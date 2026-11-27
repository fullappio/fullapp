use crate::export::codegen::Gen;
use crate::core::dart::Call;
use crate::core::model::{ColorRef, Kind, Node, WidgetProps};
use serde_json::json;
use super::{PropSpec, PropType, WidgetSpec, choice_from, choice_value, color_from, color_value, from, list_tile, toggle};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Checkbox,
    label: "Checkbox",
    new: new_checkbox_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A checkbox whose value the page keeps; its On Toggled On / Off actions run when it is ticked or unticked. Initial Value can come from a Boolean variable (binding \"checked\").",
    props: &PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("material", '\u{ef46}'),
    value: Some(super::WidgetValue { ty: crate::core::model::VarType::Boolean, initial: Some(super::checked_value), focus: false }),
    triggers: &[crate::core::model::Trigger::OnToggledOn, crate::core::model::Trigger::OnToggledOff],
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

fn new_checkbox_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.color_mut() = ColorRef::theme("Primary");
    *p.checked_mut() = true;
}

pub static LIST_TILE: WidgetSpec = WidgetSpec {
    kind: Kind::CheckboxListTile,
    label: "CheckboxListTile",
    new: new_checkbox_list_tile_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(tile_code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A list tile with a title, a subtitle and a checkbox whose value the page keeps; its On Toggled On / Off actions run when it is ticked or unticked.",
    props: &TILE_PROPS,
    rules: super::no_rules,
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e99b}'),
    value: Some(super::WidgetValue { ty: crate::core::model::VarType::Boolean, initial: Some(super::checked_value), focus: false }),
    triggers: &[crate::core::model::Trigger::OnToggledOn, crate::core::model::Trigger::OnToggledOff],
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[("title", "\"\""), ("subtitle", "\"\"")],
};

fn new_checkbox_list_tile_props(p: &mut crate::core::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::core::model::*;
    *p.text_mut() = "Title".into();
    *p.label_mut() = "Subtitle".into();
    p.width_mode = SizeMode::Fill;
    *p.checked_mut() = true;
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    *p.color_mut() = ColorRef::theme("Primary");
    p.list_tile_mut().content_padding = Some([12.0, 0.0, 12.0, 0.0]);
    p.list_tile_mut().radius = Some([8.0; 4]);
}

const DENSITIES: &[(&str, &str)] = &[("Standard", "standard"), ("Dense", "compact")];

const ACTIVE_COLOR: PropSpec = PropSpec { name: "activeColor", label: "Checked Color", ty: PropType::Color, optional: true, help: "the box's fill when checked", binding: Some("color"), fields: &["color"],
    get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("activeColor", v)?; Ok(()) }, ff: None, dart: None };

const BORDER_COLOR: PropSpec = PropSpec { name: "borderColor", label: "Check Border Color", ty: PropType::Color, optional: true, help: "the box's outline (Flutter's side); Unchecked Color on the list tile",
    binding: Some("check_border"), fields: &["form.check_border_color"],
    get: |p| color_value(&p.form().check_border_color), set: |p, v| { p.form_mut().check_border_color = color_from("borderColor", v)?; Ok(()) }, ff: None, dart: None };

const CHECK_COLOR: PropSpec = PropSpec { name: "checkColor", label: "Check Color", ty: PropType::Color, optional: true, help: "the tick's colour", binding: Some("check_color"), fields: &["form.check_color"],
    get: |p| color_value(&p.form().check_color), set: |p, v| { p.form_mut().check_color = color_from("checkColor", v)?; Ok(()) }, ff: None, dart: None };

const CIRCULAR_CHECK: PropSpec = PropSpec { name: "circularCheck", label: "Circular Check", ty: PropType::Bool, optional: false, help: "a round box (CircleBorder) instead of the radius", binding: None, fields: &["form.circular_check"],
    get: |p| json!(p.form().circular_check), set: |p, v| { p.form_mut().circular_check = from("circularCheck", v)?; Ok(()) }, ff: None, dart: None };

const VISUAL_DENSITY: PropSpec = PropSpec { name: "visualDensity", label: "Density", ty: PropType::Choice(&["standard", "compact"]), optional: false, help: "", binding: None, fields: &["form.density"],
    get: |p| choice_value(DENSITIES, &p.form().density), set: |p, v| { p.form_mut().density = choice_from("visualDensity", DENSITIES, v)?; Ok(()) }, ff: None, dart: None };

static PROPS: [PropSpec; 10] = [
    toggle::initial_value("Checkbox Initial Value").with_ff("checkbox.initialValueValue").with_dart("value"),
    ACTIVE_COLOR.with_ff("checkbox.activeColorValue"),
    BORDER_COLOR,
    CHECK_COLOR,
    PropSpec { name: "borderRadius", label: "Border Radius", ty: PropType::Number, optional: false,
        help: "the box's corners (Flutter's shape), unless circularCheck: every corner, or {\"topLeft\": …, \"topRight\": …, \"bottomLeft\": …, \"bottomRight\": …} for each one; a corner can come from a variable (bindings \"radius_tl\", \"radius_tr\", \"radius_bl\", \"radius_br\")",
        binding: Some("radius"), fields: &["form.check_radius", "spec.check_radii"],
        get: |p| list_tile::corners_value(&Some(check_corners(p))),
        set: |p, v| { set_check_corners(p, list_tile::set_corners("borderRadius", v)?.ok_or("\"borderRadius\" is a number or an object of corners")?); Ok(()) }, ff: None, dart: None },
    CIRCULAR_CHECK,
    VISUAL_DENSITY,
    toggle::disable_options("Checkbox Disable Options"),
    toggle::DISABLE_PREVIEW,
    toggle::DISABLED_CHECK_COLOR,
];

static TILE_PROPS: [PropSpec; 18] = [
    toggle::initial_value("Checkbox Initial Value").with_ff("checkboxListTile.initialValueValue"),
    list_tile::TITLE,
    list_tile::SUBTITLE,
    list_tile::TITLE_STYLE,
    list_tile::SUBTITLE_STYLE,
    list_tile::TILE_COLOR.with_ff("checkboxListTile.tileColorValue"),
    ACTIVE_COLOR.with_ff("checkboxListTile.activeColorValue"),
    PropSpec { label: "Unchecked Color", ..BORDER_COLOR },
    CHECK_COLOR,
    PropSpec { help: "a round box (checkboxShape: const CircleBorder()); off, Flutter's corners", ..CIRCULAR_CHECK },
    PropSpec { label: "Checkbox Density", ..VISUAL_DENSITY },
    list_tile::CONTENT_PADDING,
    list_tile::BORDER_RADIUS,
    list_tile::DENSE,
    list_tile::CONTROL_AFFINITY,
    toggle::disable_options("Checkbox Disable Options"),
    toggle::DISABLE_PREVIEW,
    toggle::DISABLED_CHECK_COLOR,
];

pub(crate) const DENSITY_LIST: [(&str, &str); 3] = [("Dense", "Dense"), ("Padded", "Standard"), ("Platform Default", "Platform")];

pub(crate) fn check_corners(p: &WidgetProps) -> [f32; 4] {
    p.spec.get("check_radii").and_then(|s| {
        let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        (v.len() == 4).then(|| [v[0], v[1], v[2], v[3]])
    }).unwrap_or([p.form().check_radius; 4])
}

pub(crate) fn set_check_corners(p: &mut WidgetProps, r: [f32; 4]) {
    p.form_mut().check_radius = r[0];
    if r.iter().all(|v| *v == r[0]) { p.spec.remove("check_radii"); } else { p.spec.insert("check_radii".into(), format!("{},{},{},{}", r[0], r[1], r[2], r[3])); }
}

pub(crate) fn density(f: &crate::core::model::FormExtras) -> &'static str {
    match f.density.as_str() { "Standard" => "VisualDensity.standard", "Platform" => "VisualDensity.adaptivePlatformDensity", _ => "VisualDensity.compact" }
}

pub(crate) fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    let (head, body) = toggle::on_changed(g, n);
    let active = g.bound_color(p, "color", p.color());
    let corners = check_corners(p);
    let k = crate::widget::RADIUS_KEYS;
    let radius = if corners.iter().any(|v| *v != corners[0]) || k.iter().any(|key| p.bindings.contains_key(*key)) {
        format!("BorderRadius.only(topLeft: Radius.circular({:.1}), topRight: Radius.circular({:.1}), bottomLeft: Radius.circular({:.1}), bottomRight: Radius.circular({:.1}))",
            g.number(p, k[0], corners[0]), g.number(p, k[1], corners[1]), g.number(p, k[2], corners[2]), g.number(p, k[3], corners[3]))
    } else {
        format!("BorderRadius.circular({:.1})", g.number(p, "radius", f.check_radius))
    };
    let shape = if f.circular_check { "const CircleBorder()".to_string() } else { format!("RoundedRectangleBorder(borderRadius: {radius})") };
    Call::new("Checkbox").one_line()
        .arg("value", toggle::value(g, n))
        .arg_callback("onChanged", head, body)
        .arg("activeColor", active.clone())
        .arg_if(f.disable_options && f.disabled_colors[0] != ColorRef::None, "fillColor", || toggle::disabled_fill(&f.disabled_colors[0], &active))
        .arg("checkColor", g.bound_color(p, "check_color", &f.check_color))
        .arg("side", format!("BorderSide(width: 2, color: {})", g.bound_color(p, "check_border", &f.check_border_color)))
        .arg("shape", shape)
        .arg("visualDensity", density(f))
        .arg("materialTapTargetSize", "MaterialTapTargetSize.shrinkWrap")
}

pub(crate) fn tile_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    list_tile::code(g, n, "CheckboxListTile", |c| {
        let active = g.bound_color(p, "color", p.color());
        c.arg("activeColor", active.clone())
            .arg("checkColor", g.bound_color(p, "check_color", &f.check_color))
            .arg("side", format!("BorderSide(width: 2, color: {})", g.bound_color(p, "check_border", &f.check_border_color)))
            .arg_if(f.circular_check, "checkboxShape", || "const CircleBorder()".to_string())
            .arg("visualDensity", density(f))
            .arg_if(f.disable_options && f.disabled_colors[0] != ColorRef::None, "fillColor", || toggle::disabled_fill(&f.disabled_colors[0], &active))
    })
}

#[cfg(test)]
mod tests {
    use crate::core::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schemas_tell_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Checkbox).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["initialValue"]["default"], json!(true));
        assert_eq!(props["initialValue"]["bindable"], json!("checked"));
        assert_eq!(props["borderColor"]["default"], json!("Alternate"));
        assert_eq!(props["borderRadius"]["bindable"], json!("radius"));
        assert_eq!(props["visualDensity"]["default"], json!("compact"));
        assert_eq!(props["disableOptions"]["bindable"], json!("disabled"));
        assert_eq!(props["disabledCheckColor"]["nullable"], json!(true));
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::CheckboxListTile).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::LIST_TILE.props.len());
        assert_eq!(props["title"]["default"], json!("Title"));
        assert_eq!(props["subtitle"]["bindable"], json!("label"));
        assert_eq!(props["titleStyle"]["default"]["themeStyle"], json!("Title Large"));
        assert_eq!(props["subtitleStyle"]["default"]["color"], json!("Secondary Text"));
        assert_eq!(props["borderRadius"]["default"], json!(8.0));
        assert_eq!(props["contentPadding"]["default"], json!([12.0, 0.0, 12.0, 0.0]));
        assert_eq!(props["controlAffinity"]["default"], json!("trailing"));
        assert!(props.get("checkboxRadius").is_none());
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Checkbox");
        let check = Node::new(Kind::Checkbox);
        let id = check.id;
        p.pages[0].root.children.push(check);
        let set = json!({ "initialValue": false, "activeColor": "#FF5722", "borderColor": "Secondary", "checkColor": "Primary Text", "borderRadius": 6,
            "visualDensity": "standard", "disableOptions": true, "disabledCheckColor": "Alternate" });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.checked(), n.props.form().density.as_str(), n.props.form().check_radius), (false, "Standard", 6.0));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("Checkbox(value: (_values['{id}'] as bool? ?? false), onChanged: (v) async {{\nsafeSetState(() {{ _values['{id}'] = v; }});\n}}, activeColor: Color(0xFFFF5722), fillColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? context.appColors.alternate : states.contains(WidgetState.selected) ? Color(0xFFFF5722) : null), checkColor: context.appColors.primaryText, side: BorderSide(width: 2, color: context.appColors.secondary), shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6.0)), visualDensity: VisualDensity.standard, materialTapTargetSize: MaterialTapTargetSize.shrinkWrap),");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["visualDensity"], json!("standard"));
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "visualDensity": "tight" }) }).is_err());
    }

    #[test]
    fn set_props_takes_flutter_names_on_the_tile() {
        let mut p = Project::blank("CheckboxListTile");
        let tile = Node::new(Kind::CheckboxListTile);
        let id = tile.id;
        p.pages[0].root.children.push(tile);
        let set = json!({ "title": "Accept", "subtitle": "", "titleStyle": { "fontSize": 18, "color": "Primary", "textAlign": "center", "overflow": "fade" }, "tileColor": null,
            "circularCheck": false, "borderRadius": { "topLeft": 4, "bottomRight": 4 }, "contentPadding": null, "dense": true, "controlAffinity": "leading" });
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.list_tile().radius, n.props.list_tile().leading, n.props.list_tile().title.style.as_str()), (Some([4.0, 0.0, 0.0, 4.0]), true, "Title Large"));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            Material(color: Colors.transparent, child:\n            CheckboxListTile(\n              value: (_values['{id}'] as bool? ?? true),\n              onChanged: (v) async {{\nsafeSetState(() {{ _values['{id}'] = v; }});\n}},\n              title: Text('Accept', style: context.appTextStyles.titleLarge.override(color: context.appColors.primary, fontSize: 18.0), textAlign: TextAlign.center, overflow: TextOverflow.fade),\n              activeColor: context.appColors.primary,\n              checkColor: context.appColors.info,\n              side: BorderSide(width: 2, color: context.appColors.alternate),\n              visualDensity: VisualDensity.compact,\n              dense: true,\n              controlAffinity: ListTileControlAffinity.leading,\n              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(0.0), bottomLeft: Radius.circular(0.0), bottomRight: Radius.circular(4.0))),\n            )),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["borderRadius"], json!({ "topLeft": 4.0, "topRight": 0.0, "bottomLeft": 0.0, "bottomRight": 4.0 }));
        assert_eq!(view["props"]["titleStyle"]["textAlign"], json!("center"));
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "titleStyle": { "size": 3 } }) }).is_err());
    }

    #[test]
    fn the_tile_writes_a_checkbox_shape_only_with_circular_check() {
        let mut p = Project::blank("CheckboxListTile");
        let plain = Node::new(Kind::CheckboxListTile);
        let mut circular = Node::new(Kind::CheckboxListTile);
        circular.props.form_mut().circular_check = true;
        let mut radius = Node::new(Kind::CheckboxListTile);
        radius.props.form_mut().check_radius = 9.0;
        let id = plain.id;
        p.pages[0].root.children = vec![plain, circular, radius];
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert_eq!(code.matches("checkboxShape: ").count(), 1, "{code}");
        assert!(code.contains("checkboxShape: const CircleBorder(),\n"), "{code}");
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::CheckboxListTile).unwrap();
        assert!(schema["props"].get("checkboxRadius").is_none());
        assert!(crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "checkboxRadius": 2 }) }).is_err());
    }

    fn bind(n: &mut Node, key: &str) {
        n.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
    }

    fn bug_project() -> Project {
        let mut p = Project::blank("Bugs");
        p.app_state.push(crate::core::model::Variable::new("value", crate::core::model::VarType::Double, "4"));
        p
    }

    #[test]
    fn each_corner_of_the_border_radius_is_kept_and_exported() {
        let mut p = bug_project();
        let check = Node::new(Kind::Checkbox);
        let id = check.id;
        let mut bound = Node::new(Kind::Checkbox);
        bind(&mut bound, "radius_tr");
        p.pages[0].root.children = vec![check, bound];
        crate::core::commands::apply(&mut p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id,
            props: json!({ "borderRadius": { "topLeft": 2, "topRight": 4, "bottomLeft": 6, "bottomRight": 8 } }) }).unwrap();
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["borderRadius"], json!({ "topLeft": 2.0, "topRight": 4.0, "bottomLeft": 6.0, "bottomRight": 8.0 }));
        assert_eq!(p.pages[0].root.find(id).unwrap().props.spec.get("check_radii").map(String::as_str), Some("2,4,6,8"));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(2.0), topRight: Radius.circular(4.0), bottomLeft: Radius.circular(6.0), bottomRight: Radius.circular(8.0))),"), "{code}");
        assert!(code.contains("shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular((appValue).toDouble()), bottomLeft: Radius.circular(4.0), bottomRight: Radius.circular(4.0))),"), "{code}");
    }

    #[test]
    fn the_tiles_all_corners_variable_is_exported() {
        let mut p = bug_project();
        for kind in [Kind::CheckboxListTile, Kind::SwitchListTile] {
            let mut tile = Node::new(kind);
            bind(&mut tile, "radius");
            p.pages[0].root.children.push(tile);
        }
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert_eq!(code.matches("shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular((appValue).toDouble())),").count(), 2, "{code}");
    }

    #[test]
    fn the_three_densities_are_written() {
        for (kept, dart) in [("Dense", "VisualDensity.compact"), ("Standard", "VisualDensity.standard"), ("Platform", "VisualDensity.adaptivePlatformDensity")] {
            let mut p = Project::blank("Density");
            let mut check = Node::new(Kind::Checkbox);
            check.props.form_mut().density = kept.into();
            p.pages[0].root.children.push(check);
            let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
            assert!(code.contains(&format!("visualDensity: {dart}")), "{code}");
        }
    }
}
