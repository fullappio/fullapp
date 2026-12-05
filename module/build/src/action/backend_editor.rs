//! Éditeurs des actions Appwrite et SQLite : collections, buckets et requêtes choisis dans des listes (ceux du schéma
//! importé et des réglages), champs et filtres édités ligne à ligne (champ, opérateur, valeur), toujours enregistrés
//! dans les mêmes paramètres texte (`fields` : `nom: valeur`, `filter` : `champ opérateur valeur`).

use crate::action::export::{field_lines, parse_appwrite_filter, AppwriteFilter, APPWRITE_OPERATORS};
use crate::core::model::*;
use crate::setting::integration::{appwrite, sqlite};
use egui::RichText;
use fullapp_i18n::t;
use fullapp_theme::{color as hue, Role};

fn label(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).color(hue(ui, Role::TextMuted)).size(12.0));
    ui.add_space(4.0);
}

fn note(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).color(hue(ui, Role::TextMuted)).size(11.5));
}

fn value_field(ui: &mut egui::Ui, value: &mut String, vars: &[String]) -> bool {
    crate::action::flow_text_with_vars(ui, value, "", true, |ui| {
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
    let shown = if value.is_empty() { none.to_string() } else if names.contains(value) { value.clone() } else { t!("build-action-not-found", name = value.as_str()) };
    egui::ComboBox::from_id_salt(id).selected_text(shown).width(width).show_ui(ui, |ui| {
        if !none.is_empty() { ui.selectable_value(value, String::new(), none); }
        for n in names { ui.selectable_value(value, n.clone(), n); }
    });
    *value != before
}

fn param(c: &mut ActionCall, key: &str, value: String) {
    if value.is_empty() { c.params.remove(key); } else { c.params.insert(key.into(), value); }
}

fn text_row(ui: &mut egui::Ui, c: &mut ActionCall, key: &str, title: &str, vars: &[String]) -> bool {
    label(ui, title);
    let mut v = c.get(key).to_string();
    let changed = value_field(ui, &mut v, vars);
    if changed { param(c, key, v); }
    ui.add_space(8.0);
    changed
}

/// `nom: valeur` per line, one row per field: the field from the collection, its value typed or bound.
fn fields_ui(ui: &mut egui::Ui, c: &mut ActionCall, table: Option<&DataType>, vars: &[String]) -> bool {
    let names: Vec<String> = table.map(|t| t.fields.iter().map(|f| f.name.clone()).collect()).unwrap_or_default();
    let mut rows = field_lines(c.get("fields"));
    let mut changed = false;
    let mut remove = None;
    label(ui, &t!("build-action-appwrite-fields"));
    let width = crate::action::flow_width(ui);
    for (i, (field, value)) in rows.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            if names.is_empty() { changed |= ui.add_sized([width - 40.0, 28.0], egui::TextEdit::singleline(field)).changed(); }
            else { changed |= choice(ui, ("appwrite-field", i), field, &names, "", width - 40.0); }
            if ui.small_button("✕").on_hover_text(t!("build-action-remove")).clicked() { remove = Some(i); }
        });
        if let Some(f) = table.and_then(|t| t.fields.iter().find(|f| f.name == *field)) {
            note(ui, &format!("{}{}", f.ty.label(), if f.is_list { " []" } else { "" }));
        }
        changed |= value_field(ui, value, vars);
        ui.add_space(6.0);
    }
    if let Some(i) = remove { rows.remove(i); changed = true; }
    if ui.add_sized([width, 28.0], egui::Button::new(t!("build-action-add-field")).frame(false)).clicked() {
        let next = names.iter().find(|n| !rows.iter().any(|(f, _)| f == *n)).cloned().unwrap_or_default();
        rows.push((next, String::new()));
        changed = true;
    }
    if changed {
        let text: Vec<String> = rows.iter().filter(|(f, _)| !f.trim().is_empty()).map(|(f, v)| format!("{}: {v}", f.trim())).collect();
        param(c, "fields", text.join("\n"));
    }
    ui.add_space(8.0);
    changed
}

enum FilterRow { Read(AppwriteFilter), Unread(String) }

