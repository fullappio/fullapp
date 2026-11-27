//! Publish as Library's dialogs: « Add Library Value » as FlutterFlow Studio 7.2.44 draws it (captures 16-28: Name
//! and its checks, the 13 Data Types with their list, the Data Type and Enum choices, an Action's parameters, Nullable,
//! Cancel and Create), and the confirmation FullApp asks before deleting a value (the original deletes at once).
use super::*;

// Colours sampled on the captures.
const DIALOG_EDGE: Color32 = Color32::from_rgb(0x20, 0x23, 0x28);
const DIALOG_FOCUS: Color32 = Color32::from_rgb(0x60, 0x55, 0xEF);
const CANCEL_FILL: Color32 = Color32::from_rgb(0x18, 0x1B, 0x1F);
const CANCEL_EDGE: Color32 = Color32::from_rgb(0x28, 0x2B, 0x31);
const CHECK_EDGE: Color32 = Color32::from_rgb(0x3F, 0x44, 0x4A);
const PARAM_EDGE: Color32 = Color32::from_rgb(0x22, 0x26, 0x2C);
/// A type's glyph in the lists (bindings::chip's grey).
const GLYPH: Color32 = Color32::from_rgb(0xA0, 0xA6, 0xAD);
const LINK: Color32 = Color32::from_rgb(0x7E, 0x73, 0xF9);
const DELETE_FILL: Color32 = Color32::from_rgb(0xD9, 0x3F, 0x3F);
/// The page behind a dialog, darkened (0x16181B → 0x0C0E0F).
const VEIL: u8 = 115;

const WIDTH: f32 = 440.0;
const PAD: f32 = 25.0;

#[derive(Clone, Default)]
struct ParamDraft { param: Param, folded: bool, error: Option<String>, type_error: bool, filter: String, open: bool, hi: Option<usize>, focus: u8 }

#[derive(Clone, Default)]
struct Draft {
    value: LibValue,
    error: Option<String>,
    params: Vec<ParamDraft>,
    type_open: bool,
    sub_open: bool,
    /// Frames left to ask the focus for the name (an Area is not shown on its first frame, which drops a focus).
    focus_name: u8,
    height: f32,
}

fn draft_id() -> Id { Id::new("library-add-dialog") }
fn delete_id() -> Id { Id::new("library-delete-dialog") }
fn name_id() -> Id { Id::new("library-add-name") }

/// Opens « Add Library Value » (String, Nullable, the name focused).
pub fn open(ctx: &egui::Context) {
    ctx.data_mut(|d| {
        d.remove::<String>(name_id().with("draft"));
        d.insert_temp(draft_id(), Draft { focus_name: 3, height: 316.0, ..Default::default() });
    });
}
/// Asks before deleting the value `i`.
pub fn confirm_delete(ctx: &egui::Context, i: usize) { ctx.data_mut(|d| d.insert_temp(delete_id(), i)); }

pub fn show(app: &mut FlowApp, ui: &mut Ui) {
    add_dialog(app, ui);
    delete_dialog(app, ui);
}

fn veil(ui: &mut Ui, screen: Rect) {
    let (r, _) = ui.allocate_exact_size(screen.size(), Sense::click());
    ui.painter().rect_filled(r, 0, Color32::from_black_alpha(VEIL));
}

/// A field of the dialog: kit::edit with the dialog's lighter focus edge.
fn field(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str, allow: fn(char) -> bool, error: bool) -> kit::Edit {
    let focused = ui.memory(|m| m.has_focus(id));
    let e = kit::edit(ui, rect, id, saved, hint, allow, if error { kit::Border::Error } else { kit::Border::Normal });
    if focused && !error {
        let p = ui.painter();
        p.rect_stroke(rect, 6, Stroke::new(1.0, DIALOG_FOCUS), StrokeKind::Inside);
        p.rect_stroke(rect.shrink(1.0), 5, Stroke::new(1.0, DIALOG_FOCUS.gamma_multiply(0.35)), StrokeKind::Inside);
    }
    e
}

