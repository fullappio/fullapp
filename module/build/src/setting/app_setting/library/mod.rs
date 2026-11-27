//! APP SETTINGS › Publish as Library as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/03-app-settings/06-publish-as-library, 1600×1000): the New Version
//! card (Version x.y.z, its proposal and Refresh, Description, Commit Changes and Publish), the Library Values card
//! (the values each project using the library sets: name, type, default value, nullable) and its « Add Library Value »
//! dialog (src/library_page_dialog.rs).
//!
//! The settings are the project's (`project.settings`): `lib.version`, `lib.description`, `lib.values` (rows: name,
//! type, default, nullable, data type or enum, the Action's parameters as JSON). The versions published are
//! crate::setting::project_setup::dependency::model's (`lib.published` and each version's content), which the projects depending on the
//! library read (Project Dependencies). In the exported code the values are the class `LibraryValues`
//! (lib/library_values.dart) and the version is the pubspec's.
pub use fullapp_build_core::setting::app_setting::library::*;
use crate::studio::FlowApp;
use fullapp_ui::control::{self as kit, regular, bold, lucide, icon, MUTED, TEXT, PANEL, FIELD_BORDER, ERROR, MENU_HIGHLIGHT, BODY, NOTE, ACCENT};
use crate::core::project_setting as setting;
use egui::{pos2, vec2, Align2, Color32, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui};

mod dialog;
pub fn type_font(size: f32) -> egui::FontId { egui::FontId::new(size, egui::FontFamily::Name("lucide-light".into())) }

/// Publishes the version shown locally: a commit of the project (its saved versions), then the version published by
/// crate::setting::project_setup::dependency::model (its content kept, so that a project depending on the library can choose it), the field
/// back to the next proposal. Sending it to FlutterFlow's library service is outside FullApp.
pub fn publish(app: &mut FlowApp) -> Result<String, String> {
    let v = version(&app.project);
    if let Some(last) = latest(&app.project) {
        if numbers(&v) <= numbers(&last) { return Err(format!("Version {v} must be greater than the latest published version {last}.")); }
    }
    let description = setting::lib::DESCRIPTION.str(&app.project).trim().to_string();
    if let Some(path) = app.path.clone() {
        let label = if description.is_empty() { format!("Library version {v}") } else { format!("Library version {v}: {description}") };
        crate::editor::versions::capture(&path, &app.project, &label, false).map_err(|e| format!("Couldn't commit: {e}"))?;
    }
    crate::setting::project_setup::dependency::model::publish(app.project.scope(), &v, &description)?;
    setting::lib::VERSION.clear(app.project.scope());
    setting::lib::DESCRIPTION.clear(app.project.scope());
    Ok(v)
}

/// The page. The version is worked out on the spot (the original waits for its library service's latest version and
/// shows a spinner meanwhile; FullApp has nothing to wait for).
pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "library-page-scroll", |ui, card, x| content(app, ui, card, x));
    dialog::show(app, ui);
}

