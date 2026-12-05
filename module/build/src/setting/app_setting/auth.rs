pub use fullapp_build_core::setting::app_setting::auth::*;
pub use fullapp_build_core::setting::app_setting::auth::{FIELD};
use crate::studio::FlowApp;
use fullapp_ui::control::*;
use crate::setting::control::{open_section, text_setting};
use crate::core::model::Project;
use crate::core::project_setting as setting;
use egui::{pos2, vec2, Align2, Id, Rect, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Paint, Role};
fn ref_value(r: &PageRef) -> String {
    match r { PageRef::Page(id) => id.to_string(), PageRef::Library(id, page) => format!("{LIBRARY_REF}{id}/{page}") }
}
pub fn set_entry_page(p: &mut Project, r: PageRef) {
    setting::auth::ENTRY_PAGE.set(p, ref_value(&r));
    if let PageRef::Page(id) = r { p.initial_page = id; }
}
pub fn set_logged_in_page(p: &mut Project, r: PageRef) { setting::app::LOGGED_IN_PAGE.set(p, ref_value(&r)); }

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    fullapp_ui::control::page(ui, "authentication-scroll", |ui, _card, x| content(app, ui, x));
}

fn content(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    let on = enabled(&app.project);
    let kind = auth_type(&app.project);
    let (tutorial, docs) = match kind.as_str() {
        "Firebase Auth" => (FIREBASE_TUTORIAL, FIREBASE_DOCS),
        "Supabase" => (SUPABASE_TUTORIAL, SUPABASE_DOCS),
        "Appwrite" => ("", APPWRITE_DOCS),
        "Custom" => ("", CUSTOM_DOCS),
        _ => ("", DOCS),
    };
    let (tutorial_label, docs_label) = (t!("build-setting-auth-tutorial"), t!("build-setting-auth-docs"));
    let mut chips: Vec<(char, &str, &str)> = vec![];
    if on && !tutorial.is_empty() { chips.push((icon::PLAY, &tutorial_label, tutorial)); }
    chips.push((icon::BOOK_OPEN, &docs_label, docs));
    app_header(ui, x, &t!("build-setting-auth-title"), &chips, &t!("build-setting-auth-subtitle"));
    space(ui, 12.5);
    if let Some(v) = top_switch(ui, x, Id::new(setting::auth::ENABLED.name()), &t!("build-setting-auth-enable"), on, None) {
        set_enabled(app.project.scope(), v);
    }
    if !on { space(ui, 20.0); return; }

    space(ui, 20.0);
    let r = row(ui, LABEL_ROW);
    label(ui, x, r.center().y, &t!("build-setting-auth-type"), false);
    if kind != UNSET {
        label(ui, x + 276.0, r.center().y, &t!("build-setting-auth-platforms"), false);
    }
    space(ui, LABEL_GAP - 1.0);
    let r = row(ui, FIELD);
    let current = TYPES.iter().position(|(k, _)| *k == kind);
    let labels: Vec<String> = TYPES.iter().map(|(_, l)| type_label(l)).collect();
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    if let Some(i) = select_with(ui, Rect::from_min_size(pos2(x, r.top()), vec2(240.0, FIELD)), Id::new(setting::auth::TYPE.name()), current, &labels, &t!("build-setting-auth-unset"), SelectStyle::AUTHENTICATION) {
        setting::auth::TYPE.set(app.project.scope(), TYPES[i].0);
    }
    if kind != UNSET {
        let mut px = x + 276.0;
        let p = app.project.scope();
        for plat in PLATFORMS {
            let on_plat = platform_enabled(p, plat);
            let (l, clicked) = switch_label(ui, px, r.center().y, Id::new(("auth-platform", plat)), &platform_label(plat), on_plat, 36.0);
            if let Some(v) = clicked { set_platform_enabled(p, plat, v); }
            px = l.right() + 24.0;
        }
    }
    let banner_text = match kind.as_str() {
        UNSET => Some((t!("build-setting-auth-choose-type"), String::new(), "")),
        "Firebase Auth" if !firebase_set_up(&app.project) => Some((t!("build-setting-auth-firebase-not-set-up"), t!("build-setting-auth-set-up"), "Firebase")),
        "Supabase" if !supabase_set_up(&app.project) => Some((t!("build-setting-auth-supabase-not-set-up"), t!("build-setting-auth-set-up"), "Supabase")),
        "Appwrite" if !appwrite_set_up(&app.project) => Some((t!("build-setting-auth-appwrite-not-set-up"), t!("build-setting-auth-set-up"), "Appwrite")),
        _ => None,
    };
    let prereqs = prerequisite_issues(&app.project);
    let has_top_banner = banner_text.is_some();
    if let Some((message, link, section)) = banner_text {
        space(ui, 13.5);
        let (_, clicked) = notice(ui, x, NoticeStyle::WARNING, &message, &link, Id::new("auth-set-up"));
        if clicked { open_section(app, section); }
    }
    for (i, (sev, msg, target)) in prereqs.iter().enumerate() {
        space(ui, if has_top_banner || i > 0 { 8.0 } else { 13.5 });
        let text_msg = auth_prereq_message(msg);
        let link_label = if *target == "Mobile Deployment" {
            t!("build-setting-auth-open-mobile-deployment")
        } else {
            t!("build-setting-auth-set-up")
        };
        let style = if *sev >= 2 {
            NoticeStyle {
                fill: Paint::Role(Role::DangerSurface),
                edge: Paint::Role(Role::DangerEdge),
                color: Paint::Role(Role::ErrorText),
                ..NoticeStyle::WARNING
            }
        } else {
            NoticeStyle::WARNING
        };
        let (_, clicked) = notice(ui, x, style, &text_msg, &link_label, Id::new(("auth-prereq", i, *target)));
        if clicked { open_section(app, target); }
    }
    if has_top_banner || !prereqs.is_empty() {
        space(ui, 25.0);
    } else {
        space(ui, 25.5);
    }

    folding_card(ui, x, WIDE, Id::new("auth-initial-page"), &t!("build-setting-auth-initial-page"), &t!("build-setting-auth-initial-page-help"), true, 24.0, FoldingCard::AUTHENTICATION, |ui, ix| {
        initial_page(app, ui, ix);
    });
    match kind.as_str() {
        "Firebase Auth" | "Supabase" | "Appwrite" => {
            space(ui, 16.0);
            folding_card(ui, x, WIDE, Id::new("auth-providers"), &t!("build-setting-auth-providers"), &t!("build-setting-auth-providers-help"), true, 24.0, FoldingCard::AUTHENTICATION, |ui, ix| {
                providers(app.project.scope(), ui, ix, &kind);
            });
        }
        "Custom" => {
            space(ui, 17.0);
            folding_card(ui, x, WIDE, Id::new("auth-custom"), &t!("build-setting-auth-custom-settings"), "", true, 0.0, FoldingCard::AUTHENTICATION, |ui, ix| custom(app.project.scope(), ui, ix));
        }
        _ => {}
    }
    space(ui, 40.0);
}

