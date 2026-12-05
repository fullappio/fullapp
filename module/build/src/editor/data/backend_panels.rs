use crate::editor::data::backend::{
    act, act_msg, code_box, column_to_var, connect_of, danger_tool_btn, db_scope, empty_line,
    error_box, fetch, generation, infer_mime, json_output_box, known_tables, list, listed,
    loading, notice, open_settings, pair_form, refresh, title, tool_btn, AsyncJob, ColumnDraft,
    ConfirmTarget, CreateTableDraft, Edit, FuncEditorState, FuncInvokeState, NewBucketDraft, View,
    APPWRITE_RUNTIMES, COL_TYPES, FIREBASE_RUNTIMES,
};
use crate::setting::integration::admin::{self, Column, FunctionSpec, Item, Kind, Row, Table, TableSchema};
use crate::studio::*;
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use fullapp_ui::control::{self as kit, icon};
use serde_json::{Map, Value};
use std::sync::Arc;

const DEFAULT_RULES: &str = "rules_version = '2';\nservice cloud.firestore {\n  match /databases/{database}/documents {\n    match /{document=**} {\n      allow read, write: if request.auth != null;\n    }\n  }\n}";

fn starter_code(kind: Kind, runtime: &str) -> String {
    match kind {
        Kind::Supabase => "Deno.serve(async (req) => {\n  const { name } = await req.json().catch(() => ({ name: \"world\" }));\n  return new Response(\n    JSON.stringify({ message: `Hello ${name}!` }),\n    { headers: { \"Content-Type\": \"application/json\" } },\n  );\n});\n".into(),
        Kind::Appwrite => match runtime {
            r if r.starts_with("python") => "def main(context):\n    return context.res.json({\"ok\": True})\n".into(),
            r if r.starts_with("dart") => "import 'dart:async';\n\nFuture<dynamic> main(final context) async {\n  return context.res.json({'ok': true});\n}\n".into(),
            _ => "export default async ({ req, res }) => {\n  return res.json({ ok: true });\n};\n".into(),
        },
        Kind::Firebase => "const { onRequest } = require(\"firebase-functions/v2/https\");\n\nexports.helloWorld = onRequest((req, res) => {\n  res.json({ ok: true });\n});\n".into(),
        Kind::Sqlite => String::new(),
    }
}

fn is_collection_kind(kind: Kind) -> bool {
    matches!(kind, Kind::Firebase | Kind::Appwrite)
}

fn card_frame_start(ui: &mut Ui) -> (egui::layers::ShapeIdx, f32, f32, f32) {
    let bg = ui.painter().add(egui::Shape::Noop);
    let left = ui.cursor().left();
    let width = ui.available_width();
    let top = ui.cursor().top();
    ui.add_space(14.0);
    (bg, left, width, top)
}

fn card_frame_end(ui: &mut Ui, bg: egui::layers::ShapeIdx, left: f32, width: f32, top: f32) {
    ui.add_space(14.0);
    let bottom = ui.cursor().top();
    let rect = Rect::from_min_max(pos2(left, top), pos2(left + width, bottom));
    ui.painter().set(
        bg,
        egui::Shape::rect_stroke(rect, 8, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside),
    );
    kit::space(ui, 16.0);
}

pub(crate) fn database(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind) {
    if let Some((id, name)) = v.table.clone() {
        if v.edit.is_some() { return edit_row(app, ui, v, kind, &id, &name); }
        return records(app, ui, v, kind, &id, &name);
    }
    let r = title(ui, &t!("build-backend-database"), &t!("build-backend-database-help"));
    let mut rx = r.right();
    let top = r.top() + 4.0;

    let create_label = if is_collection_kind(kind) {
        t!("build-data-create-collection")
    } else {
        t!("build-backend-create-table")
    };
    if tool_btn(ui, &mut rx, top, icon::PLUS, &create_label, "new-table", v.create_table.is_some()) {
        if v.create_table.is_some() {
            v.create_table = None;
        } else {
            v.create_table = Some(CreateTableDraft {
                name: String::new(),
                columns: vec![ColumnDraft { name: "name".into(), ty_idx: 0, required: false }],
            });
            v.sql_open = false;
            v.rules_open = false;
        }
    }
    if matches!(kind, Kind::Supabase | Kind::Sqlite) {
        if tool_btn(ui, &mut rx, top, icon::PLAY, &t!("build-backend-sql-console"), "sql-console", v.sql_open) {
            v.sql_open = !v.sql_open;
            if v.sql_open { v.create_table = None; }
        }
    }
    if kind == Kind::Firebase {
        if tool_btn(ui, &mut rx, top, icon::SHIELD_CHECK, &t!("build-backend-security-rules"), "security-rules", v.rules_open) {
            v.rules_open = !v.rules_open;
            if v.rules_open { v.create_table = None; }
        }
    }

    if v.create_table.is_some() {
        create_table_panel(app, ui, v, kind);
    }
    if v.sql_open && matches!(kind, Kind::Supabase | Kind::Sqlite) {
        sql_console_panel(app, ui, v, kind);
    }
    if v.rules_open && kind == Kind::Firebase {
        rules_panel(app, ui, v);
    }

    let known = known_tables(app, kind);
    let connect = || connect_of(app, kind);
    let k2 = known.clone();
    let result = fetch(ui.ctx(), format!("{}-tables", kind.name()), move || {
        let c = connect();
        move || c()?.tables(&k2)
    });
    let tables: Vec<Table> = match result {
        None => { loading(ui); known.iter().map(|n| Table { id: n.clone(), name: n.clone(), count: None }).collect() }
        Some(Ok(t)) => t,
        Some(Err(e)) => { notice(app, ui, kind, &e); known.iter().map(|n| Table { id: n.clone(), name: n.clone(), count: None }).collect() }
    };
    if tables.is_empty() {
        empty_line(ui, &t!("build-backend-no-tables"));
        return;
    }
    let width = ui.available_width();
    let columns = if width > 900.0 { 3 } else if width > 560.0 { 2 } else { 1 };
    let w = (width - 12.0 * (columns as f32 - 1.0)) / columns as f32;
    for chunk in tables.chunks(columns) {
        let r = kit::row(ui, 40.0);
        for (i, t) in chunk.iter().enumerate() {
            let c = Rect::from_min_size(pos2(r.left() + (w + 12.0) * i as f32, r.top()), vec2(w, 40.0));
            let hit = ui.interact(c, Id::new(("backend-table", kind.name(), &t.id)), Sense::click());
            ui.painter().rect(c, 6, if hit.hovered() { color(ui, Role::BuildLeftRowHovered) } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::FormFieldEdge)), StrokeKind::Inside);
            kit::glyph(ui, pos2(c.left() + 18.0, c.center().y), icon::DATABASE, 13.0, color(ui, Role::FormTextMuted));
            kit::text(ui, pos2(c.left() + 36.0, c.center().y), Align2::LEFT_CENTER, &t.name, egui::FontId::monospace(12.5), color(ui, Role::FormText));
            let count = t.count.map(|n| if n == 1 { t!("build-backend-row") } else { let n = n.to_string(); t!("build-backend-rows", count = n.as_str()) }).unwrap_or_else(|| "—".into());
            kit::text(ui, pos2(c.right() - 14.0, c.center().y), Align2::RIGHT_CENTER, &count, egui::FontId::monospace(11.5), color(ui, Role::FormTextMuted));
            if hit.clicked() {
                v.table = Some((t.id.clone(), t.name.clone()));
                v.schema = false;
                v.alter_col = ColumnDraft::default();
            }
        }
        kit::space(ui, 10.0);
    }
}

