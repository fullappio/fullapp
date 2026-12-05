//! Dedicated schema-aware editors for Firestore, Supabase, Appwrite, and SQLite actions.
//! Collections, tables, buckets, and queries are chosen from schema/settings dropdowns (with
//! fallback text input when empty or custom), and fields and filters are edited row by row while
//! persisting in the standard text parameters (`fields`: `name: value`, `filter`: `field op value`,
//! `order`: `field asc|desc`).

use crate::action::export::{field_lines, parse_appwrite_filter, AppwriteFilter, APPWRITE_OPERATORS};
use crate::core::model::*;
use crate::core::project_setting::{sqlite as sqlite_setting, supabase as supabase_setting};
use crate::setting::integration::{appwrite, sqlite};
use egui::RichText;
use fullapp_i18n::t;
use fullapp_theme::{color as hue, Role};

pub const FIRESTORE_OPERATORS: &[&str] = &[
    "=", "!=", ">", ">=", "<", "<=", "array-contains", "in", "not-in", "is null", "is not null",
];

pub const SUPABASE_OPERATORS: &[&str] = &[
    "=", "!=", ">", ">=", "<", "<=", "like", "ilike", "contains", "in", "is null", "is not null",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackendFilter {
    pub field: String,
    pub op: &'static str,
    pub value: String,
}

impl BackendFilter {
    pub fn line(&self) -> String {
        if self.op.starts_with("is ") {
            format!("{} {}", self.field, self.op)
        } else {
            format!("{} {} {}", self.field, self.op, self.value).trim_end().to_string()
        }
    }
}

/// Parses one filter line (`field operator value`, optional spaces around symbols, case-insensitive
/// word operators, optionally quoted values) against the given operator list.
pub fn parse_filter(line: &str, operators: &[&'static str]) -> Option<BackendFilter> {
    let line = line.trim();
    let end = line.find(|c: char| c.is_whitespace() || "=!<>".contains(c)).unwrap_or(line.len());
    let field = line[..end].trim();
    if field.is_empty() || field.starts_with('{') {
        return None;
    }
    let rest = line[end..].trim_start();
    let lower = rest.to_ascii_lowercase();
    let symbol = ["!=", ">=", "<=", "==", "=", ">", "<"].into_iter().find(|o| rest.starts_with(o));
    let (op, after): (&'static str, &str) = if let Some(o) = symbol {
        let canonical = if o == "==" { "=" } else { o };
        let matched = *operators.iter().find(|&&x| x == canonical)?;
        (matched, &rest[o.len()..])
    } else {
        let mut words: Vec<&'static str> = operators
            .iter()
            .copied()
            .filter(|o| o.chars().next().is_some_and(|c| c.is_ascii_alphabetic()))
            .collect();
        words.sort_by_key(|o| std::cmp::Reverse(o.len()));
        let o = words.into_iter().find(|o| {
            lower.starts_with(o)
                && lower[o.len()..].chars().next().is_none_or(char::is_whitespace)
        })?;
        (o, &rest[o.len()..])
    };
    let mut value = after.trim();
    if op.starts_with("is ") && !value.is_empty() {
        return None;
    }
    if value.len() >= 2
        && ((value.starts_with('\'') && value.ends_with('\''))
            || (value.starts_with('"') && value.ends_with('"')))
    {
        value = &value[1..value.len() - 1];
    }
    Some(BackendFilter {
        field: field.to_string(),
        op,
        value: value.to_string(),
    })
}

pub fn parse_firestore_filter(line: &str) -> Option<BackendFilter> {
    parse_filter(line, FIRESTORE_OPERATORS)
}

pub fn parse_supabase_filter(line: &str) -> Option<BackendFilter> {
    parse_filter(line, SUPABASE_OPERATORS)
}

pub fn parse_order(s: &str) -> (String, bool) {
    let s = s.trim();
    if s.is_empty() {
        return (String::new(), false);
    }
    let mut parts = s.split_whitespace();
    let field = parts.next().unwrap_or("").to_string();
    let desc = parts.next().is_some_and(|d| d.eq_ignore_ascii_case("desc"));
    (field, desc)
}

pub fn format_order(field: &str, desc: bool) -> String {
    let field = field.trim();
    if field.is_empty() {
        String::new()
    } else if desc {
        format!("{field} desc")
    } else {
        format!("{field} asc")
    }
}

/// Inserts a `{{var}}` placeholder into raw SQL, adding a separating space when needed.
pub fn insert_sql_var(sql: &mut String, var: &str) {
    let var = var.trim();
    if var.is_empty() {
        return;
    }
    if !sql.is_empty() && !sql.ends_with(|c: char| c.is_whitespace() || matches!(c, '(' | ',' | '=' | '\'' | '"')) {
        sql.push(' ');
    }
    sql.push_str(&format!("{{{{{var}}}}}"));
}

fn label(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).color(hue(ui, Role::TextMuted)).size(12.0));
    ui.add_space(4.0);
}

fn note(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).color(hue(ui, Role::TextMuted)).size(11.5));
}

fn value_field(ui: &mut egui::Ui, value: &mut String, vars: &[String]) -> bool {
    value_field_hint(ui, value, "", vars)
}

fn value_field_hint(ui: &mut egui::Ui, value: &mut String, hint: &str, vars: &[String]) -> bool {
    crate::action::flow_text_with_vars(ui, value, hint, true, |ui| {
        for var in vars {
            if ui.button(var).clicked() {
                ui.close();
                return Some(format!("{{{{{var}}}}}"));
            }
        }
        None
    })
}