fn content(app: &mut FlowApp, ui: &mut Ui, card: Rect, x: f32) {
    kit::app_header(ui, x, "Publish as Library", &[(icon::BOOK_OPEN, "Docs", DOCS)], SUBTITLE);
    let width = card.right() - kit::INSET - x;
    kit::space(ui, 17.5);
    kit::folding_card(ui, x, width, Id::new("library-new-version"), "New Version", "Publish the latest commit as a new version of this library.", true, 23.5, kit::FoldingCard::LIBRARY,
        |ui, ix| new_version(app, ui, ix));
    kit::space(ui, 16.0);
    kit::folding_card(ui, x, width, Id::new("library-values"), "Library Values", "Values that each project using this library sets for itself.", true, 23.5, kit::FoldingCard::LIBRARY,
        |ui, ix| library_values(app, ui, ix, width - 48.0));
    if !history(&app.project).is_empty() {
        kit::space(ui, 16.0);
        kit::folding_card(ui, x, width, Id::new("library-history"), "Publish History", "The versions published from this project.", false, 23.5, kit::FoldingCard::LIBRARY,
            |ui, ix| publish_history(app, ui, ix, width - 48.0));
    }
    kit::space(ui, 28.0);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn tip_at(ui: &Ui, id: Id, target: Rect, text: &str, wrap: f32, below: bool, gap: f32) {
    let place = if below { kit::TipPlace::Below { gap, flip: false } } else { kit::TipPlace::Above { gap, fallback: None } };
    kit::tip_with(ui, id, target, text, kit::TipStyle::ABOVE.wrap(wrap).at(place));
}

fn commit_button(ui: &mut Ui, rect: Rect, label: &str, id: Id) -> egui::Response {
    kit::button_look(ui, rect, '\0', label, id, true, regular(BODY), kit::ButtonLook::filled_with(ACCENT, ACCENT_PRESSED))
}

fn new_version(app: &mut FlowApp, ui: &mut Ui, ix: f32) {
    kit::space(ui, 21.5);
    let r = kit::row(ui, LABEL_ROW);
    let l = kit::label(ui, ix, r.center().y, "Version", true);
    tip_at(ui, Id::new("library-tip-version"), l, TIP_VERSION, 279.0, false, 7.0);
    kit::space(ui, LABEL_GAP);
    let r = kit::row(ui, FIELD);
    let field = Rect::from_min_size(pos2(ix, r.top()), vec2(480.0, FIELD));
    let id = Id::new("library-version-field");
    let saved = version(&app.project);
    let shown = kit::draft(ui, id, &saved);
    let invalid = ui.memory(|m| m.has_focus(id)) && !version_valid(&shown);
    let e = kit::edit(ui, field, id, &saved, VERSION_HINT, kit::any, if invalid { kit::Border::Error } else { kit::Border::Normal });
    // Kept while valid; an invalid one is dropped when left (the field shows the version before it).
    if e.changed && version_valid(&e.text) { setting::lib::VERSION.set(app.project.scope(), e.text.clone()); }
    let refresh = pos2(ix + 504.0, field.center().y);
    {
        let hit = Rect::from_center_size(refresh, vec2(28.0, 28.0));
        let resp = ui.interact(hit, Id::new("library-refresh"), Sense::click());
        if resp.hovered() { ui.painter().rect_filled(hit.shrink(-4.0), 8, MENU_HIGHLIGHT); }
        ui.painter().text(refresh, Align2::CENTER_CENTER, crate::studio::LUCIDE_ROTATE_CW.to_string(), lucide(13.0), if resp.hovered() { TEXT } else { MUTED });
        tip_at(ui, Id::new("library-tip-refresh"), hit, TIP_REFRESH, 279.0, true, 14.0);
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        // Refresh: the version proposed after the latest published, at once.
        if resp.clicked() {
            setting::lib::VERSION.clear(app.project.scope());
            ui.memory_mut(|m| m.surrender_focus(id));
            ui.ctx().data_mut(|d| d.remove::<String>(id.with("draft")));
        }
    }
    kit::space(ui, 17.5);
    let r = kit::row(ui, LABEL_ROW);
    kit::label(ui, ix, r.center().y, "Description", false);
    kit::space(ui, LABEL_GAP);
    let r = kit::row(ui, 76.0);
    let area = Rect::from_min_size(pos2(ix, r.top()), vec2(480.0, 76.0));
    let saved = setting::lib::DESCRIPTION.get(&app.project);
    if let Some(text) = multiline(ui, area, Id::new("library-description"), &saved, DESCRIPTION_HINT) {
        if text.is_empty() { setting::lib::DESCRIPTION.clear(app.project.scope()); } else { setting::lib::DESCRIPTION.set(app.project.scope(), text); }
    }
    kit::space(ui, 24.0);
    let r = kit::row(ui, FIELD);
    let button = Rect::from_min_size(pos2(ix, r.top()), vec2(212.0, FIELD));
    let resp = commit_button(ui, button, "Commit Changes and Publish", Id::new("library-commit"));
    tip_at(ui, Id::new("library-tip-commit"), button, TIP_COMMIT, 346.0, true, 6.0);
    if resp.clicked() {
        match publish(app) {
            Ok(v) => app.toast(format!("Version {v} committed and published: the projects depending on this library can choose it.")),
            Err(e) => app.toast(e),
        }
    }
}

/// A multi-line field (the description); the new text when typed.
fn multiline(ui: &mut Ui, rect: Rect, id: Id, saved: &str, hint: &str) -> Option<String> {
    let mut text = saved.to_string();
    let focused = ui.memory(|m| m.has_focus(id));
    kit::field_frame(ui, rect, focused, kit::Border::Normal);
    let te = egui::TextEdit::multiline(&mut text).id(id).frame(false)
        .margin(egui::Margin { left: 10, right: 10, top: 7, bottom: 7 })
        .font(regular(BODY)).text_color(TEXT).desired_rows(3)
        .hint_text(egui::RichText::new(hint).color(MUTED).font(regular(BODY)));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(rect);
    let resp = child.add_sized(rect.size(), te);
    resp.changed().then_some(text)
}

fn library_values(app: &mut FlowApp, ui: &mut Ui, ix: f32, w: f32) {
    let list = values(&app.project);
    if list.is_empty() {
        // The empty state, centred in the card.
        let cx = ix + w / 2.0;
        kit::space(ui, 22.0);
        let r = kit::row(ui, 26.0);
        kit::text(ui, pos2(cx, r.center().y), Align2::CENTER_CENTER, &'\u{e473}'.to_string(), lucide(24.0), MUTED);
        kit::space(ui, 15.5);
        let r = kit::row(ui, 22.0);
        kit::text(ui, pos2(cx, r.center().y), Align2::CENTER_CENTER, "No library values yet", bold(16.0), TEXT);
        kit::space(ui, 7.0);
        let r = kit::row(ui, 17.0);
        kit::text(ui, pos2(cx, r.center().y), Align2::CENTER_CENTER, "Add a value that projects using this library can configure.", regular(14.0), MUTED);
        kit::space(ui, 11.5);
        let r = kit::row(ui, 31.0);
        if add_button(ui, Rect::from_center_size(pos2(cx, r.center().y), vec2(116.0, 31.0)), Id::new("library-add-empty")).clicked() { dialog::open(ui.ctx()); }
        return;
    }
    let c = columns(ix, w);
    kit::space(ui, 21.0);
    let r = kit::row(ui, 17.0);
    let head = |s: &str, x: f32, align: Align2| { kit::text(ui, pos2(x, r.center().y), align, s, kit::semibold(12.0), MUTED); };
    head("Name", c.name, Align2::LEFT_CENTER);
    head("Data Type", c.ty, Align2::LEFT_CENTER);
    head("Default Value", c.default, Align2::LEFT_CENTER);
    head("Nullable", c.nullable, Align2::LEFT_CENTER);
    head("Actions", c.actions_end, Align2::RIGHT_CENTER);
    kit::space(ui, 11.0);
    let r = kit::row(ui, 1.0);
    ui.painter().hline(c.name..=c.actions_end, r.center().y, Stroke::new(1.0, TABLE_RULE));
    let mut list = list;
    let before = list.clone();
    let names: Vec<String> = list.iter().map(|v| v.name.clone()).collect();
    for (i, v) in list.iter_mut().enumerate() {
        kit::space(ui, 6.0);
        let r = kit::row(ui, FIELD);
        let cy = r.center().y;
        // The name: bold, a field once clicked (a valid new name is kept when left, else the name before).
        let others: Vec<&str> = names.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, n)| n.as_str()).collect();
        if let Some(new) = name_cell(ui, Rect::from_min_max(pos2(c.name - 7.0, r.top()), pos2(c.ty - 20.0, r.bottom())), Id::new(("library-value-name", i)), &v.name) {
            if name_error(&new, &others).is_none() { v.name = new; }
        }
        let shown_ty = if matches!(v.ty.as_str(), "Data Type" | "Enum") && !v.data_type.is_empty() { v.data_type.clone() } else { v.ty.clone() };
        kit::text(ui, pos2(c.ty, cy), Align2::LEFT_CENTER, &shown_ty, regular(BODY), MUTED);
        if v.ty != "Action" {
            let field = Rect::from_min_max(pos2(c.default, r.top()), pos2(c.default_end, r.bottom()));
            let id = Id::new(("library-value-default", i));
            // The frame the whole width, the × inside it.
            let e = framed_edit(ui, field, Rect::from_min_max(field.min, pos2(field.right() - 28.0, field.bottom())), id, &v.default);
            if e.changed { v.default = e.text.clone(); }
            let x = pos2(field.right() - 16.5, cy);
            let hit = Rect::from_center_size(x, vec2(18.0, 18.0));
            let xr = ui.interact(hit, Id::new(("library-value-clear", i)), Sense::click());
            ui.painter().text(x, Align2::CENTER_CENTER, icon::X.to_string(), lucide(13.0), if xr.hovered() { TEXT } else { MUTED });
            if xr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
            if xr.clicked() { v.default.clear(); ui.ctx().data_mut(|d| d.remove::<String>(id.with("draft"))); }
        }
        let track = Rect::from_min_size(pos2(c.nullable, cy - 8.5), vec2(30.0, 17.0));
        kit::switch_state(ui, track, v.nullable, true);
        let sr = ui.interact(track.expand(3.0), Id::new(("library-value-nullable", i)), Sense::click());
        if sr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if sr.clicked() { v.nullable = !v.nullable; }
        let trash = Rect::from_center_size(pos2(c.actions_end - 14.5, cy), vec2(28.0, 28.0));
        let tr = ui.interact(trash, Id::new(("library-value-delete", i)), Sense::click());
        if tr.hovered() { ui.painter().rect_filled(trash, 4, TRASH_HOVER); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        ui.painter().text(trash.center(), Align2::CENTER_CENTER, icon::TRASH.to_string(), lucide(13.0), if tr.hovered() { DANGER } else { MUTED });
        tip_at(ui, Id::new(("library-tip-delete", i)), trash, TIP_DELETE, 279.0, true, 12.0);
        if tr.clicked() { dialog::confirm_delete(ui.ctx(), i); }
    }
    if list != before { store(app.project.scope(), &list); }
    kit::space(ui, 17.5);
    let r = kit::row(ui, FIELD);
    if add_button(ui, Rect::from_min_size(pos2(ix, r.top()), vec2(116.0, FIELD)), Id::new("library-add")).clicked() { dialog::open(ui.ctx()); }
}

