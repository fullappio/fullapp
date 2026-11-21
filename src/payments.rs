//! IN APP PURCHASES & SUBSCRIPTIONS (Stripe, Braintree, RevenueCat, Razorpay): the settings the pages edit
//! (`payments_page`), the messages the Issues list shows for them (FlutterFlow Studio 7.2.44's own words,
//! evidence/settings-parite-20261121/flutterflow/05-in-app-purchases), the fields' checks, and what they change in the
//! exported app: the packages, `main()`'s initialisation, the keys of the mode chosen (test or production) in the
//! payment files and the Cloud Functions.
//!
//! Turning a service off keeps what was typed (the original wipes every value without warning, and resets
//! RevenueCat's « Load data after app launch »): the settings stay in the project, unused while the service is off.
use crate::model::Project;
use crate::settings::get;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Provider { Stripe, Braintree, RevenueCat, Razorpay }

impl Provider {
    pub fn prefix(self) -> &'static str {
        match self { Provider::Stripe => "stripe", Provider::Braintree => "braintree", Provider::RevenueCat => "revenuecat", Provider::Razorpay => "razorpay" }
    }
    pub fn of(name: &str) -> Option<Provider> {
        match name { "Stripe" => Some(Provider::Stripe), "Braintree" => Some(Provider::Braintree), "RevenueCat" => Some(Provider::RevenueCat), "Razorpay" => Some(Provider::Razorpay), _ => None }
    }
}

pub fn set(p: &mut Project, key: &str, value: impl Into<String>) { p.settings.insert(key.into(), value.into()); }

pub fn enabled(p: &Project, provider: Provider) -> bool { get(p, &format!("{}.enabled", provider.prefix()), "false") == "true" }

/// « Production mode »: Stripe keeps it as `stripe.test_mode` (test unless set to false); Braintree's older projects
/// said `braintree.sandbox` = false for production.
pub fn production(p: &Project, provider: Provider) -> bool {
    match provider {
        Provider::Stripe => get(p, "stripe.test_mode", "true") == "false",
        Provider::Braintree => match p.settings.get("braintree.production") {
            Some(v) => v == "true",
            None => p.settings.get("braintree.sandbox").is_some_and(|v| v == "false"),
        },
        Provider::Razorpay => get(p, "razorpay.production", "false") == "true",
        Provider::RevenueCat => true,
    }
}

pub fn set_production(p: &mut Project, provider: Provider, on: bool) {
    match provider {
        Provider::Stripe => set(p, "stripe.test_mode", (!on).to_string()),
        Provider::Braintree => set(p, "braintree.production", on.to_string()),
        Provider::Razorpay => set(p, "razorpay.production", on.to_string()),
        Provider::RevenueCat => {}
    }
}

/// The settings' name of a mode: Stripe and Razorpay say test, Braintree sandbox.
pub fn mode_name(provider: Provider, production: bool) -> &'static str {
    match (provider, production) { (_, true) => "production", (Provider::Braintree, false) => "sandbox", _ => "test" }
}

/// A key of a mode (`stripe.test.publishable`); a project made before the two modes kept one key of the mode it was in
/// (`stripe.publishable`, `braintree.merchant_id`, `razorpay.key_id`), read when the mode's own is empty.
pub fn mode_value(p: &Project, provider: Provider, production: bool, field: &str) -> String {
    let own = get(p, &format!("{}.{}.{field}", provider.prefix(), mode_name(provider, production)), "");
    if !own.trim().is_empty() || self::production(p, provider) != production { return own.trim().to_string(); }
    let legacy: &[&str] = match (provider, field) {
        (Provider::Stripe, "publishable") => &["stripe.publishable"],
        (Provider::Stripe, "secret") => &["stripe.secret"],
        (Provider::Braintree, "merchant") => &["braintree.merchant", "braintree.merchant_id"],
        (Provider::Braintree, "tokenization") => &["braintree.tokenization", "braintree.tokenization_key"],
        (Provider::Braintree, "public_key") => &["braintree.public_key"],
        (Provider::Braintree, "private_key") => &["braintree.private_key"],
        (Provider::Razorpay, "key") => &["razorpay.key", "razorpay.key_id"],
        (Provider::Razorpay, "secret") => &["razorpay.secret"],
        _ => return own,
    };
    legacy.iter().map(|k| get(p, k, "").trim().to_string()).find(|v| !v.is_empty()).unwrap_or_default()
}

/// The value of the mode chosen.
pub fn active(p: &Project, provider: Provider, field: &str) -> String { mode_value(p, provider, production(p, provider), field) }

// ------------------------------------------------------------------------------------------------ the checks