fn multiline_value_field(ui: &mut egui::Ui, value: &mut String, hint: &str, vars: &[String]) -> bool {
    crate::action::flow_multiline_with_vars(ui, value, hint, |ui| {
        for var in vars {
            if ui.button(var).clicked() {
                ui.close();
                return Some(format!("{{{{{var}}}}}"));
            }
        }
        None
    })
}

fn choice(ui: &mut egui::Ui, id: impl std::hash::Hash, value: &mut String, names: &[String], none: &str, width: f32) -> bool {
    let before = value.clone();
    let shown = if value.is_empty() {
        none.to_string()
    } else if names.contains(value) {
        value.clone()
    } else {
        t!("build-action-not-found", name = value.as_str())
    };
    egui::ComboBox::from_id_salt(id).selected_text(shown).width(width).show_ui(ui, |ui| {
        if !none.is_empty() {
            ui.selectable_value(value, String::new(), none);
        }
        for n in names {
            ui.selectable_value(value, n.clone(), n);
        }
    });
    *value != before
}

/// Schema dropdown with automatic fallback to text input when schema is empty or a custom name is used.
fn schema_picker_ui(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + Copy,
    value: &mut String,
    names: &[String],
    none: &str,
    empty_note: &str,
    vars: &[String],
    width: f32,
) -> bool {
    let mode_id = ui.make_persistent_id((id, "custom_mode"));
    let mut custom_mode: bool = ui.data(|d| d.get_temp(mode_id)).unwrap_or(false);
    let is_custom = !value.is_empty() && !names.contains(value);
    let mut changed = false;
    if names.is_empty() {
        changed |= value_field(ui, value, vars);
        note(ui, empty_note);
    } else if custom_mode || is_custom {
        changed |= value_field(ui, value, vars);
        if ui.small_button(t!("build-action-choose-from-schema")).clicked() {
            custom_mode = false;
            if is_custom {
                value.clear();
                changed = true;
            }
        }
    } else {
        let before = value.clone();
        let shown = if value.is_empty() { none.to_string() } else { value.clone() };
        egui::ComboBox::from_id_salt(id).selected_text(shown).width(width).show_ui(ui, |ui| {
            if !none.is_empty() {
                ui.selectable_value(value, String::new(), none);
            }
            for n in names {
                ui.selectable_value(value, n.clone(), n);
            }
            ui.separator();
            if ui.button(t!("build-action-custom-value")).clicked() {
                custom_mode = true;
                ui.close();
            }
        });
        changed |= *value != before;
    }
    ui.data_mut(|d| d.insert_temp(mode_id, custom_mode));
    changed
}

fn param(c: &mut ActionCall, key: &str, value: String) {
    if value.is_empty() {
        c.params.remove(key);
    } else {
        c.params.insert(key.into(), value);
    }
}

fn text_row(ui: &mut egui::Ui, c: &mut ActionCall, key: &str, title: &str, vars: &[String]) -> bool {
    label(ui, title);
    let mut v = c.get(key).to_string();
    let changed = value_field(ui, &mut v, vars);
    if changed {
        param(c, key, v);
    }
    ui.add_space(8.0);
    changed
}

fn order_ui(ui: &mut egui::Ui, c: &mut ActionCall, id: impl std::hash::Hash + Copy, table: Option<&DataType>) -> bool {
    let names: Vec<String> = table.map(|t| t.fields.iter().map(|f| f.name.clone()).collect()).unwrap_or_default();
    let raw = c.get("order").to_string();
    let (mut field, mut desc) = parse_order(&raw);
    let mut changed = false;
    label(ui, &t!("build-action-order"));
    let width = crate::action::flow_width(ui);
    let simple = !names.is_empty()
        && !raw.contains(',')
        && raw.split_whitespace().count() <= 2
        && crate::core::bindings::bound(&raw).is_none()
        && (field.is_empty() || names.contains(&field));
    if simple {
        ui.horizontal(|ui| {
            let field_w = if field.is_empty() { width } else { (width * 0.6 - 4.0).max(60.0) };
            changed |= choice(ui, (id, "field"), &mut field, &names, &t!("build-action-none"), field_w);
            if !field.is_empty() {
                let before = desc;
                let dir_label = if desc { t!("build-action-order-desc") } else { t!("build-action-order-asc") };
                egui::ComboBox::from_id_salt((id, "dir"))
                    .selected_text(dir_label)
                    .width((width * 0.4 - 4.0).max(60.0))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut desc, false, t!("build-action-order-asc"));
                        ui.selectable_value(&mut desc, true, t!("build-action-order-desc"));
                    });
                changed |= desc != before;
            }
        });
        if changed {
            param(c, "order", format_order(&field, desc));
        }
    } else {
        let mut order = raw;
        if crate::action::flow_text(ui, &mut order, &t!("build-action-order-hint")).changed() {
            param(c, "order", order);
            changed = true;
        }
    }
    ui.add_space(8.0);
    changed
}

