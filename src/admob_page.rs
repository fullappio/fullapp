//! INTEGRATIONS › AdMob as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
//! 06-integrations/07-admob): « Enable AdMob », the folding « Ad Requests » card (Show Test Ads, on by default; the
//! GDPR consent dialog at launch; child-directed; under the age of consent; Ad content filtering G / PG / T / MA)
//! and « API Keys » (the iOS and Android app keys).
//!
//! The settings are `admob.*`; turning AdMob off keeps them, as the original. Where the original can't go back to
//! « Unset » once a rating is chosen, FullApp's box has a « × » that does. The exported app: google_mobile_ads, the
//! app keys in AndroidManifest.xml and Info.plist (project_settings::patch_admob), the request configuration and
//! the test ads in main.dart's adMobInitialize (widgets::embed), the consent form at launch.
use crate::app::FlowApp;
use crate::model::Project;
use crate::setup_kit::flow::{self as kit, body, glyph, space, text, Border, FieldOptions, BODY, MUTED};
use crate::setup_kit::integration::labeled_field;
use egui::{pos2, vec2, Align2, Id, Rect, Sense, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/ads/admob/";
pub const TUTORIAL: &str = "https://www.youtube.com/watch?v=Ji9PqYqJb5o";
pub const RATINGS: [&str; 4] = ["G", "PG", "T", "MA"];
pub const SWITCHES: [(&str, &str, bool, &str); 4] = [
    ("admob.test_ads", "Show Test Ads", true, "Clicking live ads in development can get your account flagged."),
    ("admob.consent_at_launch", "Show GDPR Consent Dialog at App Launch", false, "Only shown to users in the EU."),
    ("admob.child_directed", "Child-directed setting", false, "Ask Google to treat your content as child-directed in ad requests."),
    ("admob.under_age", "Users under the age of consent", false, "Mark ad requests for users in the European Economic Area (EEA) under the age of consent."),
];
pub const TIP_RATING: &str = "Only ads rated at or below this level are returned.";

pub fn on(p: &Project) -> bool { kit::on(p, "admob.enabled", false) }

/// The exported app shows ads: an AdBanner, or an AdMob action with AdMob on.
pub fn ads_used(p: &Project) -> bool { crate::widgets::embed::uses_ad_banner(p) || (on(p) && crate::action_exports::uses(p, &["admob"])) }

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "admob-scroll", |ui, _card, x| {
        let o = ui.cursor().top() - 48.5;
        kit::header_chips(ui, x, "AdMob", &[(glyph::PLAY, "Tutorial", TUTORIAL), (glyph::BOOK_OPEN, "Docs", DOCS)], &[("Configure your AdMob settings.", None)]);
        let p = app.project.scope();
        let enabled = on(p);
        if let (_, Some(nv)) = kit::switch_label(ui, x, o + 150.0, Id::new("admob-enable"), "Enable AdMob", enabled, 42.0) { kit::set(p, "admob.enabled", nv.to_string()); }
        if !enabled { kit::goto(ui, o + 175.0); return; }
        kit::goto(ui, o + 183.5);
        let right = x + crate::setup_kit::flow::WIDE;
        let left = x + 24.0;
        let half = (right - 40.0 - left - 16.0) / 2.0;
        kit::fold_card(ui, Id::new("admob-requests"), x, right, "Ad Requests", None, |ui, top| {
            for (i, (key, label, default, tip)) in SWITCHES.iter().enumerate() {
                let sx = if i % 2 == 0 { left } else { left + half + 16.0 };
                let cy = top + 73.5 + (i / 2) as f32 * 47.5;
                let value = kit::on(p, key, *default);
                let (l, nv) = kit::switch_label(ui, sx, cy, Id::new(("admob-switch", *key)), label, value, 36.0);
                if let Some(nv) = nv { kit::set(p, key, nv.to_string()); }
                kit::tip(ui, Id::new(("admob-tip", *key)), l, tip);
            }
            let l = text(ui, pos2(left, top + 170.5), Align2::LEFT_CENTER, "Ad content filtering", body(BODY), MUTED);
            kit::tip(ui, Id::new("admob-rating-tip"), l, TIP_RATING);
            rating(p, ui, Rect::from_min_size(pos2(left, top + 182.0), vec2(half, 31.0)));
            kit::goto(ui, top + 238.5);
        });
        space(ui, 16.0);
        kit::fold_card(ui, Id::new("admob-keys"), x, right, "API Keys", None, |ui, top| {
            labeled_field(p, ui, left, top + 66.5, top + 79.0, half, "admob.ios_app", "AdMob iOS App Key", None, false, FieldOptions { clear: true, ..Default::default() });
            labeled_field(p, ui, left + half + 16.0, top + 66.5, top + 79.0, half, "admob.android_app", "AdMob Android App Key", None, false, FieldOptions { clear: true, ..Default::default() });
            kit::goto(ui, top + 134.5);
        });
        space(ui, 30.0);
    });
}