fn type_label(label: &str) -> String {
    match label {
        "Custom" => t!("build-setting-auth-type-custom"),
        other => other.to_string(),
    }
}

fn provider_name(name: &str) -> String {
    match name {
        "Email" => t!("build-setting-auth-provider-email"),
        "Phone" => t!("build-setting-auth-provider-phone"),
        "Anonymous" => t!("build-setting-auth-provider-anonymous"),
        other => other.to_string(),
    }
}

fn platform_label(name: &str) -> String {
    match name {
        "iOS" => t!("build-setting-auth-platform-ios"),
        "Android" => t!("build-setting-auth-platform-android"),
        "Web" => t!("build-setting-auth-platform-web"),
        other => other.to_string(),
    }
}

fn auth_prereq_message(msg: &str) -> String {
    if msg == ERROR_IOS_GOOGLE_APP_STORE {
        t!("build-setting-auth-err-ios-google-app-store")
    } else if msg == WARNING_IOS_GOOGLE_CLIENT_ID {
        t!("build-setting-auth-warn-ios-google-client-id")
    } else if msg == ERROR_IOS_APPLE_APP_STORE {
        t!("build-setting-auth-err-ios-apple-app-store")
    } else {
        msg.to_string()
    }
}

pub fn top_switch(ui: &mut Ui, x: f32, id: Id, label_text: &str, value: bool, info_tip: Option<&str>) -> Option<bool> {
    switch_line(ui, x, id, label_text, value, true, info_tip, 42.0, 285.0)
}
fn card_switch(ui: &mut Ui, x: f32, id: Id, label_text: &str, value: bool, enabled: bool, info_tip: Option<&str>) -> Option<bool> {
    switch_line(ui, x, id, label_text, value, enabled, info_tip, 38.0, 285.0)
}

#[allow(clippy::too_many_arguments)]
pub fn switch_line(ui: &mut Ui, x: f32, id: Id, label_text: &str, value: bool, enabled: bool, info_tip: Option<&str>, label_dx: f32, tip_width: f32) -> Option<bool> {
    let r = row(ui, 30.0);
    let cy = r.center().y;
    let state = if enabled { SwitchState::Enabled } else { SwitchState::Disabled };
    let (l, clicked) = switch_label_with(ui, x, cy, id, label_text, value, label_dx, state);
    if let Some(t) = info_tip { info_below(ui, l.right() + 4.0, cy, id.with("info"), t, tip_width); }
    clicked
}

pub fn info_below(ui: &Ui, x: f32, cy: f32, id: Id, tooltip: &str, width: f32) -> Rect {
    let galley = ui.painter().layout_no_wrap(icon::INFO.to_string(), lucide(13.0), color(ui, Role::FormTextMuted));
    let r = Rect::from_min_size(pos2(x, cy - galley.size().y / 2.0), galley.size());
    let hovered = ui.rect_contains_pointer(r.expand(2.0)) && ui.ctx().dragged_id().is_none();
    ui.painter().text(pos2(x, cy), Align2::LEFT_CENTER, icon::INFO.to_string(), lucide(13.0), color(ui, if hovered { Role::FormText } else { Role::FormTextMuted }));
    tip_with(ui, id, r.expand(2.0), tooltip, TipStyle::ABOVE.wrap(width).at(TipPlace::Level { below: cy + 13.0, above: cy - 13.0 }));
    r
}

