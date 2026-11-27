//! IN APP PURCHASES & SUBSCRIPTIONS > Stripe, Braintree, RevenueCat and Razorpay as FlutterFlow Studio 7.2.44 lays
//! them out (evidence/settings-parite-20261121/flutterflow/05-in-app-purchases, 1600×1000): the service's switch, which
//! reveals « Production mode » (or RevenueCat's two switches) and the folding cards of keys, merchant and deployment.
//! A field holding text has its buttons (copy with its « Copy » tooltip, clear); a secret key its eye.
//!
//! Where the original goes wrong FullApp does not follow it, with the same look: turning a service off keeps the values
//! typed, RevenueCat keeps « Load data after app launch », Razorpay's card says which keys production mode uses, and
//! an empty required field (or a value that cannot work: a country code, a merchant ID, a paywall link) says so under
//! it. The settings, the Issues messages and the export are in `crate::payments`.
use crate::model::Project;
use crate::payments::{self as pay, Provider};
use crate::project_setting::{braintree, razorpay, revenuecat, stripe, Flag, Key};
use crate::setup_kit::{self as k, icon};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};

const ROCKET: char = '\u{e286}';
const EYE: char = '\u{e0ba}';
const EYE_OFF: char = '\u{e0bb}';
/// The « Not deployed » pill: its text and dot, its fill, its edge.
const PILL_RED: Color32 = Color32::from_rgb(0xD5, 0x61, 0x53);
const PILL_FILL: Color32 = Color32::from_rgb(0x25, 0x1E, 0x20);
const PILL_EDGE: Color32 = Color32::from_rgb(0x4A, 0x2B, 0x2B);
const PILL_GREEN: Color32 = Color32::from_rgb(0x39, 0xD2, 0xC0);
const PILL_GREEN_FILL: Color32 = Color32::from_rgb(0x17, 0x26, 0x26);
const PILL_GREEN_EDGE: Color32 = Color32::from_rgb(0x1F, 0x4A, 0x46);
/// A card's edge.
const CARD_EDGE: Color32 = Color32::from_rgb(0x22, 0x26, 0x2C);

/// Card geometry, measured on the captures: the card is the page's width, its content 24 inside it; a column of
/// fields is 480 wide, 16 between two.
const CARD_W: f32 = 1040.0;
const PAD: f32 = 24.0;
const COL: f32 = 480.0;
const GAP: f32 = 16.0;
const FIELD_H: f32 = 32.0;
/// Between two rows of fields (label to label), and from a label's centre to its field.
const ROW: f32 = 71.0;
const LABEL_TO_FIELD: f32 = 14.0;
/// Room an error message takes under a field.
const ERROR_ROW: f32 = 16.0;

const REQUIRED: &str = "This field is required";

#[derive(Clone, Default)]
struct View {
    /// The folded cards, by title.
    folded: Vec<String>,
    /// The secret fields shown in clear, by setting.
    shown: Vec<String>,
    /// The fields edited or left once (their « required » message shows from then on).
    touched: Vec<String>,
}

/// How a field is drawn: its buttons.
#[derive(Clone, Copy, PartialEq)]
enum Kind { Copy, Clear, Secret }

struct FieldSpec { key: Key, label: &'static str, kind: Kind, required: bool, tip: Option<&'static str> }

