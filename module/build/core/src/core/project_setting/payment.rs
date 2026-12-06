pub mod braintree {
    use crate::core::project_setting::{Flag, Text};
    pub const DEPLOYED_HASH: Text = Text::new("braintree.deployed_hash", "");
    pub const ENABLED: Flag = Flag::new("braintree.enabled", false);
    pub const MERCHANT: Text = Text::new("braintree.merchant", "");
    pub const MERCHANT_ID: Text = Text::new("braintree.merchant_id", "");
    pub const PRIVATE_KEY: Text = Text::new("braintree.private_key", "");
    pub const PRODUCTION: Flag = Flag::new("braintree.production", false);
    pub const PRODUCTION_APPLE_MERCHANT_ID: Text = Text::new("braintree.production.apple_merchant_id", "");
    pub const PRODUCTION_GOOGLE_MERCHANT_ID: Text = Text::new("braintree.production.google_merchant_id", "");
    pub const PRODUCTION_MERCHANT: Text = Text::new("braintree.production.merchant", "");
    pub const PRODUCTION_PRIVATE_KEY: Text = Text::new("braintree.production.private_key", "");
    pub const PRODUCTION_PUBLIC_KEY: Text = Text::new("braintree.production.public_key", "");
    pub const PRODUCTION_TOKENIZATION: Text = Text::new("braintree.production.tokenization", "");
    pub const PUBLIC_KEY: Text = Text::new("braintree.public_key", "");
    pub const SANDBOX: Flag = Flag::new("braintree.sandbox", true);
    pub const SANDBOX_APPLE_MERCHANT_ID: Text = Text::new("braintree.sandbox.apple_merchant_id", "");
    pub const SANDBOX_GOOGLE_MERCHANT_ID: Text = Text::new("braintree.sandbox.google_merchant_id", "");
    pub const SANDBOX_MERCHANT: Text = Text::new("braintree.sandbox.merchant", "");
    pub const SANDBOX_PRIVATE_KEY: Text = Text::new("braintree.sandbox.private_key", "");
    pub const SANDBOX_PUBLIC_KEY: Text = Text::new("braintree.sandbox.public_key", "");
    pub const SANDBOX_TOKENIZATION: Text = Text::new("braintree.sandbox.tokenization", "");
    pub const TOKENIZATION: Text = Text::new("braintree.tokenization", "");
    pub const TOKENIZATION_KEY: Text = Text::new("braintree.tokenization_key", "");
}

pub mod razorpay {
    use crate::core::project_setting::{Flag, Text};
    pub const BUSINESS_NAME: Text = Text::new("razorpay.business_name", "");
    pub const DEPLOYED_HASH: Text = Text::new("razorpay.deployed_hash", "");
    pub const ENABLED: Flag = Flag::new("razorpay.enabled", false);
    pub const KEY: Text = Text::new("razorpay.key", "");
    pub const KEY_ID: Text = Text::new("razorpay.key_id", "");
    pub const PRODUCTION: Flag = Flag::new("razorpay.production", false);
    pub const PRODUCTION_KEY: Text = Text::new("razorpay.production.key", "");
    pub const PRODUCTION_SECRET: Text = Text::new("razorpay.production.secret", "");
    pub const SECRET: Text = Text::new("razorpay.secret", "");
    pub const TEST_KEY: Text = Text::new("razorpay.test.key", "");
    pub const TEST_SECRET: Text = Text::new("razorpay.test.secret", "");
}

pub mod revenuecat {
    use crate::core::project_setting::{Flag, Text};
    pub const APPLE: Text = Text::new("revenuecat.apple", "");
    pub const DEBUG: Flag = Flag::new("revenuecat.debug", false);
    pub const DEPLOYED_HASH: Text = Text::new("revenuecat.deployed_hash", "");
    pub const ENABLED: Flag = Flag::new("revenuecat.enabled", false);
    pub const GOOGLE: Text = Text::new("revenuecat.google", "");
    pub const LOAD_ON_LAUNCH: Flag = Flag::new("revenuecat.load_on_launch", true);
    pub const WEB_BILLING: Text = Text::new("revenuecat.web_billing", "");
    pub const WEB_PAYWALL: Text = Text::new("revenuecat.web_paywall", "");
}

