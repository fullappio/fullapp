use crate::studio::FlowApp;
use fullapp_ui::control::{self, field_with, frame, glyph, icon, label_info, pointer_tip, regular, semibold, text, tip, tool_button, Border, Digits, Edit,
    FieldEdit, FieldOptions, ACCENT, BODY, FIELD_BORDER, MENU_HIGHLIGHT, MUTED, PANEL, POPUP_BORDER, TEXT};
use crate::core::project_setting::{Flag, Key};
use egui::{pos2, vec2, Align2, Color32, FontFamily, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui};

pub fn setting_field(p: &mut crate::core::model::Project, ui: &mut Ui, rect: Rect, key: &Key, hint: &str, allow: fn(char) -> bool, opts: FieldOptions) -> FieldEdit {
    let saved = key.or(p, "");
    let e = field_with(ui, rect, Id::new(("integration-field", key.name())), &saved, hint, allow, Border::Normal, opts);
    if e.changed { key.set(p, e.text.clone()); }
    e
}

#[allow(clippy::too_many_arguments)]
pub fn labeled_field(p: &mut crate::core::model::Project, ui: &mut Ui, x: f32, label_cy: f32, field_top: f32, width: f32, key: &Key, label: &str, tooltip: Option<&str>, info: bool, opts: FieldOptions) -> FieldEdit {
    if info {
        label_info(ui, x, label_cy, label, tooltip);
    } else {
        let l = text(ui, pos2(x, label_cy), Align2::LEFT_CENTER, label, regular(BODY), MUTED);
        if let Some(t) = tooltip { tip(ui, Id::new(("integration-label-tip", key.name())), l, t); }
    }
    let rect = Rect::from_min_size(pos2(x, field_top), vec2(width, 31.0));
    setting_field(p, ui, rect, key, "", control::any, opts)
}

pub fn flag_switch(p: &mut crate::core::model::Project, ui: &mut Ui, x: f32, cy: f32, key: &Flag, label: &str) -> (bool, Rect) {
    let mut on = key.on(p);
    let (toggled, rect) = control::switch_toggle(ui, x, cy, &mut on, label);
    if toggled { key.set(p, on); }
    (on, rect)
}

pub fn text_setting(ui: &mut Ui, p: &mut crate::core::model::Project, rect: Rect, key: &Key, hint: &str) -> Edit {
    let saved = key.or(p, "");
    let e = control::edit(ui, rect, Id::new(("app-settings-field", key.name())), &saved, hint, control::any, Border::Normal);
    if e.changed { key.set(p, e.text.clone()); }
    e
}

pub fn open_section(app: &mut FlowApp, name: &str) {
    if let Some(i) = crate::setting::SECTIONS.iter().position(|s| s.name == name) { app.schema.settings_sel = i; }
}

pub struct FieldOut { pub response: Response, pub suffix_clicked: bool, pub changed: bool }

