//! Switch and SwitchListTile in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): their value, onChanged
//! and Disable Options are crate::widgets::toggle's, the tile around the SwitchListTile's switch
//! crate::widgets::list_tile's. Platform Type (Adaptive or Android) stays drawn by right.rs, in its own section
//! before theirs, which Slider shares.

use super::panel::{Cell, Editor, Row, Section};
use crate::form_kit as kit;
use super::toggle::{disabled_color, DISABLED_ACTIVE_TRACK_COLOR, DISABLED_INACTIVE_THUMB_COLOR, DISABLED_INACTIVE_TRACK_COLOR};
use super::{color_from, color_value, list_tile, toggle, PropSpec, PropType, WidgetSpec};
use crate::codegen::{color, Gen};
use crate::dart::Call;
use crate::model::{ColorRef, FormExtras, Kind, Node, VarType};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::Switch,
    label: "Switch",
    new: new_switch_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A switch whose value the page keeps; its On Toggled On / Off actions run when it is turned on or off. Initial Value can come from a Boolean variable (binding \"checked\").",
    props: &PROPS,
    rules: super::no_rules,
    panel: &PANEL,
    sections: &SECTIONS,
    build: Some(build),
    icon: super::WidgetIcon::new("material", '\u{f44f}'),
    value: Some(super::WidgetValue { ty: crate::model::VarType::Boolean, initial: Some(super::checked_value), focus: false }),
    triggers: &[crate::model::Trigger::OnToggledOn, crate::model::Trigger::OnToggledOff],
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_switch_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    *p.color_mut() = ColorRef::theme("Primary");
    *p.checked_mut() = true;
}

pub static LIST_TILE: WidgetSpec = WidgetSpec {
    kind: Kind::SwitchListTile,
    label: "SwitchListTile",
    new: new_switch_list_tile_props,
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(tile_code(g, n)),
    rows: &[],
    title: None,
    packages: &[],
    stored: &[],
    description: "A list tile with a title, a subtitle and a switch whose value the page keeps; its On Toggled On / Off actions run when it is turned on or off.",
    props: &TILE_PROPS,
    rules: super::no_rules,
    panel: &TILE_PANEL,
    sections: &list_tile::SECTIONS,
    build: Some(tile_build),
    icon: super::WidgetIcon::new("flutterflow-icons", '\u{e99a}'),
    value: Some(super::WidgetValue { ty: crate::model::VarType::Boolean, initial: Some(super::checked_value), focus: false }),
    triggers: &[crate::model::Trigger::OnToggledOn, crate::model::Trigger::OnToggledOff],
    advanced: &[],
    bound_switches: &[],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
};

fn new_switch_list_tile_props(p: &mut crate::model::WidgetProps) {
    #[allow(unused_imports)]
    use crate::model::*;
    *p.text_mut() = "Title".into();
    *p.label_mut() = "Subtitle".into();
    p.width_mode = SizeMode::Fill;
    // Initial value ticked on both captures.
    *p.checked_mut() = true;
    // Tile Color: Secondary Background on both captures.
    *p.fill_mut() = ColorRef::theme("Secondary Background");
    // round13/swlt: Active Thumb Color Alternate, Track Color Primary, the inactive colours Unset, Content Padding and
    // Border Radius empty.
    *p.color_mut() = ColorRef::theme("Alternate");
    p.form_mut().inactive_thumb_color = ColorRef::None;
    p.form_mut().inactive_track_color = ColorRef::None;
}

const ACTIVE_TRACK_COLOR: PropSpec = PropSpec { name: "activeTrackColor", label: "Active Track Color", ty: PropType::Color, optional: true, help: "the track while on", binding: Some("active_track"),
    fields: &["form.active_track_color"], get: |p| color_value(&p.form().active_track_color), set: |p, v| { p.form_mut().active_track_color = color_from("activeTrackColor", v)?; Ok(()) }, ff: None, dart: None };
