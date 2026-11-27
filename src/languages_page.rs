//! PROJECT SETUP > Languages as FlutterFlow Studio 7.2.44 lays it out
//! (evidence/settings-parite-20261121/flutterflow/02-project-setup/03-languages, 1600×1000): "App languages" (the
//! languages' chips with their padlock and ×, "Add a language", Primary and Display Language), then, once a primary
//! language is chosen, "Translations": Translate All and Persist Selection (two languages or more), the iOS Permissions
//! Messages and Preset In-App Messages cards, and one card per page and component whose table has a padlock per text
//! (its row) and per language (its column, for that section only).
//!
//! The project keeps it all: `lang.list` (code, name), `lang.default` (primary), `lang.preview` (display),
//! `lang.persist`, `lang.translations`, `lang.locked` (a language's padlock), `lang.fixed` (a text's padlock, for
//! each target language) and `lang.section_locked` (scope, language). Translating calls what FullApp already has
//! (`translation_editor::translate_dialog`), leaving out what is locked; `localization::export_files` writes the .arb
//! files and the language code of the exported app.
use crate::localization::{self as l10n, SourceText};
use crate::model::Project;
use crate::project_setting as setting;
use crate::setup_kit::{self as k, icon};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};

const DOCS: &str = "https://docs.flutterflow.io/concepts/localization";
/// Languages of FullApp's catalogue the original's list doesn't offer (its list goes Afar, Afrikaans, Akan, Albanian,
/// Amharic, Arabic, Armenian, Assamese, Aymara, Azerbaijani…, and « fr » finds Afrikaans and French only).
const NOT_LISTED: [&str; 5] = ["ab", "an", "av", "ae", "fy"];
const PRIMARY_TIP: &str = "The base language of your application.";
const DISPLAY_TIP: &str = "Select which language to view your app in the App Builder.";
const PERSIST_TIP: &str = "Whether to store the user's language selection in local storage so that it persists when they next open the app.";
const TRANSLATE_ALL_TIP: &str = "Translate all texts in your app to all other languages in your app (excluding locked languages, texts marked \"Fixed\" below, and messages that still use FullApp's default text).";

pub fn language_name(code: &str) -> String {
    crate::languages::CATALOG.iter().find(|(c, _)| *c == code).map(|(_, n)| n.to_string()).unwrap_or_else(|| code.into())
}

/// The languages the "Add a language" list offers: the catalogue by name, less those added, holding `query`.
pub fn addable(p: &Project, query: &str) -> Vec<(String, String)> {
    let added: Vec<String> = crate::localization::selected_languages(p).into_iter().filter_map(|r| r.first().cloned()).collect();
    let q = query.trim().to_lowercase();
    let mut v: Vec<(String, String)> = crate::languages::CATALOG.iter()
        .filter(|(c, n)| !NOT_LISTED.contains(c) && !added.iter().any(|a| a == c) && (q.is_empty() || n.to_lowercase().contains(&q)))
        .map(|(c, n)| (c.to_string(), n.to_string())).collect();
    v.sort_by(|a, b| a.1.cmp(&b.1));
    v
}

pub fn languages(p: &Project) -> Vec<String> { crate::localization::selected_languages(p).into_iter().filter_map(|r| r.first().cloned()).collect() }

/// The primary language, once chosen among the languages added.
pub fn primary(p: &Project) -> Option<String> {
    let code = setting::lang::DEFAULT.raw(p)?.clone();
    languages(p).contains(&code).then_some(code)
}

pub fn add_language(p: &mut Project, code: &str) {
    let mut list = crate::localization::selected_languages(p);
    if list.iter().any(|r| r.first().is_some_and(|c| c == code)) { return; }
    list.push(vec![code.into(), language_name(code)]);
    setting::lang::LIST.set_rows(p, &list);
}

/// The primary language; the display language follows it until one is chosen.
pub fn set_primary(p: &mut Project, code: &str) {
    setting::lang::DEFAULT.set(p, code);
    if !setting::lang::PREVIEW.raw(p).is_some_and(|d| languages(p).contains(d)) { setting::lang::PREVIEW.set(p, code); }
}

