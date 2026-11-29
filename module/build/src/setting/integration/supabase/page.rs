pub use fullapp_build_core::setting::integration::supabase::page::*;
use crate::studio::FlowApp;
use crate::core::model::Project;
use crate::setting::project_setup::environment::model::connection;
use crate::core::project_setting::supabase;
use fullapp_ui::control::{self as kit, regular, icon, lucide, semibold, space, text, Border, FieldOptions, BODY, NOTE};
use egui::{pos2, vec2, Align2, Color32, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub const CONSTANTS: &[(&str, char)] = &[
    ("Empty String", icon::TYPE), ("True", icon::TOGGLE_LEFT), ("False", icon::TOGGLE_LEFT), ("Null", icon::CIRCLE_HELP),
    ("Breakpoint Small", icon::PERCENT), ("Breakpoint Medium", icon::PERCENT), ("Breakpoint Large", icon::PERCENT),
    ("Infinity", icon::PERCENT), ("Empty List", icon::CIRCLE_HELP),
];

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut v = view(app, &ctx);
    kit::page(ui, "supabase-scroll", |ui, card, x| content(app, ui, &mut v, card, x));
    fullapp_ui::control::set(&ctx, VIEW, v);
    overlays(app, &ctx);
    fullapp_ui::control::toasts(&ctx);
}

fn view(app: &mut FlowApp, ctx: &egui::Context) -> View {
    let mut v: View = fullapp_ui::control::get(ctx, VIEW);
    let pass = ctx.cumulative_pass_nr();
    if v.pass + 1 < pass { v.tab = 0; v.panel = None; v.dialog = None; }
    v.pass = pass;
    poll(app, ctx, &mut v);
    v
}

pub fn section(app: &mut FlowApp, ui: &mut Ui, card: Rect, x: f32) {
    let ctx = ui.ctx().clone();
    let mut v = view(app, &ctx);
    let origin = ui.cursor().top();
    header(ui, x);
    let p = app.project.scope();
    let on = supabase::ENABLED.on(p);
    if let (_, Some(nv)) = kit::switch_label(ui, x, origin + 101.5, Id::new("supabase-enable"), &t!("build-setting-supabase-enable"), on, 42.0) {
        if nv { supabase::ENABLED.set(p, true); } else { reset(p); crate::core::project_setting::local::SUPABASE.clear(p); v.panel = None; }
    }
    kit::goto(ui, origin + 130.0);
    if on { body(app, ui, &mut v, card, x); }
    fullapp_ui::control::set(&ctx, VIEW, v);
}

pub fn overlays(app: &mut FlowApp, ctx: &egui::Context) {
    let mut v: View = fullapp_ui::control::get(ctx, VIEW);
    if v.panel.is_some() { panel(app.project.scope(), ctx, &mut v); }
    if v.dialog.is_some() { dialog(app, ctx, &mut v); }
    clear_schema_dialog(app.project.scope(), ctx);
    fullapp_ui::control::set(ctx, VIEW, v);
}

fn poll(app: &mut FlowApp, ctx: &egui::Context, v: &mut View) {
    let Some(job) = v.fetching.clone() else { return };
    let done = job.lock().ok().and_then(|mut j| j.take());
    let Some(result) = done else { ctx.request_repaint(); return };
    v.fetching = None;
    match result {
        Ok(schema) => match crate::setting::integration::supabase::backend::apply_schema(app.project.scope(), &schema) {
            Ok(n) => fullapp_ui::control::show_toast(ctx, &t!("build-setting-supabase-schema-fetched", count = n)),
            Err(e) => fullapp_ui::control::show_toast_kind(ctx, &e, true),
        },
        Err(e) => fullapp_ui::control::show_toast_kind(ctx, &shown_error(&e), true),
    }
}

fn shown_error(message: &str) -> String {
    if message == UNREACHABLE { t!("build-setting-supabase-unreachable") } else { message.to_string() }
}

fn header(ui: &mut Ui, x: f32) {
    let (docs, subtitle) = (t!("build-setting-integration-docs"), t!("build-setting-supabase-subtitle"));
    kit::header_chips(ui, x, "Supabase", &[(icon::BOOK_OPEN, docs.as_str(), DOCS)], &[(subtitle.as_str(), None)]);
}

fn content(app: &mut FlowApp, ui: &mut Ui, v: &mut View, card: Rect, x: f32) {
    let origin = ui.cursor().top();
    header(ui, x);
    kit::goto(ui, origin + 92.0);
    body(app, ui, v, card, x);
}

fn body(app: &mut FlowApp, ui: &mut Ui, v: &mut View, card: Rect, x: f32) {
    if crate::run::local_backend::supabase(&app.project) {
        let top = ui.cursor().top();
        let area = Rect::from_min_size(egui::pos2(x, top), vec2(fullapp_ui::control::WIDE, 600.0));
        let used = ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| crate::run::local_backend::settings_block(ui, app.project.scope(), true)).response.rect.height();
        kit::goto(ui, top + used + 16.0);
    }
    let right = x + fullapp_ui::control::WIDE;
    kit::fold_card(ui, Id::new("supabase-connection"), x, right, &t!("build-setting-supabase-connection"), None, |ui, top| {
        let self_hosted_tab = t!("build-setting-supabase-self-hosted");
        if let Some(t) = kit::tabs(ui, top + 79.0, Id::new("supabase-tabs"), &[(x + 36.0, "Supabase OAuth"), (x + 163.0, self_hosted_tab.as_str())], v.tab) { v.tab = t; }
        if v.tab == 0 { oauth(ui, x + 24.0, top); } else { self_hosted(app, ui, v, x + 24.0, right - 24.0, top); }
    });
    tables(app.project.scope(), ui, card, x);
    space(ui, 30.0);
}

