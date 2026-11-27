//! INTEGRATIONS › AdMob as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
//! 06-integrations/07-admob): « Enable AdMob », the folding « Ad Requests » card (Show Test Ads, on by default; the
//! GDPR consent dialog at launch; child-directed; under the age of consent; Ad content filtering G / PG / T / MA)
//! and « API Keys » (the iOS and Android app keys).
//!
//! The settings are `admob.*`; turning AdMob off keeps them, as the original. Where the original can't go back to
//! « Unset » once a rating is chosen, FullApp's box has a « × » that does. The exported app: google_mobile_ads, the
//! app keys in AndroidManifest.xml and Info.plist (admob_page::patch_admob), the request configuration and
//! the test ads in main.dart's adMobInitialize (widgets::embed), the consent form at launch.
use crate::studio::FlowApp;
use crate::core::model::Project;
use crate::core::project_setting::{admob, Flag};
use fullapp_ui::control::{self as kit, regular, icon, space, text, Border, FieldOptions, BODY, MUTED};
use crate::setting::control::labeled_field;
use egui::{pos2, vec2, Align2, Id, Rect, Sense, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/ads/admob/";
pub const TUTORIAL: &str = "https://www.youtube.com/watch?v=Ji9PqYqJb5o";
pub const RATINGS: [&str; 4] = ["G", "PG", "T", "MA"];
pub const SWITCHES: [(Flag, &str, &str); 4] = [
    (admob::TEST_ADS, "Show Test Ads", "Clicking live ads in development can get your account flagged."),
    (admob::CONSENT_AT_LAUNCH, "Show GDPR Consent Dialog at App Launch", "Only shown to users in the EU."),
    (admob::CHILD_DIRECTED, "Child-directed setting", "Ask Google to treat your content as child-directed in ad requests."),
    (admob::UNDER_AGE, "Users under the age of consent", "Mark ad requests for users in the European Economic Area (EEA) under the age of consent."),
];
pub const TIP_RATING: &str = "Only ads rated at or below this level are returned.";

pub fn on(p: &Project) -> bool { admob::ENABLED.on(p) }

/// The exported app shows ads: an AdBanner, or an AdMob action with AdMob on.
pub fn ads_used(p: &Project) -> bool { crate::widget::embed::uses_ad_banner(p) || (on(p) && crate::action::export::uses(p, &["admob"])) }

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "admob-scroll", |ui, _card, x| {
        let o = ui.cursor().top() - 48.5;
        kit::header_chips(ui, x, "AdMob", &[(icon::PLAY, "Tutorial", TUTORIAL), (icon::BOOK_OPEN, "Docs", DOCS)], &[("Configure your AdMob settings.", None)]);
        let p = app.project.scope();
        let enabled = on(p);
        if let (_, Some(nv)) = kit::switch_label(ui, x, o + 150.0, Id::new("admob-enable"), "Enable AdMob", enabled, 42.0) { admob::ENABLED.set(p, nv); }
        if !enabled { kit::goto(ui, o + 175.0); return; }
        kit::goto(ui, o + 183.5);
        let right = x + fullapp_ui::control::WIDE;
        let left = x + 24.0;
        let half = (right - 40.0 - left - 16.0) / 2.0;
        kit::fold_card(ui, Id::new("admob-requests"), x, right, "Ad Requests", None, |ui, top| {
            for (i, (key, label, tip)) in SWITCHES.iter().enumerate() {
                let sx = if i % 2 == 0 { left } else { left + half + 16.0 };
                let cy = top + 73.5 + (i / 2) as f32 * 47.5;
                let value = key.on(p);
                let (l, nv) = kit::switch_label(ui, sx, cy, Id::new(("admob-switch", key.name())), label, value, 36.0);
                if let Some(nv) = nv { key.set(p, nv); }
                kit::tip(ui, Id::new(("admob-tip", key.name())), l, tip);
            }
            let l = text(ui, pos2(left, top + 170.5), Align2::LEFT_CENTER, "Ad content filtering", regular(BODY), MUTED);
            kit::tip(ui, Id::new("admob-rating-tip"), l, TIP_RATING);
            rating(p, ui, Rect::from_min_size(pos2(left, top + 182.0), vec2(half, 31.0)));
            kit::goto(ui, top + 238.5);
        });
        space(ui, 16.0);
        kit::fold_card(ui, Id::new("admob-keys"), x, right, "API Keys", None, |ui, top| {
            labeled_field(p, ui, left, top + 66.5, top + 79.0, half, &admob::IOS_APP, "AdMob iOS App Key", None, false, FieldOptions { clear: true, ..Default::default() });
            labeled_field(p, ui, left + half + 16.0, top + 66.5, top + 79.0, half, &admob::ANDROID_APP, "AdMob Android App Key", None, false, FieldOptions { clear: true, ..Default::default() });
            kit::goto(ui, top + 134.5);
        });
        space(ui, 30.0);
    });
}

