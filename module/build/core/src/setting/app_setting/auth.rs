//! APP SETTINGS › Authentication as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/03-app-settings/01-authentication, 1600×1000): Enable
//! Authentication, the type (Unset, Firebase, Supabase, Custom) and its banner, the Initial Page card, the Sign In
//! Providers guides with Facebook's fields, the Custom Authentication Settings and the label tooltips; the problems
//! the original lists for them; their effect on the exported code (the opening page, Custom authentication's
//! session kept on the device, Facebook's keys in AndroidManifest.xml, strings.xml and Info.plist).
//!
//! The settings (`project.settings`): `auth.enabled`; `auth.type` (« Unset », « Firebase Auth », « Supabase »,
//! « Custom »; a project without the key is an older one, read as Firebase Auth as everywhere else); `auth.entry_page`
//! (« » while no page is chosen here, else the page's id, which also becomes `project.initial_page`; a project without
//! the key is an older one whose entry page is `project.initial_page`); `app.logged_in_page`;
//! `auth.facebook_app_name`, `auth.facebook_app_id`, `auth.facebook_client_token`; `auth.persist`,
//! `auth.secure_storage`, `auth.associate_data`, `auth.user_data_type`.
use crate::core::model::Project;
use crate::core::project_setting as setting;

/// The types as they are kept (`auth.type`) and as the list names them.
pub const TYPES: [(&str, &str); 3] = [("Firebase Auth", "Firebase"), ("Supabase", "Supabase"), ("Custom", "Custom")];
pub const UNSET: &str = "Unset";

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/authentication/";
pub const FIREBASE_DOCS: &str = "https://docs.flutterflow.io/integrations/authentication/firebase/initial-setup/";
pub const SUPABASE_DOCS: &str = "https://docs.flutterflow.io/integrations/authentication/supabase/initial-setup/";
pub const CUSTOM_DOCS: &str = "https://docs.flutterflow.io/integrations/authentication/custom-authentication/";
pub const FIREBASE_TUTORIAL: &str = "https://www.youtube.com/watch?v=tL-sYPDyhNU";
pub const SUPABASE_TUTORIAL: &str = "https://www.youtube.com/watch?v=QnXNpKWLCOU";

pub const TIP_ENTRY_PAGE: &str = "This is the page that will load if a user is not logged in.\n\nUse this for login/signup or onboarding flows.";
pub const TIP_PERSIST: &str = "Switch on to persist authentication data so that when the user re-opens the app, the auth token, refresh token, etc. is already set to the values of the previous session.\n\nDisable in order to fully self manage the authentication behavior when the app starts up (we recommend using custom actions in \"main\").";
pub const TIP_SECURE: &str = "Encrypt the persisted authentication token, refresh token, and user data using platform secure storage: Keychain on iOS, Keystore-backed encrypted storage on Android, and encrypted browser storage on Web.\n\nThis is separate from \"Secure Persisted Fields\" on the App Values page, which only covers persisted App State fields, not Custom Authentication session data.\n\nNote: on Web, encrypted storage does not protect against malicious JavaScript already running in your app's origin. For the highest security on Web, consider having your backend set the session as an HttpOnly cookie instead of returning it in the response body.";
pub const TIP_ASSOCIATE: &str = "Switch on to associate user data with a specific Data Type. If set, you'll be able to set the corresponding fields in the \"Sign In\" action and then use these fields throughout your app via the \"Authenticated User\" variable.";