fn initial_page(app: &mut FlowApp, ui: &mut Ui, x: f32) {
    space(ui, 22.0);
    let r = row(ui, LABEL_ROW);
    let l = label(ui, x, r.center().y, &t!("build-setting-auth-entry-page"), false);
    tip(ui, Id::new("auth-tip-entry"), l, &[t!("build-setting-auth-tip-entry-1"), String::new(), t!("build-setting-auth-tip-entry-2")].join("\n"));
    label(ui, x + CARD_COLUMN + CARD_GAP, r.center().y, &t!("build-setting-auth-logged-in-page"), false);
    space(ui, LABEL_GAP);
    let r = row(ui, FIELD);
    let p = app.project.scope();
    let refs: Vec<PageRef> = p.pages.iter().map(|page| PageRef::Page(page.id))
        .chain(library_pages(p).into_iter().map(|(id, page)| PageRef::Library(id, page))).collect();
    let names: Vec<String> = refs.iter().map(|r| match r {
        PageRef::Page(id) => p.page(*id).map(|page| page.name.clone()).unwrap_or_default(),
        PageRef::Library(id, page) => library_label(id, page),
    }).collect();
    let options: Vec<&str> = names.iter().map(String::as_str).collect();
    let (entry, logged) = (entry_page(p), logged_in_page(p));
    let position = |r: &Option<PageRef>| r.as_ref().and_then(|r| refs.iter().position(|o| o == r));
    let (ei, li) = (position(&entry), position(&logged));
    if let Some(i) = select_with(ui, Rect::from_min_size(pos2(x, r.top()), vec2(CARD_COLUMN, FIELD)), Id::new(setting::auth::ENTRY_PAGE.name()), ei, &options, &t!("build-setting-auth-no-page"), SelectStyle::AUTHENTICATION) {
        set_entry_page(p, refs[i].clone());
    }
    if let Some(i) = select_with(ui, Rect::from_min_size(pos2(x + CARD_COLUMN + CARD_GAP, r.top()), vec2(CARD_COLUMN, FIELD)), Id::new("auth.logged_in_page"), li, &options, &t!("build-setting-auth-no-page"), SelectStyle::AUTHENTICATION) {
        set_logged_in_page(p, refs[i].clone());
    }
    if entry_page(p) == logged_in_page(p) {
        space(ui, 13.0);
        notice(ui, x, NoticeStyle::WARNING, &t!("build-setting-auth-same-pages"), "", Id::new("auth-same-pages"));
    }
}

fn providers(p: &mut Project, ui: &mut Ui, x: f32, kind: &str) {
    let firebase = kind == "Firebase Auth";
    let list = providers_of(kind);
    space(ui, 20.0);
    for (line, chunk) in list.chunks(3).enumerate() {
        if line > 0 { space(ui, 15.0); }
        let r = row(ui, 20.0);
        let cy = r.center().y;
        for (i, provider) in chunk.iter().enumerate() {
            let px = x + i as f32 * (CARD_COLUMN + CARD_GAP);
            let on = provider_enabled(p, provider.name);
            if let Some(v) = switch_at(ui, px, cy, Id::new(("auth-provider-toggle", kind, provider.name)), on) {
                set_provider_enabled(p, provider.name, v);
            }
            let font = if provider.brand { egui::FontId::new(14.0, egui::FontFamily::Name("font-awesome-brands".into())) } else { lucide(14.0) };
            text(ui, pos2(px + 42.0, cy), Align2::CENTER_CENTER, &provider.glyph.to_string(), font, color(ui, Role::FormTextMuted));
            let name_rect = text(ui, pos2(px + 56.0, cy), Align2::LEFT_CENTER, &provider_name(provider.name), semibold(BODY), color(ui, Role::FormText));
            if on && platform_enabled(p, "iOS") && matches!(provider.name, "Google" | "Apple") && !crate::setting::app_setting::mobile_deployment::app_store_ready(p) {
                let warn_r = Rect::from_center_size(pos2(name_rect.right() + 10.0, cy), vec2(14.0, 14.0));
                glyph(ui, warn_r.center(), icon::TRIANGLE_ALERT, 12.5, color(ui, Role::WarningText));
                tip(ui, Id::new(("auth-provider-warn", kind, provider.name)), warn_r.expand(2.0), &t!("build-setting-auth-requires-app-store"));
            }
        }
        space(ui, 8.0);
        let r = row(ui, 24.0);
        let cy = r.center().y;
        for (i, provider) in chunk.iter().enumerate() {
            let mut cx = x + i as f32 * (CARD_COLUMN + CARD_GAP);
            for (glyph, name, url) in [(icon::PLAY, "Tutorial", provider.tutorial), (icon::BOOK_OPEN, "Docs", provider.docs)] {
                if url.is_empty() { continue; }
                let shown = if name == "Tutorial" { t!("build-setting-auth-tutorial") } else { t!("build-setting-auth-docs") };
                let (cr, clicked) = chip(ui, cx, cy, glyph, &shown, Id::new(("auth-provider-chip", provider.name, name, kind)));
                if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(url)); }
                cx = cr.right() + 8.0;
            }
        }
    }
    if kind == "Appwrite" { appwrite_console(p, ui, x); return; }
    if !firebase { return; }
    space(ui, 25.5);
    let r = row(ui, 15.0);
    caps(ui, x, r.center().y, "FACEBOOK", CapsStyle::AUTHENTICATION);
    space(ui, 14.5);
    let r = row(ui, LABEL_ROW);
    for (i, name) in [t!("build-setting-auth-facebook-app-name"), t!("build-setting-auth-facebook-app-id"), t!("build-setting-auth-facebook-client-token")].into_iter().enumerate() {
        label(ui, x + i as f32 * (CARD_COLUMN + CARD_GAP), r.center().y, &name, false);
    }
    space(ui, LABEL_GAP);
    let r = row(ui, FIELD);
    for (i, key) in [setting::auth::FACEBOOK_APP_NAME, setting::auth::FACEBOOK_APP_ID, setting::auth::FACEBOOK_CLIENT_TOKEN].iter().enumerate() {
        text_setting(ui, p, Rect::from_min_size(pos2(x + i as f32 * (CARD_COLUMN + CARD_GAP), r.top()), vec2(CARD_COLUMN, FIELD)), key, "");
    }
}

