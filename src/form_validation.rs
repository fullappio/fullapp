//! Form Validation's rules (FlutterFlow's `Form.validations[]`): for each field of a Form, Required and its message,
//! the minimum and maximum number of characters and their messages, a rule (Email, Username, Website, Custom regular
//! expression) and its message; a DropDown's or a PinCode's required choice. They are kept on the Form, as FlutterFlow
//! keeps them (spec "validations", a JSON list of `model::FieldValidation`), and read by:
//! - the import (`read`, from the Form's `validations[]`, its fields by their keys);
//! - the panel (`panel`: Form Validation › each field of the form, its rules);
//! - the export: a TextField's and a PinCode's `validator:` (`validator_code`), a DropDown's check in Validate Form
//!   (`choice_checks`), as FlutterFlow's code checks them;
//! - the preview's Validate Form (`check`): the first rule a field breaks, its message under it.

use crate::model::{FieldValidation, Kind, Node, Project, WidgetProps};
use serde_json::Value;
use std::collections::HashMap;

/// The Form's spec key holding its rules.
pub const KEY: &str = "validations";

/// FlutterFlow's regular expressions (`kTextValidatorEmailRegex`, `…UsernameRegex`, `…WebsiteRegex`).
pub const EMAIL: &str = r"^[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9-]+(?:\.[a-zA-Z0-9-]+)*$";
pub const USERNAME: &str = r"^[a-zA-Z][a-zA-Z0-9_-]{2,16}$";
pub const WEBSITE: &str = r"(https?:\/\/)?(www\.)?[-a-zA-Z0-9@:%._\+~#=]{2,256}\.[a-z]{2,6}\b([-a-zA-Z0-9@:%_\+.~#?&//=]*)";

/// The rules the panel offers (« Validation Type »), as kept ("" for none).
pub const RULES: &[(&str, &str)] = &[("", "None"), ("Email", "Email"), ("Username", "Username"), ("Website", "Website"), ("Custom", "Custom Regex")];

/// The kinds a Form validates by their value (a TextField's and a PinCode's text, a DropDown's choice).
pub fn validated(kind: Kind) -> bool {
    matches!(kind, Kind::TextField | Kind::PinCode | Kind::DropDown)
}

/// A Form's rules (none when unset or unreadable).
pub fn rules(p: &WidgetProps) -> Vec<FieldValidation> {
    p.spec.get(KEY).and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default()
}

/// Keeps a Form's rules (none: the key goes).
pub fn set_rules(p: &mut WidgetProps, rules: &[FieldValidation]) {
    if rules.is_empty() { p.spec.remove(KEY); } else { p.spec.insert(KEY.into(), serde_json::to_string(rules).unwrap_or_default()); }
}

/// A text value as FlutterFlow writes it (`{textValue: {inputValue}}`, a translated text's own text).
fn message(v: Option<&Value>) -> String {
    let Some(v) = v else { return String::new() };
    crate::ff_import::text_of(v, "textValue.inputValue").or_else(|| crate::ff_import::text_of(v, "translatableText.textValue.inputValue")).unwrap_or_default()
}