/// Removes a language and everything kept for it (translations, padlocks). The primary language can't be removed.
pub fn remove_language(p: &mut Project, code: &str) -> Result<(), &'static str> {
    if primary(p).as_deref() == Some(code) { return Err("Cannot remove primary language."); }
    let mut list = crate::localization::selected_languages(p);
    list.retain(|r| r.first().map(String::as_str) != Some(code));
    setting::lang::LIST.set_rows(p, &list);
    let same = |a: &str| a.replace('-', "_") == code.replace('-', "_");
    for (key, column) in [(setting::lang::TRANSLATIONS, 1), (setting::lang::FIXED, 1), (setting::lang::SECTION_LOCKED, 1), (setting::lang::LOCKED, 0)] {
        let mut r = key.rows(p);
        r.retain(|row| !row.get(column).is_some_and(|c| same(c)));
        key.set_rows(p, &r);
    }
    if setting::lang::PREVIEW.raw(p).is_some_and(|d| same(d)) {
        match primary(p) { Some(pr) => { setting::lang::PREVIEW.set(p, pr); } None => { setting::lang::PREVIEW.clear(p); } }
    }
    Ok(())
}

pub fn language_locked(p: &Project, code: &str) -> bool { setting::lang::LOCKED.rows(p).iter().any(|r| r.first().is_some_and(|c| c == code)) }
pub fn toggle_language_lock(p: &mut Project, code: &str) {
    let mut r = setting::lang::LOCKED.rows(p);
    if language_locked(p, code) { r.retain(|x| x.first().map(String::as_str) != Some(code)); } else { r.push(vec![code.into()]); }
    setting::lang::LOCKED.set_rows(p, &r);
}
pub fn section_locked(p: &Project, scope: &str, code: &str) -> bool { setting::lang::SECTION_LOCKED.rows(p).iter().any(|r| r.len() >= 2 && r[0] == scope && r[1] == code) }
pub fn toggle_section_lock(p: &mut Project, scope: &str, code: &str) {
    let mut r = setting::lang::SECTION_LOCKED.rows(p);
    if section_locked(p, scope, code) { r.retain(|x| !(x.len() >= 2 && x[0] == scope && x[1] == code)); } else { r.push(vec![scope.into(), code.into()]); }
    setting::lang::SECTION_LOCKED.set_rows(p, &r);
}
/// A text's padlock: locked when it is fixed for every language but the primary one.
pub fn row_locked(p: &Project, key: &str) -> bool {
    let primary = primary(p).unwrap_or_default();
    let targets: Vec<String> = l10n::codes(p).into_iter().filter(|c| *c != primary).collect();
    !targets.is_empty() && targets.iter().all(|c| crate::translation_editor::fixed(p, key, c))
}
pub fn toggle_row_lock(p: &mut Project, key: &str) {
    let on = !row_locked(p, key);
    let primary = primary(p).unwrap_or_default();
    for code in l10n::codes(p).into_iter().filter(|c| *c != primary) { crate::translation_editor::set_fixed(p, key, &code, on); }
}

/// Whether an automatic translation may write this text in this language: not the primary language, nor a locked
/// language, nor a section's locked column, nor a locked text.
pub fn translatable(p: &Project, source: &SourceText, scope: &str, code: &str) -> bool {
    primary(p).as_deref() != Some(code) && !language_locked(p, code) && !crate::translation_editor::fixed(p, &source.key, code)
        && !(scope != "All pages" && section_locked(p, scope, code))
        && !source.locations.iter().filter_map(|l| l.split(" / ").next()).any(|s| section_locked(p, s, code))
}

#[derive(Clone, Default)]
struct View {
    list: Option<&'static str>,
    query: String,
    remove: Option<String>,
    folded: Vec<String>,
    open: Vec<String>,
}

fn toggle(list: &mut Vec<String>, id: &str) { if let Some(i) = list.iter().position(|x| x == id) { list.remove(i); } else { list.push(id.into()); } }