/// `name: value` per line, one row per field: the field from the collection/table, its value typed or bound.
fn fields_ui(ui: &mut egui::Ui, c: &mut ActionCall, salt: &str, table: Option<&DataType>, vars: &[String]) -> bool {
    let names: Vec<String> = table.map(|t| t.fields.iter().map(|f| f.name.clone()).collect()).unwrap_or_default();
    let mut rows = field_lines(c.get("fields"));
    let mut changed = false;
    let mut remove = None;
    label(ui, &t!("build-action-appwrite-fields"));
    let width = crate::action::flow_width(ui);
    for (i, (field, value)) in rows.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            if names.is_empty() {
                changed |= ui.add_sized([width - 40.0, 28.0], egui::TextEdit::singleline(field)).changed();
            } else {
                changed |= choice(ui, (salt, "field", i), field, &names, "", width - 40.0);
            }
            if ui.small_button("✕").on_hover_text(t!("build-action-remove")).clicked() {
                remove = Some(i);
            }
        });
        if let Some(f) = table.and_then(|t| t.fields.iter().find(|f| f.name == *field)) {
            note(ui, &format!("{}{}", f.ty.label(), if f.is_list { " []" } else { "" }));
        }
        changed |= value_field(ui, value, vars);
        ui.add_space(6.0);
    }
    if let Some(i) = remove {
        rows.remove(i);
        changed = true;
    }
    if ui.add_sized([width, 28.0], egui::Button::new(t!("build-action-add-field")).frame(false)).clicked() {
        let next = names.iter().find(|n| !rows.iter().any(|(f, _)| f == *n)).cloned().unwrap_or_default();
        rows.push((next, String::new()));
        changed = true;
    }
    if changed {
        let text: Vec<String> = rows
            .iter()
            .filter(|(f, _)| !f.trim().is_empty())
            .map(|(f, v)| format!("{}: {v}", f.trim()))
            .collect();
        param(c, "fields", text.join("\n"));
    }
    ui.add_space(8.0);
    changed
}

enum BackendFilterRow {
    Read(BackendFilter),
    Unread(String),
}

/// Structured filter rows for Firestore and Supabase actions (`field operator value`, one per line).
fn backend_filters_ui(
    ui: &mut egui::Ui,
    c: &mut ActionCall,
    table: Option<&DataType>,
    vars: &[String],
    salt: &str,
    title: &str,
    operators: &[&'static str],
    default_field: &str,
) -> bool {
    let names: Vec<String> = table.map(|t| t.fields.iter().map(|f| f.name.clone()).collect()).unwrap_or_default();
    let mut rows: Vec<BackendFilterRow> = c
        .get("filter")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            parse_filter(l, operators)
                .map(BackendFilterRow::Read)
                .unwrap_or_else(|| BackendFilterRow::Unread(l.to_string()))
        })
        .collect();
    let mut changed = false;
    let mut remove = None;
    label(ui, title);
    let width = crate::action::flow_width(ui);
    for (i, row) in rows.iter_mut().enumerate() {
        match row {
            BackendFilterRow::Unread(line) => {
                ui.horizontal(|ui| {
                    changed |= ui.add_sized([width - 40.0, 28.0], egui::TextEdit::singleline(line)).changed();
                    if ui.small_button("✕").on_hover_text(t!("build-action-remove")).clicked() {
                        remove = Some(i);
                    }
                });
                ui.label(RichText::new(t!("build-action-filter-unread")).color(hue(ui, Role::BuildStudioRed)).size(11.5));
            }
            BackendFilterRow::Read(f) => {
                ui.horizontal(|ui| {
                    if names.is_empty() {
                        changed |= ui.add_sized([width * 0.5 - 24.0, 28.0], egui::TextEdit::singleline(&mut f.field)).changed();
                    } else {
                        changed |= choice(ui, (salt, "filter-field", i), &mut f.field, &names, "", width * 0.5 - 24.0);
                    }
                    let before = f.op;
                    egui::ComboBox::from_id_salt((salt, "filter-op", i))
                        .selected_text(f.op)
                        .width(width * 0.5 - 24.0)
                        .show_ui(ui, |ui| {
                            for &op in operators {
                                ui.selectable_value(&mut f.op, op, op);
                            }
                        });
                    changed |= f.op != before;
                    if ui.small_button("✕").on_hover_text(t!("build-action-remove")).clicked() {
                        remove = Some(i);
                    }
                });
                if !f.op.starts_with("is ") {
                    changed |= value_field(ui, &mut f.value, vars);
                }
            }
        }
        ui.add_space(6.0);
    }
    if let Some(i) = remove {
        rows.remove(i);
        changed = true;
    }
    if ui.add_sized([width, 28.0], egui::Button::new(t!("build-action-appwrite-add-filter")).frame(false)).clicked() {
        rows.push(BackendFilterRow::Read(BackendFilter {
            field: names.first().cloned().unwrap_or_else(|| default_field.to_string()),
            op: "=",
            value: String::new(),
        }));
        changed = true;
    }
    if changed {
        let text: Vec<String> = rows
            .iter()
            .map(|r| match r {
                BackendFilterRow::Read(f) => f.line(),
                BackendFilterRow::Unread(l) => l.clone(),
            })
            .collect();
        param(c, "filter", text.join("\n"));
    }
    ui.add_space(8.0);
    changed
}

enum AppwriteFilterRow {
    Read(AppwriteFilter),
    Unread(String),
}