const INACTIVE_TRACK_COLOR: PropSpec = PropSpec { name: "inactiveTrackColor", label: "Inactive Track Color", ty: PropType::Color, optional: true, help: "the track while off", binding: Some("inactive_track"),
    fields: &["form.inactive_track_color"], get: |p| color_value(&p.form().inactive_track_color), set: |p, v| { p.form_mut().inactive_track_color = color_from("inactiveTrackColor", v)?; Ok(()) }, ff: None, dart: None };
const INACTIVE_THUMB_COLOR: PropSpec = PropSpec { name: "inactiveThumbColor", label: "Inactive Thumb Color", ty: PropType::Color, optional: true, help: "the thumb while off", binding: Some("inactive_thumb"),
    fields: &["form.inactive_thumb_color"], get: |p| color_value(&p.form().inactive_thumb_color), set: |p, v| { p.form_mut().inactive_thumb_color = color_from("inactiveThumbColor", v)?; Ok(()) }, ff: None, dart: None };

static PROPS: [PropSpec; 12] = [
    toggle::initial_value("Switch Initial Value").with_ff("switchWidget.initialValueValue").with_dart("value"),
    // Not `color`: the stored `color` is this widget's active colour.
    PropSpec { name: "activeColor", label: "Active Color", ty: PropType::Color, optional: true, help: "the thumb while on", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("activeColor", v)?; Ok(()) }, ff: Some("switchWidget.activeColorValue"), dart: None },
    ACTIVE_TRACK_COLOR.with_ff("switchWidget.activeTrackColorValue"),
    INACTIVE_TRACK_COLOR.with_ff("switchWidget.inactiveTrackColorValue"),
    INACTIVE_THUMB_COLOR.with_ff("switchWidget.inactiveThumbColorValue"),
    toggle::PLATFORM_TYPE,
    toggle::disable_options("Switch Disable Options"),
    toggle::DISABLE_PREVIEW,
    disabled_color!("disabledActiveColor", "Disabled Active Color", "with disableOptions: the thumb while on", 0),
    DISABLED_ACTIVE_TRACK_COLOR,
    DISABLED_INACTIVE_TRACK_COLOR,
    DISABLED_INACTIVE_THUMB_COLOR,
];

static TILE_PROPS: [PropSpec; 21] = [
    toggle::initial_value("Switch Initial Value").with_ff("switchListTile.initialValueValue"),
    list_tile::TITLE,
    list_tile::SUBTITLE,
    list_tile::TITLE_STYLE,
    list_tile::SUBTITLE_STYLE,
    list_tile::TILE_COLOR.with_ff("switchListTile.tileColorValue"),
    // Not `color`: the stored `color` is this widget's active thumb colour.
    PropSpec { name: "activeThumbColor", label: "Active Thumb Color", ty: PropType::Color, optional: true, help: "the thumb while on", binding: Some("color"), fields: &["color"],
        get: |p| color_value(p.color()), set: |p, v| { *p.color_mut() = color_from("activeThumbColor", v)?; Ok(()) }, ff: Some("switchListTile.activeColorValue"), dart: None },
    PropSpec { label: "Track Color", ..ACTIVE_TRACK_COLOR },
    PropSpec { help: "the thumb while off; null for the theme's", ..INACTIVE_THUMB_COLOR },
    PropSpec { help: "the track while off; null for the theme's", ..INACTIVE_TRACK_COLOR },
    list_tile::CONTENT_PADDING,
    list_tile::BORDER_RADIUS,
    list_tile::DENSE,
    list_tile::CONTROL_AFFINITY,
    toggle::PLATFORM_TYPE,
    toggle::disable_options("Switch Disable Options"),
    toggle::DISABLE_PREVIEW,
    disabled_color!("disabledActiveThumbColor", "Disabled Active Thumb Color", "with disableOptions: the thumb while on", 0),
    DISABLED_ACTIVE_TRACK_COLOR,
    DISABLED_INACTIVE_THUMB_COLOR,
    DISABLED_INACTIVE_TRACK_COLOR,
];

/// right/switch (right/strips/switch): Switch Initial Value ⚙, then Active Color, Active / Inactive Track Color and
/// Inactive Thumb Color ⚙ each on a row of its own, then Switch Disable Options.
static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(panel))];
static SECTIONS: [Section; 1] = [Section::Always(&[Row::Editor(Editor::Custom(|ui, ctx| toggle::disable_section(ui, ctx, toggle::SWITCH_DISABLE)))])];