fn create_table_panel(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind) {
    let Some(mut draft) = v.create_table.take() else { return };
    let (bg, left, width, top) = card_frame_start(ui);
    let pad = 16.0;
    let heading = if is_collection_kind(kind) { t!("build-data-create-collection") } else { t!("build-backend-create-table") };
    let r = kit::row(ui, 24.0);
    kit::text(ui, pos2(r.left() + pad, r.center().y), Align2::LEFT_CENTER, &heading, kit::semibold(14.0), color(ui, Role::FormText));
    kit::space(ui, 10.0);

    let r = kit::row(ui, 34.0);
    let name_hint = if is_collection_kind(kind) { t!("build-backend-collection-name") } else { t!("build-backend-table-name") };
    let nf = Rect::from_min_size(pos2(r.left() + pad, r.top()), vec2((r.width() - pad * 2.0).min(360.0), 32.0));
    let nfid = Id::new(("backend-create-table-name", kind.name()));
    kit::field_frame(ui, nf, ui.memory(|m| m.has_focus(nfid)), kit::Border::Normal);
    kit::line_edit(ui, nf, nfid, &mut draft.name, Some(&name_hint), (10, 10), false);
    kit::space(ui, 12.0);

    let r = kit::row(ui, 20.0);
    kit::text(ui, pos2(r.left() + pad, r.center().y), Align2::LEFT_CENTER, &t!("build-backend-columns"), kit::semibold(kit::NOTE), color(ui, Role::FormTextMuted));
    kit::space(ui, 6.0);

    let mut remove_idx = None;
    for (i, col) in draft.columns.iter_mut().enumerate() {
        let r = kit::row(ui, 36.0);
        let avail = (r.width() - pad * 2.0).max(320.0);
        let name_w = (avail - 260.0).clamp(140.0, 260.0);
        let cf = Rect::from_min_size(pos2(r.left() + pad, r.top() + 2.0), vec2(name_w, 32.0));
        let cfid = Id::new(("backend-create-col-name", kind.name(), i));
        kit::field_frame(ui, cf, ui.memory(|m| m.has_focus(cfid)), kit::Border::Normal);
        kit::line_edit(ui, cf, cfid, &mut col.name, Some(&t!("build-backend-column-name")), (10, 10), false);

        let tf = Rect::from_min_size(pos2(cf.right() + 10.0, cf.top()), vec2(120.0, 32.0));
        if let Some(picked) = kit::select(ui, tf, Id::new(("backend-create-col-type", kind.name(), i)), col.ty_idx, &COL_TYPES) {
            col.ty_idx = picked;
        }

        let (_, toggled) = kit::checkbox(
            ui,
            tf.right() + 14.0,
            cf.center().y,
            Id::new(("backend-create-col-req", kind.name(), i)),
            &t!("build-backend-required"),
            kit::regular(kit::BODY),
            color(ui, Role::FormText),
            col.required,
        );
        if let Some(val) = toggled { col.required = val; }

        let bin = Rect::from_center_size(pos2(r.right() - pad - 14.0, cf.center().y), vec2(26.0, 26.0));
        let hit = ui.interact(bin, Id::new(("backend-create-col-del", kind.name(), i)), Sense::click());
        kit::glyph(ui, bin.center(), icon::TRASH, 13.0, color(ui, if hit.hovered() { Role::ErrorText } else { Role::FormTextMuted }));
        if hit.clicked() { remove_idx = Some(i); }
    }
    if let Some(i) = remove_idx { draft.columns.remove(i); }

    kit::space(ui, 8.0);
    let r = kit::row(ui, 32.0);
    let add_b = Rect::from_min_size(pos2(r.left() + pad, r.top()), vec2(140.0, 30.0));
    if kit::secondary(ui, add_b, &t!("build-backend-add-column"), ("backend-create-add-col", kind.name())).clicked() {
        draft.columns.push(ColumnDraft::default());
    }

    let ok_w = 100.0;
    let cancel_w = 84.0;
    let ok_r = Rect::from_min_size(pos2(r.right() - pad - ok_w, r.top()), vec2(ok_w, 32.0));
    let cancel_r = Rect::from_min_size(pos2(ok_r.left() - cancel_w - 8.0, r.top()), vec2(cancel_w, 32.0));
    let ready = !draft.name.trim().is_empty();
    let mut keep = true;
    if kit::primary(ui, ok_r, None, &t!("build-backend-create"), ready, ("backend-create-table-ok", kind.name())).clicked() && ready {
        let table_name = draft.name.trim().to_string();
        let cols: Vec<Column> = draft.columns.iter()
            .filter(|c| !c.name.trim().is_empty())
            .map(|c| Column {
                name: c.name.trim().to_string(),
                ty: COL_TYPES[c.ty_idx.min(COL_TYPES.len() - 1)].to_string(),
                required: c.required,
                is_list: false,
                default: None,
            })
            .collect();
        let vars: Vec<crate::core::model::Variable> = cols.iter().map(column_to_var).collect();
        match kind {
            Kind::Firebase => {
                if !app.project.collections.iter().any(|c| c.name == table_name) {
                    app.project.setup().collections.push(crate::core::model::DataType {
                        name: table_name.clone(),
                        fields: vars,
                        folder: String::new(),
                    });
                }
            }
            Kind::Supabase => {
                if !app.project.data_types.iter().any(|d| d.folder == "Supabase" && d.name == table_name) {
                    app.project.setup().data_types.push(crate::core::model::DataType {
                        name: table_name.clone(),
                        fields: vars,
                        folder: "Supabase".into(),
                    });
                }
            }
            Kind::Appwrite => {
                if !app.project.data_types.iter().any(|d| d.folder == "Appwrite" && d.name == table_name) {
                    app.project.setup().data_types.push(crate::core::model::DataType {
                        name: table_name.clone(),
                        fields: vars,
                        folder: "Appwrite".into(),
                    });
                }
            }
            Kind::Sqlite => {}
        }
        let scope = db_scope(&app.project, kind);
        let done = if is_collection_kind(kind) { t!("build-backend-collection-created") } else { t!("build-backend-table-created") };
        act(app, ui.ctx(), kind, done, move |c| c.create_table(&table_name, &cols, scope.as_deref()).map(|_| ()));
        keep = false;
    } else if kit::secondary(ui, cancel_r, &t!("cancel"), ("backend-create-table-cancel", kind.name())).clicked() {
        keep = false;
    }
    card_frame_end(ui, bg, left, width, top);
    if keep { v.create_table = Some(draft); }
}

