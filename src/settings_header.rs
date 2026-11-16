//! The header of every App Settings page as the original shows it (captured section by section,
//! evidence/original-screens20261113/settings): the title, outlined "Tutorial" / "Docs" chips (or
//! the Permissions guideline chips) and the subtitle.
use crate::app::*;
use egui::{vec2, Color32, FontId, RichText, Stroke, Ui};

pub struct Header {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub tutorial: bool,
    /// Path under https://docs.flutterflow.io/ for the Docs chip.
    pub docs: Option<&'static str>,
    pub extra: &'static [(&'static str, &'static str)],
}

const fn h(title: &'static str, subtitle: &'static str, tutorial: bool, docs: Option<&'static str>) -> Header {
    Header { title, subtitle, tutorial, docs, extra: &[] }
}

/// The original's header for a settings section (its nav name and group).
pub fn header(name: &str, group: &str) -> Option<Header> {
    Some(match (group, name) {
        (_, "App Details") => h("App Details", "Edit the metadata and settings for your project.", false, Some("")),
        (_, "App Assets") => h("App Assets", "Add your initial splash and launcher icon assets.", false, Some("")),
        (_, "Nav Bar & App Bar") => h("Nav Bar & App Bar", "Customize your app's Nav Bar and App Bar styling.", true, Some("")),
        (_, "Walkthroughs") => h("Walkthroughs", "Guide your users by creating app walkthroughs.", false, None),
        (_, "Collaboration") => h("Collaboration", "Manage who has access to this project.", false, Some("")),
        (_, "Firebase") => h("Firebase", "Manage your Firebase project configurations.", true, Some("integrations/firebase/connect-to-firebase/")),
        (_, "Languages") => h("Languages", "Choose languages and manage translations.", false, Some("concepts/localization")),
        (_, "Platforms") => h("Platforms", "Select which platforms to include in your generated project.", false, Some("")),
        (_, "Permissions") => Header { title: "Permissions", subtitle: "Edit the permissions requested by your app.", tutorial: false, docs: None,
            extra: &[("iOS Guidelines", "https://developer.apple.com/design/human-interface-guidelines/privacy"), ("Play Store Guidelines", "https://developer.android.com/guide/topics/permissions/overview")] },
        (_, "Project Dependencies") => h("Project Dependencies", "Projects can depend on Flutter & Dart packages or other FlutterFlow Studio projects.", false, None),
        (_, "Dev Environments") => h("Dev Environments", "Configure development environments for your project.", false, Some("testing/dev-environments/")),
        (_, "Authentication") => h("Authentication", "Set up authentication in your app to allow users to create an account and sign in.", true, Some("integrations/authentication/firebase/initial-setup/")),
        (_, "Push Notifications") => h("Push Notifications", "Allow users to receive push notifications inside of your app. Setup only takes a few steps.", true, Some("concepts/notifications/push-notifications/")),
        (_, "Mobile Deployment") => h("Mobile Deployment", "Deploy your app to the App Store and Play Store.", false, None),
        (_, "Web Deployment") => h("Web Deployment", "Deploy your app to the web.", true, Some("deployment/web-publishing/")),
        (_, "Publish as Library") => h("Publish as Library", "Publish this project as a library for your other FlutterFlow Studio projects.", false, Some("resources/projects/libraries/")),
        ("DYNAMIC LINKS", "Setup") => h("Setup", "Links that open a page in your app, or fall back to your web app or app store. Replaces Firebase Dynamic Links.", false, None),
        ("DYNAMIC LINKS", "Links") => h("Links", "Every link this project has created, and where each one takes someone who opens it.", false, None),
        ("DYNAMIC LINKS", "Analytics") => h("Analytics", "Clicks on your links, how many opened your app, and how many went to an app store instead.", false, None),
        (_, "Stripe") => h("Stripe", "Accept payments in your app with Stripe integration. Supports cards, Google Pay, and Apple Pay.", true, Some("integrations/payments/stripe/")),
        (_, "Braintree") => h("Braintree", "Accept payments with Braintree and PayPal, including cards, Google Pay, and Apple Pay.", true, Some("integrations/payments/braintree/")),
        (_, "RevenueCat") => h("RevenueCat", "Implement in-app purchasing and subscriptions in your app with RevenueCat integration.", true, Some("integrations/payments/revenuecat/")),
        (_, "Razorpay") => h("Razorpay", "Accept payments in your app with Razorpay integration. Available to Indian businesses only.", false, Some("integrations/payments/razorpay/")),
        (_, "Supabase") => h("Supabase", "Connect to your Supabase project and fetch your database schemas.", false, Some("integrations/supabase/setup/")),
        (_, "SQLite") => h("SQLite", "Store data on the device so your app works offline.", false, Some("integrations/database/sqlite/")),
        (_, "GitHub") => h("GitHub", "Push this project's code to a GitHub repository. Requires the FlutterFlow GitHub App.", false, Some("")),
        (_, "Algolia") => h("Algolia", "Add search to your app with Algolia.", true, Some("")),
        (_, "Google Analytics") => h("Google Analytics", "Track user events. Turn on Analytics in Firebase first.", false, Some("integrations/google-analytics/")),
        (_, "Google Maps") => h("Google Maps", "Configure your Google Maps keys to use Google Map widgets.", true, Some("integrations/google-maps/generate-maps-keys/")),
        (_, "AdMob") => h("AdMob", "Configure your AdMob settings.", true, Some("integrations/ads/admob/")),
        (_, "Mux Livestream") => h("Mux Livestream", "Stream live video with the MuxBroadcast widget.", true, Some("integrations/mux/")),
        (_, "OneSignal") => h("OneSignal", "Send email and SMS notifications with OneSignal.", false, Some("concepts/notifications/one-signal/")),
        _ => return None,
    })
}