pub fn page(app: &mut crate::app::FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut v: View = k::get(&ctx, "languages-view");
    k::page(ui, "languages", "Languages", "Choose languages and manage translations.", &[(icon::BOOK_OPEN, "Docs", DOCS)], |ui, card, x| {
        content(app.project.scope(), ui, &mut v, card, x);
    });
    if let Some(code) = v.remove.clone() { remove_dialog(app.project.scope(), &ctx, &mut v, &code); }
    // The translation dialog FullApp already has (Google Cloud Translation with the project's key).
    let id = Id::new("translate-scope");
    if let Some(scope) = ctx.data_mut(|d| d.get_temp::<String>(id)) {
        let mut close = false;
        egui::Modal::new(Id::new("google-translate")).show(&ctx, |ui| {
            ui.set_width(480.0);
            ui.heading(if scope == "All pages" { "Translate All" } else { "Translate" });
            crate::translation_editor::translate_dialog(app.project.scope(), ui, &scope);
            if let Some(status) = ctx.data_mut(|d| d.get_temp::<String>(Id::new("project-setup-message"))) { ui.label(status); }
            if ui.button("Close").clicked() { close = true; }
        });
        if close { ctx.data_mut(|d| d.remove::<String>(id)); }
    }
    k::toasts(&ctx);
    k::set(&ctx, "languages-view", v);
}

fn rule(ui: &Ui, card: Rect, y: f32) { ui.painter().with_clip_rect(card).hline(card.x_range(), y, Stroke::new(1.0, crate::app_details::RULE)); }

/// « Title ⌄ » at `cy`; a click folds it. Returns whether it is open.
fn heading(ui: &mut Ui, v: &mut View, x: f32, cy: f32, title: &str) -> bool {
    let open = !v.folded.iter().any(|f| f == title);
    let t = k::text(ui, x, cy, title, k::semibold(15.0), k::TEXT);
    let c = k::glyph(ui, pos2(t.right() + 14.0, cy + 0.5), if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }, 13.0, k::MUTED);
    if ui.interact(t.union(c).expand(4.0), ui.id().with(("heading", title)), Sense::click()).clicked() { toggle(&mut v.folded, title); }
    open
}

fn icon_button(ui: &mut Ui, center: egui::Pos2, g: char, color: Color32, id: impl std::hash::Hash, tip: &str) -> egui::Response {
    let rect = Rect::from_center_size(center, vec2(22.0, 22.0));
    let response = ui.interact(rect, ui.id().with(("icon", id)), Sense::click());
    if response.hovered() { ui.painter().rect_filled(rect, 4, crate::app_details::MENU_HIGHLIGHT); }
    k::glyph(ui, center, g, 13.0, color);
    k::hover_tip(ui, &response, tip);
    response
}