fn sql_console_panel(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind) {
    let job_id = Id::new(("backend-sql-job", kind.name()));
    let mut job: AsyncJob<Value> = ui.ctx().data(|d| d.get_temp(job_id)).unwrap_or_default();
    if job.running {
        if let Some(res) = job.slot.lock().unwrap().take() {
            job.running = false;
            job.output = Some(res);
        } else {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
        }
    }

    let (bg, left, width, top) = card_frame_start(ui);
    let pad = 16.0;
    let r = kit::row(ui, 24.0);
    kit::text(ui, pos2(r.left() + pad, r.center().y), Align2::LEFT_CENTER, &t!("build-backend-sql-console"), kit::semibold(14.0), color(ui, Role::FormText));
    kit::space(ui, 8.0);

    ui.horizontal(|ui| {
        ui.add_space(pad);
        let inner_w = (ui.available_width() - pad).max(160.0);
        ui.allocate_ui_with_layout(vec2(inner_w, 124.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            code_box(ui, Id::new(("backend-sql-edit", kind.name())), &mut v.sql_query, &t!("build-backend-sql-hint"), 120.0);
        });
    });
    kit::space(ui, 10.0);

    let r = kit::row(ui, 32.0);
    let ready = !v.sql_query.trim().is_empty() && !job.running;
    let run_r = Rect::from_min_size(pos2(r.left() + pad, r.top()), vec2(116.0, 32.0));
    if kit::primary(ui, run_r, Some(icon::PLAY), &t!("build-backend-run-sql"), ready, ("backend-sql-run", kind.name())).clicked() && ready {
        let slot = Arc::default();
        job.slot = Arc::clone(&slot);
        job.running = true;
        job.output = None;
        let connect = connect_of(app, kind);
        let sql = v.sql_query.clone();
        let ctx = ui.ctx().clone();
        std::thread::spawn(move || {
            let res = connect().and_then(|c| c.run_sql(&sql));
            *slot.lock().unwrap() = Some(res);
            refresh();
            ctx.request_repaint();
        });
    }
    let clear_r = Rect::from_min_size(pos2(run_r.right() + 8.0, r.top()), vec2(84.0, 32.0));
    if kit::secondary(ui, clear_r, &t!("build-backend-clear"), ("backend-sql-clear", kind.name())).clicked() {
        v.sql_query.clear();
        job.output = None;
    }
    if job.running {
        kit::text(ui, pos2(clear_r.right() + 14.0, r.center().y), Align2::LEFT_CENTER, &t!("build-backend-running"), kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
    }

    if let Some(output) = &job.output {
        kit::space(ui, 12.0);
        match output {
            Ok(val) => {
                let rows = val.as_array().map(|a| a.len()).or_else(|| val.get("rows").and_then(Value::as_array).map(|a| a.len()));
                let summary = match rows {
                    Some(n) => {
                        let c = n.to_string();
                        t!("build-backend-sql-rows", count = c.as_str())
                    }
                    None => t!("build-backend-sql-ok"),
                };
                let pretty = serde_json::to_string_pretty(val).unwrap_or_else(|_| val.to_string());
                let r = kit::row(ui, 26.0);
                kit::glyph(ui, pos2(r.left() + pad + 6.0, r.center().y), icon::CIRCLE_CHECK, 13.0, color(ui, Role::SuccessMuted));
                kit::text(ui, pos2(r.left() + pad + 22.0, r.center().y), Align2::LEFT_CENTER, &summary, kit::semibold(kit::NOTE), color(ui, Role::FormText));
                let copy_r = Rect::from_min_size(pos2(r.right() - pad - 74.0, r.top()), vec2(74.0, 24.0));
                if kit::secondary(ui, copy_r, &t!("build-backend-copy"), ("backend-sql-copy", kind.name())).clicked() {
                    ui.ctx().copy_text(pretty.clone());
                    kit::show_toast(ui.ctx(), &t!("build-backend-copied"));
                }
                kit::space(ui, 6.0);
                ui.horizontal(|ui| {
                    ui.add_space(pad);
                    let inner_w = (ui.available_width() - pad).max(160.0);
                    ui.allocate_ui_with_layout(vec2(inner_w, 184.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        json_output_box(ui, Id::new(("backend-sql-out", kind.name())), &pretty, 180.0);
                    });
                });
            }
            Err(err) => {
                ui.horizontal(|ui| {
                    ui.add_space(pad);
                    let inner_w = (ui.available_width() - pad).max(160.0);
                    ui.allocate_ui_with_layout(vec2(inner_w, 60.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        error_box(ui, err);
                    });
                });
            }
        }
    }

    card_frame_end(ui, bg, left, width, top);
    ui.ctx().data_mut(|d| d.insert_temp(job_id, job));
}

fn rules_panel(app: &mut FlowApp, ui: &mut Ui, v: &mut View) {
    let connect = || connect_of(app, Kind::Firebase);
    let result = fetch(ui.ctx(), "Firebase-rules".into(), move || {
        let c = connect();
        move || c()?.get_rules()
    });
    let current_gen = generation();
    let mut err_msg = None;
    let mut is_loading = false;
    match result {
        None => is_loading = true,
        Some(Ok(rules)) => {
            if v.rules_loaded_gen != current_gen || v.rules_draft.is_empty() {
                v.rules_draft = rules;
                v.rules_loaded_gen = current_gen;
            }
        }
        Some(Err(e)) => {
            err_msg = Some(e);
            if v.rules_draft.is_empty() {
                v.rules_draft = DEFAULT_RULES.into();
            }
        }
    }

    let (bg, left, width, top) = card_frame_start(ui);
    let pad = 16.0;
    let r = kit::row(ui, 24.0);
    kit::text(ui, pos2(r.left() + pad, r.center().y), Align2::LEFT_CENTER, &t!("build-backend-security-rules"), kit::semibold(14.0), color(ui, Role::FormText));
    kit::space(ui, 8.0);

    if is_loading {
        ui.horizontal(|ui| {
            ui.add_space(pad);
            loading(ui);
        });
    } else if let Some(err) = err_msg {
        ui.horizontal(|ui| {
            ui.add_space(pad);
            let inner_w = (ui.available_width() - pad).max(160.0);
            ui.allocate_ui_with_layout(vec2(inner_w, 52.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                notice(app, ui, Kind::Firebase, &err);
            });
        });
    }

    ui.horizontal(|ui| {
        ui.add_space(pad);
        let inner_w = (ui.available_width() - pad).max(160.0);
        ui.allocate_ui_with_layout(vec2(inner_w, 204.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            code_box(ui, Id::new("backend-firebase-rules-edit"), &mut v.rules_draft, DEFAULT_RULES, 200.0);
        });
    });
    kit::space(ui, 10.0);

    let r = kit::row(ui, 32.0);
    let ready = !v.rules_draft.trim().is_empty();
    let deploy_r = Rect::from_min_size(pos2(r.left() + pad, r.top()), vec2(140.0, 32.0));
    if kit::primary(ui, deploy_r, Some(icon::ROCKET), &t!("build-backend-deploy-rules"), ready, "backend-rules-deploy").clicked() && ready {
        let rules = v.rules_draft.clone();
        act(app, ui.ctx(), Kind::Firebase, t!("build-backend-rules-deployed"), move |c| c.deploy_rules(&rules).map(|_| ()));
    }
    let reload_r = Rect::from_min_size(pos2(deploy_r.right() + 8.0, r.top()), vec2(96.0, 32.0));
    if kit::secondary(ui, reload_r, &t!("build-backend-reload"), "backend-rules-reload").clicked() {
        v.rules_loaded_gen = 0;
        refresh();
    }
    card_frame_end(ui, bg, left, width, top);
}

fn columns(app: &FlowApp, kind: Kind, table: &str, rows: &[Row], schema: Option<&TableSchema>) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    if kind == Kind::Firebase || kind == Kind::Appwrite { out.push("id".into()); }
    if kind == Kind::Firebase {
        if let Some(c) = app.project.collections.iter().find(|c| c.name == table) {
            out.extend(c.fields.iter().map(|f| f.name.clone()));
        }
    }
    if let Some(sc) = schema {
        for col in &sc.columns {
            if !out.contains(&col.name) { out.push(col.name.clone()); }
        }
    }
    for r in rows {
        for k in r.values.keys() {
            if !out.contains(k) { out.push(k.clone()); }
        }
    }
    out
}

fn cell(row: &Row, column: &str, kind: Kind) -> String {
    let sql_like = matches!(kind, Kind::Supabase | Kind::Sqlite);
    if column == "id" && !sql_like { return row.id.clone(); }
    row.values.get(column).map(admin::shown).unwrap_or_default()
}

fn records(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind, id: &str, name: &str) {
    let r = title(ui, &t!("build-backend-records", table = name), &t!("build-backend-records-help"));
    let connect = || connect_of(app, kind);
    let table = id.to_string();
    let result = fetch(ui.ctx(), format!("{}-rows-{id}", kind.name()), move || {
        let c = connect();
        move || c()?.rows(&table)
    });
    let rows = match &result { Some(Ok(r)) => r.clone(), _ => vec![] };

    let local_firebase_schema = kind == Kind::Firebase && app.project.collections.iter().any(|c| c.name == name);
    let need_remote_schema = !local_firebase_schema && (v.schema || rows.is_empty());
    let remote_schema = if need_remote_schema {
        let connect_s = || connect_of(app, kind);
        let tid = id.to_string();
        fetch(ui.ctx(), format!("{}-schema-{id}", kind.name()), move || {
            let c = connect_s();
            move || c()?.table_schema(&tid)
        })
    } else {
        None
    };
    let schema_ok = match &remote_schema { Some(Ok(s)) => Some(s), _ => None };
    let cols = columns(app, kind, name, &rows, schema_ok);

    let mut rx = r.right();
    let top = r.top() + 4.0;
    if tool_btn(ui, &mut rx, top, icon::PLUS, &t!("build-backend-add-row"), "add-row", false) {
        let sql_like = matches!(kind, Kind::Supabase | Kind::Sqlite);
        v.edit = Some(Edit {
            id: None,
            fields: cols.iter()
                .filter(|c| *c != "id" || (sql_like && cols.len() == 1))
                .map(|c| (c.clone(), String::new(), None))
                .collect(),
            extra: String::new(),
        });
    }
    let schema_label = if v.schema { t!("build-backend-hide-schema") } else { t!("build-backend-schema") };
    if tool_btn(ui, &mut rx, top, icon::SLIDERS, &schema_label, "schema", v.schema) {
        v.schema = !v.schema;
    }
    let del_label = if is_collection_kind(kind) { t!("build-backend-delete-collection") } else { t!("build-backend-delete-table") };
    if danger_tool_btn(ui, &mut rx, top, icon::TRASH, &del_label, "delete-table") {
        v.confirm = Some(ConfirmTarget::Table { id: id.to_string(), name: name.to_string() });
    }

    if v.schema {
        if local_firebase_schema {
            let i = app.project.collections.iter().position(|c| c.name == name).unwrap_or(0);
            let names = crate::editor::data::values::type_names(&app.project);
            let collection = &mut app.project.setup().collections[i];
            crate::editor::data::values::field_table(ui, &mut collection.fields, false, true, &names, &[], "");
            ui.add_space(8.0);
            if ui.button(t!("build-canvas-add-field")).clicked() {
                let n = (1..).map(|n| format!("field{n}")).find(|n| !collection.fields.iter().any(|f| &f.name == n)).unwrap();
                collection.fields.push(crate::core::model::Variable::new(&n, crate::core::model::VarType::String, ""));
            }
            kit::space(ui, 20.0);
        } else {
            schema_editor(app, ui, v, kind, id, name, remote_schema.clone());
        }
    }

    match result {
        None => return loading(ui),
        Some(Err(e)) => return notice(app, ui, kind, &e),
        Some(Ok(_)) => {}
    }
    if rows.is_empty() {
        empty_line(ui, &t!("build-backend-no-rows"));
        return;
    }
    let cw = 170.0;
    let sql_like = matches!(kind, Kind::Supabase | Kind::Sqlite);
    egui::ScrollArea::horizontal().id_salt(("backend-records", kind.name(), id)).show(ui, |ui| {
        let width = (cols.len() as f32 * cw).max(ui.available_width());
        let head = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover()).0;
        for (i, c) in cols.iter().enumerate() {
            let x = head.left() + cw * i as f32;
            let clip = ui.painter().with_clip_rect(Rect::from_min_size(pos2(x, head.top()), vec2(cw - 12.0, 36.0)));
            clip.text(pos2(x, head.center().y), Align2::LEFT_CENTER, c, kit::semibold(12.5), color(ui, Role::FormTextMuted));
        }
        ui.painter().hline(head.left()..=head.left() + width, head.bottom(), Stroke::new(1.0, color(ui, Role::FormFieldEdge)));
        for row in rows.iter() {
            let (r, hit) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
            if hit.hovered() { ui.painter().rect_filled(r, 0, color(ui, Role::BuildLeftRowHovered)); }
            for (i, c) in cols.iter().enumerate() {
                let x = r.left() + cw * i as f32;
                let clip = ui.painter().with_clip_rect(Rect::from_min_size(pos2(x, r.top()), vec2(cw - 12.0, 34.0)));
                clip.text(pos2(x, r.center().y), Align2::LEFT_CENTER, cell(row, c, kind), egui::FontId::monospace(11.5), color(ui, Role::FormText));
            }
            if hit.clicked() {
                let fields = cols.iter()
                    .filter(|c| !(*c == "id" && !sql_like))
                    .map(|c| (c.clone(), row.values.get(c).map(admin::shown).unwrap_or_default(), row.values.get(c).cloned()))
                    .collect();
                v.edit = Some(Edit { id: Some(row.id.clone()), fields, extra: String::new() });
            }
        }
    });
}