/// A one-line field framed by `frame`, its text in `text_rect` (kit::edit's draft and focus, room for an icon).
fn framed_edit(ui: &mut Ui, frame: Rect, text_rect: Rect, id: Id, saved: &str) -> kit::Edit {
    let draft_id = id.with("draft");
    let mut text = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
    let focused_before = ui.memory(|m| m.has_focus(id));
    kit::field_frame(ui, frame, focused_before, kit::Border::Normal);
    let te = egui::TextEdit::singleline(&mut text).id(id).frame(false)
        .margin(egui::Margin { left: 10, right: 2, top: 0, bottom: 0 })
        .vertical_align(egui::Align::Center).font(regular(BODY)).text_color(TEXT).return_key(None);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add_sized(text_rect.size(), te);
    let changed = resp.changed();
    let focused = resp.has_focus();
    let enter = focused && ui.input(|i| i.key_pressed(Key::Enter));
    let had = ui.ctx().data(|d| d.get_temp::<String>(draft_id).is_some());
    let left = resp.lost_focus() || (!focused && had);
    if focused { ui.ctx().data_mut(|d| d.insert_temp(draft_id, text.clone())); } else { ui.ctx().data_mut(|d| d.remove::<String>(draft_id)); }
    kit::Edit { text, changed, left, enter, focused }
}