/// One filter per row for Appwrite: field, operator, value (none for "is null" and "is not null").
fn appwrite_filters_ui(ui: &mut egui::Ui, c: &mut ActionCall, table: Option<&DataType>, vars: &[String]) -> bool {
    let names: Vec<String> = table.map(|t| t.fields.iter().map(|f| f.name.clone()).collect()).unwrap_or_default();
    let mut rows: Vec<AppwriteFilterRow> = c
        .get("filter")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            parse_appwrite_filter(l)
                .map(AppwriteFilterRow::Read)
                .unwrap_or_else(|| AppwriteFilterRow::Unread(l.to_string()))
        })
        .collect();
    let mut changed = false;
    let mut remove = None;
    label(ui, &t!("build-action-appwrite-filters"));
    let width = crate::action::flow_width(ui);
    for (i, row) in rows.iter_mut().enumerate() {
        match row {
            AppwriteFilterRow::Unread(line) => {
                ui.horizontal(|ui| {
                    changed |= ui.add_sized([width - 40.0, 28.0], egui::TextEdit::singleline(line)).changed();
                    if ui.small_button("✕").on_hover_text(t!("build-action-remove")).clicked() {
                        remove = Some(i);
                    }
                });
                ui.label(RichText::new(t!("build-action-appwrite-filter-unread")).color(hue(ui, Role::BuildStudioRed)).size(11.5));
            }
            AppwriteFilterRow::Read(f) => {
                ui.horizontal(|ui| {
                    if names.is_empty() {
                        changed |= ui.add_sized([width * 0.5 - 24.0, 28.0], egui::TextEdit::singleline(&mut f.field)).changed();
                    } else {
                        changed |= choice(ui, ("appwrite-filter-field", i), &mut f.field, &names, "", width * 0.5 - 24.0);
                    }
                    let before = f.op;
                    egui::ComboBox::from_id_salt(("appwrite-filter-op", i))
                        .selected_text(f.op)
                        .width(width * 0.5 - 24.0)
                        .show_ui(ui, |ui| {
                            for (op, _) in APPWRITE_OPERATORS {
                                ui.selectable_value(&mut f.op, op, op);
                            }
                        });
                    changed |= f.op != before;
                    if ui.small_button("✕").on_hover_text(t!("build-action-remove")).clicked() {
                        remove = Some(i);
                    }
                });
                if !f.op.starts_with("is ") {
                    changed |= value_field(ui, &mut f.value, vars);
                }
            }
        }
        ui.add_space(6.0);
    }
    if let Some(i) = remove {
        rows.remove(i);
        changed = true;
    }
    if ui.add_sized([width, 28.0], egui::Button::new(t!("build-action-appwrite-add-filter")).frame(false)).clicked() {
        rows.push(AppwriteFilterRow::Read(AppwriteFilter {
            field: names.first().cloned().unwrap_or_else(|| "field".to_string()),
            op: "=",
            value: String::new(),
        }));
        changed = true;
    }
    if changed {
        let text: Vec<String> = rows
            .iter()
            .map(|r| match r {
                AppwriteFilterRow::Read(f) => f.line(),
                AppwriteFilterRow::Unread(l) => l.clone(),
            })
            .collect();
        param(c, "filter", text.join("\n"));
    }
    ui.add_space(8.0);
    changed
}

fn firestore_ui(ui: &mut egui::Ui, c: &mut ActionCall, p: &Project, vars: &[String]) -> bool {
    let mut changed = false;
    let width = crate::action::flow_width(ui);
    if c.kind == "delete_document" {
        return text_row(ui, c, "document", &t!("build-action-firestore-document-ref"), vars);
    }
    let names: Vec<String> = p.collections.iter().map(|col| col.name.clone()).collect();
    match c.kind.as_str() {
        "create_document" => {
            label(ui, &t!("build-action-firestore-collection"));
            let mut collection = c.get("collection").to_string();
            if schema_picker_ui(
                ui,
                "firestore-create-collection",
                &mut collection,
                &names,
                &t!("build-action-choose"),
                &t!("build-action-firestore-no-collections"),
                vars,
                width,
            ) {
                param(c, "collection", collection.clone());
                changed = true;
            }
            ui.add_space(8.0);
            let schema = crate::action::export::collection(p, &collection).cloned();
            changed |= text_row(ui, c, "document_id", &t!("build-action-firestore-new-id"), vars);
            changed |= fields_ui(ui, c, "firestore", schema.as_ref(), vars);
        }
        "update_document" => {
            changed |= text_row(ui, c, "document", &t!("build-action-firestore-document-ref"), vars);
            label(ui, &t!("build-action-firestore-collection-typed"));
            let mut collection = c.get("collection").to_string();
            if schema_picker_ui(
                ui,
                "firestore-update-collection",
                &mut collection,
                &names,
                &t!("build-action-none"),
                &t!("build-action-firestore-no-collections"),
                vars,
                width,
            ) {
                param(c, "collection", collection.clone());
                changed = true;
            }
            ui.add_space(8.0);
            let schema = crate::action::export::collection(p, &collection).cloned();
            changed |= fields_ui(ui, c, "firestore", schema.as_ref(), vars);
        }
        "read_document" => {
            changed |= text_row(ui, c, "document", &t!("build-action-firestore-document-ref"), vars);
            label(ui, &t!("build-action-firestore-collection"));
            let mut collection = c.get("collection").to_string();
            if schema_picker_ui(
                ui,
                "firestore-read-collection",
                &mut collection,
                &names,
                &t!("build-action-none"),
                &t!("build-action-firestore-no-collections"),
                vars,
                width,
            ) {
                param(c, "collection", collection);
                changed = true;
            }
            ui.add_space(8.0);
        }
        _ => {
            label(ui, &t!("build-action-firestore-collection"));
            let mut collection = c.get("collection").to_string();
            if schema_picker_ui(
                ui,
                "firestore-query-collection",
                &mut collection,
                &names,
                &t!("build-action-choose"),
                &t!("build-action-firestore-no-collections"),
                vars,
                width,
            ) {
                param(c, "collection", collection.clone());
                changed = true;
            }
            ui.add_space(8.0);
            let schema = crate::action::export::collection(p, &collection).cloned();
            changed |= backend_filters_ui(
                ui,
                c,
                schema.as_ref(),
                vars,
                "firestore",
                &t!("build-action-appwrite-filters"),
                FIRESTORE_OPERATORS,
                "field",
            );
            changed |= order_ui(ui, c, "firestore-order", schema.as_ref());
            label(ui, &t!("build-action-appwrite-limit"));
            let mut limit = c.get("limit").to_string();
            if crate::action::flow_text(ui, &mut limit, "0").changed() {
                param(c, "limit", limit);
                changed = true;
            }
            ui.add_space(8.0);
            let mut single = c.get("single") == "true";
            if ui.checkbox(&mut single, t!("build-action-appwrite-single")).changed() {
                c.params.insert("single".into(), single.to_string());
                changed = true;
            }
        }
    }
    changed
}