fn spec(key: Key, label: &'static str, kind: Kind) -> FieldSpec { FieldSpec { key, label, kind, required: false, tip: None } }

fn docs(provider: Provider) -> (&'static str, &'static str, &'static str) {
    match provider {
        Provider::Stripe => ("Accept payments in your app with Stripe integration. Supports cards, Google Pay, and Apple Pay.", "https://docs.flutterflow.io/integrations/payments/stripe/", "https://www.youtube.com/watch?v=Zmh4mq6l1pc"),
        Provider::Braintree => ("Accept payments with Braintree and PayPal, including cards, Google Pay, and Apple Pay.", "https://docs.flutterflow.io/integrations/payments/braintree/", "https://www.youtube.com/watch?v=7qTj7cWw7oA"),
        Provider::RevenueCat => ("Implement in-app purchasing and subscriptions in your app with RevenueCat integration.", "https://docs.flutterflow.io/integrations/payments/revenuecat/", "https://www.youtube.com/watch?v=8TXFV3WAYbU"),
        Provider::Razorpay => ("Accept payments in your app with Razorpay integration. Available to Indian businesses only.", "https://docs.flutterflow.io/integrations/payments/razorpay/", ""),
    }
}

/// The page of a payment service; false for another page.
pub fn page(app: &mut crate::app::FlowApp, ui: &mut Ui, provider: Provider) {
    let name = provider.name();
    let ctx = ui.ctx().clone();
    let view_key = format!("payments-view-{}", provider.prefix());
    let mut v: View = k::get(&ctx, &view_key);
    let (subtitle, docs_url, tutorial) = docs(provider);
    let mut chips: Vec<(char, &str, &str)> = vec![];
    if !tutorial.is_empty() { chips.push((icon::PLAY, "Tutorial", tutorial)); }
    chips.push((icon::BOOK_OPEN, "Docs", docs_url));
    if provider == Provider::Stripe { crate::payments::migrate_stripe_keys(app.project.scope()); }
    k::page(ui, &format!("payments-{}", provider.prefix()), name, subtitle, &chips, |ui, card, x| {
        content(app.project.scope(), ui, &mut v, provider, card, x);
    });
    k::toasts(&ctx);
    k::set(&ctx, &view_key, v);
}

fn content(p: &mut Project, ui: &mut Ui, v: &mut View, provider: Provider, _card: Rect, x: f32) {
    let top = ui.cursor().min.y;
    let mut cy = top + 27.5;
    let label = match provider {
        Provider::Stripe => "Enable Stripe payments",
        Provider::Braintree => "Enable Braintree/PayPal",
        Provider::RevenueCat => "Enable RevenueCat",
        Provider::Razorpay => "Enable Razorpay payments",
    };
    let mut on = pay::enabled(p, provider);
    // Off keeps every value (the original wiped them, and Production mode, without a word).
    if k::switch_row_gap(ui, x, cy, &mut on, label, k::CONTROL, k::MUTED, 42.0) { provider.enabled_key().set(p, on); }
    let mut bottom = cy + 9.0;
    if on {
        cy += 31.0;
        if provider == Provider::RevenueCat {
            switch_info(p, ui, x, cy, &revenuecat::DEBUG, "Enable debug logging", "Detailed RevenueCat logs. Turn off for production.");
            cy += 31.0;
            switch_info(p, ui, x, cy, &revenuecat::LOAD_ON_LAUNCH, "Load data after app launch", "Loads plans, purchases and offerings just after launch for a faster start. Turn off to have them ready on the first screen.");
        } else {
            let mut prod = pay::production(p, provider);
            let tip = if provider == Provider::Braintree { "Off uses your Sandbox credentials." } else { "Stay in test mode until you are ready to accept live payments." };
            let r = switch_row(ui, x, cy, &mut prod, "Production mode");
            if r.0 { pay::set_production(p, provider, prod); }
            k::info(ui, pos2(r.1.right() + 15.0, cy), ("payments-prod-info", provider.prefix()), tip);
        }
        let mut y = cy + if provider == Provider::Razorpay { 25.0 } else { 33.0 };
        match provider {
            Provider::Stripe => {
                for (publishable, secret, title, help) in [(stripe::TEST_PUBLISHABLE, stripe::TEST_SECRET, "Test credentials", "Used while production mode is off."), (stripe::PRODUCTION_PUBLISHABLE, stripe::PRODUCTION_SECRET, "Production credentials", "Used while production mode is on.")] {
                    y = card(p, ui, v, x, y, title, Some(help), |p, ui, v, top| {
                        fields_row(p, ui, v, x, top, &[spec(publishable, "Publishable key", Kind::Copy), spec(secret, "Secret key", Kind::Secret)])
                    }) + 17.0;
                }
                y = card(p, ui, v, x, y, "Merchant", Some("How you appear to users at checkout."), |p, ui, v, top| {
                    let name = FieldSpec { required: true, tip: Some("The name users see for payments."), ..spec(stripe::MERCHANT, "Merchant display name", Kind::Clear) };
                    let country = FieldSpec { required: true, tip: Some("The ISO code of the country you are based in."), ..spec(stripe::COUNTRY, "Merchant country code", Kind::Clear) };
                    let next = fields_row(p, ui, v, x, top, &[name, country]);
                    fields_row(p, ui, v, x, next_label(next), &[spec(stripe::APPLE_MERCHANT_ID, "Apple merchant ID", Kind::Clear)])
                }) + 17.0;
                y = deployment(p, ui, v, x, y, provider, "Redeploy after changing your keys.") + 17.0;
            }
            Provider::Braintree => {
                for (production, title, help) in [(false, "Sandbox credentials", "Used when production mode is off."), (true, "Production credentials", "Used when production mode is on.")] {
                    let [merchant, tokenization, public_key, private_key, apple_merchant, google_merchant] = if production {
                        [braintree::PRODUCTION_MERCHANT, braintree::PRODUCTION_TOKENIZATION, braintree::PRODUCTION_PUBLIC_KEY, braintree::PRODUCTION_PRIVATE_KEY, braintree::PRODUCTION_APPLE_MERCHANT_ID, braintree::PRODUCTION_GOOGLE_MERCHANT_ID]
                    } else {
                        [braintree::SANDBOX_MERCHANT, braintree::SANDBOX_TOKENIZATION, braintree::SANDBOX_PUBLIC_KEY, braintree::SANDBOX_PRIVATE_KEY, braintree::SANDBOX_APPLE_MERCHANT_ID, braintree::SANDBOX_GOOGLE_MERCHANT_ID]
                    };
                    y = card(p, ui, v, x, y, title, Some(help), |p, ui, v, top| {
                        let r1 = fields_row(p, ui, v, x, top, &[spec(merchant, "Merchant ID", Kind::Clear), spec(tokenization, "Tokenization key", Kind::Copy)]);
                        let r2 = fields_row(p, ui, v, x, next_label(r1), &[spec(public_key, "Public key", Kind::Copy), spec(private_key, "Private key", Kind::Secret)]);
                        let apple = FieldSpec { tip: Some("Optional. Only needed for Apple Pay."), ..spec(apple_merchant, "Apple merchant ID", Kind::Clear) };
                        let google = FieldSpec { tip: Some("Optional. Only needed for Google Pay."), ..spec(google_merchant, "Google merchant ID", Kind::Clear) };
                        fields_row(p, ui, v, x, next_label(r2), &[apple, google])
                    }) + 17.0;
                }
                y = deployment(p, ui, v, x, y, provider, "Redeploy after changing your credentials.") + 17.0;
            }
            Provider::RevenueCat => {
                y = card(p, ui, v, x, y, "RevenueCat keys", Some("Public SDK keys and the web paywall link from your RevenueCat project."), |p, ui, v, top| {
                    let r1 = fields_row(p, ui, v, x, top, &[spec(revenuecat::APPLE, "App Store key", Kind::Copy), spec(revenuecat::GOOGLE, "Play Store key", Kind::Copy)]);
                    let paywall = FieldSpec { tip: Some("Opened by Open Web Paywall, and Show Paywall on web. Paste the link or its id; the user's id is added for you."), ..spec(revenuecat::WEB_PAYWALL, "Web paywall link", Kind::Copy) };
                    fields_row(p, ui, v, x, next_label(r1), &[spec(revenuecat::WEB_BILLING, "Web Billing key", Kind::Copy), paywall])
                }) + 17.0;
            }
            Provider::Razorpay => {
                // The original keeps « Test keys are used while production mode is off. » in production mode too.
                let help = if pay::production(p, provider) { "Production keys are used while production mode is on." } else { "Test keys are used while production mode is off." };
                y = card(p, ui, v, x, y, "API keys", Some(help), |p, ui, v, top| {
                    small_caps(ui, x + PAD, top - 2.0, "TEST");
                    let r1 = fields_row(p, ui, v, x, top + 28.0, &[spec(razorpay::TEST_KEY, "Key ID", Kind::Copy), spec(razorpay::TEST_SECRET, "Key secret", Kind::Secret)]);
                    small_caps(ui, x + PAD, r1 + 32.0, "PRODUCTION");
                    fields_row(p, ui, v, x, r1 + 62.0, &[spec(razorpay::PRODUCTION_KEY, "Key ID", Kind::Copy), spec(razorpay::PRODUCTION_SECRET, "Key secret", Kind::Secret)])
                }) + 18.0;
                y = card(p, ui, v, x, y, "Checkout", None, |p, ui, v, top| {
                    let name = FieldSpec { required: true, ..spec(razorpay::BUSINESS_NAME, "Business name", Kind::Clear) };
                    fields_row(p, ui, v, x, top, &[name])
                }) + 17.0;
                y = deployment(p, ui, v, x, y, provider, "Redeploy after changing your keys.") + 17.0;
            }
        }
        bottom = y - 17.0;
    }
    let used = bottom + 42.0 - ui.cursor().min.y;
    ui.allocate_space(vec2(1.0, used.max(0.0)));
}

/// The label centre of the row after a row whose fields end at `field_bottom` (its errors included).
fn next_label(field_bottom: f32) -> f32 { field_bottom + ROW - FIELD_H - LABEL_TO_FIELD }

/// A switch and its label, centred on `cy`: (toggled, the label's rect).
fn switch_row(ui: &mut Ui, x: f32, cy: f32, on: &mut bool, label: &str) -> (bool, Rect) {
    let toggled = k::switch_row_gap(ui, x, cy, on, label, k::CONTROL, k::MUTED, 42.0);
    let r = Rect::from_min_size(pos2(x + 42.0, cy - 8.0), vec2(k::width(ui, label, k::regular(k::CONTROL)), 16.0));
    (toggled, r)
}

/// A switch bound to a setting, its ⓘ and tooltip after the label.
fn switch_info(p: &mut Project, ui: &mut Ui, x: f32, cy: f32, key: &Flag, label: &str, tip: &str) {
    let mut on = key.on(p);
    let (toggled, r) = switch_row(ui, x, cy, &mut on, label);
    if toggled { key.set(p, on); }
    k::info(ui, pos2(r.right() + 15.0, cy), ("payments-info", key.name()), tip);
}

/// « TEST », « PRODUCTION »: small capitals over Razorpay's keys, their centre `cy`.
fn small_caps(ui: &Ui, x: f32, cy: f32, s: &str) {
    let mut job = egui::text::LayoutJob::default();
    job.append(s, 0.0, egui::TextFormat { font_id: k::semibold(12.0), color: k::MUTED, extra_letter_spacing: 0.7, ..Default::default() });
    let g = ui.painter().layout_job(job);
    ui.painter().galley(pos2(x, cy - g.size().y / 2.0), g, k::MUTED);
}

/// A folding card from `top`: its title and chevron (a click folds it), its help line, then `body` from the first
/// label's centre (it returns where its last field ends). Returns the card's bottom.
fn card(p: &mut Project, ui: &mut Ui, v: &mut View, x: f32, top: f32, title: &str, help: Option<&str>, body: impl FnOnce(&mut Project, &mut Ui, &mut View, f32) -> f32) -> f32 {
    let folded = v.folded.iter().any(|t| t == title);
    let tcy = top + 26.0;
    let t = k::text(ui, x + PAD, tcy, title, k::semibold(13.7), k::TEXT);
    let chevron = k::glyph(ui, pos2(t.right() + 13.5, tcy + 0.5), if folded { icon::CHEVRON_RIGHT } else { icon::CHEVRON_DOWN }, 12.0, k::MUTED);
    let hit = Rect::from_min_max(pos2(x + PAD - 4.0, tcy - 11.0), pos2(chevron.right() + 4.0, tcy + 11.0));
    let response = ui.interact(hit, ui.id().with(("payments-card", title)), Sense::click());
    if response.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if response.clicked() {
        if folded { v.folded.retain(|t| t != title); } else { v.folded.push(title.to_string()); }
    }
    let bottom = if folded {
        top + 51.0
    } else {
        if let Some(help) = help { k::text(ui, x + PAD, top + 50.0, help, k::regular(k::CONTROL), k::MUTED); }
        let first = top + if help.is_some() { 89.0 } else { 66.0 };
        body(p, ui, v, first) + 22.0
    };
    let rect = Rect::from_min_max(pos2(x, top), pos2(x + CARD_W, bottom));
    ui.painter().rect_stroke(rect, 10, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside);
    bottom
}

/// A row of one or two labelled fields, labels centred on `cy`; returns the bottom of its fields (with the room an
/// error under one takes).
fn fields_row(p: &mut Project, ui: &mut Ui, v: &mut View, x: f32, cy: f32, specs: &[FieldSpec]) -> f32 {
    let mut error = false;
    for (i, s) in specs.iter().enumerate() {
        let left = x + PAD + i as f32 * (COL + GAP);
        let label = label(ui, left, cy, s.label, s.required);
        if let Some(tip) = s.tip {
            crate::app_details::tip(ui, ui.id().with(("payments-label-tip", s.key.name())), label, tip);
        }
        let rect = Rect::from_min_size(pos2(left, cy + LABEL_TO_FIELD), vec2(COL, FIELD_H));
        error |= field(p, ui, v, rect, s);
    }
    cy + LABEL_TO_FIELD + FIELD_H + if error { ERROR_ROW } else { 0.0 }
}

/// A muted label with its red asterisk when required; its rect.
fn label(ui: &Ui, x: f32, cy: f32, s: &str, required: bool) -> Rect {
    let r = k::text(ui, x, cy, s, k::regular(k::CONTROL), k::MUTED);
    if required { return r.union(k::text(ui, r.right() + 5.0, cy, "*", k::regular(k::CONTROL), crate::app_details::ERROR_TEXT)); }
    r
}

/// A small square button inside a field (`field_bottom` its field's bottom): its glyph (the original's light Lucide,
/// muted, lit under the pointer on a lighter square), its tooltip under the field; clicked.
fn field_button(ui: &mut Ui, center: egui::Pos2, field_bottom: f32, g: char, id: impl std::hash::Hash, tip: Option<&str>) -> bool {
    let rect = Rect::from_center_size(center, vec2(20.0, 20.0));
    let response = ui.interact(rect, ui.id().with(("payments-field-button", id)), Sense::click());
    let lit = response.hovered();
    if lit {
        ui.painter().rect_filled(rect, 4, Color32::from_rgb(0x2A, 0x2F, 0x36));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.painter().text(center, Align2::CENTER_CENTER, g.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if lit { k::TEXT } else { k::MUTED });
    if let Some(tip) = tip {
        let since_id = response.id.with("tip-since");
        if !lit { ui.ctx().data_mut(|d| d.remove::<f64>(since_id)); } else {
            let now = ui.input(|i| i.time);
            let since = ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(since_id, || now));
            if now - since < 0.5 { ui.ctx().request_repaint(); } else { k::tooltip_at(ui.ctx(), pos2(center.x, field_bottom + 11.0), Align2::CENTER_TOP, response.id, tip); }
        }
    }
    response.clicked()
}

/// A field bound to its setting (saved as it is typed) with its buttons, and its message under it; whether it shows one.
fn field(p: &mut Project, ui: &mut Ui, v: &mut View, rect: Rect, s: &FieldSpec) -> bool {
    let name = s.key.name();
    let id = Id::new(("payments-field", name));
    let mut value = s.key.get(p);
    let focused = ui.memory(|m| m.has_focus(id));
    let touched = v.touched.iter().any(|t| t == name);
    let message = if s.required && touched && value.trim().is_empty() { Some(REQUIRED) } else { pay::field_error(&s.key, &value) };
    k::field_frame(ui, rect, focused, message.is_some());
    let shown = v.shown.iter().any(|t| t == name);
    let right = match s.kind { Kind::Copy if !value.is_empty() => 48, Kind::Clear if !value.is_empty() => 28, Kind::Secret => 32, _ => 8 };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let edit = egui::TextEdit::singleline(&mut value).id(id).frame(false)
        .margin(egui::Margin { left: 10, right: right as i8, top: 0, bottom: 0 }).vertical_align(egui::Align::Center)
        .font(k::regular(k::CONTROL)).text_color(k::TEXT).password(s.kind == Kind::Secret && !shown);
    let response = child.add_sized(rect.size(), edit);
    if response.changed() {
        s.key.set(p, value.clone());
        if !touched { v.touched.push(name.to_string()); }
    }
    if response.lost_focus() && !v.touched.iter().any(|t| t == name) { v.touched.push(name.to_string()); }
    let cy = rect.center().y;
    match s.kind {
        Kind::Secret => {
            if field_button(ui, pos2(rect.right() - 19.0, cy), rect.bottom(), if shown { EYE_OFF } else { EYE }, (name, "eye"), None) {
                if shown { v.shown.retain(|t| t != name); } else { v.shown.push(name.to_string()); }
            }
        }
        _ if value.is_empty() => {}
        kind => {
            if kind == Kind::Copy && field_button(ui, pos2(rect.right() - 38.0, cy), rect.bottom(), icon::COPY, (name, "copy"), Some("Copy")) {
                ui.ctx().copy_text(value.clone());
            }
            if field_button(ui, pos2(rect.right() - 18.0, cy), rect.bottom(), icon::X, (name, "clear"), None) {
                s.key.set(p, "");
                if !v.touched.iter().any(|t| t == name) { v.touched.push(name.to_string()); }
            }
        }
    }
    if let Some(m) = message { k::text(ui, rect.left() + 2.0, rect.bottom() + 11.0, m, k::regular(crate::app_details::NOTE), crate::app_details::ERROR_TEXT); }
    message.is_some()
}

/// The « Deployment status » card: the pill (deployed with the keys the project has now, or not) and Deploy. Deploying
/// the Cloud Functions needs the person's Firebase account (`firebase deploy` in the downloaded code).
fn deployment(p: &mut Project, ui: &mut Ui, v: &mut View, x: f32, top: f32, provider: Provider, help: &str) -> f32 {
    card(p, ui, v, x, top, "Deployment status", Some(help), |p, ui, _, first| {
        let cy = first + 6.0;
        let deployed = pay::deployed(p, provider);
        let (text, color, fill, edge) = if deployed { ("Deployed", PILL_GREEN, PILL_GREEN_FILL, PILL_GREEN_EDGE) } else { ("Not deployed", PILL_RED, PILL_FILL, PILL_EDGE) };
        let w = k::width(ui, text, k::regular(12.5)) + 30.0;
        let pill = Rect::from_min_size(pos2(x + PAD, cy - 11.0), vec2(w, 22.0));
        ui.painter().rect(pill, 11, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
        ui.painter().circle_filled(pos2(pill.left() + 12.0, cy), 2.5, color);
        k::text(ui, pill.left() + 21.0, cy, text, k::regular(12.5), color);
        let button = Rect::from_min_size(pos2(x + CARD_W - PAD - 96.0, cy - 16.0), vec2(96.0, 32.0));
        if k::primary(ui, button, Some(ROCKET), "Deploy", true, ("payments-deploy", provider.prefix())).clicked() {
            k::show_toast_kind(ui.ctx(), "Deploy with firebase deploy in the downloaded code.", true);
        }
        cy + 16.0 - 1.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::ui_test::{click, click_at, frame};
    use crate::app::FlowApp;

    fn app(ctx: &egui::Context, section: &str) -> FlowApp {
        let mut app = FlowApp::new_with_context(ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.open_project(crate::settings_parity::start_project("mytesta"), None);
        app.view = crate::app::View::Editor;
        app.left = crate::app::LeftTab::Settings;
        app.schema.settings_sel = crate::settings_parity::section_index(section).unwrap();
        app
    }
    const SIZE: [f32; 2] = [1600.0, 1000.0];

    #[test]
    fn switches_save_and_off_keeps_the_values() {
        let ctx = egui::Context::default();
        let mut a = app(&ctx, "Stripe");
        click(&ctx, &mut a, SIZE, "Enable Stripe payments");
        assert_eq!(stripe::ENABLED.or(&a.project, ""), "true");
        click(&ctx, &mut a, SIZE, "Production mode");
        assert_eq!(stripe::TEST_MODE.or(&a.project, ""), "false");
        stripe::TEST_PUBLISHABLE.set(a.project.setup(), "pk_test_fake");
        click(&ctx, &mut a, SIZE, "Enable Stripe payments");
        assert_eq!(stripe::ENABLED.or(&a.project, ""), "false");
        assert_eq!(stripe::TEST_PUBLISHABLE.or(&a.project, ""), "pk_test_fake");
        assert_eq!(stripe::TEST_MODE.or(&a.project, ""), "false");
        // Undo brings the switch back.
        a.do_undo();
        frame(&ctx, &mut a, SIZE, vec![]);
        let mut a = app(&ctx, "RevenueCat");
        click(&ctx, &mut a, SIZE, "Enable RevenueCat");
        click(&ctx, &mut a, SIZE, "Load data after app launch");
        assert_eq!(revenuecat::LOAD_ON_LAUNCH.or(&a.project, ""), "false");
        click(&ctx, &mut a, SIZE, "Enable RevenueCat");
        click(&ctx, &mut a, SIZE, "Enable RevenueCat");
        // The original turned it back on in secret.
        assert_eq!(revenuecat::LOAD_ON_LAUNCH.or(&a.project, ""), "false");
        let mut a = app(&ctx, "Braintree");
        click(&ctx, &mut a, SIZE, "Enable Braintree/PayPal");
        click(&ctx, &mut a, SIZE, "Production mode");
        assert!(pay::production(&a.project, Provider::Braintree));
        let mut a = app(&ctx, "Razorpay");
        click(&ctx, &mut a, SIZE, "Enable Razorpay payments");
        click(&ctx, &mut a, SIZE, "Production mode");
        assert_eq!(razorpay::PRODUCTION.or(&a.project, ""), "true");
    }

    #[test]
    fn fields_save_what_is_typed_and_the_clear_button_empties_them() {
        let ctx = egui::Context::default();
        let mut a = app(&ctx, "Stripe");
        stripe::ENABLED.set(a.project.setup(), true);
        frame(&ctx, &mut a, SIZE, vec![]);
        // Publishable key (test): the field at 433…913, 317…349.
        click_at(&ctx, &mut a, SIZE, pos2(672.0, 333.0));
        frame(&ctx, &mut a, SIZE, vec![egui::Event::Text("pk_test_fake".into())]);
        assert_eq!(stripe::TEST_PUBLISHABLE.or(&a.project, ""), "pk_test_fake");
        // Its clear button (right − 18).
        frame(&ctx, &mut a, SIZE, vec![]);
        click_at(&ctx, &mut a, SIZE, pos2(913.0 - 18.0, 333.0));
        assert_eq!(stripe::TEST_PUBLISHABLE.or(&a.project, "x"), "");
        // The project file keeps the settings.
        stripe::MERCHANT.set(a.project.setup(), "Test Shop");
        let json = serde_json::to_string(&a.project).unwrap();
        let back: Project = serde_json::from_str(&json).unwrap();
        assert_eq!(stripe::MERCHANT.or(&back, ""), "Test Shop");
        assert_eq!(stripe::ENABLED.or(&back, ""), "true");
    }
}