/// Switch Properties at the original's pixel (73-switch/03): Switch Initial Value ⚙ over its check, then Active
/// Color ⚙, Active Track Color ⚙, Inactive Track Color ⚙, Inactive Thumb Color ⚙, a row each.
fn panel(ui: &mut egui::Ui, ctx: &mut super::panel::PanelCtx) {
    let first = kit::FIRST + 29.0 + 34.0;
    kit::body(ui, first + 3.0 * kit::PITCH + kit::UNDER + kit::FIELD + 10.0, |ui, x, _w, top| {
        toggle::initial_rows(ui, ctx, x, top + kit::FIRST, "Switch Initial Value");
        for (i, (name, prop, key)) in [("Active Color", "activeColor", "color"), ("Active Track Color", "activeTrackColor", "active_track"),
            ("Inactive Track Color", "inactiveTrackColor", "inactive_track"), ("Inactive Thumb Color", "inactiveThumbColor", "inactive_thumb")].into_iter().enumerate() {
            toggle::color_row(ui, ctx, x, top + first + i as f32 * kit::PITCH, name, prop, key);
        }
    });
}

/// round13/swlt (right/strips/switchlisttile): Switch Initial Value ⚙, Tile Color ⚙, Active Thumb Color ⚙ | Track
/// Color ⚙, Inactive Thumb Color ⚙ | Inactive Track Color ⚙, Content Padding, the corners, Dense, Leading, then Switch
/// Disable Options; Title and Subtitle follow as their own sections.
static TILE_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(|ui, ctx| toggle::tile_panel(ui, ctx, "Switch Initial Value", &[(0, 0, "Active Thumb Color", "activeThumbColor", "color"), (0, 1, "Track Color", "activeTrackColor", "active_track"), (1, 0, "Inactive Thumb Color", "inactiveThumbColor", "inactive_thumb"), (1, 1, "Inactive Track Color", "inactiveTrackColor", "inactive_track")], false, false, toggle::SWITCH_TILE_DISABLE)))];

/// A switch's thumb and track colours through WidgetStateProperty when a disabled colour is set (round13/switch,
/// swlt): disabled states take the "Disabled …" colours, the others the usual ones (`active` is the thumb's, with its
/// variable).
fn state_colors(f: &FormExtras, active: &str) -> Option<(String, String)> {
    if !f.disable_options || f.disabled_colors.iter().all(|c| *c == ColorRef::None) { return None; }
    let opt = |c: &ColorRef| if *c == ColorRef::None { "null".to_string() } else { color(c) };
    let [d_thumb, d_track, d_itrack, d_ithumb] = &f.disabled_colors;
    Some((
        format!("WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? (states.contains(WidgetState.selected) ? {} : {}) : (states.contains(WidgetState.selected) ? {active} : {}))",
            opt(d_thumb), opt(d_ithumb), opt(&f.inactive_thumb_color)),
        format!("WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? (states.contains(WidgetState.selected) ? {} : {}) : (states.contains(WidgetState.selected) ? {} : {}))",
            opt(d_track), opt(d_itrack), opt(&f.active_track_color), opt(&f.inactive_track_color)),
    ))
}

/// The Switch on one line (right/switch, round13/switch, round13/platform): Switch.adaptive unless Android, its value,
/// onChanged, then its four colours or, with a disabled colour, thumbColor and trackColor.
pub fn code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    let (head, body) = toggle::on_changed(g, n);
    let active = g.bound_color(p, "color", p.color());
    let c = Call::new(if f.platform_android { "Switch" } else { "Switch.adaptive" }).one_line()
        .arg("value", toggle::value(g, n))
        .arg_callback("onChanged", head, body);
    match state_colors(f, &active) {
        Some((thumb, track)) => c.arg("thumbColor", thumb).arg("trackColor", track),
        // `activeColor` (deprecated) was the thumb's colour while on, except on iOS and macOS, where Switch.adaptive
        // gave it to the track, which `activeTrackColor` sets anyway: the same switch on every platform.
        None => c.arg("activeThumbColor", if f.platform_android { active } else { format!("Theme.of(context).platform == TargetPlatform.iOS || Theme.of(context).platform == TargetPlatform.macOS ? null : {active}") })
            .arg("activeTrackColor", g.bound_color(p, "active_track", &f.active_track_color))
            .arg("inactiveTrackColor", g.bound_color(p, "inactive_track", &f.inactive_track_color))
            .arg("inactiveThumbColor", g.bound_color(p, "inactive_thumb", &f.inactive_thumb_color)),
    }
}

