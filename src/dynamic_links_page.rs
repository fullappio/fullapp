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
use crate::model::Project;
use crate::project_setting::{dl, Key};
use crate::setup_kit::{self as k, icon};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};

const DOCS: &str = "https://docs.flutterflow.io/concepts/navigation/flutterflow-dynamic-links/";
const CROWN: char = '\u{e1d6}';
const UNLINK: char = '\u{e19c}';
const CHART_LINE: char = '\u{e2a5}';
/// The « Add-on » badge: its fill and edge (lit under the pointer), its text.
const BADGE_FILL: Color32 = Color32::from_rgb(0x19, 0x1A, 0x28);
const BADGE_FILL_HOVER: Color32 = Color32::from_rgb(0x1B, 0x1B, 0x32);
const BADGE_EDGE: Color32 = Color32::from_rgb(0x1D, 0x1D, 0x3B);
const BADGE_EDGE_HOVER: Color32 = Color32::from_rgb(0x23, 0x21, 0x52);
/// An empty card's edge.
const EMPTY_EDGE: Color32 = Color32::from_rgb(0x1E, 0x21, 0x26);
const CARD_EDGE: Color32 = Color32::from_rgb(0x22, 0x26, 0x2C);
const PAID: &str = "Dynamic Links is a paid add-on for each registered project.";

pub fn enabled(p: &Project) -> bool { dl::ENABLED.on(p) }

/// The domain the links are on (« links.example.com »), when it is one.
pub fn domain(p: &Project) -> Option<String> {
    let d = dl::DOMAIN.str(p).trim().trim_start_matches("https://").trim_end_matches('/').to_lowercase();
    crate::app_details::host_valid(&d).then_some(d).filter(|d| d.contains('.'))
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
    Some(format!("https://{domain}/{}{}", crate::codegen::pascal(&page.name), if query.is_empty() { String::new() } else { format!("?{}", query.join("&")) }))
}