/// The rules of a Form's archive (`props.form.validations`), their fields by key (`keys`: the widgets read so far, the
/// Form's children among them). A field of a component (`componentNodePath`) or a key not read is left out.
pub fn read(form: &Value, keys: &HashMap<String, u64>) -> Vec<FieldValidation> {
    use crate::ff_import::{flag, num, text_of};
    let Some(list) = form.get("validations").and_then(Value::as_array) else { return vec![] };
    let mut out = vec![];
    for v in list {
        if v.get("componentNodePath").is_some() { continue; }
        let Some(field) = text_of(v, "nodeKeyRef.key").and_then(|k| keys.get(&k).copied()) else { continue };
        let mut r = FieldValidation { field, required: flag(v, "isRequired").unwrap_or(false), ..Default::default() };
        if let Some(t) = v.get("text") {
            r.required_message = message(t.get("isRequiredFailMsg"));
            r.min_chars = num(t, "minimumCharacters").filter(|n| *n > 0.0).map(|n| n as u32);
            r.min_message = message(t.get("minimumCharactersFailMsg"));
            r.max_chars = num(t, "maximumCharacters").filter(|n| *n > 0.0).map(|n| n as u32);
            r.max_message = message(t.get("maximumCharactersFailMsg"));
            r.rule = if flag(t, "emailRegex") == Some(true) { "Email" } else if flag(t, "usernameRegex") == Some(true) { "Username" }
                else if flag(t, "websiteRegex") == Some(true) { "Website" } else if text_of(t, "customRegex").is_some_and(|c| !c.is_empty()) { "Custom" } else { "" }.into();
            r.regex = text_of(t, "customRegex").unwrap_or_default();
            r.invalid_message = message(t.get("invalidTextFailMsg"));
            r.option_message = message(t.get("selectedOptionFailMsg"));
        }
        if let Some(pin) = v.get("pinCode") { r.required_message = message(pin.get("isRequiredFailMsg")); }
        if let Some(d) = v.get("dropDown") { if r.option_message.is_empty() { r.option_message = message(d.get("selectedOptionFailMsg")); } }
        out.push(r);
    }
    out
}

/// The rule a project's Forms give a field, if any.
pub fn rule_of(project: &Project, field: u64) -> Option<FieldValidation> {
    let mut found = None;
    for root in project.roots() {
        root.walk(&mut |n| {
            if found.is_none() && n.kind == Kind::Form {
                found = rules(&n.props).into_iter().find(|r| r.field == field);
            }
        });
        if found.is_some() { break; }
    }
    found
}

/// The message of a broken rule, or FlutterFlow's when none was given.
fn or(text: &str, default: impl Into<String>) -> String {
    if text.trim().is_empty() { default.into() } else { text.to_string() }
}

/// The regular expression of a rule, if it has one.
pub fn pattern(r: &FieldValidation) -> Option<&str> {
    match r.rule.as_str() {
        "Email" => Some(EMAIL),
        "Username" => Some(USERNAME),
        "Website" => Some(WEBSITE),
        "Custom" if !r.regex.is_empty() => Some(r.regex.as_str()),
        _ => None,
    }
}

/// The message FlutterFlow shows for an invalid text by its rule.
fn invalid(r: &FieldValidation) -> String {
    let default = match r.rule.as_str() { "Email" => "Has to be a valid email address.", "Username" => "Has to be a valid username.", "Website" => "Has to be a valid website.", _ => "Invalid text" };
    or(&r.invalid_message, default)
}

/// A Dart raw string of a regular expression (`r'…'`, `r"…"` when it holds a quote, else an escaped literal).
fn dart_regex(re: &str) -> String {
    if !re.contains('\'') { format!("r'{re}'") } else if !re.contains('"') { format!("r\"{re}\"") } else { crate::codegen::dart_str(re) }
}

/// A TextField's or a PinCode's `validator:` closure for its rule, as FlutterFlow's model writes it (required, then
/// the lengths, then the regular expression); None when the rule checks nothing.
pub fn validator_code(r: &FieldValidation) -> Option<String> {
    let mut body = vec![];
    let empty = if r.required { crate::codegen::dart_str(&or(&r.required_message, "Field is required")) } else { "null".into() };
    let pattern = pattern(r);
    if !r.required && r.min_chars.is_none() && r.max_chars.is_none() && pattern.is_none() { return None; }
    body.push(format!("if (val == null || val.isEmpty) {{ return {empty}; }}"));
    if let Some(n) = r.min_chars {
        body.push(format!("if (val.length < {n}) {{ return {}; }}", crate::codegen::dart_str(&or(&r.min_message, format!("Requires at least {n} characters.")))));
    }
    if let Some(n) = r.max_chars {
        let msg = if r.max_message.trim().is_empty() { format!("'Maximum {n} characters allowed, currently ${{val.length}}.'") } else { crate::codegen::dart_str(&r.max_message) };
        body.push(format!("if (val.length > {n}) {{ return {msg}; }}"));
    }
    if let Some(re) = pattern {
        body.push(format!("if (!RegExp({}).hasMatch(val)) {{ return {}; }}", dart_regex(re), crate::codegen::dart_str(&invalid(r))));
    }
    body.push("return null;".into());
    Some(format!("(val) {{ {} }}", body.join(" ")))
}