/// A select box: the type's glyph, its name and the chevron; its response.
fn select_box(ui: &mut Ui, rect: Rect, id: Id, glyph: Option<char>, text: &str, placeholder: bool) -> egui::Response {
    let resp = ui.interact(rect, id, Sense::click());
    kit::field_frame(ui, rect, false, kit::Border::Normal);
    let p = ui.painter();
    let tx = match glyph {
        Some(g) => { p.text(pos2(rect.left() + 17.0, rect.center().y), Align2::CENTER_CENTER, g.to_string(), type_font(14.0), GLYPH); rect.left() + 33.0 }
        None => rect.left() + 10.0,
    };
    p.text(pos2(tx, rect.center().y), Align2::LEFT_CENTER, text, body(BODY), if placeholder { MUTED } else { TEXT });
    p.text(pos2(rect.right() - 16.5, rect.center().y + 0.5), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide(13.0), MUTED);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}

/// The list of a select under `anchor`: `rows` (glyph, text), `row_h` each, at most `max_h` high, scrolled to keep
/// `hi` in view; the current one ticked. The row clicked, and whether a click fell outside it.
#[allow(clippy::too_many_arguments)]
fn list(ui: &Ui, id: Id, anchor: Rect, gap: f32, rows: &[(Option<char>, String)], current: Option<usize>, hi: Option<usize>, row_h: f32, max_h: f32, text_x: f32, glyph_x: f32) -> (Option<usize>, bool) {
    let content_h = rows.len().max(1) as f32 * row_h + 8.0;
    let h = content_h.min(max_h);
    let rect = Rect::from_min_size(pos2(anchor.left(), anchor.bottom() + gap), vec2(anchor.width(), h));
    let mut picked = None;
    let area = egui::Area::new(id).order(egui::Order::Tooltip).fixed_pos(rect.min).show(ui.ctx(), |ui| {
        let (m, _) = ui.allocate_exact_size(rect.size(), Sense::click());
        let p = ui.painter();
        p.add(egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(80) }.as_shape(m, 6));
        p.rect(m, 6, PANEL, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
        let inner = m.shrink2(vec2(1.0, 4.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
        child.set_clip_rect(inner);
        child.spacing_mut().scroll.floating_width = 6.0;
        child.spacing_mut().scroll.bar_outer_margin = 4.0;
        egui::ScrollArea::vertical().id_salt(id.with("scroll")).max_height(inner.height()).auto_shrink([false, false]).show(&mut child, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            if rows.is_empty() {
                let (r, _) = ui.allocate_exact_size(vec2(inner.width(), row_h), Sense::hover());
                ui.painter().text(pos2(r.left() + text_x - 4.0, r.center().y), Align2::LEFT_CENTER, "No matches", body(BODY), MUTED);
            }
            let any_hovered = ui.rect_contains_pointer(inner);
            for (i, (glyph, text)) in rows.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(vec2(inner.width(), row_h), Sense::click());
                let item = r.shrink2(vec2(4.0, 0.0));
                let lit = if any_hovered { ui.rect_contains_pointer(r) } else { hi.or(current) == Some(i) };
                if lit { ui.painter().rect_filled(item.shrink2(vec2(0.0, 1.0)), 4, MENU_HIGHLIGHT); }
                if let Some(g) = glyph { ui.painter().text(pos2(item.left() + glyph_x, item.center().y), Align2::CENTER_CENTER, g.to_string(), type_font(14.0), GLYPH); }
                ui.painter().text(pos2(item.left() + text_x, item.center().y), Align2::LEFT_CENTER, text, body(BODY), TEXT);
                if Some(i) == current {
                    ui.painter().text(pos2(item.right() - 14.5, item.center().y), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(13.0), TEXT);
                }
                if hi == Some(i) && ui.input(|inp| inp.key_pressed(Key::ArrowDown) || inp.key_pressed(Key::ArrowUp)) { ui.scroll_to_rect(r, None); }
                if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                if resp.clicked() { picked = Some(i); }
            }
        });
    });
    let released = ui.input(|i| i.pointer.any_released());
    let at = ui.input(|i| i.pointer.interact_pos()).unwrap_or_default();
    (picked, released && picked.is_none() && !area.response.rect.contains(at))
}