fn schema_editor(
    app: &mut FlowApp,
    ui: &mut Ui,
    v: &mut View,
    kind: Kind,
    id: &str,
    name: &str,
    remote: Option<Result<TableSchema, String>>,
) {
    let (bg, left, width, top) = card_frame_start(ui);
    let pad = 16.0;
    let r = kit::row(ui, 24.0);
    kit::text(ui, pos2(r.left() + pad, r.center().y), Align2::LEFT_CENTER, &t!("build-backend-schema"), kit::semibold(14.0), color(ui, Role::FormText));
    kit::space(ui, 8.0);

    match remote {
        None => {
            ui.horizontal(|ui| { ui.add_space(pad); loading(ui); });
        }
        Some(Err(e)) => {
            ui.horizontal(|ui| {
                ui.add_space(pad);
                let inner_w = (ui.available_width() - pad).max(160.0);
                ui.allocate_ui_with_layout(vec2(inner_w, 52.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    notice(app, ui, kind, &e);
                });
            });
        }
        Some(Ok(schema)) => {
            if schema.columns.is_empty() {
                let r = kit::row(ui, 28.0);
                kit::text(ui, pos2(r.left() + pad, r.center().y), Align2::LEFT_CENTER, &t!("build-backend-no-columns"), kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
            } else {
                for (i, col) in schema.columns.iter().enumerate() {
                    let r = kit::row(ui, 34.0);
                    let row_rect = Rect::from_min_max(pos2(r.left() + pad, r.top()), pos2(r.right() - pad, r.bottom()));
                    kit::text(ui, pos2(row_rect.left() + 4.0, row_rect.center().y), Align2::LEFT_CENTER, &col.name, egui::FontId::monospace(12.5), color(ui, Role::FormText));
                    let detail = if col.required {
                        format!("{} · {}", col.ty, t!("build-backend-required"))
                    } else {
                        col.ty.clone()
                    };
                    kit::text(ui, pos2(row_rect.left() + row_rect.width() * 0.45, row_rect.center().y), Align2::LEFT_CENTER, &detail, kit::regular(kit::NOTE), color(ui, Role::FormTextMuted));
                    if let Some(def) = &col.default {
                        if !def.is_empty() {
                            kit::text(ui, pos2(row_rect.right() - 46.0, row_rect.center().y), Align2::RIGHT_CENTER, def, egui::FontId::monospace(11.0), color(ui, Role::FormTextMuted));
                        }
                    }
                    let bin = Rect::from_center_size(pos2(row_rect.right() - 16.0, row_rect.center().y), vec2(26.0, 26.0));
                    let hit = ui.interact(bin, Id::new(("backend-schema-drop", kind.name(), id, i)), Sense::click());
                    kit::glyph(ui, bin.center(), icon::TRASH, 13.0, color(ui, if hit.hovered() { Role::ErrorText } else { Role::FormTextMuted }));
                    if hit.clicked() {
                        let table_id = id.to_string();
                        let col_name = col.name.clone();
                        if matches!(kind, Kind::Supabase | Kind::Appwrite) {
                            let folder = if kind == Kind::Supabase { "Supabase" } else { "Appwrite" };
                            let short = name.rsplit('/').next().unwrap_or(name);
                            if let Some(dt) = app.project.setup().data_types.iter_mut().find(|d| d.folder == folder && (d.name == name || d.name == short)) {
                                dt.fields.retain(|f| f.name != col_name);
                            }
                        }
                        act(app, ui.ctx(), kind, t!("build-backend-column-dropped"), move |c| {
                            c.alter_table(&table_id, &[], &[col_name], None).map(|_| ())
                        });
                    }
                    ui.painter().hline(row_rect.x_range(), row_rect.bottom(), Stroke::new(1.0, color(ui, Role::FormFieldEdge)));
                }
            }
        }
    }

    kit::space(ui, 12.0);
    let r = kit::row(ui, 36.0);
    let avail = (r.width() - pad * 2.0).max(360.0);
    let name_w = (avail - 350.0).clamp(130.0, 240.0);
    let cf = Rect::from_min_size(pos2(r.left() + pad, r.top() + 2.0), vec2(name_w, 32.0));
    let cfid = Id::new(("backend-alter-col-name", kind.name(), id));
    kit::field_frame(ui, cf, ui.memory(|m| m.has_focus(cfid)), kit::Border::Normal);
    kit::line_edit(ui, cf, cfid, &mut v.alter_col.name, Some(&t!("build-backend-column-name")), (10, 10), false);

    let tf = Rect::from_min_size(pos2(cf.right() + 10.0, cf.top()), vec2(118.0, 32.0));
    if let Some(picked) = kit::select(ui, tf, Id::new(("backend-alter-col-type", kind.name(), id)), v.alter_col.ty_idx, &COL_TYPES) {
        v.alter_col.ty_idx = picked;
    }

    let (_, toggled) = kit::checkbox(
        ui,
        tf.right() + 12.0,
        cf.center().y,
        Id::new(("backend-alter-col-req", kind.name(), id)),
        &t!("build-backend-required"),
        kit::regular(kit::BODY),
        color(ui, Role::FormText),
        v.alter_col.required,
    );
    if let Some(val) = toggled { v.alter_col.required = val; }

    let add_w = 128.0;
    let add_r = Rect::from_min_size(pos2(r.right() - pad - add_w, cf.top()), vec2(add_w, 32.0));
    let ready = !v.alter_col.name.trim().is_empty();
    if kit::primary(ui, add_r, Some(icon::PLUS), &t!("build-backend-add-column"), ready, ("backend-alter-add", kind.name(), id)).clicked() && ready {
        let new_col = Column {
            name: v.alter_col.name.trim().to_string(),
            ty: COL_TYPES[v.alter_col.ty_idx.min(COL_TYPES.len() - 1)].to_string(),
            required: v.alter_col.required,
            is_list: false,
            default: None,
        };
        if matches!(kind, Kind::Supabase | Kind::Appwrite) {
            let folder = if kind == Kind::Supabase { "Supabase" } else { "Appwrite" };
            let short = name.rsplit('/').next().unwrap_or(name);
            if let Some(dt) = app.project.setup().data_types.iter_mut().find(|d| d.folder == folder && (d.name == name || d.name == short)) {
                if !dt.fields.iter().any(|f| f.name == new_col.name) {
                    dt.fields.push(column_to_var(&new_col));
                }
            }
        }
        let table_id = id.to_string();
        v.alter_col = ColumnDraft::default();
        act(app, ui.ctx(), kind, t!("build-backend-column-added"), move |c| {
            c.alter_table(&table_id, &[new_col], &[], None).map(|_| ())
        });
    }

    card_frame_end(ui, bg, left, width, top);
}

fn type_of(v: Option<&Value>) -> &'static str {
    match v {
        Some(Value::Bool(_)) => "boolean",
        Some(Value::Number(_)) => "number",
        Some(Value::String(_)) => "string",
        Some(Value::Array(_)) => "array",
        Some(Value::Object(_)) => "map",
        Some(Value::Null) => "null",
        None => "new",
    }
}