fn oauth(ui: &mut Ui, x: f32, top: f32) {
    text(ui, pos2(x, top + 133.0), Align2::LEFT_CENTER, &t!("build-setting-supabase-sign-in"), regular(BODY), color(ui, Role::BuildSettingSupabaseNote));
    let b = Rect::from_min_size(pos2(x, top + 154.5), vec2(185.0, 32.0));
    let w = kit::accent_button(ui, b, icon::ZAP, &t!("build-setting-supabase-connect-to-supabase"), Id::new("supabase-connect"), true, regular(BODY));
    if w.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(OAUTH_URL)); }
    kit::goto(ui, top + 210.0);
}

fn self_hosted(app: &mut FlowApp, ui: &mut Ui, v: &mut View, x: f32, right: f32, top: f32) {
    let p = app.project.scope();
    let on = supabase::ENABLED.on(p);
    if !on {
        text(ui, pos2(x, top + 133.0), Align2::LEFT_CENTER, &t!("build-setting-supabase-self-hosted-text"), regular(BODY), color(ui, Role::BuildSettingSupabaseNote));
    }
    let cy = if on { top + 133.0 } else { top + 165.0 };
    if let (_, Some(nv)) = kit::switch_label(ui, x, cy, Id::new("supabase-self-hosted"), &t!("build-setting-supabase-enable-self-hosted"), on, 42.0) {
        if nv { supabase::ENABLED.set(p, true); } else { reset(p); v.panel = None; }
    }
    if !on { kit::goto(ui, top + 210.0); return; }
    let half = (right - 16.0 - x - 16.0) / 2.0;
    let key_x = x + half + 16.0;
    let (_, info) = kit::label_info(ui, x, top + 177.0, &t!("build-setting-supabase-api-url"), Some(t!("build-setting-supabase-tip-url").as_str()));
    let var_at = pos2(info.map_or(x + 70.0, |r| r.center().x + 24.0), top + 177.5);
    if variable_button(ui, var_at, Id::new("supabase-url-var")) { open_panel(p, v, Field::Url, var_at.y - 60.0); }
    let url_rect = Rect::from_min_size(pos2(x, top + 194.5), vec2(half, 32.0));
    let shown = |p: &Project, v: &View, target: Field| match v.panel.as_ref().filter(|pn| pn.target == target) {
        Some(pn) => pn.editing.clone().or_else(|| pn.before.clone()),
        None => variable(p, target),
    };
    if let Some(var) = shown(p, v, Field::Url) {
        bound_field(p, ui, v, url_rect, &var, Field::Url);
    } else {
        let key = connection(p, &supabase::URL);
        let hint = if key.is_set(p) { String::new() } else { t!("build-setting-integration-unset") };
        let saved = key.or(p, "");
        let e = kit::field_with(ui, url_rect, Id::new("supabase-url"), &saved, &hint, kit::any, Border::Normal, FieldOptions { clear: true, ..Default::default() });
        if e.changed { set_conn(p, &supabase::URL, e.text.trim().to_string()); }
    }
    let (_, info) = kit::label_info(ui, key_x, top + 177.0, &t!("build-setting-supabase-api-key"), Some(t!("build-setting-supabase-tip-key").as_str()));
    let kvar_at = pos2(info.map_or(key_x + 70.0, |r| r.center().x + 24.0), top + 177.5);
    if variable_button(ui, kvar_at, Id::new("supabase-key-var")) { open_panel(p, v, Field::AnonKey, kvar_at.y - 60.0); }
    let key_rect = Rect::from_min_size(pos2(key_x, top + 194.5), vec2(half, 32.0));
    let key_text = if let Some(var) = shown(p, v, Field::AnonKey) {
        bound_field(p, ui, v, key_rect, &var, Field::AnonKey);
        api_key(p)
    } else {
        let kkey = connection(p, &supabase::ANON_KEY);
        let hint = if kkey.is_set(p) { String::new() } else { t!("build-setting-integration-unset") };
        let saved = kkey.or(p, "");
        let e = kit::field_with(ui, key_rect, Id::new("supabase-key"), &saved, &hint, kit::any, Border::Normal, FieldOptions { secret: true, ..Default::default() });
        if e.changed { set_conn(p, &supabase::ANON_KEY, e.text.trim().to_string()); }
        e.text
    };
    let ready = !api_url(p).is_empty() && !api_key(p).is_empty();
    let b = Rect::from_min_size(pos2(x, top + 250.5), vec2(126.0, 32.0));
    let fetching = v.fetching.is_some() || v.dialog.is_some();
    let resp = if fetching {
        let r = kit::accent_button(ui, Rect::from_min_size(b.min, vec2(150.0, 32.0)), icon::LOADER, &t!("build-setting-supabase-getting-schema"), Id::new("supabase-get-schema"), false, regular(BODY));
        ui.ctx().request_repaint();
        r
    } else {
        kit::accent_button(ui, b, icon::DOWNLOAD, &t!("build-setting-supabase-get-schema"), Id::new("supabase-get-schema"), ready, regular(BODY))
    };
    if !ready { kit::tip_below(ui, Id::new("supabase-schema-tip"), resp.rect, &t!("build-setting-supabase-tip-schema")); }
    if ready && !fetching && resp.clicked() { v.dialog = Some(Dialog::new()); }
    let key = key_text.trim().to_string();
    if key.is_empty() { kit::goto(ui, top + 305.5); return; }
    let kind = key_kind(&key);
    let cy = top + 310.5;
    text(ui, pos2(x, cy), Align2::LEFT_CENTER, &t!("build-setting-supabase-stored-key"), regular(BODY), color(ui, Role::FormTextMuted));
    let pill = pill(ui, x + 74.0, cy, &kind_label(kind), color(ui, kind_role(kind)));
    text(ui, pos2(pill.right() + 10.0, cy + 1.0), Align2::LEFT_CENTER, &masked(&key), regular(NOTE), color(ui, Role::FormTextMuted));
    let pill_id = Id::new("supabase-pill");
    let _ = ui.interact(pill, pill_id, Sense::hover());
    let warning = if kind.secret() { Some((t!("build-setting-supabase-secret-warning"), false)) } else if kind == KeyKind::LegacyAnon { Some((t!("build-setting-supabase-legacy-warning"), true)) } else { None };
    let Some((message, legacy)) = warning else { kit::goto(ui, top + 344.5); return; };
    let box_top = top + 334.0;
    let wrap = if legacy { right - (x + 39.0) - 82.0 } else { right - (x + 39.0) - 20.0 };
    let mut job = egui::text::LayoutJob::single_section(message, egui::TextFormat { font_id: regular(BODY), color: color(ui, Role::FormText), line_height: Some(19.5), ..Default::default() });
    job.wrap.max_width = wrap;
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let rect = Rect::from_min_max(pos2(x, box_top), pos2(right, box_top + galley.size().y + 20.0));
    let (fill, edge, g, ink) = if legacy {
        (color(ui, Role::WarningFill), color(ui, Role::WarningEdge), icon::TRIANGLE_ALERT, color(ui, Role::Warning))
    } else {
        (color(ui, Role::DangerSurface), color(ui, Role::DangerEdge), icon::CIRCLE_ALERT, color(ui, Role::StatusOff))
    };
    ui.painter().rect(rect, 6, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    text(ui, pos2(x + 19.5, rect.top() + 19.5), Align2::CENTER_CENTER, &g.to_string(), lucide(13.0), ink);
    ui.painter().galley(pos2(x + 39.0, rect.top() + 10.0), galley, color(ui, Role::FormText));
    if legacy {
        let l = text(ui, pos2(right - 11.0, rect.top() + 19.5), Align2::RIGHT_CENTER, &t!("build-setting-supabase-learn-more"), semibold(BODY), color(ui, Role::Warning));
        let resp = ui.interact(l.expand(2.0), Id::new("supabase-learn-more"), Sense::click());
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(LEARN_MORE)); }
    }
    kit::goto(ui, rect.bottom() + 24.0);
}

