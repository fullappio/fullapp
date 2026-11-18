//! App settings, laid out like the original's app_settings_page: a list of sections in groups (GENERAL, PROJECT
//! SETUP, APP SETTINGS, DYNAMIC LINKS, IN APP PURCHASE, INTEGRATIONS) and the selected section's settings. Only the
//! sections are editable locally. Labels are the original's where its program has them (see MECHANICS.md).
//! Values live in `Project.settings`; a few are the project's own fields (name, package, pages, nav bar...).

use crate::app::*;
use crate::model::*;
use egui::{vec2, Color32, RichText, Stroke, Ui};

#[derive(Clone, Copy)]
pub enum F {
    Text,
    Secret,
    Multi,
    Bool,
    Number,
    Choice(&'static [&'static str]),
    Color,
    File,
    Asset,
    Page,
    /// A table: one column per name; stored as JSON rows.
    List(&'static [&'static str]),
    /// A line of explanation.
    Note,
    /// An action the original runs on its servers (shown, not run here).
    Cloud,
    /// Fields that are the project's own data.
    Special(&'static str),
}

pub struct Field {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: F,
    pub default: &'static str,
    pub help: &'static str,
}

pub struct Section {
    pub group: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub fields: &'static [Field],
}

const fn f(key: &'static str, label: &'static str, kind: F, default: &'static str, help: &'static str) -> Field {
    Field { key, label, kind, default, help }
}

const PERMS: &[&str] = &["Camera", "Microphone", "Photo Library", "Location", "Contacts", "Calendar", "Bluetooth", "Notifications"];

/// Each permission's iOS Info.plist key, Android permission and default message. Keys and the camera, microphone
/// and location messages are the original's texts (NSCameraUsageDescription 0x4156320, NSMicrophoneUsageDescription
/// 0x3fd5de0, NSPhotoLibraryUsageDescription 0x4188370, NSLocationWhenInUseUsageDescription 0x40b6a00,
/// NSBluetoothAlwaysUsageDescription 0x4254440; messages 0x4088eb0, 0x4057760, 0x3dcd0a0); the others are estimated.
pub fn permission_info(name: &str) -> (Option<&'static str>, Option<&'static str>, &'static str) {
    match name {
        "Camera" => (Some("NSCameraUsageDescription"), Some("android.permission.CAMERA"), "In order to stream a video, this app requires permission to access the camera."),
        "Microphone" => (Some("NSMicrophoneUsageDescription"), Some("android.permission.RECORD_AUDIO"), "This app requires permissions to record audio."),
        "Photo Library" => (Some("NSPhotoLibraryUsageDescription"), Some("android.permission.READ_MEDIA_IMAGES"), "This app requires access to your photo library to pick pictures."),
        "Location" => (Some("NSLocationWhenInUseUsageDescription"), Some("android.permission.ACCESS_FINE_LOCATION"), "In order to search nearby, this app requires access to your current location."),
        "Contacts" => (Some("NSContactsUsageDescription"), Some("android.permission.READ_CONTACTS"), "This app requires access to your contacts."),
        "Calendar" => (Some("NSCalendarsFullAccessUsageDescription"), Some("android.permission.READ_CALENDAR"), "This app requires access to your calendar."),
        "Bluetooth" => (Some("NSBluetoothAlwaysUsageDescription"), Some("android.permission.BLUETOOTH_CONNECT"), "This app requires Bluetooth to connect to nearby devices."),
        "Notifications" => (None, Some("android.permission.POST_NOTIFICATIONS"), "This app sends you notifications."),
        "Background Location" => (Some("NSLocationAlwaysAndWhenInUseUsageDescription"), Some("android.permission.ACCESS_BACKGROUND_LOCATION"), "This app uses your location in the background."),
        "Photo Library Add" => (Some("NSPhotoLibraryAddUsageDescription"), None, "This app saves images to your photo library."),
        "Speech Recognition" => (Some("NSSpeechRecognitionUsageDescription"), None, "This app converts your speech into text."),
        "Motion" => (Some("NSMotionUsageDescription"), Some("android.permission.ACTIVITY_RECOGNITION"), "This app uses motion and fitness data."),
        "Face ID" => (Some("NSFaceIDUsageDescription"), Some("android.permission.USE_BIOMETRIC"), "This app requires permissions to perform a biometric verification."),
        "App Tracking" => (Some("NSUserTrackingUsageDescription"), None, "Allow this app to track activity for personalized content."),
        "Storage" => (None, Some("android.permission.READ_EXTERNAL_STORAGE"), ""),
        "Media Video" => (None, Some("android.permission.READ_MEDIA_VIDEO"), ""),
        "Media Audio" => (None, Some("android.permission.READ_MEDIA_AUDIO"), ""),
        "Exact Alarms" => (None, Some("android.permission.SCHEDULE_EXACT_ALARM"), ""),
        _ => (None, None, ""),
    }
}

/// Enabled built-in and custom platform permissions.
pub fn enabled_permissions(p: &Project) -> Vec<crate::project_settings::Permission> {
    crate::project_settings::permissions(p)
}
pub fn patch_permissions(dir: &std::path::Path, perms: &[crate::project_settings::Permission]) -> Vec<String> {
    crate::project_settings::patch_permissions(dir, perms)
}

/// The original's checks for a section, as plain warnings.
pub fn warnings(p: &Project, section: &str) -> Vec<&'static str> {
    let on = |k: &str| get(p, k, "false") == "true";
    let empty = |k: &str| get(p, k, "").trim().is_empty();
    let mut w = vec![];
    match section {
        "Push Notifications" if on("push.enabled") => {
            // Original message at App.framework 0x4128f40 requires both conditions.
            // Use the same default as the Users Collection editor field.
            if !(on("auth.enabled") && get(p, "auth.type", "Firebase Auth") == "Firebase Auth")
                || get(p, "auth.users_collection", "users").trim().is_empty()
            {
                w.push("In order to use push notifications, the project must use Firebase Auth and have a Users Collection configured.");
            }
            w.push("Your Firebase project must be on the Blaze plan in order to successfully deploy.");
        }
        "Web Deployment" if get(p, "platform.web", "true") != "true" => w.push("You must enable the web platform in settings\nin order to publish to the web."),
        // Original App.framework message data 0x3d7af40 states both requirements.
        "Custom Domain" if crate::schema::env_name(&p.current_env) != "Production"
            || get(p, "collab.current_branch", "main") != "main" => {
            w.push("Custom Domain Publishing is only available on main branch and in production environment.");
        }
        "Authentication" if on("auth.enabled") && get(p, "auth.type", "Firebase Auth") == "Supabase" && !on("supabase.enabled") => w.push("Supabase must be enabled in order to use Supabase Auth."),
        "AdMob" if on("admob.enabled") && empty("admob.android_app") && empty("admob.ios_app") => w.push("Set AdMob App Keys in the Settings in order to use these actions."),
        "Gemini" => w.extend(crate::provider_pages::gemini_errors(p)),
        "Links" if !on("dl.enabled") => w.push("Enable FlutterFlow Dynamic Links in Settings in order to use this action."),
        "Permissions" => w.push("Permission handling is not currently supported for web."),
        "App Assets" if empty("assets.error_image") => w.push("In order to be able to use placeholder error image please define one in app assets"),
        "Mobile Deployment" if empty("deploy.team_id") || empty("deploy.asc_issuer") || empty("deploy.asc_key") || empty("deploy.play_service_account") => {
            w.push("Must specify all necessary fields in order to deploy.")
        }
        "Firebase" if empty("firebase.project_id") => w.push("In order to use Firebase in your app, you will need to enable this and setup a Firebase project. You can also do this later in the Settings page."),
        _ => {}
    }
    w
}

