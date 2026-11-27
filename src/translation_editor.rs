//! Languages page reproduced from the official FlutterFlow localization demo.
use crate::{app::*, localization::{self as l10n, SourceText}, model::*, settings::{get, rows, set_rows}};
use egui::{RichText, Ui};

fn note(ui: &mut Ui, value: impl Into<String>) {
    ui.add(egui::Label::new(RichText::new(value.into()).size(12.0).color(MUTED)).wrap());
}
pub fn fixed(p: &Project, key: &str, locale: &str) -> bool {
    rows(p, "lang.fixed").iter().any(|r| r.len() >= 2 && r[0] == key && r[1].replace('-', "_") == locale.replace('-', "_"))
}
pub(crate) fn set_fixed(p: &mut Project, key: &str, locale: &str, on: bool) {
    let mut entries = rows(p, "lang.fixed");
    entries.retain(|r| !(r.len() >= 2 && r[0] == key && r[1].replace('-', "_") == locale.replace('-', "_")));
    if on { entries.push(vec![key.into(), locale.into()]); }
    set_rows(p, "lang.fixed", &entries);
}

/// Apply only intact results whose text and Fixed state have not changed in flight.
pub fn apply_results(p: &mut Project, data: &serde_json::Value) -> usize {
    let sources=l10n::sources(p);
    let codes=l10n::codes(p);
    let mut changed=0;
    for row in data.as_array().into_iter().flatten() {
        let locale=row["locale"].as_str().unwrap_or("");
        let key=row["key"].as_str().unwrap_or("");
        let value=row["text"].as_str().unwrap_or("");
        if !codes.iter().any(|code|code==locale) || locale==get(p,"lang.default","en") {continue;}
        if let Some(source)=sources.iter().find(|s|s.key==key) {
            if !fixed(p,key,locale) && l10n::translation(p,source,locale)==row["before"].as_str().unwrap_or("")
                && !value.trim().is_empty() && !l10n::variable_issues(&source.text,value).any() {
                l10n::set_translation(p,key,locale,value.into());changed+=1;
            }
        }
    }
    changed
}

fn language_name(code: &str) -> String {
    crate::languages::CATALOG.iter().find(|(c,_)| *c == code).map(|(_,name)| name.to_string()).unwrap_or_else(||code.into())
}

pub fn in_scope(source: &SourceText, scope: &str) -> bool {
    scope == "All pages" || source.locations.iter().any(|loc| loc.starts_with(&format!("{scope} /")))
}

