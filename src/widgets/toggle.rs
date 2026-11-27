//! What the form widgets holding a bool share in the widget registry (PLAN_MIGRATION.md, phase 4, family 3):
//! Checkbox, Switch and their list tiles (crate::widgets::checkbox, switch, list_tile). Their value is Initial Value,
//! or its variable, kept in the page's `_values`; onChanged keeps the new value there, then runs the On Toggled On /
//! Off actions; "… Disable Options" makes onChanged null while its condition (bound to "disabled") holds, and gives
//! the disabled colours.

use super::panel::PanelCtx;
use super::{color_from, color_value, from, PropSpec, PropType};
use crate::app::{MUTED, TEXT};
use crate::codegen::Gen;
use crate::model::{ColorRef, Node, WidgetProps, Trigger, VarType};
use crate::right::{color_chip, switch_line};
use egui::{RichText, Ui};
use serde_json::{json, Value};

fn get_checked(p: &WidgetProps) -> Value {
    json!(p.checked())
}

fn set_checked(p: &mut WidgetProps, v: Value) -> Result<(), String> {
    *p.checked_mut() = from("initialValue", v)?;
    Ok(())
}

/// "Checkbox / Switch Initial Value ⚙". Not Flutter's `value`: the stored `value` is another field (a number).
pub(super) const fn initial_value(label: &'static str) -> PropSpec {
    PropSpec { name: "initialValue", label, ty: PropType::Bool, optional: false,
        help: "Flutter's value: on or off at the start (and in the editor) when it has no variable; the page then keeps the person's choice",
        binding: Some("checked"), fields: &["checked"], get: get_checked, set: set_checked, ff: None, dart: None }
}

/// "… Disable Options": the switch only turns the options on; the widget is disabled while their condition holds.
pub(super) const fn disable_options(label: &'static str) -> PropSpec {
    PropSpec { name: "disableOptions", label, ty: PropType::Bool, optional: false,
        help: "the widget is disabled (onChanged null, its disabled colours) while the condition bound to \"disabled\" holds",
        binding: Some("disabled"), fields: &["form.disable_options"],
        get: |p| json!(p.form().disable_options), set: |p, v| { p.form_mut().disable_options = from("disableOptions", v)?; Ok(()) }, ff: None, dart: None }
}

pub(super) const DISABLE_PREVIEW: PropSpec = PropSpec { name: "disablePreview", label: "Preview in UI Builder", ty: PropType::Bool, optional: false,
    help: "the canvas shows the widget disabled (not exported)", binding: None, fields: &["form.disable_preview"],
    get: |p| json!(p.form().disable_preview), set: |p, v| { p.form_mut().disable_preview = from("disablePreview", v)?; Ok(()) }, ff: None, dart: None };

/// A disabled colour: slot `$slot` of `form.disabled_colors`, with Disable Options (no ⚙).
macro_rules! disabled_color {
    ($name:literal, $label:literal, $help:literal, $slot:literal) => {
        PropSpec { name: $name, label: $label, ty: PropType::Color, optional: true, help: $help, binding: None, fields: &["form.disabled_colors"],
            get: |p| color_value(&p.form().disabled_colors[$slot]), set: |p, v| { p.form_mut().disabled_colors[$slot] = color_from($name, v)?; Ok(()) }, ff: None, dart: None }
    };
}
pub(super) use disabled_color;

/// The Checkbox's disabled colour (the box's fill while disabled), its list tile's too.
pub(super) const DISABLED_CHECK_COLOR: PropSpec = disabled_color!("disabledCheckColor", "Disabled Check Color", "with disableOptions: the box's fill while disabled", 0);

/// The four disabled colours of a Switch and of its list tile (Flutter's thumbColor / trackColor while disabled).
pub(super) const DISABLED_ACTIVE_TRACK_COLOR: PropSpec = disabled_color!("disabledActiveTrackColor", "Disabled Active Track Color", "with disableOptions: the track while on", 1);
pub(super) const DISABLED_INACTIVE_TRACK_COLOR: PropSpec = disabled_color!("disabledInactiveTrackColor", "Disabled Inactive Track Color", "with disableOptions: the track while off", 2);
pub(super) const DISABLED_INACTIVE_THUMB_COLOR: PropSpec = disabled_color!("disabledInactiveThumbColor", "Disabled Inactive Thumb Color", "with disableOptions: the thumb while off", 3);

