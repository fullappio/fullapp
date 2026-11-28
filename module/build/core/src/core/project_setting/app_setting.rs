pub mod auth {
    use crate::core::project_setting::{Flag, Text};
    pub const ASSOCIATE_DATA: Flag = Flag::new("auth.associate_data", false);
    pub const ENABLED: Flag = Flag::new("auth.enabled", false);
    pub const ENTRY_PAGE: Text = Text::new("auth.entry_page", "");
    pub const FACEBOOK_APP_ID: Text = Text::new("auth.facebook_app_id", "");
    pub const FACEBOOK_APP_NAME: Text = Text::new("auth.facebook_app_name", "");
    pub const FACEBOOK_CLIENT_TOKEN: Text = Text::new("auth.facebook_client_token", "");
    pub const GOOGLE: Flag = Flag::new("auth.google", false);
    pub const PERSIST: Flag = Flag::new("auth.persist", true);
    pub const SECURE_STORAGE: Flag = Flag::new("auth.secure_storage", true);
    pub const TYPE: Text = Text::new("auth.type", "Firebase Auth");
    pub const USER_DATA_TYPE: Text = Text::new("auth.user_data_type", "");
    pub const USERS_COLLECTION: Text = Text::new("auth.users_collection", "users");
}

pub mod deploy {
    use crate::core::project_setting::{Flag, Text};
    pub const PREFIX: &str = "deploy.";
    pub const APP_ID: Text = Text::new("deploy.app_id", "");
    pub const ASC_ISSUER: Text = Text::new("deploy.asc_issuer", "");
    pub const ASC_KEY_ID: Text = Text::new("deploy.asc_key_id", "");
    pub const ASC_PRIVATE_KEY: Text = Text::new("deploy.asc_private_key", "");
    pub const BUILD: Text = Text::new("deploy.build", "");
    pub const CHANGES_NOT_SENT: Flag = Flag::new("deploy.changes_not_sent", false);
    pub const KEYSTORE: Text = Text::new("deploy.keystore", "");
    pub const KEYSTORE_ALIAS: Text = Text::new("deploy.keystore_alias", "");
    pub const PLAY_SERVICE_ACCOUNT: Text = Text::new("deploy.play_service_account", "");
    pub const SUBMIT_DRAFT: Flag = Flag::new("deploy.submit_draft", false);
    pub const TRACK: Text = Text::new("deploy.track", "internal");
    pub const UPLOAD_KEYSTORE: Flag = Flag::new("deploy.upload_keystore", false);
    pub const VERSION: Text = Text::new("deploy.version", "1.0.0");
}

pub mod dl {
    use crate::core::project_setting::{Flag, Rows, Text};
    pub const ANDROID_SHA256: Text = Text::new("dl.android_sha256", "");
    pub const DOMAIN: Text = Text::new("dl.domain", "");
    pub const ENABLED: Flag = Flag::new("dl.enabled", false);
    pub const LINKS: Rows = Rows::new("dl.links");
    pub const SHA256: Rows = Rows::new("dl.sha256");
    pub const TEAM_ID: Text = Text::new("dl.team_id", "");
}

pub mod lib {
    use crate::core::project_setting::{Json, Rows, Text};
    pub const DESCRIPTION: Text = Text::new("lib.description", "");
    pub const PROJECT_ID: Text = Text::new("lib.project_id", "");
    pub const PUBLISHED: Rows = Rows::new("lib.published");
    pub const VALUES: Rows = Rows::new("lib.values");
    pub const VERSION: Text = Text::new("lib.version", "0.0.1");

    pub fn release(version: &str) -> Json { Json::of(format!("lib.release.{version}"), "") }
}

pub mod privacy {
    use crate::core::project_setting::{Flag, Text};
    pub const PREFIX: &str = "privacy.";

    pub fn api(name: &str) -> Flag { Flag::of(format!("privacy.api.{name}"), false) }
    pub fn api_reason(name: &str) -> Text { Text::of(format!("privacy.api.{name}.reason"), "") }
}

pub mod push {
    use crate::core::project_setting::{Flag, Text};
    pub const ENABLED: Flag = Flag::new("push.enabled", false);
    pub const GRANULARITY: Text = Text::new("push.granularity", "1 Hour");
    pub const PERMISSION_ON_LAUNCH: Flag = Flag::new("push.permission_on_launch", true);
    pub const SCHEDULING: Flag = Flag::new("push.scheduling", false);
}

pub mod web {
    use crate::core::project_setting::{Flag, Text};
    pub const BUNDLE_CANVASKIT: Flag = Flag::new("web.bundle_canvaskit", false);
    pub const CANVASKIT_BASE_URL: Text = Text::new("web.canvaskit_base_url", "");
    pub const CORS_PROXY: Text = Text::new("web.cors_proxy", "None");
    pub const CORS_PROXY_URL: Text = Text::new("web.cors_proxy_url", "");
    pub const CUSTOM_HEADERS: Text = Text::new("web.custom_headers", "");
    pub const DESCRIPTION: Text = Text::new("web.description", "");
    pub const DOMAIN: Text = Text::new("web.domain", "");
    pub const EMOJI: Flag = Flag::new("web.emoji", true);
    pub const INCLUDE_WWW: Flag = Flag::new("web.include_www", true);
    pub const INDEXING: Flag = Flag::new("web.indexing", false);
    pub const INDIVIDUAL_TITLES: Flag = Flag::new("web.individual_titles", false);
    pub const ORIENTATION: Text = Text::new("web.orientation", "Portrait Primary");
    pub const PWA: Flag = Flag::new("web.pwa", false);
    pub const SEO_TITLE: Text = Text::new("web.seo_title", "");
    pub const SHOWCASING: Flag = Flag::new("web.showcasing", false);
    pub const SOCIAL_IMAGE: Text = Text::new("web.social_image", "");
    pub const STATUS_BAR_COLOR: Text = Text::new("web.status_bar_color", "");
    pub const SUBDOMAIN: Text = Text::new("web.subdomain", "");
    pub const TITLE: Text = Text::new("web.title", "");
    pub const URL_STRATEGY: Text = Text::new("web.url_strategy", "path");
    pub const WASM: Flag = Flag::new("web.wasm", false);
    pub const WATERMARK: Flag = Flag::new("web.watermark", true);
}

pub mod live_activities {
    use crate::core::project_setting::{Flag, Json};
    pub const ENABLED: Flag = Flag::new("live_activities.enabled", false);
    pub const LIST: Json = Json::new("live_activities.list", "");
}

pub mod cloud {
    use crate::core::project_setting::Text;
    pub const PACKAGE_JSON: Text = Text::new("cloud.package_json", "");
}
