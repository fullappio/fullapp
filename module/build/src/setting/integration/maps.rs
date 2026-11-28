use crate::studio::FlowApp;
use crate::core::project_setting::{maps, Key};
use fullapp_ui::control::{self as kit, regular, icon, space, text, FieldOptions, BODY};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use egui::{pos2, vec2, Align2, Id, Rect, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/google-maps/generate-maps-keys/";
pub const TUTORIAL: &str = "https://www.youtube.com/watch?v=_s1Ql4Fd4Wo";
pub const KEYS: [(Key, &str); 3] = [(maps::ANDROID, "Android API Key"), (maps::IOS, "iOS API Key"), (maps::WEB, "Web API Key")];

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "maps-scroll", |ui, _card, x| {
        let o = ui.cursor().top() - 48.5;
        let (tutorial, docs) = (t!("build-setting-integration-tutorial"), t!("build-setting-integration-docs"));
        let subtitle = t!("build-setting-maps-configure-your-google-maps-keys");
        kit::header_chips(ui, x, "Google Maps", &[(icon::PLAY, tutorial.as_str(), TUTORIAL), (icon::BOOK_OPEN, docs.as_str(), DOCS)], &[(subtitle.as_str(), None)]);
        kit::goto(ui, o + 140.5);
        let right = x + fullapp_ui::control::WIDE;
        let p = app.project.scope();
        kit::fold_card(ui, Id::new("maps-keys"), x, right, &t!("build-setting-integration-api-keys"), Some(t!("build-setting-maps-google-cloud-keys").as_str()), |ui, top| {
            let left = x + 24.0;
            let w = (right - 24.0 - left - 32.0) / 3.0;
            let mut bottom = top + 133.5;
            for (i, (key, label)) in KEYS.iter().enumerate() {
                let fx = left + i as f32 * (w + 16.0);
                text(ui, pos2(fx, top + 90.5), Align2::LEFT_CENTER, &key_label(label), regular(BODY), color(ui, Role::FormTextMuted));
                bottom = bottom.max(key_field(p, ui, fx, top + 102.0, w, key));
            }
            kit::goto(ui, bottom + 24.0);
        });
        space(ui, 30.0);
    });
}

fn key_label(label: &str) -> String {
    match label {
        "Android API Key" => t!("build-setting-maps-android-api-key"),
        "iOS API Key" => t!("build-setting-maps-ios-api-key"),
        "Web API Key" => t!("build-setting-maps-web-api-key"),
        other => other.to_string(),
    }
}

fn key_field(p: &mut crate::core::model::Project, ui: &mut Ui, x: f32, top: f32, w: f32, key: &Key) -> f32 {
    let id = Id::new(("integration-field", key.name()));
    let shown = kit::draft(ui, id, key.str(p));
    let h = kit::flutter_edit_height(ui, &shown, w - 24.0).round();
    let multiline = h > 32.0;
    let rect = Rect::from_min_size(pos2(x, top), vec2(w, if multiline { h } else { 31.0 }));
    crate::setting::control::setting_field(p, ui, rect, key, "", kit::any, FieldOptions { clear: true, multiline, ..Default::default() });
    rect.bottom()
}

#[cfg(test)]
mod tests {
    use fullapp_ui::control::{regular, flutter_wrapped, BODY};

    #[test]
    fn a_long_key_wraps_at_flutters_line_breaks() {
        let key = "fake-key-tres-longue-cle-fictive-pour-tester-le-defilement-du-champ-0123456789-abcdefghijklmnopqrstuvwxyz";
        let ctx = egui::Context::default();
        let _app = crate::studio::FlowApp::for_test_sample(&ctx);
        let mut rows = vec![];
        let mut text = String::new();
        for _ in 0..2 {
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let first = ui.fonts_mut(|f| f.layout_no_wrap("fake-key-tres-longue-cle-fictive-pour-".into(), regular(BODY), fullapp_theme::dark().get(fullapp_theme::Role::FormText))).size().x;
                    let g = flutter_wrapped(ui, key, regular(BODY), fullapp_theme::dark().get(fullapp_theme::Role::FormText), first + 10.0);
                    rows = g.rows.iter().map(|r| r.glyphs.iter().map(|g| g.chr).collect::<String>()).collect();
                    text = g.text().to_string();
                    assert!(g.rows.iter().all(|r| !r.ends_with_newline));
                });
            });
        }
        assert_eq!(rows, ["fake-key-tres-longue-cle-fictive-pour-", "tester-le-defilement-du-", "champ-0123456789-", "abcdefghijklmnopqrstuvwxyz"]);
        assert_eq!(text, key);
    }
}