fn content(p: &mut Project, ui: &mut Ui, v: &mut View, card: Rect, x: f32) {
    let ctx = ui.ctx().clone();
    let top = ui.cursor().min.y;
    let langs = languages(p);
    let primary_code = primary(p);
    let hc = top + 26.5;
    let mut y;
    if heading(ui, v, x, hc, "App languages") {
        let field_top;
        if langs.is_empty() {
            k::text(ui, x, hc + 30.0, "Add the languages your app supports. Then pick the primary one.", k::regular(k::CONTROL), k::MUTED);
            field_top = hc + 51.0;
        } else {
            // The chips: the name, « Primary », the padlock and the ×.
            let mut cx = x;
            let cy = hc + 36.5;
            for code in &langs {
                let name = language_name(code);
                let is_primary = primary_code.as_deref() == Some(code.as_str());
                let nw = k::width(ui, &name, k::regular(k::CONTROL));
                let tw = if is_primary { k::width(ui, "Primary", k::regular(12.0)) + 8.0 } else { 0.0 };
                let chip = Rect::from_min_size(pos2(cx, cy - 15.5), vec2(13.0 + nw + 8.0 + tw + 22.0 + 4.0 + 22.0 + 6.0, 31.0));
                ui.painter().rect(chip, 6, Color32::TRANSPARENT, Stroke::new(1.0, crate::app_details::FIELD_BORDER), StrokeKind::Inside);
                k::text(ui, chip.left() + 13.0, cy, &name, k::regular(k::CONTROL), k::TEXT);
                if is_primary { k::text(ui, chip.left() + 13.0 + nw + 8.0, cy, "Primary", k::regular(12.0), k::MUTED); }
                let lx = chip.left() + 13.0 + nw + 8.0 + tw + 11.0;
                let locked = language_locked(p, code);
                let lock_tip = format!("{} all {name} translations", if locked { "Unlock" } else { "Lock" });
                if icon_button(ui, pos2(lx, cy), if locked { icon::LOCK } else { icon::LOCK_OPEN }, k::MUTED, ("lang-lock", code), &lock_tip).clicked() { toggle_language_lock(p, code); }
                // The primary language's × turns red under the pointer: it can't be removed.
                let xc = pos2(lx + 26.0, cy);
                let hot = is_primary && ui.rect_contains_pointer(Rect::from_center_size(xc, vec2(22.0, 22.0)));
                let xr = icon_button(ui, xc, icon::X, if hot { crate::app_details::ERROR_TEXT } else { k::MUTED }, ("lang-remove", code), "Remove language");
                if xr.clicked() {
                    if is_primary { k::show_toast_kind(&ctx, "Cannot remove primary language.", true); } else { v.remove = Some(code.clone()); }
                }
                cx = chip.right() + 9.0;
            }
            field_top = cy + 15.5 + 12.0;
        }
        // Add a language: the field is the list's search.
        let field = Rect::from_min_size(pos2(x, field_top), vec2(300.0, 32.0));
        let fid = Id::new("languages-add-field");
        let open = v.list == Some("add");
        k::field_frame(ui, field, open, false);
        k::glyph(ui, pos2(field.left() + 16.0, field.center().y), icon::SEARCH, 13.0, k::MUTED);
        k::glyph(ui, pos2(field.right() - 16.5, field.center().y + 0.5), icon::CHEVRON_DOWN, 13.0, k::MUTED);
        if open {
            let mut q = v.query.clone();
            ui.put(Rect::from_min_max(pos2(field.left() + 29.0, field.top() + 1.0), pos2(field.right() - 30.0, field.bottom() - 1.0)),
                egui::TextEdit::singleline(&mut q).id(fid).frame(false).vertical_align(egui::Align::Center).font(k::regular(k::CONTROL)).text_color(k::TEXT)
                    .hint_text(egui::RichText::new("Add a language").color(k::MUTED).font(k::regular(k::CONTROL))));
            ctx.memory_mut(|m| m.request_focus(fid));
            v.query = q;
            let options = addable(p, &v.query);
            let names: Vec<String> = options.iter().map(|o| o.1.clone()).collect();
            match k::list_popup_search(&ctx, Id::new("languages-add-list"), field, &names, &v.query, "No language found") {
                k::ListResult::Picked(i) => { add_language(p, &options[i].0); v.list = None; v.query.clear(); }
                k::ListResult::Closed => { v.list = None; v.query.clear(); }
                k::ListResult::Open => {}
            }
        } else {
            k::text(ui, field.left() + 33.0, field.center().y, "Add a language", k::regular(k::CONTROL), k::MUTED);
            if ui.interact(field, ui.id().with("add-language"), Sense::click()).clicked() { v.list = Some("add"); v.query.clear(); }
        }
        y = field.bottom();
        if !langs.is_empty() {
            let ly = field.bottom() + 34.0;
            let display = setting::lang::PREVIEW.raw(p).filter(|d| langs.contains(d)).cloned();
            for (i, (label, tip, wrap, current, mode)) in [("Primary Language", PRIMARY_TIP, 365.0, primary_code.clone(), "primary"), ("Display Language", DISPLAY_TIP, 285.0, display, "display")].into_iter().enumerate() {
                let lx = x + 324.0 * i as f32;
                let l = k::text(ui, lx, ly, label, k::regular(k::CONTROL), k::MUTED);
                let info = Rect::from_center_size(pos2(l.right() + 11.0, ly), vec2(16.0, 16.0));
                let r = ui.interact(info, ui.id().with(("info", label)), Sense::hover());
                k::glyph(ui, info.center(), icon::INFO, 13.0, k::MUTED);
                k::hover_tip_rich(ui, &r, &[(tip, k::TEXT)], wrap);
                let select = Rect::from_min_size(pos2(lx, ly + 14.0), vec2(300.0, 32.0));
                let shown = current.as_deref().map(language_name).unwrap_or_else(|| "Select a language".into());
                if k::select_box(ui, select, ("lang-select", mode), &shown).clicked() { v.list = if v.list == Some(mode_name(mode)) { None } else { Some(mode_name(mode)) }; }
                if v.list == Some(mode_name(mode)) {
                    let names: Vec<String> = langs.iter().map(|c| language_name(c)).collect();
                    let cur = current.as_ref().and_then(|c| langs.iter().position(|l| l == c));
                    match k::list_popup_plain(&ctx, Id::new(("languages-list", mode)), select, &names, cur, "") {
                        k::ListResult::Picked(j) => {
                            if mode == "primary" { set_primary(p, &langs[j]); } else { setting::lang::PREVIEW.set(p, langs[j].clone()); }
                            v.list = None;
                        }
                        k::ListResult::Closed => v.list = None,
                        k::ListResult::Open => {}
                    }
                }
                y = select.bottom();
            }
        }
        y += 12.0;
    } else {
        y = hc + 21.0;
    }
    let Some(primary_code) = primary(p) else {
        ui.allocate_space(vec2(1.0, (y + 20.0 - ui.cursor().min.y).max(0.0)));
        return;
    };
    // Translations.
    rule(ui, card, y);
    let several = langs.len() > 1;
    let tc = y + if several { 28.0 } else { 21.0 };
    let right = card.right() - 28.0;
    let open = heading(ui, v, x, tc, "Translations");
    if several {
        let b = Rect::from_min_max(pos2(right - 128.0, tc - 16.0), pos2(right, tc + 16.0));
        let response = k::primary_font(ui, b, Some(icon::LANGUAGES), "Translate All", true, "translate-all", k::regular(k::CONTROL));
        k::hover_tip_rich(ui, &response, &[(TRANSLATE_ALL_TIP, k::TEXT)], 345.0);
        if response.clicked() { ctx.data_mut(|d| d.insert_temp(Id::new("translate-scope"), "All pages".to_string())); }
    }
    y = tc + 21.0;
    if open {
        let mut cy = tc + 26.0;
        if several {
            let py = tc + 44.0;
            let mut persist = setting::lang::PERSIST.on(p);
            if k::switch_row_gap(ui, x, py, &mut persist, "Persist Selection", k::CONTROL, k::MUTED, 38.0) { setting::lang::PERSIST.set(p, persist); }
            let w = k::width(ui, "Persist Selection", k::regular(k::CONTROL));
            let info = Rect::from_center_size(pos2(x + 38.0 + w + 11.0, py), vec2(16.0, 16.0));
            let r = ui.interact(info, ui.id().with("persist-info"), Sense::hover());
            k::glyph(ui, info.center(), icon::INFO, 13.0, k::MUTED);
            k::hover_tip_rich(ui, &r, &[(PERSIST_TIP, k::TEXT)], 280.0);
            cy = py + 33.0;
        }
        let sources = l10n::sources(p);
        let codes = l10n::codes(p);
        let w = right - x;
        for (title, scope, text, empty) in [
            ("iOS Permissions Messages", "iOS Permission Messages", "Specify the messages that iOS users see when they are prompted to grant permissions to your app (such as camera or photo library access).", "Your app doesn't request any iOS permissions yet."),
            ("Preset In-App Messages", "Preset In-App Messages", "Translations for the various in-app messages your app shows for certain actions.", "No preset messages yet. They appear once your app uses authentication, file uploads or payments."),
        ] {
            cy = message_card(p, ui, v, x, cy, w, title, scope, text, empty, &sources, &codes, several) + 14.0;
        }
        if several {
            let caps = cy + 28.0;
            k::text(ui, x, caps, "PAGES AND COMPONENTS", k::semibold(11.5), k::MUTED);
            cy = caps + 21.0;
            let groups: Vec<(String, String, &str)> = p.pages.iter().map(|pg| (pg.name.clone(), pg.name.clone(), "Page"))
                .chain(p.components.iter().map(|c| (c.name.clone(), format!("Component {}", c.name), "Component"))).collect();
            for (name, scope, kind) in groups {
                cy = page_card(p, ui, v, x, cy, w, &name, &scope, kind, &sources, &codes, &primary_code) + 14.0;
            }
        }
        y = cy;
    }
    ui.allocate_space(vec2(1.0, (y + 20.0 - ui.cursor().min.y).max(0.0)));
}