fn card() -> egui::Frame {
    egui::Frame::new().fill(crate::settings_ui::CARD_FILL).stroke(egui::Stroke::new(1.0, crate::settings_ui::CARD_BORDER)).corner_radius(12).inner_margin(18)
}
fn primary_button(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(text).color(egui::Color32::WHITE).strong()).fill(ACCENT).min_size(egui::vec2(0.0, 34.0)))
}
fn open_picker(ui: &Ui, mode: &str) {
    ui.ctx().data_mut(|d| {
        d.insert_temp(egui::Id::new("language-picker-mode"),mode.to_string());
        d.insert_temp(egui::Id::new("language-picker-query"),String::new());
    });
}
/// A 300-wide picker button: optional search glyph, the text, a chevron.
fn picker_button(ui: &mut Ui, text: &str, search: bool, muted: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(300.0_f32.min(ui.available_width()), 32.0), egui::Sense::click());
    ui.painter().rect(rect, 8, if response.hovered() { PANEL2 } else { egui::Color32::TRANSPARENT }, egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), egui::StrokeKind::Inside);
    let lucide = |size| egui::FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    let mut x = rect.left() + 11.0;
    if search {
        ui.painter().text(egui::pos2(x + 6.0, rect.center().y), egui::Align2::CENTER_CENTER, '\u{e151}'.to_string(), lucide(13.0), MUTED);
        x += 22.0;
    }
    ui.painter().text(egui::pos2(x, rect.center().y), egui::Align2::LEFT_CENTER, text, egui::FontId::proportional(14.0), if muted { MUTED } else { TEXT });
    ui.painter().text(rect.right_center() - egui::vec2(16.0, 0.0), egui::Align2::CENTER_CENTER, LUCIDE_CHEVRON_DOWN.to_string(), lucide(12.0), MUTED);
    response
}
/// The languages whose padlock is closed (kept out of automatic translation).
fn locked(p: &Project, code: &str) -> bool { rows(p, "lang.locked").iter().any(|r| r.first().is_some_and(|c| c == code)) }
pub(crate) fn language_controls(p: &mut Project, ui: &mut Ui) {
    let selected = crate::settings::selected_languages(p);
    let primary = get(p,"lang.default","en");
    let display = get(p,"lang.preview",&primary);
    let primary_name=if selected.iter().any(|r|r.first()==Some(&primary)){language_name(&primary)}else{"Unset".into()};
    let display_name=if selected.iter().any(|r|r.first()==Some(&display)){language_name(&display)}else{"Unset".into()};
    let lucide = |size| egui::FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    let mut remove = None;
    let mut toggle_lock = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0,8.0);
        for (i,row) in selected.iter().enumerate() {
            let Some(code) = row.first() else { continue };
            let name = language_name(code);
            let name_galley = ui.painter().layout_no_wrap(name.clone(), egui::FontId::proportional(14.0), TEXT);
            let tag = if *code == primary { Some(ui.painter().layout_no_wrap("Primary".into(), egui::FontId::proportional(12.0), MUTED)) } else { None };
            let width = 12.0 + name_galley.size().x + tag.as_ref().map(|g| g.size().x + 8.0).unwrap_or(0.0) + 58.0;
            let (rect, chip) = ui.allocate_exact_size(egui::vec2(width, 32.0), egui::Sense::click());
            ui.painter().rect(rect, 8, egui::Color32::TRANSPARENT, egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), egui::StrokeKind::Inside);
            let mut x = rect.left() + 12.0;
            ui.painter().galley(egui::pos2(x, rect.center().y - name_galley.size().y / 2.0), name_galley.clone(), TEXT);
            x += name_galley.size().x + 8.0;
            if let Some(tag) = tag { let w = tag.size().x; ui.painter().galley(egui::pos2(x, rect.center().y - tag.size().y / 2.0), tag, MUTED); x += w + 8.0; }
            let lock_rect = egui::Rect::from_center_size(egui::pos2(x + 8.0, rect.center().y), egui::vec2(18.0, 20.0));
            let x_rect = egui::Rect::from_center_size(egui::pos2(x + 32.0, rect.center().y), egui::vec2(18.0, 20.0));
            ui.painter().text(lock_rect.center(), egui::Align2::CENTER_CENTER, if locked(p, code) { '\u{e10b}' } else { '\u{e10c}' }.to_string(), lucide(13.0), MUTED);
            ui.painter().text(x_rect.center(), egui::Align2::CENTER_CENTER, LUCIDE_X.to_string(), lucide(12.0), MUTED);
            let lock = ui.interact(lock_rect, ui.id().with(("language-lock", code)), egui::Sense::click()).on_hover_text("Keep this language out of automatic translation");
            let close = ui.interact(x_rect, ui.id().with(("language-remove", code)), egui::Sense::click()).on_hover_text("Remove language");
            if lock.clicked() { toggle_lock = Some(code.clone()); }
            else if close.clicked() { if selected.len() > 1 { remove = Some(i); } }
            else if chip.clicked() { open_picker(ui,&format!("replace:{i}")); }
        }
    });
    if let Some(code) = toggle_lock {
        let mut entries = rows(p, "lang.locked");
        if locked(p, &code) { entries.retain(|r| r.first() != Some(&code)); } else { entries.push(vec![code]); }
        set_rows(p, "lang.locked", &entries);
    }
    if let Some(index) = remove {
        let mut next = selected.clone();next.remove(index);
        let code = next[0][0].clone();
        if !next.iter().any(|r|r[0]==primary) {p.settings.insert("lang.default".into(),code.clone());}
        if !next.iter().any(|r|r[0]==display) {p.settings.insert("lang.preview".into(),code);}
        set_rows(p,"lang.list",&next);
    }
    ui.add_space(4.0);
    if picker_button(ui, "Add a language", true, true).clicked() {open_picker(ui,"add");}
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        for (label, name, mode, tip) in [
            ("Primary Language", primary_name, "primary", "Fallback language when the device language is not supported."),
            ("Display Language", display_name, "display", "Language displayed in the app builder canvas."),
        ] {
            ui.vertical(|ui| {
                ui.set_width(300.0);
                ui.spacing_mut().item_spacing.y = 4.0;
                crate::settings_ui::row(ui, 16.0, |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(RichText::new(label).size(13.0).color(MUTED));
                    crate::settings_ui::info(ui, tip);
                });
                if picker_button(ui, &name, false, name == "Unset").clicked() { open_picker(ui, mode); }
            });
        }
    });
}

