use super::*;

pub fn integration_lines(c: &ActionCall, p: &Project, out: &str) -> Option<Vec<String>> {
    let t = |k: &str| text(c, k, p);
    let n = |k: &str, d: f64| number(c, k, p, d);
    Some(match c.kind.as_str() {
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
        "razorpay" => {
            if !setting::razorpay::ENABLED.on(p) {
                return Some(vec![]);
            }
            vec![
                format!("String {out} = '';"),
                format!("await processRazorpayPayment(context, amount: {}, currency: {}, onReceivedResponse: (paymentId) => {out} = paymentId,);", n("amount", 0.0), t("currency")),
            ]
        }
        "revenuecat" => {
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
        "fullrevenue_present_paywall" => {
            if !setting::revenuecat::ENABLED.on(p) && !setting::fullrevenue::ENABLED.on(p) {
                return Some(vec![]);
            }
            let offering = if c.get("offering").trim().is_empty() { "null".into() } else { t("offering") };
            let vars = if c.get("custom_variables").trim().is_empty() { "''".into() } else { t("custom_variables") };
            vec![format!(
                "final {out} = await FullRevenueService.presentPaywall(offeringId: {offering}, customVariablesRaw: {vars},);"
            )]
        }
        "fullrevenue_present_paywall_if_needed" => {
            if (!setting::revenuecat::ENABLED.on(p) && !setting::fullrevenue::ENABLED.on(p)) || c.get("entitlement").trim().is_empty() {
                return Some(vec![]);
            }
            let offering = if c.get("offering").trim().is_empty() { "null".into() } else { t("offering") };
            let vars = if c.get("custom_variables").trim().is_empty() { "''".into() } else { t("custom_variables") };
            vec![format!(
                "final {out} = await FullRevenueService.presentPaywallIfNeeded({}, offeringId: {offering}, customVariablesRaw: {vars},);",
                t("entitlement")
            )]
        }
        "fullrevenue_present_onboarding" => {
            if (!setting::revenuecat::ENABLED.on(p) && !setting::fullrevenue::ENABLED.on(p)) || c.get("placement").trim().is_empty() {
                return Some(vec![]);
            }
            let uid = if c.get("app_user_id").trim().is_empty() { "null".into() } else { t("app_user_id") };
            let locale = if c.get("locale").trim().is_empty() { "null".into() } else { t("locale") };
            let auto_pw = c.get("auto_present_paywall") != "false";
            vec![format!(
                "await FullRevenueService.presentOnboarding(context, placement: {}, appUserId: {uid}, locale: {locale}, autoPresentPaywall: {auto_pw},);",
                t("placement")
            )]
        }
        "fullrevenue_resolve_deep_link" => {
            if !setting::revenuecat::ENABLED.on(p) && !setting::fullrevenue::ENABLED.on(p) {
                return Some(vec![]);
            }
            let url = if c.get("url").trim().is_empty() { "null".into() } else { t("url") };
            let referrer = if c.get("play_install_referrer").trim().is_empty() { "null".into() } else { t("play_install_referrer") };
            let uid = if c.get("app_user_id").trim().is_empty() { "null".into() } else { t("app_user_id") };
            let first = c.get("is_first_launch") == "true";
            vec![format!(
                "final {out} = await FullRevenueService.resolveDeepLink(url: {url}, playInstallReferrer: {referrer}, appUserId: {uid}, isFirstLaunch: {first},);"
            )]
        }
        "fullrevenue_create_deep_link" => {
            if (!setting::revenuecat::ENABLED.on(p) && !setting::fullrevenue::ENABLED.on(p)) || c.get("route_path").trim().is_empty() {
                return Some(vec![]);
            }
            let slug = if c.get("slug").trim().is_empty() { "null".into() } else { t("slug") };
            let payload = if c.get("payload").trim().is_empty() { "''".into() } else { t("payload") };
            let utm_src = if c.get("utm_source").trim().is_empty() { "null".into() } else { t("utm_source") };
            let utm_camp = if c.get("utm_campaign").trim().is_empty() { "null".into() } else { t("utm_campaign") };
            vec![format!(
                "final {out} = await FullRevenueService.createDeepLink(routePath: {}, slug: {slug}, payloadRaw: {payload}, utmSource: {utm_src}, utmCampaign: {utm_camp},);",
                t("route_path")
            )]
        }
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
        "gemini" => {
            if !crate::setting::integration::gemini_on(p) {
                return Some(vec![]);
            }
            vec![format!("final {out} = await geminiGenerateText(context, {},);", t("prompt"))]
        }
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

pub fn agent_function(name: &str) -> String {
    format!("aiAgent{}", pascal(name))
}

pub fn packages(p: &Project) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = vec![];
    let mut add = |kinds: &[&str], name: &'static str, version: &'static str, why: &'static str| if uses(p, kinds) { v.push((name, version, why)) };
    add(&["simple_search"], "text_search", "1.0.1", "Simple Search");
    add(&["download_file"], "file_saver", "0.2.14", "Download File");
    add(&["start_audio_recording", "stop_audio_recording"], "record", "6.0.0", "Audio recording");
    add(&["start_audio_recording", "stop_audio_recording"], "path_provider", "2.1.6", "Audio recording");
    add(&["upload_save_media", "start_audio_recording", "stop_audio_recording"], "image_picker", "1.1.2", "Upload/Save Media, audio files");
    add(&["update_app_badge_count"], "flutter_app_badger", "1.5.0", "Update App Badge Count");
    add(&["walkthrough"], "tutorial_coach_mark", "1.2.11", "Walkthroughs");
    add(&["color_picker"], "flutterflow_colorpicker", "git https://github.com/FlutterFlow/flutterflow_colorpicker.git v0.0.1+1", "Color Picker");
    add(&["algolia_search"], "http", "^1.2.2", "Algolia Search");
    add(&["download_file"], "http", "^1.2.2", "Download File");
    add(&["text_to_speech"], "just_audio", "0.10.4", "Text to Speech");
    let push_mode = push_export_mode(p);
    let push_util = exports_push_util(p);
    let push_fb_full = firebase(p) && push_util && push_mode == Some(PushExportMode::FirebaseFull);
    let push_uses_fcm = firebase(p)
        && ((push_util && matches!(push_mode, Some(PushExportMode::FirebaseFull | PushExportMode::FirebaseFcmOnly)))
            || crate::setting::app_setting::push::uses_fcm_transport(p));
    if firebase(p) {
        add(&["firebase_analytics"], "firebase_analytics", "12.6.1", "Google Analytics Event");
        add(&["create_document", "update_document", "delete_document"], "cloud_firestore", "6.10.2", "Firestore actions");
        add(&["firebase_remote_config_fetch"], "firebase_remote_config", "6.2.0", "Firebase Remote Config");
        add(&["stripe_payment"], "flutter_stripe", "11.5.0", "Stripe Payment");
        add(&["braintree"], "flutter_braintree", "git https://github.com/adlyyy4/flutter-braintree.git e7a543415b100be98b4ac19c964e6d29b69e5464", "Braintree Payment");
    }
    add(&["razorpay"], "razorpay_flutter", "1.4.0", "Razorpay Payment");
    let fr = crate::setting::integration::payment::fullrevenue::uses_fork(p);
    add(
        &["revenuecat"],
        "purchases_flutter",
        if fr { crate::setting::integration::payment::fullrevenue::PURCHASES_FLUTTER_SPEC } else { "10.2.3" },
        if fr { "FullRevenue" } else { "RevenueCat" },
    );
    add(
        crate::setting::integration::payment::fullrevenue::FULLREVENUE_ACTIONS,
        "purchases_flutter",
        crate::setting::integration::payment::fullrevenue::PURCHASES_FLUTTER_SPEC,
        "FullRevenue",
    );
    add(
        crate::setting::integration::payment::fullrevenue::FULLREVENUE_ACTIONS,
        "purchases_ui_flutter",
        crate::setting::integration::payment::fullrevenue::PURCHASES_UI_FLUTTER_SPEC,
        "FullRevenue",
    );
    add(&["admob"], "google_mobile_ads", "8.0.0", "AdMob");
    add(&["gemini"], "google_generative_ai", "0.4.7", "Gemini");
    if uses_cloud_calls(p) {
        v.push(("cloud_functions", "6.5.1", "Actions calling Cloud Functions"));
    }
    if uses_auth(p) {
        if auth_type(p) == Some("Firebase") {
            v.push(("firebase_auth", "6.7.1", "Authentication actions"));
            v.push(("cloud_firestore", "6.10.2", "Authentication actions"));
        } else if auth_type(p) == Some("Supabase") {
            v.push(("supabase_flutter", "^2.16.0", "Authentication actions"));
        }
    }
    if uses_records(p) {
        v.push(("cloud_firestore", "6.10.2", "Firestore records"));
    }
    if (uses_cloud_calls(p) || uses_records(p) || uses(p, &["firebase_analytics", "firebase_remote_config_fetch"]) || push_uses_fcm) && firebase(p) || uses_media(p) && media_to_firebase(p) {
        v.push(("firebase_core", "4.15.2", "Firebase actions"));
    }
    if uses_media(p) && media_to_firebase(p) {
        v.push(("firebase_storage", "13.6.1", "Upload/Save Media"));
        v.push(("firebase_auth", "6.7.1", "Upload/Save Media"));
    }
    if push_uses_fcm {
        v.push(("firebase_messaging", "16.7.1", "Push Notifications"));
    }
    if push_fb_full {
        v.push(("cloud_firestore", "6.10.2", "Push Notifications"));
        v.push(("firebase_auth", "6.7.1", "Push Notifications"));
    }
    if uses_sqlite(p) {
        v.push(("sqflite", "2.3.3+1", "SQLite Query"));
    }
    v
}

pub fn uses_firebase(p: &Project) -> bool {
    let push_fb = (exports_push_util(p)
        && matches!(push_export_mode(p), Some(PushExportMode::FirebaseFull | PushExportMode::FirebaseFcmOnly)))
        || crate::setting::app_setting::push::uses_fcm_transport(p);
    firebase(p) && (uses_cloud_calls(p) || uses_records(p) || uses(p, &["firebase_analytics", "firebase_remote_config_fetch"]) || push_fb || (uses_auth(p) && auth_type(p) == Some("Firebase")) || (uses_media(p) && media_to_firebase(p)))
}

pub fn widget_exports(p: &Project) -> String {
    let names = &crate::export::codegen::Names::STANDARD;
    let mut s = String::new();
    let mut add = |cond: bool, line: &str| if cond { s.push_str(line); s.push('\n'); };
    add(uses_records(p), "export 'package:cloud_firestore/cloud_firestore.dart' show FirebaseFirestore, DocumentReference, FieldValue;\nexport '/backend/backend.dart';");
    add(uses_auth(p), "export '/auth/auth_util.dart' show authManager, currentUserUid, currentUserEmail, currentUserReference, currentUserDocument, currentUserDisplayName, currentUserPhoto, currentUserPhoneNumber, currentUserEmailVerified, currentJwtToken;");
    add(!uses_auth(p), "export '/auth/auth_stub.dart';");
    add(uses_cloud_calls(p), "export '/backend/cloud_functions/cloud_functions.dart' show makeCloudCall;");
    add(uses_sqlite(p), "export '/backend/sqlite/sqlite_manager.dart' show SQLiteManager;");
    add(uses_media(p) && !media_to_firebase(p) && supabase(p) && !uploads_to_appwrite(p), "export '/backend/supabase/storage/upload_files.dart' show uploadSupabaseStorageFiles;");
    let tables: Vec<String> = p.data_types.iter().filter(|t| t.folder == "Supabase" && crate::action::export::uses_table(p, &t.name)).map(|t| format!("{}Table", pascal(&t.name))).collect();
    add(!tables.is_empty(), &format!("export '/backend/supabase/supabase.dart' show SupaFlow, NullSafePostgrestFilters, {};", tables.join(", ")));
    let appwrite_tables: Vec<String> = crate::action::export::appwrite_tables(p).iter().map(|name| format!("{}Table", pascal(name))).collect();
    add(crate::setting::integration::appwrite::active(p), &format!("export '/backend/appwrite/appwrite.dart' show AppwriteBackend, AppwriteFilters, AppwriteTable{};", if appwrite_tables.is_empty() { String::new() } else { format!(", {}", appwrite_tables.join(", ")) }));
    add(uses(p, &["simple_search"]), "export 'package:text_search/text_search.dart' show TextSearch, TextSearchItem;");
    add(uses(p, &["expand_image"]), &names.apply("export '/«support_dir»/«expanded_image_view_file»';"));
    add(uses(p, &["map_launcher", "download_file", "start_audio_recording", "stop_audio_recording", "algolia_search", "update_text_scaling", "refresh_database_request", "tab_bar", "google_map", "walkthrough"]) || crate::action::export::custom_code_uploads(p), &names.apply("export '/«support_dir»/action_utils.dart';"));
    add(uses(p, &["start_audio_recording", "stop_audio_recording"]), "export 'package:record/record.dart' show AudioRecorder;");
    add(uses(p, &["update_app_badge_count"]), "export 'package:flutter_app_badger/flutter_app_badger.dart' show FlutterAppBadger;");
    add(uses(p, &["color_picker"]), "export 'package:flutterflow_colorpicker/flutterflow_colorpicker.dart' show showFFColorPicker;");
    add(uses(p, &["walkthrough"]), "export '/walkthroughs/walkthroughs.dart';");
    add(uses(p, &["firebase_analytics"]) && firebase(p), "export '/backend/firebase_analytics/analytics.dart';");
    add(uses(p, &["firebase_remote_config_fetch"]) && firebase(p), "export 'package:firebase_remote_config/firebase_remote_config.dart' show FirebaseRemoteConfig;");
    add(exports_push_util(p), "export '/backend/push_notifications/push_notifications_util.dart';");
    add(uses(p, &["stripe_payment"]) && firebase(p), "export '/backend/stripe/payment_manager.dart';");
    add(uses(p, &["braintree"]) && firebase(p), "export '/backend/braintree/payment_manager.dart';\nexport 'package:flutter_braintree/flutter_braintree.dart' show BraintreeDropIn, BraintreeDropInRequest, BraintreePayPalRequest;");
    add(uses(p, &["razorpay"]), "export '/backend/razorpay/razorpay_payment.dart';");
    add(crate::setting::integration::payment::fullrevenue::exports_service(p), "export '/backend/fullrevenue/fullrevenue_service.dart';");
    add(uses(p, &["gemini"]), "export '/backend/gemini/gemini.dart';");
    add(uses(p, &["ai_agent", "image_gen", "video_gen", "text_to_speech", "speech_to_text"]) && firebase(p), "export '/backend/ai_agents/ai_agent.dart';");
    s
}