fn mode_name(mode: &str) -> &'static str { if mode == "primary" { "primary" } else { "display" } }

/// A folding card's header: name, chevron, the kind's pill; open, the translate button on the right.
fn card_header(ui: &mut Ui, v: &mut View, x: f32, cy: f32, right: f32, name: &str, id: &str, kind: &str, button: Option<(&str, f32)>) -> (bool, bool) {
    let open = v.open.iter().any(|o| o == id);
    let t = k::text(ui, x + 24.0, cy, name, k::semibold(14.0), k::TEXT);
    let c = k::glyph(ui, pos2(t.right() + 13.0, cy + 0.5), if open { icon::CHEVRON_DOWN } else { icon::CHEVRON_RIGHT }, 12.0, k::MUTED);
    if !kind.is_empty() { k::pill(ui, pos2(c.right() + 9.0, cy), true, kind, k::semibold(11.5), k::PILL, k::PILL_TEXT, 22.0, 9.0); }
    if ui.interact(t.union(c).expand(4.0), ui.id().with(("card", id)), Sense::click()).clicked() { toggle(&mut v.open, id); }
    let mut clicked = false;
    if let (true, Some((label, by))) = (open, button) {
        let bw = k::width(ui, label, k::semibold(k::CONTROL)) + 21.0 + 30.0;
        let b = Rect::from_min_max(pos2(right - 17.0 - bw, by - 16.0), pos2(right - 17.0, by + 15.0));
        clicked = k::primary_font(ui, b, Some(icon::LANGUAGES), label, true, ("translate", id), k::regular(k::CONTROL)).clicked();
    }
    (open, clicked)
}