/// Stripe's merchant country: a two-letter ISO 3166 code (« US »; the original took « zz1 » and a 39-letter value).
pub fn country_valid(s: &str) -> bool { let s = s.trim(); s.len() == 2 && s.chars().all(|c| c.is_ascii_alphabetic()) }
/// An Apple Pay merchant identifier: `merchant.` and a reverse domain (« merchant.com.example »).
pub fn apple_merchant_valid(s: &str) -> bool {
    let s = s.trim();
    s.strip_prefix("merchant.").is_some_and(|rest| !rest.is_empty() && rest.split('.').all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')))
}
/// A Google Pay merchant ID: letters and digits (« BCR2DN4T… », 12 to 32 of them).
pub fn google_merchant_valid(s: &str) -> bool { let s = s.trim(); (5..=32).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric()) }
/// RevenueCat's web paywall: its link (https://pay.rev.cat/…) or its id, without spaces.
pub fn paywall_valid(s: &str) -> bool {
    let s = s.trim();
    if s.is_empty() || s.chars().any(char::is_whitespace) { return false; }
    match s.split_once("://") {
        Some((scheme, rest)) => matches!(scheme, "http" | "https") && rest.split('/').next().is_some_and(|host| host.contains('.')),
        None => s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')),
    }
}
/// The paywall link the app opens: a link as given, an id after RevenueCat's address.
pub fn paywall_url(s: &str) -> String {
    let s = s.trim();
    if s.contains("://") { s.to_string() } else { format!("https://pay.rev.cat/{s}") }
}

/// The message under a field, if its value is wrong (an empty optional field is fine; an empty required one is the
/// caller's).
pub fn field_error(key: &str, value: &str) -> Option<&'static str> {
    let v = value.trim();
    if v.is_empty() { return None; }
    if key == "stripe.country" && !country_valid(v) { return Some("Use the two-letter ISO code of the country, such as US."); }
    if key.ends_with("apple_merchant_id") && !apple_merchant_valid(v) { return Some("An Apple merchant ID starts with merchant. (merchant.com.example)."); }
    if key.ends_with("google_merchant_id") && !google_merchant_valid(v) { return Some("A Google merchant ID has only letters and digits."); }
    if key == "revenuecat.web_paywall" && !paywall_valid(v) { return Some("Paste the paywall's link (https://…) or its id."); }
    None
}

/// The settings each service's deployed functions depend on: a deployment is current while they are unchanged.
fn deployed_keys(provider: Provider) -> &'static [&'static str] {
    match provider {
        Provider::Stripe => &["stripe.test.secret", "stripe.production.secret"],
        Provider::Braintree => &["braintree.sandbox.merchant", "braintree.sandbox.public_key", "braintree.sandbox.private_key", "braintree.production.merchant", "braintree.production.public_key", "braintree.production.private_key"],
        Provider::Razorpay => &["razorpay.test.key", "razorpay.test.secret", "razorpay.production.key", "razorpay.production.secret"],
        Provider::RevenueCat => &[],
    }
}

pub fn deployment_hash(p: &Project, provider: Provider) -> String {
    use sha1::{Digest, Sha1};
    let input: String = deployed_keys(provider).iter().map(|k| get(p, k, "").trim().to_string()).collect();
    format!("{:x}", Sha1::digest(input.as_bytes()))
}

/// The Cloud Functions were deployed with the keys the project has now.
pub fn deployed(p: &Project, provider: Provider) -> bool {
    let saved = get(p, &format!("{}.deployed_hash", provider.prefix()), "");
    !saved.is_empty() && saved == deployment_hash(p, provider)
}

fn firebase_auth(p: &Project) -> bool { get(p, "auth.enabled", "false") == "true" && get(p, "auth.type", "Firebase Auth") == "Firebase Auth" }

