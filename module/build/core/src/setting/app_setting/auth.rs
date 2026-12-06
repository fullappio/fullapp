use crate::core::model::Project;
use crate::core::project_setting as setting;

pub const TYPES: [(&str, &str); 4] = [("Firebase Auth", "Firebase"), ("Supabase", "Supabase"), ("Appwrite", "Appwrite"), ("Custom", "Custom")];
pub const UNSET: &str = "Unset";

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/authentication/";
pub const FIREBASE_DOCS: &str = "https://docs.flutterflow.io/integrations/authentication/firebase/initial-setup/";
pub const SUPABASE_DOCS: &str = "https://docs.flutterflow.io/integrations/authentication/supabase/initial-setup/";
pub const APPWRITE_DOCS: &str = crate::setting::integration::appwrite::DOCS;
pub const CUSTOM_DOCS: &str = "https://docs.flutterflow.io/integrations/authentication/custom-authentication/";
pub const FIREBASE_TUTORIAL: &str = "https://www.youtube.com/watch?v=tL-sYPDyhNU";
pub const SUPABASE_TUTORIAL: &str = "https://www.youtube.com/watch?v=QnXNpKWLCOU";

pub const TIP_ENTRY_PAGE: &str = "This is the page that will load if a user is not logged in.\n\nUse this for login/signup or onboarding flows.";
pub const TIP_PERSIST: &str = "Switch on to persist authentication data so that when the user re-opens the app, the auth token, refresh token, etc. is already set to the values of the previous session.\n\nDisable in order to fully self manage the authentication behavior when the app starts up (we recommend using custom actions in \"main\").";
pub const TIP_SECURE: &str = "Encrypt the persisted authentication token, refresh token, and user data using platform secure storage: Keychain on iOS, Keystore-backed encrypted storage on Android, and encrypted browser storage on Web.\n\nThis is separate from \"Secure Persisted Fields\" on the App Values page, which only covers persisted App State fields, not Custom Authentication session data.\n\nNote: on Web, encrypted storage does not protect against malicious JavaScript already running in your app's origin. For the highest security on Web, consider having your backend set the session as an HttpOnly cookie instead of returning it in the response body.";
pub const TIP_ASSOCIATE: &str = "Switch on to associate user data with a specific Data Type. If set, you'll be able to set the corresponding fields in the \"Sign In\" action and then use these fields throughout your app via the \"Authenticated User\" variable.";

pub const CHOOSE_TYPE: &str = "Choose an authentication type to set up sign in.";
pub const SAME_PAGES: &str = "Entry Page and Logged In Page should be different.";
pub const ERROR_NO_TYPE: &str = "Auth Setup — Choose an authentication type to set up sign in.";
pub const ERROR_ENTRY: &str = "Auth Page Setup — Project has authentication but Entry Page is not specified";
pub const ERROR_LOGGED_IN: &str = "Auth Page Setup — Project has authentication but Logged In Page is not specified";
pub const WARNING_SAME: &str = "Auth Page Setup — Entry Page and Logged In Page should be different.";
pub const ERROR_FIREBASE: &str = "Firebase Setup — Project uses Firebase Auth but Firebase config files are not uploaded.";
pub const ERROR_SUPABASE: &str = "Supabase Setup — Supabase must be enabled in order to use Supabase Auth.";
pub const ERROR_APPWRITE: &str = "Appwrite Setup — Appwrite must be enabled in order to use Appwrite Auth.";
pub const ERROR_DATA_TYPE: &str = "Auth Setup — Authentication specifies user data type that does not exist.";
pub const ERROR_IOS_GOOGLE_APP_STORE: &str = "Auth Setup — Google Sign-In on iOS requires Mobile Deployment App Store to be configured first (App Store Connect credentials and Apple Team ID).";
pub const WARNING_IOS_GOOGLE_CLIENT_ID: &str = "Auth Setup — Google Sign-In on iOS needs an iOS Google Client ID in Mobile Deployment App Store (or a connected Firebase iOS app) to register the iOS callback URL scheme.";
pub const ERROR_IOS_APPLE_APP_STORE: &str = "Auth Setup — Apple Sign-In on iOS requires Mobile Deployment App Store to be configured first (App Store Connect credentials and Apple Team ID).";

