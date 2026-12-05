pub mod android {
    use crate::core::project_setting::{Flag, Number, Text};
    pub const BROAD_MEDIA: Flag = Flag::new("android.broad_media", false);
    pub const COMPILE_SDK: Number = Number::new("android.compile_sdk", "35");
    pub const EDGE_TO_EDGE: Flag = Flag::new("android.edge_to_edge", false);
    pub const KOTLIN: Text = Text::new("android.kotlin", "");
    pub const MIN_SDK: Number = Number::new("android.min_sdk", "24");
    pub const TARGET_SDK: Number = Number::new("android.target_sdk", "35");
}

pub mod collab {
    use crate::core::project_setting::{Flag, Json, Rows, Text};
    pub const BASES: Json = Json::new("collab.bases", "{}");
    pub const CURRENT_BRANCH: Text = Text::new("collab.current_branch", "main");
    pub const HIDE_DUPLICATE: Flag = Flag::new("collab.hide_duplicate", false);
    pub const PEOPLE: Rows = Rows::new("collab.people");
    pub const PLAN_SHARING: Text = Text::new("collab.plan_sharing", "Team Project");
    pub const PUBLIC_READ: Flag = Flag::new("collab.public_read", false);
    pub const SNAPSHOTS: Json = Json::new("collab.snapshots", "{}");
    pub const PREFIX: &str = "collab.";
}

pub mod deps {
    use crate::core::project_setting::{Json, Rows, Text};
    pub const CLASSES: Rows = Rows::new("deps.classes");
    pub const CUSTOM: Rows = Rows::new("deps.custom");
    pub const DETECTED: Rows = Rows::new("deps.detected");
    pub const DEV: Rows = Rows::new("deps.dev");
    pub const LIBRARIES: Rows = Rows::new("deps.libraries");
    pub const LIBRARY_PAGES: Rows = Rows::new("deps.library_pages");
    pub const MERGED: Text = Text::new("deps.merged", "");
    pub const OVERRIDES: Rows = Rows::new("deps.overrides");
    pub const PATHS: Rows = Rows::new("deps.paths");
    pub const RESOLVED: Text = Text::new("deps.resolved", "");

    pub fn library(id: &str) -> Json { Json::of(format!("deps.library.{id}"), "") }
}

pub mod env {
    use crate::core::project_setting::{Flag, Rows};
    pub const MANAGE: Rows = Rows::new("env.manage");
    pub const TEST_MODE: Flag = Flag::new("env.test_mode", false);
}

pub mod firebase {
    use crate::core::project_setting::{Flag, Json, Text};
    pub const ANDROID_CONFIG: Text = Text::new("firebase.android_config", "");
    pub const ANDROID_JSON: Text = Text::new("firebase.android_json", "");
    pub const ANDROID_PROVIDER: Text = Text::new("firebase.android_provider", "Play Integrity");
    pub const APP_CHECK: Flag = Flag::new("firebase.app_check", false);
    pub const APP_CHECK_DEBUG_TOKEN: Text = Text::new("firebase.app_check_debug_token", "");
    pub const CRASHLYTICS: Flag = Flag::new("firebase.crashlytics", false);
    pub const DATABASE_ID: Text = Text::new("firebase.database_id", "");
    pub const ENABLED: Flag = Flag::new("firebase.enabled", false);
    pub const IOS_CONFIG: Text = Text::new("firebase.ios_config", "");
    pub const IOS_PLIST: Text = Text::new("firebase.ios_plist", "");
    pub const IOS_PROVIDER: Text = Text::new("firebase.ios_provider", "Device Check");
    pub const OPTIONS: Json = Json::new("firebase.options", "{}");
    pub const PERF: Flag = Flag::new("firebase.perf", false);
    pub const PROJECT_ID: Text = Text::new("firebase.project_id", "");
    pub const PROJECT_NAME: Text = Text::new("firebase.project_name", "");
    pub const RECAPTCHA_ENTERPRISE: Text = Text::new("firebase.recaptcha_enterprise", "");
    pub const RECAPTCHA_V3: Text = Text::new("firebase.recaptcha_v3", "");
    pub const REGION: Text = Text::new("firebase.region", "");
    pub const REMOTE_CONFIG: Flag = Flag::new("firebase.remote_config", false);
    pub const STORAGE_BUCKET: Text = Text::new("firebase.storage_bucket", "");
}

pub mod ios {
    use crate::core::project_setting::{Flag, Text};
    pub const DEPLOYMENT_TARGET: Text = Text::new("ios.deployment_target", "15.0");
    pub const DISABLE_SPM: Flag = Flag::new("ios.disable_spm", false);
    pub const IPAD: Flag = Flag::new("ios.ipad", true);
}

