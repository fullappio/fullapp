pub use fullapp_build_core::editor::property::form_validation::*;
use crate::core::model::{FieldValidation, Kind, Node, WidgetProps};

pub fn panel(ui: &mut egui::Ui, s: &mut crate::widget::ui::strip::Strip, p: &mut WidgetProps, children: &[Node]) {
    use crate::editor::property::column_props::{label_at, switch};
    use crate::editor::tone::ff;
    use crate::widget::ui::strip::HALF;
    use fullapp_i18n::t;
    let muted = fullapp_theme::color(ui, fullapp_theme::Role::FormTextMuted);
    let mut all = rules(p);
    let before = all.clone();
    let node = s.node;
    let text_row = |ui: &mut egui::Ui, s: &mut crate::widget::ui::strip::Strip, x: f32, w: f32, label: &str, salt: (u64, &str), value: &mut String, hint: &str| {
        label_at(ui, x, s.ink, label, muted);
        let r = egui::Rect::from_min_size(egui::pos2(x, s.ink + 20.0), egui::vec2(w, 32.0));
        crate::editor::property::form_kit::text_field(ui, r, egui::Id::new(("form-rule-text", node, salt)), value, hint);
    };
    for (id, name, kind) in fields(children, &all) {
        let at = all.iter().position(|r| r.field == id);
        let mut r = at.map(|i| all[i].clone()).unwrap_or(FieldValidation { field: id, ..Default::default() });
        s.ink += 44.0;
        s.head(ui, &name);
        s.ink += 30.0;
        label_at(ui, s.x, s.ink, &ff("Required"), muted);
        switch(ui, egui::Id::new(("form-rule-required", node, id)), s.x + s.w, s.ink + 5.0, &mut r.required);
        if r.required && matches!(kind, Kind::TextField | Kind::PinCode) {
            s.ink += 36.0;
            text_row(ui, s, s.x, s.w, &ff("Error Message"), (id, "required"), &mut r.required_message, &t!("build-props-field-is-required"));
            s.ink += 30.0;
        }
        if kind == Kind::DropDown && r.required {
            s.ink += 36.0;
            text_row(ui, s, s.x, s.w, &ff("Error Message"), (id, "option"), &mut r.option_message, &t!("build-props-please-choose-an-option"));
            s.ink += 30.0;
        }
        if kind == Kind::TextField {
            s.ink += 36.0;
            for (dx, label, salt, value) in [(0.0, ff("Min Characters"), "min", &mut r.min_chars), (HALF + 12.0, ff("Max Characters"), "max", &mut r.max_chars)] {
                label_at(ui, s.x + dx, s.ink, &label, muted);
                let rect = egui::Rect::from_min_size(egui::pos2(s.x + dx, s.ink + 20.0), egui::vec2(HALF, 32.0));
                let mut v = value.map(|n| n as f32);
                if crate::widget::ui::strip::optional_field(ui, rect, egui::Id::new(("form-rule-len", node, id, salt)), &t!("build-props-unset"), &mut v) {
                    *value = v.filter(|n| *n > 0.0).map(|n| n.round() as u32);
                }
            }
            s.ink += 30.0;
            if r.min_chars.is_some() {
                s.ink += 36.0;
                text_row(ui, s, s.x, s.w, &ff("Min Characters Error Message"), (id, "min-msg"), &mut r.min_message, &t!("build-props-requires-at-least-characters"));
                s.ink += 30.0;
            }
            if r.max_chars.is_some() {
                s.ink += 36.0;
                text_row(ui, s, s.x, s.w, &ff("Max Characters Error Message"), (id, "max-msg"), &mut r.max_message, &t!("build-props-maximum-characters-allowed"));
                s.ink += 30.0;
            }
            s.ink += 36.0;
            label_at(ui, s.x, s.ink, &ff("Validation Type"), muted);
            let shown_names: Vec<String> = RULES.iter().map(|(_, l)| ff(l)).collect();
            let names: Vec<&str> = shown_names.iter().map(String::as_str).collect();
            let shown = RULES.iter().position(|(v, _)| *v == r.rule).unwrap_or(0);
            if let Some(i) = crate::widget::ui::strip::list(ui, egui::Id::new(("form-rule-type", node, id)), egui::Rect::from_min_size(egui::pos2(s.x, s.ink + 19.0), egui::vec2(s.w, 32.0)), &names, shown) {
                r.rule = RULES[i].0.into();
            }
            s.ink += 30.0;
            if r.rule == "Custom" {
                s.ink += 36.0;
                text_row(ui, s, s.x, s.w, &ff("Regex"), (id, "regex"), &mut r.regex, "^[a-z]+$");
                s.ink += 30.0;
            }
            if !r.rule.is_empty() {
                s.ink += 36.0;
                text_row(ui, s, s.x, s.w, &ff("Invalid Text Error Message"), (id, "invalid"), &mut r.invalid_message, &t!("build-props-invalid-text"));
                s.ink += 30.0;
            }
        }
        if !r.on_error.is_empty() {
            s.ink += 36.0;
            let n = r.on_error.len();
            label_at(ui, s.x, s.ink, &t!("build-props-on-validation-error-actions", count = n.to_string(), plural = if n == 1 { "one" } else { "other" }), muted);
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