pub const SECTIONS: &[Section] = &[
    // ---------------------------------------------------------------- GENERAL
    Section {
        group: "GENERAL",
        name: "App Details",
        icon: "settings_suggest",
        fields: &[
            f("", "Project Name", F::Special("name"), "", ""),
            f("app.description", "Project Description", F::Text, "", ""),
            f("", "App Names", F::Note, "", ""),
            f("", "Package Name", F::Special("package"), "", ""),
            f("app.display_name", "Display Name", F::Text, "", ""),
            f("app.platform_names", "Use different names per platform", F::Bool, "false", ""),
            f("app.android_name", "Android Display Name", F::Text, "", ""),
            f("app.ios_name", "iOS Display Name", F::Text, "", ""),
            f("app.web_name", "Web Display Name", F::Text, "", ""),
            f("", "Pinned FlutterFlow Studio Version", F::Note, "", ""),
            f("app.pin_version", "Pin Studio Version", F::Bool, "false", "Keep the project on the selected Studio version."),
            f("app.pinned_version", "Studio Version", F::Text, "current", ""),
            f("", "Initial Page", F::Note, "", ""),
            f("", "Entry Page", F::Special("initial_page"), "", ""),
            f("app.logged_in_page", "Logged In Page", F::Page, "", ""),
            f("", "Download Settings", F::Note, "", ""),
            f("download.dart_fix", "Run dart fix", F::Bool, "false", ""),
            f("download.unused_assets", "Download Unused Project Assets", F::Bool, "false", ""),
            f("download.minify", "Minify Generated Code", F::Bool, "false", ""),
            // TextSelectionSettingsWidget (0x2621f24).
            f("app.text_selection", "Enable Text Selection", F::Bool, "false", "Whether to make all text in the app selectable by wrapping the app in a SelectionArea.\n\nWhen enabled, the \"Selectable\" option on individual Text widgets has no additional effect.\n\nOn pages with a large amount of text, especially long non-scrolling layouts, enabling this can add rendering overhead, most noticeably on web and desktop. Test your text-heavy pages after turning it on, or consider lazy-loading long layouts with ListView/GridView."),
            f("", "Routing & Deep Linking", F::Note, "", ""),
            f("app.routing", "Enable Deep Linking", F::Bool, "false", ""),
            f("routing.scheme", "URL Scheme", F::Text, "", ""),
            f("routing.host", "Host / Domain", F::Text, "", ""),
            f("routing.custom_scheme", "Use Custom URL Scheme", F::Bool, "false", ""),
            f("routing.custom_scheme_value", "Custom URL Scheme", F::Text, "", ""),
            f("routing.override_transition", "Override Default Transition", F::Bool, "false", ""),
            f("routing.transition", "Default Transition", F::Choice(&["Fade", "Right to Left", "Left to Right", "Top to Bottom", "Bottom to Top", "Scale", "None"]), "Fade", ""),
            f("routing.transition_ms", "Transition Duration (ms)", F::Number, "300", ""),
            f("routing.observers", "Enable Route Observers", F::Bool, "false", ""),
            f("routing.auth_default", "Require Authentication by Default", F::Bool, "false", ""),
            f("", "Display Settings", F::Note, "", ""),
            f("app.orientation", "Lock Orientation", F::Choice(&["None", "Portrait", "Landscape"]), "None", ""),
            f("display.text_scale", "Allow Font Scaling", F::Bool, "true", ""),
            f("display.limit_text_scale", "Limit Font Scaling", F::Bool, "false", ""),
            f("display.max_text_scale", "Maximum Font Scale (%)", F::Number, "130", ""),
            f("display.text_selectable", "Selectable Text", F::Bool, "false", ""),
            f("display.persist_keyboard", "Persist Keyboard Across Pages", F::Bool, "false", ""),
            f("display.hide_keyboard", "Dismiss Keyboard on Tap", F::Bool, "true", ""),
            f("display.status_bar", "Show Status Bar", F::Bool, "true", ""),
            f("display.status_style", "Status Bar Style", F::Choice(&["Automatic", "Light", "Dark"]), "Automatic", ""),
            f("app.version", "Version", F::Text, "1.0.0", ""),
            f("app.build", "Build Number", F::Number, "1", ""),
        ],
    },
    Section {
        group: "GENERAL",
        name: "App Assets",
        icon: "perm_media",
        fields: &[
            f("assets.launcher_icon", "Launcher Icon", F::Asset, "", "1024 × 1024 PNG, no transparency for iOS."),
            f("assets.adaptive_icon", "Android Adaptive Icon (foreground)", F::Asset, "", ""),
            f("assets.splash_image", "Splash Image", F::Asset, "", "Shown while the app starts."),
            f("assets.splash_color", "Splash Background Color", F::Color, "#FFFFFF", ""),
            f("assets.loading_indicator", "Loading Indicator", F::Choice(&["Circular", "Linear", "Three Bounce", "Fading Circle", "Pulse", "Wave", "Image"]), "Circular", "Shown while a page loads its data."),
            f("assets.loading_color", "Loading Indicator Color", F::Color, "#4B39EF", ""),
            f("assets.loading_size", "Loading Indicator Size", F::Number, "40", ""),
            f("assets.loading_image", "Loading Image", F::Asset, "", ""),
            f("assets.error_image", "Error Image", F::Asset, "", "Shown when an image can't load."),
            f("assets.favicon", "Favicon", F::Asset, "", "Web only."),
            f("", "Splash", F::Note, "", ""),
            f("assets.splash_enabled", "Enable Splash Screen", F::Bool, "true", ""),
            f("assets.splash_dark", "Use Different Image in Dark Mode", F::Bool, "false", ""),
            f("assets.splash_dark_image", "Dark Mode Splash Image", F::Asset, "", ""),
            f("assets.splash_dark_color", "Dark Mode Background Color", F::Color, "#14181B", ""),
            f("assets.splash_width", "Splash Image Width", F::Number, "200", ""),
            f("assets.splash_height", "Splash Image Height", F::Number, "200", ""),
            f("assets.splash_duration", "Minimum Splash Duration (ms)", F::Number, crate::settings_visual::DEFAULT_MIN_SPLASH_DURATION, ""),
            f("assets.splash_fit", "Image Fit", F::Choice(&["Contain", "Cover", "Fill", "Fit Width", "Fit Height"]), "Contain", ""),
            f("assets.adaptive_background", "Android Adaptive Icon Background", F::Color, "#FFFFFF", ""),
        ],
    },
    Section {
        group: "GENERAL",
        name: "Nav Bar & App Bar",
        icon: "web_asset",
        fields: &[
            f("", "Show Nav Bar", F::Special("show_nav_bar"), "", "A bottom navigation bar on the pages chosen below."),
            f("navbar.style", "Nav Bar Style", F::Choice(&["Material 3", "Google Nav Bar", "Floating", "Custom Nav Bar Component"]), "Material 3", ""),
            f("navbar.background", "Background Color", F::Color, "#FFFFFF", ""),
            f("navbar.selected", "Selected Icon Color", F::Color, "#4B39EF", ""),
            f("navbar.unselected", "Unselected Icon Color", F::Color, "#57636C", ""),
            f("navbar.labels", "Show Labels", F::Bool, "false", ""),
            f("navbar.label_size", "Label Font Size", F::Number, "12", ""),
            f("navbar.indicator", "Selected Tab Background", F::Color, "#E8E4FF", ""),
            f("", "Pages on the Nav Bar", F::Special("nav_items"), "", ""),
            f("appbar.background", "Default App Bar Color", F::Color, "#4B39EF", "Pages with an app bar start with this."),
            f("appbar.back", "Back Button", F::Choice(&["Arrow", "Chevron", "Hidden"]), "Arrow", ""),
            f("appbar.center_title", "Center Title", F::Bool, "false", ""),
            f("navbar.height", "Nav Bar Height", F::Number, "60", ""),
            f("navbar.icon_size", "Icon Size", F::Number, "24", ""),
            f("navbar.elevation", "Elevation", F::Number, "0", ""),
            f("navbar.border", "Border Color", F::Color, "#EEEEEE", ""),
            f("appbar.height", "App Bar Height", F::Number, "56", ""),
            f("appbar.elevation", "App Bar Elevation", F::Number, "2", ""),
            f("appbar.title_color", "Title Color", F::Color, "#FFFFFF", ""),
            f("appbar.title_size", "Title Font Size", F::Number, "22", ""),
            f("appbar.icon_color", "Leading Icon Color", F::Color, "#FFFFFF", ""),
            f("appbar.show", "Show App Bar by Default", F::Bool, "true", ""),
        ],
    },
    Section {
        group: "GENERAL",
        name: "Walkthroughs",
        icon: "route",
        fields: &[
            f("walk.enabled", "Enable Walkthroughs", F::Bool, "false", "Guided tours that highlight widgets one after the other."),
            f("walk.list", "Walkthroughs", F::List(&["Name", "Page", "Steps"]), "", "Start one with the Start Walkthrough action."),
            f("walk.skip", "Show Skip Button", F::Bool, "true", ""),
        ],
    },
    // ---------------------------------------------------------------- PROJECT SETUP
    Section {
        group: "PROJECT SETUP",
        name: "Collaboration",
        icon: "group",
        fields: &[
            f("collab.people", "Collaborators", F::List(&["Email", "Role"]), "", "Role: Editor or Viewer."),
            f("collab.branching", "Enable Branching", F::Bool, "false", "Work on a copy of the project and merge it back."),
            f("", "", F::Cloud, "Invite", "Share a project file and manage collaborators locally without Firebase."),
            f("collab.link", "Project Share Link", F::Text, "", ""),
            f("collab.public", "Make Project Public", F::Bool, "false", ""),
            f("collab.clone", "Allow Project Cloning", F::Bool, "false", ""),
        ],
    },
    Section {
        group: "PROJECT SETUP",
        name: "Firebase",
        icon: "local_fire_department",
        fields: &[
            f("firebase.project_id", "Firebase Project ID", F::Text, "", ""),
            f("firebase.region", "Region", F::Choice(&["us-central1", "us-east1", "europe-west1", "europe-west3", "asia-northeast1", "asia-south1"]), "us-central1", "Where cloud functions run."),
            f("firebase.storage", "Firebase Storage", F::Bool, "false", ""),
            f("firebase.android_config", "google-services.json", F::File, "", ""),
            f("firebase.ios_config", "GoogleService-Info.plist", F::File, "", ""),
            f("", "", F::Cloud, "Connect Firebase", "Connecting and \"Generate Config Files\" use your Google account online."),
            f("", "Firebase Storage", F::Note, "", ""),
            f("firebase.storage_bucket", "Storage Bucket", F::Text, "", ""),
            f("firebase.storage_private", "Private Files", F::Bool, "false", ""),
            f("firebase.storage_auth", "Require Authentication for Uploads", F::Bool, "true", ""),
            f("", "Advanced Settings", F::Note, "", ""),
            f("firebase.remote_config", "Enable Remote Config", F::Bool, "false", ""),
            f("firebase.crashlytics", "Enable Crashlytics", F::Bool, "false", ""),
            f("firebase.app_check", "Enable App Check", F::Bool, "false", ""),
            f("firebase.perf", "Enable Performance Monitoring", F::Bool, "false", ""),
        ],
    },
    Section {
        group: "PROJECT SETUP",
        name: "Languages",
        icon: "translate",
        fields: &[
            f("lang.list", "Languages", F::Special("languages"), "", "Select the languages available in your app."),
            f("lang.persist", "Persist Selection", F::Bool, "false", ""),
            f("lang.translations", "Translations", F::List(&["Key", "Language", "Translation"]), "", ""),
            f("lang.auto_translate", "Translate with Google Translate", F::Bool, "false", ""),
        ],
    },
    Section {
        group: "PROJECT SETUP",
        name: "Platforms",
        icon: "devices",
        fields: &[
            f("platform.android", "Android", F::Bool, "true", ""),
            f("platform.ios", "iOS", F::Bool, "true", ""),
            f("platform.web", "Web", F::Bool, "true", "Web (enables deep linking)"),
            f("platform.macos", "macOS (alpha)", F::Bool, "false", ""),
            f("platform.windows", "Windows (alpha)", F::Bool, "false", ""),
            f("platform.linux", "Linux", F::Bool, "false", ""),
            f("", "Advanced Android Settings", F::Note, "", ""),
            f("android.min_sdk", "Minimum SDK Version", F::Number, "24", ""),
            f("android.target_sdk", "Target SDK Version", F::Number, "35", ""),
            f("android.compile_sdk", "Compile SDK Version", F::Number, "35", ""),
            f("android.kotlin", "Kotlin Version", F::Text, "", ""),
            f("android.broad_media", "Request Broad Access to Media", F::Bool, "false", ""),
            f("", "Advanced iOS Settings", F::Note, "", ""),
            f("ios.deployment_target", "Minimum iOS Version", F::Text, "15.0", ""),
            f("ios.ipad", "Disable iPad Support", F::Bool, "true", ""),
            f("ios.disable_spm", "Disable Swift Package Manager", F::Bool, "false", ""),
        ],
    },
    Section {
        group: "PROJECT SETUP",
        name: "Permissions",
        icon: "verified_user",
        fields: &[f("perm.table", "", F::Special("permissions"), "", "Turn on what the app asks for; the Permission Message is what people read.")],
    },
    Section {
        group: "PROJECT SETUP",
        name: "Project Dependencies",
        icon: "extension",
        fields: &[
            f("deps.custom", "Custom Pub Dependencies", F::List(&["Package", "Version"]), "", "Added to pubspec.yaml when you export or run the code."),
            f("", "FlutterFlow Pub Dependencies", F::Special("used_packages"), "", ""),
            f("deps.libraries", "FlutterFlow Libraries", F::List(&["Name", "Project ID", "Version"]), "", ""),
            f("deps.classes", "Custom Class Sources", F::List(&["Name", "Import Path"]), "", ""),
        ],
    },
    Section {
        group: "PROJECT SETUP",
        name: "Dev Environments",
        icon: "tune",
        fields: &[
            f("", "Current Environment", F::Special("environment"), "", "Values in App Values › Environment Values follow it."),
            f("env.manage", "Environments", F::List(&["Name", "Description"]), "", ""),
            f("", "Environment Values", F::Note, "", ""),
        ],
    },
    // ---------------------------------------------------------------- APP SETTINGS
    Section {
        group: "APP SETTINGS",
        name: "Authentication",
        icon: "lock",
        fields: &[
            f("auth.enabled", "Enable Authentication", F::Bool, "false", ""),
            f("auth.type", "Authentication Type", F::Choice(&["Firebase Auth", "Supabase", "Custom"]), "Firebase Auth", ""),
            f("", "Entry Page", F::Special("initial_page"), "", "Shown to people who aren't signed in."),
            f("app.logged_in_page", "Logged In Page", F::Page, "", ""),
            f("auth.users_collection", "Users Collection", F::Text, "users", "Collection used for signed-in user records."),
            f("auth.persist", "Persist Auth Sessions", F::Bool, "true", ""),
            f("auth.associate_data", "Associate User Data Type", F::Bool, "false", ""),
            f("auth.user_data_type", "User Data Type", F::Text, "", ""),
        ],
    },
    Section {
        group: "APP SETTINGS",
        name: "Push Notifications",
        icon: "notifications",
        fields: &[
            f("push.enabled", "Enable Push Notifications", F::Bool, "false", ""),
            f("push.scheduling", "Allow Scheduling", F::Bool, "false", ""),
            f("push.permission_on_launch", "Automatically Prompt Users for Permission", F::Bool, "true", ""),
            f("", "Deployment Status", F::Note, "", ""),
            f("", "", F::Cloud, "Deploy", "Sending notifications needs FlutterFlow's cloud functions in your Firebase project."),
        ],
    },
    Section {
        group: "APP SETTINGS",
        name: "Mobile Deployment",
        icon: "rocket_launch",
        fields: &[
            f("", "App Store", F::Note, "", ""),
            f("deploy.version", "App Version (Version Name)", F::Text, "1.0.0", ""),
            f("deploy.build", "Build Number (Version Code)", F::Number, "", ""),
            f("deploy.asc_issuer", "Issuer ID", F::Text, "", ""),
            f("deploy.asc_private_key", "Private Key", F::File, "", ""),
            f("deploy.asc_key_id", "Key ID", F::Text, "", ""),
            f("deploy.app_id", "App ID", F::Text, "", ""),
            f("", "", F::Cloud, "Deploy to App Store", "Uploads go through FlutterFlow's build servers; locally, build with Local Run or Xcode."),
            f("", "Google Play", F::Note, "", ""),
            f("deploy.play_service_account", "Service Account Credentials", F::File, "", ""),
            f("deploy.track", "Google Play Track", F::Choice(&["internal", "alpha", "beta", "production"]), "internal", ""),
            f("", "", F::Cloud, "Deploy to Google Play", ""),
            f("", "Privacy Manifest", F::Note, "", ""),
            f("privacy.tracking", "App Uses Tracking", F::Bool, "false", ""),
            f("privacy.domains", "Tracking Domains", F::List(&["Domain"]), "", ""),
            f("privacy.data", "Collected Data Types", F::List(&["Type", "Purpose", "Linked to User"]), "", ""),
            f("privacy.apis", "Required Reason APIs", F::List(&["Category", "Reason"]), "", ""),
        ],
    },
    Section {
        group: "APP SETTINGS",
        name: "Web Deployment",
        icon: "language",
        fields: &[
            f("web.title", "Page Title", F::Text, "", "Shown in the browser tab."),
            f("web.description", "Site Description", F::Multi, "", ""),
            f("web.seo_title", "SEO Title", F::Text, "", ""),
            f("web.subdomain", "Site URL", F::Text, "", "<name>.flutterflow.app"),
            f("web.domain", "Custom Domain", F::Text, "", ""),
            f("web.renderer", "Web Renderer", F::Choice(&["CanvasKit", "Auto", "HTML"]), "CanvasKit", ""),
            f("", "", F::Cloud, "Publish", "Publishing to the domain(s) uses FlutterFlow's hosting; locally, build with Local Run."),
            f("web.social_image", "Social Share Image URL", F::Text, "", ""),
            f("web.indexing", "Allow Search Engine Indexing", F::Bool, "false", ""),
            f("web.pwa", "Enable PWA", F::Bool, "false", ""),
            f("web.watermark", "Show Watermark", F::Bool, "true", ""),
            f("web.showcasing", "Allow Showcasing", F::Bool, "false", ""),
            f("web.individual_titles", "Individual Page Titles", F::Bool, "false", ""),
            f("web.custom_headers", "Custom Headers", F::Multi, "", ""),
        ],
    },
    Section {
        group: "APP SETTINGS",
        name: "Publish as Library",
        icon: "inventory",
        fields: &[
            f("", "Publish as Library", F::Cloud, "Publish", "Requires FlutterFlow's library publishing service."),
            f("lib.values", "Library Values", F::List(&["Name", "Type", "Default"]), "", "Values the projects using the library set."),
            f("lib.version", "Library Version", F::Text, "0.0.1", ""),
            f("lib.description", "Library Description", F::Multi, "", ""),
            f("", "Publish History", F::Note, "", ""),
        ],
    },
    // ---------------------------------------------------------------- DYNAMIC LINKS
    Section {
        group: "DYNAMIC LINKS",
        name: "Setup",
        icon: "link",
        fields: &[
            f("dl.enabled", "Enable FlutterFlow Dynamic Links", F::Bool, "false", ""),
            f("", "Link domain", F::Note, "", "Assigned when the app is registered."),
            f("dl.sha256", "SHA-256 fingerprints", F::List(&["Fingerprint"]), "", ""),
            f("dl.team_id", "Apple Team ID", F::Text, "", "Needed for iOS associated domains."),
            f("dl.app_store_id", "App Store ID (optional)", F::Text, "", ""),
            f("dl.web_url", "Web app URL", F::Text, "", ""),
            f("dl.skip_preview", "Skip Preview Page", F::Bool, "false", ""),
            f("dl.action_block", "When a link opens the app", F::Text, "", ""),
        ],
    },
    Section {
        group: "DYNAMIC LINKS",
        name: "Links",
        icon: "link",
        fields: &[f("dl.links", "Links", F::List(&["Name", "Page", "Parameters"]), "", "Each link opens a page with its parameters.")],
    },
    Section {
        group: "DYNAMIC LINKS",
        name: "Analytics",
        icon: "analytics",
        fields: &[
            f("", "Clicks · Opens · Fallbacks · Fallback rate", F::Note, "", "Last 30 days, in UTC."),
            f("", "By platform · By link", F::Note, "", ""),
        ],
    },
    // ---------------------------------------------------------------- IN APP PURCHASE
    Section {
        group: "IN APP PURCHASE",
        name: "Stripe",
        icon: "payments",
        fields: &[
            f("stripe.enabled", "Enable Stripe payments", F::Bool, "false", ""),
            f("", "Is Production · Deployment Status", F::Note, "", ""),
            f("stripe.test.publishable", "Test Credentials · Publishable Key", F::Text, "", ""),
            f("stripe.test.secret", "Test Credentials · Secret Key", F::Secret, "", ""),
            f("stripe.production.publishable", "Production Credentials · Publishable Key", F::Text, "", ""),
            f("stripe.production.secret", "Production Credentials · Secret Key", F::Secret, "", ""),
            f("stripe.merchant", "Merchant Display Name (Required)", F::Text, "", ""),
            f("stripe.country", "Merchant Country Code (Required)", F::Text, "US", ""),
            f("stripe.apple_merchant_id", "Apple Merchant ID (Optional)", F::Text, "", ""),
        ],
    },
    // ---------------------------------------------------------------- INTEGRATIONS
    Section {
        group: "INTEGRATIONS",
        name: "SQLite",
        icon: "storage",
        fields: &[
            f("sqlite.enabled", "Enable SQLite", F::Bool, "false", ""),
            f("sqlite.name", "Database Name", F::Text, "", ""),
            f("sqlite.database", "Database File (.db)", F::File, "", ""),
            f("sqlite.read_queries", "Read Queries", F::Note, "", ""),
            f("sqlite.update_queries", "Update Queries", F::Note, "", ""),
        ],
    },
    Section {
        group: "INTEGRATIONS",
        name: "GitHub",
        icon: "code",
        fields: &[
            f("github.repo", "Full Repository URL", F::Text, "", ""),
            f("github.dart_fix", "Run \"dart fix\"", F::Bool, "true", ""),
        ],
    },
    Section {
        group: "INTEGRATIONS",
        name: "Google Analytics",
        icon: "analytics",
        fields: &[
            f("ga.enabled", "Enable Google Analytics", F::Bool, "false", ""),
            f("ga.page_view", "On Page Load", F::Bool, "false", ""),
            f("ga.action_start", "On Actions Start", F::Bool, "false", ""),
            f("ga.actions", "On Each Individual Action", F::Bool, "false", ""),
            f("ga.auth", "On Authentication", F::Bool, "false", ""),
        ],
    },
    Section {
        group: "INTEGRATIONS",
        name: "Google Maps",
        icon: "map",
        fields: &[
            f("maps.android", "Android API Key", F::Text, "", ""),
            f("maps.ios", "iOS API Key", F::Text, "", ""),
            f("maps.web", "Web API Key", F::Text, "", ""),
        ],
    },
    Section {
        group: "INTEGRATIONS",
        name: "AdMob",
        icon: "ads_click",
        fields: &[
            f("admob.enabled", "Enable AdMob", F::Bool, "false", ""),
            f("admob.android_app", "AdMob Android App Key", F::Text, "", ""),
            f("admob.ios_app", "AdMob iOS App Key", F::Text, "", ""),
            f("admob.test_ads", "Show Test Ads", F::Bool, "true", ""),
            f("admob.consent_at_launch", "Show GDPR Consent Dialog at App Launch", F::Bool, "false", ""),
            f("admob.child_directed", "Child-directed setting", F::Bool, "false", ""),
            f("admob.under_age", "Users under the age of consent", F::Bool, "false", ""),
            f("admob.content_rating", "Ad content filtering", F::Text, "", ""),
        ],
    },
    Section {
        group: "PROJECT SETUP",
        name: "Supabase",
        icon: "storage",
        fields: &[
            f("supabase.enabled", "Enable Supabase", F::Bool, "false", "Store the connection settings for your project."),
            f("supabase.url", "API URL", F::Text, "", "The project URL from your Supabase dashboard."),
            f("supabase.anon_key", "Anon Key", F::Secret, "", "Use the public anonymous key, not a service role key."),
            f("", "Connection", F::Note, "", "Connect the client, synchronize OpenAPI table definitions, and configure authentication and storage."),
        ],
    },
    Section {
        group: "IN APP PURCHASE",
        name: "Braintree",
        icon: "payments",
        fields: &[
            f("braintree.enabled", "Enable Braintree/PayPal", F::Bool, "false", ""),
            f("braintree.tokenization_key", "Tokenization Key", F::Text, "", "Braintree's client tokenization key (Settings › API in Braintree)."),
            f("braintree.merchant_id", "Merchant ID", F::Text, "", ""),
            f("braintree.public_key", "Public Key", F::Text, "", ""),
            f("braintree.private_key", "Private Key", F::Text, "", "Kept in the exported Cloud Function (functions/braintree.js), never in the app."),
            f("braintree.sandbox", "Is Production", F::Bool, "true", ""),
            f("braintree.sandbox.merchant", "Merchant ID", F::Text, "", ""),
            f("braintree.sandbox.tokenization", "Tokenization Key", F::Text, "", ""),
            f("braintree.sandbox.public_key", "Public Key", F::Text, "", ""),
            f("braintree.sandbox.private_key", "Private Key", F::Secret, "", ""),
            f("braintree.sandbox.apple_merchant_id", "Apple Merchant ID (Optional)", F::Text, "", ""),
            f("braintree.sandbox.google_merchant_id", "Google Merchant ID (Optional)", F::Text, "", ""),
            f("braintree.production.merchant", "Merchant ID", F::Text, "", ""),
            f("braintree.production.tokenization", "Tokenization Key", F::Text, "", ""),
            f("braintree.production.public_key", "Public Key", F::Text, "", ""),
            f("braintree.production.private_key", "Private Key", F::Secret, "", ""),
            f("braintree.production.apple_merchant_id", "Apple Merchant ID (Optional)", F::Text, "", ""),
            f("braintree.production.google_merchant_id", "Google Merchant ID (Optional)", F::Text, "", ""),
        ],
    },
    Section {
        group: "IN APP PURCHASE",
        name: "RevenueCat",
        icon: "payments",
        fields: &[
            f("revenuecat.enabled", "Enable RevenueCat", F::Bool, "false", ""),
            f("revenuecat.debug", "Enable Debug Logging", F::Bool, "false", ""),
            f("revenuecat.load_on_launch", "Load Data after App Launch", F::Bool, "true", ""),
            f("revenuecat.apple", "App Store Key", F::Secret, "", ""),
            f("revenuecat.google", "Play Store Key", F::Secret, "", ""),
            f("revenuecat.web_billing", "Web Billing Key", F::Secret, "", ""),
            f("revenuecat.web_paywall", "Web Paywall Link", F::Text, "", ""),
        ],
    },
    Section {
        group: "IN APP PURCHASE",
        name: "Razorpay",
        icon: "payments",
        fields: &[
            f("razorpay.enabled", "Enable Razorpay payments", F::Bool, "false", ""),
            f("razorpay.key_id", "Key ID", F::Text, "", "The Razorpay key id the checkout opens with."),
            f("razorpay.production", "Is Production", F::Bool, "false", ""),
            f("razorpay.test.key", "Key ID", F::Text, "", ""),
            f("razorpay.test.secret", "Key Secret", F::Secret, "", ""),
            f("razorpay.production.key", "Key ID", F::Text, "", ""),
            f("razorpay.production.secret", "Key Secret", F::Secret, "", ""),
        ],
    },
    Section {
        group: "INTEGRATIONS",
        name: "Algolia",
        icon: "search",
        fields: &[
            f("algolia.enabled", "Enable Algolia", F::Bool, "false", ""),
            f("algolia.app_id", "Application ID", F::Text, "", ""),
            f("algolia.search_key", "Search API Key", F::Text, "", ""),
            f("algolia.indexes", "Indexed Collections", F::Note, "", ""),
        ],
    },
    Section {
        group: "INTEGRATIONS",
        name: "Mux Livestream",
        icon: "perm_media",
        fields: &[
            f("mux.enabled", "Enable Mux Broadcast", F::Bool, "false", ""),
            f("mux.token_id", "Token ID", F::Secret, "", ""),
            f("mux.token_secret", "Token Secret", F::Secret, "", ""),
        ],
    },
    Section {
        group: "INTEGRATIONS",
        name: "OneSignal",
        icon: "notifications",
        fields: &[
            f("onesignal.enabled", "Enable OneSignal", F::Bool, "false", ""),
            f("onesignal.app_id", "App ID", F::Text, "", ""),
            f("onesignal.api_key", "API Key", F::Secret, "", ""),
            f("onesignal.organization_key", "Organization API Key", F::Secret, "", ""),
        ],
    },
    Section {
        group: "INTEGRATIONS",
        name: "Gemini",
        icon: "auto_awesome",
        fields: &[
            f("gemini.enabled", "Enable Gemini", F::Bool, "false", ""),
            f("gemini.api_key", "API Key (Web)", F::Secret, "", ""),
            f("gemini.android_key", "Android API Key", F::Secret, "", ""),
            f("gemini.ios_key", "API Key (iOS)", F::Secret, "", ""),
            f("gemini.web_key_restricted", "I have restricted my Gemini API Key (Web)", F::Bool, "false", ""),
        ],
    },
    // Original groupData 0x18a1688: skills follows devEnvironment in Project Setup.
    Section { group: "PROJECT SETUP", name: "AI Skills", icon: "menu_book", fields: &[] },
];

