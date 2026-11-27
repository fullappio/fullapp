//! Form Validation's rules (FlutterFlow's `Form.validations[]`): for each field of a Form, Required and its message,
//! the minimum and maximum number of characters and their messages, a rule (Email, Username, Website, Custom regular
//! expression) and its message; a DropDown's or a PinCode's required choice. They are kept on the Form, as FlutterFlow
//! keeps them (spec "validations", a JSON list of `model::FieldValidation`), and read by:
//! - the import (`read`, from the Form's `validations[]`, its fields by their keys);
//! - the panel (`panel`: Form Validation › each field of the form, its rules);
//! - the export: a TextField's and a PinCode's `validator:` (`validator_code`), then in Validate Form the choices
//!   (`choice_checks`): a DropDown's, a date picked by a widget's Date/Time Picker, a file uploaded by its Upload Media
//!   (kept by the action in the page's values, its `keep` setting), the first one missing running its actions
//!   (FlutterFlow's `onValidationError.actionOnError`), as FlutterFlow's code checks them;
//! - the preview's Validate Form (`check`, `missing`): the first rule a field breaks, its message under it; the first
//!   choice missing, its actions.

pub use fullapp_build_core::editor::property::form_validation::*;
use crate::core::model::{FieldValidation, Kind, Node, WidgetProps};

/// Form Validation › each field of the form (under Automatically Validate): its name, Required and its error message;
/// a TextField's Minimum / Maximum Characters with their messages, Validation Type (Email, Username, Website, Custom
/// Regex), the regular expression and the invalid text's message; a DropDown's message.
pub fn panel(ui: &mut egui::Ui, s: &mut crate::widget::ui::strip::Strip, p: &mut WidgetProps, children: &[Node]) {
    use crate::editor::property::column_props::{label_at, switch};
    use crate::widget::ui::strip::{HALF, MUTED};
    let mut all = rules(p);
    let before = all.clone();
    let node = s.node;
    let text_row = |ui: &mut egui::Ui, s: &mut crate::widget::ui::strip::Strip, x: f32, w: f32, label: &str, salt: (u64, &str), value: &mut String, hint: &str| {
        label_at(ui, x, s.ink, label, MUTED);
        let r = egui::Rect::from_min_size(egui::pos2(x, s.ink + 20.0), egui::vec2(w, 32.0));
        crate::editor::property::form_kit::text_field(ui, r, egui::Id::new(("form-rule-text", node, salt)), value, hint);
    };
    for (id, name, kind) in fields(children, &all) {
        let at = all.iter().position(|r| r.field == id);
        let mut r = at.map(|i| all[i].clone()).unwrap_or(FieldValidation { field: id, ..Default::default() });
        s.ink += 44.0;
        s.head(ui, &name);
        s.ink += 30.0;
        label_at(ui, s.x, s.ink, "Required", MUTED);
        switch(ui, egui::Id::new(("form-rule-required", node, id)), s.x + s.w, s.ink + 5.0, &mut r.required);
        if r.required && matches!(kind, Kind::TextField | Kind::PinCode) {
            s.ink += 36.0;
            text_row(ui, s, s.x, s.w, "Error Message", (id, "required"), &mut r.required_message, "Field is required");
            s.ink += 30.0;
        }
        if kind == Kind::DropDown && r.required {
            s.ink += 36.0;
            text_row(ui, s, s.x, s.w, "Error Message", (id, "option"), &mut r.option_message, "Please choose an option from the dropdown");
            s.ink += 30.0;
        }
        if kind == Kind::TextField {
            s.ink += 36.0;
            for (dx, label, salt, value) in [(0.0, "Min Characters", "min", &mut r.min_chars), (HALF + 12.0, "Max Characters", "max", &mut r.max_chars)] {
                label_at(ui, s.x + dx, s.ink, label, MUTED);
                let rect = egui::Rect::from_min_size(egui::pos2(s.x + dx, s.ink + 20.0), egui::vec2(HALF, 32.0));
                let mut v = value.map(|n| n as f32);
                if crate::widget::ui::strip::optional_field(ui, rect, egui::Id::new(("form-rule-len", node, id, salt)), "Unset", &mut v) {
                    *value = v.filter(|n| *n > 0.0).map(|n| n.round() as u32);
                }
            }
            s.ink += 30.0;
            if r.min_chars.is_some() {
                s.ink += 36.0;
                text_row(ui, s, s.x, s.w, "Min Characters Error Message", (id, "min-msg"), &mut r.min_message, "Requires at least … characters.");
                s.ink += 30.0;
            }
            if r.max_chars.is_some() {
                s.ink += 36.0;
                text_row(ui, s, s.x, s.w, "Max Characters Error Message", (id, "max-msg"), &mut r.max_message, "Maximum … characters allowed.");
                s.ink += 30.0;
            }
            s.ink += 36.0;
            label_at(ui, s.x, s.ink, "Validation Type", MUTED);
            let names: Vec<&str> = RULES.iter().map(|(_, l)| *l).collect();
            let shown = RULES.iter().position(|(v, _)| *v == r.rule).unwrap_or(0);
            if let Some(i) = crate::widget::ui::strip::list(ui, egui::Id::new(("form-rule-type", node, id)), egui::Rect::from_min_size(egui::pos2(s.x, s.ink + 19.0), egui::vec2(s.w, 32.0)), &names, shown) {
                r.rule = RULES[i].0.into();
            }
            s.ink += 30.0;
            if r.rule == "Custom" {
                s.ink += 36.0;
                text_row(ui, s, s.x, s.w, "Regex", (id, "regex"), &mut r.regex, "^[a-z]+$");
                s.ink += 30.0;
            }
            if !r.rule.is_empty() {
                s.ink += 36.0;
                text_row(ui, s, s.x, s.w, "Invalid Text Error Message", (id, "invalid"), &mut r.invalid_message, "Invalid text");
                s.ink += 30.0;
            }
        }
        // The actions it runs when it fails (On Validation Error, read from a template).
        if !r.on_error.is_empty() {
            s.ink += 36.0;
            let n = r.on_error.len();
            label_at(ui, s.x, s.ink, &format!("On Validation Error: {n} action{}", if n == 1 { "" } else { "s" }), MUTED);
        }
        let unset = !r.required && r.min_chars.is_none() && r.max_chars.is_none() && r.rule.is_empty();
        match at {
            Some(i) if unset && r.required_message.is_empty() && r.invalid_message.is_empty() => { all.remove(i); }
            Some(i) => all[i] = r,
            None if !unset => all.push(r),
            None => {}
        }
    }
    if all != before { set_rules(p, &all); }
}