fn supabase_ui(ui: &mut egui::Ui, c: &mut ActionCall, p: &Project, vars: &[String]) -> bool {
    let mut changed = false;
    let width = crate::action::flow_width(ui);
    if c.kind == "supabase_signed_url" {
        label(ui, &t!("build-action-supabase-bucket"));
        let default_bucket = supabase_setting::BUCKET.str(p).trim();
        let mut bucket = c.get("bucket").to_string();
        if value_field_hint(ui, &mut bucket, default_bucket, vars) {
            param(c, "bucket", bucket);
            changed = true;
        }
        if default_bucket.is_empty() {
            note(ui, &t!("build-action-supabase-no-default-bucket"));
        } else {
            note(ui, &t!("build-action-supabase-default-bucket", bucket = default_bucket));
        }
        ui.add_space(8.0);
        changed |= text_row(ui, c, "path", &t!("build-action-supabase-file-path"), vars);
        label(ui, &t!("build-action-supabase-expires-in"));
        let default_expiry = supabase_setting::SIGNED_EXPIRY.str(p).trim();
        let expiry_hint = if default_expiry.is_empty() { "3600" } else { default_expiry };
        let mut expires_in = c.get("expires_in").to_string();
        if value_field_hint(ui, &mut expires_in, expiry_hint, vars) {
            param(c, "expires_in", expires_in);
            changed = true;
        }
        ui.add_space(8.0);
        return changed;
    }
    let names: Vec<String> = p
        .data_types
        .iter()
        .filter(|t| t.folder == "Supabase")
        .map(|t| t.name.clone())
        .collect();
    label(ui, &t!("build-action-supabase-table"));
    let mut table_name = c.get("table").to_string();
    if schema_picker_ui(
        ui,
        "supabase-table",
        &mut table_name,
        &names,
        &t!("build-action-choose"),
        &t!("build-action-supabase-no-tables"),
        vars,
        width,
    ) {
        param(c, "table", table_name.clone());
        changed = true;
    }
    ui.add_space(8.0);
    let schema = crate::action::export::table(p, &table_name).cloned();
    match c.kind.as_str() {
        "insert_row" => {
            changed |= fields_ui(ui, c, "supabase", schema.as_ref(), vars);
        }
        "update_row" => {
            changed |= backend_filters_ui(
                ui,
                c,
                schema.as_ref(),
                vars,
                "supabase",
                &t!("build-action-supabase-matching-rows"),
                SUPABASE_OPERATORS,
                "id",
            );
            changed |= fields_ui(ui, c, "supabase", schema.as_ref(), vars);
        }
        "delete_row" => {
            changed |= backend_filters_ui(
                ui,
                c,
                schema.as_ref(),
                vars,
                "supabase",
                &t!("build-action-supabase-matching-rows"),
                SUPABASE_OPERATORS,
                "id",
            );
        }
        _ => {
            changed |= backend_filters_ui(
                ui,
                c,
                schema.as_ref(),
                vars,
                "supabase",
                &t!("build-action-appwrite-filters"),
                SUPABASE_OPERATORS,
                "id",
            );
            changed |= order_ui(ui, c, "supabase-order", schema.as_ref());
            label(ui, &t!("build-action-appwrite-limit"));
            let mut limit = c.get("limit").to_string();
            if crate::action::flow_text(ui, &mut limit, "0").changed() {
                param(c, "limit", limit);
                changed = true;
            }
            ui.add_space(8.0);
            let mut single = c.get("single") == "true";
            if ui.checkbox(&mut single, t!("build-action-supabase-single")).changed() {
                c.params.insert("single".into(), single.to_string());
                changed = true;
            }
        }
    }
    changed
}