fn flutterflow_icons(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("flutterflow-icons".into()))
}

fn describe(var: &UrlVariable) -> String {
    if var.source == "constant" { var.constant.clone() } else { t!("build-setting-supabase-text-combination") }
}

fn kind_label(kind: KeyKind) -> String {
    match kind {
        KeyKind::Unrecognised => t!("build-setting-supabase-unrecognised-key"),
        KeyKind::Publishable => t!("build-setting-supabase-publishable-key"),
        KeyKind::Secret => t!("build-setting-supabase-secret-key"),
        KeyKind::LegacyAnon => t!("build-setting-supabase-legacy-anon-key"),
        KeyKind::LegacyServiceRole => t!("build-setting-supabase-legacy-service-role-key"),
    }
}

fn kind_role(kind: KeyKind) -> Role {
    match kind {
        KeyKind::Unrecognised => Role::BuildSettingSupabaseKeyUnknown,
        KeyKind::Publishable => Role::StatusOn,
        KeyKind::Secret | KeyKind::LegacyServiceRole => Role::StatusOff,
        KeyKind::LegacyAnon => Role::Warning,
    }
}

fn dialog_error(message: &str) -> String {
    if message == ENTER_KEY { t!("build-setting-supabase-enter-a-key") } else if message == PUBLISHABLE_KEY { t!("build-setting-supabase-publishable-key-error") } else { message.to_string() }
}

fn bound_field(p: &Project, ui: &mut Ui, v: &mut View, rect: Rect, var: &UrlVariable, target: Field) {
    kit::field_frame(ui, rect, false, Border::Normal);
    text(ui, pos2(rect.left() + 17.0, rect.center().y), Align2::CENTER_CENTER, &icon::TYPE.to_string(), lucide(12.5), color(ui, Role::FormTextMuted));
    text(ui, pos2(rect.left() + 33.5, rect.center().y), Align2::LEFT_CENTER, &describe(var), semibold(BODY), color(ui, Role::Variable));
    let pencil = pos2(rect.right() - 27.0, rect.center().y);
    let r = Rect::from_center_size(pencil, vec2(20.0, 20.0));
    let resp = ui.interact(r, Id::new(("supabase-pencil", target.key().name())), Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 4, color(ui, Role::FormHover)); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    text(ui, pencil, Align2::CENTER_CENTER, &icon::PENCIL.to_string(), lucide(12.5), if resp.hovered() { color(ui, Role::FormText) } else { color(ui, Role::FormTextMuted) });
    if resp.clicked() {
        open_panel(p, v, target, pencil.y - 65.0);
        if let Some(pn) = &mut v.panel { pn.editing = Some(var.clone()); }
    }
}

fn pill(ui: &Ui, x: f32, cy: f32, label: &str, color: Color32) -> Rect {
    let galley = ui.painter().layout_no_wrap(label.to_string(), regular(NOTE), color);
    let rect = Rect::from_min_size(pos2(x, cy - 10.0), vec2(galley.size().x + 16.0, 20.0));
    ui.painter().rect(rect, 10, color.gamma_multiply(0.08), Stroke::new(1.0, color.gamma_multiply(0.45)), StrokeKind::Inside);
    ui.painter().galley(pos2(rect.left() + 8.0, cy - galley.size().y / 2.0), galley, color);
    rect
}