/// The SwitchListTile (round13/swlt) in its tile: thumbColor and trackColor on one line with a disabled colour, as
/// the export has always written them, or the active thumb and track colours and the inactive ones when set.
pub fn tile_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let f = p.form();
    list_tile::code(g, n, if f.platform_android { "SwitchListTile" } else { "SwitchListTile.adaptive" }, |c| {
        let active = g.bound_color(p, "color", p.color());
        match state_colors(f, &active) {
            Some((thumb, track)) => c.arg_block(vec![(Some(0), format!("thumbColor: {thumb}, trackColor: {track},"))]),
            None => c.arg("activeThumbColor", active)
                .arg("activeTrackColor", g.bound_color(p, "active_track", &f.active_track_color))
                .arg_if(f.inactive_thumb_color != ColorRef::None || p.bindings.contains_key("inactive_thumb"), "inactiveThumbColor", || g.bound_color(p, "inactive_thumb", &f.inactive_thumb_color))
                .arg_if(f.inactive_track_color != ColorRef::None || p.bindings.contains_key("inactive_track"), "inactiveTrackColor", || g.bound_color(p, "inactive_track", &f.inactive_track_color)),
        }
    })
}

/// `code()` lowered (conception § 3.5, step 6): the Switch's box (`Switch._getSwitchSize`, Material 3: 60 × 48 on
/// a phone, 60 × 40 shrink-wrapped), drawn by `paint`.
pub fn build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::forms as f;
    let d = f::Dart::parse(&code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let padded = d.get("materialTapTargetSize") != Some("MaterialTapTargetSize.shrinkWrap") && f::tap_target_padded(cx);
    f::painted_leaf(cx, n, f::switch_size(padded), 0, "Switch")
}

/// The SwitchListTile: its ListTile with the Switch the tile makes (switch_list_tile.dart: shrink-wrapped, 60 × 40).
pub fn tile_build(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    use crate::layout::forms as f;
    let d = f::Dart::parse(&tile_code(&Gen::new(cx.project), n).flat()).unwrap_or_default();
    let name = if d.name == "Material" { d.child().map(|c| c.name).unwrap_or_default() } else { d.name.clone() };
    let control = f::painted_leaf(cx, n, f::switch_size(false), 0, "Switch");
    list_tile::tile_build(cx, n, &d, &name, Some(control))
}

