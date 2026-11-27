//! IN APP PURCHASES & SUBSCRIPTIONS (Stripe, Braintree, RevenueCat, Razorpay): the settings the pages edit
//! (`payments_page`), the messages the Issues list shows for them (FlutterFlow Studio 7.2.44's own words,
//! evidence/settings-parite-20261121/flutterflow/05-in-app-purchases), the fields' checks, and what they change in the
//! exported app: the packages, `main()`'s initialisation, the keys of the mode chosen (test or production) in the
//! payment files and the Cloud Functions.
//!
//! Turning a service off keeps what was typed (the original wipes every value without warning, and resets
//! RevenueCat's « Load data after app launch »): the settings stay in the project, unused while the service is off.
use crate::core::model::Project;
use crate::core::project_setting::{self as setting, braintree, razorpay, revenuecat, stripe, Flag, Key};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Provider { Stripe, Braintree, RevenueCat, Razorpay }

impl Provider {
    pub fn prefix(self) -> &'static str {
        match self { Provider::Stripe => "stripe", Provider::Braintree => "braintree", Provider::RevenueCat => "revenuecat", Provider::Razorpay => "razorpay" }
    }
    pub fn name(self) -> &'static str {
        match self { Provider::Stripe => "Stripe", Provider::Braintree => "Braintree", Provider::RevenueCat => "RevenueCat", Provider::Razorpay => "Razorpay" }
    }
    pub fn enabled_key(self) -> Flag {
        match self { Provider::Stripe => stripe::ENABLED, Provider::Braintree => braintree::ENABLED, Provider::RevenueCat => revenuecat::ENABLED, Provider::Razorpay => razorpay::ENABLED }
    }
    pub fn deployed_hash_key(self) -> Key {
        match self { Provider::Stripe => stripe::DEPLOYED_HASH, Provider::Braintree => braintree::DEPLOYED_HASH, Provider::RevenueCat => revenuecat::DEPLOYED_HASH, Provider::Razorpay => razorpay::DEPLOYED_HASH }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field { Publishable, Secret, Merchant, Tokenization, PublicKey, PrivateKey, AppleMerchantId, GoogleMerchantId, KeyId }

pub fn enabled(p: &Project, provider: Provider) -> bool { provider.enabled_key().on(p) }

/// « Production mode »: Stripe keeps it as `stripe.test_mode` (test unless set to false); Braintree's older projects
/// said `braintree.sandbox` = false for production.
pub fn production(p: &Project, provider: Provider) -> bool {
    match provider {
        Provider::Stripe => stripe::TEST_MODE.str(p) == "false",
        Provider::Braintree => match braintree::PRODUCTION.raw(p) {
            Some(v) => v == "true",
            None => braintree::SANDBOX.raw(p).is_some_and(|v| v == "false"),
        },
        Provider::Razorpay => razorpay::PRODUCTION.on(p),
        Provider::RevenueCat => true,
    }
}

pub fn set_production(p: &mut Project, provider: Provider, on: bool) {
    match provider {
        Provider::Stripe => stripe::TEST_MODE.set(p, !on),
        Provider::Braintree => braintree::PRODUCTION.set(p, on),
        Provider::Razorpay => razorpay::PRODUCTION.set(p, on),
        Provider::RevenueCat => {}
    }
}

pub fn mode_key(provider: Provider, production: bool, field: Field) -> Option<Key> {
    Some(match (provider, production, field) {
        (Provider::Stripe, false, Field::Publishable) => stripe::TEST_PUBLISHABLE,
        (Provider::Stripe, true, Field::Publishable) => stripe::PRODUCTION_PUBLISHABLE,
        (Provider::Stripe, false, Field::Secret) => stripe::TEST_SECRET,
        (Provider::Stripe, true, Field::Secret) => stripe::PRODUCTION_SECRET,
        (Provider::Braintree, false, Field::Merchant) => braintree::SANDBOX_MERCHANT,
        (Provider::Braintree, true, Field::Merchant) => braintree::PRODUCTION_MERCHANT,
        (Provider::Braintree, false, Field::Tokenization) => braintree::SANDBOX_TOKENIZATION,
        (Provider::Braintree, true, Field::Tokenization) => braintree::PRODUCTION_TOKENIZATION,
        (Provider::Braintree, false, Field::PublicKey) => braintree::SANDBOX_PUBLIC_KEY,
        (Provider::Braintree, true, Field::PublicKey) => braintree::PRODUCTION_PUBLIC_KEY,
        (Provider::Braintree, false, Field::PrivateKey) => braintree::SANDBOX_PRIVATE_KEY,
        (Provider::Braintree, true, Field::PrivateKey) => braintree::PRODUCTION_PRIVATE_KEY,
        (Provider::Braintree, false, Field::AppleMerchantId) => braintree::SANDBOX_APPLE_MERCHANT_ID,
        (Provider::Braintree, true, Field::AppleMerchantId) => braintree::PRODUCTION_APPLE_MERCHANT_ID,
        (Provider::Braintree, false, Field::GoogleMerchantId) => braintree::SANDBOX_GOOGLE_MERCHANT_ID,
        (Provider::Braintree, true, Field::GoogleMerchantId) => braintree::PRODUCTION_GOOGLE_MERCHANT_ID,
        (Provider::Razorpay, false, Field::KeyId) => razorpay::TEST_KEY,
        (Provider::Razorpay, true, Field::KeyId) => razorpay::PRODUCTION_KEY,
        (Provider::Razorpay, false, Field::Secret) => razorpay::TEST_SECRET,
        (Provider::Razorpay, true, Field::Secret) => razorpay::PRODUCTION_SECRET,
        _ => return None,
    })
}

/// A key of a mode (`stripe.test.publishable`); a project made before the two modes kept one key of the mode it was in
/// (`stripe.publishable`, `braintree.merchant_id`, `razorpay.key_id`), read when the mode's own is empty.
pub fn mode_value(p: &Project, provider: Provider, production: bool, field: Field) -> String {
    let own = mode_key(provider, production, field).map_or_else(String::new, |k| k.get(p));
    if !own.trim().is_empty() || self::production(p, provider) != production { return own.trim().to_string(); }
    let legacy: Vec<Key> = match (provider, field) {
        (Provider::Stripe, Field::Publishable) => vec![stripe::PUBLISHABLE],
        (Provider::Stripe, Field::Secret) => vec![stripe::SECRET],
        (Provider::Braintree, Field::Merchant) => vec![braintree::MERCHANT, braintree::MERCHANT_ID],
        (Provider::Braintree, Field::Tokenization) => vec![braintree::TOKENIZATION, braintree::TOKENIZATION_KEY],
        (Provider::Braintree, Field::PublicKey) => vec![braintree::PUBLIC_KEY],
        (Provider::Braintree, Field::PrivateKey) => vec![braintree::PRIVATE_KEY],
        (Provider::Razorpay, Field::KeyId) => vec![razorpay::KEY, razorpay::KEY_ID],
        (Provider::Razorpay, Field::Secret) => vec![razorpay::SECRET],
        _ => return own,
    };
    legacy.iter().map(|k| k.str(p).trim().to_string()).find(|v| !v.is_empty()).unwrap_or_default()
}

/// The value of the mode chosen.
pub fn active(p: &Project, provider: Provider, field: Field) -> String { mode_value(p, provider, production(p, provider), field) }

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
pub fn field_error(key: &Key, value: &str) -> Option<&'static str> {
    let v = value.trim();
    if v.is_empty() { return None; }
    let name = key.name();
    if name == stripe::COUNTRY.name() && !country_valid(v) { return Some("Use the two-letter ISO code of the country, such as US."); }
    if name.ends_with("apple_merchant_id") && !apple_merchant_valid(v) { return Some("An Apple merchant ID starts with merchant. (merchant.com.example)."); }
    if name.ends_with("google_merchant_id") && !google_merchant_valid(v) { return Some("A Google merchant ID has only letters and digits."); }
    if name == revenuecat::WEB_PAYWALL.name() && !paywall_valid(v) { return Some("Paste the paywall's link (https://…) or its id."); }
    None
}