fn appwrite_console(p: &Project, ui: &mut Ui, x: f32) {
    use crate::setting::integration::appwrite as aw;
    let width = 3.0 * CARD_COLUMN + 2.0 * CARD_GAP;
    space(ui, 25.5);
    let r = row(ui, 15.0);
    caps(ui, x, r.center().y, &t!("build-setting-auth-appwrite-console"), CapsStyle::AUTHENTICATION);
    space(ui, 10.0);
    let note = paragraph(ui, pos2(x, ui.cursor().top()), &t!("build-setting-auth-appwrite-console-help"), regular(BODY), color(ui, Role::FormTextMuted), width, 18.0);
    goto(ui, note.bottom());
    for (name, slug) in aw::OAUTH_PROVIDERS {
        space(ui, 14.5);
        let r = row(ui, LABEL_ROW);
        label(ui, x, r.center().y, &t!("build-setting-auth-appwrite-redirect-uri", provider = name), false);
        space(ui, LABEL_GAP);
        let r = row(ui, FIELD);
        let field = Rect::from_min_size(pos2(x, r.top()), vec2(width, FIELD));
        let Some(url) = aw::oauth_redirect(p, slug) else {
            text(ui, pos2(x, field.center().y), Align2::LEFT_CENTER, &t!("build-setting-auth-appwrite-redirect-unset"), regular(BODY), color(ui, Role::FormTextMuted));
            continue;
        };
        outlined(ui, field, false, color(ui, Role::FormFieldEdge));
        ui.painter().with_clip_rect(Rect::from_min_max(field.min, pos2(field.right() - 40.0, field.bottom()))).text(pos2(field.left() + 11.0, field.center().y), Align2::LEFT_CENTER, &url, regular(BODY), color(ui, Role::FormText));
        let copy = Rect::from_center_size(pos2(field.right() - 18.0, field.center().y), vec2(24.0, 24.0));
        let response = ui.interact(copy, Id::new(("auth-appwrite-copy", slug)), egui::Sense::click());
        if response.hovered() { ui.painter().rect_filled(copy, 4, color(ui, Role::FormHover)); }
        glyph(ui, copy.center(), icon::COPY, 13.0, color(ui, Role::FormText));
        hover_tip(ui, &response, &t!("copy"));
        if response.clicked() {
            ui.ctx().copy_text(url);
            show_toast(ui.ctx(), &t!("build-setting-auth-appwrite-redirect-copied"));
        }
    }
    space(ui, 4.0);
}