/// « + Add Value », outlined.
fn add_button(ui: &mut Ui, rect: Rect, id: Id) -> egui::Response {
    let resp = ui.interact(rect, id, Sense::click());
    let p = ui.painter();
    p.rect(rect, 6, if resp.hovered() { MENU_HIGHLIGHT } else { Color32::TRANSPARENT }, Stroke::new(1.0, FIELD_BORDER), StrokeKind::Inside);
    p.text(pos2(rect.left() + 24.0, rect.center().y), Align2::CENTER_CENTER, icon::PLUS.to_string(), lucide(13.0), TEXT);
    p.text(pos2(rect.left() + 38.0, rect.center().y), Align2::LEFT_CENTER, "Add Value", regular(BODY), TEXT);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}

/// A value's name in the table: bold text, lit when hovered, a field once clicked. The name typed, when left or
/// on Enter.
fn name_cell(ui: &mut Ui, rect: Rect, id: Id, saved: &str) -> Option<String> {
    let draft_id = id.with("draft");
    let mut text = ui.ctx().data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| saved.to_string());
    let focused_before = ui.memory(|m| m.has_focus(id));
    if focused_before {
        kit::field_frame(ui, rect, true, kit::Border::Normal);
    } else if ui.rect_contains_pointer(rect) {
        ui.painter().rect_filled(rect, 6, NAME_HOVER);
    }
    let te = egui::TextEdit::singleline(&mut text).id(id).frame(false)
        .margin(egui::Margin { left: 9, right: 9, top: 0, bottom: 0 })
        .vertical_align(egui::Align::Center).font(bold(BODY)).text_color(TEXT).return_key(None);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = child.add_sized(rect.size(), te);
    if resp.changed() { text = text.chars().filter(|c| name_char(*c)).collect(); }
    let focused = resp.has_focus();
    let enter = focused && ui.input(|i| i.key_pressed(Key::Enter));
    let had = ui.ctx().data(|d| d.get_temp::<String>(draft_id).is_some());
    let left = resp.lost_focus() || (!focused && had);
    if enter { ui.memory_mut(|m| m.surrender_focus(id)); }
    if focused && !enter {
        ui.ctx().data_mut(|d| d.insert_temp(draft_id, text.clone()));
    } else {
        ui.ctx().data_mut(|d| d.remove::<String>(draft_id));
    }
    (left || enter).then_some(text).filter(|t| t != saved)
}