/// "Title ⌄" section heading that folds its content (App languages, Translations).
fn fold_heading(ui: &mut Ui, id: &str, title: &str, right: impl FnOnce(&mut Ui)) -> bool {
    let key = ui.make_persistent_id(("languages-fold", id));
    let mut open = ui.data(|d| d.get_temp::<bool>(key).unwrap_or(true));
    crate::settings_ui::row(ui, 32.0, |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let title = ui.add(egui::Label::new(RichText::new(title).font(crate::settings_ui::bold(15.0)).color(TEXT)).sense(egui::Sense::click()));
        let (rect, chevron) = ui.allocate_exact_size(egui::vec2(12.0, 20.0), egui::Sense::click());
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }.to_string(),
            egui::FontId::new(12.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        if title.clicked() || chevron.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(key, open)); }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), right);
    });
    open
}

fn select_language(p: &mut Project, mode: &str, code: &str) {
    let mut selected = crate::settings::selected_languages(p);
    match mode {
        "primary" => {p.settings.insert("lang.default".into(),code.into());},
        "display" => {p.settings.insert("lang.preview".into(),code.into());},
        _ => {
            if let Some(index)=mode.strip_prefix("replace:").and_then(|s|s.parse::<usize>().ok()) {
                if index < selected.len() {
                    let old=selected[index][0].clone();
                    selected[index]=vec![code.into(),language_name(code)];
                    for key in ["lang.default","lang.preview"] {
                        if get(p,key,"")==old {p.settings.insert(key.into(),code.into());}
                    }
                }
            } else if !selected.iter().any(|r|r.first().is_some_and(|c|c==code)) {
                selected.push(vec![code.into(),language_name(code)]);
                if selected.len()==1 {p.settings.insert("lang.default".into(),code.into());p.settings.insert("lang.preview".into(),code.into());}
            }
            set_rows(p,"lang.list",&selected);
        }
    }
}
fn picker(p: &mut Project, ctx: &egui::Context) {
    let mode_id=egui::Id::new("language-picker-mode");
    let Some(mode)=ctx.data_mut(|d|d.get_temp::<String>(mode_id)) else {return};
    let mut close=false;
    egui::Modal::new(egui::Id::new("language-picker")).show(ctx,|ui| {
        ui.set_width(420.0);
        ui.horizontal(|ui| {ui.heading("Select Language"); if ui.button("×").clicked(){close=true;}});
        ui.add_space(10.0);
        let query_id=egui::Id::new("language-picker-query");
        let mut query=ctx.data_mut(|d|d.get_temp::<String>(query_id).unwrap_or_default());
        ui.add(egui::TextEdit::singleline(&mut query).hint_text("Search language...").desired_width(f32::INFINITY));
        ctx.data_mut(|d|d.insert_temp(query_id,query.clone()));
        ui.separator();
        let selected=crate::settings::selected_languages(p);
        let options=if mode=="primary" || mode=="display" {
            selected.iter().filter_map(|r|r.first()).map(|code|(code.clone(),language_name(code))).collect::<Vec<_>>()
        } else {
            crate::languages::CATALOG.iter().filter(|(c,_)|!selected.iter().any(|r|r.first().is_some_and(|code|code==c))).map(|(c,n)|(c.to_string(),n.to_string())).collect()
        };
        egui::ScrollArea::vertical().id_salt("select-language-list").max_height(360.0).show(ui,|ui| {
            ui.set_min_height(280.0);
            for (code,name) in options {
                if !format!("{code} {name}").to_lowercase().contains(&query.to_lowercase()) {continue;}
                if ui.add_sized([ui.available_width(),30.0],egui::Button::new(&name).frame(false)).clicked() {select_language(p,&mode,&code);close=true;}
            }
        });
        if ui.button("Cancel").clicked() {close=true;}
    });
    if close {ctx.data_mut(|d|d.remove::<String>(mode_id));}
}
fn request_translation(ui:&Ui,scope:&str) {ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("translate-scope"),scope.to_string()));}