/// A query's part, percent-encoded (RFC 3986's unreserved characters kept).
fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn xml(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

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
pub fn files(p: &Project) -> Vec<crate::codegen::CodeFile> {
    if !active(p) { return vec![]; }
    let mut v = vec![];
    let package = crate::app_details::android_package(p);
    let prints: Vec<String> = fingerprints(p).iter().map(|f| serde_json::to_string(f).unwrap()).collect();
    v.push(crate::codegen::CodeFile { path: "web/.well-known/assetlinks.json".into(), text: format!(
        "[\n  {{\n    \"relation\": [\"delegate_permission/common.handle_all_urls\"],\n    \"target\": {{\n      \"namespace\": \"android_app\",\n      \"package_name\": {},\n      \"sha256_cert_fingerprints\": [{}]\n    }}\n  }}\n]\n",
        serde_json::to_string(&package).unwrap(), prints.join(", ")) });
    let team = dl::TEAM_ID.str(p).trim().to_uppercase();
    let app_id = format!("{}.{}", if team_valid(&team) { team } else { "TEAMID".into() }, crate::app_details::ios_bundle(p));
    v.push(crate::codegen::CodeFile { path: "web/.well-known/apple-app-site-association".into(), text: format!(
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
struct View { dialog: Option<Draft> }

/// Opens « Create a link » (the audit's screenshot of it).
pub fn open_dialog(ctx: &egui::Context) {
    let mut v: View = k::get(ctx, "dynamic-links-view");
    v.dialog = Some(Draft::default());
    k::set(ctx, "dynamic-links-view", v);
}

#[derive(Clone, Default)]
struct Draft { name: String, page: usize, params: Vec<String>, list: bool, tried: bool }

pub fn setup_page(app: &mut crate::app::FlowApp, ui: &mut Ui) { page(app, ui, "Setup") }
pub fn links_section(app: &mut crate::app::FlowApp, ui: &mut Ui) { page(app, ui, "Links") }
pub fn analytics_section(app: &mut crate::app::FlowApp, ui: &mut Ui) { page(app, ui, "Analytics") }

fn page(app: &mut crate::app::FlowApp, ui: &mut Ui, name: &str) {
    let ctx = ui.ctx().clone();
    let mut v: View = k::get(&ctx, "dynamic-links-view");
    let mut go_setup = false;
    match name {
        "Setup" => k::page(ui, "dl-setup", "Setup", "Share links that open a specific page in your app, and fall back to your web app or the app store when it is not installed.", &[(icon::BOOK_OPEN, "Docs", DOCS)], |ui, card, x| setup(app.project.scope(), ui, card, x)),
        "Links" => title_only(ui, "dl-links", "Links", |ui, x| go_setup = links_page(app.project.scope(), ui, &mut v, x)),
        _ => k::page(ui, "dl-analytics", "Analytics", "Clicks on your links, how many opened your app, and how many went to an app store instead.", &[(icon::BOOK_OPEN, "Docs", DOCS)], |ui, _, x| go_setup = analytics_page(&app.project, ui, x)),
    }
    if v.dialog.is_some() { dialog(app.project.scope(), &ctx, &mut v); }
    if go_setup {
        if let Some(i) = crate::settings::SECTIONS.iter().position(|s| s.group == "DYNAMIC LINKS" && s.name == "Setup") { app.schema.settings_sel = i; }
    }
    k::toasts(&ctx);
    k::set(&ctx, "dynamic-links-view", v);
}

/// A page with a title and its Docs chip but no subtitle (Links): `content` gets the content's left edge, its cursor
/// under the title.
fn title_only(ui: &mut Ui, id: &str, title: &str, content: impl FnOnce(&mut Ui, f32)) {
    let card = ui.ctx().data(|d| d.get_temp::<Rect>(Id::new("settings_card_rect"))).unwrap_or_else(|| ui.max_rect());
    let inner = card.shrink(1.0);
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        egui::ScrollArea::vertical().id_salt((id, "scroll")).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_width(inner.width());
            let x = inner.left() + crate::app_details::INSET;
            ui.add_space(28.5);
            let (r, _) = ui.allocate_exact_size(vec2(inner.width(), 25.0), Sense::hover());
            let t = k::text(ui, x, r.center().y, title, k::bold(crate::app_details::TITLE), k::TEXT);
            let (_, clicked) = k::chip(ui, t.right() + 10.5, r.center().y, icon::BOOK_OPEN, "Docs", (id, "docs"));
            if clicked { ui.ctx().open_url(egui::OpenUrl::new_tab(DOCS)); }
            ui.set_width(inner.right() - 20.0 - x);
            content(ui, x);
        });
    });
}

/// The « Add-on » badge after the switch's label, its tooltip under it. FullApp sells nothing: the badge stays as the
/// original shows it, without its offer.
fn badge(ui: &mut Ui, x: f32, cy: f32) {
    let font = k::regular(k::CONTROL);
    let w = k::width(ui, "Add-on", font.clone()) + 34.0;
    let rect = Rect::from_min_size(pos2(x, cy - 12.0), vec2(w, 24.0));
    let response = ui.interact(rect, ui.id().with("dl-addon"), Sense::hover());
    let lit = response.hovered();
    ui.painter().rect(rect, 12, if lit { BADGE_FILL_HOVER } else { BADGE_FILL }, Stroke::new(1.0, if lit { BADGE_EDGE_HOVER } else { BADGE_EDGE }), StrokeKind::Inside);
    k::glyph(ui, pos2(rect.left() + 15.5, cy), CROWN, 12.0, k::ACCENT);
    k::text(ui, rect.left() + 25.0, cy, "Add-on", font, k::ACCENT);
    if response.hovered() { k::hover_tip_rich(ui, &response, &[(PAID, k::TEXT)], 250.0); }
}

fn setup(p: &mut Project, ui: &mut Ui, _card: Rect, x: f32) {
    let top = ui.cursor().min.y;
    let cy = top + 27.5;
    let mut on = enabled(p);
    if k::switch_row_gap(ui, x, cy, &mut on, "Enable FullApp Dynamic Links", k::CONTROL, k::MUTED, 42.0) { dl::ENABLED.set(p, on); }
    let label_w = k::width(ui, "Enable FullApp Dynamic Links", k::regular(k::CONTROL));
    badge(ui, x + 42.0 + label_w + 12.0, cy);
    k::text(ui, x + 42.0, cy + 25.0, PAID, k::regular(crate::app_details::NOTE), k::MUTED);
    let mut bottom = cy + 34.0;
    if on {
        let mut y = cy + 59.0;
        // The domain, then each platform: a card each, as the payment pages draw theirs.
        y = card(ui, x, y, "Link domain", "The domain your links are on. Serve the export's web/.well-known files from it.", |ui, first| {
            let error = (!dl::DOMAIN.is_blank(p) && domain(p).is_none()).then_some("Enter a domain, such as links.example.com.");
            setting(p, ui, x + 24.0, first, &dl::DOMAIN, "Domain", "links.example.com", error)
        }) + 17.0;
        y = card(ui, x, y, "Android", "App Links open the app instead of the browser.", |ui, first| {
            k::text(ui, x + 24.0, first, "Package name", k::regular(k::CONTROL), k::MUTED);
            k::text(ui, x + 24.0, first + 22.0, &crate::app_details::android_package(p), k::regular(k::CONTROL), k::TEXT);
            let value = dl::ANDROID_SHA256.get(p);
            let bad = value.split([',', '\n']).map(str::trim).find(|s| !s.is_empty() && fingerprint_error(s).is_some()).and_then(fingerprint_error);
            setting(p, ui, x + 24.0, first + 57.0, &dl::ANDROID_SHA256, "SHA-256 certificate fingerprint", "AB:CD:…", bad.as_deref())
        }) + 17.0;
        y = card(ui, x, y, "iOS", "Universal Links open the app instead of Safari.", |ui, first| {
            k::text(ui, x + 24.0, first, "Bundle ID", k::regular(k::CONTROL), k::MUTED);
            k::text(ui, x + 24.0, first + 22.0, &crate::app_details::ios_bundle(p), k::regular(k::CONTROL), k::TEXT);
            let team = dl::TEAM_ID.get(p);
            let error = (!team.trim().is_empty() && !team_valid(team.trim())).then_some("Enter your 10-character Apple Team ID.");
            setting(p, ui, x + 24.0, first + 57.0, &dl::TEAM_ID, "Apple Team ID", "ABCDE12345", error)
        });
        bottom = y;
    }
    let used = bottom + 37.0 - ui.cursor().min.y;
    ui.allocate_space(vec2(1.0, used.max(0.0)));
}

/// A card from `top`: its title and help, then `body` from the first label's centre (returning where it ends).
fn card(ui: &mut Ui, x: f32, top: f32, title: &str, help: &str, body: impl FnOnce(&mut Ui, f32) -> f32) -> f32 {
    k::text(ui, x + 24.0, top + 26.0, title, k::semibold(14.5), k::TEXT);
    k::text(ui, x + 24.0, top + 49.0, help, k::regular(k::CONTROL), k::MUTED);
    let bottom = body(ui, top + 88.0) + 24.0;
    ui.painter().rect_stroke(Rect::from_min_max(pos2(x, top), pos2(x + 1040.0, bottom)), 10, Stroke::new(1.0, CARD_EDGE), StrokeKind::Inside);
    bottom
}

/// A labelled field bound to a setting, the label centred on `cy`; returns its bottom (with its message's room).
fn setting(p: &mut Project, ui: &mut Ui, x: f32, cy: f32, key: &Key, label: &str, hint: &str, error: Option<&str>) -> f32 {
    k::text(ui, x, cy, label, k::regular(k::CONTROL), k::MUTED);
    let rect = Rect::from_min_size(pos2(x, cy + 14.0), vec2(480.0, 32.0));
    let id = Id::new(("dl-field", key.name()));
    let focused = ui.memory(|m| m.has_focus(id));
    k::field_frame(ui, rect, focused, error.is_some());
    let mut value = key.get(p);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let edit = egui::TextEdit::singleline(&mut value).id(id).frame(false).margin(egui::Margin { left: 8, right: 8, top: 0, bottom: 0 })
        .vertical_align(egui::Align::Center).font(k::regular(k::CONTROL)).text_color(k::TEXT)
        .hint_text(egui::RichText::new(hint).color(k::MUTED).font(k::regular(k::CONTROL)));
    if child.add_sized(rect.size(), edit).changed() { key.set(p, value); }
    match error {
        Some(e) => { k::text(ui, rect.left() + 2.0, rect.bottom() + 11.0, e, k::regular(crate::app_details::NOTE), crate::app_details::ERROR_TEXT); rect.bottom() + 16.0 }
        None => rect.bottom(),
    }
}

/// The empty card under a title: its glyph, its title, its line and its button, centred; whether the button was
/// clicked.
fn empty_card(ui: &mut Ui, x: f32, top: f32, glyph: char, title: &str, line: &str, button: &str, id: &str) -> (bool, f32) {
    let right = x + 1152.0;
    let rect = Rect::from_min_max(pos2(x, top), pos2(right, top + 233.0));
    ui.painter().rect_stroke(rect, 10, Stroke::new(1.0, EMPTY_EDGE), StrokeKind::Inside);
    let cx = rect.center().x;
    k::glyph(ui, pos2(cx, top + 64.5), glyph, 28.0, k::MUTED);
    ui.painter().text(pos2(cx, top + 103.0), Align2::CENTER_CENTER, title, k::semibold(16.0), k::TEXT);
    ui.painter().text(pos2(cx, top + 129.5), Align2::CENTER_CENTER, line, k::regular(14.0), k::MUTED);
    let font = k::regular(k::CONTROL);
    let w = k::width(ui, button, font.clone()) + 30.0;
    let b = Rect::from_center_size(pos2(cx, top + 170.0), vec2(w, 32.0));
    let clicked = k::primary_font(ui, b, None, button, true, id, font).clicked();
    (clicked, rect.bottom())
}

/// Links: the empty card while Dynamic Links is off (or has no domain), else the project's links and « Create a
/// link ». Whether « Go to Setup » was clicked.
fn links_page(p: &mut Project, ui: &mut Ui, v: &mut View, x: f32) -> bool {
    let top = ui.cursor().min.y + 22.0;
    if !enabled(p) {
        let (clicked, bottom) = empty_card(ui, x, top, UNLINK, "Turn on Dynamic Links to start creating links", "A link opens a specific page in your app, and sends people to the store or your website when the app is not installed.", "Go to Setup", "dl-links-setup");
        ui.allocate_space(vec2(1.0, bottom + 37.0 - ui.cursor().min.y));
        return clicked;
    }
    if domain(p).is_none() {
        let (clicked, bottom) = empty_card(ui, x, top, UNLINK, "Add the domain your links are on", "Links are made on your own domain: enter it in Setup, then come back to create links.", "Go to Setup", "dl-links-setup");
        ui.allocate_space(vec2(1.0, bottom + 37.0 - ui.cursor().min.y));
        return clicked;
    }
    let all = links(p);
    let right = ui.max_rect().right();
    let create = Rect::from_min_size(pos2(x, top), vec2(k::width(ui, "Create a link", k::semibold(k::CONTROL)) + 42.0, 32.0));
    if k::primary(ui, create, Some(icon::PLUS), "Create a link", true, "dl-create").clicked() { v.dialog = Some(Draft::default()); }
    let mut y = create.bottom() + 20.0;
    if all.is_empty() {
        k::text(ui, x, y + 8.0, "No links yet. A link opens a page of the app, or the store or your web app where it is not installed.", k::regular(k::CONTROL), k::MUTED);
        y += 24.0;
    } else {
        let cols = [x + 16.0, x + 236.0, x + 436.0];
        let head = Rect::from_min_max(pos2(x, y), pos2(right, y + 36.0));
        for (c, t) in cols.iter().zip(["Name", "Page", "Link"]) { k::text(ui, *c, head.center().y, t, k::semibold(12.5), k::MUTED); }
        y = head.bottom();
        for link in &all {
            let row = Rect::from_min_max(pos2(x, y), pos2(right, y + 44.0));
            ui.painter().hline(row.x_range(), row.top(), Stroke::new(1.0, crate::app_details::RULE));
            k::text(ui, cols[0], row.center().y, &link.name, k::regular(k::CONTROL), k::TEXT);
            k::text(ui, cols[1], row.center().y, &link.page, k::regular(k::CONTROL), k::MUTED);
            let url = link_url(p, link).unwrap_or_else(|| "The page no longer exists.".into());
            ui.painter().with_clip_rect(Rect::from_min_max(pos2(cols[2], row.top()), pos2(right - 80.0, row.bottom()))).text(pos2(cols[2], row.center().y), Align2::LEFT_CENTER, &url, k::regular(k::CONTROL), k::LINK);
            let copy = Rect::from_center_size(pos2(right - 52.0, row.center().y), vec2(24.0, 24.0));
            let r = ui.interact(copy, ui.id().with(("dl-copy", &link.name)), Sense::click());
            if r.hovered() { ui.painter().rect_filled(copy, 4, k::HOVER); }
            k::glyph(ui, copy.center(), icon::COPY, 13.0, k::TEXT);
            k::hover_tip(ui, &r, "Copy");
            if r.clicked() { ui.ctx().copy_text(url.clone()); k::show_toast(ui.ctx(), "Link copied"); }
            let del = Rect::from_center_size(pos2(right - 22.0, row.center().y), vec2(24.0, 24.0));
            let r = ui.interact(del, ui.id().with(("dl-delete", &link.name)), Sense::click());
            if r.hovered() { ui.painter().rect_filled(del, 4, k::HOVER); }
            k::glyph(ui, del.center(), icon::TRASH, 13.0, k::TEXT);
            k::hover_tip(ui, &r, "Delete");
            if r.clicked() { remove_link(p, &link.name); }
            y = row.bottom();
        }
    }
    ui.allocate_space(vec2(1.0, (y + 37.0 - ui.cursor().min.y).max(0.0)));
    false
}

/// Analytics: the empty card while Dynamic Links is off; on, FullApp says where the counts are (the server of the
/// domain counts them).
fn analytics_page(p: &Project, ui: &mut Ui, x: f32) -> bool {
    let top = ui.cursor().min.y + 18.0;
    let (clicked, bottom) = if !enabled(p) {
        empty_card(ui, x, top, CHART_LINE, "Turn on Dynamic Links to see analytics", "Clicks, opens and fallbacks show up here once Dynamic Links is on.", "Go to Setup", "dl-analytics-setup")
    } else {
        empty_card(ui, x, top, CHART_LINE, "Clicks are counted by the server of your link domain", "FullApp does not host your links: the server that serves your domain counts their clicks, opens and fallbacks.", "Go to Setup", "dl-analytics-setup")
    };
    ui.allocate_space(vec2(1.0, bottom + 37.0 - ui.cursor().min.y));
    clicked
}

/// « Create a link »: a name, the page, its parameters' values; Create saves it in the project.
fn dialog(p: &mut Project, ctx: &egui::Context, v: &mut View) {
    let Some(mut d) = v.dialog.take() else { return };
    let pages: Vec<String> = p.pages.iter().map(|pg| pg.name.clone()).collect();
    if pages.is_empty() { return; }
    d.page = d.page.min(pages.len() - 1);
    let params: Vec<String> = p.pages[d.page].params.iter().map(|v| v.name.clone()).collect();
    d.params.resize(params.len(), String::new());
    let screen = ctx.content_rect();
    let h = 252.0 + params.len() as f32 * 66.0;
    let rect = Rect::from_center_size(screen.center(), vec2(440.0, h));
    let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !d.list;
    let name_error = d.tried && d.name.trim().is_empty();
    let taken = links(p).iter().any(|l| l.name.trim().eq_ignore_ascii_case(d.name.trim()));
    egui::Area::new(Id::new("dl-dialog-shade")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        ui.painter().rect_filled(screen, 0, Color32::from_black_alpha(110));
        ui.allocate_rect(screen, Sense::click());
    });
    let mut create = false;
    egui::Area::new(Id::new("dl-dialog")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
        ui.painter().rect(rect, 10, k::POPUP, Stroke::new(1.0, k::POPUP_EDGE), StrokeKind::Inside);
        ui.allocate_rect(rect, Sense::click());
        let x = rect.left() + 24.0;
        k::text(ui, x, rect.top() + 30.0, "Create a link", k::semibold(16.0), k::TEXT);
        k::text(ui, x, rect.top() + 66.0, "Name", k::regular(k::CONTROL), k::MUTED);
        let f = Rect::from_min_size(pos2(x, rect.top() + 80.0), vec2(rect.width() - 48.0, 32.0));
        let id = Id::new("dl-dialog-name");
        k::field_frame(ui, f, ui.memory(|m| m.has_focus(id)), name_error || taken);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(f).layout(egui::Layout::left_to_right(egui::Align::Center)));
        child.add_sized(f.size(), egui::TextEdit::singleline(&mut d.name).id(id).frame(false).margin(egui::Margin { left: 8, right: 8, top: 0, bottom: 0 }).vertical_align(egui::Align::Center).font(k::regular(k::CONTROL)).text_color(k::TEXT));
        if name_error { k::text(ui, x + 2.0, f.bottom() + 11.0, "Name cannot be empty", k::regular(12.0), crate::app_details::ERROR_TEXT); }
        else if taken { k::text(ui, x + 2.0, f.bottom() + 11.0, "A link has this name already", k::regular(12.0), crate::app_details::ERROR_TEXT); }
        k::text(ui, x, rect.top() + 140.0, "Page", k::regular(k::CONTROL), k::MUTED);
        let s = Rect::from_min_size(pos2(x, rect.top() + 154.0), vec2(rect.width() - 48.0, 32.0));
        if k::select_box(ui, s, "dl-dialog-page", &pages[d.page]).clicked() { d.list = !d.list; }
        // The page's parameters: their values in the link's query.
        let mut y = s.bottom() + 26.0;
        for (i, name) in params.iter().enumerate() {
            k::text(ui, x, y, name, k::regular(k::CONTROL), k::MUTED);
            let f = Rect::from_min_size(pos2(x, y + 14.0), vec2(rect.width() - 48.0, 32.0));
            let id = Id::new(("dl-dialog-param", i));
            k::field_frame(ui, f, ui.memory(|m| m.has_focus(id)), false);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(f).layout(egui::Layout::left_to_right(egui::Align::Center)));
            child.add_sized(f.size(), egui::TextEdit::singleline(&mut d.params[i]).id(id).frame(false).margin(egui::Margin { left: 8, right: 8, top: 0, bottom: 0 }).vertical_align(egui::Align::Center).font(k::regular(k::CONTROL)).text_color(k::TEXT));
            y += 66.0;
        }
        let cancel = Rect::from_min_size(pos2(rect.right() - 24.0 - 80.0 - 8.0 - 76.0, rect.bottom() - 56.0), vec2(76.0, 32.0));
        if k::secondary(ui, cancel, "Cancel", "dl-dialog-cancel").clicked() { close = true; }
        let ok = Rect::from_min_size(pos2(rect.right() - 24.0 - 80.0, rect.bottom() - 56.0), vec2(80.0, 32.0));
        if k::primary(ui, ok, None, "Create", true, "dl-dialog-create").clicked() { create = true; }
        if d.list {
            match k::list_popup_plain(ctx, Id::new("dl-dialog-pages"), s, &pages, Some(d.page), "No pages") {
                k::ListResult::Picked(i) => { d.page = i; d.list = false; d.params.clear(); }
                k::ListResult::Closed => d.list = false,
                k::ListResult::Open => {}
            }
        }
    });
    if create {
        d.tried = true;
        if !d.name.trim().is_empty() && !taken {
            let link = Link { name: d.name.trim().to_string(), page: pages[d.page].clone(), params: params.iter().cloned().zip(d.params.iter().map(|v| v.trim().to_string())).filter(|(_, v)| !v.is_empty()).collect() };
            add_link(p, &link);
            close = true;
        }
    }
    if !close { v.dialog = Some(d); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::ui_test::{click, frame};

    fn project(settings: &[(&Key, &str)]) -> Project {
        let mut p = crate::settings_parity::start_project("mytesta");
        for (k, v) in settings { k.set(&mut p, *v); }
        p
    }

    #[test]
    fn the_switch_works_and_go_to_setup_opens_setup() {
        let ctx = egui::Context::default();
        let mut a = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        a.screenshot = None;
        a.open_project(project(&[]), None);
        a.view = crate::app::View::Editor;
        a.left = crate::app::LeftTab::Settings;
        a.schema.settings_sel = crate::settings_parity::section_index("DYNAMIC LINKS > Links").unwrap();
        click(&ctx, &mut a, [1600.0, 1000.0], "Go to Setup");
        frame(&ctx, &mut a, [1600.0, 1000.0], vec![]);
        assert_eq!(crate::settings::SECTIONS[a.schema.settings_sel].name, "Setup");
        click(&ctx, &mut a, [1600.0, 1000.0], "Enable FullApp Dynamic Links");
        assert!(enabled(&a.project));
        click(&ctx, &mut a, [1600.0, 1000.0], "Enable FullApp Dynamic Links");
        assert!(!enabled(&a.project));
    }

    #[test]
    fn links_and_their_export() {
        let mut p = project(&[(&dl::ENABLED, "true"), (&dl::DOMAIN, "https://Links.Example.com/"), (&dl::TEAM_ID, "ABCDE12345"), (&dl::ANDROID_SHA256, &vec!["ab"; 32].join(":"))]);
        assert_eq!(domain(&p).as_deref(), Some("links.example.com"));
        let page = p.pages[0].name.clone();
        p.pages[0].params.push(crate::model::Variable::new("code", crate::model::VarType::String, ""));
        p.pages[0].params.push(crate::model::Variable::new("count", crate::model::VarType::Integer, "0"));
        add_link(&mut p, &Link { name: "Promo".into(), page: page.clone(), params: vec![("code".into(), "a b&c".into()), ("count".into(), "3".into()), ("gone".into(), "x".into())] });
        let saved = links(&p);
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].params.len(), 3);
        assert_eq!(link_url(&p, &saved[0]).unwrap(), "https://links.example.com/HomePage?code=a%20b%26c&count=3");
        assert!(android_intent(&p).contains("android:host=\"links.example.com\""));
        assert!(ios_entitlements(&p).contains("applinks:links.example.com"));
        let written = files(&p);
        assert!(written[0].text.contains("\"com.mycompany.mytesta\"") && written[0].text.contains(&vec!["AB"; 32].join(":")));
        assert!(written[1].text.contains("ABCDE12345.com.mycompany.mytesta"));
        assert!(issues(&p).is_empty());
        let pbx = xcode_entitlements(&p, "\t\t\t\tPRODUCT_BUNDLE_IDENTIFIER = com.mycompany.mytesta;\n\t\t\t\tPRODUCT_BUNDLE_IDENTIFIER = com.mycompany.mytesta.RunnerTests;\n");
        assert_eq!(pbx.matches("CODE_SIGN_ENTITLEMENTS").count(), 1);
        remove_link(&mut p, "Promo");
        assert!(links(&p).is_empty());
        // Off: nothing in the export, the settings kept.
        dl::ENABLED.set(&mut p, false);
        assert!(android_intent(&p).is_empty() && files(&p).is_empty());
        assert_eq!(dl::TEAM_ID.or(&p, ""), "ABCDE12345");
        let p = project(&[(&dl::ENABLED, "true")]);
        assert_eq!(issues(&p), ["Dynamic Links needs the domain that hosts the links."]);
    }
}

pub(crate) fn fingerprint_error(value: &str) -> Option<String> {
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