fn publish_history(app: &mut FlowApp, ui: &mut Ui, ix: f32, w: f32) {
    let list = history(&app.project);
    kit::space(ui, 14.0);
    for (i, (v, description, time)) in list.iter().enumerate() {
        if i > 0 {
            let r = kit::row(ui, 1.0);
            ui.painter().hline(ix..=ix + w, r.center().y, Stroke::new(1.0, TABLE_RULE));
        }
        let r = kit::row(ui, 36.0);
        let t = kit::text(ui, pos2(ix, r.center().y), Align2::LEFT_CENTER, v, bold(BODY), TEXT);
        if !description.is_empty() {
            ui.painter().with_clip_rect(Rect::from_min_max(pos2(t.right() + 16.0, r.top()), pos2(ix + w - 180.0, r.bottom())))
                .text(pos2(t.right() + 16.0, r.center().y), Align2::LEFT_CENTER, description, regular(BODY), MUTED);
        }
        kit::text(ui, pos2(ix + w, r.center().y), Align2::RIGHT_CENTER, &when(*time * 1000), regular(NOTE), MUTED);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> crate::core::model::Project { crate::core::model::project_from_template("Blank", "mytesta") }

    #[test]
    fn versions_are_three_numbers() {
        for ok in ["0.0.1", "2.0.0", "10.20.30"] { assert!(version_valid(ok), "{ok}"); }
        for bad in ["", "abc", "-1", "1.0", "1.0.0.0", "1..0", "1.0.a", " 1.0.0"] { assert!(!version_valid(bad), "{bad}"); }
    }

    #[test]
    fn the_proposal_follows_the_history_and_a_typed_version_wins() {
        let mut p = project();
        assert_eq!(proposal(&p), "0.0.1");
        assert_eq!(version(&p), "0.0.1");
        assert!(!is_library(&p));
        setting::lib::VERSION.set(&mut p, "2.0.0");
        assert_eq!(version(&p), "2.0.0");
        assert!(is_library(&p));
        setting::lib::VERSION.set(&mut p, "abc");
        assert_eq!(version(&p), "0.0.1", "an invalid version is never used");
        // The versions published (crate::setting::project_setup::dependency::model), whatever order they were published in.
        crate::setting::project_setup::dependency::model::publish(&mut p, "1.2.3", "first").unwrap();
        crate::setting::project_setup::dependency::model::publish(&mut p, "0.9.0", "").unwrap();
        assert_eq!(latest(&p).as_deref(), Some("1.2.3"));
        assert_eq!(proposal(&p), "1.2.4");
        assert_eq!(history(&p)[0], ("1.2.3".to_string(), "first".to_string(), history(&p)[0].2));
    }

    #[test]
    fn names_say_what_is_wrong() {
        assert_eq!(name_error("", &[]).as_deref(), Some("Name cannot be empty"));
        assert_eq!(name_error("1", &[]).as_deref(), Some("First character can't be number."));
        assert_eq!(name_error("1abc", &[]).as_deref(), Some("First character can't be number."));
        assert!(name_error("testValue", &[]).is_none());
        assert!(name_error("testValue", &["testValue"]).is_some());
        assert!(name_error("class", &[]).is_some());
        let typed: String = "-1 é".chars().filter(|c| name_char(*c)).collect();
        assert_eq!(typed, "1");
    }

    #[test]
    fn values_are_saved_and_read_back() {
        let mut p = project();
        let list = vec![
            LibValue { name: "apiKey".into(), ty: "String".into(), default: "abc".into(), nullable: false, ..Default::default() },
            LibValue { name: "onEvent".into(), ty: "Action".into(), nullable: true, params: vec![
                Param { name: "message".into(), description: "What happened".into(), ty: "String".into(), is_list: false, nullable: true },
                Param { name: "codes".into(), description: String::new(), ty: "Integer".into(), is_list: true, nullable: false },
            ], ..Default::default() },
            LibValue { name: "task".into(), ty: "Data Type".into(), data_type: "Task".into(), ..Default::default() },
        ];
        store(&mut p, &list);
        setting::lib::VERSION.set(&mut p, "1.0.0");
        setting::lib::DESCRIPTION.set(&mut p, "First version");
        let back = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        assert_eq!(values(&back), list);
        assert_eq!(setting::lib::VERSION.or(&back, ""), "1.0.0");
        assert_eq!(setting::lib::DESCRIPTION.get(&back), "First version");
        // Older rows (name, type, default) read as nullable Strings.
        setting::lib::VALUES.set_rows(&mut p, &[vec!["APIKey".into(), "String".into(), "x".into()]]);
        assert_eq!(values(&p), vec![LibValue { name: "APIKey".into(), default: "x".into(), ..Default::default() }]);
        store(&mut p, &[]);
        assert!(!setting::lib::VALUES.is_set(&p));
    }

    #[test]
    fn publishing_reaches_the_projects_that_depend_on_the_library() {
        use crate::setting::project_setup::dependency::model as deps;
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        app.project.open(project());
        setting::lib::DESCRIPTION.set(app.project.setup(), "desc test");
        assert_eq!(publish(&mut app).unwrap(), "0.0.1");
        assert_eq!(deps::published_versions(&app.project), vec!["0.0.1".to_string()]);
        assert!(deps::project_id(&app.project).is_some(), "the first publication names the library");
        assert_eq!(history(&app.project).len(), 1);
        assert_eq!(history(&app.project)[0].1, "desc test");
        assert_eq!(setting::lib::DESCRIPTION.get(&app.project), "");
        assert_eq!(version(&app.project), "0.0.2");
        // A project depending on the library gets its latest version.
        let mut user = project();
        assert_eq!(deps::add_library(&mut user, &app.project), Ok(0));
        assert_eq!(deps::library_deps(&user)[0].version, "0.0.1");
        setting::lib::VERSION.set(app.project.setup(), "0.0.1");
        assert!(publish(&mut app).is_err(), "a version not above the latest is refused");
        setting::lib::VERSION.set(app.project.setup(), "1.0.0");
        assert_eq!(publish(&mut app).unwrap(), "1.0.0");
        assert_eq!(proposal(&app.project), "1.0.1");
        // The new version is there for it to choose.
        assert!(deps::release(&app.project, "1.0.0").is_some());
        assert_eq!(deps::set_library_version(&mut user, 0, &app.project, "1.0.0"), Ok(()));
        assert_eq!(deps::library_deps(&user)[0].version, "1.0.0");
    }

    pub fn sample() -> crate::core::model::Project {
        let mut p = project();
        p.data_types.push(crate::core::model::DataType { name: "Task".into(), fields: vec![crate::core::model::Variable::new("title", crate::core::model::VarType::String, "")], folder: String::new() });
        p.enums.push(crate::editor::data::schema::EnumDef { name: "Mode".into(), values: vec!["light".into(), "dark".into()], folder: String::new() });
        store(&mut p, &[
            LibValue { name: "apiKey".into(), ty: "String".into(), default: "abc'\"$x".into(), nullable: false, ..Default::default() },
            LibValue { name: "maxItems".into(), ty: "Integer".into(), default: "12".into(), nullable: false, ..Default::default() },
            LibValue { name: "ratio".into(), ty: "Double".into(), default: "1.5".into(), ..Default::default() },
            LibValue { name: "accent".into(), ty: "Color".into(), default: "#4B39EF".into(), nullable: false, ..Default::default() },
            LibValue { name: "logo".into(), ty: "ImagePath".into(), ..Default::default() },
            LibValue { name: "intro".into(), ty: "VideoPath".into(), ..Default::default() },
            LibValue { name: "chime".into(), ty: "AudioPath".into(), ..Default::default() },
            LibValue { name: "enabled".into(), ty: "Boolean".into(), default: "true".into(), nullable: false, ..Default::default() },
            LibValue { name: "since".into(), ty: "DateTime".into(), default: "2024-01-02".into(), nullable: false, ..Default::default() },
            LibValue { name: "config".into(), ty: "JSON".into(), default: "{\"a\": 1}".into(), ..Default::default() },
            LibValue { name: "task".into(), ty: "Data Type".into(), data_type: "Task".into(), nullable: false, ..Default::default() },
            LibValue { name: "mode".into(), ty: "Enum".into(), data_type: "Mode".into(), default: "dark".into(), nullable: false, ..Default::default() },
            LibValue { name: "onEvent".into(), ty: "Action".into(), params: vec![
                Param { name: "message".into(), ty: "String".into(), nullable: true, ..Default::default() },
                Param { name: "codes".into(), ty: "Integer".into(), is_list: true, ..Default::default() },
                Param { name: "where".into(), ty: "LatLng".into(), nullable: true, ..Default::default() },
                Param { name: "doc".into(), ty: "Document".into(), ..Default::default() },
            ], ..Default::default() },
            LibValue { name: "onReady".into(), ty: "Action".into(), nullable: false, ..Default::default() },
        ]);
        setting::lib::VERSION.set(&mut p, "1.2.0");
        p
    }

    fn file<'a>(files: &'a [crate::export::codegen::CodeFile], path: &str) -> &'a str {
        files.iter().find(|f| f.path == path).map(|f| f.text.as_str()).unwrap_or_else(|| panic!("no {path}"))
    }

    #[test]
    fn the_values_become_a_class_and_the_version_the_pubspecs() {
        let p = sample();
        let files = crate::export::codegen::all_files(&p);
        let lib = file(&files, "lib/library_values.dart");
        for line in ["class LibraryValues {", "  String apiKey = 'abc\\'\"\\$x';", "  int maxItems = 12;", "  double? ratio = 1.5;", "  Color accent = const Color(0xFF4B39EF);",
            "  String? logo;", "  bool enabled = true;", "  DateTime since = DateTime.tryParse('2024-01-02') ?? DateTime.fromMillisecondsSinceEpoch(0);",
            "  dynamic config = jsonDecode('{\"a\": 1}');", "  TaskStruct task = TaskStruct();", "  Mode mode = Mode.dark;",
            "  Future Function(String? message, List<int> codes, LatLng? where, dynamic doc)? onEvent;", "  Future Function() onReady = () async {};",
            "import '/backend/schema/structs/task_struct.dart';", "import '/backend/schema/enums/enums.dart';", "import 'dart:convert';"] {
            assert!(lib.contains(line), "{line}\n{lib}");
        }
        assert!(file(&files, "pubspec.yaml").contains("\nversion: 1.2.0+1\n"));
        assert!(files.iter().any(|f| f.text.starts_with("export '/library_values.dart';")), "the util file exports the values");
    }

    #[test]
    fn a_project_that_is_no_library_exports_as_before() {
        let p = project();
        let files = crate::export::codegen::all_files(&p);
        assert!(!files.iter().any(|f| f.path == "lib/library_values.dart"));
        assert!(file(&files, "pubspec.yaml").contains("\nversion: 1.0.0+1\n"));
        assert!(issues(&p).is_empty());
    }

    #[test]
    fn a_missing_data_type_is_an_issue_and_exports_as_dynamic() {
        let mut p = project();
        store(&mut p, &[LibValue { name: "task".into(), ty: "Data Type".into(), data_type: "Gone".into(), nullable: false, ..Default::default() }]);
        assert_eq!(issues(&p).len(), 1);
        assert!(values_file(&p).unwrap().text.contains("  dynamic task;"));
    }
}