fn checkbox(ui: &mut Ui, x: f32, cy: f32, id: Id, label: &str, on: bool) -> Option<bool> {
    let b = Rect::from_min_size(pos2(x, cy - 7.5), vec2(15.0, 15.0));
    let p = ui.painter();
    if on {
        p.rect_filled(b, 3, ACCENT);
        p.text(b.center(), Align2::CENTER_CENTER, icon::CHECK.to_string(), lucide(11.0), Color32::WHITE);
    } else {
        p.rect_stroke(b, 3, Stroke::new(1.0, CHECK_EDGE), StrokeKind::Inside);
    }
    let l = kit::text(ui, pos2(b.right() + 7.0, cy), Align2::LEFT_CENTER, label, body(BODY), MUTED);
    let resp = ui.interact(b.union(l).expand(3.0), id, Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp.clicked().then_some(!on)
}

/// An outlined dialog button (Cancel; « + Add Parameter »).
fn outlined(ui: &mut Ui, rect: Rect, id: Id, glyph: Option<char>, label: &str) -> egui::Response {
    let resp = ui.interact(rect, id, Sense::click());
    let p = ui.painter();
    p.rect(rect, 6, if resp.hovered() { MENU_HIGHLIGHT } else { CANCEL_FILL }, Stroke::new(1.0, CANCEL_EDGE), StrokeKind::Inside);
    match glyph {
        Some(g) => {
            p.text(pos2(rect.left() + 24.0, rect.center().y), Align2::CENTER_CENTER, g.to_string(), lucide(13.0), TEXT);
            p.text(pos2(rect.left() + 38.0, rect.center().y), Align2::LEFT_CENTER, label, body(BODY), TEXT);
        }
        None => { p.text(rect.center(), Align2::CENTER_CENTER, label, body(BODY), TEXT); }
    }
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}
fn filled(ui: &mut Ui, rect: Rect, id: Id, label: &str, fill: Color32, hover: Color32) -> egui::Response {
    let resp = ui.interact(rect, id, Sense::click());
    ui.painter().rect_filled(rect, 6, if resp.hovered() { hover } else { fill });
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, body(BODY), Color32::WHITE);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}