/// Layout observed in the official FlutterFlow localization demo: one page,
/// language cards, then expandable page tables with one column per language.
pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let ctx=ui.ctx().clone();
    crate::settings_ui::page(ui, "flutterflow-languages", |ui| {
        crate::settings_ui::header(ui, "Languages", "");
        if fold_heading(ui, "app-languages", "App languages", |_| {}) {
            ui.add_space(2.0);
            language_controls(app.project.scope(),ui);
        }
        if crate::settings::selected_languages(&app.project).len()>1 {
            ui.add_space(12.0);
            let r = ui.available_rect_before_wrap();
            ui.painter().line_segment([egui::pos2(r.left() - 20.0, r.top()), egui::pos2(r.right() + 20.0, r.top())], egui::Stroke::new(1.0, crate::settings_ui::CARD_BORDER));
            ui.add_space(4.0);
            translations(app.project.scope(),ui);
        }
    });
    picker(app.project.scope(),&ctx);
    let id=egui::Id::new("translate-scope");
    if let Some(scope)=ctx.data_mut(|d|d.get_temp::<String>(id)) {
        let mut close=false;
        egui::Modal::new(egui::Id::new("google-translate")).show(&ctx,|ui| {
            ui.set_width(480.0);ui.heading(if scope=="All pages" {"Translate All"} else {"Translate"});
            crate::project_settings::translate_dialog(app.project.scope(),ui,&scope);
            if let Some(status)=ctx.data_mut(|d|d.get_temp::<String>(egui::Id::new("project-setup-message"))) {note(ui,status);}
            if ui.button("Close").clicked(){close=true;}
        });
        if close {ctx.data_mut(|d|d.remove::<String>(id));}
    }
}