pub fn get(p: &Project, key: &str, default: &str) -> String {
    p.settings.get(key).cloned().unwrap_or_else(|| default.to_string())
}

pub fn rows(p: &Project, key: &str) -> Vec<Vec<String>> {
    p.settings.get(key).and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default()
}

pub(crate) fn set_rows(p: &mut Project, key: &str, rows: &[Vec<String>]) {
    p.settings.insert(key.to_string(), serde_json::to_string(rows).unwrap_or_default());
}

pub(crate) fn edit_table(p: &mut Project, ui: &mut Ui, key: &str, columns: &[&str]) {
    let mut entries = rows(p, key);
    let before = entries.clone();
    let mut remove = None;
    let width = ((ui.available_width() - 28.0 - 8.0 * columns.len() as f32) / columns.len() as f32).max(28.0);
    ui.push_id(key, |ui| {
        ui.horizontal(|ui| {
            for name in columns { ui.add_sized([width, 24.0], egui::Label::new(RichText::new(*name).size(11.0).color(MUTED)).truncate()); }
        });
        for (i, row) in entries.iter_mut().enumerate() {
            row.resize(columns.len(), String::new());
            ui.push_id(i, |ui| ui.horizontal(|ui| {
                for cell in row { ui.add_sized([width, 26.0], egui::TextEdit::singleline(cell)); }
                if ui.small_button("×").clicked() { remove = Some(i); }
            }));
        }
    });
    if let Some(i) = remove { entries.remove(i); }
    if ui.small_button("+ Add").clicked() { entries.push(vec![String::new(); columns.len()]); }
    if entries != before { set_rows(p, key, &entries); }
}