fn add_dialog(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let Some(mut d) = ctx.data(|m| m.get_temp::<Draft>(draft_id())) else { return };
    let screen = ctx.content_rect();
    let height = d.height.clamp(100.0, screen.height() - 40.0);
    let rect = Rect::from_center_size(screen.center(), vec2(WIDTH, height.round()));
    let mut close = false;
    let mut create = false;
    let mut to_data_types = false;
    let lists_open = d.type_open || d.sub_open || d.params.iter().any(|p| p.open);
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        if lists_open { d.type_open = false; d.sub_open = false; for p in &mut d.params { p.open = false; } } else { close = true; }
    }
    let mut content_h = d.height;
    egui::Area::new(Id::new("library-add-veil")).order(egui::Order::Foreground).fixed_pos(screen.min).show(&ctx, |ui| {
        veil(ui, screen);
        let p = ui.painter();
        p.add(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(110) }.as_shape(rect, 12));
        p.rect(rect, 12, PANEL, Stroke::new(1.0, DIALOG_EDGE), StrokeKind::Inside);
        let inner = rect.shrink(1.0);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
        child.set_clip_rect(inner);
        let out = egui::ScrollArea::vertical().id_salt("library-add-scroll").max_height(inner.height()).auto_shrink([false, false]).show(&mut child, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_width(inner.width());
            let x = rect.left() + PAD;
            let w = WIDTH - 2.0 * PAD;
            body_of(app, ui, &mut d, x, w, &mut close, &mut create, &mut to_data_types);
        });
        content_h = out.content_size.y + 2.0;
    });
    if (content_h - d.height).abs() > 0.5 { d.height = content_h; ctx.request_repaint(); }
    if create {
        let mut list = values(&app.project);
        let others: Vec<&str> = list.iter().map(|v| v.name.as_str()).collect();
        d.error = name_error(&d.value.name, &others);
        let names: Vec<String> = d.params.iter().map(|p| p.param.name.clone()).collect();
        let mut ok = d.error.is_none();
        if d.value.ty == "Action" {
            for (i, pd) in d.params.iter_mut().enumerate() {
                let others: Vec<&str> = names.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, n)| n.as_str()).collect();
                pd.error = name_error(&pd.param.name, &others);
                pd.type_error = pd.param.ty.is_empty();
                if pd.error.is_some() || pd.type_error { ok = false; pd.folded = false; }
            }
        }
        if ok {
            let mut v = d.value.clone();
            if v.ty == "Action" { v.params = d.params.iter().map(|p| p.param.clone()).collect(); } else { v.params.clear(); }
            if !matches!(v.ty.as_str(), "Data Type" | "Enum") { v.data_type.clear(); }
            list.push(v);
            store(app.project.scope(), &list);
            close = true;
        }
    }
    if to_data_types {
        app.left = crate::app::LeftTab::DataTypes;
        close = true;
    }
    ctx.data_mut(|m| if close { m.remove::<Draft>(draft_id()); m.remove::<String>(name_id().with("draft")); } else { m.insert_temp(draft_id(), d); });
}

