pub use fullapp_build_core::setting::integration::admob::*;
use crate::studio::FlowApp;
use crate::core::model::Project;
use crate::core::project_setting::admob;
use fullapp_ui::control::{self as kit, regular, icon, space, text, Border, FieldOptions, BODY};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::setting::control::labeled_field;
use egui::{pos2, vec2, Align2, Id, Rect, Sense, Ui};

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "admob-scroll", |ui, _card, x| {
        let o = ui.cursor().top() - 48.5;
        let (tutorial, docs, subtitle) = (t!("build-setting-integration-tutorial"), t!("build-setting-integration-docs"), t!("build-setting-admob-configure-your-admob-settings"));
        kit::header_chips(ui, x, "AdMob", &[(icon::PLAY, tutorial.as_str(), TUTORIAL), (icon::BOOK_OPEN, docs.as_str(), DOCS)], &[(subtitle.as_str(), None)]);
        let p = app.project.scope();
        let enabled = on(p);
        if let (_, Some(nv)) = kit::switch_label(ui, x, o + 150.0, Id::new("admob-enable"), &t!("build-setting-admob-enable-admob"), enabled, 42.0) { admob::ENABLED.set(p, nv); }
        if !enabled { kit::goto(ui, o + 175.0); return; }
        kit::goto(ui, o + 183.5);
        let right = x + fullapp_ui::control::WIDE;
        let left = x + 24.0;
        let half = (right - 40.0 - left - 16.0) / 2.0;
        kit::fold_card(ui, Id::new("admob-requests"), x, right, &t!("build-setting-admob-ad-requests"), None, |ui, top| {
            for (i, (key, label, tip)) in SWITCHES.iter().enumerate() {
                let sx = if i % 2 == 0 { left } else { left + half + 16.0 };
                let cy = top + 73.5 + (i / 2) as f32 * 47.5;
                let value = key.on(p);
                let (l, nv) = kit::switch_label(ui, sx, cy, Id::new(("admob-switch", key.name())), &shown(label), value, 36.0);
                if let Some(nv) = nv { key.set(p, nv); }
                kit::tip(ui, Id::new(("admob-tip", key.name())), l, &shown(tip));
            }
            let l = text(ui, pos2(left, top + 170.5), Align2::LEFT_CENTER, &t!("build-setting-admob-ad-content-filtering"), regular(BODY), color(ui, Role::FormTextMuted));
            kit::tip(ui, Id::new("admob-rating-tip"), l, &t!("build-setting-admob-only-ads-rated-at-or-below"));
            rating(p, ui, Rect::from_min_size(pos2(left, top + 182.0), vec2(half, 31.0)));
            kit::goto(ui, top + 238.5);
        });
        space(ui, 16.0);
        kit::fold_card(ui, Id::new("admob-keys"), x, right, &t!("build-setting-integration-api-keys"), None, |ui, top| {
            labeled_field(p, ui, left, top + 66.5, top + 79.0, half, &admob::IOS_APP, &t!("build-setting-admob-ios-app-key"), None, false, FieldOptions { clear: true, ..Default::default() });
            labeled_field(p, ui, left + half + 16.0, top + 66.5, top + 79.0, half, &admob::ANDROID_APP, &t!("build-setting-admob-android-app-key"), None, false, FieldOptions { clear: true, ..Default::default() });
            kit::goto(ui, top + 134.5);
        });
        space(ui, 30.0);
    });
}

