//! INTEGRATIONS › AdMob as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
//! 06-integrations/07-admob): « Enable AdMob », the folding « Ad Requests » card (Show Test Ads, on by default; the
//! GDPR consent dialog at launch; child-directed; under the age of consent; Ad content filtering G / PG / T / MA)
//! and « API Keys » (the iOS and Android app keys).
//!
//! The settings are `admob.*`; turning AdMob off keeps them, as the original. Where the original can't go back to
//! « Unset » once a rating is chosen, FullApp's box has a « × » that does. The exported app: google_mobile_ads, the
//! app keys in AndroidManifest.xml and Info.plist (admob_page::patch_admob), the request configuration and
//! the test ads in main.dart's adMobInitialize (widgets::embed), the consent form at launch.
use crate::core::model::Project;
use crate::core::project_setting::{admob, Flag};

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