fn appwrite_bucket_ui(ui: &mut egui::Ui, c: &mut ActionCall, p: &Project, vars: &[String], id: &str, width: f32) -> bool {
    let buckets: Vec<String> = appwrite::buckets(p)
        .iter()
        .filter_map(|b| b["$id"].as_str().map(str::to_string))
        .collect();
    label(ui, &t!("build-action-appwrite-bucket"));
    let mut bucket = c.get("bucket").to_string();
    let changed = if crate::core::bindings::bound(&bucket).is_some() || (buckets.is_empty() && !bucket.is_empty()) {
        value_field(ui, &mut bucket, vars)
    } else {
        choice(
            ui,
            id,
            &mut bucket,
            &buckets,
            &t!("build-action-appwrite-default-bucket", bucket = appwrite::bucket(p).as_str()),
            width,
        )
    };
    if changed {
        param(c, "bucket", bucket);
    }
    ui.add_space(8.0);
    changed
}

fn appwrite_ui(ui: &mut egui::Ui, c: &mut ActionCall, p: &Project, vars: &[String]) -> bool {
    let mut changed = false;
    let width = crate::action::flow_width(ui);
    match c.kind.as_str() {
        "appwrite_upload_file" => {
            changed |= appwrite_bucket_ui(ui, c, p, vars, "appwrite-upload-bucket", width);
            changed |= text_row(ui, c, "path", &t!("build-action-appwrite-path"), vars);
            return changed;
        }
        "appwrite_delete_file" => {
            changed |= appwrite_bucket_ui(ui, c, p, vars, "appwrite-delete-bucket", width);
            changed |= text_row(ui, c, "file_id", &t!("build-action-appwrite-file-id"), vars);
            return changed;
        }
        "appwrite_function_call" => {
            changed |= text_row(ui, c, "function_id", &t!("build-action-appwrite-function-id"), vars);
            label(ui, &t!("build-action-appwrite-function-body"));
            let mut body = c.get("body").to_string();
            if multiline_value_field(ui, &mut body, r#"{"key": "value"}"#, vars) {
                param(c, "body", body);
                changed = true;
            }
            ui.add_space(8.0);
            let mut is_async = c.get("async") == "true";
            if ui.checkbox(&mut is_async, t!("build-action-appwrite-async")).changed() {
                c.params.insert("async".into(), is_async.to_string());
                changed = true;
            }
            return changed;
        }
        _ => {}
    }
    let names: Vec<String> = appwrite::collections(p).map(|t| t.name.clone()).collect();
    label(ui, &t!("build-action-appwrite-collection"));
    let mut collection = c.get("collection").to_string();
    if choice(ui, "appwrite-collection", &mut collection, &names, &t!("build-action-choose"), width) {
        param(c, "collection", collection.clone());
        changed = true;
    }
    if names.is_empty() {
        note(ui, &t!("build-action-appwrite-no-collections"));
    }
    ui.add_space(8.0);
    let table = crate::action::export::appwrite_collection(p, &collection).cloned();
    match c.kind.as_str() {
        "appwrite_create_document" => {
            changed |= text_row(ui, c, "document_id", &t!("build-action-appwrite-new-id"), vars);
            changed |= fields_ui(ui, c, "appwrite", table.as_ref(), vars);
        }
        "appwrite_update_document" => {
            changed |= text_row(ui, c, "document", &t!("build-action-appwrite-document-id"), vars);
            changed |= fields_ui(ui, c, "appwrite", table.as_ref(), vars);
        }
        "appwrite_read_document" | "appwrite_delete_document" => {
            changed |= text_row(ui, c, "document", &t!("build-action-appwrite-document-id"), vars);
        }
        _ => {
            changed |= appwrite_filters_ui(ui, c, table.as_ref(), vars);
            changed |= order_ui(ui, c, "appwrite-order", table.as_ref());
            label(ui, &t!("build-action-appwrite-limit"));
            let mut limit = c.get("limit").to_string();
            if crate::action::flow_text(ui, &mut limit, "0").changed() {
                param(c, "limit", limit);
                changed = true;
            }
            ui.add_space(8.0);
            let mut single = c.get("single") == "true";
            if ui.checkbox(&mut single, t!("build-action-appwrite-single")).changed() {
                c.params.insert("single".into(), single.to_string());
                changed = true;
            }
        }
    }
    changed
}

fn sqlite_run_query_ui(ui: &mut egui::Ui, c: &mut ActionCall, p: &Project, vars: &[String]) -> bool {
    let mut changed = false;
    let width = crate::action::flow_width(ui);
    let mut names: Vec<String> = vec![];
    for key in [sqlite_setting::READ_QUERIES, sqlite_setting::UPDATE_QUERIES] {
        names.extend(
            key.load::<Vec<sqlite::SqlQuery>>(p)
                .into_iter()
                .map(|q| q.name)
                .filter(|n| !n.trim().is_empty()),
        );
    }
    label(ui, &t!("build-action-sqlite-run-query-label"));
    let mut name = c.get("query").to_string();
    if choice(ui, "sqlite-run-query", &mut name, &names, &t!("build-action-choose"), width) {
        param(c, "query", name.clone());
        changed = true;
    }
    if names.is_empty() {
        note(ui, &t!("build-action-sqlite-no-queries"));
    }
    if !sqlite::exported(p) {
        note(ui, sqlite::ERROR_OFF);
    }
    ui.add_space(8.0);
    if let Some((q, read)) = sqlite::named_query(p, &name) {
        note(ui, &if read { t!("build-action-sqlite-read") } else { t!("build-action-sqlite-update") });
        ui.add_space(4.0);
        for r in &q.variables {
            let (var, ty, list, nullable) = sqlite::row_of(r);
            if var.trim().is_empty() {
                continue;
            }
            let title = format!("{var} · {}{}{}", ty, if list { " []" } else { "" }, if nullable && !list { "?" } else { "" });
            changed |= text_row(ui, c, &format!("arg:{var}"), &title, vars);
        }
    }
    changed
}