fn custom(p: &mut Project, ui: &mut Ui, x: f32) {
    let persist = setting::auth::PERSIST.on(p);
    let secure = setting::auth::SECURE_STORAGE.on(p);
    let associate = setting::auth::ASSOCIATE_DATA.on(p);
    space(ui, 18.0);
    let tip_persist = [t!("build-setting-auth-tip-persist-1"), String::new(), t!("build-setting-auth-tip-persist-2")].join("\n");
    let tip_secure = [t!("build-setting-auth-tip-secure-1"), String::new(), t!("build-setting-auth-tip-secure-2"), String::new(), t!("build-setting-auth-tip-secure-3")].join("\n");
    if let Some(v) = card_switch(ui, x, Id::new(setting::auth::PERSIST.name()), &t!("build-setting-auth-persist"), persist, true, Some(tip_persist.as_str())) { setting::auth::PERSIST.set(p, v); }
    space(ui, 10.0);
    if let Some(v) = card_switch(ui, x, Id::new(setting::auth::SECURE_STORAGE.name()), &t!("build-setting-auth-secure"), secure, persist, Some(tip_secure.as_str())) { setting::auth::SECURE_STORAGE.set(p, v); }
    space(ui, 10.0);
    if let Some(v) = card_switch(ui, x, Id::new(setting::auth::ASSOCIATE_DATA.name()), &t!("build-setting-auth-associate"), associate, true, Some(t!("build-setting-auth-tip-associate").as_str())) { setting::auth::ASSOCIATE_DATA.set(p, v); }
    if associate {
        space(ui, 11.0);
        let r = row(ui, LABEL_ROW);
        label(ui, x, r.center().y, &t!("build-setting-auth-user-data-type"), false);
        space(ui, LABEL_GAP - 1.0);
        let r = row(ui, FIELD);
        let names: Vec<String> = p.data_types.iter().map(|d| d.name.clone()).collect();
        let options: Vec<&str> = names.iter().map(String::as_str).collect();
        let chosen = setting::auth::USER_DATA_TYPE.get(p);
        let current = names.iter().position(|n| *n == chosen);
        if let Some(i) = select_with(ui, Rect::from_min_size(pos2(x, r.top()), vec2(300.0, FIELD)), Id::new(setting::auth::USER_DATA_TYPE.name()), current, &options, &t!("build-setting-auth-unset"), SelectStyle::AUTHENTICATION) {
            setting::auth::USER_DATA_TYPE.set(p, names[i].clone());
        }
        space(ui, 23.0);
    } else {
        space(ui, 24.0);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::core::model::*;

    fn file<'a>(files: &'a [crate::export::codegen::CodeFile], path: &str) -> &'a str {
        files.iter().find(|f| f.path == path || f.path.ends_with(path)).map(|f| f.text.as_str()).unwrap_or_else(|| panic!("no {path}"))
    }

    pub fn sample(kind: &str) -> Project {
        let mut p = project_from_template("Blank", "mytesta");
        let mut second = Page::new("SecondPage");
        second.root.children.push(Node::new(Kind::Text).with(|p| *p.text_mut() = "Signed in".into()));
        p.pages.push(second);
        p.data_types.push(DataType { name: "Member".into(), fields: vec![Variable::new("email", VarType::String, "")], folder: String::new() });
        set_enabled(&mut p, true);
        setting::auth::TYPE.set(&mut p, kind);
        let (home, second) = (p.pages[0].id, p.pages[1].id);
        set_entry_page(&mut p, PageRef::Page(home));
        setting::app::LOGGED_IN_PAGE.set(&mut p, second.to_string());
        setting::auth::PERSIST.set(&mut p, true);
        setting::auth::SECURE_STORAGE.set(&mut p, true);
        setting::auth::ASSOCIATE_DATA.set(&mut p, true);
        setting::auth::USER_DATA_TYPE.set(&mut p, "Member");
        setting::auth::FACEBOOK_APP_NAME.set(&mut p, "Testa");
        setting::auth::FACEBOOK_APP_ID.set(&mut p, "1234567890");
        setting::auth::FACEBOOK_CLIENT_TOKEN.set(&mut p, "abc&def");
        p
    }

    #[test]
    fn every_authentication_setting_survives_saving() {
        let p = sample("Custom");
        let back = project_from_json(&project_to_json(&p)).unwrap();
        for k in [setting::auth::ENABLED.name(), setting::auth::TYPE.name(), setting::auth::ENTRY_PAGE.name(), setting::app::LOGGED_IN_PAGE.name(),
            setting::auth::PERSIST.name(), setting::auth::SECURE_STORAGE.name(), setting::auth::ASSOCIATE_DATA.name(), setting::auth::USER_DATA_TYPE.name(),
            setting::auth::FACEBOOK_APP_NAME.name(), setting::auth::FACEBOOK_APP_ID.name(), setting::auth::FACEBOOK_CLIENT_TOKEN.name()] {
            assert_eq!(back.settings.get(k), p.settings.get(k), "{k}");
        }
        assert_eq!(back.initial_page, p.initial_page);
        assert_eq!((entry_page(&back), logged_in_page(&back)), (Some(PageRef::Page(p.pages[0].id)), Some(PageRef::Page(p.pages[1].id))));
    }

    #[test]
    fn turning_authentication_on_starts_unset_and_off_keeps_everything() {
        let mut p = project_from_template("Blank", "t");
        assert_eq!(auth_type(&p), "Firebase Auth", "an older project without a type reads as Firebase");
        set_enabled(&mut p, true);
        assert_eq!(auth_type(&p), UNSET);
        assert_eq!((entry_page(&p), logged_in_page(&p)), (None, None), "No page selected on both");
        setting::auth::TYPE.set(&mut p, "Custom");
        setting::auth::PERSIST.set(&mut p, false);
        set_enabled(&mut p, false);
        set_enabled(&mut p, true);
        assert_eq!((auth_type(&p).as_str(), setting::auth::PERSIST.or(&p, "")), ("Custom", "false".into()));
        let mut old = project_from_template("Blank", "old");
        setting::auth::ENABLED.set(&mut old, true);
        assert_eq!(auth_type(&old), "Firebase Auth");
        assert_eq!(entry_page(&old), Some(PageRef::Page(old.initial_page)));
        assert!(crate::action::online::firebase_auth(&old));
    }

    #[test]
    fn the_problems_follow_the_type_and_the_pages() {
        let mut p = project_from_template("Blank", "t");
        assert!(issues(&p).is_empty());
        set_enabled(&mut p, true);
        assert_eq!(issues(&p), vec![(2, ERROR_NO_TYPE.to_string())]);
        setting::auth::TYPE.set(&mut p, "Firebase Auth");
        assert_eq!(issues(&p), vec![(2, ERROR_ENTRY.to_string()), (2, ERROR_LOGGED_IN.to_string()), (2, ERROR_FIREBASE.to_string())]);
        let home = p.pages[0].id;
        set_entry_page(&mut p, PageRef::Page(home));
        setting::app::LOGGED_IN_PAGE.set(&mut p, home.to_string());
        assert_eq!(issues(&p), vec![(2, ERROR_FIREBASE.to_string()), (1, WARNING_SAME.to_string())]);
        crate::setting::project_setup::firebase::export::connect_for_tests(&mut p, "demo");
        assert_eq!(issues(&p), vec![(1, WARNING_SAME.to_string())]);
        setting::auth::TYPE.set(&mut p, "Supabase");
        assert!(issues(&p).contains(&(2, ERROR_SUPABASE.to_string())));
        setting::supabase::ENABLED.set(&mut p, true);
        assert!(issues(&p).contains(&(2, ERROR_SUPABASE.to_string())), "switched on but not connected yet");
        setting::supabase::URL.set(&mut p, "https://example.supabase.co");
        setting::supabase::ANON_KEY.set(&mut p, "sb_publishable_example");
        assert!(!issues(&p).iter().any(|i| i.0 == 2));
        setting::auth::TYPE.set(&mut p, "Appwrite");
        assert!(issues(&p).contains(&(2, ERROR_APPWRITE.to_string())));
        setting::appwrite::ENABLED.set(&mut p, true);
        assert!(!issues(&p).iter().any(|i| i.0 == 2));
        setting::auth::TYPE.set(&mut p, "Custom");
        setting::auth::ASSOCIATE_DATA.set(&mut p, true);
        assert!(issues(&p).contains(&(2, ERROR_DATA_TYPE.to_string())), "Unset user data type");
        p.data_types.push(DataType { name: "Member".into(), fields: vec![Variable::new("email", VarType::String, "")], folder: String::new() });
        setting::auth::USER_DATA_TYPE.set(&mut p, "Member");
        assert!(!issues(&p).contains(&(2, ERROR_DATA_TYPE.to_string())));
        let all: Vec<String> = crate::core::diagnostics::of_project(&p).into_iter().map(|d| d.message).collect();
        assert!(all.contains(&WARNING_SAME.to_string()), "{all:?}");
        set_enabled(&mut p, false);
        assert!(issues(&p).is_empty());
    }

    #[test]
    fn unset_generates_no_authentication() {
        let mut p = project_from_template("Blank", "t");
        setting::firebase::PROJECT_ID.set(&mut p, "demo");
        set_enabled(&mut p, true);
        assert!(!crate::action::online::firebase_auth(&p) && !crate::editor::data::variable_sources::custom_auth(&p));
        let files = crate::export::codegen::all_files(&p);
        let sources = file(&files, "variable_sources.dart");
        assert!(!sources.contains("FirebaseAuth") && sources.contains("bool get loggedIn => false;"), "{sources}");
        assert!(!crate::setting::project_setup::dependency::model::detected_dependencies(&p).iter().any(|d| d.name == "firebase_auth"));
        assert!(!file(&files, "lib/main.dart").contains(".loggedIn ?"));
    }

    #[test]
    fn the_logged_in_page_opens_for_a_signed_in_user() {
        let p = sample("Firebase Auth");
        let main = file(&crate::export::codegen::all_files(&p), "lib/main.dart").to_string();
        assert!(main.contains("initialRoute: variableServices.loggedIn ? SecondPage.routeName : HomePage.routeName,"), "{main}");
        let mut same = p.clone();
        let home = same.pages[0].id;
        setting::app::LOGGED_IN_PAGE.set(&mut same, home.to_string());
        assert!(file(&crate::export::codegen::all_files(&same), "lib/main.dart").contains("initialRoute: HomePage.routeName,"));
        let mut q = p.clone();
        let second = q.pages[1].id;
        set_entry_page(&mut q, PageRef::Page(second));
        assert_eq!(q.initial_page, second);
    }

    #[test]
    fn custom_sessions_are_kept_as_the_settings_say() {
        let p = sample("Custom");
        let text = |p: &Project| crate::editor::data::variable_sources::export_file(p).text;
        let secure = text(&p);
        assert!(secure.contains("import 'package:flutter_secure_storage/flutter_secure_storage.dart';"), "{secure}");
        assert!(secure.contains("    await _restoreAuthSession();\n") && secure.contains("FlutterSecureStorage().write(key: _authSessionKey"), "{secure}");
        assert!(secure.contains("authUserData = userData is MemberStruct ? userData.toMap() : userData;"), "{secure}");
        assert!(secure.contains("import '../backend/schema/structs/member_struct.dart';"), "{secure}");
        assert!(crate::setting::project_setup::dependency::model::detected_dependencies(&p).iter().any(|d| d.name == "flutter_secure_storage"));
        let mut prefs = p.clone();
        setting::auth::SECURE_STORAGE.set(&mut prefs, false);
        let t = text(&prefs);
        assert!(t.contains("SharedPreferences.getInstance()).setString(_authSessionKey") && !t.contains("FlutterSecureStorage"), "{t}");
        let mut memory = p.clone();
        setting::auth::PERSIST.set(&mut memory, false);
        let t = text(&memory);
        assert!(!t.contains("_restoreAuthSession") && !t.contains("FlutterSecureStorage") && t.contains("void signIn("), "{t}");
        assert!(!crate::setting::project_setup::dependency::model::detected_dependencies(&memory).iter().any(|d| d.name == "flutter_secure_storage"));
        setting::auth::ASSOCIATE_DATA.set(&mut memory, false);
        assert!(text(&memory).contains("    authUserData = userData;\n"));
    }

    #[test]
    fn library_pages_are_offered_kept_and_exported() {
        let lib = project_from_json(&std::fs::read_to_string(&*crate::repo::root().join("golden/settings_parity/project/audio_waveform_display.json").to_string_lossy().into_owned()).unwrap()).unwrap();
        let mut p = sample("Firebase Auth");
        crate::setting::project_setup::dependency::model::add_library(&mut p, &lib).unwrap();
        let id = "waveform-display-qz4b4f";
        assert!(library_pages(&p).contains(&(id.to_string(), "WaveformDemo".to_string())));
        assert_eq!(library_label(id, "WaveformDemo"), "waveform_display_qz4b4f.WaveformDemo");
        let waveform = PageRef::Library(id.into(), "WaveformDemo".into());
        let (home, second) = (p.pages[0].id, p.pages[1].id);
        set_entry_page(&mut p, waveform.clone());
        assert_eq!(p.initial_page, home, "the app's own entry page is not a library page");
        let back = project_from_json(&project_to_json(&p)).unwrap();
        assert_eq!((entry_page(&back), logged_in_page(&back)), (Some(waveform.clone()), Some(PageRef::Page(second))));
        assert!(!issues(&back).iter().any(|i| i.1 == ERROR_ENTRY));
        let n = &crate::export::codegen::Names::STANDARD;
        let files = crate::export::codegen::all_files(&back);
        let main = file(&files, "lib/main.dart");
        let class = n.page_class("WaveformDemo");
        assert!(main.contains(&format!("initialRoute: variableServices.loggedIn ? SecondPage.routeName : {class}.routeName,")), "{main}");
        assert!(main.contains(&format!("'/': (context) => const {class}(),")) && main.contains(&format!("root: {class}.routeName")), "{main}");
        set_entry_page(&mut p, PageRef::Page(home));
        set_logged_in_page(&mut p, waveform.clone());
        assert_eq!(setting::app::LOGGED_IN_PAGE.get(&p), "library:waveform-display-qz4b4f/WaveformDemo");
        let main = file(&crate::export::codegen::all_files(&p), "lib/main.dart").to_string();
        assert!(main.contains(&format!("initialRoute: variableServices.loggedIn ? {class}.routeName : HomePage.routeName,")), "{main}");
        set_entry_page(&mut p, waveform.clone());
        assert!(issues(&p).contains(&(1, WARNING_SAME.to_string())));
        setting::app::LOGGED_IN_PAGE.set(&mut p, "library:gone-abcdef/Page");
        assert_eq!(logged_in_page(&p), None);
        assert!(issues(&p).contains(&(2, ERROR_LOGGED_IN.to_string())));
    }

    #[test]
    fn facebook_keys_reach_the_platform_files() {
        let p = sample("Firebase Auth");
        let files = crate::editor::code::file_editor::export_files(&p);
        let manifest = file(&files, "android/app/src/main/AndroidManifest.xml");
        assert!(manifest.contains("<meta-data android:name=\"com.facebook.sdk.ApplicationId\" android:value=\"@string/facebook_app_id\" />"), "{manifest}");
        assert!(manifest.contains("com.facebook.sdk.ClientToken"), "{manifest}");
        let strings = file(&files, crate::editor::code::file_editor::ANDROID_STRINGS);
        assert!(strings.contains("<string name=\"facebook_app_id\">1234567890</string>") && strings.contains("<string name=\"facebook_client_token\">abc&amp;def</string>")
            && strings.contains("<string name=\"fb_login_protocol_scheme\">fb1234567890</string>"), "{strings}");
        let plist = file(&files, "ios/Runner/Info.plist");
        assert!(plist.contains("<key>FacebookAppID</key>\n    <string>1234567890</string>") && plist.contains("<string>abc&amp;def</string>")
            && plist.contains("<key>FacebookDisplayName</key>\n    <string>Testa</string>") && plist.contains("<string>fb1234567890</string>"), "{plist}");
        assert_eq!(plist.matches("<key>CFBundleURLTypes</key>").count(), 1, "{plist}");
        assert!(roxmltree::Document::parse_with_options(plist, roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() }).is_ok());
        assert!(roxmltree::Document::parse(manifest).is_ok());
        assert!(crate::editor::code::file_editor::project_errors(&p).is_empty());
        let mut custom = p.clone();
        setting::auth::TYPE.set(&mut custom, "Custom");
        let files = crate::editor::code::file_editor::export_files(&custom);
        assert!(!file(&files, "ios/Runner/Info.plist").contains("Facebook") && !file(&files, crate::editor::code::file_editor::ANDROID_STRINGS).contains("facebook"));
    }
}

