use crate::core::model::Project;
use crate::setting::integration::payment::model::{self as pay, Provider};
use crate::core::project_setting::{braintree, fullrevenue, razorpay, revenuecat, stripe, Flag, Key};
use fullapp_ui::control::{self as k, icon};
use egui::{pos2, vec2, Align2, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

const ROCKET: char = '\u{e286}';
const EYE: char = '\u{e0ba}';
const EYE_OFF: char = '\u{e0bb}';
const PILL_RED: Role = Role::BuildSettingPaymentPillRed;
const PILL_FILL: Role = Role::BuildSettingPaymentPillFill;
const PILL_EDGE: Role = Role::BuildSettingPaymentPillEdge;
const PILL_GREEN: Role = Role::BuildSettingPaymentPillGreen;
const PILL_GREEN_FILL: Role = Role::BuildSettingPaymentPillGreenFill;
const PILL_GREEN_EDGE: Role = Role::BuildSettingPaymentPillGreenEdge;
const CARD_EDGE: Role = Role::BuildSettingPaymentCardEdge;

const CARD_W: f32 = 1040.0;
const PAD: f32 = 24.0;
const GAP: f32 = 16.0;
const FIELD_H: f32 = 32.0;
const ROW: f32 = 71.0;
const LABEL_TO_FIELD: f32 = 14.0;
const ERROR_ROW: f32 = 16.0;


#[derive(Clone, Default)]
struct View {
    folded: Vec<String>,
    shown: Vec<String>,
    touched: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind { Copy, Clear, Secret }

struct FieldSpec { key: Key, label: String, kind: Kind, required: bool, tip: Option<String> }

fn spec(key: Key, label: String, kind: Kind) -> FieldSpec { FieldSpec { key, label, kind, required: false, tip: None } }

fn docs(provider: Provider) -> (String, &'static str, &'static str) {
    match provider {
        Provider::Stripe => (t!("build-setting-payment-stripe-subtitle"), "https://docs.flutterflow.io/integrations/payments/stripe/", "https://www.youtube.com/watch?v=Zmh4mq6l1pc"),
        Provider::Braintree => (t!("build-setting-payment-braintree-subtitle"), "https://docs.flutterflow.io/integrations/payments/braintree/", "https://www.youtube.com/watch?v=7qTj7cWw7oA"),
        Provider::RevenueCat => (t!("build-setting-payment-revenuecat-subtitle"), "https://docs.flutterflow.io/integrations/payments/revenuecat/", "https://www.youtube.com/watch?v=8TXFV3WAYbU"),
        Provider::FullRevenue => (t!("build-setting-payment-fullrevenue-subtitle"), "https://up.fullapp.io", ""),
        Provider::Razorpay => (t!("build-setting-payment-razorpay-subtitle"), "https://docs.flutterflow.io/integrations/payments/razorpay/", ""),
    }
}

pub fn page(app: &mut crate::studio::FlowApp, ui: &mut Ui, provider: Provider) {
    let name = provider.name();
    let ctx = ui.ctx().clone();
    let view_key = format!("payments-view-{}", provider.prefix());
    let mut v: View = k::get(&ctx, &view_key);
    let (subtitle, docs_url, tutorial) = docs(provider);
    let (tutorial_label, docs_label) = (t!("build-setting-integration-tutorial"), t!("build-setting-integration-docs"));
    let mut chips: Vec<(char, &str, &str)> = vec![];
    if !tutorial.is_empty() { chips.push((icon::PLAY, tutorial_label.as_str(), tutorial)); }
    chips.push((icon::BOOK_OPEN, docs_label.as_str(), docs_url));
    if provider == Provider::Stripe { crate::setting::integration::payment::model::migrate_stripe_keys(app.project.scope()); }
    k::titled_page(ui, &format!("payments-{}", provider.prefix()), name, &subtitle, &chips, |ui, card, x| {
        content(app.project.scope(), ui, &mut v, provider, card, x, x + CARD_W);
    });
    k::toasts(&ctx);
    k::set(&ctx, &view_key, v);
}

#[derive(Clone, Copy)]
struct Form { x: f32, right: f32, col: f32 }

impl Form {
    fn new(x: f32, right: f32) -> Self {
        Self { x, right, col: ((right - x - 2.0 * PAD - GAP) / 2.0).max(160.0) }
    }
}

fn content(p: &mut Project, ui: &mut Ui, v: &mut View, provider: Provider, _card: Rect, x: f32, right: f32) {
    let top = ui.cursor().min.y;
    let mut cy = top + 27.5;
    let label = match provider {
        Provider::Stripe => t!("build-setting-payment-enable-stripe-payments"),
        Provider::Braintree => t!("build-setting-payment-enable-braintree-paypal"),
        Provider::RevenueCat => t!("build-setting-payment-enable-revenuecat"),
        Provider::FullRevenue => t!("build-setting-payment-enable-fullrevenue"),
        Provider::Razorpay => t!("build-setting-payment-enable-razorpay-payments"),
    };
    let mut on = pay::enabled(p, provider);
    let muted = color(ui, Role::FormTextMuted);
    if k::switch_row_gap(ui, x, cy, &mut on, &label, k::BODY, muted, 42.0) { provider.enabled_key().set(p, on); }
    let mut bottom = cy + 9.0;
    if on {
        cy += 31.0;
        bottom = configuration(p, ui, v, provider, x, right, cy);
    }
    let used = bottom + 42.0 - ui.cursor().min.y;
    ui.allocate_space(vec2(1.0, used.max(0.0)));
}

/// The configuration alone, for the In App Purchases master-detail page.
pub fn body(app: &mut crate::studio::FlowApp, ui: &mut Ui, provider: Provider, x: f32, right: f32) {
    let ctx = ui.ctx().clone();
    let view_key = format!("payments-view-{}", provider.prefix());
    let mut v: View = k::get(&ctx, &view_key);
    k::space(ui, 16.0);
    let top = ui.cursor().min.y + 2.0;
    let bottom = configuration(app.project.scope(), ui, &mut v, provider, x, right, top);
    let used = bottom + 24.0 - ui.cursor().min.y;
    ui.allocate_space(vec2(1.0, used.max(0.0)));
    k::set(&ctx, &view_key, v);
}

fn configuration(p: &mut Project, ui: &mut Ui, v: &mut View, provider: Provider, x: f32, right: f32, top: f32) -> f32 {
    let form = Form::new(x, right);
    let mut cy = top;
    if provider == Provider::RevenueCat {
        switch_info(p, ui, x, cy, &revenuecat::DEBUG, &t!("build-setting-payment-enable-debug-logging"), &t!("build-setting-payment-detailed-revenuecat-logs"));
        cy += 31.0;
        switch_info(p, ui, x, cy, &revenuecat::LOAD_ON_LAUNCH, &t!("build-setting-payment-load-data-after-app-launch"), &t!("build-setting-payment-loads-plans-purchases"));
    } else if provider == Provider::FullRevenue {
        switch_info(p, ui, x, cy, &fullrevenue::DEBUG, &t!("build-setting-payment-enable-debug-logging"), &t!("build-setting-payment-detailed-revenuecat-logs"));
        cy += 31.0;
        switch_info(p, ui, x, cy, &fullrevenue::LOAD_ON_LAUNCH, &t!("build-setting-payment-load-data-after-app-launch"), &t!("build-setting-payment-loads-plans-purchases"));
    } else {
        let mut prod = pay::production(p, provider);
        let tip = if provider == Provider::Braintree { t!("build-setting-payment-off-uses-your-sandbox") } else { t!("build-setting-payment-stay-in-test-mode") };
        let r = k::switch_toggle(ui, x, cy, &mut prod, &t!("build-setting-payment-production-mode"));
        if r.0 { pay::set_production(p, provider, prod); }
        k::info(ui, pos2(r.1.right() + 15.0, cy), ("payments-prod-info", provider.prefix()), &tip);
    }
    let mut y = cy + if provider == Provider::Razorpay { 25.0 } else { 33.0 };
    match provider {
        Provider::Stripe => {
            for (publishable, secret, title, help) in [(stripe::TEST_PUBLISHABLE, stripe::TEST_SECRET, t!("build-setting-payment-test-credentials"), t!("build-setting-payment-used-while-production-mode-is-off")), (stripe::PRODUCTION_PUBLISHABLE, stripe::PRODUCTION_SECRET, t!("build-setting-payment-production-credentials"), t!("build-setting-payment-used-while-production-mode-is-on"))] {
                y = card(p, ui, v, &form, y, &title, Some(help.as_str()), |p, ui, v, top| {
                    fields_row(p, ui, v, &form, top, &[spec(publishable, t!("build-setting-payment-publishable-key"), Kind::Copy), spec(secret, t!("build-setting-payment-secret-key"), Kind::Secret)])
                }) + 17.0;
            }
            y = card(p, ui, v, &form, y, &t!("build-setting-payment-merchant"), Some(t!("build-setting-payment-how-you-appear-to-users").as_str()), |p, ui, v, top| {
                let name = FieldSpec { required: true, tip: Some(t!("build-setting-payment-the-name-users-see")), ..spec(stripe::MERCHANT, t!("build-setting-payment-merchant-display-name"), Kind::Clear) };
                let country = FieldSpec { required: true, tip: Some(t!("build-setting-payment-the-iso-code-of-the-country")), ..spec(stripe::COUNTRY, t!("build-setting-payment-merchant-country-code"), Kind::Clear) };
                let next = fields_row(p, ui, v, &form, top, &[name, country]);
                fields_row(p, ui, v, &form, next_label(next), &[spec(stripe::APPLE_MERCHANT_ID, t!("build-setting-payment-apple-merchant-id"), Kind::Clear)])
            }) + 17.0;
            y = deployment(p, ui, v, &form, y, provider, &t!("build-setting-payment-redeploy-after-changing-your-keys")) + 17.0;
        }
        Provider::Braintree => {
            for (production, title, help) in [(false, t!("build-setting-payment-sandbox-credentials"), t!("build-setting-payment-used-when-production-mode-is-off")), (true, t!("build-setting-payment-production-credentials"), t!("build-setting-payment-used-when-production-mode-is-on"))] {
                let [merchant, tokenization, public_key, private_key, apple_merchant, google_merchant] = if production {
                    [braintree::PRODUCTION_MERCHANT, braintree::PRODUCTION_TOKENIZATION, braintree::PRODUCTION_PUBLIC_KEY, braintree::PRODUCTION_PRIVATE_KEY, braintree::PRODUCTION_APPLE_MERCHANT_ID, braintree::PRODUCTION_GOOGLE_MERCHANT_ID]
                } else {
                    [braintree::SANDBOX_MERCHANT, braintree::SANDBOX_TOKENIZATION, braintree::SANDBOX_PUBLIC_KEY, braintree::SANDBOX_PRIVATE_KEY, braintree::SANDBOX_APPLE_MERCHANT_ID, braintree::SANDBOX_GOOGLE_MERCHANT_ID]
                };
                y = card(p, ui, v, &form, y, &title, Some(help.as_str()), |p, ui, v, top| {
                    let r1 = fields_row(p, ui, v, &form, top, &[spec(merchant, t!("build-setting-payment-merchant-id"), Kind::Clear), spec(tokenization, t!("build-setting-payment-tokenization-key"), Kind::Copy)]);
                    let r2 = fields_row(p, ui, v, &form, next_label(r1), &[spec(public_key, t!("build-setting-payment-public-key"), Kind::Copy), spec(private_key, t!("build-setting-payment-private-key"), Kind::Secret)]);
                    let apple = FieldSpec { tip: Some(t!("build-setting-payment-optional-only-needed-for-apple-pay")), ..spec(apple_merchant, t!("build-setting-payment-apple-merchant-id"), Kind::Clear) };
                    let google = FieldSpec { tip: Some(t!("build-setting-payment-optional-only-needed-for-google-pay")), ..spec(google_merchant, t!("build-setting-payment-google-merchant-id"), Kind::Clear) };
                    fields_row(p, ui, v, &form, next_label(r2), &[apple, google])
                }) + 17.0;
            }
            y = deployment(p, ui, v, &form, y, provider, &t!("build-setting-payment-redeploy-after-changing-your-credentials")) + 17.0;
        }
        Provider::RevenueCat => {
            y = card(p, ui, v, &form, y, &t!("build-setting-payment-revenuecat-keys"), Some(t!("build-setting-payment-public-sdk-keys").as_str()), |p, ui, v, top| {
                let r1 = fields_row(p, ui, v, &form, top, &[spec(revenuecat::APPLE, t!("build-setting-payment-app-store-key"), Kind::Copy), spec(revenuecat::GOOGLE, t!("build-setting-payment-play-store-key"), Kind::Copy)]);
                let paywall = FieldSpec { tip: Some(t!("build-setting-payment-opened-by-open-web-paywall")), ..spec(revenuecat::WEB_PAYWALL, t!("build-setting-payment-web-paywall-link"), Kind::Copy) };
                fields_row(p, ui, v, &form, next_label(r1), &[spec(revenuecat::WEB_BILLING, t!("build-setting-payment-web-billing-key"), Kind::Copy), paywall])
            }) + 17.0;
        }
        Provider::FullRevenue => {
            y = super::fullrevenue::draw_connect_card(p, ui, form.x, form.right, y);
            y = card(p, ui, v, &form, y, &t!("build-setting-payment-fullrevenue-keys"), Some(t!("build-setting-payment-fullrevenue-sdk-keys").as_str()), |p, ui, v, top| {
                let r1 = fields_row(p, ui, v, &form, top, &[spec(fullrevenue::APPLE, t!("build-setting-payment-app-store-key"), Kind::Copy), spec(fullrevenue::GOOGLE, t!("build-setting-payment-play-store-key"), Kind::Copy)]);
                let r2 = fields_row(p, ui, v, &form, next_label(r1), &[spec(fullrevenue::WEB_BILLING, t!("build-setting-payment-web-billing-key"), Kind::Copy), spec(fullrevenue::TEST_STORE_KEY, t!("build-setting-payment-test-store-key"), Kind::Copy)]);
                let paywall = FieldSpec { tip: Some(t!("build-setting-payment-opened-by-open-web-paywall")), ..spec(fullrevenue::WEB_PAYWALL, t!("build-setting-payment-web-paywall-link"), Kind::Copy) };
                fields_row(p, ui, v, &form, next_label(r2), &[paywall])
            }) + 17.0;
            y = super::fullrevenue::draw_paywalls_links_card(p, ui, form.x, form.right, y);
        }
        Provider::Razorpay => {
            let help = if pay::production(p, provider) { t!("build-setting-payment-production-keys-are-used") } else { t!("build-setting-payment-test-keys-are-used") };
            y = card(p, ui, v, &form, y, &t!("build-setting-payment-api-keys"), Some(help.as_str()), |p, ui, v, top| {
                k::caps(ui, form.x + PAD, top - 2.0, &t!("build-setting-payment-test-caps"), k::CapsStyle::PAYMENTS);
                let r1 = fields_row(p, ui, v, &form, top + 28.0, &[spec(razorpay::TEST_KEY, t!("build-setting-payment-key-id"), Kind::Copy), spec(razorpay::TEST_SECRET, t!("build-setting-payment-key-secret"), Kind::Secret)]);
                k::caps(ui, form.x + PAD, r1 + 32.0, &t!("build-setting-payment-production-caps"), k::CapsStyle::PAYMENTS);
                fields_row(p, ui, v, &form, r1 + 62.0, &[spec(razorpay::PRODUCTION_KEY, t!("build-setting-payment-key-id"), Kind::Copy), spec(razorpay::PRODUCTION_SECRET, t!("build-setting-payment-key-secret"), Kind::Secret)])
            }) + 18.0;
            y = card(p, ui, v, &form, y, &t!("build-setting-payment-checkout"), None, |p, ui, v, top| {
                let name = FieldSpec { required: true, ..spec(razorpay::BUSINESS_NAME, t!("build-setting-payment-business-name"), Kind::Clear) };
                fields_row(p, ui, v, &form, top, &[name])
            }) + 17.0;
            y = deployment(p, ui, v, &form, y, provider, &t!("build-setting-payment-redeploy-after-changing-your-keys")) + 17.0;
        }
    }
    y - 17.0
}

fn next_label(field_bottom: f32) -> f32 { field_bottom + ROW - FIELD_H - LABEL_TO_FIELD }

fn switch_info(p: &mut Project, ui: &mut Ui, x: f32, cy: f32, key: &Flag, label: &str, tip: &str) {
    let (_, r) = crate::setting::control::flag_switch(p, ui, x, cy, key, label);
    k::info(ui, pos2(r.right() + 15.0, cy), ("payments-info", key.name()), tip);
}

fn card(p: &mut Project, ui: &mut Ui, v: &mut View, form: &Form, top: f32, title: &str, help: Option<&str>, body: impl FnOnce(&mut Project, &mut Ui, &mut View, f32) -> f32) -> f32 {
    let x = form.x;
    let folded = v.folded.iter().any(|t| t == title);
    let tcy = top + 26.0;
    let t = k::text_at(ui, x + PAD, tcy, title, k::semibold(13.7), color(ui, Role::FormText));
    let chevron = k::glyph(ui, pos2(t.right() + 13.5, tcy + 0.5), if folded { icon::CHEVRON_RIGHT } else { icon::CHEVRON_DOWN }, 12.0, color(ui, Role::FormTextMuted));
    let hit = Rect::from_min_max(pos2(x + PAD - 4.0, tcy - 11.0), pos2(chevron.right() + 4.0, tcy + 11.0));
    let response = ui.interact(hit, ui.id().with(("payments-card", title)), Sense::click());
    if response.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if response.clicked() {
        if folded { v.folded.retain(|t| t != title); } else { v.folded.push(title.to_string()); }
    }
    let bottom = if folded {
        top + 51.0
    } else {
        if let Some(help) = help { k::text_at(ui, x + PAD, top + 50.0, help, k::regular(k::BODY), color(ui, Role::FormTextMuted)); }
        let first = top + if help.is_some() { 89.0 } else { 66.0 };
        body(p, ui, v, first) + 22.0
    };
    let rect = Rect::from_min_max(pos2(x, top), pos2(form.right, bottom));
    ui.painter().rect_stroke(rect, 10, Stroke::new(1.0, color(ui, CARD_EDGE)), StrokeKind::Inside);
    bottom
}

fn fields_row(p: &mut Project, ui: &mut Ui, v: &mut View, form: &Form, cy: f32, specs: &[FieldSpec]) -> f32 {
    let mut error = false;
    for (i, s) in specs.iter().enumerate() {
        let left = form.x + PAD + i as f32 * (form.col + GAP);
        let label = k::label(ui, left, cy, &s.label, s.required);
        if let Some(tip) = &s.tip {
            fullapp_ui::control::tip(ui, ui.id().with(("payments-label-tip", s.key.name())), label, tip);
        }
        let rect = Rect::from_min_size(pos2(left, cy + LABEL_TO_FIELD), vec2(form.col, FIELD_H));
        error |= field(p, ui, v, rect, s);
    }
    cy + LABEL_TO_FIELD + FIELD_H + if error { ERROR_ROW } else { 0.0 }
}

fn field_button(ui: &mut Ui, center: egui::Pos2, field_bottom: f32, g: char, id: impl std::hash::Hash, tip: Option<&str>) -> bool {
    let rect = Rect::from_center_size(center, vec2(20.0, 20.0));
    let response = ui.interact(rect, ui.id().with(("payments-field-button", id)), Sense::click());
    let lit = response.hovered();
    if lit {
        ui.painter().rect_filled(rect, 4, color(ui, Role::BuildSettingPaymentButtonHover));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.painter().text(center, Align2::CENTER_CENTER, g.to_string(), k::lucide_light(14.0), color(ui, if lit { Role::FormText } else { Role::FormTextMuted }));
    if let Some(tip) = tip { k::hover_tip_at(ui, &response, pos2(center.x, field_bottom + 11.0), Align2::CENTER_TOP, &[(tip, color(ui, Role::FormText))], 365.0); }
    response.clicked()
}

fn field(p: &mut Project, ui: &mut Ui, v: &mut View, rect: Rect, s: &FieldSpec) -> bool {
    let name = s.key.name();
    let id = Id::new(("payments-field", name));
    let mut value = s.key.get(p);
    let focused = ui.memory(|m| m.has_focus(id));
    let touched = v.touched.iter().any(|t| t == name);
    let message = if s.required && touched && value.trim().is_empty() { Some(t!("build-setting-payment-this-field-is-required")) } else { pay::field_error(&s.key, &value).map(field_error_text) };
    k::field_frame(ui, rect, focused, message.is_some());
    let shown = v.shown.iter().any(|t| t == name);
    let right = match s.kind { Kind::Copy if !value.is_empty() => 48, Kind::Clear if !value.is_empty() => 28, Kind::Secret => 32, _ => 8 };
    let response = k::line_edit(ui, rect, id, &mut value, None, (10, right), s.kind == Kind::Secret && !shown);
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
            if kind == Kind::Copy && field_button(ui, pos2(rect.right() - 38.0, cy), rect.bottom(), icon::COPY, (name, "copy"), Some(t!("copy").as_str())) {
                ui.ctx().copy_text(value.clone());
            }
            if field_button(ui, pos2(rect.right() - 18.0, cy), rect.bottom(), icon::X, (name, "clear"), None) {
                s.key.set(p, "");
                if !v.touched.iter().any(|t| t == name) { v.touched.push(name.to_string()); }
            }
        }
    }
    if let Some(m) = &message { k::field_message(ui, rect, 11.0, m); }
    message.is_some()
}

fn field_error_text(message: &str) -> String {
    match message {
        "Use the two-letter ISO code of the country, such as US." => t!("build-setting-payment-use-the-two-letter-iso-code"),
        "An Apple merchant ID starts with merchant. (merchant.com.example)." => t!("build-setting-payment-an-apple-merchant-id-starts"),
        "A Google merchant ID has only letters and digits." => t!("build-setting-payment-a-google-merchant-id-has"),
        "Paste the paywall's link (https://…) or its id." => t!("build-setting-payment-paste-the-paywalls-link"),
        other => other.to_string(),
    }
}

fn deployment(p: &mut Project, ui: &mut Ui, v: &mut View, form: &Form, top: f32, provider: Provider, help: &str) -> f32 {
    card(p, ui, v, form, top, &t!("build-setting-payment-deployment-status"), Some(help), |p, ui, _, first| {
        let cy = first + 6.0;
        let deployed = pay::deployed(p, provider);
        let (text, ink, fill, edge) = if deployed { (t!("build-setting-payment-deployed"), PILL_GREEN, PILL_GREEN_FILL, PILL_GREEN_EDGE) } else { (t!("build-setting-payment-not-deployed"), PILL_RED, PILL_FILL, PILL_EDGE) };
        let (ink, fill, edge) = (color(ui, ink), color(ui, fill), color(ui, edge));
        let w = k::width(ui, &text, k::regular(12.5)) + 30.0;
        let pill = Rect::from_min_size(pos2(form.x + PAD, cy - 11.0), vec2(w, 22.0));
        ui.painter().rect(pill, 11, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
        ui.painter().circle_filled(pos2(pill.left() + 12.0, cy), 2.5, ink);
        k::text_at(ui, pill.left() + 21.0, cy, &text, k::regular(12.5), ink);
        let button = Rect::from_min_size(pos2(form.right - PAD - 96.0, cy - 16.0), vec2(96.0, 32.0));
        if k::primary(ui, button, Some(ROCKET), &t!("build-setting-payment-deploy"), true, ("payments-deploy", provider.prefix())).clicked() {
            k::show_toast_kind(ui.ctx(), &t!("build-setting-payment-deploy-with-firebase-deploy"), true);
        }
        cy + 16.0 - 1.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::audit::ui_test::{click, click_at, frame};
    use crate::studio::FlowApp;

    fn app(ctx: &egui::Context, section: &str) -> FlowApp {
        let mut app = FlowApp::for_test_sample(ctx);
        app.open_project(crate::gate::settings_parity::start_project("mytesta"), None);
        app.view = crate::studio::View::Editor;
        app.left = crate::studio::LeftTab::Settings;
        app.schema.settings_sel = crate::gate::settings_parity::section_index(section).unwrap();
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
        a.do_undo();
        frame(&ctx, &mut a, SIZE, vec![]);
        let mut a = app(&ctx, "RevenueCat");
        click(&ctx, &mut a, SIZE, "Enable RevenueCat");
        click(&ctx, &mut a, SIZE, "Load data after app launch");
        assert_eq!(revenuecat::LOAD_ON_LAUNCH.or(&a.project, ""), "false");
        click(&ctx, &mut a, SIZE, "Enable RevenueCat");
        click(&ctx, &mut a, SIZE, "Enable RevenueCat");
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
        click_at(&ctx, &mut a, SIZE, pos2(600.0, 310.0));
        frame(&ctx, &mut a, SIZE, vec![egui::Event::Text("pk_test_fake".into())]);
        assert_eq!(stripe::TEST_PUBLISHABLE.or(&a.project, ""), "pk_test_fake");
        frame(&ctx, &mut a, SIZE, vec![]);
        click_at(&ctx, &mut a, SIZE, pos2(860.0, 310.0));
        assert_eq!(stripe::TEST_PUBLISHABLE.or(&a.project, "x"), "");
        stripe::MERCHANT.set(a.project.setup(), "Test Shop");
        let json = serde_json::to_string(&a.project).unwrap();
        let back: Project = serde_json::from_str(&json).unwrap();
        assert_eq!(stripe::MERCHANT.or(&back, ""), "Test Shop");
        assert_eq!(stripe::ENABLED.or(&back, ""), "true");
    }
}