fn variable_button(ui: &mut Ui, at: egui::Pos2, id: Id) -> bool {
    let r = Rect::from_center_size(at, vec2(18.0, 18.0));
    let resp = ui.interact(r, id, Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    ui.painter().text(at, Align2::CENTER_CENTER, "\u{e986}", flutterflow_icons(13.0), color(ui, Role::Variable));
    kit::tip_below(ui, id.with("tip"), r.translate(vec2(0.0, 10.0)), &t!("build-setting-supabase-set-from-variable"));
    resp.clicked()
}

fn tables(p: &mut Project, ui: &mut Ui, _card: Rect, x: f32) {
    let list: Vec<_> = p.data_types.iter().filter(|t| t.folder == "Supabase").cloned().collect();
    if list.is_empty() { return; }
    space(ui, 16.0);
    let right = x + fullapp_ui::control::WIDE;
    kit::fold_card(ui, Id::new("supabase-tables"), x, right, &t!("build-setting-supabase-supabase-tables"), Some(t!("build-setting-supabase-below-are-your-tables").as_str()), |ui, top| {
        let mut y = top + 82.0;
        for t in &list {
            text(ui, pos2(x + 24.0, y), Align2::LEFT_CENTER, &t.name, semibold(BODY), color(ui, Role::FormText));
            let fields: Vec<String> = t.fields.iter().map(|f| format!("{} ({}{})", f.name, f.ty.label(), if f.is_list { "[]" } else { "" })).collect();
            let s = fields.join(", ");
            let h = kit::paragraph(ui, pos2(x + 200.0, y - 9.0), &s, regular(BODY), color(ui, Role::FormTextMuted), right - x - 224.0, 18.0).height();
            y += h.max(18.0) + 14.0;
        }
        let clear = Rect::from_min_size(pos2(x + 24.0, y), vec2(120.0, 32.0));
        if kit::button(ui, clear, icon::TRASH, &t!("build-setting-supabase-clear-schema"), Id::new("supabase-clear-schema")) {
            ui.ctx().data_mut(|d| d.insert_temp(Id::new(CLEAR_SCHEMA_DIALOG), true));
        }
        kit::goto(ui, y + 56.0);
    });
}

fn panel(p: &mut Project, ctx: &egui::Context, v: &mut View) {
    let Some(mut pn) = v.panel.take() else { return };
    let rect = Rect::from_min_size(pos2(PANEL_LEFT, pn.top), vec2(PANEL_W, PANEL_H));
    let mut close = false;
    let mut apply: Option<Option<UrlVariable>> = None;
    egui::Area::new(Id::new("supabase-variable-panel")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        let pt = ui.painter();
        pt.add(egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: color(ui, Role::BuildSettingSupabaseShadow) }.as_shape(rect, 10));
        pt.rect(rect, 10, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormTipEdge)), StrokeKind::Inside);
        let x = rect.left() + 11.5;
        let right = rect.right() - 11.5;
        if let Some(var) = pn.editing.as_mut() {
            text(ui, pos2(x, rect.top() + 20.0), Align2::LEFT_CENTER, &t!("build-setting-supabase-set-variable"), regular(NOTE), color(ui, Role::FormTextMuted));
            text(ui, pos2(x, rect.top() + 41.0), Align2::LEFT_CENTER, &t!("build-setting-supabase-type-string"), semibold(BODY), color(ui, Role::FormText));
            rule(ui, rect, rect.top() + 62.0);
            text(ui, pos2(x, rect.top() + 86.0), Align2::LEFT_CENTER, &t!("build-setting-supabase-variable"), regular(NOTE), color(ui, Role::FormTextMuted));
            text(ui, pos2(x, rect.top() + 111.0), Align2::LEFT_CENTER, &t!("build-setting-supabase-combine-text"), semibold(BODY), color(ui, Role::FormText));
            let preview = format!("\"{}\"", var.value());
            text(ui, pos2(x, rect.top() + 133.0), Align2::LEFT_CENTER, &preview, regular(NOTE), color(ui, Role::Variable));
            let pencil = pos2(rect.left() + 260.0, rect.top() + 86.0);
            if icon(ui, pencil, icon::PENCIL, Id::new("supabase-var-pencil"), Some(t!("build-setting-supabase-change-variable").as_str()), false) {
                pn.editing = None;
                return;
            }
            let dots = pos2(rect.left() + 286.0, rect.top() + 86.0);
            if icon(ui, dots, icon::ELLIPSIS_VERTICAL, Id::new("supabase-var-menu"), None, false) { pn.menu = !pn.menu; }
            rule(ui, rect, rect.top() + 154.0);
            let body_rect = Rect::from_min_max(pos2(rect.left() + 1.0, rect.top() + 155.0), pos2(rect.right() - 1.0, rect.bottom() - 57.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body_rect).layout(egui::Layout::top_down(egui::Align::Min)));
            let mut remove_text = None;
            egui::ScrollArea::vertical().id_salt("supabase-var-scroll").auto_shrink([false, false]).show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let top = ui.cursor().top();
                ui.set_width(body_rect.width());
                text(ui, pos2(x, top + 20.0), Align2::LEFT_CENTER, &t!("build-setting-supabase-combine-text"), semibold(BODY), color(ui, Role::FormText));
                let mut y = top + 47.0;
                for i in 0..var.texts.len() {
                    let l = text(ui, pos2(x + 26.0, y), Align2::LEFT_CENTER, &t!("build-setting-supabase-text-number", number = i + 1), regular(BODY), color(ui, Role::FormTextMuted));
                    let vb = pos2(l.right() + 13.0, y + 0.5);
                    let _ = variable_button(ui, vb, Id::new(("supabase-text-var", i)));
                    if icon(ui, pos2(rect.left() + 286.0, y), icon::TRASH, Id::new(("supabase-text-trash", i)), Some(t!("build-setting-supabase-remove-text").as_str()), true) { remove_text = Some(i); }
                    text(ui, pos2(x + 13.0, y + 29.0), Align2::CENTER_CENTER, &icon::GRIP_VERTICAL.to_string(), lucide(12.0), color(ui, Role::FormTextMuted));
                    let f = Rect::from_min_size(pos2(x + 36.0, y + 17.0), vec2(right - x - 38.0, 31.0));
                    let e = kit::field_with(ui, f, Id::new(("supabase-text", i)), &var.texts[i], "", kit::any, Border::Normal, FieldOptions::default());
                    if e.changed { var.texts[i] = e.text; }
                    y += 76.0;
                }
                let add = Rect::from_min_size(pos2(x + 2.0, y + 1.0), vec2(106.0, 30.0));
                if kit::button(ui, add, icon::PLUS, &t!("build-setting-supabase-add-text"), Id::new("supabase-add-text")) { var.texts.push(String::new()); }
                y += 52.0;
                ui.painter().hline(rect.x_range(), y, Stroke::new(1.0, color(ui, Role::FormRule)));
                text(ui, pos2(x, y + 29.0), Align2::LEFT_CENTER, &t!("build-setting-supabase-default-variable-value"), regular(BODY), color(ui, Role::BuildSettingSupabaseNote));
                let f = Rect::from_min_size(pos2(x + 2.0, y + 45.0), vec2(right - x - 2.0, 30.0));
                let e = kit::field_with(ui, f, Id::new("supabase-var-default"), &var.default, "", kit::any, Border::Normal, FieldOptions { clear: true, clear_always: true, ..Default::default() });
                if e.changed { var.default = e.text; }
                kit::goto(ui, y + 92.0);
            });
            if let Some(i) = remove_text { var.texts.remove(i); }
            rule(ui, rect, rect.bottom() - 56.0);
            if icon(ui, pos2(rect.left() + 29.5, rect.bottom() - 27.0), icon::TRASH, Id::new("supabase-var-remove"), Some(t!("build-setting-supabase-remove-variable").as_str()), true) { apply = Some(None); }
            let cancel = Rect::from_min_max(pos2(rect.left() + 125.5, rect.bottom() - 42.0), pos2(rect.left() + 199.5, rect.bottom() - 12.0));
            if fullapp_ui::control::secondary(ui, cancel, &t!("cancel"), "supabase-var-cancel").clicked() { apply = Some(pn.before.clone()); }
            let confirm = Rect::from_min_max(pos2(rect.left() + 209.5, rect.bottom() - 42.0), pos2(rect.left() + 288.5, rect.bottom() - 12.0));
            if kit::accent_button(ui, confirm, '\0', &t!("build-setting-supabase-confirm"), Id::new("supabase-var-confirm"), true, regular(BODY)).clicked() { apply = Some(Some(var.clone())); }
        } else {
            text(ui, pos2(x, rect.top() + 21.0), Align2::LEFT_CENTER, &t!("build-setting-supabase-set-variable"), semibold(BODY), color(ui, Role::FormText));
            text(ui, pos2(x, rect.top() + 42.0), Align2::LEFT_CENTER, &t!("build-setting-supabase-type-string"), regular(NOTE), color(ui, Role::FormTextMuted));
            if icon(ui, pos2(rect.left() + 290.5, rect.top() + 23.0), icon::X, Id::new("supabase-var-close"), None, false) { apply = Some(pn.before.clone()); }
            let f = Rect::from_min_max(pos2(x, rect.top() + 62.0), pos2(right, rect.top() + 92.0));
            kit::field_frame(ui, f, true, Border::Normal);
            text(ui, pos2(f.left() + 13.0, f.center().y), Align2::CENTER_CENTER, &icon::SEARCH.to_string(), lucide(12.5), color(ui, Role::FormText));
            let sid = Id::new("supabase-var-search");
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(f.left() + 28.0, f.top()), f.max)).layout(egui::Layout::left_to_right(egui::Align::Center)));
            child.add_sized(vec2(f.width() - 30.0, f.height()), egui::TextEdit::singleline(&mut pn.query).id(sid).frame(false).vertical_align(egui::Align::Center)
                .font(regular(BODY)).text_color(color(ui, Role::FormText)).hint_text(egui::RichText::new(t!("build-setting-supabase-search-variables")).color(color(ui, Role::FormTextMuted)).font(regular(BODY))));
            if !ui.memory(|m| m.focused().is_some()) { ui.memory_mut(|m| m.request_focus(sid)); }
            rule(ui, rect, rect.top() + 105.0);
            let list_rect = Rect::from_min_max(pos2(rect.left() + 1.0, rect.top() + 106.0), pos2(rect.right() - 1.0, rect.bottom() - 4.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(list_rect).layout(egui::Layout::top_down(egui::Align::Min)));
            let q = pn.query.trim().to_lowercase();
            let matches = |s: &str| q.is_empty() || s.to_lowercase().contains(&q);
            let (combine, constants) = (t!("build-setting-supabase-combine-text"), t!("build-setting-supabase-constants"));
            egui::ScrollArea::vertical().id_salt("supabase-var-sources").auto_shrink([false, false]).show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.set_width(list_rect.width());
                let top = ui.cursor().top();
                kit::caps(ui, x, top + 21.5, &t!("build-setting-supabase-source"), kit::CapsStyle::SUPABASE);
                let mut y = top + 49.0;
                if matches(&combine) {
                    if source_row(ui, rect, y, x + 8.0, icon::TYPE, &combine, None, Id::new("supabase-src-combine")) { pn.editing = Some(UrlVariable::combine()); }
                    y += 32.0;
                }
                let any_constant = CONSTANTS.iter().any(|(n, _)| matches(n));
                if matches(&constants) || any_constant {
                    let chevron = if pn.constants_open || !q.is_empty() { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT };
                    if source_row(ui, rect, y, x + 8.0, icon::LOCK, &constants, Some(chevron), Id::new("supabase-src-constants")) { pn.constants_open = !pn.constants_open; }
                    y += 32.0;
                    if pn.constants_open || !q.is_empty() {
                        for (name, g) in CONSTANTS {
                            if !matches(name) && !matches(&constants) { continue; }
                            if source_row(ui, rect, y, x + 34.0, *g, name, None, Id::new(("supabase-src-const", *name))) { apply = Some(Some(UrlVariable::constant(name))); }
                            y += 32.0;
                        }
                    }
                }
                if y == top + 49.0 { text(ui, pos2(x, y), Align2::LEFT_CENTER, &t!("build-setting-supabase-no-results-found"), regular(BODY), color(ui, Role::FormTextMuted)); y += 32.0; }
                kit::goto(ui, y);
            });
        }
    });
    if apply.is_none() && pn.editing.is_some() && pn.menu {
        let menu = Rect::from_min_size(pos2(rect.left() + 276.5, rect.top() + 102.0), vec2(238.0, 83.0));
        egui::Area::new(Id::new("supabase-var-menu-popup")).order(egui::Order::Tooltip).fixed_pos(menu.min).show(ctx, |ui| {
            ui.allocate_rect(menu, Sense::click());
            ui.painter().rect(menu, 8, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormTipEdge)), StrokeKind::Inside);
            if menu_row(ui, menu, menu.top() + 21.5, icon::COPY, &t!("build-setting-supabase-copy-variable"), color(ui, Role::FormText), Id::new("supabase-copy-var")) {
                if let Some(var) = &pn.editing { ctx.copy_text(serde_json::to_string(var).unwrap_or_default()); }
                pn.menu = false;
            }
            ui.painter().hline(menu.x_range(), menu.top() + 42.5, Stroke::new(1.0, color(ui, Role::FormRule)));
            if menu_row(ui, menu, menu.top() + 63.0, icon::TRASH, &t!("build-setting-supabase-remove-variable-menu"), color(ui, Role::ErrorText), Id::new("supabase-remove-var")) { apply = Some(None); }
        });
        if ctx.input(|i| i.pointer.any_pressed()) && !ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| menu.contains(p) || Rect::from_center_size(pos2(rect.left() + 286.0, rect.top() + 86.0), vec2(20.0, 20.0)).contains(p)) {
            pn.menu = false;
        }
    }
    let outside = ctx.input(|i| i.pointer.any_pressed()) && !ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| rect.contains(p) || (pn.menu && Rect::from_min_size(pos2(rect.left() + 276.5, rect.top() + 102.0), vec2(238.0, 83.0)).contains(p)));
    if apply.is_none() && (outside || ctx.input(|i| i.key_pressed(Key::Escape))) && !close { apply = Some(pn.before.clone()); }
    match apply {
        Some(value) => {
            let vkey = pn.target.variable();
            match value {
                Some(var) => { set_conn(p, &vkey, serde_json::to_string(&var).unwrap_or_default()); }
                None => {
                    let key = connection(p, &vkey);
                    key.clear(p);
                    if pn.before.is_some() || pn.editing.is_some() { set_conn(p, &pn.target.key(), String::new()); }
                }
            }
            close = true;
        }
        None => {}
    }
    if !close { v.panel = Some(pn); }
}