/// The settings each service's deployed functions depend on: a deployment is current while they are unchanged.
fn deployed_keys(provider: Provider) -> Vec<Key> {
    match provider {
        Provider::Stripe => vec![stripe::TEST_SECRET, stripe::PRODUCTION_SECRET],
        Provider::Braintree => vec![braintree::SANDBOX_MERCHANT, braintree::SANDBOX_PUBLIC_KEY, braintree::SANDBOX_PRIVATE_KEY, braintree::PRODUCTION_MERCHANT, braintree::PRODUCTION_PUBLIC_KEY, braintree::PRODUCTION_PRIVATE_KEY],
        Provider::Razorpay => vec![razorpay::TEST_KEY, razorpay::TEST_SECRET, razorpay::PRODUCTION_KEY, razorpay::PRODUCTION_SECRET],
        Provider::RevenueCat => vec![],
    }
}

pub fn deployment_hash(p: &Project, provider: Provider) -> String {
    use sha1::{Digest, Sha1};
    let input: String = deployed_keys(provider).iter().map(|k| k.str(p).trim().to_string()).collect();
    format!("{:x}", Sha1::digest(input.as_bytes()))
}

/// The Cloud Functions were deployed with the keys the project has now.
pub fn deployed(p: &Project, provider: Provider) -> bool {
    let saved = provider.deployed_hash_key().get(p);
    !saved.is_empty() && saved == deployment_hash(p, provider)
}