/// Ad content filtering: « Unset » or a rating; its list G / PG / T / MA; a « × » back to Unset.
fn rating(p: &mut Project, ui: &mut Ui, rect: Rect) {
    let current = crate::settings::get(p, "admob.content_rating", "");
    let index = RATINGS.iter().position(|r| *r == current);
    let id = Id::new("admob-rating");
    if index.is_some() {
        // The « × » first: its click isn't the box's.
        let at = pos2(rect.right() - 38.0, rect.center().y);
        let r = Rect::from_center_size(at, vec2(20.0, 20.0));
        let resp = ui.interact(r, id.with("clear"), Sense::click());
        if resp.clicked() { p.settings.remove("admob.content_rating"); }
        let box_resp = ui.interact(rect, id, Sense::click());
        kit::field_frame(ui, rect, false, Border::Normal);
        text(ui, pos2(rect.left() + 11.0, rect.center().y), Align2::LEFT_CENTER, &current, body(BODY), kit::TEXT);
        if resp.hovered() { ui.painter().rect_filled(r, 4, kit::MENU_HIGHLIGHT); }
        text(ui, at, Align2::CENTER_CENTER, &glyph::X.to_string(), kit::lucide(12.0), if resp.hovered() { kit::TEXT } else { MUTED });
        kit::tip_below(ui, id.with("clear-tip"), r, "Unset");
        text(ui, pos2(rect.right() - 16.5, rect.center().y + 0.5), Align2::CENTER_CENTER, &glyph::CHEVRON_DOWN.to_string(), kit::lucide(13.0), MUTED);
        if box_resp.clicked() && !resp.clicked() { ui.ctx().data_mut(|d| d.insert_temp(id.with("open"), !d.get_temp::<bool>(id.with("open")).unwrap_or(false))); }
        if box_resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        let open = ui.ctx().data(|d| d.get_temp::<bool>(id.with("open")).unwrap_or(false));
        if open { list(p, ui, rect, id, index); }
        return;
    }
    let resp = ui.interact(rect, id, Sense::click());
    kit::field_frame(ui, rect, false, Border::Normal);
    text(ui, pos2(rect.left() + 11.0, rect.center().y), Align2::LEFT_CENTER, "Unset", body(BODY), kit::TEXT);
    text(ui, pos2(rect.right() - 16.5, rect.center().y + 0.5), Align2::CENTER_CENTER, &glyph::CHEVRON_DOWN.to_string(), kit::lucide(13.0), MUTED);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { ui.ctx().data_mut(|d| d.insert_temp(id.with("open"), !d.get_temp::<bool>(id.with("open")).unwrap_or(false))); }
    let open = ui.ctx().data(|d| d.get_temp::<bool>(id.with("open")).unwrap_or(false));
    if open { list(p, ui, rect, id, None); }
}

fn list(p: &mut Project, ui: &Ui, anchor: Rect, id: Id, current: Option<usize>) {
    let options: Vec<String> = RATINGS.iter().map(|s| s.to_string()).collect();
    match crate::setup_kit::list_popup_plain(ui.ctx(), id.with("list"), anchor, &options, current, "") {
        crate::setup_kit::ListResult::Picked(i) => {
            kit::set(p, "admob.content_rating", RATINGS[i]);
            ui.ctx().data_mut(|d| d.insert_temp(id.with("open"), false));
        }
        crate::setup_kit::ListResult::Closed => ui.ctx().data_mut(|d| d.insert_temp(id.with("open"), false)),
        crate::setup_kit::ListResult::Open => {}
    }
}