fn rule(ui: &Ui, rect: Rect, y: f32) {
    ui.painter().hline(rect.x_range(), y, Stroke::new(1.0, color(ui, Role::FormRule)));
}

fn icon(ui: &mut Ui, at: egui::Pos2, g: char, id: Id, tooltip: Option<&str>, danger: bool) -> bool {
    let resp = kit::icon_box(ui, at, g, id, kit::IconLook::SETTINGS, danger);
    if let Some(t) = tooltip { kit::tip_below(ui, id.with("tip"), Rect::from_center_size(at, vec2(22.0, 22.0)), t); }
    resp.clicked()
}

#[allow(clippy::too_many_arguments)]
fn source_row(ui: &mut Ui, panel: Rect, cy: f32, gx: f32, g: char, name: &str, chevron: Option<char>, id: Id) -> bool {
    let r = Rect::from_min_max(pos2(panel.left() + 4.0, cy - 15.0), pos2(panel.right() - 4.0, cy + 15.0));
    let resp = ui.interact(r, id, Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 6, color(ui, Role::FormHover)); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    text(ui, pos2(gx, cy), Align2::CENTER_CENTER, &g.to_string(), lucide(13.0), color(ui, Role::FormTextMuted));
    text(ui, pos2(gx + 18.0, cy), Align2::LEFT_CENTER, name, regular(BODY), color(ui, Role::FormText));
    if let Some(c) = chevron { text(ui, pos2(panel.right() - 18.0, cy), Align2::CENTER_CENTER, &c.to_string(), lucide(13.0), color(ui, Role::FormTextMuted)); }
    resp.clicked()
}