#[allow(clippy::too_many_arguments)]
fn message_card(p: &mut Project, ui: &mut Ui, v: &mut View, x: f32, top: f32, w: f32, title: &str, scope: &str, text: &str, empty: &str, sources: &[SourceText], codes: &[String], several: bool) -> f32 {
    let slot = ui.painter().add(egui::Shape::Noop);
    let right = x + w;
    let (open, clicked) = card_header(ui, v, x, top + 25.0, right, title, scope, "", several.then_some(("Translate Messages", top + 37.0)));
    if clicked { ui.ctx().data_mut(|d| d.insert_temp(Id::new("translate-scope"), scope.to_string())); }
    let mut bottom = top + 50.0;
    if open {
        k::text(ui, x + 24.0, top + 49.0, text, k::regular(k::CONTROL), k::MUTED);
        let entries: Vec<&SourceText> = sources.iter().filter(|s| crate::translation_editor::in_scope(s, scope)).collect();
        if entries.is_empty() {
            k::text(ui, x + 24.0, top + 88.0, empty, k::regular(k::CONTROL), k::MUTED);
            bottom = top + 121.0;
        } else {
            let y = table(p, ui, x, top + 80.0, scope, &entries, codes);
            bottom = y + 18.0;
        }
    }
    ui.painter().set(slot, egui::epaint::RectShape::new(Rect::from_min_max(pos2(x, top), pos2(right, bottom)), 10, k::CARD, Stroke::new(1.0, k::EDGE), StrokeKind::Inside));
    bottom
}

#[allow(clippy::too_many_arguments)]
fn page_card(p: &mut Project, ui: &mut Ui, v: &mut View, x: f32, top: f32, w: f32, name: &str, scope: &str, kind: &str, sources: &[SourceText], codes: &[String], _primary: &str) -> f32 {
    let slot = ui.painter().add(egui::Shape::Noop);
    let right = x + w;
    let open = v.open.iter().any(|o| o == scope);
    let (open2, clicked) = card_header(ui, v, x, top + if open { 32.0 } else { 28.0 }, right, name, scope, kind, Some(("Translate Page", top + 32.0)));
    if clicked { ui.ctx().data_mut(|d| d.insert_temp(Id::new("translate-scope"), scope.to_string())); }
    let mut bottom = top + 54.0;
    if open && open2 {
        let entries: Vec<&SourceText> = sources.iter().filter(|s| crate::translation_editor::in_scope(s, scope)).collect();
        if entries.is_empty() {
            k::text(ui, x + 24.0, top + 79.0, "No text to translate in this page.", k::regular(k::CONTROL), k::MUTED);
            bottom = top + 108.0;
        } else {
            bottom = table(p, ui, x, top + 61.0, scope, &entries, codes) + 22.0;
        }
    }
    ui.painter().set(slot, egui::epaint::RectShape::new(Rect::from_min_max(pos2(x, top), pos2(right, bottom)), 10, k::CARD, Stroke::new(1.0, k::EDGE), StrokeKind::Inside));
    bottom
}

