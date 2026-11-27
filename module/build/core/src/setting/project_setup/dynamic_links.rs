//! DYNAMIC LINKS > Setup, Links and Analytics as FlutterFlow Studio 7.2.44 lays them out
//! (evidence/settings-parite-20261121/flutterflow/04-dynamic-links, 1600×1000).
//!
//! In the original Dynamic Links is a paid add-on: its switch is greyed, the « Add-on » badge opens an offer, Links and
//! Analytics show an empty card until it is on. FullApp sells nothing: the same page, texts and empty cards while it
//! is off, but the switch works. On, Setup asks for what FullApp needs to make links that open the app (the domain
//! that hosts them, the Android certificate, the Apple team), Links lists and makes the project's links
//! (`https://<domain>/<page route>?<parameters>`), and the export gets them: Android App Links and iOS Universal Links
//! for the domain, and the two files the domain serves (`web/.well-known/assetlinks.json`,
//! `web/.well-known/apple-app-site-association`). Counting clicks needs the server that hosts the domain: Analytics
//! says so.
use crate::core::model::Project;
use crate::core::project_setting::dl;
use ecolor::Color32;

pub const DOCS: &str = "https://docs.flutterflow.io/concepts/navigation/flutterflow-dynamic-links/";
pub const CROWN: char = '\u{e1d6}';
pub const UNLINK: char = '\u{e19c}';
pub const CHART_LINE: char = '\u{e2a5}';
/// The « Add-on » badge: its fill and edge (lit under the pointer), its text.
pub const BADGE_FILL: Color32 = Color32::from_rgb(0x19, 0x1A, 0x28);
pub const BADGE_FILL_HOVER: Color32 = Color32::from_rgb(0x1B, 0x1B, 0x32);
pub const BADGE_EDGE: Color32 = Color32::from_rgb(0x1D, 0x1D, 0x3B);
pub const BADGE_EDGE_HOVER: Color32 = Color32::from_rgb(0x23, 0x21, 0x52);
/// An empty card's edge.
pub const EMPTY_EDGE: Color32 = Color32::from_rgb(0x1E, 0x21, 0x26);
pub const CARD_EDGE: Color32 = Color32::from_rgb(0x22, 0x26, 0x2C);
pub const PAID: &str = "Dynamic Links is a paid add-on for each registered project.";

pub fn enabled(p: &Project) -> bool { dl::ENABLED.on(p) }

/// The domain the links are on (« links.example.com »), when it is one.
pub fn domain(p: &Project) -> Option<String> {
    let d = dl::DOMAIN.str(p).trim().trim_start_matches("https://").trim_end_matches('/').to_lowercase();
    crate::setting::general::app_details::host_valid(&d).then_some(d).filter(|d| d.contains('.'))
}

/// The SHA-256 fingerprints of the Android signing certificates (one per line or comma), the valid ones.
pub fn fingerprints(p: &Project) -> Vec<String> {
    let mut v: Vec<String> = dl::ANDROID_SHA256.str(p).split([',', '\n']).map(|s| s.trim().to_uppercase()).filter(|s| !s.is_empty()).collect();
    // Older projects kept them as rows.
    v.extend(dl::SHA256.rows(p).into_iter().filter_map(|r| r.first().map(|s| s.trim().to_uppercase())).filter(|s| !s.is_empty()));
    v.retain(|s| fingerprint_error(s).is_none());
    v.dedup();
    v
}

pub fn team_valid(s: &str) -> bool { s.len() == 10 && s.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) }

/// Links are made and exported: Dynamic Links on with a domain.
pub fn active(p: &Project) -> bool { enabled(p) && domain(p).is_some() }

/// A link of the project: its name, the page it opens and the values of the page's parameters (text, converted to each
/// parameter's type by the exported app: `RouteArguments`).
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Link { pub name: String, pub page: String, pub params: Vec<(String, String)> }

pub fn links(p: &Project) -> Vec<Link> {
    dl::LINKS.rows(p).into_iter().filter(|r| r.first().is_some_and(|n| !n.trim().is_empty())).map(|r| Link {
        name: r[0].clone(),
        page: r.get(1).cloned().unwrap_or_default(),
        params: r.get(2).map(|s| s.lines().filter_map(|l| l.split_once('=').map(|(a, b)| (a.to_string(), b.to_string()))).collect()).unwrap_or_default(),
    }).collect()
}