fn menu_row(ui: &mut Ui, menu: Rect, cy: f32, g: char, name: &str, ink: Color32, id: Id) -> bool {
    let r = Rect::from_min_max(pos2(menu.left() + 4.0, cy - 16.0), pos2(menu.right() - 4.0, cy + 16.0));
    let resp = ui.interact(r, id, Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 6, color(ui, Role::FormHover)); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    text(ui, pos2(menu.left() + 20.0, cy), Align2::CENTER_CENTER, &g.to_string(), lucide(13.0), ink);
    text(ui, pos2(menu.left() + 36.0, cy), Align2::LEFT_CENTER, name, regular(BODY), ink);
    resp.clicked()
}

fn dialog(app: &mut FlowApp, ctx: &egui::Context, v: &mut View) {
    let Some(mut d) = v.dialog.take() else { return };
    let dimmed = kit::dim(ctx, "supabase-dialog-dim");
    let screen = ctx.content_rect();
    let h: f32 = if let Some(e) = d.error { 286.0 + if e.len() > 60 { 36.0 } else { 18.0 } } else { 286.0 };
    let rect = Rect::from_min_size(pos2((screen.center().x - 218.0).round(), (502.5 - h / 2.0).round()), vec2(436.0, h));
    let mut close = dimmed || ctx.input(|i| i.key_pressed(Key::Escape));
    let mut fetch = false;
    egui::Area::new(Id::new("supabase-secret-dialog")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        let pt = ui.painter();
        pt.add(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: color(ui, Role::BuildSettingSupabaseDialogShadow) }.as_shape(rect, 12));
        pt.rect(rect, 12, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormTipEdge)), StrokeKind::Inside);
        let x = rect.left() + 29.0;
        text(ui, pos2(x, rect.top() + 43.5), Align2::LEFT_CENTER, &t!("build-setting-supabase-enter-secret-key"), semibold(18.0), color(ui, Role::FormText));
        if icon(ui, pos2(rect.right() - 41.5, rect.top() + 43.0), icon::X, Id::new("supabase-dialog-close"), Some(t!("close").as_str()), false) { close = true; }
        kit::paragraph(ui, pos2(x, rect.top() + 68.5), &t!("build-setting-supabase-dialog-text"), regular(BODY), color(ui, Role::FormTextMuted), 374.0, 18.5);
        let f = Rect::from_min_size(pos2(x, rect.top() + 163.5), vec2(377.0, 33.0));
        let id = Id::new("supabase-dialog-key");
        if !ui.memory(|m| m.focused().is_some()) { ui.memory_mut(|m| m.request_focus(id)); }
        let border = if d.error.is_some() { Border::Error } else { Border::Normal };
        let shown_id = id.with("shown");
        ui.ctx().data_mut(|dd| dd.insert_temp(shown_id, d.shown));
        let e = kit::field_with(ui, f, id, &d.key, &t!("build-setting-supabase-dialog-hint"), kit::any, border, FieldOptions { secret: true, ..Default::default() });
        d.shown = ui.ctx().data(|dd| dd.get_temp::<bool>(shown_id).unwrap_or(false));
        if e.changed { d.key = e.text.clone(); d.error = None; }
        if e.focused { ui.ctx().data_mut(|dd| dd.insert_temp(id.with("draft"), d.key.clone())); }
        let mut by = rect.top() + 225.5;
        if let Some(err) = d.error {
            let r = kit::paragraph(ui, pos2(x, f.bottom() + 9.0), &dialog_error(err), regular(NOTE), color(ui, Role::ErrorText), 377.0, 17.0);
            by += r.height() + 2.0;
        }
        let fetch_rect = Rect::from_min_size(pos2(rect.right() - 147.0, by), vec2(118.0, 31.0));
        let cancel = Rect::from_min_size(pos2(fetch_rect.left() - 84.0, by), vec2(75.0, 31.0));
        if fullapp_ui::control::secondary(ui, cancel, &t!("cancel"), "supabase-dialog-cancel").clicked() { close = true; }
        if kit::accent_button(ui, fetch_rect, '\0', &t!("build-setting-supabase-fetch-schema"), Id::new("supabase-dialog-fetch"), true, regular(BODY)).clicked() || e.enter_pressed(ui) { fetch = true; }
    });
    if fetch {
        let key = d.key.trim().to_string();
        match key_kind(&key) {
            _ if key.is_empty() => { d.error = Some(ENTER_KEY); }
            KeyKind::Publishable | KeyKind::LegacyAnon => { d.error = Some(PUBLISHABLE_KEY); }
            kind => {
                start_fetch(&app.project, v, key, kind, ctx);
                return;
            }
        }
    }
    if !close { v.dialog = Some(d); }
}

