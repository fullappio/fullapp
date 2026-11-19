//! What the option widgets share in the widget registry (PLAN_MIGRATION.md, phase 4, family 3): DropDown,
//! RadioButton, ChoiceChips and CheckboxGroup (crate::widgets::drop_down, radio_button, choice_chips,
//! checkbox_group). Their options are written in "Define Options" (each "Option N ⚙ 文A" with ×, then "Add Option")
//! or come from a list variable, set by the ⚙ beside the section's title (binding "options"); the page keeps the
//! selected value in `_ffValues`, and onChanged runs the On Selected actions.

use super::panel::PanelCtx;
use super::{from, PropSpec, PropType};
use crate::app::{LUCIDE_X, MUTED};
use crate::codegen::Gen;
use crate::model::{Node, WidgetProps, Trigger, VarType};
use egui::{vec2, Align2, Color32, FontId, RichText, Sense, Stroke, Ui};
use serde_json::json;

/// "Define Options": the written options (Flutter's options).
pub(super) const OPTIONS: PropSpec = PropSpec { name: "options", label: "Define Options", ty: PropType::Object, optional: false,
    help: "the written options, a list of texts; a list variable can give them instead (binding \"options\"); each option's ⚙ is binding \"option_0\", \"option_1\"…",
    binding: Some("options"), fields: &["options"],
    get: |p| json!(p.options()), set: |p, v| { *p.options_mut() = from("options", v)?; Ok(()) } };

/// "Define Options" from a list variable (its ⚙), else the written options, as Dart: `[…]` of `written`.
pub(super) fn options_code(g: &Gen, p: &WidgetProps, written: &[String]) -> String {
    crate::bindings::dart_value(g.project, p, "options").unwrap_or_else(|| format!("[{}]", written.join(", ")))
}

/// The written options as Dart texts (each one translated when it has translations), or the variable set on one
/// (its ⚙, "option_0", "option_1"…).
pub(super) fn written(g: &Gen, p: &WidgetProps) -> Vec<String> {
    // Values with labels (a DropDown's Add Option Labels) are keys: written as they are, the labels translated.
    if p.spec.get("option_labels").is_some_and(|v| v == "true") {
        return p.options().iter().enumerate().map(|(i, o)| crate::bindings::dart_value(g.project, p, &format!("option_{i}")).unwrap_or_else(|| crate::codegen::state_literal(crate::model::VarType::String, o))).collect();
    }
    p.options().iter().enumerate().map(|(i, o)| crate::bindings::dart_value(g.project, p, &format!("option_{i}")).unwrap_or_else(|| g.text(o))).collect()
}

/// onChanged keeping the selected value in `_ffValues` then running the On Selected actions (and the On Changed
/// ones), as `Arg::Callback`: its head and its body at the margin (`Gen::callback_body`).
pub(super) fn on_changed(g: &Gen, n: &Node) -> (String, Vec<String>) {
    let body = g.callback_body(n, &[Trigger::OnChanged, Trigger::OnSelected, Trigger::OnToggledOn, Trigger::OnToggledOff], "val");
    ("(val) async {".to_string(), body.lines().map(String::from).collect())
}

/// The ⚙ beside the "Define Options" title (right/strips/choicechips, dropdown, radiobutton, checkboxgroup): the
/// options from a list variable. True while they come from one; the written options are then hidden and the
/// variable shows in their place.
pub(super) fn options_from_variable(ui: &mut Ui, ctx: &mut PanelCtx) -> bool {
    let (id, bindings, choices) = (ctx.id, &mut *ctx.bindings, ctx.choices);
    if let Some((r, w)) = ui.data(|d| d.get_temp::<(egui::Rect, f32)>(egui::Id::new("define_options_head"))) {
        let at = egui::Rect::from_min_size(egui::pos2(r.left() + w + 4.0, r.top() + 1.0), vec2(22.0, r.height() - 2.0));
        crate::bindings::variable_button_at(ui, at, "Define Options", id, "options", VarType::String, bindings, choices);
    }
    if bindings.contains_key("options") {
        crate::bindings::row_keyed(ui, "Options", id, "options", VarType::String, bindings, choices, |_| {});
        return true;
    }
    false
}