/// One filter per row: field, operator, value (none for « is null » and « is not null »).
fn filters_ui(ui: &mut egui::Ui, c: &mut ActionCall, table: Option<&DataType>, vars: &[String]) -> bool {
    let names: Vec<String> = table.map(|t| t.fields.iter().map(|f| f.name.clone()).collect()).unwrap_or_default();
    let mut rows: Vec<FilterRow> = c.get("filter").lines().filter(|l| !l.trim().is_empty())
        .map(|l| parse_appwrite_filter(l).map(FilterRow::Read).unwrap_or_else(|| FilterRow::Unread(l.to_string()))).collect();
    let mut changed = false;
    let mut remove = None;
    label(ui, &t!("build-action-appwrite-filters"));
    let width = crate::action::flow_width(ui);
    for (i, row) in rows.iter_mut().enumerate() {
        match row {
            FilterRow::Unread(line) => {
                ui.horizontal(|ui| {
                    changed |= ui.add_sized([width - 40.0, 28.0], egui::TextEdit::singleline(line)).changed();
                    if ui.small_button("✕").clicked() { remove = Some(i); }
                });
                ui.label(RichText::new(t!("build-action-appwrite-filter-unread")).color(hue(ui, Role::BuildStudioRed)).size(11.5));
            }
            FilterRow::Read(f) => {
                ui.horizontal(|ui| {
                    if names.is_empty() { changed |= ui.add_sized([width * 0.5 - 24.0, 28.0], egui::TextEdit::singleline(&mut f.field)).changed(); }
                    else { changed |= choice(ui, ("appwrite-filter-field", i), &mut f.field, &names, "", width * 0.5 - 24.0); }
                    let before = f.op;
                    egui::ComboBox::from_id_salt(("appwrite-filter-op", i)).selected_text(f.op).width(width * 0.5 - 24.0).show_ui(ui, |ui| {
                        for (op, _) in APPWRITE_OPERATORS { ui.selectable_value(&mut f.op, op, op); }
                    });
                    changed |= f.op != before;
                    if ui.small_button("✕").on_hover_text(t!("build-action-remove")).clicked() { remove = Some(i); }
                });
                if !f.op.starts_with("is ") { changed |= value_field(ui, &mut f.value, vars); }
            }
        }
        ui.add_space(6.0);
    }
    if let Some(i) = remove { rows.remove(i); changed = true; }
    if ui.add_sized([width, 28.0], egui::Button::new(t!("build-action-appwrite-add-filter")).frame(false)).clicked() {
        rows.push(FilterRow::Read(AppwriteFilter { field: names.first().cloned().unwrap_or_default(), op: "=", value: String::new() }));
        changed = true;
    }
    if changed {
        let text: Vec<String> = rows.iter().map(|r| match r { FilterRow::Read(f) => f.line(), FilterRow::Unread(l) => l.clone() }).collect();
        param(c, "filter", text.join("\n"));
    }
    ui.add_space(8.0);
    changed
}