fn edit_row(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind, id: &str, name: &str) {
    let Some(mut e) = v.edit.take() else { return };
    let sql_like = matches!(kind, Kind::Supabase | Kind::Sqlite);
    let heading = if e.id.is_some() { t!("build-backend-editing-in", table = name) } else { t!("build-backend-new-in", table = name) };
    title(ui, &heading, &e.id.clone().unwrap_or_default());
    let width = ui.available_width();
    let field_w = (width * 0.5).min(460.0);
    for (i, (key, text, before)) in e.fields.iter_mut().enumerate() {
        let r = kit::row(ui, 62.0);
        kit::text(ui, pos2(r.left(), r.top() + 18.0), Align2::LEFT_CENTER, key, kit::semibold(kit::BODY), color(ui, Role::FormText));
        kit::text(ui, pos2(r.left(), r.top() + 38.0), Align2::LEFT_CENTER, type_of(before.as_ref()), kit::regular(kit::NOTE), color(ui, Role::FormTextMuted));
        let f = Rect::from_min_size(pos2(r.right() - field_w, r.top() + 14.0), vec2(field_w, 32.0));
        let fid = Id::new(("backend-edit-field", i));
        kit::field_frame(ui, f, ui.memory(|m| m.has_focus(fid)), kit::Border::Normal);
        let readonly = sql_like && key.as_str() == "id" && e.id.is_some();
        if readonly {
            kit::text(ui, pos2(f.left() + 10.0, f.center().y), Align2::LEFT_CENTER, text, kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
        } else {
            kit::line_edit(ui, f, fid, text, Some(&t!("build-backend-enter-value", field = key.as_str())), (10, 10), false);
        }
        ui.painter().hline(r.left()..=r.right(), r.bottom(), Stroke::new(1.0, color(ui, Role::FormFieldEdge)));
    }
    if !sql_like || e.fields.is_empty() {
        let r = kit::row(ui, 56.0);
        let f = Rect::from_min_size(pos2(r.left(), r.top() + 12.0), vec2(240.0, 32.0));
        let fid = Id::new("backend-edit-new-field");
        kit::field_frame(ui, f, ui.memory(|m| m.has_focus(fid)), kit::Border::Normal);
        kit::line_edit(ui, f, fid, &mut e.extra, Some(&t!("build-backend-new-field")), (10, 10), false);
        let add = Rect::from_min_size(pos2(f.right() + 10.0, f.top()), vec2(90.0, 32.0));
        if kit::secondary(ui, add, &t!("build-backend-add-field"), "backend-add-field").clicked()
            && !e.extra.trim().is_empty()
            && !e.fields.iter().any(|f| f.0 == e.extra.trim())
        {
            e.fields.push((e.extra.trim().to_string(), String::new(), None));
            e.extra.clear();
        }
    }
    kit::space(ui, 18.0);
    let r = kit::row(ui, 34.0);
    let save = Rect::from_min_size(pos2(r.right() - 110.0, r.top()), vec2(110.0, 34.0));
    let cancel = Rect::from_min_size(pos2(save.left() - 96.0, r.top()), vec2(86.0, 34.0));
    if kit::primary(ui, save, None, &t!("build-backend-save"), true, "backend-save-row").clicked() {
        let values: Map<String, Value> = e.fields.iter()
            .filter(|(k, text, before)| !(sql_like && k.as_str() == "id" && e.id.is_some()) && match before {
                Some(b) => admin::shown(b) != *text,
                None => !text.trim().is_empty(),
            })
            .map(|(k, text, before)| (k.clone(), admin::typed(text, before.as_ref())))
            .collect();
        let (table, row) = (id.to_string(), e.id.clone());
        act(app, ui.ctx(), kind, t!("build-backend-saved"), move |c| c.save_row(&table, row.as_deref(), &values).map(|_| ()));
        return;
    }
    if kit::secondary(ui, cancel, &t!("cancel"), "backend-cancel-row").clicked() { return; }
    if let Some(row) = e.id.clone() {
        let delete = Rect::from_min_size(r.min, vec2(110.0, 34.0));
        let hit = ui.interact(delete, Id::new("backend-delete-row"), Sense::click());
        ui.painter().rect(delete, 6, if hit.hovered() { color(ui, Role::DangerSurface) } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::DangerEdge)), StrokeKind::Inside);
        kit::text(ui, delete.center(), Align2::CENTER_CENTER, &t!("build-backend-delete-row"), kit::regular(kit::BODY), color(ui, Role::ErrorText));
        if hit.clicked() { v.confirm = Some(ConfirmTarget::Row { table: id.to_string(), id: row }); }
    }
    v.edit = Some(e);
}

pub(crate) fn storage(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind) {
    if let Some(bucket) = v.bucket.clone() {
        let r = title(ui, &bucket, &t!("build-backend-files-help"));
        let mut rx = r.right();
        if tool_btn(ui, &mut rx, r.top() + 4.0, icon::UPLOAD, &t!("build-backend-upload-file"), "upload-file", false) {
            if let Some(path) = crate::studio::file_dialog::FileDialog::new().pick_file() {
                match std::fs::read(&path) {
                    Ok(bytes) => {
                        let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("file").to_string();
                        let mime = infer_mime(&path);
                        let b = bucket.clone();
                        act(app, ui.ctx(), kind, t!("build-backend-file-uploaded"), move |c| {
                            c.upload_file(&b, &filename, &bytes, mime).map(|_| ())
                        });
                    }
                    Err(e) => kit::show_toast_kind(ui.ctx(), &e.to_string(), true),
                }
            }
        }
        let b = bucket.clone();
        if let Some(files) = listed(app, ui, kind, format!("files-{bucket}"), move |c| c.files(&b)) {
            if files.is_empty() { empty_line(ui, &t!("build-backend-no-files")); }
            if let (_, Some(i)) = list(ui, &files, "files", true) {
                let item = &files[i];
                v.confirm = Some(ConfirmTarget::File {
                    bucket: bucket.clone(),
                    id: item.id.clone(),
                    name: if item.name.is_empty() { item.id.clone() } else { item.name.clone() },
                });
            }
        }
        return;
    }

    let r = title(ui, &t!("build-backend-storage"), &t!("build-backend-storage-help"));
    let mut rx = r.right();
    if tool_btn(ui, &mut rx, r.top() + 4.0, icon::PLUS, &t!("build-backend-new-bucket"), "new-bucket", v.new_bucket.is_some()) {
        v.new_bucket = if v.new_bucket.is_some() { None } else { Some(NewBucketDraft::default()) };
    }

    if let Some(mut form) = v.new_bucket.take() {
        let r = kit::row(ui, 38.0);
        let name_w = (r.width() - 320.0).clamp(160.0, 320.0);
        let nf = Rect::from_min_size(r.min, vec2(name_w, 32.0));
        let fid = Id::new(("backend-new-bucket-name", kind.name()));
        kit::field_frame(ui, nf, ui.memory(|m| m.has_focus(fid)), kit::Border::Normal);
        kit::line_edit(ui, nf, fid, &mut form.name, Some(&t!("build-backend-bucket-name")), (10, 10), false);

        let (_, toggled) = kit::checkbox(
            ui,
            nf.right() + 14.0,
            nf.center().y,
            Id::new(("backend-new-bucket-public", kind.name())),
            &t!("build-backend-bucket-public"),
            kit::regular(kit::BODY),
            color(ui, Role::FormText),
            form.public,
        );
        if let Some(val) = toggled { form.public = val; }

        let ok = Rect::from_min_size(pos2(nf.right() + 116.0, r.top()), vec2(90.0, 32.0));
        let cancel = Rect::from_min_size(pos2(ok.right() + 8.0, r.top()), vec2(80.0, 32.0));
        let ready = !form.name.trim().is_empty();
        if kit::primary(ui, ok, None, &t!("build-backend-create"), ready, ("backend-bucket-ok", kind.name())).clicked() && ready {
            let (name, public) = (form.name.trim().to_string(), form.public);
            act(app, ui.ctx(), kind, t!("build-backend-bucket-created"), move |c| c.create_bucket(&name, public).map(|_| ()));
        } else if !kit::secondary(ui, cancel, &t!("cancel"), ("backend-bucket-cancel", kind.name())).clicked() {
            v.new_bucket = Some(form);
        }
        kit::space(ui, 12.0);
    }

    if let Some(buckets) = listed(app, ui, kind, "buckets".into(), |c| c.buckets()) {
        if buckets.is_empty() { empty_line(ui, &t!("build-backend-no-buckets")); }
        match list(ui, &buckets, "buckets", true) {
            (Some(i), None) => v.bucket = Some(buckets[i].id.clone()),
            (_, Some(i)) => {
                let item = &buckets[i];
                v.confirm = Some(ConfirmTarget::Bucket {
                    id: item.id.clone(),
                    name: if item.name.is_empty() { item.id.clone() } else { item.name.clone() },
                });
            }
            _ => {}
        }
    }
}

pub(crate) fn users(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind) {
    let r = title(ui, &t!("build-backend-users"), &t!("build-backend-users-help"));
    let mut rx = r.right();
    if v.user.is_none() && tool_btn(ui, &mut rx, r.top() + 4.0, icon::USER_PLUS, &t!("build-backend-add-user"), "add-user", false) {
        v.user = Some(Default::default());
    }
    let link = kit::row(ui, 20.0);
    let l = kit::text(ui, pos2(link.left(), link.center().y), Align2::LEFT_CENTER, &t!("build-backend-sign-in-methods"), kit::regular(kit::BODY), color(ui, Role::FormLink));
    if ui.interact(l.expand(2.0), Id::new("backend-auth-link"), Sense::click()).clicked() {
        app.left = LeftTab::Settings;
        crate::setting::go_to(&mut app.schema, "Authentication");
    }
    kit::space(ui, 12.0);
    if let Some(mut form) = v.user.take() {
        match pair_form(ui, &mut form, ("email@example.com", &t!("build-backend-password")), true, "user") {
            Some(true) => {
                let (email, password) = form.clone();
                act(app, ui.ctx(), kind, t!("build-backend-user-added"), move |c| c.add_user(email.trim(), &password).map(|_| ()));
            }
            Some(false) => {}
            None => v.user = Some(form),
        }
    }
    if let Some(users) = listed(app, ui, kind, "users".into(), |c| c.users()) {
        if users.is_empty() { empty_line(ui, &t!("build-backend-no-users")); }
        if let (_, Some(i)) = list(ui, &users, "users", true) {
            v.confirm = Some(ConfirmTarget::User { id: users[i].id.clone(), name: users[i].name.clone() });
        }
    }
}