pub fn add_link(p: &mut Project, link: &Link) {
    let mut all = dl::LINKS.rows(p);
    all.push(vec![link.name.trim().to_string(), link.page.clone(), link.params.iter().map(|(a, b)| format!("{a}={}", b.replace('\n', " "))).collect::<Vec<_>>().join("\n")]);
    dl::LINKS.set_rows(p, &all);
}

pub fn remove_link(p: &mut Project, name: &str) {
    let all: Vec<Vec<String>> = dl::LINKS.rows(p).into_iter().filter(|r| r.first().is_none_or(|n| n != name)).collect();
    dl::LINKS.set_rows(p, &all);
}

/// The address a link opens: `https://<domain>/<the page's route name>?<its parameters>`, the path and query the
/// exported app's first route reads (`initialRoutes`: `/DetailPage?id=3` → DetailPage with id 3).
pub fn link_url(p: &Project, link: &Link) -> Option<String> {
    let domain = domain(p)?;
    let page = p.pages.iter().find(|pg| pg.name == link.page)?;
    let query: Vec<String> = link.params.iter().filter(|(k, v)| !k.is_empty() && !v.is_empty() && page.params.iter().any(|pp| pp.name == *k))
        .map(|(k, v)| format!("{}={}", encode(k), encode(v))).collect();
    Some(format!("https://{domain}/{}{}", crate::export::codegen::pascal(&page.name), if query.is_empty() { String::new() } else { format!("?{}", query.join("&")) }))
}

/// A query's part, percent-encoded (RFC 3986's unreserved characters kept).
pub fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