fn translations(p:&mut Project,ui:&mut Ui) {
    let open = fold_heading(ui, "translations", "Translations", |ui| {
        if crate::settings_ui::primary(ui, Some('\u{e0fe}'), "Translate All").clicked(){request_translation(ui,"All pages");}
    });
    if !open { return; }
    ui.add_space(4.0);
    crate::settings_ui::row(ui, 20.0, |ui| {
        let mut persist=get(p,"lang.persist","false")=="true";
        if crate::settings_ui::switch_label(ui, &mut persist, "Persist Selection", true) { p.settings.insert("lang.persist".into(),persist.to_string()); }
        crate::settings_ui::info(ui, "Remember the user's language next time they open the app.");
    });
    ui.add_space(14.0);
    let sources=l10n::sources(p);
    message_group(p,ui,"iOS Permissions Messages","iOS Permission Messages",&sources);
    ui.add_space(10.0);
    message_group(p,ui,"Preset In-App Messages","Preset In-App Messages",&sources);
    let groups=p.pages.iter().map(|pg|(pg.name.clone(),pg.name.clone(),"Page"))
        .chain(p.components.iter().map(|c|(c.name.clone(),format!("Component {}",c.name),"Component"))).collect::<Vec<_>>();
    if !groups.is_empty() {
        ui.add_space(22.0);
        crate::settings_ui::caps(ui, "PAGES AND COMPONENTS");
    }
    for (name,scope,kind) in groups {
        ui.add_space(10.0);
        group(p,ui,&name,&scope,kind,&sources);
    }
}
fn group_header(p:&Project,ui:&mut Ui,name:&str,scope:&str,kind:&str)->bool {
    let id=ui.id().with(("translation-group",scope));
    let mut open=ui.ctx().data_mut(|d|d.get_temp::<bool>(id).unwrap_or_else(||get(p,"lang.review_open","")==scope));
    crate::settings_ui::row(ui, 20.0, |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if ui.add(egui::Label::new(RichText::new(name).font(crate::settings_ui::bold(14.0)).color(TEXT)).sense(egui::Sense::click())).clicked(){open=!open;}
        let (rect, chevron) = ui.allocate_exact_size(egui::vec2(12.0, 20.0), egui::Sense::click());
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }.to_string(),
            egui::FontId::new(12.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        if chevron.clicked(){open=!open;}
        if !kind.is_empty(){ ui.add_space(4.0); crate::settings_ui::badge(ui, kind); }
        if open {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui| {
                if primary_button(ui,if kind.is_empty(){"Translate Messages"}else{"Translate Page"}).clicked(){request_translation(ui,scope);}
            });
        }
    });
    ui.ctx().data_mut(|d|d.insert_temp(id,open));
    open
}
fn fixed_row(p:&mut Project,ui:&mut Ui,source:&SourceText,codes:&[String]) {
    let primary=get(p,"lang.default","en");
    let targets=codes.iter().filter(|c|**c!=primary).collect::<Vec<_>>();
    let mut on=targets.iter().any(|c|fixed(p,&source.key,c));
    if ui.checkbox(&mut on,"").on_hover_text("Fixed: protect this text from automatic translation").changed(){for code in targets {set_fixed(p,&source.key,code,on);}}
}
fn text_cell(p:&mut Project,ui:&mut Ui,source:&SourceText,code:&str,width:f32) {
    let primary=get(p,"lang.default","en");
    let mut value=l10n::translation(p,source,code);
    if code==primary && value.is_empty(){value=source.text.clone();}
    let response=ui.add_sized([width,32.0],egui::TextEdit::singleline(&mut value).id_salt((&source.key,code)).desired_width(width));
    if response.changed(){l10n::set_translation(p,&source.key,code,value.clone());}
    if !value.trim().is_empty() && l10n::variable_issues(&source.text,&value).any(){response.on_hover_text("Keep the source variables in this translation.");}
}
fn group(p:&mut Project,ui:&mut Ui,name:&str,scope:&str,kind:&str,sources:&[SourceText]) {
    card().inner_margin(egui::Margin { left: 24, right: 24, top: 15, bottom: 15 }).show(ui,|ui| {
        ui.set_width(ui.available_width());
        if !group_header(p,ui,name,scope,kind){return;}
        ui.add_space(8.0);ui.separator();ui.add_space(10.0);
        let codes=l10n::codes(p);
        let width=((ui.available_width()-70.0)/codes.len().max(1) as f32-16.0).clamp(180.0,280.0);
        egui::ScrollArea::horizontal().id_salt(("translation-columns",scope)).auto_shrink([false,true]).show(ui,|ui| {
            egui::Grid::new(("translation-table",scope)).spacing([16.0,18.0]).show(ui,|ui| {
                ui.label("Fixed").on_hover_text("Fixed texts are not overwritten by automatic translation.");
                for code in &codes {ui.add_sized([width,20.0],egui::Label::new(RichText::new(language_name(code)).strong()));}ui.end_row();
                for source in sources.iter().filter(|s|in_scope(s,scope)) {
                    ui.push_id(&source.key,|ui| {fixed_row(p,ui,source,&codes);});
                    for code in &codes {text_cell(p,ui,source,code,width);}ui.end_row();
                }
            });
        });
        if !sources.iter().any(|s|in_scope(s,scope)){note(ui,"No text to translate on this page.");}
    });
}
fn message_group(p:&mut Project,ui:&mut Ui,name:&str,scope:&str,sources:&[SourceText]) {
    card().inner_margin(egui::Margin { left: 24, right: 24, top: 15, bottom: 15 }).show(ui,|ui| {
        ui.set_width(ui.available_width());
        if !group_header(p,ui,name,scope,""){return;}
        ui.add_space(8.0);ui.separator();ui.add_space(10.0);
        let permission=scope=="iOS Permission Messages";
        note(ui,if permission {"Specify the messages that iOS users will see when they are prompted to grant permissions to your app."} else {"Translations for in-app messages configured for this project."});
        let codes=l10n::codes(p);
        let entries=sources.iter().filter(|s|in_scope(s,scope)).collect::<Vec<_>>();
        for source in &entries {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let name=source.locations.iter().find_map(|l|l.strip_prefix(&format!("{scope} / "))).unwrap_or("Message");
                ui.label(name);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui| {ui.label("Fixed");fixed_row(p,ui,source,&codes);});
            });
            for code in &codes {ui.label(language_name(code));text_cell(p,ui,source,code,ui.available_width());}
        }
        if entries.is_empty(){note(ui,if permission {"No iOS permission messages are required by this project."}else{"No preset in-app messages are configured for this project."});}
    });
}