trait EnterPressed { fn enter_pressed(&self, ui: &Ui) -> bool; }
impl EnterPressed for kit::FieldEdit {
    fn enter_pressed(&self, ui: &Ui) -> bool { self.left && ui.input(|i| i.key_pressed(Key::Enter)) }
}

fn start_fetch(p: &Project, v: &mut View, key: String, kind: KeyKind, ctx: &egui::Context) {
    let url = api_url(p).trim_end_matches('/').to_string();
    let schema = supabase::SCHEMA.get(p);
    let job = std::sync::Arc::new(std::sync::Mutex::new(None));
    v.fetching = Some(job.clone());
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let result = fetch_schema(&url, &schema_headers(&key, kind, &schema));
        if let Ok(mut j) = job.lock() { *j = Some(result); }
        ctx.request_repaint();
    });
}

pub fn fetch_schema(url: &str, headers: &[(String, String)]) -> Result<serde_json::Value, String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) { return Err(UNREACHABLE.into()); }
    crate::setting::integration::service_request::request(&format!("{url}/rest/v1/"), headers, None).map_err(|e| {
        if e == t!("build-setting-request-could-not-reach-the-server") || e == t!("build-setting-request-enter-an-http-url") { UNREACHABLE.to_string() } else { e }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const JWT_ANON: &str = "eyJhbGciOiJIUzI1NiJ9.eyJyb2xlIjoiYW5vbiJ9.fake";
    const JWT_SERVICE: &str = "eyJhbGciOiJIUzI1NiJ9.eyJyb2xlIjoic2VydmljZV9yb2xlIn0.fake";

    #[test]
    fn keys_are_named_from_their_prefix() {
        assert_eq!(key_kind("fake-key"), KeyKind::Unrecognised);
        assert_eq!(key_kind("eyJfake"), KeyKind::Unrecognised);
        assert_eq!(key_kind("sb_publishable_fake"), KeyKind::Publishable);
        assert_eq!(key_kind("sb_secret_fake"), KeyKind::Secret);
        assert_eq!(key_kind(JWT_ANON), KeyKind::LegacyAnon);
        assert_eq!(key_kind(JWT_SERVICE), KeyKind::LegacyServiceRole);
        assert_eq!(masked("sb_publishable_fake"), "sb_publishable_••••fake");
        assert_eq!(masked("sb_secret_fake"), "sb_secret_••••");
        assert_eq!(masked(JWT_ANON), "eyJ••••");
        assert_eq!(masked("fake-key"), "••••");
    }

    #[test]
    fn issues_follow_the_original() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        assert!(issues(&p).is_empty());
        supabase::ENABLED.set(&mut p, true);
        let i: Vec<String> = issues(&p).into_iter().map(|(_, m)| m).collect();
        assert_eq!(i, ["Supabase Setup: Project uses Supabase but Project URL is not valid", "Supabase Setup: Project uses Supabase but API key is not valid"]);
        supabase::URL.set(&mut p, "pas-une-url");
        supabase::ANON_KEY.set(&mut p, "");
        assert_eq!(issues(&p).len(), 1);
        assert!(issues(&p)[0].1.ends_with("API key is not specified"));
        supabase::ANON_KEY.set(&mut p, JWT_SERVICE);
        assert!(issues(&p)[0].1.contains("secret key detected for Production"));
        supabase::ANON_KEY.set(&mut p, "sb_publishable_fake");
        assert!(issues(&p).is_empty());
        reset(&mut p);
        assert!(issues(&p).is_empty());
        assert!(!supabase::URL.is_set(&p) && !supabase::ANON_KEY.is_set(&p));
    }

    #[test]
    fn the_url_variable_gives_the_combined_text() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        supabase::ENABLED.set(&mut p, true);
        let var = UrlVariable { source: "combine".into(), texts: vec!["https://abc".into(), ".supabase.co".into()], default: String::new(), constant: String::new() };
        supabase::URL_VARIABLE.store(&mut p, &var);
        assert_eq!(api_url(&p), "https://abc.supabase.co");
        let empty = UrlVariable { texts: vec![String::new()], default: "https://d.example".into(), ..var };
        supabase::URL_VARIABLE.store(&mut p, &empty);
        assert_eq!(api_url(&p), "https://d.example");
        assert_eq!(UrlVariable::constant("Empty String").value(), "");
    }

    #[test]
    fn an_unreachable_instance_gives_the_original_message() {
        assert_eq!(fetch_schema("pas-une-url", &[]).unwrap_err(), UNREACHABLE);
        assert_eq!(fetch_schema("https://fake-test.invalid", &[]).unwrap_err(), UNREACHABLE);
    }

    #[test]
    fn the_schema_of_a_real_instance_is_imported() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(std::time::Duration::from_secs(30))).unwrap();
            let mut buffer = [0; 8192];
            let mut length = 0;
            while !buffer[..length].windows(4).any(|w| w == b"\r\n\r\n") && length < buffer.len() {
                let read = stream.read(&mut buffer[length..]).unwrap();
                if read == 0 { break; }
                length += read;
            }
            let headers = String::from_utf8_lossy(&buffer[..length]).to_lowercase();
            assert!(headers.starts_with("get /rest/v1/ "));
            assert!(headers.contains("apikey: sb_secret_abc"));
            assert!(!headers.contains("authorization:"));
            let body = serde_json::json!({"definitions":{"profiles":{"properties":{
                "created_at":{"type":"string","format":"timestamptz"},
                "scores":{"type":"array","items":{"type":"integer"}}
            }}}}).to_string();
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/openapi+json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body).unwrap();
        });
        let schema = fetch_schema(&format!("http://{address}"), &schema_headers("sb_secret_abc", KeyKind::Secret, "public")).unwrap();
        server.join().unwrap();
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        assert_eq!(crate::setting::integration::supabase::backend::apply_schema(&mut p, &schema).unwrap(), 1);
        let fields = &p.data_types.iter().find(|t| t.folder == "Supabase" && t.name == "profiles").unwrap().fields;
        assert_eq!(fields.iter().find(|f| f.name == "created_at").unwrap().ty, crate::core::model::VarType::DateTime);
        assert!(fields.iter().find(|f| f.name == "scores").unwrap().is_list);
        assert!(schema_headers("eyJ.x.y", KeyKind::LegacyServiceRole, "public").iter().any(|(k, _)| k == "Authorization"));
    }
}