/// The Issues list's errors, in the original's order (Stripe's, Braintree's, RevenueCat's, Razorpay's; the Firebase
/// setup's once): (group, message).
pub fn issues(p: &Project) -> Vec<(&'static str, String)> {
    let mut v: Vec<(&'static str, String)> = vec![];
    let firebase = crate::firebase_export::connected(p);
    let missing = |v: &mut Vec<(&'static str, String)>, group: &'static str, ok: bool, what: &str, service: &str| {
        if !ok { v.push((group, format!("Missing {what} for {service} Payments"))); }
    };
    if enabled(p, Provider::Stripe) {
        let prod = production(p, Provider::Stripe);
        let mode = if prod { "Production" } else { "Test" };
        let g = "Stripe Config";
        missing(&mut v, g, !mode_value(p, Provider::Stripe, prod, "publishable").is_empty(), &format!("{mode} Publishable Key"), "Stripe");
        missing(&mut v, g, !mode_value(p, Provider::Stripe, prod, "secret").is_empty(), &format!("{mode} Secret Key"), "Stripe");
        missing(&mut v, g, !get(p, "stripe.merchant", "").trim().is_empty(), "merchant display name", "Stripe");
        let country = get(p, "stripe.country", "");
        missing(&mut v, g, !country.trim().is_empty(), "merchant country code", "Stripe");
        if !country.trim().is_empty() && !country_valid(&country) { v.push((g, "Invalid merchant country code for Stripe Payments: use a two-letter ISO code such as US.".into())); }
        let apple = get(p, "stripe.apple_merchant_id", "");
        if !apple.trim().is_empty() && !apple_merchant_valid(&apple) { v.push((g, "Invalid Apple merchant ID for Stripe Payments.".into())); }
        if !firebase_auth(p) { v.push((g, "Stripe payments use cloud functions which require Firebase Auth to be enabled.".into())); }
        if !firebase { v.push(("Firebase Setup", String::new())); }
        if !deployed(p, Provider::Stripe) { v.push((g, "Firebase functions not deployed for Stripe payments.".into())); }
    }
    if enabled(p, Provider::Braintree) {
        let prod = production(p, Provider::Braintree);
        let mode = if prod { "Production" } else { "Test" };
        let g = "Braintree Config";
        for (field, what) in [("merchant", "Merchant ID"), ("tokenization", "Tokenization Key"), ("public_key", "Public Key"), ("private_key", "Private Key")] {
            missing(&mut v, g, !mode_value(p, Provider::Braintree, prod, field).is_empty(), &format!("{mode} {what}"), "Braintree");
        }
        let m = mode_name(Provider::Braintree, prod);
        for (field, name) in [("apple_merchant_id", "Apple"), ("google_merchant_id", "Google")] {
            let value = get(p, &format!("braintree.{m}.{field}"), "");
            if field_error(field, &value).is_some() { v.push((g, format!("Invalid {name} merchant ID for Braintree Payments."))); }
        }
        if !firebase { v.push(("Firebase Setup", String::new())); }
        if !deployed(p, Provider::Braintree) { v.push((g, "Firebase functions not deployed for Braintree payments.".into())); }
    }
    if enabled(p, Provider::RevenueCat) {
        let g = "RevenueCat Config";
        if ["revenuecat.apple", "revenuecat.google", "revenuecat.web_billing"].iter().all(|k| get(p, k, "").trim().is_empty()) {
            v.push((g, "At least one RevenueCat API key must be set (App Store Key for iOS/macOS, Play Store Key for Android, or Web Billing Key for Web).".into()));
        }
        let link = get(p, "revenuecat.web_paywall", "");
        if !link.trim().is_empty() && !paywall_valid(&link) { v.push((g, "Invalid web paywall link for RevenueCat: paste the link or its id.".into())); }
    }
    if enabled(p, Provider::Razorpay) {
        let prod = production(p, Provider::Razorpay);
        let mode = if prod { "Production" } else { "Test" };
        let g = "Razorpay Config";
        missing(&mut v, g, !mode_value(p, Provider::Razorpay, prod, "key").is_empty(), &format!("{mode} Key ID"), "Razorpay");
        missing(&mut v, g, !mode_value(p, Provider::Razorpay, prod, "secret").is_empty(), &format!("{mode} Key Secret"), "Razorpay");
        missing(&mut v, g, !get(p, "razorpay.business_name", "").trim().is_empty(), "Business Name", "Razorpay");
        if !firebase_auth(p) { v.push((g, "Razorpay payments use cloud functions which require Firebase Auth to be enabled.".into())); }
        if !firebase { v.push(("Firebase Setup", String::new())); }
        if !deployed(p, Provider::Razorpay) { v.push((g, "Firebase functions not deployed for Razorpay payments.".into())); }
    }
    // The Firebase setup's error once, where the first service needing it put it.
    let mut said = false;
    v.retain_mut(|(group, message)| {
        if *group != "Firebase Setup" { return true; }
        if said { return false; }
        said = true;
        *message = "Project uses Payments require Firebase but Firebase config files are not uploaded.".into();
        true
    });
    v
}

// ------------------------------------------------------------------------------------------------ the export

fn dart(s: &str) -> String { crate::codegen::state_literal(crate::model::VarType::String, s) }
fn js(s: &str) -> String { serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into()) }

/// The packages the services turned on add to pubspec.yaml: (name, version, why).
pub fn packages(p: &Project) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = vec![];
    if enabled(p, Provider::Stripe) { v.push(("flutter_stripe", "11.5.0", "Stripe")); }
    if enabled(p, Provider::Braintree) { v.push(("flutter_braintree", "git https://github.com/adlyyy4/flutter-braintree.git e7a543415b100be98b4ac19c964e6d29b69e5464", "Braintree")); }
    if enabled(p, Provider::Razorpay) { v.push(("razorpay_flutter", "1.4.0", "Razorpay")); }
    if enabled(p, Provider::RevenueCat) { v.push(("purchases_flutter", "10.2.3", "RevenueCat")); }
    v
}

/// The lines `main()` runs for the services turned on (Stripe's settings), and their imports.
pub fn main_init(p: &Project) -> Option<(String, String)> {
    if !enabled(p, Provider::Stripe) { return None; }
    Some(("import 'backend/stripe/payment_manager.dart';\n".into(), "  await initializeStripe();\n".into()))
}