pub const PLATFORMS: [&str; 3] = ["iOS", "Android", "Web"];

pub struct Provider { pub name: &'static str, pub brand: bool, pub glyph: char, pub tutorial: &'static str, pub docs: &'static str }
pub const FIREBASE_PROVIDERS: [Provider; 6] = [
    Provider { name: "Google", brand: true, glyph: '\u{f1a0}', tutorial: "https://www.youtube.com/watch?v=xRrN0sXsAJ0", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/google-auth/" },
    Provider { name: "Apple", brand: true, glyph: '\u{f179}', tutorial: "https://www.youtube.com/watch?v=sh_GrRwk1cM", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/apple-auth/" },
    Provider { name: "Email", brand: false, glyph: '\u{e10f}', tutorial: "", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/email-auth/" },
    Provider { name: "Facebook", brand: true, glyph: '\u{f09a}', tutorial: "https://www.youtube.com/watch?v=k9WDMs0uyKw", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/facebook-auth/" },
    Provider { name: "Phone", brand: false, glyph: '\u{e163}', tutorial: "https://www.youtube.com/watch?v=hWDwlbIPRMM", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/phone-auth/" },
    Provider { name: "Anonymous", brand: false, glyph: '\u{e19f}', tutorial: "", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/anonymous-auth/" },
];
pub const SUPABASE_PROVIDERS: [Provider; 6] = [
    Provider { name: "Google", brand: true, glyph: '\u{f1a0}', tutorial: "", docs: "https://docs.flutterflow.io/integrations/authentication/supabase/google-auth/" },
    Provider { name: "Apple", brand: true, glyph: '\u{f179}', tutorial: "", docs: "https://docs.flutterflow.io/integrations/authentication/supabase/apple-auth/" },
    Provider { name: "Email", brand: false, glyph: '\u{e10f}', tutorial: "", docs: "https://docs.flutterflow.io/integrations/authentication/supabase/email-auth/" },
    Provider { name: "GitHub", brand: true, glyph: '\u{f09b}', tutorial: "", docs: "https://supabase.com/docs/guides/auth/social-login/auth-github" },
    Provider { name: "Phone", brand: false, glyph: '\u{e163}', tutorial: "", docs: "https://supabase.com/docs/guides/auth/phone-login" },
    Provider { name: "Anonymous", brand: false, glyph: '\u{e19f}', tutorial: "", docs: "https://supabase.com/docs/guides/auth/auth-anonymous" },
];

pub const APPWRITE_PROVIDERS: [Provider; 4] = [
    Provider { name: "Google", brand: true, glyph: '\u{f1a0}', tutorial: "", docs: crate::setting::integration::appwrite::OAUTH_DOCS },
    Provider { name: "Apple", brand: true, glyph: '\u{f179}', tutorial: "", docs: crate::setting::integration::appwrite::OAUTH_DOCS },
    Provider { name: "Email", brand: false, glyph: '\u{e10f}', tutorial: "", docs: crate::setting::integration::appwrite::EMAIL_DOCS },
    Provider { name: "Anonymous", brand: false, glyph: '\u{e19f}', tutorial: "", docs: crate::setting::integration::appwrite::ANONYMOUS_DOCS },
];

pub fn providers_of(kind: &str) -> &'static [Provider] {
    match kind {
        "Firebase Auth" => &FIREBASE_PROVIDERS,
        "Supabase" => &SUPABASE_PROVIDERS,
        "Appwrite" => &APPWRITE_PROVIDERS,
        _ => &[],
    }
}

pub fn enabled(p: &Project) -> bool { setting::auth::ENABLED.on(p) }

pub fn provider_enabled(p: &Project, name: &str) -> bool {
    setting::auth::provider(name).on(p)
}

pub fn set_provider_enabled(p: &mut Project, name: &str, on: bool) {
    setting::auth::provider(name).set(p, on);
}

pub fn platform_enabled(p: &Project, name: &str) -> bool {
    setting::auth::platform(name).on(p)
}

pub fn set_platform_enabled(p: &mut Project, name: &str, on: bool) {
    setting::auth::platform(name).set(p, on);
}

pub fn google_ios_enabled(p: &Project) -> bool {
    enabled(p)
        && auth_type(p) != UNSET
        && auth_type(p) != "Custom"
        && provider_enabled(p, "Google")
        && platform_enabled(p, "iOS")
        && crate::setting::platform_settings::enabled(p).contains(&"ios")
}

pub fn apple_ios_enabled(p: &Project) -> bool {
    enabled(p)
        && auth_type(p) != UNSET
        && auth_type(p) != "Custom"
        && provider_enabled(p, "Apple")
        && platform_enabled(p, "iOS")
        && crate::setting::platform_settings::enabled(p).contains(&"ios")
}

pub fn auth_type(p: &Project) -> String {
    let t = setting::auth::TYPE.get(p);
    if TYPES.iter().any(|(k, _)| *k == t) { t } else { UNSET.into() }
}

pub fn set_enabled(p: &mut Project, on: bool) {
    setting::auth::ENABLED.set(p, on);
    if on && !setting::auth::TYPE.is_set(p) {
        setting::auth::TYPE.set(p, UNSET);
        if !setting::auth::ENTRY_PAGE.is_set(p) { setting::auth::ENTRY_PAGE.set(p, ""); }
    }
}

/// Switches the authentication provider type. When switching to a concrete provider-based
/// auth type (Firebase Auth, Supabase, Appwrite), clears any provider flags not supported by
/// that backend so stale providers cannot cause conflicts; switching to Custom/Unset preserves
/// hidden provider settings (which are inert while Custom/Unset is active).
pub fn set_type(p: &mut Project, kind: &str) {
    setting::auth::TYPE.set(p, kind);
    let supported: Vec<&str> = providers_of(kind).iter().map(|pr| pr.name).collect();
    if !supported.is_empty() {
        for all_name in ["Google", "Apple", "Email", "Facebook", "Phone", "GitHub", "Anonymous"] {
            if !supported.contains(&all_name) && provider_enabled(p, all_name) {
                set_provider_enabled(p, all_name, false);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageRef { Page(u64), Library(String, String) }
pub const LIBRARY_REF: &str = "library:";

pub fn library_pages(p: &Project) -> Vec<(String, String)> {
    crate::setting::project_setup::dependency::model::library_deps(p).into_iter()
        .filter_map(|d| crate::setting::project_setup::dependency::model::vendored(p, &d.id).map(|c| (d.id, c)))
        .flat_map(|(id, c)| c.pages.into_iter().map(move |page| (id.clone(), page.name)))
        .collect()
}
pub fn library_label(id: &str, page: &str) -> String { format!("{}.{}", id.replace('-', "_"), page) }
pub fn library_ref(p: &Project, value: &str) -> Option<PageRef> {
    let (id, page) = value.strip_prefix(LIBRARY_REF)?.split_once('/')?;
    library_pages(p).iter().any(|(i, n)| i == id && n == page).then(|| PageRef::Library(id.into(), page.into()))
}

pub fn entry_page(p: &Project) -> Option<PageRef> {
    let v = setting::auth::ENTRY_PAGE.raw(p).map(|v| v.trim().to_string());
    if let Some(v) = &v {
        if v.is_empty() { return None; }
        if v.starts_with(LIBRARY_REF) { return library_ref(p, v); }
    }
    p.page(p.initial_page).map(|page| PageRef::Page(page.id))
}

pub fn logged_in_page(p: &Project) -> Option<PageRef> {
    let v = setting::app::LOGGED_IN_PAGE.get(p);
    let v = v.trim();
    if v.is_empty() { return None; }
    if v.starts_with(LIBRARY_REF) { return library_ref(p, v); }
    p.pages.iter().find(|page| page.id.to_string() == v || page.name == v).map(|page| PageRef::Page(page.id))
}

pub fn resolve_library_pages(merged: &mut Project) {
    let find = |p: &Project, v: &str| -> Option<u64> {
        let (_, page) = v.strip_prefix(LIBRARY_REF)?.split_once('/')?;
        p.pages.iter().find(|pg| pg.name == page).map(|pg| pg.id)
    };
    if let Some(id) = find(merged, &setting::auth::ENTRY_PAGE.get(merged)) {
        merged.initial_page = id;
        setting::auth::ENTRY_PAGE.set(merged, id.to_string());
    }
    if let Some(id) = find(merged, &setting::app::LOGGED_IN_PAGE.get(merged)) {
        setting::app::LOGGED_IN_PAGE.set(merged, id.to_string());
    }
}

pub fn firebase_set_up(p: &Project) -> bool { crate::action::online::firebase(p) }
pub fn firebase_files(p: &Project) -> bool {
    firebase_set_up(p) && (crate::run::local_backend::firebase(p) || crate::setting::project_setup::firebase::export::connected(p)
        || !setting::firebase::ANDROID_CONFIG.is_blank(p) || !setting::firebase::IOS_CONFIG.is_blank(p))
}
pub fn supabase_set_up(p: &Project) -> bool { crate::action::online::supabase(p) }
pub fn appwrite_set_up(p: &Project) -> bool { crate::setting::integration::appwrite::enabled(p) }

pub fn user_data_type(p: &Project) -> Option<&crate::core::model::DataType> {
    if !setting::auth::ASSOCIATE_DATA.on(p) { return None; }
    let name = setting::auth::USER_DATA_TYPE.get(p);
    p.data_types.iter().find(|d| d.name == name)
}

/// Returns `(severity, message, target_section)` for every Authentication prerequisite issue so both
/// UI banners and project diagnostics share one source of truth.
pub fn prerequisite_issues(p: &Project) -> Vec<(u8, String, &'static str)> {
    let mut v = vec![];
    if !enabled(p) { return v; }
    let kind = auth_type(p);
    if kind == UNSET { return v; }
    let app_store_ok = crate::setting::app_setting::mobile_deployment::app_store_ready(p);
    if google_ios_enabled(p) {
        if !app_store_ok {
            v.push((2, ERROR_IOS_GOOGLE_APP_STORE.into(), "Mobile Deployment"));
        }
        if crate::setting::app_setting::mobile_deployment::reversed_google_client_id(p).is_none() {
            v.push((1, WARNING_IOS_GOOGLE_CLIENT_ID.into(), "Mobile Deployment"));
        }
    }
    if apple_ios_enabled(p) && !app_store_ok {
        v.push((2, ERROR_IOS_APPLE_APP_STORE.into(), "Mobile Deployment"));
    }
    v
}

pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !enabled(p) { return v; }
    let kind = auth_type(p);
    if kind == UNSET { v.push((2, ERROR_NO_TYPE.into())); return v; }
    let (entry, logged) = (entry_page(p), logged_in_page(p));
    if entry.is_none() { v.push((2, ERROR_ENTRY.into())); }
    if logged.is_none() { v.push((2, ERROR_LOGGED_IN.into())); }
    match kind.as_str() {
        "Firebase Auth" if !firebase_files(p) => v.push((2, ERROR_FIREBASE.into())),
        "Supabase" if !supabase_set_up(p) => v.push((2, ERROR_SUPABASE.into())),
        "Appwrite" if !appwrite_set_up(p) => v.push((2, ERROR_APPWRITE.into())),
        "Custom" if setting::auth::ASSOCIATE_DATA.on(p) && user_data_type(p).is_none() => v.push((2, ERROR_DATA_TYPE.into())),
        _ => {}
    }
    if entry.is_some() && entry == logged { v.push((1, WARNING_SAME.into())); }
    for (sev, msg, _) in prerequisite_issues(p) {
        v.push((sev, msg));
    }
    v
}

pub const LABEL_ROW: f32 = 16.0;
pub const LABEL_GAP: f32 = 5.5;
pub const FIELD: f32 = 32.0;
pub const CARD_COLUMN: f32 = 320.0;
pub const CARD_GAP: f32 = 16.0;

pub fn xml(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

pub fn main_dart(p: &Project, main: String) -> String {
    if !enabled(p) || auth_type(p) == UNSET { return main; }
    let Some(logged) = logged_in_page(p).and_then(|r| match r { PageRef::Page(id) => p.page(id), PageRef::Library(..) => None }) else { return main };
    let n = &crate::export::codegen::Names::STANDARD;
    let entry = p.page(p.initial_page).or(p.pages.first()).map(|page| page.name.as_str()).unwrap_or("HomePage");
    if entry == logged.name { return main; }
    let (entry, logged) = (n.page_class(entry), n.page_class(&logged.name));
    main.replacen(&format!("      initialRoute: {entry}.routeName,\n"),
        &format!("      initialRoute: {}.loggedIn ? {logged}.routeName : {entry}.routeName,\n", n.variable_services), 1)
}

pub const MEMORY_SESSION: &str = "  void signIn({String? token, String? refreshToken, DateTime? expiry, String? userId, dynamic userData}) {\n    authToken = token ?? '';\n    authRefreshToken = refreshToken ?? '';\n    authTokenExpiry = expiry;\n    authUserId = userId ?? '';\n    authUserData = userData;\n    notifyListeners();\n  }\n";

pub fn session_dart(p: &Project, text: &mut String) {
    if !crate::editor::data::variable_sources::custom_auth(p) || !text.contains(MEMORY_SESSION) { return; }
    let data = match user_data_type(p) {
        Some(dt) => {
            let class = format!("{}Struct", crate::export::codegen::pascal(&dt.name));
            text.insert_str(0, &format!("import '../backend/schema/structs/{}_struct.dart';\n", crate::export::codegen::snake(&dt.name)));
            format!("userData is {class} ? userData.toMap() : userData")
        }
        None => "userData".into(),
    };
    let persist = setting::auth::PERSIST.on(p);
    let secure = persist && setting::auth::SECURE_STORAGE.on(p);
    let save = if persist { "    _saveAuthSession();\n" } else { "" };
    let mut session = format!("  void signIn({{String? token, String? refreshToken, DateTime? expiry, String? userId, dynamic userData}}) {{\n    authToken = token ?? '';\n    authRefreshToken = refreshToken ?? '';\n    authTokenExpiry = expiry;\n    authUserId = userId ?? '';\n    authUserData = {data};\n    notifyListeners();\n{save}  }}\n");
    if persist {
        let (write, read) = if secure {
            ("await const FlutterSecureStorage().write(key: _authSessionKey, value: value);", "final value = await const FlutterSecureStorage().read(key: _authSessionKey);")
        } else {
            ("await (await SharedPreferences.getInstance()).setString(_authSessionKey, value);", "final value = (await SharedPreferences.getInstance()).getString(_authSessionKey);")
        };
        session.push_str(&format!("  // Persist Auth Sessions: the session is kept on the device and given back when the app starts.
  static const _authSessionKey = 'authSession';
  Future<void> _saveAuthSession() async {{
    try {{
      final value = jsonEncode({{'token': authToken, 'refreshToken': authRefreshToken, 'expiry': authTokenExpiry?.millisecondsSinceEpoch, 'userId': authUserId, 'userData': authUserData}});
      {write}
    }} catch (error) {{
      debugPrint('Auth session not saved: $error');
    }}
  }}
  Future<void> _restoreAuthSession() async {{
    try {{
      {read}
      if (value == null || value.isEmpty) return;
      final session = jsonDecode(value) as Map<String, dynamic>;
      authToken = session['token'] as String? ?? '';
      authRefreshToken = session['refreshToken'] as String? ?? '';
      final expiry = session['expiry'] as int?;
      authTokenExpiry = expiry == null ? null : DateTime.fromMillisecondsSinceEpoch(expiry);
      authUserId = session['userId'] as String? ?? '';
      authUserData = session['userData'];
    }} catch (error) {{
      debugPrint('Auth session not restored: $error');
    }}
  }}
"));
        *text = text.replacen("  Future<void> initialize() async {\n", "  Future<void> initialize() async {\n    await _restoreAuthSession();\n", 1);
        text.insert_str(0, if secure { "import 'package:flutter_secure_storage/flutter_secure_storage.dart';\n" } else { "import 'package:shared_preferences/shared_preferences.dart';\n" });
        if !text.contains("import 'dart:convert';") { text.insert_str(0, "import 'dart:convert';\n"); }
    }
    *text = text.replacen(MEMORY_SESSION, &session, 1);
}

pub fn packages(p: &Project) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = vec![];
    if crate::editor::data::variable_sources::custom_auth(p) && setting::auth::PERSIST.on(p) {
        if setting::auth::SECURE_STORAGE.on(p) {
            v.push(("flutter_secure_storage", "any", "Store Auth Session Securely"));
        } else {
            v.push(("shared_preferences", "2.5.3", "Persist Auth Sessions"));
        }
    }
    v
}

pub fn facebook(p: &Project) -> Option<(String, String, String)> {
    if !enabled(p) || auth_type(p) != "Firebase Auth" { return None; }
    let id = setting::auth::FACEBOOK_APP_ID.str(p).trim().to_string();
    if id.is_empty() { return None; }
    let name = setting::auth::FACEBOOK_APP_NAME.str(p).trim().to_string();
    let name = if name.is_empty() { crate::setting::general::app_details::display_name(p) } else { name };
    Some((id, setting::auth::FACEBOOK_CLIENT_TOKEN.str(p).trim().to_string(), name))
}

pub fn android_strings(p: &Project) -> String {
    let Some((id, token, _)) = facebook(p) else { return String::new() };
    let s = crate::export::platform_scaffold::android_string;
    format!("    <string name=\"facebook_app_id\">{}</string>\n    <string name=\"fb_login_protocol_scheme\">fb{}</string>\n    <string name=\"facebook_client_token\">{}</string>\n", s(&id), s(&id), s(&token))
}

const AUTH_XML_START: &str = "<!-- FullApp auth -->";
const AUTH_XML_END: &str = "<!-- /FullApp auth -->";

fn strip_auth_blocks(mut s: String) -> String {
    while let Some(a) = s.find(AUTH_XML_START) {
        let Some(rel_b) = s[a..].find(AUTH_XML_END) else { break };
        let line_start = s[..a]
            .rfind('\n')
            .map(|n| n + 1)
            .filter(|&ls| s[ls..a].trim().is_empty())
            .unwrap_or(a);
        let mut after = a + rel_b + AUTH_XML_END.len();
        if s[after..].starts_with('\n') {
            after += 1;
        }
        s.replace_range(line_start..after, "");
    }
    s
}

pub fn platform_file(p: &Project, path: &str, source: String) -> String {
    let mut s = match path {
        "ios/Runner/Runner.entitlements" => {
            let mut out = strip_auth_blocks(source);
            if apple_ios_enabled(p) && !out.contains("<key>com.apple.developer.applesignin</key>") {
                if let Some(at) = out.rfind("</dict>") {
                    let line = out[..at].rfind('\n').map(|n| n + 1).unwrap_or(at);
                    let at = if out[line..at].trim().is_empty() { line } else { at };
                    out.insert_str(
                        at,
                        &format!("    {AUTH_XML_START}\n    <key>com.apple.developer.applesignin</key>\n    <array>\n        <string>Default</string>\n    </array>\n    {AUTH_XML_END}\n"),
                    );
                }
            }
            out
        }
        "ios/Runner/Info.plist" => {
            let mut out = strip_auth_blocks(source);
            if google_ios_enabled(p) {
                if let Some(scheme) = crate::setting::app_setting::mobile_deployment::reversed_google_client_id(p) {
                    let entry = format!("<string>{}</string>", xml(&scheme));
                    if !out.contains(&entry) {
                        let dict = format!("        {AUTH_XML_START}\n        <dict>\n        <key>CFBundleTypeRole</key>\n        <string>Editor</string>\n        <key>CFBundleURLSchemes</key>\n        <array>\n        {entry}\n        </array>\n        </dict>\n        {AUTH_XML_END}\n");
                        let types = "<key>CFBundleURLTypes</key>\n    <array>\n";
                        match out.find(types) {
                            Some(at) => out.insert_str(at + types.len(), &dict),
                            None => {
                                if let Some(at) = out.rfind("</dict>") {
                                    let line = out[..at].rfind('\n').map(|n| n + 1).unwrap_or(at);
                                    let at = if out[line..at].trim().is_empty() { line } else { at };
                                    out.insert_str(
                                        at,
                                        &format!("    {AUTH_XML_START}\n    <key>CFBundleURLTypes</key>\n    <array>\n        <dict>\n        <key>CFBundleTypeRole</key>\n        <string>Editor</string>\n        <key>CFBundleURLSchemes</key>\n        <array>\n        {entry}\n        </array>\n        </dict>\n    </array>\n    {AUTH_XML_END}\n"),
                                    );
                                }
                            }
                        }
                    }
                }
            }
            out
        }
        _ => source,
    };
    let Some((id, _, name)) = facebook(p) else { return s };
    match path {
        "android/app/src/main/AndroidManifest.xml" if !s.contains("com.facebook.sdk.ApplicationId") => {
            let meta = "        <meta-data android:name=\"com.facebook.sdk.ApplicationId\" android:value=\"@string/facebook_app_id\" />\n        <meta-data android:name=\"com.facebook.sdk.ClientToken\" android:value=\"@string/facebook_client_token\" />\n";
            if let Some(at) = s.rfind("    </application>") { s.insert_str(at, meta); }
            s
        }
        "ios/Runner/Info.plist" if !s.contains("<key>FacebookAppID</key>") => {
            let scheme = format!("        <dict>\n        <key>CFBundleURLSchemes</key>\n        <array>\n        <string>fb{}</string>\n        </array>\n        </dict>\n", xml(&id));
            let keys = format!("    <key>FacebookAppID</key>\n    <string>{}</string>\n    <key>FacebookClientToken</key>\n    <string>{}</string>\n    <key>FacebookDisplayName</key>\n    <string>{}</string>\n    <key>LSApplicationQueriesSchemes</key>\n    <array>\n        <string>fbapi</string>\n        <string>fb-messenger-share-api</string>\n    </array>\n",
                xml(&id), xml(setting::auth::FACEBOOK_CLIENT_TOKEN.str(p)), xml(&name));
            let types = "<key>CFBundleURLTypes</key>\n    <array>\n";
            let keys = match s.find(types) {
                Some(at) => { s.insert_str(at + types.len(), &scheme); keys }
                None => format!("    <key>CFBundleURLTypes</key>\n    <array>\n{scheme}    </array>\n{keys}"),
            };
            if let Some(at) = s.rfind("</dict>") {
                let line = s[..at].rfind('\n').map(|n| n + 1).unwrap_or(at);
                let at = if s[line..at].trim().is_empty() { line } else { at };
                s.insert_str(at, &keys);
            }
            s
        }
        _ => s,
    }
}