#[cfg(test)]
#[test]
#[ignore = "writes the sample project for the Flutter build check (FULLAPP_SAMPLE_OUT=<file.json>)"]
fn write_library_sample() {
    let out = std::env::var("FULLAPP_SAMPLE_OUT").expect("FULLAPP_SAMPLE_OUT");
    std::fs::write(out, crate::core::model::project_to_json(&tests::sample())).unwrap();
}

#[cfg(test)]
mod ui_tests {
    use crate::gate::settings_parity::{parse_state, render};

    fn texts(state: serde_json::Value) -> String {
        let dir = crate::repo::root().join("target/test-scratch/library-page");
        let state = parse_state(&state).unwrap();
        let file = render(&state, &dir).unwrap();
        std::fs::read_to_string(file.with_extension("txt")).unwrap()
    }
    fn has(t: &str, s: &str) -> bool { t.lines().any(|l| l.ends_with(&format!("\t{s}"))) }

    #[test]
    fn the_version_is_proposed_at_once_and_an_invalid_one_dropped() {
        let t = texts(serde_json::json!({"capture": "opening", "section": "Publish as Library"}));
        assert!(has(&t, "0.0.1") && !has(&t, super::VERSION_HINT), "nothing to wait for: {t}");
        let t = texts(serde_json::json!({"capture": "refresh", "section": "Publish as Library", "settings": {"lib.version": "2.0.0"}, "steps": [{"click_at": [937, 259]}]}));
        assert!(has(&t, "0.0.1") && !has(&t, "2.0.0"), "Refresh proposes at once: {t}");
        let t = texts(serde_json::json!({"capture": "abc", "section": "Publish as Library", "steps": [{"wait": 30}, {"click": "0.0.1", "dx": 100}, {"key": "End"}, {"key": "Backspace", "times": 5}, {"type": "abc"}, {"blur": true}]}));
        assert!(has(&t, "0.0.1") && !has(&t, "abc"), "{t}");
    }