/// Custom pubspec dependencies (Project Dependencies), for the exported pubspec.yaml.
pub fn custom_dependencies(p: &Project) -> Vec<(String, String)> {
    rows(p, "deps.custom").into_iter().filter_map(|r| {
        let name = r.first()?.trim().to_string();
        let ok = !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        ok.then(|| (name, r.get(1).map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).unwrap_or_else(|| "any".into())))
    }).collect()
}

/// The section list on the left, grouped.
pub fn nav(app: &mut FlowApp, ui: &mut Ui) {
    ui.label(RichText::new("App Settings").strong().size(15.0));
    ui.add_space(10.0);
    egui::Frame::new().stroke(Stroke::new(1.0, BORDER)).corner_radius(8).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new('\u{e151}'.to_string()).font(egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into()))).color(MUTED));
            ui.add(egui::TextEdit::singleline(&mut app.schema.settings_search)
                .id(egui::Id::new("app_settings_search")).frame(false)
                .hint_text("Search App Settings...").desired_width(f32::INFINITY));
        });
    });
    ui.add_space(10.0);
    let query = app.schema.settings_search.trim().to_lowercase();
    let mut entries: Vec<_> = SECTIONS.iter().enumerate().filter(|(_, s)| matches_search(s, &query)).collect();
    let groups = ["GENERAL", "PROJECT SETUP", "APP SETTINGS", "DYNAMIC LINKS", "IN APP PURCHASE", "INTEGRATIONS"];
    // The original lists Supabase first under INTEGRATIONS (captures 43-44).
    let group_of = |s: &Section| if s.name == "Supabase" { "INTEGRATIONS" } else { s.group };
    entries.sort_by_key(|(i, s)| {
        let ordered: &[&str] = match group_of(s) {
            "IN APP PURCHASE" => &["Stripe", "Braintree", "RevenueCat", "Razorpay"],
            "INTEGRATIONS" => &["Supabase", "SQLite", "GitHub", "Algolia", "Google Analytics", "Google Maps", "AdMob", "Mux Livestream", "OneSignal", "Gemini"],
            _ => &[],
        };
        (groups.iter().position(|g| *g == group_of(s)).unwrap_or(groups.len()),
            ordered.iter().position(|name| *name == s.name).unwrap_or(i * 2))
    });
    if entries.is_empty() { ui.label(RichText::new("No matching settings").color(MUTED)); }
    ui.spacing_mut().item_spacing.y = 0.0;
    let mut last = "";
    let mut folded = false;
    for (i, s) in entries {
        // The running original doesn't list AI Skills or Gemini (panels/16-settings/00-page, 02-bottom);
        // they stay reachable from search.
        if query.is_empty() && matches!(s.name, "AI Skills" | "Gemini") { continue; }
        let group = group_of(s);
        if group != last {
            // A group header with its chevron; a click folds the group.
            ui.add_space(if last.is_empty() { 0.0 } else { 6.0 });
            let label = if group == "IN APP PURCHASE" { "IN APP PURCHASES & SUBSCRIPTIONS" } else { group };
            let id = egui::Id::new(("settings_group_folded", group));
            folded = ui.ctx().data_mut(|d| d.get_persisted::<bool>(id).unwrap_or(false)) && query.is_empty();
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), egui::Sense::click());
            ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, label, egui::FontId::new(11.0, crate::render::bold_family()), MUTED);
            ui.painter().text(r.right_center() - vec2(8.0, 0.0), egui::Align2::CENTER_CENTER,
                (if folded { LUCIDE_CHEVRON_RIGHT } else { LUCIDE_CHEVRON_DOWN }).to_string(), egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
            if resp.clicked() { ui.ctx().data_mut(|d| d.insert_persisted(id, !folded)); }
            last = group;
        }
        if folded { continue; }
        let on = app.schema.settings_sel == i;
        let w = ui.available_width();
        let (r, resp) = ui.allocate_exact_size(vec2(w, 34.0), egui::Sense::click());
        let p = ui.painter();
        if on || resp.hovered() {
            p.rect_filled(r, egui::CornerRadius::same(8), PANEL2);
        }
        let col = if on { Color32::WHITE } else { TEXT };
        // settingsTabData 0xfc3f70 uses NewFFIcons U+E9DB for this navigation
        // item. The Lucide book belongs to the empty state, not the settings row.
        let icon=if s.name=="AI Skills" {Some(('\u{e9db}',"flutterflow-icons"))}
            else {crate::left::material_icon(s.icon).map(|ch|(ch,"material"))};
        if let Some((ch,family)) = icon {
            p.text(r.left_center() + vec2(14.0, 0.0), egui::Align2::CENTER_CENTER, ch.to_string(), egui::FontId::new(16.0, egui::FontFamily::Name(family.into())), if on { ACCENT_HI } else { MUTED });
        }
        p.text(r.left_center() + vec2(30.0, 0.0), egui::Align2::LEFT_CENTER, s.name, if on { egui::FontId::new(14.0, crate::render::bold_family()) } else { egui::FontId::proportional(14.0) }, col);
        if resp.clicked() {
            app.schema.settings_sel = i;
        }
    }
}

