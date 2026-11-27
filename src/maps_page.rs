//! INTEGRATIONS › Google Maps as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
//! 06-integrations/06-google-maps): no switch, the folding « API Keys » card and its three keys (Android, iOS, Web),
//! shown in clear, each with its « × »; a long key wraps and its field grows.
//!
//! The keys are `maps.android`, `maps.ios` and `maps.web`; a project with a Google Map gives them to the SDK
//! (AndroidManifest.xml's com.google.android.geo.API_KEY, the AppDelegate's GMSServices.provideAPIKey,
//! file_editor::with_google_maps; web/index.html's Maps script, platform_scaffold).
use crate::app::FlowApp;
use crate::project_setting::{maps, Key};
use crate::setup_kit::flow::{self as kit, body, glyph, space, text, FieldOptions, BODY, MUTED};
use egui::{pos2, vec2, Align2, Id, Rect, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/google-maps/generate-maps-keys/";
pub const TUTORIAL: &str = "https://www.youtube.com/watch?v=_s1Ql4Fd4Wo";
pub const KEYS: [(Key, &str); 3] = [(maps::ANDROID, "Android API Key"), (maps::IOS, "iOS API Key"), (maps::WEB, "Web API Key")];

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    kit::page(ui, "maps-scroll", |ui, _card, x| {
        let o = ui.cursor().top() - 48.5;
        kit::header_chips(ui, x, "Google Maps", &[(glyph::PLAY, "Tutorial", TUTORIAL), (glyph::BOOK_OPEN, "Docs", DOCS)], &[("Configure your Google Maps keys to use Google Map widgets.", None)]);
        kit::goto(ui, o + 140.5);
        let right = x + crate::setup_kit::flow::WIDE;
        let p = app.project.scope();
        kit::fold_card(ui, Id::new("maps-keys"), x, right, "API Keys", Some("Google Cloud keys that load maps on each platform."), |ui, top| {
            let left = x + 24.0;
            let w = (right - 24.0 - left - 32.0) / 3.0;
            let mut bottom = top + 133.5;
            for (i, (key, label)) in KEYS.iter().enumerate() {
                let fx = left + i as f32 * (w + 16.0);
                text(ui, pos2(fx, top + 90.5), Align2::LEFT_CENTER, label, body(BODY), MUTED);
                bottom = bottom.max(key_field(p, ui, fx, top + 102.0, w, key));
            }
            kit::goto(ui, bottom + 24.0);
        });
        space(ui, 30.0);
    });
}

/// A key's field: one line, or the lines a long key wraps to (the field grows), its « × » centred on its height.
/// Its bottom.
fn key_field(p: &mut crate::model::Project, ui: &mut Ui, x: f32, top: f32, w: f32, key: &Key) -> f32 {
    let id = Id::new(("integration-field", key.name()));
    let shown = kit::draft(ui, id, key.str(p));
    let h = kit::flutter_edit_height(ui, &shown, w - 24.0).round();
    let multiline = h > 32.0;
    let rect = Rect::from_min_size(pos2(x, top), vec2(w, if multiline { h } else { 31.0 }));
    kit::setting_field(p, ui, rect, key, "", kit::any, FieldOptions { clear: true, multiline, ..Default::default() });
    rect.bottom()
}

#[cfg(test)]
mod tests {
    use crate::app_details::{BODY, TEXT};
    use crate::setup_kit::flow::{body, flutter_wrapped};

    /// A long key wraps as Flutter wraps it (capture 06-integrations/06-google-maps/10-cle-longue): after the dashes,
    /// but never between « - » and a digit, the text and its characters unchanged.
    #[test]
    fn a_long_key_wraps_at_flutters_line_breaks() {
        let key = "fake-key-tres-longue-cle-fictive-pour-tester-le-defilement-du-champ-0123456789-abcdefghijklmnopqrstuvwxyz";
        let ctx = egui::Context::default();
        let _app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        let mut rows = vec![];
        let mut text = String::new();
        for _ in 0..2 {
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let first = ui.fonts_mut(|f| f.layout_no_wrap("fake-key-tres-longue-cle-fictive-pour-".into(), body(BODY), TEXT)).size().x;
                    let g = flutter_wrapped(ui, key, body(BODY), TEXT, first + 10.0);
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