pub fn number_field(ui: &mut Ui, project: &mut crate::core::model::Project, key: &Key, rect: Rect, rule: Digits, hint: &str, suffix: Option<(char, &str)>) -> FieldOut {
    let id = Id::new(("ff_number", key.name()));
    let edit_id = id.with("edit");
    let was_id = id.with("was");
    let saved = key.or(project, "");
    let was_focused = ui.data(|d| d.get_temp::<bool>(was_id).unwrap_or(false));
    let mut buffer = if was_focused { ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| saved.clone()) } else { saved.clone() };
    let focused_now = ui.memory(|m| m.has_focus(edit_id));
    frame(ui, rect, focused_now, false);
    if focused_now { ui.painter().rect_stroke(rect.shrink(1.0), 5.0, Stroke::new(1.0, ACCENT.gamma_multiply(0.45)), StrokeKind::Inside); }
    let inner = Rect::from_min_max(rect.min + vec2(12.0, 1.0), rect.max - vec2(if suffix.is_some() { 30.0 } else { 10.0 }, 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let edit = egui::TextEdit::singleline(&mut buffer).id(edit_id).frame(false).font(regular(13.0)).text_color(TEXT)
        .hint_text(egui::RichText::new(hint).font(regular(13.0)).color(MUTED)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center).desired_width(inner.width());
    let response = child.add_sized(inner.size(), edit);
    let mut changed = false;
    if response.changed() {
        buffer = control::filter_number(&buffer, rule);
        key.set(project, buffer.clone());
        changed = true;
    }
    let focused = response.has_focus();
    let enter = focused && ui.input(|i| i.key_pressed(egui::Key::Enter));
    if focused && !enter {
        ui.data_mut(|d| { d.insert_temp(id, buffer.clone()); d.insert_temp(was_id, true); });
    } else if was_focused || enter {
        let settled = control::settle_number(&buffer, rule);
        if settled != saved { key.set(project, settled); changed = true; }
        ui.data_mut(|d| { d.remove::<String>(id); d.remove::<bool>(was_id); });
        if focused { ui.memory_mut(|m| m.surrender_focus(edit_id)); }
    }
    let mut suffix_clicked = false;
    if let Some((ch, tooltip)) = suffix {
        let c = pos2(rect.right() - 15.0, rect.center().y);
        let r = ui.interact(Rect::from_center_size(c, vec2(20.0, 20.0)), id.with("suffix"), Sense::click());
        glyph(ui, c + vec2(0.0, 1.5), ch, 11.5, if r.hovered() { TEXT } else { MUTED });
        pointer_tip(ui, &r, tooltip);
        if r.clicked() { suffix_clicked = true; }
    }
    FieldOut { response, suffix_clicked, changed }
}

pub fn asset_select(app: &mut FlowApp, ui: &mut Ui, key: &Key, rect: Rect) -> Option<String> {
    let id = Id::new(("ff_asset", key.name()));
    let current = key.or(&app.project, "");
    let response = ui.interact(rect, id, Sense::click());
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    frame(ui, rect, false, response.hovered() && !open);
    if current.is_empty() {
        glyph(ui, pos2(rect.left() + 17.5, rect.center().y + 0.5), icon::IMAGE, 14.0, MUTED);
        text(ui, pos2(rect.left() + 33.0, rect.center().y), Align2::LEFT_CENTER, "Select asset", regular(13.0), MUTED);
    } else {
        let thumb = Rect::from_center_size(pos2(rect.left() + 21.0, rect.center().y), vec2(18.0, 18.0));
        crate::render::media::paint(ui.painter(), &current, thumb, crate::core::model::ImageFit::Cover, 3.0);
        ui.painter().rect_stroke(thumb, 3.0, Stroke::new(1.0, Color32::from_rgb(0x34, 0x38, 0x3D)), StrokeKind::Outside);
        text(ui, pos2(rect.left() + 39.0, rect.center().y - 0.5), Align2::LEFT_CENTER, &crate::render::media::name(&current), regular(13.0), TEXT);
    }
    glyph(ui, pos2(rect.right() - 16.0, rect.center().y), icon::CHEVRON_DOWN, 13.0, MUTED);
    if response.clicked() { open = !open; if open { ui.data_mut(|d| d.insert_temp(id.with("q"), String::new())); } }
    let mut picked = None;
    if open {
        let sources: Vec<String> = crate::render::media::sources(&app.project).into_iter()
            .filter(|s| matches!(crate::render::media::asset_kind(s), crate::render::media::AssetKind::Image)).collect();
        let mut query = ui.data(|d| d.get_temp::<String>(id.with("q")).unwrap_or_default());
        let pos = pos2(rect.left(), rect.bottom() + 5.0);
        let area = egui::Area::new(id.with("list")).order(egui::Order::Foreground).fixed_pos(pos).show(ui.ctx(), |ui| {
            if sources.is_empty() {
                let (r, _) = ui.allocate_exact_size(vec2(rect.width(), 165.0), Sense::hover());
                ui.painter().rect(r, 6.0, PANEL, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
                glyph(ui, pos2(r.center().x, r.top() + 39.0), icon::IMAGE, 15.0, MUTED);
                text(ui, pos2(r.center().x, r.top() + 64.0), Align2::CENTER_CENTER, "No assets yet", semibold(13.0), TEXT);
                text(ui, pos2(r.center().x, r.top() + 87.0), Align2::CENTER_CENTER, "Upload a file to use it here.", regular(12.0), MUTED);
                let b = Rect::from_center_size(pos2(r.center().x, r.top() + 120.0), vec2(127.0, 28.0));
                let br = ui.interact(b, id.with("upload_empty"), Sense::click());
                ui.painter().rect(b, 6.0, if br.hovered() { MENU_HIGHLIGHT } else { PANEL }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
                glyph(ui, pos2(b.left() + 19.0, b.center().y), icon::UPLOAD, 13.0, TEXT);
                text(ui, pos2(b.left() + 34.0, b.center().y), Align2::LEFT_CENTER, "Upload asset", regular(13.0), TEXT);
                if br.clicked() { if let Some(s) = upload(app) { picked = Some(s); } }
                return;
            }
            let shown: Vec<&String> = sources.iter().filter(|s| crate::render::media::name(s).to_lowercase().contains(&query.to_lowercase())).collect();
            let h = if shown.is_empty() { 184.0 } else { 54.0 + 132.0 * shown.len().div_ceil(3) as f32 };
            let (r, _) = ui.allocate_exact_size(vec2(rect.width(), h), Sense::hover());
            ui.painter().rect(r, 6.0, PANEL, Stroke::new(1.0, POPUP_BORDER), StrokeKind::Inside);
            let search = Rect::from_min_size(r.min + vec2(9.0, 8.0), vec2(r.width() - 18.0, 32.0));
            let sid = id.with("search");
            frame(ui, search, true, false);
            glyph(ui, pos2(search.left() + 17.0, search.center().y), icon::SEARCH, 14.0, MUTED);
            let inner = Rect::from_min_max(search.min + vec2(35.0, 1.0), search.max - vec2(8.0, 1.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
            let edit = child.add_sized(inner.size(), egui::TextEdit::singleline(&mut query).id(sid).frame(false).font(regular(13.0)).text_color(TEXT)
                .hint_text(egui::RichText::new("Search assets").font(regular(14.5)).color(MUTED)).margin(egui::Margin::ZERO).vertical_align(egui::Align::Center));
            if !edit.has_focus() && !ui.data(|d| d.get_temp::<bool>(id.with("focused_once")).unwrap_or(false)) {
                edit.request_focus();
                ui.data_mut(|d| d.insert_temp(id.with("focused_once"), true));
            }
            if shown.is_empty() {
                glyph(ui, pos2(r.center().x, r.top() + 107.0), icon::SEARCH_X, 15.0, MUTED);
                text(ui, pos2(r.center().x, r.top() + 134.0), Align2::CENTER_CENTER, "No matches", semibold(13.0), TEXT);
                text(ui, pos2(r.center().x, r.top() + 155.0), Align2::CENTER_CENTER, &format!("No file names match \"{query}\"."), regular(12.0), MUTED);
            }
            for (i, source) in shown.iter().enumerate() {
                let cell = Rect::from_min_size(pos2(r.left() + 7.0 + 104.0 * (i % 3) as f32, r.top() + 54.0 + 132.0 * (i / 3) as f32), vec2(100.0, 126.0));
                let cr = ui.interact(cell, id.with(("asset", i)), Sense::click());
                let on = **source == current;
                ui.painter().rect(cell, 6.0, if cr.hovered() || on { MENU_HIGHLIGHT } else { PANEL }, Stroke::new(if on { 1.5 } else { 0.0 }, ACCENT), StrokeKind::Inside);
                let thumb = Rect::from_min_size(cell.min + vec2(5.0, 5.0), vec2(cell.width() - 10.0, 91.0));
                ui.painter().rect_filled(thumb, 4.0, Color32::from_rgb(0x2A, 0x2D, 0x31));
                for k in 0..(thumb.width() / 6.0) as usize { for j in 0..(thumb.height() / 6.0) as usize { if (k + j) % 2 == 0 {
                    ui.painter().with_clip_rect(thumb).rect_filled(Rect::from_min_size(pos2(thumb.left() + 6.0 * k as f32, thumb.top() + 6.0 * j as f32), vec2(6.0, 6.0)), 0.0, Color32::from_rgb(0x22, 0x25, 0x29));
                }}}
                crate::render::media::paint(ui.painter(), source, thumb.shrink(5.0), crate::core::model::ImageFit::Contain, 2.0);
                if on {
                    let c = pos2(cell.right() - 17.0, cell.top() + 17.0);
                    ui.painter().circle_filled(c, 6.5, crate::studio::ACCENT);
                    glyph(ui, c, icon::CHECK, 9.0, Color32::WHITE);
                }
                let clip = ui.painter().with_clip_rect(cell.shrink(4.0));
                clip.text(pos2(cell.center().x, cell.bottom() - 14.0), Align2::CENTER_CENTER, crate::render::media::name(source), regular(12.0), TEXT);
                if cr.clicked() { picked = Some((*source).clone()); }
            }
        });
        ui.data_mut(|d| d.insert_temp(id.with("q"), query));
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let outside = ui.input(|i| i.pointer.any_pressed()) && !response.hovered() && pointer.is_some_and(|p| !area.response.rect.contains(p));
        if picked.is_some() || outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) { open = false; }
    }
    if !open { ui.data_mut(|d| d.remove::<bool>(id.with("focused_once"))); }
    ui.data_mut(|d| d.insert_temp(open_id, open));
    if let Some(source) = &picked { key.set(app.project.scope(), source.clone()); }
    picked
}

pub fn upload(app: &mut FlowApp) -> Option<String> {
    let path = crate::studio::file_dialog::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif", "svg", "bmp"]).pick_file()?;
    match crate::render::media::import_file(&path, &crate::render::media::storage_dir(app.path.as_deref())) {
        Ok(source) => {
            if !app.project.assets.contains(&source) { app.project.scope().assets.push(source.clone()); }
            Some(source)
        }
        Err(error) => { app.toast(error); None }
    }
}

pub fn asset_row(app: &mut FlowApp, ui: &mut Ui, key: &Key, label_text: &str, width: f32) -> Rect {
    let chosen = !key.or(&app.project, "").is_empty();
    let top = ui.cursor().top();
    let left = ui.cursor().left();
    let label_y = top + if chosen { 8.0 } else { 6.0 };
    text(ui, pos2(left, label_y), Align2::LEFT_CENTER, label_text, regular(13.0), MUTED);
    let field = Rect::from_min_size(pos2(left, top + if chosen { 25.0 } else { 19.0 }), vec2(width, 32.0));
    asset_select(app, ui, key, field);
    let up = tool_button(ui, pos2(field.right() + 20.0, field.center().y), icon::UPLOAD, Id::new(("ff_upload", key.name())), "Upload asset");
    if up.clicked() { if let Some(source) = upload(app) { key.set(app.project.scope(), source); } }
    if chosen {
        let bin = tool_button(ui, pos2(field.right() + 22.0, top + 10.0), icon::BIN, Id::new(("ff_remove", key.name())), "Remove");
        if bin.clicked() { key.clear(app.project.scope()); }
    }
    ui.allocate_rect(Rect::from_min_max(pos2(left, top), pos2(field.right() + 36.0, field.bottom())), Sense::hover());
    field
}

pub fn theme_colors(p: &crate::core::model::Project) -> Vec<(String, [u8; 4])> {
    const ORDER: [&str; 16] = ["Primary", "Secondary", "Tertiary", "Alternate", "Primary Text", "Secondary Text", "Primary Background",
        "Secondary Background", "Accent 1", "Accent 2", "Accent 3", "Accent 4", "Success", "Warning", "Error", "Info"];
    let mut out: Vec<(String, [u8; 4])> = ORDER.iter().filter_map(|n| p.theme.colors.iter().find(|c| c.name == *n)).map(|c| (c.name.clone(), c.light)).collect();
    for c in &p.theme.colors { if !ORDER.contains(&c.name.as_str()) { out.push((c.name.clone(), c.light)); } }
    out
}

pub fn color_of(p: &crate::core::model::Project, value: &str) -> Option<Color32> {
    let v = value.trim();
    if v.is_empty() { return None; }
    if v == "Transparent" { return Some(Color32::TRANSPARENT); }
    if let Some((_, [r, g, b, a])) = theme_colors(p).into_iter().find(|(n, _)| n == v) { return Some(Color32::from_rgba_unmultiplied(r, g, b, a)); }
    let h = v.trim_start_matches('#');
    if !(h.len() == 6 || h.len() == 8) || !h.chars().all(|c| c.is_ascii_hexdigit()) { return None; }
    let n = u32::from_str_radix(h, 16).ok()?;
    let a = if h.len() == 8 { (n >> 24) as u8 } else { 255 };
    Some(Color32::from_rgba_unmultiplied((n >> 16) as u8, (n >> 8) as u8, n as u8, a))
}

pub fn color_name(p: &crate::core::model::Project, value: &str, unset: &str) -> String {
    control::color_label(&theme_colors(p), value, unset)
}

pub fn recent_colors(p: &crate::core::model::Project) -> Vec<Color32> {
    crate::core::project_setting::colors::RECENT.get(p).split(',').filter_map(control::parse_hex).take(16).collect()
}

fn remember(p: &mut crate::core::model::Project, c: Color32) {
    let mut list: Vec<String> = crate::core::project_setting::colors::RECENT.get(p).split(',').filter(|s| !s.is_empty()).map(str::to_string).collect();
    let h = control::hex8(c);
    list.retain(|x| *x != h);
    list.insert(0, h);
    list.truncate(16);
    crate::core::project_setting::colors::RECENT.set(p, list.join(","));
}

pub fn color_field(app: &mut FlowApp, ui: &mut Ui, key: &Key, rect: Rect, default: &str, unset: &str, clear: bool) {
    color_field_at(app, ui, key, rect, default, unset, clear, rect.left() - 7.0)
}

#[allow(clippy::too_many_arguments)]
pub fn color_field_at(app: &mut FlowApp, ui: &mut Ui, key: &Key, rect: Rect, default: &str, unset: &str, clear: bool, popup_right: f32) {
    let value = key.or(&app.project, default);
    let theme = theme_colors(&app.project);
    let recent = recent_colors(&app.project);
    let mut sample = |ui: &mut Ui, id: Id, current: [u8; 4], clicked: bool| fullapp_platform::color_sampler::sample(ui, id, current, clicked);
    let choice = control::color_field(ui, Id::new(("ff_color", key.name())), rect, &value, unset, clear, popup_right, &theme, &recent, &mut sample);
    for c in choice.remember { remember(app.project.scope(), c); }
    if let Some(v) = choice.set { key.set(app.project.scope(), v); }
}

pub fn google_font(ctx: &egui::Context, family: &str, weight: u16) -> Option<FontFamily> {
    use std::sync::{Mutex, OnceLock};
    static STATE: OnceLock<Mutex<std::collections::HashMap<String, Option<Vec<u8>>>>> = OnceLock::new();
    let name = format!("gf-{family}-{weight}");
    let registered = Id::new(("setup-google-font", &name));
    let now = ctx.cumulative_pass_nr();
    if let Some(pass) = ctx.data(|d| d.get_temp::<u64>(registered)) { return (now > pass).then(|| FontFamily::Name(name.into())); }
    let file = crate::render::text_engine::fonts::closest_file(crate::render::text_engine::fonts::google_family(family)?, weight, false);
    let state = STATE.get_or_init(Default::default);
    let mut map = state.lock().ok()?;
    let bytes = match map.get(&name) {
        Some(Some(b)) => Some(b.clone()),
        Some(None) => None,
        None => {
            let store = crate::render::text_engine::fonts::FontStore::default();
            match store.local_bytes(file) {
                Some(b) => { map.insert(name.clone(), Some(b.clone())); Some(b) }
                None => {
                    map.insert(name.clone(), None);
                    let (n, ctx2) = (name.clone(), ctx.clone());
                    std::thread::spawn(move || {
                        if let Ok(b) = store.bytes(file) {
                            if let Some(m) = STATE.get() { if let Ok(mut m) = m.lock() { m.insert(n, Some(b)); } }
                            ctx2.request_repaint();
                        }
                    });
                    None
                }
            }
        }
    }?;
    ctx.add_font(egui::epaint::text::FontInsert::new(&name, egui::FontData::from_owned(bytes),
        vec![egui::epaint::text::InsertFontFamily { family: FontFamily::Name(name.clone().into()), priority: egui::epaint::text::FontPriority::Highest }]));
    ctx.data_mut(|d| d.insert_temp(registered, now));
    ctx.request_repaint();
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_read_and_name_like_the_original() {
        let p = crate::core::model::project_from_template("Blank", "t");
        assert_eq!(color_name(&p, "#00000000", "Unset"), "Transparent");
        assert_eq!(color_name(&p, "", "Unset"), "Unset");
        assert_eq!(color_name(&p, "#FFFFFFFF", "Unset"), "White");
        assert_eq!(color_name(&p, "Primary", "Unset"), "Primary");
        assert_eq!(color_name(&p, "#FFFF0000", "Unset"), "#FF0000");
        let order: Vec<String> = theme_colors(&p).into_iter().map(|(n, _)| n).collect();
        assert_eq!(&order[12..16], ["Success", "Warning", "Error", "Info"]);
    }
}