/// Ad content filtering: « Unset » or a rating; its list G / PG / T / MA; a « × » back to Unset.
fn rating(p: &mut Project, ui: &mut Ui, rect: Rect) {
    let current = admob::CONTENT_RATING.get(p);
    let index = RATINGS.iter().position(|r| *r == current);
    let id = Id::new("admob-rating");
    if index.is_some() {
        // The « × » first: its click isn't the box's.
        let at = pos2(rect.right() - 38.0, rect.center().y);
        let r = Rect::from_center_size(at, vec2(20.0, 20.0));
        let resp = ui.interact(r, id.with("clear"), Sense::click());
        if resp.clicked() { admob::CONTENT_RATING.clear(p); }
        let box_resp = ui.interact(rect, id, Sense::click());
        kit::field_frame(ui, rect, false, Border::Normal);
        text(ui, pos2(rect.left() + 11.0, rect.center().y), Align2::LEFT_CENTER, &current, regular(BODY), kit::TEXT);
        if resp.hovered() { ui.painter().rect_filled(r, 4, kit::MENU_HIGHLIGHT); }
        text(ui, at, Align2::CENTER_CENTER, &icon::X.to_string(), kit::lucide(12.0), if resp.hovered() { kit::TEXT } else { MUTED });
        kit::tip_below(ui, id.with("clear-tip"), r, "Unset");
        text(ui, pos2(rect.right() - 16.5, rect.center().y + 0.5), Align2::CENTER_CENTER, &icon::CHEVRON_DOWN.to_string(), kit::lucide(13.0), MUTED);
        if box_resp.clicked() && !resp.clicked() { ui.ctx().data_mut(|d| d.insert_temp(id.with("open"), !d.get_temp::<bool>(id.with("open")).unwrap_or(false))); }
        if box_resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        let open = ui.ctx().data(|d| d.get_temp::<bool>(id.with("open")).unwrap_or(false));
        if open { list(p, ui, rect, id, index); }
        return;
    }
    let resp = ui.interact(rect, id, Sense::click());
    kit::field_frame(ui, rect, false, Border::Normal);
    text(ui, pos2(rect.left() + 11.0, rect.center().y), Align2::LEFT_CENTER, "Unset", regular(BODY), kit::TEXT);
    text(ui, pos2(rect.right() - 16.5, rect.center().y + 0.5), Align2::CENTER_CENTER, &icon::CHEVRON_DOWN.to_string(), kit::lucide(13.0), MUTED);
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


pub fn patch_admob(p: &Project, dir: &std::path::Path) -> Vec<String> {
    let banner = crate::widget::embed::uses_ad_banner(p) || crate::setting::integration::admob::ads_used(p);
    let key = |k: &crate::core::project_setting::Key| Some(k.get(p).trim().to_string()).filter(|v| banner && !v.is_empty());
    let (start, end) = ("<!-- FullApp AdMob -->", "<!-- /FullApp AdMob -->");
    let mut log = vec![];
    for (relative, value, ios) in [
        ("android/app/src/main/AndroidManifest.xml", key(&admob::ANDROID_APP), false),
        ("ios/Runner/Info.plist", key(&admob::IOS_APP), true),
    ] {
        let path = dir.join(relative);
        let Ok(mut source) = std::fs::read_to_string(&path) else { continue };
        let before = source.clone();
        let line_start = |s: &str, at: usize| s[..at].rfind('\n').map_or(0, |i| i + 1);
        if let (Some(a), Some(b)) = (source.find(start), source.find(end)) {
            if b >= a {
                let b = b + end.len() + usize::from(source[b + end.len()..].starts_with('\n'));
                source.replace_range(line_start(&source, a)..b, "");
            }
        }
        if let Some(value) = value {
            let (pad, entry, anchor) = if ios {
                ("\t", format!("<key>GADApplicationIdentifier</key>\n\t<string>{}</string>", crate::setting::project_setup::permission::model::xml(&value)), source.rfind("</dict>"))
            } else {
                ("        ", format!("<meta-data android:name=\"com.google.android.gms.ads.APPLICATION_ID\" android:value=\"{}\" />", crate::setting::project_setup::permission::model::xml(&value)), source.rfind("</application>"))
            };
            if let Some(position) = anchor {
                let position = line_start(&source, position);
                source.insert_str(position, &format!("{pad}{start}\n{pad}{entry}\n{pad}{end}\n"));
            }
        }
        if source != before && std::fs::write(&path, source).is_ok() {
            log.push(format!("[CLI INFO] AdMob app key written to {}", path.display()));
        }
    }
    log
}