/// "Platform Type" of a Switch and its list tile: Adaptive (Switch.adaptive) or Android (Material).
pub(super) const PLATFORM_TYPE: PropSpec = PropSpec { name: "platformType", label: "Platform Type", ty: PropType::Choice(&["adaptive", "android"]), optional: false,
    help: "adaptive: the platform's own switch (.adaptive); android: Material's everywhere", binding: None, fields: &["form.platform_android"],
    get: |p| json!(if p.form().platform_android { "android" } else { "adaptive" }),
    set: |p, v| {
        let s: String = from("platformType", v)?;
        p.form_mut().platform_android = match s.as_str() { "android" | "Android" => true, "adaptive" | "Adaptive" => false, _ => return Err("\"platformType\" is one of adaptive, android".into()) };
        Ok(())
    }, ff: None, dart: None };

/// "… Initial Value ⚙" with the original's square check (right/strips/checkbox, switch, switchlisttile).
pub(super) fn initial_value_row(ui: &mut Ui, ctx: &mut PanelCtx, label: &str) {
    let checked = ctx.props.checked_mut();
    crate::bindings::row_keyed(ui, label, ctx.id, "checked", VarType::Boolean, ctx.bindings, ctx.choices, |ui| { crate::right::square_check(ui, checked, label, TEXT); });
}

/// "… Disable Options" of a Switch, a Checkbox or their list tiles: the title, its tooltip (the original's text) and
/// the disabled colours with the slot of FormExtras.disabled_colors each edits.
pub(super) type DisableSpec = (&'static str, &'static str, &'static [(&'static str, usize)]);
pub(super) const SWITCH_DISABLE: DisableSpec = ("Switch Disable Options", "Turn on to set the disabled condition below. When true, the switch will not be clickable.",
    &[("Disabled Active Color", 0), ("Disabled Active Track Color", 1), ("Disabled Inactive Track Color", 2), ("Disabled Inactive Thumb Color", 3)]);
pub(super) const SWITCH_TILE_DISABLE: DisableSpec = ("Switch Disable Options", "Turn on to set the disabled condition below. When true, the switch will not be clickable.",
    &[("Disabled Active Thumb Color", 0), ("Disabled Active Track Color", 1), ("Disabled Inactive Thumb Color", 3), ("Disabled Inactive Track Color", 2)]);
pub(super) const CHECK_DISABLE: DisableSpec = ("Checkbox Disable Options", "Turn on to set the disabled condition below. When true, the checkbox will not be clickable.",
    &[("Disabled Check Color", 0)]);

/// round13/switch, checkbox, checkboxlisttile, swlt: a bold switch row; on, the condition box (red "Unset" until a
/// Boolean is bound), "Preview in UI Builder" and the disabled colours.
pub(super) fn disable_block(ui: &mut Ui, ctx: &mut PanelCtx, spec: DisableSpec) {
    let (id, theme) = (ctx.id, ctx.theme);
    let f = ctx.props.form_mut();
    let (title, tip, colors) = spec;
    ui.separator();
    switch_line(ui, title, true, &mut f.disable_options).on_hover_text(tip);
    if !f.disable_options { return; }
    crate::bindings::condition_box(ui, id, "disabled", ctx.bindings, ctx.choices);
    ui.checkbox(&mut f.disable_preview, RichText::new("Preview in UI Builder").color(MUTED).size(12.5));
    for (label, slot) in colors {
        ui.columns(2, |cols| {
            cols[0].label(RichText::new(*label).color(MUTED).size(12.5));
            color_chip(&mut cols[0], ("disabled-color", id, *slot), &mut f.disabled_colors[*slot], theme, ColorRef::None);
        });
    }
}

/// The widget's value: Initial Value's variable, or the one the page keeps in `_values`.
pub(super) fn value(g: &Gen, n: &Node) -> String {
    crate::bindings::dart_value(g.project, &n.props, "checked").unwrap_or_else(|| format!("(_values['{}'] as bool? ?? {})", n.id, n.props.checked()))
}

/// onChanged as `Arg::Callback`: its head (null first while Disable Options' condition holds) and its body, which
/// keeps the new value in `_values` then runs the On Changed / On Selected actions and the On Toggled On / Off ones
/// under their test, at the margin (`Gen::callback_body`, on a generator of its own as before).
pub(super) fn on_changed(g: &Gen, n: &Node) -> (String, Vec<String>) {
    let p = &n.props;
    let head = "(v) async {";
    let condition = if p.form().disable_options { crate::bindings::dart_value(g.project, p, "disabled") } else { None };
    let head = match condition {
        Some(condition) => format!("({condition}) ? null : {head}"),
        None => head.to_string(),
    };
    let body = g.callback_body(n, &[Trigger::OnChanged, Trigger::OnSelected, Trigger::OnToggledOn, Trigger::OnToggledOff], "v");
    (head, body.lines().map(String::from).collect())
}