// The original's messages (banners and issues panel, captures 03, 05, 08, 24, 25, 36).
pub const CHOOSE_TYPE: &str = "Choose an authentication type to set up sign in.";
pub const SAME_PAGES: &str = "Entry Page and Logged In Page should be different.";
pub const ERROR_NO_TYPE: &str = "Auth Setup — Choose an authentication type to set up sign in.";
pub const ERROR_ENTRY: &str = "Auth Page Setup — Project has authentication but Entry Page is not specified";
pub const ERROR_LOGGED_IN: &str = "Auth Page Setup — Project has authentication but Logged In Page is not specified";
pub const WARNING_SAME: &str = "Auth Page Setup — Entry Page and Logged In Page should be different.";
pub const ERROR_FIREBASE: &str = "Firebase Setup — Project uses Firebase Auth but Firebase config files are not uploaded.";
pub const ERROR_SUPABASE: &str = "Supabase Setup — Supabase must be enabled in order to use Supabase Auth.";
pub const ERROR_DATA_TYPE: &str = "Auth Setup — Authentication specifies user data type that does not exist.";

/// The Sign In Providers' guides: name, icon (font, glyph), Tutorial and Docs links (Tutorial empty: none).
pub struct Provider { pub name: &'static str, pub brand: bool, pub glyph: char, pub tutorial: &'static str, pub docs: &'static str }
pub const FIREBASE_PROVIDERS: [Provider; 6] = [
    Provider { name: "Google", brand: true, glyph: '\u{f1a0}', tutorial: "https://www.youtube.com/watch?v=xRrN0sXsAJ0", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/google-auth/" },
    Provider { name: "Apple", brand: true, glyph: '\u{f179}', tutorial: "https://www.youtube.com/watch?v=sh_GrRwk1cM", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/apple-auth/" },
    Provider { name: "Email", brand: false, glyph: '\u{e10f}', tutorial: "", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/email-auth/" },
    Provider { name: "Facebook", brand: true, glyph: '\u{f09a}', tutorial: "https://www.youtube.com/watch?v=k9WDMs0uyKw", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/facebook-auth/" },
    Provider { name: "Phone", brand: false, glyph: '\u{e163}', tutorial: "https://www.youtube.com/watch?v=hWDwlbIPRMM", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/phone-auth/" },
    Provider { name: "Anonymous", brand: false, glyph: '\u{e19f}', tutorial: "", docs: "https://docs.flutterflow.io/integrations/authentication/firebase/anonymous-auth/" },
];
pub const SUPABASE_PROVIDERS: [Provider; 3] = [
    Provider { name: "Google", brand: true, glyph: '\u{f1a0}', tutorial: "", docs: "https://docs.flutterflow.io/integrations/authentication/supabase/google-auth/" },
    Provider { name: "Apple", brand: true, glyph: '\u{f179}', tutorial: "", docs: "https://docs.flutterflow.io/integrations/authentication/supabase/apple-auth/" },
    Provider { name: "Email", brand: false, glyph: '\u{e10f}', tutorial: "", docs: "https://docs.flutterflow.io/integrations/authentication/supabase/email-auth/" },
];

// ------------------------------------------------------------------------------------------------ the settings

pub fn enabled(p: &Project) -> bool { setting::auth::ENABLED.on(p) }

/// The type kept: « Unset », « Firebase Auth », « Supabase » or « Custom » (an older project without the key:
/// Firebase Auth, as the rest of FullApp reads it).
pub fn auth_type(p: &Project) -> String {
    let t = setting::auth::TYPE.get(p);
    if TYPES.iter().any(|(k, _)| *k == t) { t } else { UNSET.into() }
}

/// Enable Authentication: turned on for the first time (no type kept yet), the type is Unset and no Entry Page is
/// chosen, as in the original; turned off, the type, the pages and the Custom settings stay (they come back).
pub fn set_enabled(p: &mut Project, on: bool) {
    setting::auth::ENABLED.set(p, on);
    if on && !setting::auth::TYPE.is_set(p) {
        setting::auth::TYPE.set(p, UNSET);
        if !setting::auth::ENTRY_PAGE.is_set(p) { setting::auth::ENTRY_PAGE.set(p, ""); }
    }
}

/// A page the lists offer: one of the app's, or one of a library it depends on (Project Dependencies), kept as the
/// library's id and the page's name since the library's pages get their ids when the export adds them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageRef { Page(u64), Library(String, String) }
pub const LIBRARY_REF: &str = "library:";

/// The pages of the libraries the project depends on, (library id, page name), as their content was kept.
pub fn library_pages(p: &Project) -> Vec<(String, String)> {
    crate::setting::project_setup::dependency::model::library_deps(p).into_iter()
        .filter_map(|d| crate::setting::project_setup::dependency::model::vendored(p, &d.id).map(|c| (d.id, c)))
        .flat_map(|(id, c)| c.pages.into_iter().map(move |page| (id.clone(), page.name)))
        .collect()
}
/// A library page as the original lists it: « waveform_display_qz4b4f.WaveformDemo ».
pub fn library_label(id: &str, page: &str) -> String { format!("{}.{}", id.replace('-', "_"), page) }
pub fn library_ref(p: &Project, value: &str) -> Option<PageRef> {
    let (id, page) = value.strip_prefix(LIBRARY_REF)?.split_once('/')?;
    library_pages(p).iter().any(|(i, n)| i == id && n == page).then(|| PageRef::Library(id.into(), page.into()))
}

/// The Entry Page chosen here: a library page, else the app's entry page (`project.initial_page`) once one is
/// chosen; none while the key is kept empty (« No page selected ») or names a library page no longer there.
pub fn entry_page(p: &Project) -> Option<PageRef> {
    let v = setting::auth::ENTRY_PAGE.raw(p).map(|v| v.trim().to_string());
    if let Some(v) = &v {
        if v.is_empty() { return None; }
        if v.starts_with(LIBRARY_REF) { return library_ref(p, v); }
    }
    p.page(p.initial_page).map(|page| PageRef::Page(page.id))
}

/// The Logged In Page (`app.logged_in_page`: a page's id, a library page's reference; an older project may keep
/// the page's name).
pub fn logged_in_page(p: &Project) -> Option<PageRef> {
    let v = setting::app::LOGGED_IN_PAGE.get(p);
    let v = v.trim();
    if v.is_empty() { return None; }
    if v.starts_with(LIBRARY_REF) { return library_ref(p, v); }
    p.pages.iter().find(|page| page.id.to_string() == v || page.name == v).map(|page| PageRef::Page(page.id))
}

/// Once the export has added the libraries' pages (crate::setting::project_setup::dependency::model::with_libraries, `merged`), the library
/// pages chosen here become the app's: the Entry Page its entry page, the Logged In Page its page's id.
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

/// Whether Firebase has been set up (Settings › Firebase: a project), and whether its config files are there.
pub fn firebase_set_up(p: &Project) -> bool { crate::action::online::firebase(p) }
pub fn firebase_files(p: &Project) -> bool {
    firebase_set_up(p) && (crate::run::local_backend::firebase(p) || !setting::firebase::ANDROID_CONFIG.is_blank(p) || !setting::firebase::IOS_CONFIG.is_blank(p))
}
pub fn supabase_set_up(p: &Project) -> bool { crate::action::online::supabase(p) }

/// The Data Type associated with the signed-in user (Custom, Associate User Data Type), when it exists.
pub fn user_data_type(p: &Project) -> Option<&crate::core::model::DataType> {
    if !setting::auth::ASSOCIATE_DATA.on(p) { return None; }
    let name = setting::auth::USER_DATA_TYPE.get(p);
    p.data_types.iter().find(|d| d.name == name)
}

/// The problems the original's issues panel lists for these settings (2 error, 1 warning).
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
        "Custom" if setting::auth::ASSOCIATE_DATA.on(p) && user_data_type(p).is_none() => v.push((2, ERROR_DATA_TYPE.into())),
        _ => {}
    }
    if entry.is_some() && entry == logged { v.push((1, WARNING_SAME.into())); }
    v
}

// ------------------------------------------------------------------------------------------------ the page

pub const LABEL_ROW: f32 = 16.0;
pub const LABEL_GAP: f32 = 5.5;
pub const FIELD: f32 = 32.0;
/// A column of the cards (433…753), the gap between two, the card's width (409…1449).
pub const CARD_COLUMN: f32 = 320.0;
pub const CARD_GAP: f32 = 16.0;

// ------------------------------------------------------------------------------------------------ the export

pub fn xml(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

/// lib/main.dart (crate::export::codegen::main_file) with these settings: with authentication on and a Logged In Page, a
/// signed-in user opens on it, a signed-out one on the Entry Page.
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

/// Custom authentication's session as crate::editor::data::variable_sources writes it (kept in memory).
pub const MEMORY_SESSION: &str = "  void signIn({String? token, String? refreshToken, DateTime? expiry, String? userId, dynamic userData}) {\n    authToken = token ?? '';\n    authRefreshToken = refreshToken ?? '';\n    authTokenExpiry = expiry;\n    authUserId = userId ?? '';\n    authUserData = userData;\n    notifyListeners();\n  }\n";

/// lib/core/variable_sources.dart with Custom authentication's settings: Persist Auth Sessions keeps the session on
/// the device and gives it back when the app starts (Store Auth Session Securely: flutter_secure_storage, else
/// shared_preferences); Associate User Data Type keeps the user data as that Data Type's map.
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

/// The packages these settings add (crate::setting::project_setup::dependency::model::detected_dependencies).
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

/// Facebook's keys when the app signs in with Firebase and Facebook App ID is set: (app id, client token, name).
pub fn facebook(p: &Project) -> Option<(String, String, String)> {
    if !enabled(p) || auth_type(p) != "Firebase Auth" { return None; }
    let id = setting::auth::FACEBOOK_APP_ID.str(p).trim().to_string();
    if id.is_empty() { return None; }
    let name = setting::auth::FACEBOOK_APP_NAME.str(p).trim().to_string();
    let name = if name.is_empty() { crate::setting::general::app_details::display_name(p) } else { name };
    Some((id, setting::auth::FACEBOOK_CLIENT_TOKEN.str(p).trim().to_string(), name))
}

/// android/app/src/main/res/values/strings.xml's lines for Facebook (the manifest names them).
pub fn android_strings(p: &Project) -> String {
    let Some((id, token, _)) = facebook(p) else { return String::new() };
    let s = crate::export::platform_scaffold::android_string;
    format!("    <string name=\"facebook_app_id\">{}</string>\n    <string name=\"fb_login_protocol_scheme\">fb{}</string>\n    <string name=\"facebook_client_token\">{}</string>\n", s(&id), s(&id), s(&token))
}

/// AndroidManifest.xml and Info.plist (crate::editor::code::file_editor::render) with Facebook's keys: the SDK's meta-data in the
/// manifest; FacebookAppID, FacebookClientToken, FacebookDisplayName, the `fb<id>` URL scheme and the schemes the SDK
/// queries in Info.plist. Already there (a source written by hand), nothing is added.
pub fn platform_file(p: &Project, path: &str, source: String) -> String {
    let Some((id, _, name)) = facebook(p) else { return source };
    match path {
        "android/app/src/main/AndroidManifest.xml" if !source.contains("com.facebook.sdk.ApplicationId") => {
            let meta = "        <meta-data android:name=\"com.facebook.sdk.ApplicationId\" android:value=\"@string/facebook_app_id\" />\n        <meta-data android:name=\"com.facebook.sdk.ClientToken\" android:value=\"@string/facebook_client_token\" />\n";
            match source.rfind("    </application>") {
                Some(at) => { let mut s = source; s.insert_str(at, meta); s }
                None => source,
            }
        }
        "ios/Runner/Info.plist" if !source.contains("<key>FacebookAppID</key>") => {
            let mut s = source;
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
        _ => source,
    }
}
