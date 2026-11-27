//! IN APP PURCHASES & SUBSCRIPTIONS (Stripe, Braintree, RevenueCat, Razorpay): the settings the pages edit
//! (`payments_page`), the messages the Issues list shows for them (FlutterFlow Studio 7.2.44's own words,
//! evidence/settings-parite-20261121/flutterflow/05-in-app-purchases), the fields' checks, and what they change in the
//! exported app: the packages, `main()`'s initialisation, the keys of the mode chosen (test or production) in the
//! payment files and the Cloud Functions.
//!
//! Turning a service off keeps what was typed (the original wipes every value without warning, and resets
//! RevenueCat's « Load data after app launch »): the settings stay in the project, unused while the service is off.
pub use fullapp_build_core::setting::integration::payment::model::*;
use crate::core::model::Project;
use crate::core::project_setting::{self as setting, braintree, razorpay, revenuecat, stripe, Flag, Key};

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
    /// the payments (crate::action::online' sample) with each setting of the four pages and of Dynamic Links set,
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