/// One option of a "Define Options" list: "Option N ⚙ 文A" over a field with × inside it (right/strips/dropdown).
/// Returns true when × was pressed.
pub(super) fn option_field(ui: &mut Ui, ctx: &mut PanelCtx, i: usize) -> bool {
    let (id, bindings, choices) = (ctx.id, &mut *ctx.bindings, ctx.choices);
    let option = &mut ctx.props.options_mut()[i];
    let key: &'static str = ["option_0", "option_1", "option_2", "option_3", "option_4", "option_5", "option_6", "option_7", "option_8", "option_9"].get(i).copied().unwrap_or("option_n");
    let top = ui.cursor().min;
    let width = ui.available_width();
    let mut remove = false;
    crate::bindings::row_keyed(ui, &format!("Option {}", i + 1), id, key, VarType::String, bindings, choices, |ui| {
        egui::Frame::new().stroke(Stroke::new(1.0, crate::settings_ui::FIELD_BORDER)).corner_radius(8).inner_margin(egui::Margin { left: 8, right: 4, top: 0, bottom: 0 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.add_sized([ui.available_width() - 26.0, 30.0], egui::TextEdit::singleline(option).frame(false).vertical_align(egui::Align::Center).id_salt(("dd-option", id, i)));
                remove = ui.add(egui::Button::new(crate::right::lucide_text(LUCIDE_X, 13.0).color(MUTED)).frame(false)).on_hover_text("Remove option").clicked();
            });
        });
    });
    translate_mark(ui, top, width, ("translate-option", id, i));
    remove
}

/// The 文A mark at the right of a label row starting at `top`, "Translate" on hover.
fn translate_mark(ui: &mut Ui, top: egui::Pos2, width: f32, salt: impl std::hash::Hash) {
    let r = egui::Rect::from_min_size(egui::pos2(top.x + width - 22.0, top.y), vec2(22.0, 21.0));
    ui.painter().text(r.center(), Align2::CENTER_CENTER, '\u{e67b}'.to_string(), FontId::new(15.0, egui::FontFamily::Name("material".into())), MUTED);
    ui.interact(r, ui.make_persistent_id(salt), Sense::hover()).on_hover_text("Translate");
}

/// "Add Option" in the accent colour: true when clicked.
pub(super) fn add_option_clicked(ui: &mut Ui) -> bool {
    ui.add(egui::Label::new(RichText::new("Add Option").font(FontId::new(13.5, crate::render::bold_family())).color(Color32::from_rgb(0xF0, 0x9A, 0x6A))).sense(Sense::click())).clicked()
}

/// A new option at the end: "Option N".
pub(super) fn add_option(p: &mut WidgetProps) {
    let n = p.options().len() + 1;
    p.options_mut().push(format!("Option {n}"));
}

/// The written options with ×, then "Add Option", unless a list variable gives them (RadioButton, CheckboxGroup).
pub(super) fn define_options(ui: &mut Ui, ctx: &mut PanelCtx) {
    if !options_from_variable(ui, ctx) {
        let mut remove = None;
        for i in 0..ctx.props.options().len() {
            if option_field(ui, ctx, i) { remove = Some(i); }
        }
        if let Some(i) = remove { ctx.props.options_mut().remove(i); }
        if add_option_clicked(ui) { add_option(ctx.props); }
    }
}

/// "Label ⚙ … 文A" over a field (right/strips/dropdown: Initial Option Value, Hint Text; choicechips: Initial
/// Option): the binding `key`, the hint "Select..." for "hint".
pub(super) fn text_with_translate_labeled(ui: &mut Ui, id: u64, label: &str, key: &'static str, bindings: &mut crate::bindings::Bindings, choices: &[crate::bindings::Choice], text: &mut String) {
    let top = ui.cursor().min;
    let width = ui.available_width();
    crate::bindings::row_keyed(ui, label, id, key, VarType::String, bindings, choices, |ui| {
        ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(text).hint_text(if key == "hint" { "Select..." } else { "" }).vertical_align(egui::Align::Center).id_salt(("ttl", id, key)));
    });
    translate_mark(ui, top, width, ("translate", id, key));
}