/// The selected section's settings.
pub fn content(app: &mut FlowApp, ui: &mut Ui) {
    let s = &SECTIONS[app.schema.settings_sel.min(SECTIONS.len() - 1)];
    if s.name == "AI Skills" { crate::skills::page(app, ui); return; }
    if crate::general_settings::page(app, ui, s) { return; }
    if crate::integration_pages::page(app, ui, s) { return; }
    if s.name == "Languages" {
        crate::translation_editor::page(app, ui);
        return;
    }
    if crate::setup_pages::page(app, ui, s.name) { return; }
    if s.name == "Collaboration" {
        crate::settings_ui::page(ui, ("settings", s.name), |ui| {
            crate::settings_ui::header(ui, s.name, s.group);
            crate::project_settings::collaboration_page(app, ui);
        });
        return;
    }
    if crate::deployment_pages::page(app, ui, s.name) { return; }
    if !crate::settings_header::draw(ui, s.name, s.group) {
        ui.label(RichText::new(s.name).strong().size(20.0));
    }
    let tab_names: &[&str] = match s.name {
        "Collaboration" => &["Collaborators", "Sharing", "Branches"],
        "Supabase" => &["Connection", "Database", "Authentication", "Storage"],
        "App Assets" => &["App Assets", "Splash"],
        "Nav Bar & App Bar" => &["Nav Bar", "App Bar"],
        "Walkthroughs" => &["Editor", "Preview"],
        "Firebase" => &["Firebase Setup", "Firebase Storage", "Advanced Settings"],
        _ => &[],
    };
    let mut tab = app.schema.settings_tabs.get(s.name).copied().unwrap_or(0);
    if !tab_names.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for (i, name) in tab_names.iter().enumerate() { ui.selectable_value(&mut tab, i, *name); }
        });
        app.schema.settings_tabs.insert(s.name.into(), tab);
    }
    ui.add_space(12.0);
    egui::ScrollArea::vertical().id_salt(("settings", s.name)).auto_shrink([false, false]).show(ui, |ui| {
        ui.set_max_width(ui.available_width());
        if crate::project_settings::content(app, ui, s.name, tab) { return; }
        for w in warnings(&app.project, s.name) {
            egui::Frame::new().fill(Color32::from_rgb(0x2A, 0x24, 0x12)).stroke(Stroke::new(1.0, YELLOW)).corner_radius(8).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(format!("⚠  {w}")).color(YELLOW).size(12.5));
            });
            ui.add_space(12.0);
        }
        egui::Frame::new().inner_margin(egui::Margin::same(8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.visuals_mut().extreme_bg_color = BG;
            ui.spacing_mut().interact_size.y = 32.0;
            ui.spacing_mut().item_spacing.y = 8.0;
            let enabled = s.fields.first().filter(|f| f.key.ends_with(".enabled") && matches!(f.kind, F::Bool))
                .map(|f| get(&app.project, f.key, f.default) == "true").unwrap_or(true);
            let mut group = 0;
            let mut skip_next = false;
            for (i, fd) in s.fields.iter().enumerate() {
                if skip_next { skip_next = false; continue; }
                if matches!(fd.kind, F::Note) {
                    match s.name {
                        "Mobile Deployment" => group = match fd.label { "Google Play" => 1, "Privacy Manifest" => 2, _ => 0 },
                        "Firebase" => group = match fd.label { "Firebase Storage" => 1, "Advanced Settings" => 2, _ => 0 },
                        "App Assets" if fd.label == "Splash" => group = 1,
                        "Web Deployment" if fd.label == "Build" => group = 1,
                        _ => {},
                    }
                }
                let field_group = if s.name == "App Assets" && fd.key.starts_with("assets.splash") { 1 }
                    else if s.name == "App Assets" && fd.key == "assets.adaptive_background" { 0 }
                    else { group };
                if !tab_names.is_empty() && field_group != tab { continue; }
                if !enabled && i > 0 { continue; }
                if s.name == "App Details" {
                    if !detail_visible(&app.project, fd.key) { continue; }
                    if matches!(fd.label, "Project Name" | "Package Name" | "Entry Page") && ui.available_width() > 620.0 {
                        ui.columns(2, |columns| {
                            columns[0].push_id((s.name, i), |ui| field(app, ui, fd));
                            if detail_visible(&app.project, s.fields[i + 1].key) {
                                columns[1].push_id((s.name, i + 1), |ui| field(app, ui, &s.fields[i + 1]));
                            }
                        });
                        skip_next = true;
                        ui.add_space(12.0);
                        continue;
                    }
                }
                ui.push_id((s.name, i), |ui| field(app, ui, fd));
                if i + 1 < s.fields.len() { ui.add_space(12.0); }
            }
        });
        ui.add_space(12.0);
    });
}

