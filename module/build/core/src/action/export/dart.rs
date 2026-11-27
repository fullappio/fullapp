//! The files, packages and exports crate::action::export's actions need, and the integrations' Dart.

use super::*;

/// The Dart of the integration actions (Stripe, Braintree, Razorpay, RevenueCat, AdMob, OneSignal, Gemini, the AI agents).
pub fn integration_lines(c: &ActionCall, p: &Project, out: &str) -> Option<Vec<String>> {
    let t = |k: &str| text(c, k, p);
    let n = |k: &str, d: f64| number(c, k, p, d);
    Some(match c.kind.as_str() {
        // processStripePayment (pool 0x6a480…0x6a528).
        "stripe_payment" => {
            if !firebase(p) || !setting::stripe::ENABLED.on(p) || c.get("email").trim().is_empty() {
                return Some(vec![]);
            }
            vec![
                format!("String {out} = '';"),
                "{".into(),
                format!("final paymentResponse = await processStripePayment(context, amount: {}, currency: {}, customerEmail: {}, description: {}, allowGooglePay: false, allowApplePay: false, themeStyle: ThemeMode.system,);", n("amount", 0.0), t("currency"), t("email"), t("description")),
                "if (paymentResponse.paymentId == null && paymentResponse.errorMessage != null) { showSnackbar(context, 'Error: ${paymentResponse.errorMessage}',); }".into(),
                format!("{out} = paymentResponse.paymentId ?? '';"),
                "}".into(),
            ]
        }
        // The Braintree drop-in (pool 0x6bc60…0x6bdb0): its nonce, then processBraintreePayment.
        "braintree" => {
            if !firebase(p) || !setting::braintree::ENABLED.on(p) {
                return Some(vec![]);
            }
            vec![
                format!("String {out} = '';"),
                "{".into(),
                "if (kIsWeb) { showSnackbar(context, 'Payments not yet supported on web.'); return; }".into(),
                format!("final transacAmount = {};", n("amount", 0.0)),
                format!("final dropInRequest = BraintreeDropInRequest(cardEnabled: true, clientToken: braintreeClientToken(), collectDeviceData: true, paypalRequest: BraintreePayPalRequest(amount: transacAmount.toString(), currencyCode: {}, displayName: 'Payment',),);", t("currency")),
                "final dropInResult = await BraintreeDropIn.start(dropInRequest);".into(),
                "if (dropInResult == null) { return; }".into(),
                "showSnackbar(context, 'Processing payment...', duration: 10,);".into(),
                "final paymentResponse = await processBraintreePayment(transacAmount, dropInResult.paymentMethodNonce.nonce, dropInResult.deviceData,);".into(),
                "if (paymentResponse.errorMessage != null) { showSnackbar(context, 'Error: ${paymentResponse.errorMessage}'); return; }".into(),
                "showSnackbar(context, 'Success!');".into(),
                format!("{out} = paymentResponse.transactionId!;"),
                "}".into(),
            ]
        }
        // processRazorpayPayment (pool 0x6ab50…0x6abf0).
        "razorpay" => {
            if !setting::razorpay::ENABLED.on(p) {
                return Some(vec![]);
            }
            vec![
                format!("String {out} = '';"),
                format!("await processRazorpayPayment(context, amount: {}, currency: {}, onReceivedResponse: (paymentId) => {out} = paymentId,);", n("amount", 0.0), t("currency")),
            ]
        }
        // The RevenueCat generator (pool 0x6aa48…0x6ab28).
        "revenuecat" => {
            // On the local backend without RevenueCat keys: the purchase confirmed in a dialog (crate::run::local_backend).
            if crate::run::local_backend::simulates_purchases(p) {
                return Some(match c.get("action") {
                    "Restore Purchases" => vec!["await LocalBackend.simulatedRestore(context);".into()],
                    "Get Offerings" => vec![],
                    _ => vec![format!("final {out} = await LocalBackend.simulatedPurchase(context, {});", t("package"))],
                });
            }
            if !setting::revenuecat::ENABLED.on(p) {
                return Some(vec![]);
            }
            match c.get("action") {
                "Restore Purchases" => vec!["await revenue_cat.restorePurchases();".into()],
                "Get Offerings" => vec!["await revenue_cat.loadOfferings();".into()],
                _ => vec![format!("final {out} = await revenue_cat.purchasePackage({});", t("package"))],
            }
        }
        // The AdMob generator (pool 0x6c680…0x6c6d8): load the interstitial, then show it.
        "admob" => {
            if !setting::admob::ENABLED.on(p) || c.get("ad_unit").trim().is_empty() {
                return Some(vec![]);
            }
            let unit = t("ad_unit");
            vec![
                format!("admob.loadInterstitialAd({unit}, {unit}, {},);", setting::admob::TEST_ADS.on_or(p, false)),
                format!("final {out} = await admob.showInterstitialAd();"),
                format!("if (!{out}) {{ debugPrint('The interstitial ad could not be shown.'); }}"),
            ]
        }
        // OneSignal Add User / Delete User (pool 0x69990…0x69a10): the project's Cloud Functions.
        "onesignal" => {
            if !setting::onesignal::ENABLED.on(p) || !firebase_auth(p) {
                return Some(vec![]);
            }
            if c.get("action") == "Delete User" {
                vec!["await makeCloudCall('deleteUser', {'user_id': currentUserUid,},);".into()]
            } else {
                let mut subs = vec![];
                if !c.get("email").trim().is_empty() {
                    subs.push(format!("{{'type': 'Email', 'token': {}}}", t("email")));
                }
                if !c.get("phone").trim().is_empty() {
                    subs.push(format!("{{'type': 'SMS', 'token': {}}}", t("phone")));
                }
                vec![format!("await makeCloudCall('addUser', {{'user_id': currentUserUid, 'tags': <String, String>{{}}, 'subscriptions': [{}],}},);", subs.join(", "))]
            }
        }
        // geminiGenerateText (pool 0x6b0f0…0x6b150).
        "gemini" => {
            if !crate::setting::integration::gemini_on(p) {
                return Some(vec![]);
            }
            vec![format!("final {out} = await geminiGenerateText(context, {},);", t("prompt"))]
        }
        // callAiAgent and the media agents (pool 0x6c278…0x6c678): the agent's Cloud Function.
        "ai_agent" => {
            let Some(agent) = p.ai_agents.iter().find(|a| a.name == c.get("agent")).filter(|_| firebase(p)) else { return Some(vec![]) };
            vec![format!("final {out} = await callAiAgent(context: context, prompt: {}, threadId: 'default', agentCloudFunctionName: {}, provider: {}, responseType: {},);", t("message"), dart_str(&agent_function(&agent.name)), dart_str(&agent.provider), dart_str(&agent.response_type))]
        }
        "image_gen" | "video_gen" | "text_to_speech" | "speech_to_text" => {
            if !firebase(p) {
                return Some(vec![]);
            }
            match c.kind.as_str() {
                "image_gen" => vec![format!("final {out} = await callImageGenAgent(context: context, prompt: {},) ?? '';", t("prompt"))],
                "video_gen" => vec![format!("final {out} = await callVideoGenAgent(context: context, prompt: {},) ?? '';", t("prompt"))],
                "text_to_speech" => vec![
                    format!("final {out} = await callTtsAgent(context: context, text: {},) ?? '';", t("text")),
                    format!("if ({out}.isNotEmpty) {{ final ttsPlayer = AudioPlayer(); await ttsPlayer.setUrl({out}); await ttsPlayer.play(); }}"),
                ],
                _ => {
                    if c.get("audio").trim().is_empty() {
                        return Some(vec![]);
                    }
                    vec![format!("final {out} = await callSttAgent(context: context, audioUrl: {},) ?? '';", t("audio"))]
                }
            }
        }
        _ => return None,
    })
}