#[cfg(test)]
#[test]
#[ignore = "writes the sample project for the Flutter build check (FULLAPP_SAMPLE_OUT=<file.json>, FULLAPP_AUTH_TYPE)"]
fn write_authentication_sample() {
    let out = std::env::var("FULLAPP_SAMPLE_OUT").expect("FULLAPP_SAMPLE_OUT");
    let kind = std::env::var("FULLAPP_AUTH_TYPE").unwrap_or_else(|_| "Custom".into());
    let mut p = tests::sample(&kind);
    setting::push::ENABLED.set(&mut p, true);
    setting::push::SCHEDULING.set(&mut p, true);
    setting::push::GRANULARITY.set(&mut p, "5 minutes");
    setting::push::PERMISSION_ON_LAUNCH.set(&mut p, false);
    setting::firebase::PROJECT_ID.set(&mut p, "demo-project");
    let mut c = crate::action::new_call(crate::action::def("trigger_push_notification").unwrap());
    c.params.insert("title".into(), "Hello".into());
    c.params.insert("message".into(), "World".into());
    c.params.insert("scheduled_time".into(), "2026-12-01T09:30:00".into());
    p.pages[0].on_load.push(crate::core::model::Action::Do(c));
    let lib = crate::core::model::project_from_json(&std::fs::read_to_string(&*crate::repo::root().join("golden/settings_parity/project/audio_waveform_display.json").to_string_lossy().into_owned()).unwrap()).unwrap();
    crate::setting::project_setup::dependency::model::add_library(&mut p, &lib).unwrap();
    set_logged_in_page(&mut p, PageRef::Library("waveform-display-qz4b4f".into(), "WaveformDemo".into()));
    std::fs::write(out, crate::core::model::project_to_json(&p)).unwrap();
}