pub(crate) fn secrets(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind) {
    let r = title(ui, &t!("build-backend-secrets"), &t!("build-backend-secrets-help"));
    let mut rx = r.right();
    if v.secret.is_none() && tool_btn(ui, &mut rx, r.top() + 4.0, icon::PLUS, &t!("build-backend-add-secret"), "add-secret", false) {
        v.secret = Some(Default::default());
    }
    if let Some(mut form) = v.secret.take() {
        match pair_form(ui, &mut form, ("NAME", &t!("build-backend-value")), true, "secret") {
            Some(true) => {
                let (name, value) = form.clone();
                act(app, ui.ctx(), kind, t!("build-backend-secret-saved"), move |c| c.set_secret(name.trim(), &value).map(|_| ()));
            }
            Some(false) => {}
            None => v.secret = Some(form),
        }
    }
    if let Some(items) = listed(app, ui, kind, "secrets".into(), |c| c.secrets()) {
        if items.is_empty() { empty_line(ui, &t!("build-backend-no-secrets")); }
        if let (_, Some(i)) = list(ui, &items, "secrets", true) {
            v.confirm = Some(ConfirmTarget::Secret { id: items[i].id.clone(), name: items[i].name.clone() });
        }
    }
}

pub(crate) fn send_push_bar(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind) {
    let (bg, left, width, top) = card_frame_start(ui);
    let pad = 14.0;
    let r = kit::row(ui, 24.0);
    let header_rect = Rect::from_min_max(pos2(r.left() + pad, r.top()), pos2(r.right() - pad, r.bottom()));
    let hit = ui.interact(header_rect, Id::new(("backend-push-toggle", kind.name())), Sense::click());
    kit::glyph(ui, pos2(header_rect.left() + 8.0, header_rect.center().y), icon::ZAP, 13.0, color(ui, Role::Accent));
    kit::text(ui, pos2(header_rect.left() + 24.0, header_rect.center().y), Align2::LEFT_CENTER, &t!("build-backend-send-test-push"), kit::semibold(13.5), color(ui, Role::FormText));
    kit::glyph(ui, pos2(header_rect.right() - 10.0, header_rect.center().y), if v.push_open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }, 13.0, color(ui, Role::FormTextMuted));
    if hit.clicked() { v.push_open = !v.push_open; }

    if v.push_open {
        kit::space(ui, 10.0);
        let r = kit::row(ui, 34.0);
        let w = ((r.width() - pad * 2.0 - 12.0) / 2.0).max(140.0);
        let tf = Rect::from_min_size(pos2(r.left() + pad, r.top()), vec2(w, 32.0));
        let tfid = Id::new(("backend-push-title", kind.name()));
        kit::field_frame(ui, tf, ui.memory(|m| m.has_focus(tfid)), kit::Border::Normal);
        kit::line_edit(ui, tf, tfid, &mut v.push_send.title, Some(&t!("build-backend-push-title")), (10, 10), false);

        let tarf = Rect::from_min_size(pos2(tf.right() + 12.0, r.top()), vec2(w, 32.0));
        let tarid = Id::new(("backend-push-target", kind.name()));
        kit::field_frame(ui, tarf, ui.memory(|m| m.has_focus(tarid)), kit::Border::Normal);
        kit::line_edit(ui, tarf, tarid, &mut v.push_send.target, Some(&t!("build-backend-push-target")), (10, 10), false);

        kit::space(ui, 8.0);
        let r = kit::row(ui, 34.0);
        let send_w = 104.0;
        let bf = Rect::from_min_size(pos2(r.left() + pad, r.top()), vec2((r.width() - pad * 2.0 - send_w - 10.0).max(180.0), 32.0));
        let bfid = Id::new(("backend-push-body", kind.name()));
        kit::field_frame(ui, bf, ui.memory(|m| m.has_focus(bfid)), kit::Border::Normal);
        kit::line_edit(ui, bf, bfid, &mut v.push_send.body, Some(&t!("build-backend-push-body")), (10, 10), false);

        let send_r = Rect::from_min_size(pos2(bf.right() + 10.0, r.top()), vec2(send_w, 32.0));
        let ready = !v.push_send.title.trim().is_empty() && !v.push_send.body.trim().is_empty();
        if kit::primary(ui, send_r, Some(icon::ROCKET), &t!("build-backend-push-send"), ready, ("backend-push-send", kind.name())).clicked() && ready {
            let (title_s, body_s, target_s) = (v.push_send.title.trim().to_string(), v.push_send.body.trim().to_string(), v.push_send.target.trim().to_string());
            act_msg(app, ui.ctx(), kind, t!("build-backend-push-sent"), move |c| c.send_push(&title_s, &body_s, &target_s));
        }
    }
    card_frame_end(ui, bg, left, width, top);
}

fn push_ios_toggle_card(app: &mut FlowApp, ui: &mut Ui, kind: Kind) {
    let (flag, label) = match kind {
        Kind::Supabase => (crate::core::project_setting::supabase::PUSH, t!("build-backend-push-supabase-enable")),
        Kind::Appwrite => (crate::core::project_setting::appwrite::PUSH, t!("build-backend-push-appwrite-enable")),
        _ => return,
    };
    let on = flag.on(&app.project);
    let fb_ready = crate::setting::project_setup::firebase::export::ready(&app.project);
    let (bg, left, width, top) = card_frame_start(ui);
    let pad = 14.0;
    let r = kit::row(ui, 26.0);
    let (_, toggled) = kit::switch_label(
        ui,
        r.left() + pad,
        r.center().y,
        Id::new(("backend-push-ios-enable", kind.name())),
        &label,
        on,
        38.0,
    );
    if let Some(val) = toggled {
        flag.set(app.project.setup(), val);
    }
    kit::space(ui, 6.0);
    let info = if on && fb_ready {
        t!("build-backend-push-ios-on-fcm")
    } else if on {
        t!("build-backend-push-ios-on")
    } else {
        t!("build-backend-push-ios-off")
    };
    let text_w = (width - pad * 2.0).max(160.0);
    let h = kit::paragraph_height(ui, &info, kit::regular(kit::NOTE), text_w, 17.0);
    let r = kit::row(ui, h);
    kit::paragraph(
        ui,
        pos2(r.left() + pad, r.top()),
        &info,
        kit::regular(kit::NOTE),
        color(ui, if on { Role::FormText } else { Role::FormTextMuted }),
        text_w,
        17.0,
    );
    card_frame_end(ui, bg, left, width, top);
    kit::space(ui, 12.0);
}

pub(crate) fn push(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind) {
    title(ui, &t!("build-backend-push"), &t!("build-backend-push-help"));
    if kind == Kind::Supabase {
        push_ios_toggle_card(app, ui, kind);
        let width = ui.available_width();
        let text = t!("build-backend-push-supabase");
        let h = kit::paragraph_height(ui, &text, kit::regular(kit::BODY), width, 19.0);
        let r = kit::row(ui, h);
        kit::paragraph(ui, r.min, &text, kit::regular(kit::BODY), color(ui, Role::FormText), width, 19.0);
        kit::space(ui, 14.0);
        let r = kit::row(ui, 32.0);
        if kit::secondary(ui, Rect::from_min_size(r.min, vec2(170.0, 32.0)), &t!("build-backend-push-use-firebase"), "backend-push-firebase").clicked() {
            open_settings(app, Kind::Firebase);
        }
        if kit::secondary(ui, Rect::from_min_size(pos2(r.left() + 180.0, r.top()), vec2(150.0, 32.0)), "OneSignal", "backend-push-onesignal").clicked() {
            app.left = LeftTab::Settings;
            crate::setting::go_to(&mut app.schema, "OneSignal");
        }
        return;
    }
    if kind == Kind::Appwrite {
        push_ios_toggle_card(app, ui, kind);
    }
    send_push_bar(app, ui, v, kind);
    if let Some(items) = listed(app, ui, kind, "push".into(), |c| c.push()) {
        if items.is_empty() { empty_line(ui, &t!("build-backend-no-push")); }
        list(ui, &items, "push", false);
    }
}