fn matches_search(section: &Section, query: &str) -> bool {
    section.name.to_lowercase().contains(query) || section.group.to_lowercase().contains(query)
        || section.fields.iter().any(|f| f.label.to_lowercase().contains(query))
        // Original settingsTabData 0xfc3ef0..0xfc3f2c indexes these six terms.
        || (section.name == "AI Skills" && ["skills", "agent", "ai", "procedures", "conventions", "skill.md"]
            .iter().any(|term| term.contains(query)))
}

fn detail_visible(p: &Project, key: &str) -> bool {
    let on = |key| get(p, key, "false") == "true";
    match key {
        "app.android_name" | "app.ios_name" | "app.web_name" => on("app.platform_names"),
        "app.logged_in_page" => on("auth.enabled"),
        "app.pinned_version" => on("app.pin_version"),
        "routing.scheme" | "routing.host" | "routing.custom_scheme" => on("app.routing"),
        "routing.custom_scheme_value" => on("app.routing") && on("routing.custom_scheme"),
        "routing.transition" | "routing.transition_ms" => on("routing.override_transition"),
        "display.limit_text_scale" => get(p, "display.text_scale", "true") == "true",
        "display.max_text_scale" => get(p, "display.text_scale", "true") == "true" && on("display.limit_text_scale"),
        "display.status_style" => get(p, "display.status_bar", "true") == "true",
        _ => true,
    }
}

fn label(ui: &mut Ui, fd: &Field) {
    if !fd.label.is_empty() {
        ui.label(RichText::new(fd.label).color(TEXT).size(13.0));
    }
}

fn help(ui: &mut Ui, fd: &Field) {
    if !fd.help.is_empty() {
        ui.label(RichText::new(fd.help).color(MUTED).size(11.5));
    }
}

fn toggle_row(ui: &mut Ui, label: &str, on: &mut bool) -> egui::Response {
    ui.horizontal(|ui| {
        ui.add(egui::Label::new(RichText::new(label).size(13.0)).wrap());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            crate::right::toggle(ui, on)
        }).inner
    }).inner
}