/// The prefixed imports the original gives a page for these actions (RevenueCat, AdMob: pool 0x6aa50, 0x6c6a0).
pub fn page_imports(p: &Project) -> String {
    let names = &crate::export::codegen::Names::STANDARD;
    let mut s = String::new();
    if uses(p, &["revenuecat"]) && setting::revenuecat::ENABLED.on(p) {
        s.push_str(&names.apply("import '/«support_dir»/revenue_cat_util.dart' as revenue_cat;\n"));
    }
    if uses(p, &["admob"]) && setting::admob::ENABLED.on(p) {
        s.push_str(&names.apply("import '/«support_dir»/admob_util.dart' as admob;\n"));
    }
    s
}

/// The Cloud Function of an AI agent.
pub fn agent_function(name: &str) -> String {
    format!("aiAgent{}", pascal(name))
}

// ---------------------------------------------------------------- packages, exports, files

/// The packages the actions add, with the original's versions (its dependency table, snapshot `_Dependency` objects,
/// MECHANICS.md "Package versions of the actions").
pub fn packages(p: &Project) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = vec![];
    let mut add = |kinds: &[&str], name: &'static str, version: &'static str, why: &'static str| if uses(p, kinds) { v.push((name, version, why)) };
    add(&["simple_search"], "text_search", "1.0.1", "Simple Search");
    add(&["download_file"], "file_saver", "0.2.14", "Download File");
    add(&["start_audio_recording", "stop_audio_recording"], "record", "6.0.0", "Audio recording");
    add(&["start_audio_recording", "stop_audio_recording"], "path_provider", "2.1.4", "Audio recording");
    add(&["upload_save_media", "start_audio_recording", "stop_audio_recording"], "image_picker", "1.1.2", "Upload/Save Media, audio files");
    add(&["update_app_badge_count"], "flutter_app_badger", "1.5.0", "Update App Badge Count");
    add(&["walkthrough"], "tutorial_coach_mark", "1.2.11", "Walkthroughs");
    add(&["color_picker"], "flutterflow_colorpicker", "git https://github.com/FlutterFlow/flutterflow_colorpicker.git v0.0.1+1", "Color Picker");
    add(&["algolia_search"], "http", "^1.2.2", "Algolia Search");
    add(&["download_file"], "http", "^1.2.2", "Download File");
    add(&["text_to_speech"], "just_audio", "0.10.4", "Text to Speech");
    if firebase(p) {
        add(&["firebase_analytics"], "firebase_analytics", "12.6.1", "Google Analytics Event");
        add(&["create_document", "update_document", "delete_document", "trigger_push_notification"], "cloud_firestore", "6.10.2", "Firestore actions");
        add(&["stripe_payment"], "flutter_stripe", "11.5.0", "Stripe Payment");
        add(&["braintree"], "flutter_braintree", "git https://github.com/adlyyy4/flutter-braintree.git e7a543415b100be98b4ac19c964e6d29b69e5464", "Braintree Payment");
    }
    add(&["razorpay"], "razorpay_flutter", "1.4.0", "Razorpay Payment");
    add(&["revenuecat"], "purchases_flutter", "10.2.3", "RevenueCat");
    // The original's dependency table, slot @9ca78 (between google_maps_flutter_web 0.5.12 @9ca79 and google_nav_bar
    // 5.0.5 @9ca77): the AdBanner's version too (project_settings::dependencies).
    add(&["admob"], "google_mobile_ads", "8.0.0", "AdMob");
    add(&["gemini"], "google_generative_ai", "0.4.7", "Gemini");
    if uses_cloud_calls(p) {
        v.push(("cloud_functions", "6.5.1", "Actions calling Cloud Functions"));
    }
    if uses_auth(p) {
        if auth_type(p) == Some("Firebase") {
            v.push(("firebase_auth", "6.7.1", "Authentication actions"));
            v.push(("cloud_firestore", "6.10.2", "Authentication actions"));
        } else {
            v.push(("supabase_flutter", "^2.16.0", "Authentication actions"));
        }
    }
    if uses_records(p) {
        v.push(("cloud_firestore", "6.10.2", "Firestore records"));
    }
    if (uses_cloud_calls(p) || uses_records(p) || uses(p, &["firebase_analytics", "trigger_push_notification"])) && firebase(p) || uses_media(p) && media_to_firebase(p) {
        v.push(("firebase_core", "4.15.2", "Firebase actions"));
    }
    if uses_media(p) && media_to_firebase(p) {
        v.push(("firebase_storage", "13.6.1", "Upload/Save Media"));
        v.push(("firebase_auth", "6.7.1", "Upload/Save Media"));
    }
    if uses(p, &["trigger_push_notification"]) && firebase(p) {
        v.push(("firebase_messaging", "16.7.1", "Trigger Push Notification"));
        v.push(("firebase_auth", "6.7.1", "Trigger Push Notification"));
    }
    if uses_sqlite(p) {
        v.push(("sqflite", "2.3.3+1", "SQLite Query"));
    }
    v
}