pub(crate) fn firebase_functions_bar(app: &mut FlowApp, ui: &mut Ui, v: &mut View) {
    let r = kit::row(ui, 34.0);
    let mut lx = r.left();
    let code_label = t!("build-backend-code-editor");
    let live_label = t!("build-backend-live-functions");
    for (active, glyph, label, id, target) in [
        (!v.live_functions, icon::PENCIL, code_label.as_str(), "fb-fn-code", false),
        (v.live_functions, icon::ZAP, live_label.as_str(), "fb-fn-live", true),
    ] {
        let w = ui.painter().layout_no_wrap(label.to_string(), kit::regular(kit::BODY), Color32::WHITE).size().x + 42.0;
        let b = Rect::from_min_size(pos2(lx, r.top()), vec2(w, 30.0));
        let hit = ui.interact(b, Id::new(("backend-fb-fn-mode", id)), Sense::click());
        if active {
            ui.painter().rect(b, 6, color(ui, Role::Accent), Stroke::new(1.0, color(ui, Role::Accent)), StrokeKind::Inside);
            let ink = color(ui, Role::AccentText);
            kit::glyph(ui, pos2(b.left() + 16.0, b.center().y), glyph, 13.0, ink);
            kit::text(ui, pos2(b.left() + 30.0, b.center().y), Align2::LEFT_CENTER, label, kit::regular(kit::BODY), ink);
        } else {
            kit::outlined(ui, b, hit.hovered(), color(ui, Role::FormFieldEdge));
            kit::glyph(ui, pos2(b.left() + 16.0, b.center().y), glyph, 13.0, color(ui, Role::FormText));
            kit::text(ui, pos2(b.left() + 30.0, b.center().y), Align2::LEFT_CENTER, label, kit::regular(kit::BODY), color(ui, Role::FormText));
        }
        if hit.clicked() { v.live_functions = target; }
        lx = b.right() + 8.0;
    }

    let mut rx = r.right();
    if tool_btn(ui, &mut rx, r.top(), icon::ROCKET, &t!("build-backend-deploy-function"), "fb-deploy-fn", v.live_functions && v.func_editor.is_some()) {
        v.live_functions = true;
        let selected = app.project.custom_code.get(app.schema.code_sel).filter(|f| f.category == "Cloud Functions");
        let (name, code) = match selected {
            Some(f) => (f.name.clone(), f.source.clone()),
            None => (String::new(), starter_code(Kind::Firebase, FIREBASE_RUNTIMES[0])),
        };
        v.func_editor = Some(FuncEditorState {
            editing: false,
            id: name.clone(),
            name,
            runtime_idx: 0,
            verify_jwt: false,
            code,
        });
        v.func_invoke = None;
    }
}

pub(crate) fn functions(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind) {
    let r = title(ui, kind.functions(), &t!("build-backend-functions-help"));
    let mut rx = r.right();
    let new_label = if kind == Kind::Firebase { t!("build-backend-deploy-function") } else { t!("build-backend-new-function") };
    if tool_btn(ui, &mut rx, r.top() + 4.0, icon::PLUS, &new_label, "new-function", v.func_editor.is_some()) {
        if v.func_editor.is_some() {
            v.func_editor = None;
        } else {
            let rt = match kind {
                Kind::Appwrite => APPWRITE_RUNTIMES[0],
                Kind::Firebase => FIREBASE_RUNTIMES[0],
                _ => "deno",
            };
            v.func_editor = Some(FuncEditorState {
                editing: false,
                id: String::new(),
                name: String::new(),
                runtime_idx: 0,
                verify_jwt: true,
                code: starter_code(kind, rt),
            });
            v.func_invoke = None;
        }
    }

    if v.func_editor.is_some() {
        function_editor_panel(app, ui, v, kind);
    }
    if v.func_invoke.is_some() {
        function_invoke_panel(app, ui, v, kind);
    }

    if let Some(items) = listed(app, ui, kind, "functions".into(), |c| c.functions()) {
        if items.is_empty() {
            empty_line(ui, &t!("build-backend-no-functions"));
            return;
        }
        function_list(ui, v, kind, &items);
    }
}

fn function_list(ui: &mut Ui, v: &mut View, kind: Kind, items: &[Item]) {
    let width = ui.available_width();
    for (i, item) in items.iter().enumerate() {
        let (r, hit) = ui.allocate_exact_size(vec2(width, 44.0), Sense::click());
        if hit.hovered() { ui.painter().rect_filled(r, 4, color(ui, Role::BuildLeftRowHovered)); }
        let display = if item.name.is_empty() { &item.id } else { &item.name };
        kit::text(ui, pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, display, kit::semibold(kit::BODY), color(ui, Role::FormText));
        kit::text(ui, pos2(r.left() + width * 0.36, r.center().y), Align2::LEFT_CENTER, &item.id, egui::FontId::monospace(11.0), color(ui, Role::FormTextMuted));
        kit::text(ui, pos2(r.right() - 180.0, r.center().y), Align2::RIGHT_CENTER, &item.detail, kit::regular(kit::NOTE), color(ui, Role::FormTextMuted));

        let del_b = Rect::from_center_size(pos2(r.right() - 18.0, r.center().y), vec2(26.0, 26.0));
        let del_hit = ui.interact(del_b, Id::new(("backend-fn-del", kind.name(), i)), Sense::click());
        kit::glyph(ui, del_b.center(), icon::TRASH, 13.0, color(ui, if del_hit.hovered() { Role::ErrorText } else { Role::FormTextMuted }));

        let edit_b = Rect::from_center_size(pos2(del_b.left() - 20.0, r.center().y), vec2(26.0, 26.0));
        let edit_hit = ui.interact(edit_b, Id::new(("backend-fn-edit", kind.name(), i)), Sense::click());
        kit::glyph(ui, edit_b.center(), icon::PENCIL, 13.0, color(ui, if edit_hit.hovered() { Role::FormText } else { Role::FormTextMuted }));

        let run_b = Rect::from_min_size(pos2(edit_b.left() - 96.0, r.center().y - 13.0), vec2(86.0, 26.0));
        let run_hit = ui.interact(run_b, Id::new(("backend-fn-run", kind.name(), i)), Sense::click());
        kit::outlined(ui, run_b, run_hit.hovered(), color(ui, Role::FormFieldEdge));
        kit::glyph(ui, pos2(run_b.left() + 14.0, run_b.center().y), icon::PLAY, 11.5, color(ui, Role::FormText));
        kit::text(ui, pos2(run_b.left() + 26.0, run_b.center().y), Align2::LEFT_CENTER, &t!("build-backend-run"), kit::regular(kit::NOTE), color(ui, Role::FormText));

        if del_hit.clicked() {
            v.confirm = Some(ConfirmTarget::Function { id: item.id.clone(), name: display.to_string() });
        } else if edit_hit.clicked() {
            let rt = match kind {
                Kind::Appwrite => APPWRITE_RUNTIMES[0],
                Kind::Firebase => FIREBASE_RUNTIMES[0],
                _ => "deno",
            };
            v.func_editor = Some(FuncEditorState {
                editing: true,
                id: item.id.clone(),
                name: display.to_string(),
                runtime_idx: 0,
                verify_jwt: true,
                code: starter_code(kind, rt),
            });
            v.func_invoke = None;
        } else if run_hit.clicked() || (hit.clicked() && !del_hit.hovered() && !edit_hit.hovered()) {
            v.func_invoke = Some(FuncInvokeState {
                id: item.id.clone(),
                name: display.to_string(),
                payload: "{}".into(),
            });
            v.func_editor = None;
            ui.ctx().data_mut(|d| d.remove::<AsyncJob<Value>>(Id::new(("backend-fn-invoke", kind.name()))));
        }
        ui.painter().hline(r.left()..=r.right(), r.bottom(), Stroke::new(1.0, color(ui, Role::FormFieldEdge)));
    }
}