fn sqlite_query_ui(ui: &mut egui::Ui, c: &mut ActionCall, p: &Project, vars: &[String]) -> bool {
    let mut changed = false;
    if !sqlite::exported(p) {
        note(ui, sqlite::ERROR_OFF);
        ui.add_space(4.0);
    }
    label(ui, &t!("build-action-sqlite-sql"));
    let mut sql = c.get("query").to_string();
    if multiline_value_field(ui, &mut sql, "SELECT * FROM items WHERE id = {{id}}", vars) {
        param(c, "query", sql.clone());
        changed = true;
    }
    if !vars.is_empty() {
        ui.add_space(4.0);
        note(ui, &t!("build-action-sqlite-insert-var"));
        ui.horizontal_wrapped(|ui| {
            for var in vars {
                if ui.small_button(format!("{{{{{var}}}}}")).clicked() {
                    insert_sql_var(&mut sql, var);
                    param(c, "query", sql.clone());
                    changed = true;
                }
            }
        });
    } else {
        ui.add_space(4.0);
        note(ui, &t!("build-action-sqlite-var-hint"));
    }
    if !sql.trim().is_empty() {
        ui.add_space(4.0);
        note(ui, &if sqlite::reads(&sql) { t!("build-action-sqlite-read") } else { t!("build-action-sqlite-update") });
    }
    ui.add_space(8.0);
    changed
}

fn push_ui(ui: &mut egui::Ui, c: &mut ActionCall, p: &Project, vars: &[String]) -> bool {
    let mut changed = false;
    let width = crate::action::flow_width(ui);
    let backend = crate::setting::app_setting::push::backend(p);
    note(ui, &format!("Push backend: {backend}"));
    if crate::action::export::push_export_mode(p).is_none() && !crate::setting::app_setting::push::onesignal_push_active(p) {
        ui.label(
            RichText::new("Enable and configure Push Notifications in Project Settings › Push Notifications.")
                .color(hue(ui, Role::BuildStudioRed))
                .size(11.5),
        );
    }
    ui.add_space(6.0);
    let default_topic = crate::core::project_setting::push::DEFAULT_TOPIC.get(p);
    match c.kind.as_str() {
        "trigger_push_notification" => {
            changed |= text_row(ui, c, "title", "Title", vars);
            changed |= text_row(ui, c, "message", "Message", vars);
            label(ui, "Page to open");
            let current_page = c.get("page").to_string();
            let selected = p
                .page(current_page.parse().unwrap_or(0))
                .map(|pg| pg.name.clone())
                .unwrap_or_else(|| "None".into());
            let mut next_page = current_page.clone();
            egui::ComboBox::from_id_salt("push-page")
                .selected_text(selected)
                .width(width)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut next_page, String::new(), "None");
                    for pg in &p.pages {
                        ui.selectable_value(&mut next_page, pg.id.to_string(), &pg.name);
                    }
                });
            if next_page != current_page {
                param(c, "page", next_page);
                changed = true;
            }
            ui.add_space(8.0);
            let users_label = if backend == "Firebase" {
                "Recipient user reference(s) (blank = all)"
            } else {
                "Recipient user ID(s) (blank = all)"
            };
            changed |= text_row(ui, c, "users", users_label, vars);
            changed |= text_row(ui, c, "image_url", "Image URL", vars);
            if crate::setting::app_setting::push::param_shown(p, "trigger_push_notification", "scheduled_time") {
                changed |= text_row(ui, c, "scheduled_time", "Scheduled Time", vars);
            }
        }
        "register_push_token" => {
            label(ui, "Topic (optional)");
            let mut topic = c.get("topic").to_string();
            let hint = if default_topic.trim().is_empty() { "e.g. announcements" } else { default_topic.trim() };
            if value_field_hint(ui, &mut topic, hint, vars) {
                param(c, "topic", topic);
                changed = true;
            }
            ui.add_space(8.0);
            let mut ask = c.get("ask_permission").trim() != "false";
            if ui.checkbox(&mut ask, "Ask notification permission").changed() {
                c.params.insert("ask_permission".into(), ask.to_string());
                changed = true;
            }
        }
        "unregister_push_token" => {
            note(ui, "Removes the current device push token from the active push backend.");
        }
        "subscribe_push_topic" | "unsubscribe_push_topic" => {
            label(ui, "Topic");
            let mut topic = c.get("topic").to_string();
            let hint = if default_topic.trim().is_empty() { "e.g. announcements" } else { default_topic.trim() };
            if value_field_hint(ui, &mut topic, hint, vars) {
                param(c, "topic", topic);
                changed = true;
            }
            ui.add_space(8.0);
        }
        "cancel_scheduled_push" => {
            changed |= text_row(ui, c, "notification_id", "Notification ID", vars);
        }
        _ => {}
    }
    changed
}