/// The table: a column per language (its name and its padlock for this section), a row per text (its padlock, its
/// text in each language). Returns the last row's bottom.
fn table(p: &mut Project, ui: &mut Ui, x: f32, top: f32, scope: &str, entries: &[&SourceText], codes: &[String]) -> f32 {
    let primary = primary(p).unwrap_or_default();
    let mut ordered: Vec<String> = codes.iter().filter(|c| **c == primary).cloned().collect();
    ordered.extend(codes.iter().filter(|c| **c != primary).cloned());
    let hy = top + 18.0;
    for (i, code) in ordered.iter().enumerate() {
        let cx = x + 60.0 + 270.0 * i as f32;
        let name = language_name(code);
        k::text(ui, cx, hy, &name, k::semibold(k::CONTROL), k::TEXT);
        let locked = section_locked(p, scope, code);
        let tip = format!("{} {name} for this section only", if locked { "Unlock" } else { "Lock" });
        if icon_button(ui, pos2(cx + 238.0, hy), if locked { icon::LOCK } else { icon::LOCK_OPEN }, k::MUTED, ("col-lock", scope, code), &tip).clicked() { toggle_section_lock(p, scope, code); }
    }
    let mut y = hy + 21.0;
    // The page's texts first, its nav bar label last, as the original lists them.
    let mut entries = entries.to_vec();
    entries.sort_by_key(|s| s.locations.iter().any(|l| l.ends_with("/ Nav Bar")));
    for source in entries {
        let cy = y + 16.0;
        let locked = row_locked(p, &source.key);
        if icon_button(ui, pos2(x + 36.0, cy), if locked { icon::LOCK } else { icon::LOCK_OPEN }, k::MUTED, ("row-lock", &source.key), if locked { "Translation locked" } else { "Translation unlocked" }).clicked() {
            toggle_row_lock(p, &source.key);
        }
        for (i, code) in ordered.iter().enumerate() {
            let cell = Rect::from_min_size(pos2(x + 60.0 + 270.0 * i as f32, cy - 16.0), vec2(250.0, 32.0));
            let id = Id::new(("translation", &source.key, code));
            let focused = ui.memory(|m| m.has_focus(id));
            k::field_frame(ui, cell, focused, false);
            let mut value = l10n::translation(p, source, code);
            if *code == primary && value.is_empty() { value = source.text.clone(); }
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cell).layout(egui::Layout::left_to_right(egui::Align::Center)));
            let response = child.add_sized(cell.size(), egui::TextEdit::singleline(&mut value).id(id).frame(false)
                .margin(egui::Margin { left: 10, right: 10, top: 0, bottom: 0 }).vertical_align(egui::Align::Center).font(k::regular(k::CONTROL)).text_color(k::TEXT));
            if response.changed() { l10n::set_translation(p, &source.key, code, value.clone()); }
        }
        y += 44.0;
    }
    y - 12.0
}