fn function_editor_panel(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind) {
    let Some(mut ed) = v.func_editor.take() else { return };
    let (bg, left, width, top) = card_frame_start(ui);
    let pad = 16.0;
    let heading = if ed.editing { t!("build-backend-edit-function") } else { t!("build-backend-new-function") };
    let r = kit::row(ui, 24.0);
    kit::text(ui, pos2(r.left() + pad, r.center().y), Align2::LEFT_CENTER, &heading, kit::semibold(14.0), color(ui, Role::FormText));
    kit::space(ui, 10.0);

    let r = kit::row(ui, 36.0);
    let name_w = (r.width() - pad * 2.0 - 220.0).clamp(180.0, 340.0);
    let nf = Rect::from_min_size(pos2(r.left() + pad, r.top() + 2.0), vec2(name_w, 32.0));
    let nfid = Id::new(("backend-fn-name", kind.name()));
    kit::field_frame(ui, nf, ui.memory(|m| m.has_focus(nfid)), kit::Border::Normal);
    kit::line_edit(ui, nf, nfid, &mut ed.name, Some(&t!("build-backend-function-name")), (10, 10), false);

    match kind {
        Kind::Appwrite => {
            let rf = Rect::from_min_size(pos2(nf.right() + 12.0, nf.top()), vec2(150.0, 32.0));
            if let Some(picked) = kit::select(ui, rf, Id::new("backend-fn-runtime-aw"), ed.runtime_idx, &APPWRITE_RUNTIMES) {
                let prev = starter_code(Kind::Appwrite, APPWRITE_RUNTIMES[ed.runtime_idx]);
                ed.runtime_idx = picked;
                if ed.code.trim().is_empty() || ed.code == prev {
                    ed.code = starter_code(Kind::Appwrite, APPWRITE_RUNTIMES[picked]);
                }
            }
        }
        Kind::Firebase => {
            let rf = Rect::from_min_size(pos2(nf.right() + 12.0, nf.top()), vec2(150.0, 32.0));
            if let Some(picked) = kit::select(ui, rf, Id::new("backend-fn-runtime-fb"), ed.runtime_idx, &FIREBASE_RUNTIMES) {
                ed.runtime_idx = picked;
            }
        }
        Kind::Supabase => {
            let (_, toggled) = kit::switch_label(
                ui,
                nf.right() + 14.0,
                nf.center().y,
                Id::new("backend-fn-verify-jwt"),
                &t!("build-backend-verify-jwt"),
                ed.verify_jwt,
                38.0,
            );
            if let Some(val) = toggled { ed.verify_jwt = val; }
        }
        Kind::Sqlite => {}
    }

    kit::space(ui, 10.0);
    ui.horizontal(|ui| {
        ui.add_space(pad);
        let inner_w = (ui.available_width() - pad).max(160.0);
        ui.allocate_ui_with_layout(vec2(inner_w, 204.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            code_box(ui, Id::new(("backend-fn-code", kind.name())), &mut ed.code, "", 200.0);
        });
    });
    kit::space(ui, 10.0);

    let r = kit::row(ui, 32.0);
    let deploy_w = 116.0;
    let cancel_w = 84.0;
    let deploy_r = Rect::from_min_size(pos2(r.right() - pad - deploy_w, r.top()), vec2(deploy_w, 32.0));
    let cancel_r = Rect::from_min_size(pos2(deploy_r.left() - cancel_w - 8.0, r.top()), vec2(cancel_w, 32.0));
    let ready = !ed.name.trim().is_empty() && !ed.code.trim().is_empty();
    let mut keep = true;
    if kit::primary(ui, deploy_r, Some(icon::ROCKET), &t!("build-backend-deploy"), ready, ("backend-fn-deploy-ok", kind.name())).clicked() && ready {
        let name = ed.name.trim().to_string();
        let slug: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '-' }).collect();
        let id = if ed.id.trim().is_empty() { slug } else { ed.id.trim().to_string() };
        let runtime = match kind {
            Kind::Appwrite => APPWRITE_RUNTIMES[ed.runtime_idx.min(APPWRITE_RUNTIMES.len() - 1)].to_string(),
            Kind::Firebase => FIREBASE_RUNTIMES[ed.runtime_idx.min(FIREBASE_RUNTIMES.len() - 1)].to_string(),
            Kind::Supabase => "deno".into(),
            Kind::Sqlite => String::new(),
        };
        let spec = FunctionSpec {
            id,
            name,
            runtime,
            code: ed.code.clone(),
            verify_jwt: ed.verify_jwt,
        };
        act(app, ui.ctx(), kind, t!("build-backend-function-deployed"), move |c| {
            c.create_or_deploy_function(&spec).map(|_| ())
        });
        keep = false;
    } else if kit::secondary(ui, cancel_r, &t!("cancel"), ("backend-fn-deploy-cancel", kind.name())).clicked() {
        keep = false;
    }

    card_frame_end(ui, bg, left, width, top);
    if keep { v.func_editor = Some(ed); }
}

fn function_invoke_panel(app: &mut FlowApp, ui: &mut Ui, v: &mut View, kind: Kind) {
    let Some(mut inv) = v.func_invoke.take() else { return };
    let job_id = Id::new(("backend-fn-invoke", kind.name()));
    let mut job: AsyncJob<Value> = ui.ctx().data(|d| d.get_temp(job_id)).unwrap_or_default();
    if job.running {
        if let Some(res) = job.slot.lock().unwrap().take() {
            job.running = false;
            job.output = Some(res);
        } else {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
        }
    }

    let (bg, left, width, top) = card_frame_start(ui);
    let pad = 16.0;
    let r = kit::row(ui, 26.0);
    kit::text(ui, pos2(r.left() + pad, r.center().y), Align2::LEFT_CENTER, &t!("build-backend-invoke-title", name = inv.name.as_str()), kit::semibold(14.0), color(ui, Role::FormText));
    let close_r = Rect::from_min_size(pos2(r.right() - pad - 74.0, r.top()), vec2(74.0, 26.0));
    let mut keep = true;
    if kit::secondary(ui, close_r, &t!("build-backend-close"), ("backend-fn-invoke-close", kind.name())).clicked() {
        keep = false;
    }
    kit::space(ui, 8.0);

    let r = kit::row(ui, 18.0);
    kit::text(ui, pos2(r.left() + pad, r.center().y), Align2::LEFT_CENTER, &t!("build-backend-payload-json"), kit::semibold(kit::NOTE), color(ui, Role::FormTextMuted));
    kit::space(ui, 4.0);
    ui.horizontal(|ui| {
        ui.add_space(pad);
        let inner_w = (ui.available_width() - pad).max(160.0);
        ui.allocate_ui_with_layout(vec2(inner_w, 104.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            code_box(ui, Id::new(("backend-fn-payload", kind.name())), &mut inv.payload, "{}", 100.0);
        });
    });
    kit::space(ui, 10.0);

    let r = kit::row(ui, 32.0);
    let run_r = Rect::from_min_size(pos2(r.left() + pad, r.top()), vec2(100.0, 32.0));
    if kit::primary(ui, run_r, Some(icon::PLAY), &t!("build-backend-run"), !job.running, ("backend-fn-invoke-run", kind.name())).clicked() && !job.running {
        let raw = if inv.payload.trim().is_empty() { "{}" } else { inv.payload.trim() };
        match serde_json::from_str::<Value>(raw) {
            Ok(payload) => {
                let slot = Arc::default();
                job.slot = Arc::clone(&slot);
                job.running = true;
                job.output = None;
                let connect = connect_of(app, kind);
                let fn_id = inv.id.clone();
                let ctx = ui.ctx().clone();
                std::thread::spawn(move || {
                    let res = connect().and_then(|c| c.invoke_function(&fn_id, &payload));
                    *slot.lock().unwrap() = Some(res);
                    ctx.request_repaint();
                });
            }
            Err(e) => {
                let err = e.to_string();
                kit::show_toast_kind(ui.ctx(), &t!("build-backend-invalid-json", error = err.as_str()), true);
            }
        }
    }
    if job.running {
        kit::text(ui, pos2(run_r.right() + 14.0, r.center().y), Align2::LEFT_CENTER, &t!("build-backend-running"), kit::regular(kit::BODY), color(ui, Role::FormTextMuted));
    }

    if let Some(output) = &job.output {
        kit::space(ui, 12.0);
        match output {
            Ok(val) => {
                let pretty = serde_json::to_string_pretty(val).unwrap_or_else(|_| val.to_string());
                let r = kit::row(ui, 24.0);
                kit::text(ui, pos2(r.left() + pad, r.center().y), Align2::LEFT_CENTER, &t!("build-backend-response"), kit::semibold(kit::NOTE), color(ui, Role::FormTextMuted));
                let copy_r = Rect::from_min_size(pos2(r.right() - pad - 74.0, r.top()), vec2(74.0, 24.0));
                if kit::secondary(ui, copy_r, &t!("build-backend-copy"), ("backend-fn-out-copy", kind.name())).clicked() {
                    ui.ctx().copy_text(pretty.clone());
                    kit::show_toast(ui.ctx(), &t!("build-backend-copied"));
                }
                kit::space(ui, 4.0);
                ui.horizontal(|ui| {
                    ui.add_space(pad);
                    let inner_w = (ui.available_width() - pad).max(160.0);
                    ui.allocate_ui_with_layout(vec2(inner_w, 164.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        json_output_box(ui, Id::new(("backend-fn-out", kind.name())), &pretty, 160.0);
                    });
                });
            }
            Err(err) => {
                ui.horizontal(|ui| {
                    ui.add_space(pad);
                    let inner_w = (ui.available_width() - pad).max(160.0);
                    ui.allocate_ui_with_layout(vec2(inner_w, 60.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        error_box(ui, err);
                    });
                });
            }
        }
    }

    card_frame_end(ui, bg, left, width, top);
    ui.ctx().data_mut(|d| d.insert_temp(job_id, job));
    if keep { v.func_invoke = Some(inv); }
}

pub(crate) fn settings(app: &mut FlowApp, ui: &mut Ui, content: Rect, kind: Kind) {
    let x = content.left() + 24.0;
    match kind {
        Kind::Firebase => crate::setting::project_setup::firebase::page::advanced_sections(app, ui, content, x),
        Kind::Supabase => crate::setting::integration::supabase::page::advanced_settings(app, ui, content, x),
        Kind::Appwrite => crate::setting::integration::appwrite::advanced_settings(app, ui, x),
        Kind::Sqlite => crate::setting::integration::sqlite::settings_view(app, ui, x),
    }
}