fn firebase_auth(p: &Project) -> bool { setting::auth::ENABLED.on(p) && setting::auth::TYPE.str(p) == "Firebase Auth" }

/// The Issues list's errors, in the original's order (Stripe's, Braintree's, RevenueCat's, Razorpay's; the Firebase
/// setup's once): (group, message).
pub fn issues(p: &Project) -> Vec<(&'static str, String)> {
    let mut v: Vec<(&'static str, String)> = vec![];
    let firebase = crate::setting::project_setup::firebase::export::connected(p);
    let missing = |v: &mut Vec<(&'static str, String)>, group: &'static str, ok: bool, what: &str, service: &str| {
        if !ok { v.push((group, format!("Missing {what} for {service} Payments"))); }
    };
    if enabled(p, Provider::Stripe) {
        let prod = production(p, Provider::Stripe);
        let mode = if prod { "Production" } else { "Test" };
        let g = "Stripe Config";
        missing(&mut v, g, !mode_value(p, Provider::Stripe, prod, Field::Publishable).is_empty(), &format!("{mode} Publishable Key"), "Stripe");
        missing(&mut v, g, !mode_value(p, Provider::Stripe, prod, Field::Secret).is_empty(), &format!("{mode} Secret Key"), "Stripe");
        missing(&mut v, g, !stripe::MERCHANT.is_blank(p), "merchant display name", "Stripe");
        let country = stripe::COUNTRY.get(p);
        missing(&mut v, g, !country.trim().is_empty(), "merchant country code", "Stripe");
        if !country.trim().is_empty() && !country_valid(&country) { v.push((g, "Invalid merchant country code for Stripe Payments: use a two-letter ISO code such as US.".into())); }
        let apple = stripe::APPLE_MERCHANT_ID.get(p);
        if !apple.trim().is_empty() && !apple_merchant_valid(&apple) { v.push((g, "Invalid Apple merchant ID for Stripe Payments.".into())); }
        if !firebase_auth(p) { v.push((g, "Stripe payments use cloud functions which require Firebase Auth to be enabled.".into())); }
        if !firebase { v.push(("Firebase Setup", String::new())); }
        if !deployed(p, Provider::Stripe) { v.push((g, "Firebase functions not deployed for Stripe payments.".into())); }
    }
    if enabled(p, Provider::Braintree) {
        let prod = production(p, Provider::Braintree);
        let mode = if prod { "Production" } else { "Test" };
        let g = "Braintree Config";
        for (field, what) in [(Field::Merchant, "Merchant ID"), (Field::Tokenization, "Tokenization Key"), (Field::PublicKey, "Public Key"), (Field::PrivateKey, "Private Key")] {
            missing(&mut v, g, !mode_value(p, Provider::Braintree, prod, field).is_empty(), &format!("{mode} {what}"), "Braintree");
        }
        for (field, name) in [(Field::AppleMerchantId, "Apple"), (Field::GoogleMerchantId, "Google")] {
            let Some(key) = mode_key(Provider::Braintree, prod, field) else { continue };
            if field_error(&key, &key.get(p)).is_some() { v.push((g, format!("Invalid {name} merchant ID for Braintree Payments."))); }
        }
        if !firebase { v.push(("Firebase Setup", String::new())); }
        if !deployed(p, Provider::Braintree) { v.push((g, "Firebase functions not deployed for Braintree payments.".into())); }
    }
    if enabled(p, Provider::RevenueCat) {
        let g = "RevenueCat Config";
        if [revenuecat::APPLE, revenuecat::GOOGLE, revenuecat::WEB_BILLING].iter().all(|k| k.is_blank(p)) {
            v.push((g, "At least one RevenueCat API key must be set (App Store Key for iOS/macOS, Play Store Key for Android, or Web Billing Key for Web).".into()));
        }
        let link = revenuecat::WEB_PAYWALL.get(p);
        if !link.trim().is_empty() && !paywall_valid(&link) { v.push((g, "Invalid web paywall link for RevenueCat: paste the link or its id.".into())); }
    }
    if enabled(p, Provider::Razorpay) {
        let prod = production(p, Provider::Razorpay);
        let mode = if prod { "Production" } else { "Test" };
        let g = "Razorpay Config";
        missing(&mut v, g, !mode_value(p, Provider::Razorpay, prod, Field::KeyId).is_empty(), &format!("{mode} Key ID"), "Razorpay");
        missing(&mut v, g, !mode_value(p, Provider::Razorpay, prod, Field::Secret).is_empty(), &format!("{mode} Key Secret"), "Razorpay");
        missing(&mut v, g, !razorpay::BUSINESS_NAME.is_blank(p), "Business Name", "Razorpay");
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

fn dart(s: &str) -> String { crate::export::codegen::state_literal(crate::core::model::VarType::String, s) }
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
    let country = stripe::COUNTRY.str(p).trim().to_uppercase();
    let country = if country_valid(&country) { country } else { String::new() };
    let apple = stripe::APPLE_MERCHANT_ID.get(p);
    let apple = if apple_merchant_valid(&apple) { apple.trim().to_string() } else { String::new() };
    let mut t = String::new();
    t.push_str("import 'package:flutter/foundation.dart' show kIsWeb;\n");
    if with_payment { t.push_str("import 'package:flutter/material.dart';\n"); }
    t.push_str("import 'package:flutter_stripe/flutter_stripe.dart';\n");
    if with_payment { t.push_str("\nimport '../cloud_functions/cloud_functions.dart';\n"); }
    t.push_str(&format!("\n/// Settings › Stripe › Production mode.\nconst bool _isProd = {prod};\n\n// Settings › Stripe: the publishable key of the mode chosen and the merchant.\nconst _kStripePublishableKey = {};\nconst _kMerchantDisplayName = {};\nconst _kMerchantCountryCode = {};\nconst _kAppleMerchantId = {};\n\n",
        dart(&mode_value(p, Provider::Stripe, prod, Field::Publishable)), dart(stripe::MERCHANT.str(p).trim()), dart(&country), dart(&apple)));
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
            js(&mode_value(p, Provider::Stripe, false, Field::Secret)), js(&mode_value(p, Provider::Stripe, true, Field::Secret))))
}

/// Braintree's file: the tokenization key and merchant IDs of the mode chosen.
pub fn braintree_dart(p: &Project, template: &str) -> String {
    let prod = production(p, Provider::Braintree);
    let valid = |field: Field| match mode_key(Provider::Braintree, prod, field) {
        Some(key) => { let v = key.get(p); if field_error(&key, &v).is_none() { v.trim().to_string() } else { String::new() } }
        None => String::new(),
    };
    template.replace("final _isProd = PROD;", &format!("const bool _isProd = {prod};"))
        .replace("const _kTokenizationKey = TOKENIZATION_KEY;\n\nString braintreeClientToken() => _kTokenizationKey;",
            &format!("const _kTokenizationKey = {};\nconst _kAppleMerchantId = {};\nconst _kGoogleMerchantId = {};\n\nString braintreeClientToken() => _kTokenizationKey;\nString braintreeAppleMerchantId() => _kAppleMerchantId;\nString braintreeGoogleMerchantId() => _kGoogleMerchantId;",
                dart(&mode_value(p, Provider::Braintree, prod, Field::Tokenization)), dart(&valid(Field::AppleMerchantId)), dart(&valid(Field::GoogleMerchantId))))
}

/// Braintree's Cloud Functions with the credentials of each mode, the gateway of the mode asked.
pub fn braintree_js(p: &Project, template: &str) -> String {
    let creds = |prod: bool| format!("{{ merchantId: {}, publicKey: {}, privateKey: {} }}",
        js(&mode_value(p, Provider::Braintree, prod, Field::Merchant)), js(&mode_value(p, Provider::Braintree, prod, Field::PublicKey)), js(&mode_value(p, Provider::Braintree, prod, Field::PrivateKey)));
    template.replace("const kMerchantId = MERCHANT_ID;\nconst kPublicKey = PUBLIC_KEY;\nconst kPrivateKey = PRIVATE_KEY;",
            &format!("const kSandbox = {};\nconst kProduction = {};", creds(false), creds(true)))
        .replace("    environment: IS_PROD ? braintree.Environment.Production : braintree.Environment.Sandbox,\n    merchantId: kMerchantId,\n    publicKey: kPublicKey,\n    privateKey: kPrivateKey,",
            "    environment: isProd ? braintree.Environment.Production : braintree.Environment.Sandbox,\n    ...(isProd ? kProduction : kSandbox),")
}

/// Razorpay's file: the key id of the mode chosen and the business name the checkout shows.
pub fn razorpay_dart(p: &Project, template: &str) -> String {
    template.replace("const _kRazorpayKeyId = KEY_ID;", &format!("const _kRazorpayKeyId = {};\nconst _kBusinessName = {};\nconst bool _isProd = {};\n\nbool get razorpayLiveMode => _isProd;",
            dart(&active(p, Provider::Razorpay, Field::KeyId)), dart(razorpay::BUSINESS_NAME.str(p).trim()), production(p, Provider::Razorpay)))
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
"#, js(&mode_value(p, Provider::Razorpay, false, Field::Secret)), js(&mode_value(p, Provider::Razorpay, true, Field::Secret)))
}

/// RevenueCat's initialisation in the variable services: its key per platform, its logs, when its data loads.
pub fn revenuecat_init(p: &Project) -> String {
    let key = |k: &Key| dart(k.str(p).trim());
    let debug = revenuecat::DEBUG.on(p);
    let on_launch = revenuecat::LOAD_ON_LAUNCH.on(p);
    let mut t = String::new();
    t.push_str("    try {\n");
    t.push_str(&format!("      final apiKey = kIsWeb ? {} : (defaultTargetPlatform == TargetPlatform.iOS || defaultTargetPlatform == TargetPlatform.macOS) ? {} : defaultTargetPlatform == TargetPlatform.android ? {} : '';\n",
        key(&revenuecat::WEB_BILLING), key(&revenuecat::APPLE), key(&revenuecat::GOOGLE)));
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
    let link = revenuecat::WEB_PAYWALL.get(p);
    paywall_valid(&link).then(|| paywall_url(&link))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(settings: &[(&Key, &str)]) -> Project {
        let mut p = crate::gate::settings_parity::start_project("mytesta");
        for (k, v) in settings { k.set(&mut p, *v); }
        p
    }
    fn messages(p: &Project) -> Vec<String> { issues(p).into_iter().map(|(_, m)| m).collect() }

    #[test]
    fn stripe_issues_follow_the_mode_and_the_fields() {
        let mut p = project(&[(&stripe::ENABLED, "true")]);
        assert_eq!(messages(&p), [
            "Missing Test Publishable Key for Stripe Payments", "Missing Test Secret Key for Stripe Payments",
            "Missing merchant display name for Stripe Payments", "Missing merchant country code for Stripe Payments",
            "Stripe payments use cloud functions which require Firebase Auth to be enabled.",
            "Project uses Payments require Firebase but Firebase config files are not uploaded.",
            "Firebase functions not deployed for Stripe payments."]);
        for (k, v) in [(stripe::TEST_PUBLISHABLE, "pk_test_fake"), (stripe::TEST_SECRET, "sk_test_fake"), (stripe::MERCHANT, "Test Shop"), (stripe::COUNTRY, "us")] { k.set(&mut p, v); }
        assert_eq!(messages(&p).len(), 3);
        set_production(&mut p, Provider::Stripe, true);
        assert_eq!(stripe::TEST_MODE.or(&p, ""), "false");
        assert_eq!(&messages(&p)[..2], ["Missing Production Publishable Key for Stripe Payments", "Missing Production Secret Key for Stripe Payments"]);
        stripe::COUNTRY.set(&mut p, "zz1");
        assert!(messages(&p).iter().any(|m| m.starts_with("Invalid merchant country code")));
        stripe::ENABLED.set(&mut p, false);
        assert!(messages(&p).is_empty());
        // Off keeps every value.
        assert_eq!(stripe::TEST_PUBLISHABLE.or(&p, ""), "pk_test_fake");
    }

    #[test]
    fn braintree_razorpay_and_revenuecat_issues() {
        let p = project(&[(&braintree::ENABLED, "true")]);
        assert_eq!(messages(&p), ["Missing Test Merchant ID for Braintree Payments", "Missing Test Tokenization Key for Braintree Payments",
            "Missing Test Public Key for Braintree Payments", "Missing Test Private Key for Braintree Payments",
            "Project uses Payments require Firebase but Firebase config files are not uploaded.", "Firebase functions not deployed for Braintree payments."]);
        let p = project(&[(&braintree::ENABLED, "true"), (&braintree::PRODUCTION, "true"), (&braintree::SANDBOX_MERCHANT, "m")]);
        assert_eq!(messages(&p)[0], "Missing Production Merchant ID for Braintree Payments");
        let p = project(&[(&razorpay::ENABLED, "true")]);
        assert_eq!(messages(&p), ["Missing Test Key ID for Razorpay Payments", "Missing Test Key Secret for Razorpay Payments",
            "Missing Business Name for Razorpay Payments", "Razorpay payments use cloud functions which require Firebase Auth to be enabled.",
            "Project uses Payments require Firebase but Firebase config files are not uploaded.", "Firebase functions not deployed for Razorpay payments."]);
        let p = project(&[(&revenuecat::ENABLED, "true")]);
        assert_eq!(messages(&p), ["At least one RevenueCat API key must be set (App Store Key for iOS/macOS, Play Store Key for Android, or Web Billing Key for Web)."]);
        let p = project(&[(&revenuecat::ENABLED, "true"), (&revenuecat::WEB_BILLING, "rcb_fake")]);
        assert!(messages(&p).is_empty());
        // Two services: the Firebase setup's error once.
        let p = project(&[(&stripe::ENABLED, "true"), (&razorpay::ENABLED, "true")]);
        assert_eq!(messages(&p).iter().filter(|m| m.starts_with("Project uses Payments")).count(), 1);
    }

    /// The project the export check compiles (`flutter analyze` on `fullapp --export … --project` of it): every action of
    /// the payments (crate::online_actions' sample) with each setting of the four pages and of Dynamic Links set,
    /// production mode for Stripe and Braintree, test mode for Razorpay.
    pub fn sample() -> Project {
        let mut p = crate::action::online::sample_project();
        let settings: &[(&Key, &str)] = &[
            (&stripe::TEST_MODE, "false"), (&stripe::TEST_PUBLISHABLE, "pk_test_fake"), (&stripe::TEST_SECRET, "sk_test_fake"),
            (&stripe::PRODUCTION_PUBLISHABLE, "pk_live_fake"), (&stripe::PRODUCTION_SECRET, "sk_live_fake"), (&stripe::MERCHANT, "Test Shop"),
            (&stripe::COUNTRY, "fr"), (&stripe::APPLE_MERCHANT_ID, "merchant.com.mycompany.test"),
            (&braintree::PRODUCTION, "true"), (&braintree::SANDBOX_TOKENIZATION, "sandbox_tok"), (&braintree::SANDBOX_MERCHANT, "sandbox_merchant"),
            (&braintree::PRODUCTION_MERCHANT, "prod_merchant"), (&braintree::PRODUCTION_TOKENIZATION, "production_tok"), (&braintree::PRODUCTION_PUBLIC_KEY, "prod_public"),
            (&braintree::PRODUCTION_PRIVATE_KEY, "prod_private"), (&braintree::PRODUCTION_GOOGLE_MERCHANT_ID, "BCR2DN4TXXXX"),
            (&razorpay::TEST_KEY, "rzp_test_fake"), (&razorpay::TEST_SECRET, "fake_test_secret"), (&razorpay::PRODUCTION_KEY, "rzp_live_fake"),
            (&razorpay::PRODUCTION_SECRET, "fake_live_secret"), (&razorpay::BUSINESS_NAME, "Test Business"),
            (&revenuecat::DEBUG, "true"), (&revenuecat::LOAD_ON_LAUNCH, "false"), (&revenuecat::WEB_BILLING, "rcb_fake"), (&revenuecat::WEB_PAYWALL, "abc123"),
            (&setting::dl::ENABLED, "true"), (&setting::dl::DOMAIN, "links.example.com"), (&setting::dl::TEAM_ID, "ABCDE12345"),
        ];
        for (k, v) in settings { k.set(&mut p, *v); }
        setting::dl::ANDROID_SHA256.set(&mut p, vec!["AB"; 32].join(":"));
        // A page whose parameters a link gives (`/DetailPage?count=3&…`), one of each type a link converts.
        let mut detail = crate::core::model::Page::new("DetailPage");
        detail.id = 9700;
        use crate::core::model::{VarType, Variable};
        for (name, ty, list) in [("count", VarType::Integer, false), ("label", VarType::String, false), ("price", VarType::Double, false), ("ok", VarType::Boolean, false),
            ("when", VarType::DateTime, false), ("tint", VarType::Color, false), ("tags", VarType::String, true), ("scores", VarType::Integer, true), ("record", VarType::DataType, false)] {
            detail.params.push(Variable { is_list: list, ..Variable::new(name, ty, "") });
        }
        p.pages.push(detail);
        crate::setting::project_setup::dynamic_links::add_link(&mut p, &crate::setting::project_setup::dynamic_links::Link { name: "Promo".into(), page: "DetailPage".into(),
            params: vec![("count".into(), "3".into()), ("label".into(), "Spring sale".into()), ("tags".into(), "a".into())] });
        p
    }

    #[test]
    #[ignore = "writes the sample project for the Flutter build check (FULLAPP_SAMPLE_OUT=<file.json>)"]
    fn write_payments_sample() {
        let out = std::env::var("FULLAPP_SAMPLE_OUT").expect("FULLAPP_SAMPLE_OUT");
        std::fs::write(out, crate::core::model::project_to_json(&sample())).unwrap();
    }

    /// The services turned on without an action using them (the files and main()'s initialisation alone), Stripe in test
    /// mode, RevenueCat loading after launch: FULLAPP_SAMPLE_OUT=<file.json>.
    #[test]
    #[ignore = "writes the second sample project for the Flutter build check (FULLAPP_SAMPLE_OUT=<file.json>)"]
    fn write_payments_sample_without_actions() {
        let out = std::env::var("FULLAPP_SAMPLE_OUT").expect("FULLAPP_SAMPLE_OUT");
        let p = project(&[(&stripe::ENABLED, "true"), (&stripe::TEST_PUBLISHABLE, "pk_test_fake"), (&stripe::COUNTRY, "us"),
            (&revenuecat::ENABLED, "true"), (&revenuecat::APPLE, "appl_fake"), (&revenuecat::GOOGLE, "goog_fake"),
            (&braintree::ENABLED, "true"), (&razorpay::ENABLED, "true"), (&setting::dl::ENABLED, "true"), (&setting::dl::DOMAIN, "links.example.com")]);
        std::fs::write(out, crate::core::model::project_to_json(&p)).unwrap();
    }

    #[test]
    fn the_export_follows_the_settings() {
        let p = sample();
        let files = crate::export::codegen::all_files(&p);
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
        let mut off = crate::gate::settings_parity::start_project("mytesta");
        stripe::ENABLED.set(&mut off, false);
        stripe::TEST_PUBLISHABLE.set(&mut off, "pk");
        let files = crate::export::codegen::all_files(&off);
        assert!(!files.iter().any(|f| f.path.contains("stripe")) && !files.iter().any(|f| f.path == "lib/main.dart" && f.text.contains("initializeStripe")));
        // RevenueCat on with « Load data after app launch »: the app doesn't wait for the plans.
        revenuecat::ENABLED.set(&mut off, true);
        revenuecat::APPLE.set(&mut off, "appl_fake");
        let services = crate::export::codegen::all_files(&off).into_iter().find(|f| f.path.ends_with("variable_sources.dart")).unwrap().text;
        assert!(services.contains("unawaited(refreshRevenue()") && !services.contains("setLogLevel"), "{services}");
    }

    /// A link (Dynamic Links' or App Details' deep link) opens its page with its query's values converted to each
    /// parameter's type.
    #[test]
    fn a_link_with_parameters_opens_its_page_with_their_values() {
        let p = sample();
        let link = &crate::setting::project_setup::dynamic_links::links(&p)[0];
        assert_eq!(crate::setting::project_setup::dynamic_links::link_url(&p, link).unwrap(), "https://links.example.com/DetailPage?count=3&label=Spring%20sale&tags=a");
        let files = crate::export::codegen::all_files(&p);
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
        assert_eq!(field_error(&stripe::COUNTRY, "zz1"), Some("Use the two-letter ISO code of the country, such as US."));
        assert_eq!(field_error(&stripe::COUNTRY, ""), None);
    }

    #[test]
    fn legacy_keys_and_modes() {
        let p = project(&[(&stripe::ENABLED, "true"), (&stripe::PUBLISHABLE, "pk_old")]);
        assert_eq!(active(&p, Provider::Stripe, Field::Publishable), "pk_old");
        let p = project(&[(&braintree::SANDBOX, "false")]);
        assert!(production(&p, Provider::Braintree));
        let p = project(&[(&braintree::SANDBOX, "false"), (&braintree::PRODUCTION, "false")]);
        assert!(!production(&p, Provider::Braintree));
        let p = project(&[(&razorpay::KEY_ID, "rzp_old")]);
        assert_eq!(active(&p, Provider::Razorpay, Field::KeyId), "rzp_old");
        let p = project(&[(&razorpay::KEY_ID, "rzp_old"), (&razorpay::TEST_KEY, "rzp_new")]);
        assert_eq!(active(&p, Provider::Razorpay, Field::KeyId), "rzp_new");
    }
}

pub(crate) fn migrate_stripe_keys(p: &mut Project) {
    if stripe::CREDENTIALS_MIGRATED.on(p) {
        return;
    }
    let production = !stripe::TEST_MODE.on(p);
    for (old, test, live) in [(stripe::PUBLISHABLE, stripe::TEST_PUBLISHABLE, stripe::PRODUCTION_PUBLISHABLE), (stripe::SECRET, stripe::TEST_SECRET, stripe::PRODUCTION_SECRET)] {
        let value = old.get(p);
        let target = if production { live } else { test };
        if !value.is_empty() && !target.is_set(p) {
            target.set(p, value);
        }
    }
    if stripe::PUBLISHABLE.is_set(p) || stripe::SECRET.is_set(p) {
        stripe::CREDENTIALS_MIGRATED.set(p, true);
    }
}

#[cfg(test)]
mod migration_tests {
    use super::*;

    #[test]
    fn stripe_migration_preserves_both_modes_and_legacy_consumers() {
        let mut p = Project::blank("Payments");
        stripe::TEST_MODE.set(&mut p, false);
        stripe::PUBLISHABLE.set(&mut p, "pk_live_fixture");
        stripe::SECRET.set(&mut p, "sk_live_fixture");
        stripe::TEST_PUBLISHABLE.set(&mut p, "pk_test_fixture");
        migrate_stripe_keys(&mut p);
        assert_eq!(stripe::PRODUCTION_PUBLISHABLE.get(&p), "pk_live_fixture");
        assert_eq!(stripe::PRODUCTION_SECRET.get(&p), "sk_live_fixture");
        assert_eq!(stripe::TEST_PUBLISHABLE.get(&p), "pk_test_fixture");
        stripe::PUBLISHABLE.set(&mut p, "later_legacy_value");
        migrate_stripe_keys(&mut p);
        assert_eq!(stripe::PRODUCTION_PUBLISHABLE.get(&p), "pk_live_fixture");
    }
}