/// A Switch (or a SwitchListTile's Switch, part 0) in its rectangle (moved from render.rs): the 52 × 32 track
/// centred in its box.
pub fn paint(r: &crate::render::Renderer, n: &Node, part: u8, rect: egui::Rect) {
    let p = &n.props;
    if part != 0 {
        return list_tile::paint(r, n, part, rect);
    }
    let s = r.s;
    let on = r.rt(n.id).and_then(|v| v.on).unwrap_or(p.checked());
    let track = egui::Rect::from_center_size(rect.center(), egui::vec2(52.0 * s, 32.0 * s).min(rect.size()));
    let f = p.form();
    let disabled = r.preview_disabled(p, 1);
    // Switch.adaptive on the original's canvas (macOS) leaves the thumb to Cupertino's white while on, the track in
    // Active Track Color (73-switch/01-ajout); a SwitchListTile's thumb is its Active Thumb Color.
    if on && n.kind == Kind::Switch && !f.platform_android && disabled.is_none() && state_colors(f, "").is_none() {
        let mut plain = f.clone();
        plain.active_track_color = ColorRef::None;
        let track_color = if f.active_track_color == ColorRef::None { r.color(p.color()) } else { r.color(&f.active_track_color) };
        return r.draw_switch_with(track, on, track_color, Some(&plain));
    }
    r.draw_switch_with(track, on, disabled.unwrap_or_else(|| r.color(p.color())), Some(f));
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schemas_tell_every_prop() {
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::Switch).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::SPEC.props.len());
        assert_eq!(props["activeColor"]["default"], json!("Primary"));
        assert_eq!(props["inactiveThumbColor"]["bindable"], json!("inactive_thumb"));
        assert_eq!(props["platformType"]["default"], json!("adaptive"));
        assert_eq!(props["disabledInactiveThumbColor"]["default"], serde_json::Value::Null);
        let schema = crate::widgets::schema(&crate::codegen::Names::STANDARD, Kind::SwitchListTile).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), super::LIST_TILE.props.len());
        assert_eq!(props["activeThumbColor"]["default"], json!("Alternate"));
        assert_eq!(props["inactiveTrackColor"]["default"], serde_json::Value::Null);
        assert_eq!(props["borderRadius"]["default"], serde_json::Value::Null);
        assert_eq!(props["tileColor"]["bindable"], json!("fill"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Switch");
        let switch = Node::new(Kind::Switch);
        let id = switch.id;
        p.pages[0].root.children.push(switch);
        let set = json!({ "initialValue": false, "activeColor": "Secondary", "inactiveThumbColor": "#112233", "platformType": "android", "disableOptions": true,
            "disabledInactiveTrackColor": "Alternate" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.form().platform_android, n.props.form().disabled_colors[2].clone()), (true, crate::model::ColorRef::theme("Alternate")));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("Switch(value: (_values['{id}'] as bool? ?? false), onChanged: (v) async {{\nsafeSetState(() {{ _values['{id}'] = v; }});\n}}, thumbColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? (states.contains(WidgetState.selected) ? null : null) : (states.contains(WidgetState.selected) ? context.appColors.secondary : Color(0xFF112233))), trackColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? (states.contains(WidgetState.selected) ? null : context.appColors.alternate) : (states.contains(WidgetState.selected) ? context.appColors.primary : context.appColors.alternate))),");
        assert!(code.contains(&expected), "{code}");
        assert!(crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: json!({ "platformType": "ios" }) }).is_err());
    }

    #[test]
    fn set_props_takes_flutter_names_on_the_tile() {
        let mut p = Project::blank("SwitchListTile");
        let tile = Node::new(Kind::SwitchListTile);
        let id = tile.id;
        p.pages[0].root.children.push(tile);
        let set = json!({ "title": "Wi-Fi", "subtitle": "Connected", "subtitleStyle": { "italic": true, "themeStyle": "Body Small" }, "activeThumbColor": "Primary",
            "inactiveTrackColor": "Alternate", "borderRadius": 12, "contentPadding": [16, 0, 16, 0], "platformType": "android" });
        crate::commands::apply(&mut p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props: set }).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.list_tile().radius, n.props.list_tile().content_padding), (Some([12.0; 4]), Some([16.0, 0.0, 16.0, 0.0])));
        let code = crate::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = format!("            Material(color: Colors.transparent, child:\n            SwitchListTile(\n              value: (_values['{id}'] as bool? ?? true),\n              onChanged: (v) async {{\nsafeSetState(() {{ _values['{id}'] = v; }});\n}},\n              title: Text('Wi-Fi', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),\n              subtitle: Text('Connected', style: context.appTextStyles.bodySmall.override(color: context.appColors.secondaryText, fontStyle: FontStyle.italic)),\n              tileColor: context.appColors.secondaryBackground,\n              activeThumbColor: context.appColors.primary,\n              activeTrackColor: context.appColors.primary,\n              inactiveTrackColor: context.appColors.alternate,\n              dense: false,\n              controlAffinity: ListTileControlAffinity.trailing,\n              contentPadding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),\n              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(12.0), topRight: Radius.circular(12.0), bottomLeft: Radius.circular(12.0), bottomRight: Radius.circular(12.0))),\n            )),\n");
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai_builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!(view["props"]["borderRadius"], json!(12.0));
    }
}