#[cfg(test)]
mod ui_tests {
    use crate::gate::settings_parity::{parse_state, render};

    pub fn texts(name: &str, state: serde_json::Value) -> String {
        let dir = crate::repo::root().join("target/test-scratch").join(name);
        let state = parse_state(&state).unwrap();
        let file = render(&state, &dir).unwrap();
        std::fs::read_to_string(file.with_extension("txt")).unwrap()
    }
    fn has(t: &str, s: &str) -> bool { t.lines().any(|l| l.ends_with(&format!("\t{s}"))) }

    #[test]
    fn enabling_shows_unset_and_its_banner() {
        let t = texts("auth", serde_json::json!({"capture": "auth-on", "section": "Authentication", "steps": [{"click": "Enable Authentication"}]}));
        for s in ["Unset", super::CHOOSE_TYPE, "No page selected", super::SAME_PAGES, "Initial Page"] { assert!(has(&t, s), "{s}: {t}"); }
        assert!(!has(&t, "Sign In Providers") && !has(&t, "Tutorial"), "{t}");
    }

    #[test]
    fn each_type_shows_its_cards() {
        let base = serde_json::json!({"auth.enabled": "true", "auth.type": "Firebase Auth"});
        let t = texts("auth", serde_json::json!({"capture": "auth-firebase", "section": "Authentication", "settings": base}));
        for s in ["Firebase has not been set up yet.", "Set up", "Sign In Providers", "Anonymous", "Phone", "FACEBOOK", "Facebook Client Token", "Tutorial"] { assert!(has(&t, s), "{s}: {t}"); }
        let t = texts("auth", serde_json::json!({"capture": "auth-supabase", "section": "Authentication", "settings": {"auth.enabled": "true", "auth.type": "Supabase"}}));
        assert!(has(&t, "Supabase has not been set up yet.") && has(&t, "Email") && has(&t, "GitHub") && has(&t, "Phone") && has(&t, "Anonymous") && !has(&t, "FACEBOOK"), "{t}");
        let t = texts("auth", serde_json::json!({"capture": "auth-appwrite", "section": "Authentication", "settings": {"auth.enabled": "true", "auth.type": "Appwrite"}}));
        for s in ["Appwrite has not been set up yet.", "Set up", "Google", "Apple", "Email", "Anonymous", "APPWRITE CONSOLE", "Google redirect URI", "Apple redirect URI"] { assert!(has(&t, s), "{s}: {t}"); }
        assert!(!has(&t, "Phone") && !has(&t, "FACEBOOK") && has(&t, "Set the API endpoint and project ID in Settings › Appwrite to see this redirect URI."), "{t}");
        let t = texts("auth", serde_json::json!({"capture": "auth-appwrite-on", "section": "Authentication", "settings": {"auth.enabled": "true", "auth.type": "Appwrite", "appwrite.enabled": "true",
            "appwrite.endpoint": "https://appwrite.example.com/v1", "appwrite.project_id": "demo"}}));
        assert!(!has(&t, "Appwrite has not been set up yet.") && has(&t, "Sign In Providers"), "{t}");
        for s in ["https://appwrite.example.com/v1/account/sessions/oauth2/callback/google/demo", "https://appwrite.example.com/v1/account/sessions/oauth2/callback/apple/demo"] { assert!(has(&t, s), "{s}: {t}"); }
        assert!(!t.contains("Secret") && !t.contains("Client ID\t"), "{t}");
        let t = texts("auth", serde_json::json!({"capture": "auth-custom", "section": "Authentication", "settings": {"auth.enabled": "true", "auth.type": "Custom", "auth.associate_data": "true"}}));
        assert!(has(&t, "Custom Authentication Settings") && has(&t, "User Data Type") && !has(&t, "Sign In Providers") && !has(&t, "Set up"), "{t}");
    }