/// The dedicated editor for Firestore, Supabase, Appwrite, SQLite, and Push Notification actions, or `None` for other actions.
pub fn editor_ui(ui: &mut egui::Ui, c: &mut ActionCall, p: &Project, vars: &[String]) -> Option<bool> {
    match c.kind.as_str() {
        "create_document" | "read_document" | "update_document" | "delete_document" | "query_collection" => {
            Some(firestore_ui(ui, c, p, vars))
        }
        "insert_row" | "update_row" | "delete_row" | "query_rows" | "supabase_signed_url" => {
            Some(supabase_ui(ui, c, p, vars))
        }
        k if k.starts_with("appwrite_") => Some(appwrite_ui(ui, c, p, vars)),
        "sqlite_run_query" => Some(sqlite_run_query_ui(ui, c, p, vars)),
        "sqlite_query" => Some(sqlite_query_ui(ui, c, p, vars)),
        "trigger_push_notification"
        | "register_push_token"
        | "unregister_push_token"
        | "subscribe_push_topic"
        | "unsubscribe_push_topic"
        | "cancel_scheduled_push" => Some(push_ui(ui, c, p, vars)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_are_written_back_as_the_lines_the_export_reads() {
        let f = parse_appwrite_filter("title starts with 'Mi'").unwrap();
        assert_eq!(
            (f.field.as_str(), f.op, f.value.as_str(), f.line()),
            ("title", "starts with", "Mi", "title starts with Mi".to_string())
        );
        assert_eq!(parse_appwrite_filter("due is not null").unwrap().line(), "due is not null");
        assert_eq!(
            parse_appwrite_filter(&AppwriteFilter { field: "n".into(), op: ">=", value: "{{count}}".into() }.line())
                .unwrap()
                .value,
            "{{count}}"
        );
    }

    #[test]
    fn firestore_filters_parse_and_roundtrip_all_operators() {
        for (input, field, op, value, formatted) in [
            ("status == 'active'", "status", "=", "active", "status = active"),
            ("age>=18", "age", ">=", "18", "age >= 18"),
            ("price != 0", "price", "!=", "0", "price != 0"),
            ("tags array-contains news", "tags", "array-contains", "news", "tags array-contains news"),
            ("role in admin,editor", "role", "in", "admin,editor", "role in admin,editor"),
            ("state not-in deleted,archived", "state", "not-in", "deleted,archived", "state not-in deleted,archived"),
            ("deleted_at is null", "deleted_at", "is null", "", "deleted_at is null"),
            ("email IS NOT NULL", "email", "is not null", "", "email is not null"),
            ("owner = {{currentUser}}", "owner", "=", "{{currentUser}}", "owner = {{currentUser}}"),
        ] {
            let parsed = parse_firestore_filter(input).unwrap_or_else(|| panic!("failed to parse: {input}"));
            assert_eq!((parsed.field.as_str(), parsed.op, parsed.value.as_str()), (field, op, value));
            assert_eq!(parsed.line(), formatted);
            assert_eq!(parse_firestore_filter(&parsed.line()).unwrap(), parsed);
        }
        assert!(parse_firestore_filter("status like %a%").is_none());
        assert!(parse_firestore_filter("deleted_at is null extra").is_none());
        assert!(parse_firestore_filter("").is_none());
    }

    #[test]
    fn supabase_filters_parse_and_roundtrip_all_operators() {
        for (input, field, op, value, formatted) in [
            ("id = 42", "id", "=", "42", "id = 42"),
            ("score<=100", "score", "<=", "100", "score <= 100"),
            ("name like '%foo%'", "name", "like", "%foo%", "name like %foo%"),
            ("name ILIKE %john%", "name", "ilike", "%john%", "name ilike %john%"),
            ("tags contains rust", "tags", "contains", "rust", "tags contains rust"),
            ("status in open,pending", "status", "in", "open,pending", "status in open,pending"),
            ("archived_at is null", "archived_at", "is null", "", "archived_at is null"),
            ("verified_at is not null", "verified_at", "is not null", "", "verified_at is not null"),
        ] {
            let parsed = parse_supabase_filter(input).unwrap_or_else(|| panic!("failed to parse: {input}"));
            assert_eq!((parsed.field.as_str(), parsed.op, parsed.value.as_str()), (field, op, value));
            assert_eq!(parsed.line(), formatted);
            assert_eq!(parse_supabase_filter(&parsed.line()).unwrap(), parsed);
        }
        assert!(parse_supabase_filter("tags array-contains news").is_none());
        assert!(parse_supabase_filter("{{var}} = 1").is_none());
    }

    #[test]
    fn order_and_sqlite_var_helpers_format_cleanly() {
        assert_eq!(parse_order(""), (String::new(), false));
        assert_eq!(parse_order("created_at"), ("created_at".into(), false));
        assert_eq!(parse_order("created_at DESC"), ("created_at".into(), true));
        assert_eq!(format_order("created_at", false), "created_at asc");
        assert_eq!(format_order("created_at", true), "created_at desc");
        assert_eq!(format_order("", true), "");

        let mut sql = "SELECT * FROM items WHERE id =".to_string();
        insert_sql_var(&mut sql, "itemId");
        assert_eq!(sql, "SELECT * FROM items WHERE id ={{itemId}}");
        let mut sql2 = "SELECT * FROM items WHERE name LIKE".to_string();
        insert_sql_var(&mut sql2, "query");
        assert_eq!(sql2, "SELECT * FROM items WHERE name LIKE {{query}}");
        let mut empty = String::new();
        insert_sql_var(&mut empty, "v");
        assert_eq!(empty, "{{v}}");
    }
}