/// Representative saved data for the layout review and regression checks.
pub fn review_project() -> Project {
    let mut p = Project::blank("Translation Review");
    p.pages[0].name = "WelcomePage".into();
    p.pages[0].app_bar = None;
    p.pages[0].root = Node::new(Kind::Column);
    p.app_state.push(Variable::new("name", VarType::String, "Camille"));
    for text in ["Welcome {{name}}", "Your booking {{bookingCode}}", "Continue", "Hello {{name}}"] {
        p.pages[0].root.children.push(Node::new(Kind::Text).with(|props| *props.text_mut() = text.into()));
    }
    set_rows(&mut p, "lang.list", &[vec!["en".into(), "English".into()], vec!["fr".into(), "French".into()], vec!["de".into(), "German".into()]]);
    p.settings.insert("lang.default".into(), "en".into());
    p.settings.insert("lang.edit_locale".into(), "fr".into());
    for (source, translated) in [("Welcome {{name}}", "Bienvenue"), ("Your booking {{bookingCode}}", "Votre réservation {{bookingCode}}"), ("Hello {{name}}", "Bonjour {{ name }}")] {
        l10n::set_translation(&mut p, &l10n::key(source), "fr", translated.into());
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::ui_test::{click, frame};

    #[test]
    fn late_provider_results_preserve_fixed_and_manual_texts_and_reject_lost_variables() {
        let mut p = review_project();
        let welcome = l10n::key("Welcome {{name}}");
        let next = l10n::key("Continue");
        let data=serde_json::json!([
            {"locale":"de","key":welcome,"before":"","text":"Willkommen {{name}}"},
            {"locale":"de","key":next,"before":"","text":"Weiter"}
        ]);
        set_fixed(&mut p,&next,"de",true);
        assert_eq!(apply_results(&mut p,&data),1);
        let source=l10n::sources(&p).into_iter().find(|s|s.key==welcome).unwrap();
        l10n::set_translation(&mut p,&welcome,"de","Meine Übersetzung {{name}}".into());
        set_fixed(&mut p,&next,"de",false);
        assert_eq!(apply_results(&mut p,&data),1);
        assert_eq!(l10n::translation(&p,&source,"de"),"Meine Übersetzung {{name}}");
        l10n::set_translation(&mut p,&welcome,"de",String::new());
        assert_eq!(apply_results(&mut p,&serde_json::json!([{"locale":"de","key":welcome,"before":"","text":"Willkommen"}])),0);
    }

    #[test]
    fn languages_page_uses_original_groups_and_preserves_saved_translations() {
        let ctx=egui::Context::default();
        let mut app=FlowApp::new_with_context(&ctx,Some("unused.png".into()),false);
        app.screenshot=None;app.project.open(review_project());app.editing=Editing::Page(app.project.pages[0].id);
        app.left=LeftTab::Settings;
        app.schema.settings_sel=crate::settings::SECTIONS.iter().position(|s|s.name=="Languages").unwrap();
        let saved=get(&app.project,"lang.translations","");
        let size=[1600.0,1500.0];
        click(&ctx,&mut app,size,"Persist Selection");
        assert_eq!(get(&app.project,"lang.persist","false"),"true");
        click(&ctx,&mut app,size,"Add a language");
        click(&ctx,&mut app,size,"Afrikaans");
        assert!(l10n::codes(&app.project).contains(&"af".to_string()));
        // The toolbar has the same page name: click the last matching label.
        let output=frame(&ctx,&mut app,size,vec![]);
        fn locate(s:&egui::Shape)->Option<egui::Pos2>{match s {egui::Shape::Text(t) if t.galley.job.text=="WelcomePage"=>Some(t.pos+t.galley.size()/2.0),egui::Shape::Vec(ss)=>ss.iter().rev().find_map(locate),_=>None}}
        let pos=output.shapes.iter().rev().find_map(|s|locate(&s.shape)).unwrap();
        for pressed in [true,false]{frame(&ctx,&mut app,size,vec![egui::Event::PointerMoved(pos),egui::Event::PointerButton{pos,button:egui::PointerButton::Primary,pressed,modifiers:egui::Modifiers::NONE}]);}
        let out=frame(&ctx,&mut app,size,vec![]);
        fn labels(s:&egui::Shape,v:&mut Vec<String>) {match s {egui::Shape::Text(t)=>v.push(t.galley.job.text.clone()),egui::Shape::Vec(ss)=>for s in ss {labels(s,v)},_=>{}}}
        let mut text=vec![];for s in out.shapes {labels(&s.shape,&mut text);}
        for expected in ["Primary Language","Display Language","App languages","Translations","PAGES AND COMPONENTS","Translate Page","Afrikaans","English","French","German"] {assert!(text.iter().any(|s|s==expected),"Missing {expected}");}
        for invented in ["Manage translations","Automatic Translation","Translation language","Runtime language","Variable issues","Export translations JSON"] {assert!(!text.iter().any(|s|s==invented),"Invented UI remains: {invented}");}
        assert_eq!(get(&app.project,"lang.translations",""),saved);
        select_language(app.project.setup(),"display","fr");
        assert_eq!(get(&app.project,"lang.preview",""),"fr");
        assert_eq!(get(&app.project,"lang.translations",""),saved);
        let roundtrip:Project=serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
        assert_eq!(get(&roundtrip,"lang.translations",""),saved);
    }
}