/// The checks Validate Form adds for a Form's DropDowns that must have a choice (FlutterFlow checks their value after
/// the fields' validators): `_values['<id>'] != null`.
pub fn choice_checks(project: &Project, form: u64) -> Vec<String> {
    let Some(f) = crate::app::find_node(project, form) else { return vec![] };
    rules(&f.props).iter().filter(|r| r.required)
        .filter(|r| f.find(r.field).is_some_and(|n| n.kind == Kind::DropDown))
        .map(|r| format!("_values['{}'] != null", r.field)).collect()
}

/// The preview's check of a field's text by its rule: the message of the first rule it breaks.
pub fn check(r: &FieldValidation, text: &str) -> Option<String> {
    if text.is_empty() {
        return r.required.then(|| or(&r.required_message, "Field is required"));
    }
    let n = text.chars().count() as u32;
    if let Some(min) = r.min_chars.filter(|m| n < *m) { return Some(or(&r.min_message, format!("Requires at least {min} characters."))); }
    if let Some(max) = r.max_chars.filter(|m| n > *m) { return Some(or(&r.max_message, format!("Maximum {max} characters allowed, currently {n}."))); }
    if let Some(re) = pattern(r) {
        let ok = regex::Regex::new(re).map(|re| re.is_match(text)).unwrap_or(true);
        if !ok { return Some(invalid(r)); }
    }
    None
}

/// The fields a Form validates: its validated descendants (in the tree's order), then those its rules name that aren't
/// among them (a date picker's or an upload's widget).
fn fields(children: &[Node], rules: &[FieldValidation]) -> Vec<(u64, String, Kind)> {
    let mut out = vec![];
    for c in children {
        c.walk(&mut |n| if validated(n.kind) { out.push((n.id, n.display_name(), n.kind)); });
    }
    for r in rules {
        if out.iter().any(|(id, _, _)| *id == r.field) { continue; }
        let found = children.iter().find_map(|c| c.find(r.field));
        if let Some(n) = found { out.push((n.id, n.display_name(), n.kind)); }
    }
    out
}