fn rating(p: &mut Project, ui: &mut Ui, rect: Rect) {
    let current = admob::CONTENT_RATING.get(p);
    let index = RATINGS.iter().position(|r| *r == current);
    let id = Id::new("admob-rating");
    if index.is_some() {
        let at = pos2(rect.right() - 38.0, rect.center().y);
        let r = Rect::from_center_size(at, vec2(20.0, 20.0));
        let resp = ui.interact(r, id.with("clear"), Sense::click());
        if resp.clicked() { admob::CONTENT_RATING.clear(p); }
        let box_resp = ui.interact(rect, id, Sense::click());
        kit::field_frame(ui, rect, false, Border::Normal);
        text(ui, pos2(rect.left() + 11.0, rect.center().y), Align2::LEFT_CENTER, &current, regular(BODY), color(ui, Role::FormText));
        if resp.hovered() { ui.painter().rect_filled(r, 4, color(ui, Role::FormHover)); }
        text(ui, at, Align2::CENTER_CENTER, &icon::X.to_string(), kit::lucide(12.0), color(ui, if resp.hovered() { Role::FormText } else { Role::FormTextMuted }));
        kit::tip_below(ui, id.with("clear-tip"), r, &t!("build-setting-integration-unset"));
        text(ui, pos2(rect.right() - 16.5, rect.center().y + 0.5), Align2::CENTER_CENTER, &icon::CHEVRON_DOWN.to_string(), kit::lucide(13.0), color(ui, Role::FormTextMuted));
        if box_resp.clicked() && !resp.clicked() { ui.ctx().data_mut(|d| d.insert_temp(id.with("open"), !d.get_temp::<bool>(id.with("open")).unwrap_or(false))); }
        if box_resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        let open = ui.ctx().data(|d| d.get_temp::<bool>(id.with("open")).unwrap_or(false));
        if open { list(p, ui, rect, id, index); }
        return;
    }
    let resp = ui.interact(rect, id, Sense::click());
    kit::field_frame(ui, rect, false, Border::Normal);
    text(ui, pos2(rect.left() + 11.0, rect.center().y), Align2::LEFT_CENTER, &t!("build-setting-integration-unset"), regular(BODY), color(ui, Role::FormText));
    text(ui, pos2(rect.right() - 16.5, rect.center().y + 0.5), Align2::CENTER_CENTER, &icon::CHEVRON_DOWN.to_string(), kit::lucide(13.0), color(ui, Role::FormTextMuted));
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { ui.ctx().data_mut(|d| d.insert_temp(id.with("open"), !d.get_temp::<bool>(id.with("open")).unwrap_or(false))); }
    let open = ui.ctx().data(|d| d.get_temp::<bool>(id.with("open")).unwrap_or(false));
    if open { list(p, ui, rect, id, None); }
}

fn list(p: &mut Project, ui: &Ui, anchor: Rect, id: Id, current: Option<usize>) {
    let options: Vec<String> = RATINGS.iter().map(|s| s.to_string()).collect();
    match fullapp_ui::control::list_popup_plain(ui.ctx(), id.with("list"), anchor, &options, current, "") {
        fullapp_ui::control::ListResult::Picked(i) => {
            admob::CONTENT_RATING.set(p, RATINGS[i]);
            ui.ctx().data_mut(|d| d.insert_temp(id.with("open"), false));
        }
        fullapp_ui::control::ListResult::Closed => ui.ctx().data_mut(|d| d.insert_temp(id.with("open"), false)),
        fullapp_ui::control::ListResult::Open => {}
    }
}

fn shown(text: &str) -> String {
    match text {
        "Show Test Ads" => t!("build-setting-admob-show-test-ads"),
        "Clicking live ads in development can get your account flagged." => t!("build-setting-admob-clicking-live-ads-in-development"),
        "Show GDPR Consent Dialog at App Launch" => t!("build-setting-admob-show-gdpr-consent-dialog"),
        "Only shown to users in the EU." => t!("build-setting-admob-only-shown-to-users-in-the-eu"),
        "Child-directed setting" => t!("build-setting-admob-child-directed-setting"),
        "Ask Google to treat your content as child-directed in ad requests." => t!("build-setting-admob-ask-google-to-treat"),
        "Users under the age of consent" => t!("build-setting-admob-users-under-the-age-of-consent"),
        "Mark ad requests for users in the European Economic Area (EEA) under the age of consent." => t!("build-setting-admob-mark-ad-requests-for-users"),
        other => other.to_string(),
    }
}