/// An outlined chip: a Lucide icon and a label ("Docs" with a book, "Tutorial" with a play sign).
fn chip(ui: &mut Ui, glyph: char, label: &str) -> egui::Response {
    let text = format!("{glyph}");
    let galley = ui.painter().layout_no_wrap(label.into(), FontId::new(12.5, crate::render::bold_family()), TEXT);
    let width = galley.size().x + 34.0;
    let (r, resp) = ui.allocate_exact_size(vec2(width, 24.0), egui::Sense::click());
    ui.painter().rect(r, 12, if resp.hovered() { PANEL2 } else { Color32::TRANSPARENT }, Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
    ui.painter().text(r.left_center() + vec2(13.0, 0.0), egui::Align2::CENTER_CENTER, text, FontId::new(11.5, egui::FontFamily::Name("lucide-light".into())), TEXT);
    ui.painter().galley(r.left_center() + vec2(22.0, -galley.size().y / 2.0), galley, TEXT);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Link, true, label));
    resp
}

/// Draws the header; returns false when the section has none known.
pub fn draw(ui: &mut Ui, name: &str, group: &str) -> bool {
    let Some(h) = header(name, group) else { return false };
    // Title cap top to subtitle cap top: 28 on the captures.
    let spacing = ui.spacing().item_spacing.y;
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        ui.label(RichText::new(h.title).font(FontId::new(20.0, crate::render::bold_family())).color(TEXT));
        ui.spacing_mut().item_spacing.x = 8.0;
        if h.tutorial {
            let _ = chip(ui, '\u{e13c}', "Tutorial").on_hover_text("Video tutorial (online)");
        }
        if let Some(path) = h.docs {
            if chip(ui, '\u{e05f}', "Docs").on_hover_text("Open the documentation").clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(format!("https://docs.flutterflow.io/{path}")));
            }
        }
        for (label, url) in h.extra {
            if chip(ui, '\u{e05f}', label).clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(*url)); }
        }
    });
    match h.subtitle.split_once("FlutterFlow GitHub App") {
        Some((before, after)) => {
            crate::settings_ui::row(ui, 16.0, |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.label(RichText::new(before).size(14.0).color(MUTED));
                if ui.add(egui::Label::new(RichText::new("FlutterFlow GitHub App").size(14.0).color(ACCENT_HI)).sense(egui::Sense::click())).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab("https://github.com/apps/flutterflow"));
                }
                ui.label(RichText::new(after).size(14.0).color(MUTED));
            });
        }
        None => { ui.label(RichText::new(h.subtitle).size(14.0).color(MUTED)); }
    }
    ui.spacing_mut().item_spacing.y = spacing;
    true
}