#[allow(clippy::too_many_arguments)]
fn body_of(app: &mut FlowApp, ui: &mut Ui, d: &mut Draft, x: f32, w: f32, close: &mut bool, create: &mut bool, to_data_types: &mut bool) {
    kit::space(ui, 26.5);
    let r = kit::row(ui, 18.0);
    kit::text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, "Add Library Value", kit::semibold(14.0), TEXT);
    kit::space(ui, 12.0);
    let r = kit::row(ui, 16.0);
    kit::text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, "Name", body(BODY), MUTED);
    kit::space(ui, 9.5);
    let r = kit::row(ui, FIELD);
    let f = Rect::from_min_size(pos2(x, r.top()), vec2(w, FIELD));
    if d.focus_name > 0 { ui.memory_mut(|m| m.request_focus(name_id())); d.focus_name -= 1; }
    let e = field(ui, f, name_id(), &d.value.name, "Value Name", name_char, d.error.is_some());
    if e.changed { d.value.name = e.text.clone(); d.error = None; }
    if e.enter { *create = true; }
    if let Some(error) = &d.error {
        let r = kit::row(ui, 22.0);
        kit::text(ui, pos2(x + 10.0, r.top() + 16.5), Align2::LEFT_CENTER, error, body(NOTE), kit::ERROR_TEXT);
    }
    kit::space(ui, 17.5);
    let r = kit::row(ui, 16.0);
    kit::text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, "Data Type", body(BODY), MUTED);
    kit::space(ui, 7.5);
    let r = kit::row(ui, FIELD);
    let sel = Rect::from_min_size(pos2(x, r.top()), vec2(w, FIELD));
    let ty = d.value.ty.clone();
    if select_box(ui, sel, Id::new("library-add-type"), Some(type_glyph(&ty)), &ty, false).clicked() { d.type_open = !d.type_open; d.sub_open = false; }
    if d.type_open {
        let rows: Vec<(Option<char>, String)> = TYPES.iter().map(|t| (Some(type_glyph(t)), t.to_string())).collect();
        let current = TYPES.iter().position(|t| *t == ty);
        let (picked, outside) = list(ui, Id::new("library-add-type-list"), sel, 4.5, &rows, current, None, 32.0, 328.0, 34.0, 15.0);
        if let Some(i) = picked {
            d.value.ty = TYPES[i].into();
            d.value.data_type = match TYPES[i] {
                "Data Type" => app.project.data_types.first().map(|t| t.name.clone()).unwrap_or_default(),
                "Enum" => app.project.enums.first().map(|e| e.name.clone()).unwrap_or_default(),
                _ => String::new(),
            };
            d.type_open = false;
        } else if outside && !ui.rect_contains_pointer(sel) { d.type_open = false; }
    }
    match d.value.ty.as_str() {
        kind @ ("Data Type" | "Enum") => {
            let names: Vec<String> = if kind == "Enum" { app.project.enums.iter().map(|e| e.name.clone()).collect() } else { app.project.data_types.iter().map(|t| t.name.clone()).collect() };
            if names.is_empty() {
                kit::space(ui, 13.0);
                let r = kit::row(ui, 17.0);
                let what = if kind == "Enum" { "Define an enum in the " } else { "Define a data structure in the " };
                let a = kit::text(ui, pos2(x, r.center().y), Align2::LEFT_CENTER, what, body(BODY), MUTED);
                let link = kit::text(ui, pos2(a.right(), r.center().y), Align2::LEFT_CENTER, "Data Types", body(BODY), LINK);
                kit::text(ui, pos2(link.right(), r.center().y), Align2::LEFT_CENTER, " tab to use it.", body(BODY), MUTED);
                let lr = ui.interact(link.expand(2.0), Id::new("library-add-data-types-link"), Sense::click());
                if lr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                if lr.clicked() { *to_data_types = true; }
                kit::space(ui, 25.5);
            } else {
                kit::space(ui, 8.0);
                let r = kit::row(ui, FIELD);
                let sub = Rect::from_min_size(pos2(x, r.top()), vec2(w, FIELD));
                let current = names.iter().position(|n| *n == d.value.data_type);
                let shown = current.map(|i| names[i].clone()).unwrap_or_else(|| if kind == "Enum" { "Select Enum".into() } else { "Select Data Type".into() });
                if select_box(ui, sub, Id::new("library-add-sub"), None, &shown, current.is_none()).clicked() { d.sub_open = !d.sub_open; d.type_open = false; }
                if d.sub_open {
                    let rows: Vec<(Option<char>, String)> = names.iter().map(|n| (None, n.clone())).collect();
                    let (picked, outside) = list(ui, Id::new("library-add-sub-list"), sub, 6.5, &rows, current, None, 32.0, 328.0, 8.0, 0.0);
                    if let Some(i) = picked { d.value.data_type = names[i].clone(); d.sub_open = false; } else if outside && !ui.rect_contains_pointer(sub) { d.sub_open = false; }
                }
                kit::space(ui, 24.0);
            }
        }
        "Action" => {
            kit::space(ui, 16.5);
            let n = d.params.len();
            for i in 0..n {
                param_card(ui, &mut d.params[i], i, x, w);
                kit::space(ui, 13.0);
            }
            if n == 0 { kit::space(ui, -0.5); }
            let r = kit::row(ui, FIELD);
            if outlined(ui, Rect::from_min_size(pos2(x, r.top()), vec2(146.0, FIELD)), Id::new("library-add-parameter"), Some(icon::PLUS), "Add Parameter").clicked() {
                for p in &mut d.params { p.folded = true; }
                d.params.push(ParamDraft { param: Param { nullable: false, ..Default::default() }, focus: 3, ..Default::default() });
            }
            kit::space(ui, 23.0);
        }
        _ => kit::space(ui, 24.0),
    }
    let r = kit::row(ui, 17.0);
    let track = Rect::from_min_size(pos2(x, r.center().y - 8.5), vec2(30.0, 17.0));
    kit::switch(ui, track, d.value.nullable, true);
    let l = kit::text(ui, pos2(x + 38.0, r.center().y), Align2::LEFT_CENTER, "Nullable", body(BODY), MUTED);
    let sr = ui.interact(track.union(l).expand(3.0), Id::new("library-add-nullable"), Sense::click());
    if sr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if sr.clicked() { d.value.nullable = !d.value.nullable; }
    kit::space(ui, 31.0);
    let r = kit::row(ui, FIELD);
    let create_r = Rect::from_min_max(pos2(x + w - 73.5, r.top()), pos2(x + w, r.bottom()));
    let cancel_r = Rect::from_min_max(pos2(create_r.left() - 9.0 - 75.5, r.top()), pos2(create_r.left() - 9.0, r.bottom()));
    if outlined(ui, cancel_r, Id::new("library-add-cancel"), None, "Cancel").clicked() { *close = true; }
    if filled(ui, create_r, Id::new("library-add-create"), "Create", ACCENT, ACCENT_PRESSED).clicked() { *create = true; }
    kit::space(ui, 25.0);
}