/// Stripe's file: the publishable key of the mode chosen, the merchant, `initializeStripe()` and, when the project has
/// Firebase for its Cloud Function, `processStripePayment()`.
pub fn stripe_dart(p: &Project, with_payment: bool) -> String {
    let prod = production(p, Provider::Stripe);
    let country = get(p, "stripe.country", "").trim().to_uppercase();
    let country = if country_valid(&country) { country } else { String::new() };
    let apple = get(p, "stripe.apple_merchant_id", "");
    let apple = if apple_merchant_valid(&apple) { apple.trim().to_string() } else { String::new() };
    let mut t = String::new();
    t.push_str("import 'package:flutter/foundation.dart' show kIsWeb;\n");
    if with_payment { t.push_str("import 'package:flutter/material.dart';\n"); }
    t.push_str("import 'package:flutter_stripe/flutter_stripe.dart';\n");
    if with_payment { t.push_str("\nimport '../cloud_functions/cloud_functions.dart';\n"); }
    t.push_str(&format!("\n/// Settings › Stripe › Production mode.\nconst bool _isProd = {prod};\n\n// Settings › Stripe: the publishable key of the mode chosen and the merchant.\nconst _kStripePublishableKey = {};\nconst _kMerchantDisplayName = {};\nconst _kMerchantCountryCode = {};\nconst _kAppleMerchantId = {};\n\n",
        dart(&mode_value(p, Provider::Stripe, prod, "publishable")), dart(get(p, "stripe.merchant", "").trim()), dart(&country), dart(&apple)));
    t.push_str("String stripePublishableKey() => _kStripePublishableKey;\nString stripeMerchantDisplayName() => _kMerchantDisplayName;\nString stripeMerchantCountryCode() => _kMerchantCountryCode;\nbool get stripeLiveMode => _isProd;\n\n");
    t.push_str("/// Called by main() before the app starts.\nFuture initializeStripe() async {\n  if (kIsWeb || _kStripePublishableKey.isEmpty) {\n    return;\n  }\n  Stripe.publishableKey = _kStripePublishableKey;\n  if (_kAppleMerchantId.isNotEmpty) {\n    Stripe.merchantIdentifier = _kAppleMerchantId;\n  }\n  await Stripe.instance.applySettings();\n}\n");
    if with_payment {
        t.push_str(r#"
class StripePaymentResponse {
  const StripePaymentResponse({this.paymentId, this.errorMessage});
  final String? paymentId;
  final String? errorMessage;
}

/// The project's initStripePayment Cloud Function (functions/stripe.js) makes the payment intent, the payment sheet
/// collects the payment.
Future<StripePaymentResponse> processStripePayment(
  BuildContext context, {
  required num amount,
  required String currency,
  required String customerEmail,
  String customerName = '',
  String description = '',
  bool allowGooglePay = false,
  bool allowApplePay = false,
  ThemeMode themeStyle = ThemeMode.system,
  Color? buttonColor,
  Color? buttonTextColor,
}) async {
  if (kIsWeb) {
    return const StripePaymentResponse(errorMessage: 'Stripe payments are not supported on the web in this app.');
  }
  try {
    await initializeStripe();
    final response = await makeCloudCall(
      _isProd ? 'initStripePayment' : 'initStripeTestPayment',
      {
        'amount': amount.round(),
        'currency': currency,
        'email': customerEmail,
        'name': customerName,
        'description': description,
      },
    );
    if (response['success'] != true) {
      return StripePaymentResponse(errorMessage: (response['error'] ?? 'Unable to start the payment.').toString());
    }
    final wallets = _kMerchantCountryCode.isNotEmpty;
    await Stripe.instance.initPaymentSheet(
      paymentSheetParameters: SetupPaymentSheetParameters(
        paymentIntentClientSecret: response['paymentIntent'] as String,
        customerEphemeralKeySecret: response['ephemeralKey'] as String,
        customerId: response['customer'] as String,
        merchantDisplayName: _kMerchantDisplayName,
        googlePay: allowGooglePay && wallets ? PaymentSheetGooglePay(merchantCountryCode: _kMerchantCountryCode, currencyCode: currency, testEnv: !_isProd) : null,
        applePay: allowApplePay && wallets && _kAppleMerchantId.isNotEmpty ? const PaymentSheetApplePay(merchantCountryCode: _kMerchantCountryCode) : null,
        style: themeStyle,
      ),
    );
    await Stripe.instance.presentPaymentSheet();
    return StripePaymentResponse(paymentId: response['paymentId'] as String?);
  } on StripeException catch (e) {
    return StripePaymentResponse(errorMessage: e.error.localizedMessage ?? e.error.message);
  } catch (e) {
    return StripePaymentResponse(errorMessage: '$e');
  }
}
"#);
    }
    t
}

/// Stripe's Cloud Functions with the secret key of each mode.
pub fn stripe_js(p: &Project, template: &str) -> String {
    template.replace("const kStripeSecretKey = SECRET_KEY;\n\nconst secretKey = () => kStripeSecretKey;",
        &format!("const kStripeTestSecretKey = {};\nconst kStripeProdSecretKey = {};\n\nconst secretKey = (isProd) => (isProd ? kStripeProdSecretKey : kStripeTestSecretKey);",
            js(&mode_value(p, Provider::Stripe, false, "secret")), js(&mode_value(p, Provider::Stripe, true, "secret"))))
}

/// Braintree's file: the tokenization key and merchant IDs of the mode chosen.
pub fn braintree_dart(p: &Project, template: &str) -> String {
    let prod = production(p, Provider::Braintree);
    let m = mode_name(Provider::Braintree, prod);
    let valid = |field: &str| { let v = get(p, &format!("braintree.{m}.{field}"), ""); if field_error(field, &v).is_none() { v.trim().to_string() } else { String::new() } };
    template.replace("final _isProd = PROD;", &format!("const bool _isProd = {prod};"))
        .replace("const _kTokenizationKey = TOKENIZATION_KEY;\n\nString braintreeClientToken() => _kTokenizationKey;",
            &format!("const _kTokenizationKey = {};\nconst _kAppleMerchantId = {};\nconst _kGoogleMerchantId = {};\n\nString braintreeClientToken() => _kTokenizationKey;\nString braintreeAppleMerchantId() => _kAppleMerchantId;\nString braintreeGoogleMerchantId() => _kGoogleMerchantId;",
                dart(&mode_value(p, Provider::Braintree, prod, "tokenization")), dart(&valid("apple_merchant_id")), dart(&valid("google_merchant_id"))))
}

/// Braintree's Cloud Functions with the credentials of each mode, the gateway of the mode asked.
pub fn braintree_js(p: &Project, template: &str) -> String {
    let creds = |prod: bool| format!("{{ merchantId: {}, publicKey: {}, privateKey: {} }}",
        js(&mode_value(p, Provider::Braintree, prod, "merchant")), js(&mode_value(p, Provider::Braintree, prod, "public_key")), js(&mode_value(p, Provider::Braintree, prod, "private_key")));
    template.replace("const kMerchantId = MERCHANT_ID;\nconst kPublicKey = PUBLIC_KEY;\nconst kPrivateKey = PRIVATE_KEY;",
            &format!("const kSandbox = {};\nconst kProduction = {};", creds(false), creds(true)))
        .replace("    environment: IS_PROD ? braintree.Environment.Production : braintree.Environment.Sandbox,\n    merchantId: kMerchantId,\n    publicKey: kPublicKey,\n    privateKey: kPrivateKey,",
            "    environment: isProd ? braintree.Environment.Production : braintree.Environment.Sandbox,\n    ...(isProd ? kProduction : kSandbox),")
}

/// Razorpay's file: the key id of the mode chosen and the business name the checkout shows.
pub fn razorpay_dart(p: &Project, template: &str) -> String {
    template.replace("const _kRazorpayKeyId = KEY_ID;", &format!("const _kRazorpayKeyId = {};\nconst _kBusinessName = {};\nconst bool _isProd = {};\n\nbool get razorpayLiveMode => _isProd;",
            dart(&active(p, Provider::Razorpay, "key")), dart(get(p, "razorpay.business_name", "").trim()), production(p, Provider::Razorpay)))
        .replace("    'key': _kRazorpayKeyId,\n", "    'key': _kRazorpayKeyId,\n    if (_kBusinessName.isNotEmpty) 'name': _kBusinessName,\n")
}

/// Razorpay's Cloud Function: the key and secret of each mode, to verify a payment's signature on the server.
pub fn razorpay_js(p: &Project) -> String {
    format!(r#"const functions = require("firebase-functions/v1");
const crypto = require("crypto");

// Credentials (Settings › Razorpay), the secret of each mode.
const kTestKeySecret = {};
const kProdKeySecret = {};

/**
 * Checks a Razorpay payment's signature with the key secret of the mode used.
 */
exports.verifyRazorpayPayment = functions.https.onCall(async (data, context) => {{
  if (!context.auth) {{
    return "Unauthenticated calls are not allowed.";
  }}
  const secret = data.isProd ? kProdKeySecret : kTestKeySecret;
  const expected = crypto
    .createHmac("sha256", secret)
    .update(`${{data.orderId}}|${{data.paymentId}}`)
    .digest("hex");
  return {{ valid: expected === data.signature }};
}});
"#, js(&mode_value(p, Provider::Razorpay, false, "secret")), js(&mode_value(p, Provider::Razorpay, true, "secret")))
}

/// RevenueCat's initialisation in the variable services: its key per platform, its logs, when its data loads.
pub fn revenuecat_init(p: &Project) -> String {
    let key = |k: &str| dart(get(p, k, "").trim());
    let debug = get(p, "revenuecat.debug", "false") == "true";
    let on_launch = get(p, "revenuecat.load_on_launch", "true") == "true";
    let mut t = String::new();
    t.push_str("    try {\n");
    t.push_str(&format!("      final apiKey = kIsWeb ? {} : (defaultTargetPlatform == TargetPlatform.iOS || defaultTargetPlatform == TargetPlatform.macOS) ? {} : defaultTargetPlatform == TargetPlatform.android ? {} : '';\n",
        key("revenuecat.web_billing"), key("revenuecat.apple"), key("revenuecat.google")));
    t.push_str("      if (apiKey.isNotEmpty) {\n");
    if debug { t.push_str("        await Purchases.setLogLevel(LogLevel.debug);\n"); }
    t.push_str("        await Purchases.configure(PurchasesConfiguration(apiKey));\n        Purchases.addCustomerInfoUpdateListener(_customer);\n");
    // « Load data after app launch »: on, the app starts at once and the plans load behind it; off, they are there on
    // the first screen.
    t.push_str(if on_launch { "        unawaited(refreshRevenue().catchError((Object error) => debugPrint('RevenueCat data unavailable: $error')));\n" } else { "        await refreshRevenue();\n" });
    t.push_str("      }\n    } catch (error) { debugPrint('RevenueCat initialization failed: $error'); }\n");
    t
}

/// RevenueCat's web paywall, for the app to open.
pub fn revenuecat_paywall(p: &Project) -> Option<String> {
    let link = get(p, "revenuecat.web_paywall", "");
    paywall_valid(&link).then(|| paywall_url(&link))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(settings: &[(&str, &str)]) -> Project {
        let mut p = crate::settings_parity::start_project("mytesta");
        for (k, v) in settings { p.settings.insert((*k).into(), (*v).into()); }
        p
    }
    fn messages(p: &Project) -> Vec<String> { issues(p).into_iter().map(|(_, m)| m).collect() }

    #[test]
    fn stripe_issues_follow_the_mode_and_the_fields() {
        let mut p = project(&[("stripe.enabled", "true")]);
        assert_eq!(messages(&p), [
            "Missing Test Publishable Key for Stripe Payments", "Missing Test Secret Key for Stripe Payments",
            "Missing merchant display name for Stripe Payments", "Missing merchant country code for Stripe Payments",
            "Stripe payments use cloud functions which require Firebase Auth to be enabled.",
            "Project uses Payments require Firebase but Firebase config files are not uploaded.",
            "Firebase functions not deployed for Stripe payments."]);
        for (k, v) in [("stripe.test.publishable", "pk_test_fake"), ("stripe.test.secret", "sk_test_fake"), ("stripe.merchant", "Test Shop"), ("stripe.country", "us")] { set(&mut p, k, v); }
        assert_eq!(messages(&p).len(), 3);
        set_production(&mut p, Provider::Stripe, true);
        assert_eq!(get(&p, "stripe.test_mode", ""), "false");
        assert_eq!(&messages(&p)[..2], ["Missing Production Publishable Key for Stripe Payments", "Missing Production Secret Key for Stripe Payments"]);
        set(&mut p, "stripe.country", "zz1");
        assert!(messages(&p).iter().any(|m| m.starts_with("Invalid merchant country code")));
        set(&mut p, "stripe.enabled", "false");
        assert!(messages(&p).is_empty());
        // Off keeps every value.
        assert_eq!(get(&p, "stripe.test.publishable", ""), "pk_test_fake");
    }

    #[test]
    fn braintree_razorpay_and_revenuecat_issues() {
        let p = project(&[("braintree.enabled", "true")]);
        assert_eq!(messages(&p), ["Missing Test Merchant ID for Braintree Payments", "Missing Test Tokenization Key for Braintree Payments",
            "Missing Test Public Key for Braintree Payments", "Missing Test Private Key for Braintree Payments",
            "Project uses Payments require Firebase but Firebase config files are not uploaded.", "Firebase functions not deployed for Braintree payments."]);
        let p = project(&[("braintree.enabled", "true"), ("braintree.production", "true"), ("braintree.sandbox.merchant", "m")]);
        assert_eq!(messages(&p)[0], "Missing Production Merchant ID for Braintree Payments");
        let p = project(&[("razorpay.enabled", "true")]);
        assert_eq!(messages(&p), ["Missing Test Key ID for Razorpay Payments", "Missing Test Key Secret for Razorpay Payments",
            "Missing Business Name for Razorpay Payments", "Razorpay payments use cloud functions which require Firebase Auth to be enabled.",
            "Project uses Payments require Firebase but Firebase config files are not uploaded.", "Firebase functions not deployed for Razorpay payments."]);
        let p = project(&[("revenuecat.enabled", "true")]);
        assert_eq!(messages(&p), ["At least one RevenueCat API key must be set (App Store Key for iOS/macOS, Play Store Key for Android, or Web Billing Key for Web)."]);
        let p = project(&[("revenuecat.enabled", "true"), ("revenuecat.web_billing", "rcb_fake")]);
        assert!(messages(&p).is_empty());
        // Two services: the Firebase setup's error once.
        let p = project(&[("stripe.enabled", "true"), ("razorpay.enabled", "true")]);
        assert_eq!(messages(&p).iter().filter(|m| m.starts_with("Project uses Payments")).count(), 1);
    }

    /// The project the export check compiles (`flutter analyze` on `fullapp --export … --project` of it): every action of
    /// the payments (crate::online_actions' sample) with each setting of the four pages and of Dynamic Links set,
    /// production mode for Stripe and Braintree, test mode for Razorpay.
    pub fn sample() -> Project {
        let mut p = crate::online_actions::sample_project();
        for (k, v) in [
            ("stripe.test_mode", "false"), ("stripe.test.publishable", "pk_test_fake"), ("stripe.test.secret", "sk_test_fake"),
            ("stripe.production.publishable", "pk_live_fake"), ("stripe.production.secret", "sk_live_fake"), ("stripe.merchant", "Test Shop"),
            ("stripe.country", "fr"), ("stripe.apple_merchant_id", "merchant.com.mycompany.test"),
            ("braintree.production", "true"), ("braintree.sandbox.tokenization", "sandbox_tok"), ("braintree.sandbox.merchant", "sandbox_merchant"),
            ("braintree.production.merchant", "prod_merchant"), ("braintree.production.tokenization", "production_tok"), ("braintree.production.public_key", "prod_public"),
            ("braintree.production.private_key", "prod_private"), ("braintree.production.google_merchant_id", "BCR2DN4TXXXX"),
            ("razorpay.test.key", "rzp_test_fake"), ("razorpay.test.secret", "fake_test_secret"), ("razorpay.production.key", "rzp_live_fake"),
            ("razorpay.production.secret", "fake_live_secret"), ("razorpay.business_name", "Test Business"),
            ("revenuecat.debug", "true"), ("revenuecat.load_on_launch", "false"), ("revenuecat.web_billing", "rcb_fake"), ("revenuecat.web_paywall", "abc123"),
            ("dl.enabled", "true"), ("dl.domain", "links.example.com"), ("dl.team_id", "ABCDE12345"),
        ] { set(&mut p, k, v); }
        set(&mut p, "dl.android_sha256", vec!["AB"; 32].join(":"));
        // A page whose parameters a link gives (`/DetailPage?count=3&…`), one of each type a link converts.
        let mut detail = crate::model::Page::new("DetailPage");
        detail.id = 9700;
        use crate::model::{VarType, Variable};
        for (name, ty, list) in [("count", VarType::Integer, false), ("label", VarType::String, false), ("price", VarType::Double, false), ("ok", VarType::Boolean, false),
            ("when", VarType::DateTime, false), ("tint", VarType::Color, false), ("tags", VarType::String, true), ("scores", VarType::Integer, true), ("record", VarType::DataType, false)] {
            detail.params.push(Variable { is_list: list, ..Variable::new(name, ty, "") });
        }
        p.pages.push(detail);
        crate::dynamic_links_page::add_link(&mut p, &crate::dynamic_links_page::Link { name: "Promo".into(), page: "DetailPage".into(),
            params: vec![("count".into(), "3".into()), ("label".into(), "Spring sale".into()), ("tags".into(), "a".into())] });
        p
    }

    #[test]
    #[ignore = "writes the sample project for the Flutter build check (FULLAPP_SAMPLE_OUT=<file.json>)"]
    fn write_payments_sample() {
        let out = std::env::var("FULLAPP_SAMPLE_OUT").expect("FULLAPP_SAMPLE_OUT");
        std::fs::write(out, crate::model::project_to_json(&sample())).unwrap();
    }

    /// The services turned on without an action using them (the files and main()'s initialisation alone), Stripe in test
    /// mode, RevenueCat loading after launch: FULLAPP_SAMPLE_OUT=<file.json>.
    #[test]
    #[ignore = "writes the second sample project for the Flutter build check (FULLAPP_SAMPLE_OUT=<file.json>)"]
    fn write_payments_sample_without_actions() {
        let out = std::env::var("FULLAPP_SAMPLE_OUT").expect("FULLAPP_SAMPLE_OUT");
        let p = project(&[("stripe.enabled", "true"), ("stripe.test.publishable", "pk_test_fake"), ("stripe.country", "us"),
            ("revenuecat.enabled", "true"), ("revenuecat.apple", "appl_fake"), ("revenuecat.google", "goog_fake"),
            ("braintree.enabled", "true"), ("razorpay.enabled", "true"), ("dl.enabled", "true"), ("dl.domain", "links.example.com")]);
        std::fs::write(out, crate::model::project_to_json(&p)).unwrap();
    }

    #[test]
    fn the_export_follows_the_settings() {
        let p = sample();
        let files = crate::codegen::all_files(&p);
        let file = |path: &str| files.iter().find(|f| f.path == path).unwrap_or_else(|| panic!("{path}")).text.clone();
        // Stripe: production mode's publishable key, the merchant, both secrets in the function, main() initialises it.
        let stripe = file("lib/backend/stripe/payment_manager.dart");
        assert!(stripe.contains("const bool _isProd = true;") && stripe.contains("'pk_live_fake'") && !stripe.contains("pk_test_fake") && stripe.contains("'FR'") && stripe.contains("'Test Shop'"), "{stripe}");
        let js = file("functions/stripe.js");
        assert!(js.contains("\"sk_test_fake\"") && js.contains("\"sk_live_fake\"") && js.contains("isProd ? kStripeProdSecretKey"), "{js}");
        let main = file("lib/main.dart");
        assert!(main.contains("await initializeStripe();") && main.contains("import 'backend/stripe/payment_manager.dart';"));
        let pubspec = file("pubspec.yaml");
        for package in ["flutter_stripe", "flutter_braintree", "razorpay_flutter", "purchases_flutter"] { assert!(pubspec.contains(package), "{package}"); }
        // Braintree: production's tokenization key, each mode's credentials in the function.
        let braintree = file("lib/backend/braintree/payment_manager.dart");
        assert!(braintree.contains("'production_tok'") && braintree.contains("'BCR2DN4TXXXX'") && braintree.contains("const bool _isProd = true;"), "{braintree}");
        let js = file("functions/braintree.js");
        assert!(js.contains("\"sandbox_merchant\"") && js.contains("\"prod_private\"") && js.contains("...(isProd ? kProduction : kSandbox)") && !js.contains("IS_PROD"), "{js}");
        // Razorpay: test mode's key id, the business name; each secret in its function.
        let razorpay = file("lib/backend/razorpay/razorpay_payment.dart");
        assert!(razorpay.contains("'rzp_test_fake'") && !razorpay.contains("rzp_live_fake") && razorpay.contains("'name': _kBusinessName"), "{razorpay}");
        assert!(file("functions/razorpay.js").contains("\"fake_live_secret\""));
        assert!(file("functions/index.js").contains("require('./razorpay.js')"));
        // RevenueCat: the web key on the web, the debug logs, the plans awaited before the first screen, the paywall.
        let services = files.iter().find(|f| f.path.ends_with("variable_sources.dart")).unwrap().text.clone();
        assert!(services.contains("kIsWeb ? 'rcb_fake'") && services.contains("Purchases.setLogLevel(LogLevel.debug)") && services.contains("        await refreshRevenue();") && services.contains("https://pay.rev.cat/abc123"), "{services}");
        // Dynamic Links: App Links, Universal Links, the domain's files.
        assert!(file("android/app/src/main/AndroidManifest.xml").contains("android:host=\"links.example.com\""));
        assert!(file("ios/Runner/Runner.entitlements").contains("applinks:links.example.com"));
        assert!(file("web/.well-known/assetlinks.json").contains("sha256_cert_fingerprints"));
        // Off: no Stripe file nor initialisation.
        let mut off = crate::settings_parity::start_project("mytesta");
        set(&mut off, "stripe.enabled", "false");
        set(&mut off, "stripe.test.publishable", "pk");
        let files = crate::codegen::all_files(&off);
        assert!(!files.iter().any(|f| f.path.contains("stripe")) && !files.iter().any(|f| f.path == "lib/main.dart" && f.text.contains("initializeStripe")));
        // RevenueCat on with « Load data after app launch »: the app doesn't wait for the plans.
        set(&mut off, "revenuecat.enabled", "true");
        set(&mut off, "revenuecat.apple", "appl_fake");
        let services = crate::codegen::all_files(&off).into_iter().find(|f| f.path.ends_with("variable_sources.dart")).unwrap().text;
        assert!(services.contains("unawaited(refreshRevenue()") && !services.contains("setLogLevel"), "{services}");
    }

    /// A link (Dynamic Links' or App Details' deep link) opens its page with its query's values converted to each
    /// parameter's type.
    #[test]
    fn a_link_with_parameters_opens_its_page_with_their_values() {
        let p = sample();
        let link = &crate::dynamic_links_page::links(&p)[0];
        assert_eq!(crate::dynamic_links_page::link_url(&p, link).unwrap(), "https://links.example.com/DetailPage?count=3&label=Spring%20sale&tags=a");
        let files = crate::codegen::all_files(&p);
        let main = &files.iter().find(|f| f.path == "lib/main.dart").unwrap().text;
        for arg in ["count: RouteArguments.integer(context, 'count')", "label: RouteArguments.string(context, 'label')", "price: RouteArguments.decimal(context, 'price')",
            "ok: RouteArguments.boolean(context, 'ok')", "when: RouteArguments.dateTime(context, 'when')", "tint: RouteArguments.color(context, 'tint')",
            "tags: RouteArguments.list<String>(context, 'tags', RouteArguments.parseString)", "scores: RouteArguments.list<int>(context, 'scores', RouteArguments.parseInteger)",
            "record: RouteArguments.value(context, 'record')"] {
            assert!(main.contains(arg), "{arg}");
        }
        let navigation = files.iter().find(|f| f.text.contains("class RouteArguments")).unwrap();
        assert!(navigation.text.contains("static RouteSettings settingsOf(") && navigation.text.contains("settings = RouteArguments.settingsOf(settings, routes);"));
    }

    #[test]
    fn field_checks() {
        assert!(country_valid("US") && country_valid("fr") && !country_valid("zz1") && !country_valid("UNITED-STATES"));
        assert!(apple_merchant_valid("merchant.fake.test") && !apple_merchant_valid("invalid apple id !!!") && !apple_merchant_valid("merchant."));
        assert!(google_merchant_valid("BCR2DN4TXXXX") && !google_merchant_valid("GOOGLE-MERCHANT-ID-THAT-IS-WAY-TOO-LONG-FOR-ANY-REAL-USE-0123456789"));
        assert!(paywall_valid("https://pay.rev.cat/abc123/") && paywall_valid("abc_123") && !paywall_valid("not a link!!") && !paywall_valid("ftp://x.y"));
        assert_eq!(paywall_url("abc"), "https://pay.rev.cat/abc");
        assert_eq!(field_error("stripe.country", "zz1"), Some("Use the two-letter ISO code of the country, such as US."));
        assert_eq!(field_error("stripe.country", ""), None);
    }

    #[test]
    fn legacy_keys_and_modes() {
        let p = project(&[("stripe.enabled", "true"), ("stripe.publishable", "pk_old")]);
        assert_eq!(active(&p, Provider::Stripe, "publishable"), "pk_old");
        let p = project(&[("braintree.sandbox", "false")]);
        assert!(production(&p, Provider::Braintree));
        let p = project(&[("braintree.sandbox", "false"), ("braintree.production", "false")]);
        assert!(!production(&p, Provider::Braintree));
        let p = project(&[("razorpay.key_id", "rzp_old")]);
        assert_eq!(active(&p, Provider::Razorpay, "key"), "rzp_old");
        let p = project(&[("razorpay.key_id", "rzp_old"), ("razorpay.test.key", "rzp_new")]);
        assert_eq!(active(&p, Provider::Razorpay, "key"), "rzp_new");
    }
}