    #[test]
    fn the_dialog_checks_the_name_and_creates_the_value() {
        let t = texts(serde_json::json!({"capture": "empty", "section": "Publish as Library", "steps": [{"click": "Add Value"}, {"click": "Create"}]}));
        assert!(has(&t, "Name cannot be empty"), "{t}");
        let t = texts(serde_json::json!({"capture": "number", "section": "Publish as Library", "steps": [{"click": "Add Value"}, {"type": "-1 é"}, {"click": "Create"}]}));
        assert!(has(&t, "First character can't be number."), "{t}");
        let t = texts(serde_json::json!({"capture": "created", "section": "Publish as Library", "steps": [{"click": "Add Value"}, {"type": "testValue"}, {"click": "Create"}]}));
        assert!(has(&t, "testValue") && has(&t, "Default Value") && !has(&t, "Add Library Value"), "{t}");
    }

    #[test]
    fn deleting_a_value_asks_first() {
        let rows = "[[\"testValue\",\"String\",\"\",\"true\"]]";
        let t = texts(serde_json::json!({"capture": "ask", "section": "Publish as Library", "settings": {"lib.values": rows}, "steps": [{"click_at": [1523, 615]}]}));
        assert!(has(&t, "Delete testValue?") && has(&t, "testValue"), "{t}");
        let t = texts(serde_json::json!({"capture": "cancel", "section": "Publish as Library", "settings": {"lib.values": rows}, "steps": [{"click_at": [1523, 615]}, {"click": "Cancel"}]}));
        assert!(has(&t, "testValue") && !has(&t, "Delete testValue?"), "{t}");
        let t = texts(serde_json::json!({"capture": "deleted", "section": "Publish as Library", "settings": {"lib.values": rows}, "steps": [{"click_at": [1523, 615]}, {"click": "Delete"}]}));
        assert!(has(&t, "No library values yet"), "{t}");
    }
}