pub mod lang {
    use crate::core::project_setting::{Flag, Rows, Text};
    pub const API_KEY: Text = Text::new("lang.api_key", "");
    pub const DEFAULT: Text = Text::new("lang.default", "en");
    pub const DETECT_DEVICE: Flag = Flag::new("lang.detect_device", true);
    pub const EDIT_LOCALE: Text = Text::new("lang.edit_locale", "");
    pub const FIXED: Rows = Rows::new("lang.fixed");
    pub const LIST: Rows = Rows::new("lang.list");
    pub const LOCKED: Rows = Rows::new("lang.locked");
    pub const PERSIST: Flag = Flag::new("lang.persist", false);
    pub const PREVIEW: Text = Text::new("lang.preview", "");
    pub const REVIEW_OPEN: Text = Text::new("lang.review_open", "");
    pub const SECTION_LOCKED: Rows = Rows::new("lang.section_locked");
    pub const TRANSLATIONS: Rows = Rows::new("lang.translations");
}

pub mod perm {
    use crate::core::project_setting::{Flag, Rows, Text};
    pub const CUSTOM: Rows = Rows::new("perm.custom");

    pub const PREFIX: &str = "perm.";
    pub fn on(name: &str) -> Flag { Flag::of(format!("perm.{name}"), false) }
    pub fn message(name: &str) -> Text { Text::of(format!("perm.{name}.message"), "") }
    pub fn ios(name: &str) -> Flag { Flag::of(format!("perm.{name}.ios"), true) }
    pub fn android(name: &str) -> Flag { Flag::of(format!("perm.{name}.android"), true) }
    pub fn max_sdk(name: &str) -> Text { Text::of(format!("perm.{name}.max_sdk"), "") }
}

pub mod platform {
    use crate::core::project_setting::Flag;
    pub const ANDROID: Flag = Flag::new("platform.android", true);
    pub const IOS: Flag = Flag::new("platform.ios", true);
    pub const LINUX: Flag = Flag::new("platform.linux", false);
    pub const MACOS: Flag = Flag::new("platform.macos", false);
    pub const WEB: Flag = Flag::new("platform.web", true);
    pub const WINDOWS: Flag = Flag::new("platform.windows", false);
}

pub mod environment {
    use crate::core::project_setting::Key;
    pub const PREFIX: &str = "environment.";
    pub fn prefix(env: &str) -> String { format!("environment.{env}.") }
    pub fn scoped(env: &str, key: &Key) -> Key { Key::of(format!("environment.{env}.{}", key.name()), "") }
}

pub mod ai {
    use crate::core::project_setting::{Flag, Json, Text};
    pub const ALLOWED: Text = Text::new("ai.allowed", "");
    pub const CHIME: Flag = Flag::new("ai.chime", false);
    pub const CHIME_NAME: Text = Text::new("ai.chime.name", "");
    pub const CONTINUE: Flag = Flag::new("ai.continue", true);
    pub const MODE: Text = Text::new("ai.mode", "edit");
    pub const PROVIDERS: Json = Json::new("ai.providers", "[]");
    pub const PROJECT_SKILLS: Json = Json::new("ai.project_skills", "[]");
    pub const RULES_ALLOW: Text = Text::new("ai.rules.allow", "");
    pub const RULES_ASK: Text = Text::new("ai.rules.ask", "");
    pub const RULES_DENY: Text = Text::new("ai.rules.deny", "");
    pub fn model(agent: &str) -> Text { Text::of(format!("ai.{agent}.model"), "") }
    pub fn provider(agent: &str) -> Text { Text::of(format!("ai.{agent}.provider"), "") }
    pub fn provider_config(agent: &str) -> Text { Text::of(format!("ai.{agent}.provider_config"), "") }
}

pub mod practices {
    use crate::core::project_setting::{Json, Text};
    pub const CUSTOM: Json = Json::new("practices.custom", "");
    pub const PERSONAL_NEW: Text = Text::new("practices.personal_new", "");
    pub const TYPED_DATA: Text = Text::new("practices.typed_data", "");
    pub fn level(id: &str) -> Text { Text::of(format!("practices.{id}"), "Off") }
}

pub mod state {
    use crate::core::project_setting::Flag;
    pub const SECURE_PERSISTED: Flag = Flag::new("state.secure_persisted", false);
}

pub mod local {
    use crate::core::project_setting::{Flag, Json, Text};
    pub const EXAMPLES: Json = Json::new("local.examples", "{}");
    pub const FIREBASE: Flag = Flag::new("local.firebase", false);
    pub const FIREBASE_REFS: Json = Json::new("local.firebase_refs", "{}");
    pub const NAMESPACE: Text = Text::new("local.namespace", "");
    pub const SERVICES: Flag = Flag::new("local.services", false);
    pub const SUPABASE: Flag = Flag::new("local.supabase", false);
}

pub mod file_explorer {
    use crate::core::project_setting::Text;
    pub const CONFIGURATION: Text = Text::new("file_explorer.configuration", "");
}

pub mod datatype {
    use crate::core::project_setting::Text;
    pub fn description(name: &str) -> Text { Text::of(format!("datatype.{name}.description"), "") }
}

pub mod dev {
    use crate::core::project_setting::Text;
    pub const DART_SDK: Text = Text::new("dev.dart_sdk", "");
}

pub mod collection {
    use crate::core::project_setting::{Flag, Text};
    pub fn subcollection(name: &str) -> Flag { Flag::of(format!("collection.{name}.subcollection"), false) }
    pub fn description(name: &str) -> Text { Text::of(format!("collection.{name}.description"), "") }
}