fn remove_dialog(p: &mut Project, ctx: &egui::Context, v: &mut View, code: &str) {
    let screen = ctx.content_rect();
    egui::Area::new(Id::new("languages-remove-dim")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        ui.allocate_rect(screen, Sense::click());
        ui.painter().rect_filled(screen, 0, Color32::from_black_alpha(115));
    });
    let rect = Rect::from_center_size(pos2(screen.center().x, 490.0), vec2(400.0, 130.0));
    egui::Area::new(Id::new("languages-remove")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.allocate_rect(rect, Sense::click());
        ui.painter().rect(rect, 12, k::PAGE, Stroke::new(1.0, k::EDGE), StrokeKind::Inside);
        k::text(ui, rect.left() + 24.0, rect.top() + 34.0, "Are you sure you want to remove this language?", k::semibold(14.0), Color32::WHITE);
        k::text(ui, rect.left() + 24.0, rect.top() + 55.0, "All existing translations will be deleted.", k::semibold(14.0), Color32::WHITE);
        let remove = Rect::from_min_size(pos2(rect.right() - 105.0, rect.bottom() - 46.0), vec2(81.0, 32.0));
        let cancel = Rect::from_min_size(pos2(remove.left() - 85.0, remove.top()), vec2(76.0, 32.0));
        if k::secondary(ui, cancel, "Cancel", "remove-cancel").clicked() { v.remove = None; }
        let response = ui.interact(remove, ui.id().with("remove-confirm"), Sense::click());
        ui.painter().rect_filled(remove, 6, if response.hovered() { Color32::from_rgb(0xD6, 0x55, 0x45) } else { Color32::from_rgb(0xC9, 0x4B, 0x3B) });
        ui.painter().text(remove.center(), Align2::CENTER_CENTER, "Remove", k::regular(k::CONTROL), Color32::WHITE);
        if response.clicked() { let _ = remove_language(p, code); v.remove = None; }
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { v.remove = None; }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> Project { crate::model::project_from_template("Blank", "mytesta") }

    #[test]
    fn languages_are_added_chosen_locked_and_removed_as_the_original() {
        let mut p = project();
        assert!(languages(&p).is_empty());
        assert_eq!(addable(&p, "").iter().take(3).map(|l| l.1.as_str()).collect::<Vec<_>>(), ["Afar", "Afrikaans", "Akan"]);
        assert_eq!(addable(&p, "fr").iter().map(|l| l.1.as_str()).collect::<Vec<_>>(), ["Afrikaans", "French"]);
        assert!(addable(&p, "zZZ").is_empty());
        add_language(&mut p, "fr");
        // Adding doesn't choose the primary language; choosing it sets the display language too.
        assert_eq!(primary(&p), None);
        assert!(!addable(&p, "fr").iter().any(|l| l.0 == "fr"));
        set_primary(&mut p, "fr");
        assert_eq!(setting::lang::PREVIEW.or(&p, ""), "fr");
        add_language(&mut p, "es");
        toggle_language_lock(&mut p, "es");
        toggle_section_lock(&mut p, "HomePage", "es");
        let key = l10n::key("Hello");
        l10n::set_translation(&mut p, &key, "es", "Hola".into());
        toggle_row_lock(&mut p, &key);
        let back = crate::model::project_from_json(&crate::model::project_to_json(&p)).unwrap();
        assert!(language_locked(&back, "es") && section_locked(&back, "HomePage", "es") && row_locked(&back, &key));
        assert_eq!(remove_language(&mut p, "fr"), Err("Cannot remove primary language."));
        remove_language(&mut p, "es").unwrap();
        assert_eq!(languages(&p), ["fr"]);
        for k in [setting::lang::TRANSLATIONS, setting::lang::FIXED, setting::lang::SECTION_LOCKED, setting::lang::LOCKED] { assert!(k.rows(&p).is_empty(), "{}", k.name()); }
    }

    #[test]
    fn locks_keep_texts_out_of_automatic_translation() {
        let mut p = project();
        for c in ["fr", "es", "de"] { add_language(&mut p, c); }
        set_primary(&mut p, "fr");
        let s = SourceText { key: l10n::key("Home"), text: "Home".into(), locations: vec!["HomePage / Text".into()] };
        assert!(translatable(&p, &s, "HomePage", "es") && !translatable(&p, &s, "HomePage", "fr"));
        toggle_language_lock(&mut p, "es");
        assert!(!translatable(&p, &s, "All pages", "es") && translatable(&p, &s, "All pages", "de"));
        toggle_section_lock(&mut p, "HomePage", "de");
        assert!(!translatable(&p, &s, "All pages", "de"));
        toggle_section_lock(&mut p, "HomePage", "de");
        toggle_row_lock(&mut p, &s.key);
        assert!(!translatable(&p, &s, "HomePage", "de"));
    }

    #[test]
    fn languages_change_the_exported_app() {
        let mut p = project();
        add_language(&mut p, "fr");
        add_language(&mut p, "es");
        set_primary(&mut p, "fr");
        setting::lang::PERSIST.set(&mut p, true);
        let source = l10n::sources(&p).into_iter().next().expect("the blank page has a text");
        l10n::set_translation(&mut p, &source.key, "es", "Título".into());
        let files = l10n::export_files(&p);
        let file = |name: &str| files.iter().find(|f| f.path == name).map(|f| f.text.clone()).unwrap_or_default();
        assert!(file("l10n.yaml").contains("template-arb-file: app_fr.arb"), "{}", file("l10n.yaml"));
        assert!(file("lib/l10n/app_es.arb").contains("\"Título\""), "{}", file("lib/l10n/app_es.arb"));
        let language = file("lib/core/internationalization.dart");
        assert!(language.contains("['fr', 'es']") && language.contains("storeLocale"), "{language}");
    }
}