/// Whether Firebase is initialised for these actions (crate::editor::data::variable_sources).
pub fn uses_firebase(p: &Project) -> bool {
    firebase(p) && (uses_cloud_calls(p) || uses_records(p) || uses(p, &["firebase_analytics", "trigger_push_notification"]) || (uses_auth(p) && auth_type(p) == Some("Firebase")) || (uses_media(p) && media_to_firebase(p)))
}

/// What widgets.dart exports for these actions.
pub fn widget_exports(p: &Project) -> String {
    let names = &crate::export::codegen::Names::STANDARD;
    let mut s = String::new();
    let mut add = |cond: bool, line: &str| if cond { s.push_str(line); s.push('\n'); };
    add(uses_records(p), "export 'package:cloud_firestore/cloud_firestore.dart' show FirebaseFirestore, DocumentReference, FieldValue;\nexport '/backend/backend.dart';");
    add(uses_auth(p), "export '/auth/auth_util.dart' show authManager, currentUserUid, currentUserEmail, currentUserReference, currentUserDocument, currentUserDisplayName, currentUserPhoto, currentUserPhoneNumber, currentUserEmailVerified, currentJwtToken;");
    add(!uses_auth(p), "export '/auth/auth_stub.dart';");
    add(uses_cloud_calls(p), "export '/backend/cloud_functions/cloud_functions.dart' show makeCloudCall;");
    add(uses_sqlite(p) && !setting::sqlite::DATABASE.is_blank(p), &names.apply("export '/«support_dir»/sqlite_stub.dart' if (dart.library.io) '/«support_dir»/sqlite_native.dart' show «sqlite_read»;"));
    add(uses_media(p) && !media_to_firebase(p) && supabase(p), "export '/backend/supabase/storage/upload_files.dart' show uploadSupabaseStorageFiles;");
    let tables: Vec<String> = p.data_types.iter().filter(|t| t.folder == "Supabase" && crate::action::export::uses_table(p, &t.name)).map(|t| format!("{}Table", pascal(&t.name))).collect();
    add(!tables.is_empty(), &format!("export '/backend/supabase/supabase.dart' show SupaFlow, NullSafePostgrestFilters, {};", tables.join(", ")));
    add(uses(p, &["simple_search"]), "export 'package:text_search/text_search.dart' show TextSearch, TextSearchItem;");
    add(uses(p, &["expand_image"]), &names.apply("export '/«support_dir»/«expanded_image_view_file»';"));
    add(uses(p, &["map_launcher", "download_file", "start_audio_recording", "stop_audio_recording", "algolia_search", "update_text_scaling", "refresh_database_request", "tab_bar", "google_map", "walkthrough"]) || crate::action::export::custom_code_uploads(p), &names.apply("export '/«support_dir»/action_utils.dart';"));
    add(uses(p, &["start_audio_recording", "stop_audio_recording"]), "export 'package:record/record.dart' show AudioRecorder;");
    add(uses(p, &["update_app_badge_count"]), "export 'package:flutter_app_badger/flutter_app_badger.dart' show FlutterAppBadger;");
    add(uses(p, &["color_picker"]), "export 'package:flutterflow_colorpicker/flutterflow_colorpicker.dart' show showFFColorPicker;");
    add(uses(p, &["walkthrough"]), "export '/walkthroughs/walkthroughs.dart';");
    add(uses(p, &["firebase_analytics"]) && firebase(p), "export '/backend/firebase_analytics/analytics.dart';");
    add(uses(p, &["trigger_push_notification"]) && firebase(p), "export '/backend/push_notifications/push_notifications_util.dart';");
    add(uses(p, &["stripe_payment"]) && firebase(p), "export '/backend/stripe/payment_manager.dart';");
    add(uses(p, &["braintree"]) && firebase(p), "export '/backend/braintree/payment_manager.dart';\nexport 'package:flutter_braintree/flutter_braintree.dart' show BraintreeDropIn, BraintreeDropInRequest, BraintreePayPalRequest;");
    add(uses(p, &["razorpay"]), "export '/backend/razorpay/razorpay_payment.dart';");
    add(uses(p, &["gemini"]), "export '/backend/gemini/gemini.dart';");
    add(uses(p, &["ai_agent", "image_gen", "video_gen", "text_to_speech", "speech_to_text"]) && firebase(p), "export '/backend/ai_agents/ai_agent.dart';");
    s
}