pub(crate) fn clear_schema_dialog(p: &mut Project, ctx: &egui::Context) {
    let id = egui::Id::new(CLEAR_SCHEMA_DIALOG);
    if !ctx.data_mut(|d| d.get_temp::<bool>(id).unwrap_or(false)) {
        return;
    }
    let mut close = false;
    let response = egui::Modal::new(id.with("modal")).show(ctx, |ui| {
        ui.set_width(420.0_f32.min(ctx.content_rect().width() - 60.0));
        let ink = color(ui, Role::Text);
        ui.label(egui::RichText::new(t!("build-setting-supabase-clear-the-schema")).font(fullapp_ui::control::bold(15.0)).color(ink));
        ui.add_space(12.0);
        fullapp_ui::control::note(ui, &t!("build-setting-supabase-removes-the-imported-tables"));
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            if ui.button(t!("cancel")).clicked() {
                close = true;
            }
            if fullapp_ui::control::filled_button(ui, None, &t!("build-setting-supabase-clear-schema")).clicked() {
                p.data_types.retain(|t| t.folder != "Supabase");
                supabase::SCHEMA_JSON.clear(p);
                close = true;
            }
        });
    });
    if close || response.should_close() {
        ctx.data_mut(|d| d.remove::<bool>(id));
    }
}