/// « Action Parameter N »: its name, description, type (a field that filters the types' list), Is List, Nullable.
fn param_card(ui: &mut Ui, pd: &mut ParamDraft, i: usize, x: f32, w: f32) {
    let top = ui.cursor().top();
    let edge = ui.painter().add(egui::Shape::Noop);
    let ix = x + 13.0;
    let iw = w - 26.0;
    let r = kit::row(ui, 45.0);
    let t = kit::text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, &format!("Action Parameter {}", i + 1), kit::semibold(BODY), TEXT);
    let chevron = pos2(x + w - 20.5, r.center().y + 0.5);
    kit::text(ui, chevron, Align2::CENTER_CENTER, &(if pd.folded { icon::CHEVRON_RIGHT } else { icon::CHEVRON_DOWN }).to_string(), lucide(14.0), MUTED);
    let hr = ui.interact(Rect::from_min_max(pos2(x, r.top()), pos2(x + w, r.bottom())), Id::new(("library-param-fold", i)), Sense::click());
    let _ = t;
    if hr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if hr.clicked() { pd.folded = !pd.folded; }
    if !pd.folded {
        ui.painter().hline(x..=x + w, r.bottom(), Stroke::new(1.0, PARAM_EDGE));
        kit::space(ui, 14.5);
        let r = kit::row(ui, 16.0);
        kit::text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, "Parameter Name", body(BODY), MUTED);
        kit::space(ui, 5.0);
        let r = kit::row(ui, FIELD);
        let id = Id::new(("library-param-name", i));
        if pd.focus > 0 { ui.memory_mut(|m| m.request_focus(id)); pd.focus -= 1; }
        let e = field(ui, Rect::from_min_size(pos2(ix, r.top()), vec2(iw, FIELD)), id, &pd.param.name, "", name_char, pd.error.is_some());
        if e.changed { pd.param.name = e.text.clone(); pd.error = None; }
        if let Some(error) = &pd.error {
            let r = kit::row(ui, 23.0);
            kit::text(ui, pos2(ix + 10.0, r.top() + 16.5), Align2::LEFT_CENTER, error, body(NOTE), kit::ERROR_TEXT);
        }
        kit::space(ui, 11.5);
        let r = kit::row(ui, 16.0);
        kit::text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, "Description", body(BODY), MUTED);
        kit::space(ui, 5.5);
        let r = kit::row(ui, 35.0);
        let e = field(ui, Rect::from_min_size(pos2(ix, r.top()), vec2(iw, 35.0)), Id::new(("library-param-description", i)), &pd.param.description, "", kit::any, false);
        if e.changed { pd.param.description = e.text.clone(); }
        kit::space(ui, 12.0);
        let r = kit::row(ui, 16.0);
        kit::text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, "Type", body(BODY), MUTED);
        kit::space(ui, 5.0);
        let r = kit::row(ui, FIELD);
        type_field(ui, pd, i, Rect::from_min_size(pos2(ix, r.top()), vec2(iw, FIELD)));
        if pd.type_error {
            let r = kit::row(ui, 23.0);
            kit::text(ui, pos2(ix + 10.0, r.top() + 16.5), Align2::LEFT_CENTER, "Select a type", body(NOTE), kit::ERROR_TEXT);
        }
        kit::space(ui, 11.5);
        let r = kit::row(ui, 16.0);
        if let Some(v) = checkbox(ui, ix, r.center().y, Id::new(("library-param-list", i)), "Is List", pd.param.is_list) { pd.param.is_list = v; }
        if let Some(v) = checkbox(ui, ix + 72.0, r.center().y, Id::new(("library-param-nullable", i)), "Nullable", pd.param.nullable) { pd.param.nullable = v; }
        kit::space(ui, 17.0);
    }
    let rect = Rect::from_min_max(pos2(x, top), pos2(x + w, ui.cursor().top()));
    ui.painter().set(edge, egui::Shape::rect_stroke(rect, 8, Stroke::new(1.0, PARAM_EDGE), StrokeKind::Inside));
}