pub fn xml(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

// ------------------------------------------------------------------------------------------------ the export

/// The App Links intent filter of the main activity (AndroidManifest.xml): https links on the domain open the app.
pub fn android_intent(p: &Project) -> String {
    let Some(domain) = domain(p).filter(|_| enabled(p)) else { return String::new() };
    format!("            <!-- Dynamic Links (Settings › Dynamic Links) -->\n            <intent-filter android:autoVerify=\"true\">\n                <action android:name=\"android.intent.action.VIEW\" />\n                <category android:name=\"android.intent.category.DEFAULT\" />\n                <category android:name=\"android.intent.category.BROWSABLE\" />\n                <data android:scheme=\"https\" android:host=\"{}\" />\n            </intent-filter>\n", xml(&domain))
}

/// The keys of ios/Runner/Runner.entitlements: the domain's Universal Links.
pub fn ios_entitlements(p: &Project) -> String {
    let Some(domain) = domain(p).filter(|_| enabled(p)) else { return String::new() };
    format!("    <key>com.apple.developer.associated-domains</key>\n    <array>\n        <string>applinks:{}</string>\n    </array>\n", xml(&domain))
}

/// The Xcode project names the entitlements file in the app's build settings when it has keys.
pub fn xcode_entitlements(p: &Project, pbxproj: &str) -> String {
    if ios_entitlements(p).is_empty() || pbxproj.contains("CODE_SIGN_ENTITLEMENTS") { return pbxproj.to_string(); }
    pbxproj.split_inclusive('\n').map(|line| {
        let t = line.trim_start();
        if t.starts_with("PRODUCT_BUNDLE_IDENTIFIER") && !t.contains("RunnerTests") {
            let indent = &line[..line.len() - t.len()];
            format!("{indent}CODE_SIGN_ENTITLEMENTS = Runner/Runner.entitlements;\n{line}")
        } else { line.to_string() }
    }).collect()
}

/// The two files the domain serves at `/.well-known/` (in the web build's folder, to publish with it or on the
/// domain's server).
pub fn files(p: &Project) -> Vec<crate::export::codegen::CodeFile> {
    if !active(p) { return vec![]; }
    let mut v = vec![];
    let package = crate::setting::general::app_details::android_package(p);
    let prints: Vec<String> = fingerprints(p).iter().map(|f| serde_json::to_string(f).unwrap()).collect();
    v.push(crate::export::codegen::CodeFile { path: "web/.well-known/assetlinks.json".into(), text: format!(
        "[\n  {{\n    \"relation\": [\"delegate_permission/common.handle_all_urls\"],\n    \"target\": {{\n      \"namespace\": \"android_app\",\n      \"package_name\": {},\n      \"sha256_cert_fingerprints\": [{}]\n    }}\n  }}\n]\n",
        serde_json::to_string(&package).unwrap(), prints.join(", ")) });
    let team = dl::TEAM_ID.str(p).trim().to_uppercase();
    let app_id = format!("{}.{}", if team_valid(&team) { team } else { "TEAMID".into() }, crate::setting::general::app_details::ios_bundle(p));
    v.push(crate::export::codegen::CodeFile { path: "web/.well-known/apple-app-site-association".into(), text: format!(
        "{{\n  \"applinks\": {{\n    \"details\": [\n      {{\n        \"appIDs\": [{}],\n        \"components\": [{{ \"/\": \"/*\" }}]\n      }}\n    ]\n  }}\n}}\n", serde_json::to_string(&app_id).unwrap()) });
    v
}

/// What still keeps links from opening the app (the Issues list's warnings).
pub fn issues(p: &Project) -> Vec<String> {
    if !enabled(p) { return vec![]; }
    let mut v = vec![];
    if domain(p).is_none() { v.push("Dynamic Links needs the domain that hosts the links.".to_string()); }
    else {
        if fingerprints(p).is_empty() { v.push("Dynamic Links: add the SHA-256 fingerprint of the Android signing certificate, or Android opens links in the browser.".into()); }
        if !team_valid(dl::TEAM_ID.str(p).trim()) { v.push("Dynamic Links: add the Apple Team ID, or iOS opens links in the browser.".into()); }
    }
    v
}

// ------------------------------------------------------------------------------------------------ the pages

#[derive(Clone, Default)]
pub struct View { pub dialog: Option<Draft> }

#[derive(Clone, Default)]
pub struct Draft { pub name: String, pub page: usize, pub params: Vec<String>, pub list: bool, pub tried: bool }

pub fn fingerprint_error(value: &str) -> Option<String> {
    let value = value.trim();
    let pairs: Vec<_> = value.split(':').collect();
    if value.is_empty()
        || (pairs.len() == 32
            && pairs
                .iter()
                .all(|pair| pair.len() == 2 && pair.bytes().all(|c| c.is_ascii_hexdigit())))
    {
        None
    } else if pairs.len() == 20 {
        Some("That is a SHA-1 fingerprint. App Links need the SHA-256 one.".into())
    } else {
        Some(format!(
            "Expected 32 colon-separated hex pairs, got {}.",
            pairs.len()
        ))
    }
}

#[cfg(test)]
mod fingerprint_tests {
    use super::*;

    #[test]
    fn fingerprint_validation_matches_original_colon_pair_rules() {
        assert!(fingerprint_error("").is_none());
        assert!(fingerprint_error("  \n ").is_none());
        assert!(fingerprint_error(&vec!["AB"; 32].join(":")).is_none());
        assert!(fingerprint_error(&format!(" {} ", vec!["ab"; 32].join(":"))).is_none());
        assert!(fingerprint_error(&vec!["ab"; 20].join(":"))
            .unwrap()
            .contains("SHA-1"));
        assert!(fingerprint_error(&vec!["zz"; 20].join(":"))
            .unwrap()
            .contains("SHA-1"));
        assert_eq!(
            fingerprint_error(&"AB".repeat(32)).unwrap(),
            "Expected 32 colon-separated hex pairs, got 1."
        );
        assert_eq!(
            fingerprint_error(&vec!["AB"; 31].join(":")).unwrap(),
            "Expected 32 colon-separated hex pairs, got 31."
        );
        assert_eq!(
            fingerprint_error(&vec!["GG"; 32].join(":")).unwrap(),
            "Expected 32 colon-separated hex pairs, got 32."
        );
        assert!(fingerprint_error(&vec!["A"; 32].join(":")).is_some());
    }
}