pub(crate) fn field(app: &mut FlowApp, ui: &mut Ui, fd: &Field) {
    if matches!(fd.kind, F::Asset) {
        crate::settings_visual::asset_picker(app, ui, fd.key, fd.label, fd.help);
        return;
    }
    let p = &mut app.project;
    match fd.kind {
        F::Note => {
            ui.add_space(6.0);
            ui.label(RichText::new(fd.label).strong().size(15.0));
            ui.separator();
            help(ui, fd);
        }
        F::Cloud => {
            egui::Frame::new().fill(PANEL2).stroke(Stroke::new(1.0, BORDER)).corner_radius(8).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add_enabled(false, egui::Button::new(fd.default));
                ui.add(egui::Label::new(RichText::new(fd.help).color(MUTED).size(12.0)).wrap());
            });
        }
        F::Bool => {
            let mut on = get(p, fd.key, fd.default) == "true";
            if toggle_row(ui, fd.label, &mut on).changed() {
                p.settings.insert(fd.key.into(), on.to_string());
            }
            help(ui, fd);
        }
        F::Text | F::Secret | F::Number | F::Multi => {
            label(ui, fd);
            let mut v = get(p, fd.key, fd.default);
            let te = match fd.kind {
                F::Multi => egui::TextEdit::multiline(&mut v).desired_rows(3),
                F::Secret => egui::TextEdit::singleline(&mut v).password(true),
                _ => egui::TextEdit::singleline(&mut v),
            };
            if ui.add(te.desired_width(f32::INFINITY)).changed() {
                if matches!(fd.kind, F::Number) {
                    v.retain(|c| c.is_ascii_digit());
                }
                p.settings.insert(fd.key.into(), v);
            }
            help(ui, fd);
        }
        F::Choice(opts) => {
            label(ui, fd);
            let mut v = get(p, fd.key, fd.default);
            egui::ComboBox::from_id_salt(fd.key).width(ui.available_width()).selected_text(v.clone()).show_ui(ui, |ui| {
                for o in opts {
                    ui.selectable_value(&mut v, o.to_string(), *o);
                }
            });
            if v != get(p, fd.key, fd.default) {
                p.settings.insert(fd.key.into(), v);
            }
            help(ui, fd);
        }
        F::Color => {
            label(ui, fd);
            let v = get(p, fd.key, fd.default);
            let hex = v.trim_start_matches('#');
            let mut c = u32::from_str_radix(hex, 16).ok().map(|n| Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)).unwrap_or(Color32::WHITE);
            ui.horizontal(|ui| {
                let edited = ui.color_edit_button_srgba(&mut c).changed();
                let picked = crate::color_sampler::button(ui, (p.initial_page, fd.key), c.to_srgba_unmultiplied());
                if let Some([r, g, b, _]) = picked {
                    c = Color32::from_rgb(r, g, b);
                }
                if edited || picked.is_some() {
                    p.settings.insert(fd.key.into(), format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b()));
                }
                ui.label(RichText::new(v).monospace().color(MUTED).size(11.5));
            });
            help(ui, fd);
        }
        F::File => {
            label(ui, fd);
            let v = get(p, fd.key, fd.default);
            ui.horizontal(|ui| {
                let shown = if v.is_empty() { "No file".to_string() } else { std::path::Path::new(&v).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or(v.clone()) };
                ui.label(RichText::new(shown).color(if v.is_empty() { MUTED } else { TEXT }));
                if ui.button("Choose…").clicked() {
                    if let Some(f) = crate::file_dialog::FileDialog::new().pick_file() {
                        p.settings.insert(fd.key.into(), f.display().to_string());
                    }
                }
                if !v.is_empty() && ui.small_button("✕").clicked() {
                    p.settings.remove(fd.key);
                }
            });
            help(ui, fd);
        }
        F::Page => {
            label(ui, fd);
            let cur: u64 = get(p, fd.key, "0").parse().unwrap_or(0);
            let name = p.page(cur).map(|x| x.name.clone()).unwrap_or_else(|| "None".into());
            let mut sel = cur;
            egui::ComboBox::from_id_salt(fd.key).width(ui.available_width()).selected_text(name).show_ui(ui, |ui| {
                ui.selectable_value(&mut sel, 0, "None");
                for pg in &p.pages {
                    ui.selectable_value(&mut sel, pg.id, &pg.name);
                }
            });
            if sel != cur {
                p.settings.insert(fd.key.into(), sel.to_string());
            }
            help(ui, fd);
        }
        F::List(cols) => {
            label(ui, fd);
            let mut rs = rows(p, fd.key);
            let mut changed = false;
            let mut del = None;
            if rs.is_empty() {
                ui.label(RichText::new("No entries yet. Use + Add to create the first one.").color(MUTED).size(12.0));
            }
            let w = ((ui.available_width() - 40.0) / cols.len() as f32).clamp(24.0, 320.0);
            egui::Grid::new(("list", fd.key)).num_columns(cols.len() + 1).spacing([8.0, 4.0]).show(ui, |ui| {
                for c in cols.iter() {
                    ui.label(RichText::new(*c).color(MUTED).size(11.5));
                }
                ui.end_row();
                for (k, r) in rs.iter_mut().enumerate() {
                    r.resize(cols.len(), String::new());
                    for (ci, cell) in r.iter_mut().enumerate() {
                        if cols[ci] == "Role" {
                            let before = cell.clone();
                            if cell.is_empty() {
                                *cell = "Editor".into();
                            }
                            egui::ComboBox::from_id_salt(("role", fd.key, k)).width(w).selected_text(cell.clone()).show_ui(ui, |ui| {
                                ui.selectable_value(cell, "Editor".to_string(), "Editor");
                                ui.selectable_value(cell, "Viewer".to_string(), "Viewer");
                            });
                            changed |= *cell != before;
                        } else {
                            changed |= ui.add(egui::TextEdit::singleline(cell).desired_width(w)).changed();
                        }
                    }
                    if ui.small_button("🗑").clicked() {
                        del = Some(k);
                    }
                    ui.end_row();
                }
            });
            if let Some(k) = del {
                rs.remove(k);
                changed = true;
            }
            if ui.small_button("+ Add").clicked() {
                rs.push(vec![String::new(); cols.len()]);
                changed = true;
            }
            if changed {
                set_rows(p, fd.key, &rs);
            }
            help(ui, fd);
        }
        F::Special(which) => special(app, ui, fd, which),
        F::Asset => unreachable!(),
    }
}

/// Keep saved locales; an unconfigured project has no selected languages.
pub(crate) fn selected_languages(p: &Project) -> Vec<Vec<String>> {
    if p.settings.contains_key("lang.list") {
        rows(p, "lang.list")
    } else if p.settings.contains_key("lang.default") {
        let code = get(p, "lang.default", "en");
        let name = crate::languages::CATALOG.iter().find(|(c, _)| *c == code)
            .map(|(_, n)| n.to_string()).unwrap_or_else(|| code.clone());
        vec![vec![code, name]]
    } else {
        vec![]
    }
}

pub(crate) fn languages_ui(p: &mut Project, ui: &mut Ui) {
    crate::translation_editor::language_controls(p, ui);
}

