pub mod admob {
    use crate::core::project_setting::{Flag, Text};
    pub const ANDROID_APP: Text = Text::new("admob.android_app", "");
    pub const CHILD_DIRECTED: Flag = Flag::new("admob.child_directed", false);
    pub const CONSENT_AT_LAUNCH: Flag = Flag::new("admob.consent_at_launch", false);
    pub const CONTENT_RATING: Text = Text::new("admob.content_rating", "");
    pub const ENABLED: Flag = Flag::new("admob.enabled", false);
    pub const IOS_APP: Text = Text::new("admob.ios_app", "");
    pub const TEST_ADS: Flag = Flag::new("admob.test_ads", true);
    pub const UNDER_AGE: Flag = Flag::new("admob.under_age", false);
}

pub mod algolia {
    use crate::core::project_setting::{Flag, Rows, Text};
    pub const APP_ID: Text = Text::new("algolia.app_id", "");
    pub const ENABLED: Flag = Flag::new("algolia.enabled", false);
    pub const INDEXES: Rows = Rows::new("algolia.indexes");
    pub const SEARCH_KEY: Text = Text::new("algolia.search_key", "");
}

pub mod appwrite {
    use crate::core::project_setting::{Flag, Json, Text};
    pub const ENABLED: Flag = Flag::new("appwrite.enabled", false);
    pub const ENDPOINT: Text = Text::new("appwrite.endpoint", "");
    pub const PROJECT_ID: Text = Text::new("appwrite.project_id", "");
    pub const DATABASE_ID: Text = Text::new("appwrite.database_id", "main");
    pub const BUCKET: Text = Text::new("appwrite.bucket", "media");
    pub const REDIRECT_URL: Text = Text::new("appwrite.redirect_url", "");
    pub const COLLECTIONS_JSON: Json = Json::new("appwrite.collections", "{}");
    pub const DATABASES_JSON: Json = Json::new("appwrite.databases", "[]");
    pub const BUCKETS_JSON: Json = Json::new("appwrite.buckets", "[]");
    pub const PUSH: Flag = Flag::new("appwrite.push", false);
}

pub mod ga {
    use crate::core::project_setting::Flag;
    pub const ACTION_START: Flag = Flag::new("ga.action_start", false);
    pub const ACTIONS: Flag = Flag::new("ga.actions", false);
    pub const AUTH: Flag = Flag::new("ga.auth", false);
    pub const ENABLED: Flag = Flag::new("ga.enabled", false);
    pub const PAGE_VIEW: Flag = Flag::new("ga.page_view", false);
}

pub mod github {
    use crate::core::project_setting::{Flag, Text};
    pub const DART_FIX: Flag = Flag::new("github.dart_fix", true);
    pub const REPO: Text = Text::new("github.repo", "");
}

pub mod maps {
    use crate::core::project_setting::Text;
    pub const ANDROID: Text = Text::new("maps.android", "");
    pub const IOS: Text = Text::new("maps.ios", "");
    pub const WEB: Text = Text::new("maps.web", "");
}

pub mod mux {
    use crate::core::project_setting::{Flag, Text};
    pub const DEPLOYED_HASH: Text = Text::new("mux.deployed_hash", "");
    pub const ENABLED: Flag = Flag::new("mux.enabled", false);
    pub const TOKEN_ID: Text = Text::new("mux.token_id", "");
    pub const TOKEN_SECRET: Text = Text::new("mux.token_secret", "");
}

pub mod onesignal {
    use crate::core::project_setting::{Flag, Json, Text};
    pub const API_KEY: Text = Text::new("onesignal.api_key", "");
    pub const APP_ID: Text = Text::new("onesignal.app_id", "");
    pub const DEPLOYED_HASH: Text = Text::new("onesignal.deployed_hash", "");
    pub const ENABLED: Flag = Flag::new("onesignal.enabled", false);
    pub const ORGANIZATION_KEY: Text = Text::new("onesignal.organization_key", "");
    pub const TAGS: Json = Json::new("onesignal.tags", "[]");
}

pub mod sqlite {
    use crate::core::project_setting::{Flag, Json, Rows, Text};
    pub const DATABASE: Text = Text::new("sqlite.database", "");
    pub const ENABLED: Flag = Flag::new("sqlite.enabled", false);
    pub const NAME: Text = Text::new("sqlite.name", "");
    pub const QUERIES: Rows = Rows::new("sqlite.queries");
    pub const QUERIES_MIGRATED: Flag = Flag::new("sqlite.queries_migrated", false);
    pub const READ_QUERIES: Json = Json::new("sqlite.read_queries", "[]");
    pub const UPDATE_QUERIES: Json = Json::new("sqlite.update_queries", "[]");
}

pub mod supabase {
    use crate::core::project_setting::{Flag, Json, Text};
    pub const ACCESS_TOKEN: Text = Text::new("supabase.access_token", "");
    pub const ANON_KEY: Text = Text::new("supabase.anon_key", "");
    pub const ANON_KEY_VARIABLE: Json = Json::new("supabase.anon_key_variable", "");
    pub const AUTH_REDIRECT: Text = Text::new("supabase.auth_redirect", "");
    pub const BUCKET: Text = Text::new("supabase.bucket", "");
    pub const ENABLED: Flag = Flag::new("supabase.enabled", false);
    pub const ORGANIZATION: Text = Text::new("supabase.organization", "");
    pub const PRIVATE_BUCKET: Flag = Flag::new("supabase.private_bucket", true);
    pub const PUSH: Flag = Flag::new("supabase.push", false);
    pub const PROJECT_NAME: Text = Text::new("supabase.project_name", "");
    pub const PROJECT_REF: Text = Text::new("supabase.project_ref", "");
    pub const SCHEMA: Text = Text::new("supabase.schema", "public");
    pub const SCHEMA_JSON: Json = Json::new("supabase.schema_json", "");
    pub const SIGNED_EXPIRY: Text = Text::new("supabase.signed_expiry", "3600");
    pub const URL: Text = Text::new("supabase.url", "");
    pub const URL_VARIABLE: Json = Json::new("supabase.url_variable", "");
}

pub mod gemini {
    use crate::core::project_setting::{Flag, Text};
    pub const ANDROID_KEY: Text = Text::new("gemini.android_key", "");
    pub const API_KEY: Text = Text::new("gemini.api_key", "");
    pub const ENABLED: Flag = Flag::new("gemini.enabled", false);
    pub const IOS_KEY: Text = Text::new("gemini.ios_key", "");
    pub const WEB_KEY_RESTRICTED: Flag = Flag::new("gemini.web_key_restricted", false);
}