/// A Checkbox's fill through WidgetStateProperty while Disable Options has its colour (round13/checkbox): the
/// disabled colour, the active colour when checked.
pub(super) fn disabled_fill(disabled: &ColorRef, active: &str) -> String {
    format!("WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? {} : states.contains(WidgetState.selected) ? {active} : null)", crate::codegen::color(disabled))
}

// ---- The panels at the original's pixel (crate::form_kit): 71-checkbox, 72-checkboxlisttile, 73-switch, 74-switchlisttile.

use crate::form_kit as kit;

/// A colour prop of the widget (by its name in the spec) as a chip in `r`, its ⚙ on `key` already drawn.
pub(super) fn prop_color(ui: &mut Ui, r: egui::Rect, ctx: &mut PanelCtx, prop: &str, key: &str) {
    if kit::bound(ui, r, ctx.id, key, ctx.bindings) { return; }
    let mut c = super::color_from(prop, super::panel::get(ctx.kind, ctx.props, prop)).unwrap_or(ColorRef::None);
    let before = c.clone();
    kit::color(ui, r, ("form-prop-color", ctx.id, prop.to_string()), &mut c, ctx.theme, ColorRef::None, false);
    if c != before { super::panel::set_if_changed(ctx.kind, ctx.props, prop, super::color_value(&c)); }
}

/// A labelled colour row (« Checked Color ⚙ » over its chip) at `x`, its label's ink `ink`.
pub(super) fn color_row(ui: &mut Ui, ctx: &mut PanelCtx, x: f32, ink: f32, name: &str, prop: &str, key: &'static str) {
    kit::labelled(ui, x, ink, name, Some((ctx.id, key, VarType::Color)), ctx.bindings, ctx.choices);
    prop_color(ui, kit::field(x, ink, kit::HALF), ctx, prop, key);
}

/// « … Initial Value ⚙ » over its square check (71-checkbox/03: the check's text 29 under the label).
pub(super) fn initial_rows(ui: &mut Ui, ctx: &mut PanelCtx, x: f32, ink: f32, label: &str) {
    kit::labelled(ui, x, ink, label, Some((ctx.id, "checked", VarType::Boolean)), ctx.bindings, ctx.choices);
    let r = egui::Rect::from_min_size(egui::pos2(x, ink + 22.0), egui::vec2(kit::HALF * 2.0, 24.0));
    if kit::bound(ui, r, ctx.id, "checked", ctx.bindings) { return; }
    let mut on = ctx.props.checked();
    if kit::check(ui, x, ink + 29.0, (ctx.id, "initial"), label, &mut on) { *ctx.props.checked_mut() = on; }
}

/// The ⚙ keys of the disabled colours (slots of `form.disabled_colors`).
const DISABLED_KEYS: [&str; 4] = ["disabled_color_0", "disabled_color_1", "disabled_color_2", "disabled_color_3"];

/// « … Disable Options » as a head of its own with its switch (71-checkbox/04, 06; 73-switch/05): on, the condition
/// (« Unset » in red until a Boolean is set), Preview in UI Builder, the disabled colours 65 apart.
pub(super) fn disable_section(ui: &mut Ui, ctx: &mut PanelCtx, spec: DisableSpec) {
    let on = ctx.props.form().disable_options;
    let (title, tip, colors) = spec;
    let saved = ui.spacing().item_spacing.y;
    let h = 22.0 + if on { 119.0 + (colors.len() as f32 - 1.0) * 65.0 + kit::UNDER + kit::FIELD + 9.0 } else { 29.0 };
    kit::body(ui, h, |ui, x, w, top| {
        let id = ctx.id;
        let ink = top + 22.0;
        let mut value = on;
        if kit::title_switch(ui, x, w, ink, (id, title), title, &mut value) { ctx.props.form_mut().disable_options = value; }
        let head = egui::Rect::from_min_size(egui::pos2(x, ink - 7.0), egui::vec2(w - 40.0, 24.0));
        let resp = ui.interact(head, egui::Id::new(("disable-tip", id)), egui::Sense::hover());
        crate::setup_kit::hover_tip(ui, &resp, tip);
        if !on { return; }
        let r = egui::Rect::from_min_size(egui::pos2(x, ink + 32.0), egui::vec2(w, kit::FIELD));
        if !kit::bound(ui, r, id, "disabled", ctx.bindings) {
            let resp = kit::unset_box(ui, r, egui::Id::new(("disable-condition", id)));
            crate::page_panel::variable_popup(ui, &resp, r.left_center(), egui::Id::new(("disable-popup", id)), VarType::Boolean, "disabled", ctx.bindings, ctx.choices);
        }
        let mut preview = ctx.props.form().disable_preview;
        if kit::check(ui, x, ink + 84.0, (id, "disable-preview"), "Preview in UI Builder", &mut preview) { ctx.props.form_mut().disable_preview = preview; }
        for (i, (label, slot)) in colors.iter().enumerate() {
            let li = ink + 119.0 + i as f32 * 65.0;
            kit::labelled(ui, x, li, label, Some((id, DISABLED_KEYS[*slot], VarType::Color)), ctx.bindings, ctx.choices);
            let r = kit::field(x, li, kit::HALF);
            if kit::bound(ui, r, id, DISABLED_KEYS[*slot], ctx.bindings) { continue; }
            let theme = ctx.theme;
            kit::color(ui, r, ("disabled-color", id, *slot), &mut ctx.props.form_mut().disabled_colors[*slot], theme, ColorRef::None, false);
        }
    });
    crate::right::section_rule(ui);
    ui.spacing_mut().item_spacing.y = saved;
}