pub mod fullrevenue {
    use crate::core::project_setting::{Flag, Json, Text};
    pub const ENABLED: Flag = Flag::new("fullrevenue.enabled", false);
    pub const APPLE: Text = Text::new("fullrevenue.apple", "");
    pub const GOOGLE: Text = Text::new("fullrevenue.google", "");
    pub const WEB_BILLING: Text = Text::new("fullrevenue.web_billing", "");
    pub const WEB_PAYWALL: Text = Text::new("fullrevenue.web_paywall", "");
    pub const DEBUG: Flag = Flag::new("fullrevenue.debug", false);
    pub const LOAD_ON_LAUNCH: Flag = Flag::new("fullrevenue.load_on_launch", true);
    pub const DEPLOYED_HASH: Text = Text::new("fullrevenue.deployed_hash", "");
    pub const INSTANCE_URL: Text = Text::new("fullrevenue.instance_url", "");
    pub const SDK_PROXY_URL: Text = Text::new("fullrevenue.sdk_proxy_url", "");
    pub const SIGNING_KEY_PUBLIC: Text = Text::new("fullrevenue.signing_key_public", "");
    pub const PROJECT_ID: Text = Text::new("fullrevenue.project_id", "");
    pub const PROJECT_NAME: Text = Text::new("fullrevenue.project_name", "");
    pub const FEATURES_JSON: Json = Json::new("fullrevenue.features_json", "");
    pub const ENTITLEMENTS_JSON: Json = Json::new("fullrevenue.entitlements_json", "");
    pub const OFFERINGS_JSON: Json = Json::new("fullrevenue.offerings_json", "");
    pub const ONBOARDINGS_JSON: Json = Json::new("fullrevenue.onboardings_json", "");
    pub const PAYWALLS_JSON: Json = Json::new("fullrevenue.paywalls_json", "");
    pub const PAYWALL_TEMPLATES_JSON: Json = Json::new("fullrevenue.paywall_templates_json", "");
    pub const ONBOARDING_TEMPLATES_JSON: Json = Json::new("fullrevenue.onboarding_templates_json", "");
    pub const DEEP_LINK_DOMAIN: Text = Text::new("fullrevenue.deep_link_domain", "");
    pub const DEEP_LINK_BASE_URL: Text = Text::new("fullrevenue.deep_link_base_url", "");
    pub const DEEP_LINK_SCHEME: Text = Text::new("fullrevenue.deep_link_scheme", "");
    pub const DEEP_LINK_FALLBACK_URL: Text = Text::new("fullrevenue.deep_link_fallback_url", "");
    pub const DEEP_LINK_APPLE_TEAM_ID: Text = Text::new("fullrevenue.deep_link_apple_team_id", "");
    pub const DEEP_LINK_ANDROID_SHA256: Text = Text::new("fullrevenue.deep_link_android_sha256", "");
    pub const DEEP_LINK_PROBABILISTIC: Flag = Flag::new("fullrevenue.deep_link_probabilistic", false);
    pub const DEEP_LINK_WINDOW_MINUTES: Text = Text::new("fullrevenue.deep_link_window_minutes", "");
    pub const NATIVE_PAYWALLS: Flag = Flag::new("fullrevenue.native_paywalls", false);
    pub const CONSENT_DEFAULT: Flag = Flag::new("fullrevenue.consent_default", true);
    pub const TEST_STORE_KEY: Text = Text::new("fullrevenue.test_store_key", "");
}

pub mod stripe {
    use crate::core::project_setting::{Flag, Text};
    pub const APPLE_MERCHANT_ID: Text = Text::new("stripe.apple_merchant_id", "");
    pub const COUNTRY: Text = Text::new("stripe.country", "");
    pub const CREDENTIALS_MIGRATED: Flag = Flag::new("stripe.credentials_migrated", false);
    pub const DEPLOYED_HASH: Text = Text::new("stripe.deployed_hash", "");
    pub const ENABLED: Flag = Flag::new("stripe.enabled", false);
    pub const MERCHANT: Text = Text::new("stripe.merchant", "");
    pub const PRODUCTION_PUBLISHABLE: Text = Text::new("stripe.production.publishable", "");
    pub const PRODUCTION_SECRET: Text = Text::new("stripe.production.secret", "");
    pub const PUBLISHABLE: Text = Text::new("stripe.publishable", "");
    pub const SECRET: Text = Text::new("stripe.secret", "");
    pub const TEST_PUBLISHABLE: Text = Text::new("stripe.test.publishable", "");
    pub const TEST_SECRET: Text = Text::new("stripe.test.secret", "");
    pub const TEST_MODE: Flag = Flag::new("stripe.test_mode", true);
}