fn special(app: &mut FlowApp, ui: &mut Ui, fd: &Field, which: &str) {
    let p = &mut app.project;
    match which {
        "languages" => languages_ui(p, ui),
        "name" => {
            label(ui, fd);
            ui.add(egui::TextEdit::singleline(&mut p.name).desired_width(f32::INFINITY));
        }
        "package" => {
            label(ui, fd);
            ui.add(egui::TextEdit::singleline(&mut p.package_name).desired_width(f32::INFINITY));
        }
        "initial_page" => {
            label(ui, fd);
            let cur = p.page(p.initial_page).map(|x| x.name.clone()).unwrap_or_default();
            egui::ComboBox::from_id_salt(("initial", fd.label)).width(ui.available_width()).selected_text(cur).show_ui(ui, |ui| {
                for pg in &p.pages {
                    ui.selectable_value(&mut p.initial_page, pg.id, &pg.name);
                }
            });
        }
        "show_nav_bar" => {
            toggle_row(ui, fd.label, &mut p.show_nav_bar);
            help(ui, fd);
        }
        "nav_items" => {
            label(ui, fd);
            for pg in p.pages.iter_mut() {
                ui.horizontal(|ui| {
                    let mut on = pg.nav_item.is_some();
                    if ui.checkbox(&mut on, &pg.name).changed() {
                        pg.nav_item = if on { Some(NavItem { label: pg.name.clone(), icon: "home".into() }) } else { None };
                    }
                    if let Some(it) = pg.nav_item.as_mut() {
                        ui.add(egui::TextEdit::singleline(&mut it.label).desired_width(120.0));
                        crate::left::icon_combo(ui, &format!("navicon{}", pg.id), &mut it.icon);
                    }
                });
            }
        }
        "permissions" => {
            for name in PERMS {
                let k_on = format!("perm.{name}");
                let k_msg = format!("perm.{name}.message");
                let mut on = get(p, &k_on, "false") == "true";
                if toggle_row(ui, name, &mut on).changed() {
                    p.settings.insert(k_on, on.to_string());
                }
                ui.label(RichText::new("Permission Message").color(MUTED).size(11.5));
                let mut msg = get(p, &k_msg, "");
                if ui.add_enabled(on, egui::TextEdit::multiline(&mut msg)
                    .hint_text(permission_info(name).2).desired_rows(2).desired_width(f32::INFINITY)).changed() {
                    p.settings.insert(k_msg, msg);
                }
                ui.add_space(8.0);
                ui.separator();
            }
            help(ui, fd);
        }
        "used_packages" => {
            label(ui, fd);
            let used = crate::codegen::used_package_names(p);
            ui.label(RichText::new(if used.is_empty() { "None beyond the defaults.".to_string() } else { used.join(", ") }).color(MUTED).size(12.0));
        }
        "environment" => {
            label(ui, fd);
            let cur = crate::schema::env_name(&p.current_env).to_string();
            egui::ComboBox::from_id_salt("dev_env").width(ui.available_width()).selected_text(cur).show_ui(ui, |ui| {
                for e in crate::schema::ENVIRONMENTS {
                    ui.selectable_value(&mut p.current_env, e.to_string(), e);
                }
            });
            help(ui, fd);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_preserve_saved_and_custom_locales() {
        let mut p = Project::blank("Languages");
        assert!(selected_languages(&p).is_empty());
        p.settings.insert("lang.default".into(), "fr".into());
        assert_eq!(selected_languages(&p)[0][0], "fr");
        let saved = vec![vec!["fr".into(), "Français".into()], vec!["gsw_CH".into(), "Swiss German".into()]];
        set_rows(&mut p, "lang.list", &saved);
        assert_eq!(selected_languages(&p), saved);
        let json = serde_json::to_string(&p).unwrap();
        let loaded: Project = serde_json::from_str(&json).unwrap();
        assert_eq!(selected_languages(&loaded), saved);
        let codes: std::collections::HashSet<_> = crate::languages::CATALOG.iter().map(|(c, _)| *c).collect();
        assert_eq!(codes.len(), crate::languages::CATALOG.len());
        assert_eq!(codes.iter().filter(|c| c.len() == 2).count(), 184);
        for code in ["fr", "ar", "hi", "sw", "zu", "zh_Hans", "zh_Hant", "pt_BR", "fil"] {
            assert!(codes.contains(code));
        }
    }

    #[test]
    fn sections_and_dependencies() {
        let names: Vec<&str> = SECTIONS.iter().map(|s| s.name).collect();
        assert_eq!(names.len(), 34);
        assert!(names.contains(&"AI Skills"));
        let skills = SECTIONS.iter().find(|s| s.name == "AI Skills").unwrap();
        assert_eq!(skills.group, "PROJECT SETUP");
        for query in ["ai skills", "agent", "procedures", "conventions", "skill.md"] {
            assert!(matches_search(skills, query), "{query}");
        }
        assert!(!matches_search(skills, "general"));
        for want in ["Braintree", "RevenueCat", "Razorpay", "Algolia", "Mux Livestream", "OneSignal", "Gemini"] {
            assert!(names.contains(&want), "{want}");
        }
        for want in ["App Details", "Walkthroughs", "Dev Environments", "Publish as Library", "Analytics", "Stripe", "AdMob"] {
            assert!(names.contains(&want), "{want}");
        }
        let mut p = Project::blank("x");
        set_rows(&mut p, "deps.custom", &[vec!["intl".into(), "^0.19.0".into()], vec!["Bad Name".into(), "1".into()], vec!["dio".into(), "".into()]]);
        assert_eq!(custom_dependencies(&p), vec![("intl".to_string(), "^0.19.0".to_string()), ("dio".to_string(), "any".to_string())]);
        assert!(crate::codegen::pubspec(&p).text.contains("  intl: ^0.19.0\n"));
        // permissions reach Info.plist and AndroidManifest.xml (scratch files under target/, rewritten each run)
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/perm");
        std::fs::create_dir_all(dir.join("ios/Runner")).unwrap();
        std::fs::create_dir_all(dir.join("android/app/src/main")).unwrap();
        std::fs::write(dir.join("ios/Runner/Info.plist"), "<plist>\n<dict>\n\t<key>CFBundleName</key>\n\t<string>x</string>\n</dict>\n</plist>\n").unwrap();
        std::fs::write(dir.join("android/app/src/main/AndroidManifest.xml"), "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <application/>\n</manifest>\n").unwrap();
        p.settings.insert("perm.Camera".into(), "true".into());
        let perms = enabled_permissions(&p);
        assert_eq!(perms[0].message, "In order to stream a video, this app requires permission to access the camera.");
        assert_eq!(patch_permissions(&dir, &perms).len(), 2);
        let plist = std::fs::read_to_string(dir.join("ios/Runner/Info.plist")).unwrap();
        assert!(plist.contains("<key>NSCameraUsageDescription</key>"));
        let man = std::fs::read_to_string(dir.join("android/app/src/main/AndroidManifest.xml")).unwrap();
        assert!(man.contains("android.permission.CAMERA"));
        // a second run changes nothing
        assert!(patch_permissions(&dir, &perms).is_empty());
        p.settings.insert("push.enabled".into(), "true".into());
        assert!(warnings(&p, "Push Notifications")[0].contains("Firebase Auth"));
        p.settings.insert("auth.enabled".into(), "true".into());
        p.settings.insert("auth.type".into(), "Supabase".into());
        assert!(!warnings(&p, "Authentication").is_empty());
        p.settings.insert("supabase.enabled".into(), "true".into());
        assert!(warnings(&p, "Authentication").is_empty());
        assert!(matches_search(SECTIONS.iter().find(|s| s.name == "Google Maps").unwrap(), "api key"));
        assert!(!matches_search(&SECTIONS[0], "no-such-setting"));
    }

    #[test]
    fn push_requires_firebase_auth_and_users_collection() {
        let mut p = Project::blank("Push checks");
        p.settings.insert("push.enabled".into(), "true".into());
        p.settings.insert("auth.enabled".into(), "true".into());
        p.settings.insert("auth.type".into(), "Firebase Auth".into());
        let needs_collection = |p: &Project| warnings(p, "Push Notifications")
            .iter().any(|w| w.contains("Users Collection"));
        assert!(!needs_collection(&p)); // Editor default is "users".
        for name in ["", "   ", "\n\t"] {
            p.settings.insert("auth.users_collection".into(), name.into());
            assert!(needs_collection(&p));
        }
        p.settings.insert("auth.users_collection".into(), "members".into());
        assert!(!needs_collection(&p));
        p.settings.insert("auth.type".into(), "Supabase".into());
        assert!(needs_collection(&p));
        p.settings.insert("auth.type".into(), "Firebase Auth".into());
        p.settings.insert("auth.enabled".into(), "false".into());
        assert!(needs_collection(&p));
        p.settings.insert("push.enabled".into(), "false".into());
        assert!(warnings(&p, "Push Notifications").is_empty());
    }

    #[test]
    fn dependent_details_follow_switches_and_preserve_values() {
        let mut p = Project::blank("Details");
        for key in ["app.android_name", "app.web_name", "routing.host", "routing.transition", "display.max_text_scale", "app.pinned_version"] {
            assert!(!detail_visible(&p, key), "{key}");
        }
        p.settings.insert("routing.host".into(), "myapp.example".into());
        for key in ["app.platform_names", "app.routing", "routing.override_transition", "display.limit_text_scale", "app.pin_version"] {p.settings.insert(key.into(), "true".into());}
        for key in ["app.android_name", "app.web_name", "routing.host", "routing.transition", "display.max_text_scale", "app.pinned_version"] {
            assert!(detail_visible(&p, key), "{key}");
        }
        p.settings.insert("app.routing".into(), "false".into());
        assert!(!detail_visible(&p, "routing.host"));
        assert_eq!(get(&p, "routing.host", ""), "myapp.example");
    }
}