/// The colour cells of a list tile: (row, column, label, prop, ⚙ key).
pub(super) type TileColors = &'static [(usize, usize, &'static str, &'static str, &'static str)];

/// A list tile's properties (72-checkboxlisttile/03…05, 74-switchlisttile/03…05): Initial Value ⚙ over its check,
/// Tile Color ⚙, the colour cells, Content Padding, Border Radius, Circular Check (a checkbox's), Dense, Leading, the
/// checkbox's Density; then its rule and « … Disable Options » as a head with its switch.
pub(super) fn tile_panel(ui: &mut Ui, ctx: &mut PanelCtx, initial: &str, colors: TileColors, circular: bool, density: bool, disable: DisableSpec) {
    let rows = colors.iter().map(|c| c.0).max().unwrap_or(0) + 1;
    let tile = kit::FIRST + 29.0 + 34.0;
    let content = tile + kit::PITCH * (rows as f32 + 1.0);
    let frame = content + 38.0;
    let radius = frame + 130.0 + 14.0;
    let mut ink = radius + 73.0;
    let circular_ink = ink;
    if circular { ink += kit::SWITCH_PITCH; }
    let dense = if circular { ink } else { radius + 113.0 };
    let leading = dense + kit::SWITCH_PITCH;
    let density_ink = leading + 33.0;
    let rule = if density { density_ink + kit::UNDER + kit::FIELD + 9.0 } else { leading + 30.0 };
    let on = ctx.props.form().disable_options;
    let (title, tip, dcolors) = disable;
    let head = rule + 1.0 + 21.0;
    let end = head + if on { 119.0 + (dcolors.len() as f32 - 1.0) * 65.0 + kit::UNDER + kit::FIELD + 9.0 } else { 30.0 };
    let tokens = ctx.spacing_tokens;
    kit::body(ui, end, |ui, x, w, top| {
        let id = ctx.id;
        let k = ctx.kind;
        initial_rows(ui, ctx, x, top + kit::FIRST, initial);
        color_row(ui, ctx, x, top + tile, "Tile Color", "tileColor", "fill");
        for (row, col, name, prop, key) in colors {
            color_row(ui, ctx, x + *col as f32 * kit::RIGHT, top + tile + kit::PITCH * (*row as f32 + 1.0), name, prop, key);
        }
        // Content Padding: its two-line label, the bar beside it, the frame.
        let ci = top + content;
        kit::label(ui, x, ci, "Content");
        kit::label(ui, x, ci + 19.0, "Padding");
        let mut pad: [f32; 4] = serde_json::from_value(super::panel::get(k, ctx.props, "contentPadding")).unwrap_or([0.0; 4]);
        let before = pad;
        let pid = egui::Id::new(("tile-padding", id));
        let uniform = crate::common_props::padding_bar(ui, pid, egui::Rect::from_min_size(egui::pos2(x, ci + 2.0), egui::vec2(w, 24.0)), x + 60.0, &mut pad, tokens);
        let fr = egui::Rect::from_min_size(egui::pos2(x, top + frame), egui::vec2(w, if uniform { kit::FIELD } else { 130.0 }));
        if uniform { crate::common_props::padding_uniform(ui, pid, fr, &mut pad); } else { crate::common_props::padding_frame(ui, pid, fr, &mut pad); }
        if pad != before { super::panel::set_if_changed(k, ctx.props, "contentPadding", json!(pad)); }
        let current = super::panel::get(k, ctx.props, "borderRadius");
        if current.is_null() {
            // Never set (a new SwitchListTile): each corner, empty (74-switchlisttile/03-panneau-defile).
            if let Some(v) = kit::radius_unset(ui, x, w, top + radius, id, ctx.bindings, ctx.choices) { super::panel::set_if_changed(k, ctx.props, "borderRadius", v); }
        } else {
            let mut r = current.as_f64().unwrap_or(0.0) as f32;
            if kit::radius(ui, x, w, top + radius, id, "radius", &mut r, ctx.bindings, ctx.choices) { super::panel::set_if_changed(k, ctx.props, "borderRadius", json!(r)); }
        }
        let mut none = crate::bindings::Bindings::new();
        if circular {
            let mut v = ctx.props.form().circular_check;
            if kit::switch(ui, x, w, top + circular_ink, (id, "tile-circular"), "Circular Check", None, &mut none, ctx.choices, &mut v) { ctx.props.form_mut().circular_check = v; }
        }
        let mut v = super::panel::get(k, ctx.props, "dense").as_bool().unwrap_or(false);
        if kit::switch(ui, x, w, top + dense, (id, "tile-dense"), "Dense", None, &mut none, ctx.choices, &mut v) { super::panel::set_if_changed(k, ctx.props, "dense", json!(v)); }
        let mut v = super::panel::get(k, ctx.props, "controlAffinity").as_str() == Some("leading");
        if kit::switch(ui, x, w, top + leading, (id, "tile-leading"), "Leading", None, &mut none, ctx.choices, &mut v) {
            super::panel::set_if_changed(k, ctx.props, "controlAffinity", json!(if v { "leading" } else { "trailing" }));
        }
        if density {
            kit::label(ui, x, top + density_ink, "Checkbox Density");
            let list = [("Dense", "Dense"), ("Padded", "Standard"), ("Platform Default", "Platform")];
            let current = list.iter().position(|(_, v)| *v == ctx.props.form().density).unwrap_or(0);
            if let Some(i) = kit::select(ui, kit::field(x, top + density_ink, w), egui::Id::new(("tile-density", id)), list[current].0, &["Dense", "Padded", "Platform Default"], Some(current), 3) {
                ctx.props.form_mut().density = list[i].1.into();
            }
        }
        ui.painter().hline((x - 12.0)..=(x + w + 12.0), top + rule + 0.5, egui::Stroke::new(1.0, crate::right::SECTION_RULE));
        let hi = top + head;
        let mut value = on;
        if kit::title_switch(ui, x, w, hi, (id, title), title, &mut value) { ctx.props.form_mut().disable_options = value; }
        let hr = egui::Rect::from_min_size(egui::pos2(x, hi - 7.0), egui::vec2(w - 40.0, 24.0));
        let resp = ui.interact(hr, egui::Id::new(("tile-disable-tip", id)), egui::Sense::hover());
        crate::setup_kit::hover_tip(ui, &resp, tip);
        if !on { return; }
        let r = egui::Rect::from_min_size(egui::pos2(x, hi + 32.0), egui::vec2(w, kit::FIELD));
        if !kit::bound(ui, r, id, "disabled", ctx.bindings) {
            let resp = kit::unset_box(ui, r, egui::Id::new(("tile-condition", id)));
            crate::page_panel::variable_popup(ui, &resp, r.left_center(), egui::Id::new(("tile-popup", id)), VarType::Boolean, "disabled", ctx.bindings, ctx.choices);
        }
        let mut preview = ctx.props.form().disable_preview;
        if kit::check(ui, x, hi + 84.0, (id, "tile-preview"), "Preview in UI Builder", &mut preview) { ctx.props.form_mut().disable_preview = preview; }
        for (i, (label, slot)) in dcolors.iter().enumerate() {
            let li = hi + 119.0 + i as f32 * 65.0;
            kit::labelled(ui, x, li, label, Some((id, DISABLED_KEYS[*slot], VarType::Color)), ctx.bindings, ctx.choices);
            let r = kit::field(x, li, kit::HALF);
            if kit::bound(ui, r, id, DISABLED_KEYS[*slot], ctx.bindings) { continue; }
            let theme = ctx.theme;
            kit::color(ui, r, ("tile-disabled", id, *slot), &mut ctx.props.form_mut().disabled_colors[*slot], theme, ColorRef::None, false);
        }
    });
}