/// A parameter's type: a field (« Select » until a type is chosen) whose text filters the list opened under it;
/// Up and Down move in the list, Enter or a click picks.
fn type_field(ui: &mut Ui, pd: &mut ParamDraft, i: usize, rect: Rect) {
    let id = Id::new(("library-param-type", i));
    let focused_before = ui.memory(|m| m.has_focus(id));
    let mut text = if focused_before || pd.open { pd.filter.clone() } else { pd.param.ty.clone() };
    let p = ui.painter();
    p.rect_filled(rect, 6, PANEL);
    let te = egui::TextEdit::singleline(&mut text).id(id).frame(false)
        .margin(egui::Margin { left: 12, right: 30, top: 0, bottom: 0 })
        .vertical_align(egui::Align::Center).font(body(BODY)).text_color(TEXT)
        .hint_text(egui::RichText::new(if pd.param.ty.is_empty() { "Select".to_string() } else { pd.param.ty.clone() }).color(if pd.param.ty.is_empty() { MUTED } else { TEXT }).font(body(BODY)))
        .return_key(None);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add_sized(rect.size(), te);
    let focused = resp.has_focus();
    let edge = if focused || pd.open { DIALOG_FOCUS } else if pd.type_error { ERROR } else { FIELD_BORDER };
    ui.painter().rect_stroke(rect, 6, Stroke::new(1.0, edge), StrokeKind::Inside);
    if focused || pd.open { ui.painter().rect_stroke(rect.shrink(1.0), 5, Stroke::new(1.0, DIALOG_FOCUS.gamma_multiply(0.35)), StrokeKind::Inside); }
    ui.painter().text(pos2(rect.right() - 16.5, rect.center().y + 0.5), Align2::CENTER_CENTER, icon::CHEVRON_DOWN.to_string(), lucide(13.0), MUTED);
    if resp.gained_focus() || (focused && !pd.open) { pd.open = true; pd.filter.clear(); pd.hi = None; text.clear(); }
    if resp.changed() { pd.filter = text.clone(); pd.hi = None; }
    if !pd.open { return; }
    let shown: Vec<usize> = (0..PARAM_TYPES.len()).filter(|j| PARAM_TYPES[*j].to_lowercase().contains(&pd.filter.to_lowercase())).collect();
    if focused {
        let (down, up, enter) = ui.input(|inp| (inp.key_pressed(Key::ArrowDown), inp.key_pressed(Key::ArrowUp), inp.key_pressed(Key::Enter)));
        if down { pd.hi = Some(pd.hi.map(|h| (h + 1).min(shown.len().saturating_sub(1))).unwrap_or(0)); }
        if up { pd.hi = pd.hi.map(|h| h.saturating_sub(1)); }
        if enter { if let Some(&j) = pd.hi.and_then(|h| shown.get(h)) { pick(ui, pd, id, j); return; } }
    }
    let rows: Vec<(Option<char>, String)> = shown.iter().map(|j| (Some(type_glyph(PARAM_TYPES[*j])), PARAM_TYPES[*j].to_string())).collect();
    let current = shown.iter().position(|j| PARAM_TYPES[*j] == pd.param.ty);
    let screen = ui.ctx().content_rect();
    let max_h = (screen.bottom() - 13.0 - rect.bottom() - 5.5).max(60.0);
    let anchor = rect.shrink2(vec2(0.5, 0.0));
    let (picked, outside) = list(ui, Id::new(("library-param-type-list", i)), anchor, 5.5, &rows, current, pd.hi, 30.0, max_h, 37.0, 19.0);
    if let Some(k) = picked { pick(ui, pd, id, shown[k]); } else if outside && !ui.rect_contains_pointer(rect) { pd.open = false; pd.filter.clear(); }
}
fn pick(ui: &Ui, pd: &mut ParamDraft, id: Id, j: usize) {
    pd.param.ty = PARAM_TYPES[j].into();
    pd.type_error = false;
    pd.open = false;
    pd.filter.clear();
    ui.memory_mut(|m| m.surrender_focus(id));
}