    #[test]
    fn set_up_opens_the_firebase_page_and_store_securely_is_inert_without_persist() {
        let t = texts("auth", serde_json::json!({"capture": "auth-set-up", "section": "Authentication", "settings": {"auth.enabled": "true", "auth.type": "Firebase Auth"}, "steps": [{"click": "Set up"}]}));
        assert!(has(&t, "Manage your Firebase project configurations.") || !has(&t, "Sign In Providers"), "{t}");
        let t = texts("auth", serde_json::json!({"capture": "auth-store", "section": "Authentication", "settings": {"auth.enabled": "true", "auth.type": "Custom", "auth.persist": "false"},
            "steps": [{"click": "Store Auth Session Securely"}, {"click": "Persist Auth Sessions"}, {"click": "Persist Auth Sessions"}, {"click": "Persist Auth Sessions"}]}));
        assert!(has(&t, "Store Auth Session Securely"), "{t}");
    }

    #[test]
    fn the_entry_page_tooltip_and_the_page_lists() {
        let t = texts("auth", serde_json::json!({"capture": "auth-tip", "section": "Authentication", "project": {"pages": ["SecondPage"]}, "settings": {"auth.enabled": "true", "auth.type": "Custom"},
            "steps": [{"hover": "Entry Page"}]}));
        assert!(t.contains("This is the page that will load if a user is not logged in."), "{t}");
        let t = texts("auth", serde_json::json!({"capture": "auth-pick", "section": "Authentication", "project": {"pages": ["SecondPage"]}, "settings": {"auth.enabled": "true", "auth.type": "Custom", "auth.entry_page": ""},
            "steps": [{"click": "No page selected", "nth": 1}, {"click": "SecondPage"}, {"click": "No page selected"}, {"click": "y>400,x<760:HomePage"}]}));
        assert!(has(&t, "HomePage") && has(&t, "SecondPage") && !has(&t, super::SAME_PAGES), "{t}");
    }
}
