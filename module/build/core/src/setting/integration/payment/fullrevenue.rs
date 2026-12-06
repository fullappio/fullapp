use crate::core::model::{Kind, Project};
use crate::core::project_setting::{fullrevenue, revenuecat};
use crate::export::codegen::{CodeFile, state_literal};
use crate::setting::integration::admin;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const PRESETS: &[(&str, &str)] = &[
    ("FullApp Cloud", "https://up.fullapp.io"),
    ("Vocostar", "https://up.vocostar.com"),
    ("Dev (mabza.dev)", "https://up.mabza.dev"),
];

pub const FORK_URL: &str = "https://github.com/fullappio/purchases-flutter.git";
pub const FORK_REF: &str = "fullrevenue/main-patches";
pub const PURCHASES_FLUTTER_SPEC: &str =
    "git https://github.com/fullappio/purchases-flutter.git fullrevenue/main-patches";
pub const PURCHASES_UI_FLUTTER_SPEC: &str =
    "git https://github.com/fullappio/purchases-flutter.git fullrevenue/main-patches path=purchases_ui_flutter";

pub const FULLREVENUE_ACTIONS: &[&str] = &[
    "fullrevenue_present_paywall",
    "fullrevenue_present_paywall_if_needed",
    "fullrevenue_present_onboarding",
    "fullrevenue_resolve_deep_link",
    "fullrevenue_create_deep_link",
];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InstanceFeatures {
    pub paywalls: bool,
    pub onboardings: bool,
    pub deep_links: bool,
    pub experiments: bool,
    pub web_billing: bool,
    pub oauth: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InstanceDiscovery {
    pub name: String,
    pub edition: String,
    pub version: String,
    pub api_base_url: String,
    pub sdk_proxy_url: String,
    pub signing_key_url: String,
    pub signing_key_public: String,
    pub oauth_metadata_url: String,
    pub connect_url: String,
    pub features: InstanceFeatures,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConnectApp {
    pub id: String,
    pub name: String,
    #[serde(rename = "type", alias = "app_type", alias = "platform")]
    pub app_type: String,
    pub bundle_id: Option<String>,
    #[serde(alias = "api_key")]
    pub public_key: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConnectProject {
    pub id: String,
    pub name: String,
    pub manifest_url: Option<String>,
    pub apps: Vec<ConnectApp>,
    pub counts: Option<Value>,
    pub deep_link_domain: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct ConnectProjectsEnvelope {
    pub instance: Option<Value>,
    pub projects: Vec<ConnectProject>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConnectEntitlement {
    pub id: String,
    #[serde(alias = "identifier")]
    pub lookup_key: String,
    #[serde(alias = "name")]
    pub display_name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConnectPackage {
    pub id: String,
    #[serde(alias = "identifier")]
    pub lookup_key: String,
    #[serde(alias = "name")]
    pub display_name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConnectOffering {
    pub id: String,
    #[serde(alias = "identifier")]
    pub lookup_key: String,
    #[serde(alias = "name")]
    pub display_name: String,
    pub is_current: bool,
    pub has_paywall: bool,
    pub paywall_id: Option<String>,
    pub packages: Vec<ConnectPackage>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConnectOnboarding {
    pub id: String,
    pub identifier: String,
    pub name: String,
    pub placement: Option<String>,
    pub has_published: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConnectDeepLinks {
    pub domain: Option<String>,
    pub base_url: Option<String>,
    pub apple_team_id: Option<String>,
    pub android_sha256_fingerprints: Vec<String>,
    pub default_scheme: Option<String>,
    pub fallback_url: Option<String>,
    pub probabilistic_matching: Option<bool>,
    pub attribution_window_minutes: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ManifestProjectRef {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectManifest {
    pub instance: Option<InstanceDiscovery>,
    pub project: ManifestProjectRef,
    pub apps: Vec<ConnectApp>,
    pub entitlements: Vec<ConnectEntitlement>,
    pub offerings: Vec<ConnectOffering>,
    pub onboardings: Vec<ConnectOnboarding>,
    pub deep_links: Option<ConnectDeepLinks>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SyncSummary {
    pub project_name: String,
    pub apps: usize,
    pub entitlements: usize,
    pub offerings: usize,
    pub paywalls: usize,
    pub onboardings: usize,
    pub deep_link_domain: Option<String>,
}

pub fn normalize_base_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err("Enter the FullRevenue instance URL (e.g. https://up.fullapp.io).".into());
    }
    let Some((scheme, rest)) = trimmed.split_once("://") else {
        return Err("Instance URL must start with https:// or http://.".into());
    };
    if !matches!(scheme, "http" | "https") || rest.is_empty() || rest.chars().any(char::is_whitespace) {
        return Err("Instance URL must be a valid http:// or https:// address.".into());
    }
    Ok(trimmed.to_string())
}

pub fn instance_url(p: &Project) -> String {
    fullrevenue::INSTANCE_URL.str(p).trim().trim_end_matches('/').to_string()
}

pub fn sdk_proxy_url(p: &Project) -> String {
    let proxy = fullrevenue::SDK_PROXY_URL.str(p).trim().trim_end_matches('/');
    if !proxy.is_empty() {
        proxy.to_string()
    } else {
        instance_url(p)
    }
}

pub fn active(p: &Project) -> bool {
    revenuecat::ENABLED.on(p) && (fullrevenue::ENABLED.on(p) || !fullrevenue::INSTANCE_URL.is_blank(p))
}

pub fn uses_native_paywall_widget(p: &Project) -> bool {
    p.pages.iter().any(|pg| pg.root.any(&|n| n.kind == Kind::NativePaywall))
        || p.components.iter().any(|c| c.root.any(&|n| n.kind == Kind::NativePaywall))
}

pub fn uses_fullrevenue_actions(p: &Project) -> bool {
    crate::action::export::uses(p, FULLREVENUE_ACTIONS)
}

/// True when the project should pull the `fullappio/purchases-flutter` fork (`fullrevenue/main-patches`)
/// and `purchases_ui_flutter` instead of the stock pub.dev `purchases_flutter: 10.2.3`.
pub fn uses_fork(p: &Project) -> bool {
    active(p) || fullrevenue::NATIVE_PAYWALLS.on(p) || uses_native_paywall_widget(p)
}

pub fn exports_service(p: &Project) -> bool {
    active(p) || fullrevenue::NATIVE_PAYWALLS.on(p) || uses_native_paywall_widget(p) || uses_fullrevenue_actions(p)
}

pub fn needs_fragment_activity(p: &Project) -> bool {
    uses_fork(p) || uses_fullrevenue_actions(p)
}

pub fn deep_link_domain(p: &Project) -> Option<String> {
    let raw = fullrevenue::DEEP_LINK_DOMAIN.str(p).trim();
    if raw.is_empty() {
        return None;
    }
    let clean = raw
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    (crate::setting::general::app_details::host_valid(&clean) && clean.contains('.')).then_some(clean)
}

pub fn deep_link_scheme(p: &Project) -> Option<String> {
    let raw = fullrevenue::DEEP_LINK_SCHEME.str(p).trim();
    if raw.is_empty() {
        return None;
    }
    let clean = raw.trim_end_matches("://").trim_end_matches(':').trim().to_lowercase();
    if clean.is_empty() || matches!(clean.as_str(), "http" | "https") {
        return None;
    }
    crate::setting::general::app_details::scheme_valid(&clean).then_some(clean)
}

pub fn deep_link_host_and_prefix(p: &Project) -> Option<(String, Option<String>)> {
    if let Some(d) = deep_link_domain(p) {
        return Some((d, None));
    }
    let base = fullrevenue::DEEP_LINK_BASE_URL.str(p).trim();
    let rest = base
        .strip_prefix("https://")
        .or_else(|| base.strip_prefix("http://"))?;
    let (host_port, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], rest[idx..].trim_end_matches('/')),
        None => (rest, ""),
    };
    let host = host_port.split(':').next().unwrap_or("").trim().to_lowercase();
    if !crate::setting::general::app_details::host_valid(&host) || !host.contains('.') {
        return None;
    }
    let prefix = (!path.is_empty() && path != "/").then(|| path.to_string());
    Some((host, prefix))
}

pub fn has_ios_entitlements(p: &Project) -> bool {
    active(p) && deep_link_host_and_prefix(p).is_some()
}

pub fn parse_discovery(body: &str) -> Result<InstanceDiscovery, String> {
    let d: InstanceDiscovery = serde_json::from_str(body)
        .map_err(|e| format!("Invalid FullRevenue discovery JSON: {e}"))?;
    if d.api_base_url.trim().is_empty() && d.sdk_proxy_url.trim().is_empty() {
        return Err("Discovery response did not include api_base_url or sdk_proxy_url.".into());
    }
    Ok(d)
}

pub fn parse_projects(body: &str) -> Result<Vec<ConnectProject>, String> {
    if let Ok(env) = serde_json::from_str::<ConnectProjectsEnvelope>(body) {
        return Ok(env.projects);
    }
    if let Ok(list) = serde_json::from_str::<Vec<ConnectProject>>(body) {
        return Ok(list);
    }
    Err("Invalid FullRevenue projects JSON.".into())
}

pub fn parse_manifest(body: &str) -> Result<ProjectManifest, String> {
    let m: ProjectManifest = serde_json::from_str(body)
        .map_err(|e| format!("Invalid FullRevenue manifest JSON: {e}"))?;
    Ok(m)
}

pub fn discover_instance(base_url: &str) -> Result<InstanceDiscovery, String> {
    let base = normalize_base_url(base_url)?;
    let url = format!("{base}/.well-known/fullrevenue.json");
    let reply = admin::call("GET", &url, &[("Accept", "application/json".into())], None)?;
    parse_discovery(&reply.body)
}

pub fn list_projects(base_url: &str, secret_key: &str) -> Result<Vec<ConnectProject>, String> {
    let base = normalize_base_url(base_url)?;
    let secret = secret_key.trim();
    if secret.is_empty() {
        return Err("Enter a FullRevenue secret key (sk_…) first.".into());
    }
    let url = format!("{base}/v2/connect/projects");
    let headers = [
        ("Accept", "application/json".into()),
        ("Authorization", format!("Bearer {secret}")),
    ];
    let reply = admin::call("GET", &url, &headers, None)?;
    parse_projects(&reply.body)
}

pub fn fetch_manifest(base_url: &str, project_id: &str, secret_key: &str) -> Result<ProjectManifest, String> {
    let base = normalize_base_url(base_url)?;
    let pid = project_id.trim();
    if pid.is_empty() {
        return Err("Select or enter a FullRevenue project ID first.".into());
    }
    let secret = secret_key.trim();
    if secret.is_empty() {
        return Err("Enter a FullRevenue secret key (sk_…) first.".into());
    }
    let url = format!("{base}/v2/connect/projects/{pid}/manifest");
    let headers = [
        ("Accept", "application/json".into()),
        ("Authorization", format!("Bearer {secret}")),
    ];
    let reply = admin::call("GET", &url, &headers, None)?;
    parse_manifest(&reply.body)
}

pub fn bootstrap_payload(p: &Project) -> Value {
    let bundle_id = crate::setting::general::app_details::ios_bundle(p);
    let android_pkg = crate::setting::general::app_details::android_package(p);
    let scheme = deep_link_scheme(p).unwrap_or_else(|| crate::setting::general::app_details::url_scheme(p));
    let mut payload = json!({
        "apps": [
            { "name": format!("{} iOS", p.name), "type": "app_store", "bundle_id": bundle_id },
            { "name": format!("{} Android", p.name), "type": "play_store", "bundle_id": android_pkg },
            { "name": format!("{} Web", p.name), "type": "rc_billing" }
        ],
        "entitlement": { "lookup_key": "pro", "display_name": "Pro" },
        "offering": { "lookup_key": "default", "display_name": "Default" },
        "deep_links": {
            "default_scheme": scheme,
        }
    });
    if let Some(domain) = deep_link_domain(p) {
        payload["deep_links"]["domain"] = Value::String(domain);
    }
    let team = fullrevenue::DEEP_LINK_APPLE_TEAM_ID.str(p).trim();
    if !team.is_empty() {
        payload["deep_links"]["apple_team_id"] = Value::String(team.to_string());
    }
    payload
}

pub fn bootstrap_project(
    base_url: &str,
    project_id: &str,
    secret_key: &str,
    payload: Option<Value>,
) -> Result<ProjectManifest, String> {
    let base = normalize_base_url(base_url)?;
    let pid = project_id.trim();
    if pid.is_empty() {
        return Err("Select or enter a FullRevenue project ID first.".into());
    }
    let secret = secret_key.trim();
    if secret.is_empty() {
        return Err("Enter a FullRevenue secret key (sk_…) first.".into());
    }
    let url = format!("{base}/v2/connect/projects/{pid}/bootstrap");
    let headers = [
        ("Accept", "application/json".into()),
        ("Content-Type", "application/json".into()),
        ("Authorization", format!("Bearer {secret}")),
    ];
    let body = serde_json::to_string(&payload.unwrap_or_else(|| json!({}))).unwrap_or_else(|_| "{}".into());
    let reply = admin::call("POST", &url, &headers, Some(body))?;
    parse_manifest(&reply.body)
}

pub fn apply_discovery(p: &mut Project, base_url: &str, found: &InstanceDiscovery) {
    let normalized = normalize_base_url(if found.api_base_url.trim().is_empty() {
        base_url
    } else {
        &found.api_base_url
    })
    .unwrap_or_else(|_| base_url.trim().trim_end_matches('/').to_string());
    fullrevenue::ENABLED.set(p, true);
    revenuecat::ENABLED.set(p, true);
    fullrevenue::INSTANCE_URL.set(p, &normalized);
    let proxy = if found.sdk_proxy_url.trim().is_empty() {
        normalized
    } else {
        found.sdk_proxy_url.trim().trim_end_matches('/').to_string()
    };
    fullrevenue::SDK_PROXY_URL.set(p, proxy);
    if !found.signing_key_public.trim().is_empty() {
        fullrevenue::SIGNING_KEY_PUBLIC.set(p, found.signing_key_public.trim());
    }
    fullrevenue::FEATURES_JSON.store(p, &found.features);
    if found.features.paywalls {
        fullrevenue::NATIVE_PAYWALLS.set(p, true);
    }
}

pub fn apply_manifest(p: &mut Project, manifest: &ProjectManifest) -> SyncSummary {
    revenuecat::ENABLED.set(p, true);
    fullrevenue::ENABLED.set(p, true);

    if let Some(inst) = &manifest.instance {
        let base = if inst.api_base_url.trim().is_empty() {
            instance_url(p)
        } else {
            inst.api_base_url.clone()
        };
        if !base.is_empty() {
            apply_discovery(p, &base, inst);
        }
    }

    if !manifest.project.id.trim().is_empty() {
        fullrevenue::PROJECT_ID.set(p, manifest.project.id.trim());
    }
    if !manifest.project.name.trim().is_empty() {
        fullrevenue::PROJECT_NAME.set(p, manifest.project.name.trim());
    }

    for app in &manifest.apps {
        let Some(key) = app.public_key.as_deref().map(str::trim).filter(|k| !k.is_empty()) else {
            continue;
        };
        let ty = app.app_type.trim().to_ascii_lowercase();
        if key.starts_with("appl_") || matches!(ty.as_str(), "app_store" | "ios" | "apple" | "mac_app_store") {
            revenuecat::APPLE.set(p, key);
        } else if key.starts_with("goog_") || matches!(ty.as_str(), "play_store" | "android" | "google") {
            revenuecat::GOOGLE.set(p, key);
        } else if key.starts_with("rcb_")
            || matches!(ty.as_str(), "rc_billing" | "web" | "web_billing" | "stripe" | "paddle")
        {
            revenuecat::WEB_BILLING.set(p, key);
        } else if key.starts_with("test_") || ty == "test_store" {
            fullrevenue::TEST_STORE_KEY.set(p, key);
        }
    }

    fullrevenue::ENTITLEMENTS_JSON.store(p, &manifest.entitlements);
    fullrevenue::OFFERINGS_JSON.store(p, &manifest.offerings);
    fullrevenue::ONBOARDINGS_JSON.store(p, &manifest.onboardings);

    let paywall_count = manifest.offerings.iter().filter(|o| o.has_paywall).count();
    if paywall_count > 0 || manifest.instance.as_ref().is_some_and(|i| i.features.paywalls) {
        fullrevenue::NATIVE_PAYWALLS.set(p, true);
    }

    let mut synced_domain = None;
    if let Some(dl) = &manifest.deep_links {
        if let Some(d) = dl.domain.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            fullrevenue::DEEP_LINK_DOMAIN.set(p, d);
            synced_domain = Some(d.to_string());
        }
        if let Some(u) = dl.base_url.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            fullrevenue::DEEP_LINK_BASE_URL.set(p, u);
        }
        if let Some(s) = dl.default_scheme.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            fullrevenue::DEEP_LINK_SCHEME.set(p, s);
        }
        if let Some(f) = dl.fallback_url.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            fullrevenue::DEEP_LINK_FALLBACK_URL.set(p, f);
        }
        if let Some(t) = dl.apple_team_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            fullrevenue::DEEP_LINK_APPLE_TEAM_ID.set(p, t);
        }
        if !dl.android_sha256_fingerprints.is_empty() {
            fullrevenue::DEEP_LINK_ANDROID_SHA256.set(p, dl.android_sha256_fingerprints.join(", "));
        }
        if let Some(prob) = dl.probabilistic_matching {
            fullrevenue::DEEP_LINK_PROBABILISTIC.set(p, prob);
        }
        if let Some(win) = dl.attribution_window_minutes {
            fullrevenue::DEEP_LINK_WINDOW_MINUTES.set(p, win.to_string());
        }
    }

    SyncSummary {
        project_name: manifest.project.name.clone(),
        apps: manifest.apps.len(),
        entitlements: manifest.entitlements.len(),
        offerings: manifest.offerings.len(),
        paywalls: paywall_count,
        onboardings: manifest.onboardings.len(),
        deep_link_domain: synced_domain,
    }
}

pub fn stored_features(p: &Project) -> Option<InstanceFeatures> {
    if fullrevenue::FEATURES_JSON.is_blank(p) {
        None
    } else {
        fullrevenue::FEATURES_JSON.parse(p)
    }
}

pub fn stored_entitlements(p: &Project) -> Vec<ConnectEntitlement> {
    fullrevenue::ENTITLEMENTS_JSON.load(p)
}

pub fn stored_offerings(p: &Project) -> Vec<ConnectOffering> {
    fullrevenue::OFFERINGS_JSON.load(p)
}

pub fn stored_onboardings(p: &Project) -> Vec<ConnectOnboarding> {
    fullrevenue::ONBOARDINGS_JSON.load(p)
}

fn dart_str(s: &str) -> String {
    state_literal(crate::core::model::VarType::String, s)
}

/// Generates `lib/backend/fullrevenue/fullrevenue_service.dart`.
/// Never exports any secret `sk_…` key — only the instance URL, proxy URL, project ID, and public SDK keys.
pub fn service_dart(p: &Project) -> String {
    let base_url = instance_url(p);
    let proxy_url = sdk_proxy_url(p);
    let project_id = fullrevenue::PROJECT_ID.str(p).trim();
    let apple = revenuecat::APPLE.str(p).trim();
    let google = revenuecat::GOOGLE.str(p).trim();
    let web = revenuecat::WEB_BILLING.str(p).trim();
    let test_store = fullrevenue::TEST_STORE_KEY.str(p).trim();
    let debug = revenuecat::DEBUG.on(p);
    let consent = fullrevenue::CONSENT_DEFAULT.on(p);

    format!(
        r#"import 'dart:async';
import 'dart:convert';
import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:purchases_flutter/purchases_flutter.dart';
import 'package:purchases_ui_flutter/purchases_ui_flutter.dart';

/// Public FullRevenue configuration for this app (no secret API keys are ever exported).
const String kFullRevenueUrl = {base_url};
const String kFullRevenueProxyUrl = {proxy_url};
const String kFullRevenueProjectId = {project_id};
const String kFullRevenueAppleKey = {apple};
const String kFullRevenueGoogleKey = {google};
const String kFullRevenueWebKey = {web};
const String kFullRevenueTestStoreKey = {test_store};
const bool kFullRevenueDebug = {debug};
const bool kFullRevenueConsentDefault = {consent};

class FullRevenueService {{
  FullRevenueService._();

  static FullRevenueClient? client;
  static bool _initialized = false;

  static String get platformApiKey {{
    final key = kIsWeb
        ? kFullRevenueWebKey
        : (defaultTargetPlatform == TargetPlatform.iOS ||
                defaultTargetPlatform == TargetPlatform.macOS)
            ? kFullRevenueAppleKey
            : defaultTargetPlatform == TargetPlatform.android
                ? kFullRevenueGoogleKey
                : '';
    return key.isNotEmpty ? key : kFullRevenueTestStoreKey;
  }}

  static Future<void> initialize({{String? appUserId}}) async {{
    if (_initialized) return;
    final apiKey = platformApiKey;
    if (apiKey.isEmpty) {{
      debugPrint('FullRevenue: no public SDK key configured for this platform.');
      return;
    }}
    try {{
      if (kFullRevenueDebug) {{
        await Purchases.setLogLevel(LogLevel.debug);
      }}
      if (kFullRevenueUrl.isNotEmpty) {{
        await FullRevenueConnect.configureDynamic(
          baseUrl: kFullRevenueUrl,
          apiKey: apiKey,
          appUserId: appUserId,
        );
        client = FullRevenueClient(baseUrl: kFullRevenueUrl, apiKey: apiKey);
      }} else {{
        if (kFullRevenueProxyUrl.isNotEmpty) {{
          await Purchases.setProxyURL(kFullRevenueProxyUrl);
        }}
        final config = PurchasesConfiguration(apiKey);
        if (appUserId != null && appUserId.isNotEmpty) {{
          config.appUserID = appUserId;
        }}
        await Purchases.configure(config);
      }}
      client?.links.setConsentEnabled(kFullRevenueConsentDefault);
      _initialized = true;
    }} catch (error) {{
      debugPrint('FullRevenue initialization failed: $error');
    }}
  }}

  static FullRevenueClient? _ensureClient() {{
    if (client != null) return client;
    final apiKey = platformApiKey;
    if (kFullRevenueUrl.isEmpty || apiKey.isEmpty) return null;
    client = FullRevenueClient(baseUrl: kFullRevenueUrl, apiKey: apiKey);
    client?.links.setConsentEnabled(kFullRevenueConsentDefault);
    return client;
  }}

  static Future<Offering?> findOffering(String? offeringId) async {{
    try {{
      final offerings = await Purchases.getOfferings();
      final id = offeringId?.trim() ?? '';
      if (id.isNotEmpty) {{
        return offerings.all[id] ?? offerings.current;
      }}
      return offerings.current;
    }} catch (error) {{
      debugPrint('FullRevenue: unable to fetch offerings: $error');
      return null;
    }}
  }}

  static Map<String, CustomVariableValue>? parseCustomVariables(String raw) {{
    final trimmed = raw.trim();
    if (trimmed.isEmpty) return null;
    final result = <String, CustomVariableValue>{{}};
    if (trimmed.startsWith('{{')) {{
      try {{
        final decoded = jsonDecode(trimmed);
        if (decoded is Map) {{
          decoded.forEach((key, value) {{
            if (value != null) {{
              result[key.toString()] = CustomVariableValue.string(value.toString());
            }}
          }});
          return result.isEmpty ? null : result;
        }}
      }} catch (_) {{}}
    }}
    for (final line in trimmed.split('\n')) {{
      final idx = line.indexOf('=');
      final sep = idx >= 0 ? idx : line.indexOf(':');
      if (sep <= 0) continue;
      final k = line.substring(0, sep).trim();
      final v = line.substring(sep + 1).trim();
      if (k.isNotEmpty) {{
        result[k] = CustomVariableValue.string(v);
      }}
    }}
    return result.isEmpty ? null : result;
  }}

  static Map<String, dynamic>? parsePayload(String raw) {{
    final trimmed = raw.trim();
    if (trimmed.isEmpty) return null;
    if (trimmed.startsWith('{{')) {{
      try {{
        final decoded = jsonDecode(trimmed);
        if (decoded is Map<String, dynamic>) return decoded;
        if (decoded is Map) return decoded.map((k, v) => MapEntry(k.toString(), v));
      }} catch (_) {{}}
    }}
    final map = <String, dynamic>{{}};
    for (final line in trimmed.split('\n')) {{
      final idx = line.indexOf('=');
      final sep = idx >= 0 ? idx : line.indexOf(':');
      if (sep <= 0) continue;
      final k = line.substring(0, sep).trim();
      final v = line.substring(sep + 1).trim();
      if (k.isNotEmpty) map[k] = v;
    }}
    return map.isEmpty ? null : map;
  }}

  static Future<PaywallResult> presentPaywall({{
    String? offeringId,
    String customVariablesRaw = '',
  }}) async {{
    await initialize();
    final offering = await findOffering(offeringId);
    final vars = parseCustomVariables(customVariablesRaw);
    return RevenueCatUI.presentPaywall(
      offering: offering,
      customVariables: vars,
    );
  }}

  static Future<PaywallResult> presentPaywallIfNeeded(
    String entitlementId, {{
    String? offeringId,
    String customVariablesRaw = '',
  }}) async {{
    await initialize();
    final offering = await findOffering(offeringId);
    final vars = parseCustomVariables(customVariablesRaw);
    return RevenueCatUI.presentPaywallIfNeeded(
      entitlementId,
      offering: offering,
      customVariables: vars,
    );
  }}

  static Future<void> presentOnboarding(
    BuildContext context, {{
    required String placement,
    String? appUserId,
    String? locale,
    bool autoPresentPaywall = true,
  }}) async {{
    await initialize(appUserId: appUserId);
    final c = _ensureClient();
    if (c == null) {{
      debugPrint('FullRevenue: client not configured for onboarding.');
      return;
    }}
    final uid = (appUserId != null && appUserId.trim().isNotEmpty)
        ? appUserId.trim()
        : await Purchases.appUserID;
    final onb = await c.onboardings.fetch(
      appUserId: uid,
      placement: placement,
      locale: (locale != null && locale.trim().isNotEmpty) ? locale.trim() : null,
    );
    if (onb == null || !context.mounted) return;
    await FullRevenueOnboardingView.present(
      context,
      onboarding: onb,
      onboardingsClient: c.onboardings,
      appUserId: uid,
      autoPresentPaywall: autoPresentPaywall,
    );
  }}

  static void setLinkConsent(bool enabled) {{
    _ensureClient()?.links.setConsentEnabled(enabled);
  }}

  static Stream<dynamic> get onLink =>
      _ensureClient()?.links.onLink ?? const Stream.empty();

  static Future<dynamic> resolveDeepLink({{
    String? url,
    String? playInstallReferrer,
    String? appUserId,
    bool isFirstLaunch = false,
  }}) async {{
    await initialize(appUserId: appUserId);
    final c = _ensureClient();
    if (c == null) return null;
    return c.links.resolveLink(
      url: (url != null && url.trim().isNotEmpty) ? url.trim() : null,
      playInstallReferrer:
          (playInstallReferrer != null && playInstallReferrer.trim().isNotEmpty)
              ? playInstallReferrer.trim()
              : null,
      appUserId: (appUserId != null && appUserId.trim().isNotEmpty)
          ? appUserId.trim()
          : null,
      isFirstLaunch: isFirstLaunch,
    );
  }}

  static Future<dynamic> createDeepLink({{
    required String routePath,
    String? slug,
    String payloadRaw = '',
    String? utmSource,
    String? utmCampaign,
  }}) async {{
    await initialize();
    final c = _ensureClient();
    if (c == null) return null;
    return c.links.createLink(
      slug: (slug != null && slug.trim().isNotEmpty) ? slug.trim() : null,
      routePath: routePath,
      payload: parsePayload(payloadRaw),
      utmSource:
          (utmSource != null && utmSource.trim().isNotEmpty) ? utmSource.trim() : null,
      utmCampaign: (utmCampaign != null && utmCampaign.trim().isNotEmpty)
          ? utmCampaign.trim()
          : null,
    );
  }}
}}
"#,
        base_url = dart_str(&base_url),
        proxy_url = dart_str(&proxy_url),
        project_id = dart_str(project_id),
        apple = dart_str(apple),
        google = dart_str(google),
        web = dart_str(web),
        test_store = dart_str(test_store),
        debug = debug,
        consent = consent,
    )
}

pub fn export_files(p: &Project) -> Vec<CodeFile> {
    if !exports_service(p) {
        return vec![];
    }
    vec![CodeFile {
        path: "lib/backend/fullrevenue/fullrevenue_service.dart".into(),
        text: service_dart(p),
    }]
}

pub fn main_init(p: &Project) -> Option<(String, String)> {
    if !active(p) {
        return None;
    }
    Some((
        "import 'backend/fullrevenue/fullrevenue_service.dart';".into(),
        "await FullRevenueService.initialize();".into(),
    ))
}

fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Patches native Android & iOS files for FullRevenue:
/// - `MainActivity.kt` → `FlutterFragmentActivity` when Native Paywalls / FullRevenue is active
/// - `AndroidManifest.xml` → App Links `intent-filter` (`autoVerify="true"`) + custom `default_scheme`
/// - `ios/Runner/Runner.entitlements` → `com.apple.developer.associated-domains` (`applinks:<domain>`) merged cleanly
/// - `ios/Runner/Info.plist` → `CFBundleURLSchemes` (`default_scheme`)
pub fn platform_file(p: &Project, path: &str, mut source: String) -> String {
    if path.ends_with("/MainActivity.kt") && needs_fragment_activity(p) {
        source = source
            .replace(
                "import io.flutter.embedding.android.FlutterActivity",
                "import io.flutter.embedding.android.FlutterFragmentActivity",
            )
            .replace(": FlutterActivity()", ": FlutterFragmentActivity()");
        return source;
    }

    if !active(p) {
        return source;
    }

    match path {
        "android/app/src/main/AndroidManifest.xml" => {
            if let Some((host, prefix)) = deep_link_host_and_prefix(p) {
                let data = match prefix {
                    Some(pref) => format!(
                        "<data android:scheme=\"https\" android:host=\"{}\" android:pathPrefix=\"{}\" />",
                        xml(&host),
                        xml(&pref)
                    ),
                    None => format!("<data android:scheme=\"https\" android:host=\"{}\" />", xml(&host)),
                };
                if !source.contains(&data) {
                    if let Some(at) = source.find("        </activity>") {
                        let filter = format!(
                            "            <!-- FullRevenue Deep Links (App Links) -->\n            <intent-filter android:autoVerify=\"true\">\n                <action android:name=\"android.intent.action.VIEW\" />\n                <category android:name=\"android.intent.category.DEFAULT\" />\n                <category android:name=\"android.intent.category.BROWSABLE\" />\n                {data}\n            </intent-filter>\n"
                        );
                        source.insert_str(at, &filter);
                    }
                }
            }
            if let Some(scheme) = deep_link_scheme(p) {
                let data = format!("<data android:scheme=\"{}\" />", xml(&scheme));
                let with_host = format!("android:scheme=\"{}\"", xml(&scheme));
                if !source.contains(&data) && !source.contains(&with_host) {
                    if let Some(at) = source.find("        </activity>") {
                        let filter = format!(
                            "            <!-- FullRevenue Deep Links (Custom Scheme) -->\n            <intent-filter>\n                <action android:name=\"android.intent.action.VIEW\" />\n                <category android:name=\"android.intent.category.DEFAULT\" />\n                <category android:name=\"android.intent.category.BROWSABLE\" />\n                {data}\n            </intent-filter>\n"
                        );
                        source.insert_str(at, &filter);
                    }
                }
            }
            source
        }
        "ios/Runner/Runner.entitlements" => {
            let Some((host, _)) = deep_link_host_and_prefix(p) else {
                return source;
            };
            let entry = format!("<string>applinks:{}</string>", xml(&host));
            if source.contains(&entry) {
                return source;
            }
            let key = "<key>com.apple.developer.associated-domains</key>";
            if let Some(kpos) = source.find(key) {
                if let Some(rel) = source[kpos..].find("<array>") {
                    let insert_at = kpos + rel + "<array>".len();
                    source.insert_str(insert_at, &format!("\n        {entry}"));
                    return source;
                }
            }
            if let Some(at) = source.rfind("</dict>") {
                let line = source[..at].rfind('\n').map(|n| n + 1).unwrap_or(at);
                let at = if source[line..at].trim().is_empty() { line } else { at };
                source.insert_str(
                    at,
                    &format!(
                        "    <key>com.apple.developer.associated-domains</key>\n    <array>\n        {entry}\n    </array>\n"
                    ),
                );
            }
            source
        }
        "ios/Runner/Info.plist" => {
            let Some(scheme) = deep_link_scheme(p) else {
                return source;
            };
            let entry = format!("<string>{}</string>", xml(&scheme));
            if source.contains(&entry) {
                return source;
            }
            let dict = format!(
                "        <dict>\n        <key>CFBundleTypeRole</key>\n        <string>Editor</string>\n        <key>CFBundleURLSchemes</key>\n        <array>\n        {entry}\n        </array>\n        </dict>\n"
            );
            let types = "<key>CFBundleURLTypes</key>\n    <array>\n";
            if let Some(at) = source.find(types) {
                source.insert_str(at + types.len(), &dict);
            } else if let Some(at) = source.rfind("</dict>") {
                let line = source[..at].rfind('\n').map(|n| n + 1).unwrap_or(at);
                let at = if source[line..at].trim().is_empty() { line } else { at };
                source.insert_str(
                    at,
                    &format!("    <key>CFBundleURLTypes</key>\n    <array>\n{dict}    </array>\n"),
                );
            }
            source
        }
        _ => source,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::{Action, ActionFlow, Node, Trigger};

    const DISCOVERY_FIXTURE: &str = r#"{
        "api_base_url": "https://up.mabza.dev",
        "connect_url": "https://up.mabza.dev/v2/connect/projects",
        "edition": "self-hosted",
        "features": {
            "deep_links": true,
            "experiments": true,
            "oauth": true,
            "onboardings": true,
            "paywalls": true,
            "web_billing": true
        },
        "name": "FullRevenue",
        "oauth_metadata_url": "https://up.mabza.dev/.well-known/oauth-authorization-server",
        "sdk_proxy_url": "https://up.mabza.dev",
        "signing_key_public": "BV5ZcomVqOAyW2IczQw/M3JI7zs9tvMb5vKiY1f6uWE=",
        "signing_key_url": "https://up.mabza.dev/.well-known/fullrevenue-signing-key",
        "version": "1.0"
    }"#;

    const PROJECTS_FIXTURE: &str = r#"{
        "instance": { "api_base_url": "https://up.mabza.dev" },
        "projects": [
            {
                "id": "proj_abc123",
                "name": "Vocostar App",
                "manifest_url": "https://up.mabza.dev/v2/connect/projects/proj_abc123/manifest",
                "apps": [
                    { "id": "app_ios", "name": "iOS", "type": "app_store", "bundle_id": "com.vocostar.app", "public_key": "appl_live_111" }
                ],
                "deep_link_domain": "go.vocostar.com"
            }
        ]
    }"#;

    const MANIFEST_FIXTURE: &str = r#"{
        "instance": {
            "api_base_url": "https://up.mabza.dev",
            "sdk_proxy_url": "https://up.mabza.dev",
            "signing_key_public": "PUBKEY123",
            "features": { "paywalls": true, "onboardings": true, "deep_links": true, "experiments": true, "web_billing": true, "oauth": true }
        },
        "project": { "id": "proj_abc123", "name": "Vocostar App" },
        "apps": [
            { "id": "app_ios", "name": "Vocostar iOS", "type": "app_store", "bundle_id": "com.vocostar.app", "public_key": "appl_live_111" },
            { "id": "app_and", "name": "Vocostar Android", "type": "play_store", "bundle_id": "com.vocostar.app", "public_key": "goog_live_222" },
            { "id": "app_web", "name": "Vocostar Web", "type": "rc_billing", "public_key": "rcb_live_333" }
        ],
        "entitlements": [
            { "id": "ent_1", "lookup_key": "pro", "display_name": "Pro Access" }
        ],
        "offerings": [
            {
                "id": "off_1",
                "lookup_key": "default",
                "display_name": "Default Offering",
                "is_current": true,
                "has_paywall": true,
                "paywall_id": "pw_1",
                "packages": [
                    { "id": "pkg_1", "lookup_key": "$rc_annual", "display_name": "Annual" }
                ]
            }
        ],
        "onboardings": [
            { "id": "onb_1", "identifier": "welcome_flow", "name": "Welcome", "placement": "first_launch", "has_published": true }
        ],
        "deep_links": {
            "domain": "go.vocostar.com",
            "base_url": "https://go.vocostar.com",
            "apple_team_id": "TEAM123456",
            "android_sha256_fingerprints": ["AA:BB:CC:DD"],
            "default_scheme": "vocostar",
            "fallback_url": "https://vocostar.com",
            "probabilistic_matching": true,
            "attribution_window_minutes": 1440
        }
    }"#;

    #[test]
    fn discovery_projects_and_manifest_parse_and_apply_cleanly() {
        let d = parse_discovery(DISCOVERY_FIXTURE).unwrap();
        assert_eq!(d.api_base_url, "https://up.mabza.dev");
        assert_eq!(d.sdk_proxy_url, "https://up.mabza.dev");
        assert!(d.features.paywalls && d.features.onboardings && d.features.deep_links);

        let projects = parse_projects(PROJECTS_FIXTURE).unwrap();
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].id, "proj_abc123");

        let manifest = parse_manifest(MANIFEST_FIXTURE).unwrap();
        let mut p = Project::blank("Vocostar");
        let summary = apply_manifest(&mut p, &manifest);

        assert_eq!(summary.project_name, "Vocostar App");
        assert_eq!(summary.apps, 3);
        assert_eq!(summary.entitlements, 1);
        assert_eq!(summary.offerings, 1);
        assert_eq!(summary.paywalls, 1);
        assert_eq!(summary.onboardings, 1);
        assert_eq!(summary.deep_link_domain.as_deref(), Some("go.vocostar.com"));

        assert!(active(&p));
        assert_eq!(revenuecat::APPLE.get(&p), "appl_live_111");
        assert_eq!(revenuecat::GOOGLE.get(&p), "goog_live_222");
        assert_eq!(revenuecat::WEB_BILLING.get(&p), "rcb_live_333");
        assert_eq!(fullrevenue::INSTANCE_URL.get(&p), "https://up.mabza.dev");
        assert_eq!(fullrevenue::PROJECT_ID.get(&p), "proj_abc123");
        assert_eq!(fullrevenue::DEEP_LINK_DOMAIN.get(&p), "go.vocostar.com");
        assert_eq!(fullrevenue::DEEP_LINK_SCHEME.get(&p), "vocostar");
        assert_eq!(fullrevenue::DEEP_LINK_APPLE_TEAM_ID.get(&p), "TEAM123456");
        assert!(fullrevenue::NATIVE_PAYWALLS.on(&p));
        assert!(fullrevenue::DEEP_LINK_PROBABILISTIC.on(&p));
        assert_eq!(stored_entitlements(&p).len(), 1);
        assert_eq!(stored_offerings(&p).len(), 1);
        assert_eq!(stored_onboardings(&p).len(), 1);
    }

    #[test]
    fn fullrevenue_export_generates_pubspec_dart_actions_widget_and_native_platforms() {
        let mut p = Project::blank("FullRevDemo");
        let manifest = parse_manifest(MANIFEST_FIXTURE).unwrap();
        apply_manifest(&mut p, &manifest);

        // Add NativePaywall widget + button with all 5 FullRevenue actions
        let mut pw = Node::new(Kind::NativePaywall);
        pw.props.spec.insert("offering".into(), "default".into());
        pw.props.spec.insert("display_close_button".into(), "false".into());
        pw.props.spec.insert("custom_variables".into(), "tier=pro".into());

        let make_call = |kind: &str, params: &[(&str, &str)]| {
            let mut c = crate::action::new_call(crate::action::def(kind).unwrap());
            for (k, v) in params {
                c.params.insert((*k).into(), (*v).into());
            }
            Action::Do(c)
        };
        let mut btn = Node::new(Kind::Button);
        btn.flows.push(ActionFlow {
            trigger: Trigger::OnTap,
            actions: vec![
                make_call("fullrevenue_present_paywall", &[("offering", "default"), ("custom_variables", "plan=annual")]),
                make_call("fullrevenue_present_paywall_if_needed", &[("entitlement", "pro"), ("offering", "default")]),
                make_call("fullrevenue_present_onboarding", &[("placement", "first_launch"), ("auto_present_paywall", "true")]),
                make_call("fullrevenue_resolve_deep_link", &[("url", "https://go.vocostar.com/welcome"), ("is_first_launch", "true")]),
                make_call("fullrevenue_create_deep_link", &[("route_path", "/invite"), ("slug", "vip"), ("utm_source", "share"), ("utm_campaign", "launch")]),
            ],
        });
        p.pages[0].root.children.push(pw);
        p.pages[0].root.children.push(btn);

        let files = crate::export::codegen::all_files(&p);
        let file = |path: &str| {
            files
                .iter()
                .find(|f| f.path == path)
                .unwrap_or_else(|| panic!("missing exported file {path}"))
                .text
                .clone()
        };

        // 1. pubspec.yaml has fork purchases_flutter + purchases_ui_flutter with path: and dependency_overrides
        let pubspec = file("pubspec.yaml");
        assert!(pubspec.contains("purchases_flutter:\n    git:\n      url: https://github.com/fullappio/purchases-flutter.git\n      ref: fullrevenue/main-patches\n"), "{pubspec}");
        assert!(pubspec.contains("purchases_ui_flutter:\n    git:\n      url: https://github.com/fullappio/purchases-flutter.git\n      ref: fullrevenue/main-patches\n      path: purchases_ui_flutter\n"), "{pubspec}");
        assert!(pubspec.contains("dependency_overrides:\n  purchases_flutter:\n    git:\n      url: https://github.com/fullappio/purchases-flutter.git\n      ref: fullrevenue/main-patches\n"), "{pubspec}");

        // 2. main.dart initializes FullRevenueService
        let main = file("lib/main.dart");
        assert!(main.contains("import 'backend/fullrevenue/fullrevenue_service.dart';"), "{main}");
        assert!(main.contains("await FullRevenueService.initialize();"), "{main}");

        // 3. fullrevenue_service.dart contains dynamic init, paywalls, onboardings, links, and NO sk_ secret
        let service = file("lib/backend/fullrevenue/fullrevenue_service.dart");
        assert!(service.contains("const String kFullRevenueUrl = 'https://up.mabza.dev';"), "{service}");
        assert!(service.contains("FullRevenueConnect.configureDynamic("), "{service}");
        assert!(service.contains("RevenueCatUI.presentPaywall("), "{service}");
        assert!(service.contains("RevenueCatUI.presentPaywallIfNeeded("), "{service}");
        assert!(service.contains("FullRevenueOnboardingView.present("), "{service}");
        assert!(service.contains("c.links.resolveLink("), "{service}");
        assert!(service.contains("c.links.createLink("), "{service}");
        assert!(!service.contains("sk_"), "secret key must never appear in exported Dart");

        // 4. Page code contains NativePaywall widget + all 5 action calls
        let page = files
            .iter()
            .find(|f| f.path.starts_with("lib/pages/") && f.path.ends_with(".dart"))
            .unwrap()
            .text
            .clone();
        assert!(page.contains("FullNativePaywall(offeringId: 'default', displayCloseButton: false, customVariables: 'tier=pro')"), "{page}");
        assert!(page.contains("FullRevenueService.presentPaywall("), "{page}");
        assert!(page.contains("FullRevenueService.presentPaywallIfNeeded('pro'"), "{page}");
        assert!(page.contains("FullRevenueService.presentOnboarding(context, placement: 'first_launch'"), "{page}");
        assert!(page.contains("FullRevenueService.resolveDeepLink("), "{page}");
        assert!(page.contains("FullRevenueService.createDeepLink(routePath: '/invite'"), "{page}");

        // 5. Android: FlutterFragmentActivity, minSdkVersion >= 24, App Links autoVerify + custom scheme
        let main_activity = file("android/app/src/main/kotlin/com/example/app/MainActivity.kt");
        assert!(main_activity.contains("import io.flutter.embedding.android.FlutterFragmentActivity"), "{main_activity}");
        assert!(main_activity.contains("class MainActivity : FlutterFragmentActivity()"), "{main_activity}");

        let gradle = file("android/app/build.gradle");
        assert!(gradle.contains("minSdkVersion 24"), "{gradle}");

        let manifest_xml = file("android/app/src/main/AndroidManifest.xml");
        assert!(manifest_xml.contains("android:autoVerify=\"true\""), "{manifest_xml}");
        assert!(manifest_xml.contains("android:scheme=\"https\" android:host=\"go.vocostar.com\""), "{manifest_xml}");
        assert!(manifest_xml.contains("android:scheme=\"vocostar\""), "{manifest_xml}");

        // 6. iOS: Associated Domains (applinks:<domain>), CFBundleURLSchemes (<scheme>), and Xcode entitlements flag
        let entitlements = file("ios/Runner/Runner.entitlements");
        assert!(entitlements.contains("<key>com.apple.developer.associated-domains</key>"), "{entitlements}");
        assert!(entitlements.contains("<string>applinks:go.vocostar.com</string>"), "{entitlements}");
        assert!(crate::setting::platform_settings::has_ios_entitlements(&p));

        let plist = file("ios/Runner/Info.plist");
        assert!(plist.contains("<string>vocostar</string>"), "{plist}");

        // 7. Combining Dynamic Links + FullRevenue entitlements never duplicates com.apple.developer.associated-domains key
        crate::core::project_setting::dl::ENABLED.set(&mut p, true);
        crate::core::project_setting::dl::DOMAIN.set(&mut p, "other.example.com");
        let combined_files = crate::export::codegen::all_files(&p);
        let combined_ent = &combined_files
            .iter()
            .find(|f| f.path == "ios/Runner/Runner.entitlements")
            .unwrap()
            .text;
        assert_eq!(combined_ent.matches("<key>com.apple.developer.associated-domains</key>").count(), 1, "{combined_ent}");
        assert!(combined_ent.contains("<string>applinks:other.example.com</string>"), "{combined_ent}");
        assert!(combined_ent.contains("<string>applinks:go.vocostar.com</string>"), "{combined_ent}");
        assert!(crate::editor::code::file_editor::xml_errors("ios/Runner/Runner.entitlements", combined_ent).is_empty());
    }

    #[test]
    fn multi_project_isolation_keeps_distinct_instances_and_keys() {
        let mut p1 = Project::blank("AppOne");
        let mut p2 = Project::blank("AppTwo");
        fullrevenue::ENABLED.set(&mut p1, true);
        revenuecat::ENABLED.set(&mut p1, true);
        fullrevenue::INSTANCE_URL.set(&mut p1, "https://up.fullapp.io");
        fullrevenue::PROJECT_ID.set(&mut p1, "proj_one");
        revenuecat::APPLE.set(&mut p1, "appl_one");

        fullrevenue::ENABLED.set(&mut p2, true);
        revenuecat::ENABLED.set(&mut p2, true);
        fullrevenue::INSTANCE_URL.set(&mut p2, "https://custom.cloudflare.workers.dev");
        fullrevenue::PROJECT_ID.set(&mut p2, "proj_two");
        revenuecat::APPLE.set(&mut p2, "appl_two");

        let s1 = service_dart(&p1);
        let s2 = service_dart(&p2);
        assert!(s1.contains("https://up.fullapp.io") && s1.contains("proj_one") && s1.contains("appl_one"));
        assert!(s2.contains("https://custom.cloudflare.workers.dev") && s2.contains("proj_two") && s2.contains("appl_two"));
        assert!(!s1.contains("custom.cloudflare.workers.dev"));
        assert!(!s2.contains("up.fullapp.io"));
    }
}