/// « Delete <name>? »: Cancel, or Delete (red) which removes the value.
fn delete_dialog(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let Some(i) = ctx.data(|d| d.get_temp::<usize>(delete_id())) else { return };
    let mut list = values(&app.project);
    let Some(v) = list.get(i).cloned() else { ctx.data_mut(|d| d.remove::<usize>(delete_id())); return };
    let screen = ctx.content_rect();
    let mut close = ctx.input(|inp| inp.key_pressed(Key::Escape));
    let mut delete = false;
    egui::Area::new(Id::new("library-delete-veil")).order(egui::Order::Foreground).fixed_pos(screen.min).show(&ctx, |ui| {
        veil(ui, screen);
        let width = WIDTH;
        let mut job = egui::text::LayoutJob::simple(format!("Delete {}?", v.name), kit::semibold(14.0), TEXT, width - 2.0 * PAD);
        job.wrap.break_anywhere = true;
        let title = ui.fonts_mut(|f| f.layout_job(job));
        let height = (26.5 + title.size().y + 14.0 + 17.0 + 31.0 + 32.0 + 25.0).round();
        let rect = Rect::from_center_size(screen.center(), vec2(width, height));
        let p = ui.painter();
        p.add(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(110) }.as_shape(rect, 12));
        p.rect(rect, 12, PANEL, Stroke::new(1.0, DIALOG_EDGE), StrokeKind::Inside);
        let x = rect.left() + PAD;
        let th = title.size().y;
        p.galley(pos2(x, rect.top() + 26.5), title, TEXT);
        let ty = rect.top() + 26.5 + th + 14.0 + 8.5;
        p.text(pos2(x, ty), Align2::LEFT_CENTER, "Projects using this library will no longer be able to set it.", body(BODY), MUTED);
        let by = rect.bottom() - 25.0 - 16.0;
        let del = Rect::from_center_size(pos2(rect.right() - PAD - 36.0, by), vec2(72.0, FIELD));
        let cancel = Rect::from_center_size(pos2(del.left() - 9.0 - 37.75, by), vec2(75.5, FIELD));
        if outlined(ui, cancel, Id::new("library-delete-no"), None, "Cancel").clicked() { close = true; }
        if filled(ui, del, Id::new("library-delete-yes"), "Delete", DELETE_FILL, DELETE_FILL.gamma_multiply(0.85)).clicked() { delete = true; }
    });
    if delete {
        list.remove(i);
        store(app.project.scope(), &list);
        // The drafts of the rows after it follow them.
        for k in i..=list.len() {
            ctx.data_mut(|d| { d.remove::<String>(Id::new(("library-value-name", k)).with("draft")); d.remove::<String>(Id::new(("library-value-default", k)).with("draft")); });
        }
    }
    if delete || close { ctx.data_mut(|d| d.remove::<usize>(delete_id())); }
}