fn appwrite_ui(ui: &mut egui::Ui, c: &mut ActionCall, p: &Project, vars: &[String]) -> bool {
    let mut changed = false;
    let width = crate::action::flow_width(ui);
    if c.kind == "appwrite_upload_file" {
        let buckets: Vec<String> = appwrite::buckets(p).iter().filter_map(|b| b["$id"].as_str().map(str::to_string)).collect();
        label(ui, &t!("build-action-appwrite-bucket"));
        let mut bucket = c.get("bucket").to_string();
        if crate::core::bindings::bound(&bucket).is_some() || (buckets.is_empty() && !bucket.is_empty()) {
            changed |= value_field(ui, &mut bucket, vars);
        } else {
            changed |= choice(ui, "appwrite-bucket", &mut bucket, &buckets, &t!("build-action-appwrite-default-bucket", bucket = appwrite::bucket(p).as_str()), width);
        }
        if changed { param(c, "bucket", bucket); }
        ui.add_space(8.0);
        changed |= text_row(ui, c, "path", &t!("build-action-appwrite-path"), vars);
        return changed;
    }
    let names: Vec<String> = appwrite::collections(p).map(|t| t.name.clone()).collect();
    label(ui, &t!("build-action-appwrite-collection"));
    let mut collection = c.get("collection").to_string();
    if choice(ui, "appwrite-collection", &mut collection, &names, &t!("build-action-choose"), width) {
        param(c, "collection", collection.clone());
        changed = true;
    }
    if names.is_empty() { note(ui, &t!("build-action-appwrite-no-collections")); }
    ui.add_space(8.0);
    let table = crate::action::export::appwrite_collection(p, &collection).cloned();
    match c.kind.as_str() {
        "appwrite_create_document" => {
            changed |= text_row(ui, c, "document_id", &t!("build-action-appwrite-new-id"), vars);
            changed |= fields_ui(ui, c, table.as_ref(), vars);
        }
        "appwrite_update_document" => {
            changed |= text_row(ui, c, "document", &t!("build-action-appwrite-document-id"), vars);
            changed |= fields_ui(ui, c, table.as_ref(), vars);
        }
        "appwrite_read_document" | "appwrite_delete_document" => {
            changed |= text_row(ui, c, "document", &t!("build-action-appwrite-document-id"), vars);
        }
        _ => {
            changed |= filters_ui(ui, c, table.as_ref(), vars);
            label(ui, &t!("build-action-appwrite-limit"));
            let mut limit = c.get("limit").to_string();
            if crate::action::flow_text(ui, &mut limit, "0").changed() { param(c, "limit", limit); changed = true; }
            ui.add_space(8.0);
            let mut single = c.get("single") == "true";
            if ui.checkbox(&mut single, t!("build-action-appwrite-single")).changed() { c.params.insert("single".into(), single.to_string()); changed = true; }
        }
    }
    changed
}

fn sqlite_ui(ui: &mut egui::Ui, c: &mut ActionCall, p: &Project, vars: &[String]) -> bool {
    let mut changed = false;
    let width = crate::action::flow_width(ui);
    let mut names: Vec<String> = vec![];
    for key in [crate::core::project_setting::sqlite::READ_QUERIES, crate::core::project_setting::sqlite::UPDATE_QUERIES] {
        names.extend(key.load::<Vec<sqlite::SqlQuery>>(p).into_iter().map(|q| q.name).filter(|n| !n.trim().is_empty()));
    }
    label(ui, &t!("build-action-sqlite-query"));
    let mut name = c.get("query").to_string();
    if choice(ui, "sqlite-run-query", &mut name, &names, &t!("build-action-choose"), width) { param(c, "query", name.clone()); changed = true; }
    if names.is_empty() { note(ui, &t!("build-action-sqlite-no-queries")); }
    if !crate::setting::integration::sqlite::exported(p) { note(ui, sqlite::ERROR_OFF); }
    ui.add_space(8.0);
    if let Some((q, read)) = sqlite::named_query(p, &name) {
        note(ui, &if read { t!("build-action-sqlite-read") } else { t!("build-action-sqlite-update") });
        ui.add_space(4.0);
        for r in &q.variables {
            let (var, ty, list, nullable) = sqlite::row_of(r);
            if var.trim().is_empty() { continue; }
            let title = format!("{var} · {}{}{}", ty, if list { " []" } else { "" }, if nullable && !list { "?" } else { "" });
            changed |= text_row(ui, c, &format!("arg:{var}"), &title, vars);
        }
    }
    changed
}

/// The editor of an Appwrite or SQLite action, or `None` for the other actions.
pub fn editor_ui(ui: &mut egui::Ui, c: &mut ActionCall, p: &Project, vars: &[String]) -> Option<bool> {
    match c.kind.as_str() {
        k if k.starts_with("appwrite_") => Some(appwrite_ui(ui, c, p, vars)),
        "sqlite_run_query" => Some(sqlite_ui(ui, c, p, vars)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_are_written_back_as_the_lines_the_export_reads() {
        let f = parse_appwrite_filter("title starts with 'Mi'").unwrap();
        assert_eq!((f.field.as_str(), f.op, f.value.as_str(), f.line()), ("title", "starts with", "Mi", "title starts with Mi".to_string()));
        assert_eq!(parse_appwrite_filter("due is not null").unwrap().line(), "due is not null");
        assert_eq!(parse_appwrite_filter(&AppwriteFilter { field: "n".into(), op: ">=", value: "{{count}}".into() }.line()).unwrap().value, "{{count}}");
    }
}