/// Form Validation › each field of the form (under Automatically Validate): its name, Required and its error message;
/// a TextField's Minimum / Maximum Characters with their messages, Validation Type (Email, Username, Website, Custom
/// Regex), the regular expression and the invalid text's message; a DropDown's message.
pub fn panel(ui: &mut egui::Ui, s: &mut crate::widgets::strip::Strip, p: &mut WidgetProps, children: &[Node]) {
    use crate::column_props::{label_at, switch};
    use crate::widgets::strip::{HALF, MUTED};
    let mut all = rules(p);
    let before = all.clone();
    let node = s.node;
    let text_row = |ui: &mut egui::Ui, s: &mut crate::widgets::strip::Strip, x: f32, w: f32, label: &str, salt: (u64, &str), value: &mut String, hint: &str| {
        label_at(ui, x, s.ink, label, MUTED);
        let r = egui::Rect::from_min_size(egui::pos2(x, s.ink + 20.0), egui::vec2(w, 32.0));
        crate::form_kit::text_field(ui, r, egui::Id::new(("form-rule-text", node, salt)), value, hint);
    };
    for (id, name, kind) in fields(children, &all) {
        let at = all.iter().position(|r| r.field == id);
        let mut r = at.map(|i| all[i].clone()).unwrap_or(FieldValidation { field: id, ..Default::default() });
        s.ink += 44.0;
        s.head(ui, &name);
        s.ink += 30.0;
        label_at(ui, s.x, s.ink, "Required", MUTED);
        switch(ui, egui::Id::new(("form-rule-required", node, id)), s.x + s.w, s.ink + 5.0, &mut r.required);
        if r.required && kind != Kind::DropDown {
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
                if crate::widgets::strip::optional_field(ui, rect, egui::Id::new(("form-rule-len", node, id, salt)), "Unset", &mut v) {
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
            if let Some(i) = crate::widgets::strip::list(ui, egui::Id::new(("form-rule-type", node, id)), egui::Rect::from_min_size(egui::pos2(s.x, s.ink + 19.0), egui::vec2(s.w, 32.0)), &names, shown) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Kind, Node, Project};

    fn rule(f: impl FnOnce(&mut FieldValidation)) -> FieldValidation {
        let mut r = FieldValidation { field: 7, required: true, ..Default::default() };
        f(&mut r);
        r
    }

    #[test]
    fn the_archive_rules_are_read_by_field() {
        let form: Value = serde_json::from_str(r#"{"validations": [
            {"isRequired": true, "nodeKeyRef": {"key": "TextField_a"}, "text": {"isRequiredFailMsg": {"textValue": {"inputValue": "Email please"}}, "emailRegex": true,
             "invalidTextFailMsg": {"textValue": {"inputValue": "Not an email"}}, "minimumCharacters": 3, "selectedOptionFailMsg": {"textValue": {"inputValue": "x"}}}},
            {"isRequired": true, "nodeKeyRef": {"key": "PinCode_b"}, "pinCode": {"isRequiredFailMsg": {"textValue": {"inputValue": "Enter the code"}}}},
            {"isRequired": true, "nodeKeyRef": {"key": "TextField_gone"}, "text": {}}]}"#).unwrap();
        let keys: HashMap<String, u64> = [("TextField_a".to_string(), 1), ("PinCode_b".to_string(), 2)].into_iter().collect();
        let got = read(&form, &keys);
        assert_eq!(got.len(), 2);
        assert_eq!((got[0].field, got[0].required, got[0].rule.as_str(), got[0].min_chars, got[0].invalid_message.as_str()), (1, true, "Email", Some(3), "Not an email"));
        assert_eq!((got[1].field, got[1].required_message.as_str()), (2, "Enter the code"));
    }

    #[test]
    fn a_validator_checks_as_flutterflow_does() {
        let r = rule(|r| { r.rule = "Email".into(); r.min_chars = Some(5); r.required_message = "Required!".into(); });
        let code = validator_code(&r).unwrap();
        assert!(code.starts_with("(val) { if (val == null || val.isEmpty) { return 'Required!'; } if (val.length < 5) { return 'Requires at least 5 characters.'; }"), "{code}");
        assert!(code.contains("if (!RegExp(r\"^[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@") && code.ends_with("return null; }"), "{code}");
        assert_eq!(check(&r, ""), Some("Required!".into()));
        assert_eq!(check(&r, "ab"), Some("Requires at least 5 characters.".into()));
        assert_eq!(check(&r, "abcdef"), Some("Has to be a valid email address.".into()));
        assert_eq!(check(&r, "ada@example.com"), None);
        assert_eq!(validator_code(&FieldValidation { field: 1, ..Default::default() }), None);
    }

    #[test]
    fn rules_are_kept_on_the_form_and_saved() {
        let mut p = Project::blank("Rules");
        let mut form = Node::new(Kind::Form);
        let field = Node::new(Kind::TextField);
        let field_id = field.id;
        form.children.push(field);
        set_rules(&mut form.props, &[rule(|r| { r.field = field_id; r.max_chars = Some(10); })]);
        p.pages[0].root.children.push(form);
        let saved = crate::model::project_to_json(&p);
        let back = crate::model::project_from_json(&saved).unwrap();
        assert_eq!(rule_of(&back, field_id).and_then(|r| r.max_chars), Some(10));
        let code = crate::codegen::widgets_page_file(&back, &back.pages[0]).text;
        assert!(code.contains("validator: (val) { if (val == null || val.isEmpty) { return 'Field is required'; } if (val.length > 10) { return 'Maximum 10 characters allowed, currently ${val.length}.'; } return null; }"), "{code}");
    }
}
