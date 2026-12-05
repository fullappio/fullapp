use crate::studio::*;
use crate::setting::{Section, SECTIONS};
use egui::{pos2, text::LayoutJob, vec2, Align2, Color32, FontFamily, FontId, Rect, Sense, Stroke, TextFormat, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub const MUTED: Role = Role::BuildSettingNavMuted;
pub const BRIGHT: Role = Role::BuildSettingNavBright;
pub const ROW_FILL: Role = Role::BuildSettingNavRow;
pub const COLUMN_FILL: Role = Role::BuildSettingNavColumn;
pub const SEARCH_BORDER: Role = Role::BuildSettingNavSearchEdge;
pub const SEARCH_FOCUS: Role = Role::BuildSettingNavSearchFocus;
pub const SEARCH_HOVER: Role = Role::BuildSettingNavRow;

pub const GROUPS: [(&str, &str); 6] = [
    ("GENERAL", "GENERAL"),
    ("PROJECT SETUP", "PROJECT SETUP"),
    ("APP SETTINGS", "APP SETTINGS"),
    ("DYNAMIC LINKS", "DYNAMIC LINKS"),
    ("IN APP PURCHASE", "IN APP PURCHASES & SUBSCRIPTIONS"),
    ("INTEGRATIONS", "INTEGRATIONS"),
];

pub const PAGES: &[(&str, &str, char, &[&str])] = &[
    ("GENERAL", "App Details", '\u{e426}', &["package name", "version", "deep link"]),
    ("GENERAL", "App Assets", '\u{e0f6}', &["icon", "splash"]),
    ("GENERAL", "Nav Bar & App Bar", '\u{e42c}', &[]),
    ("GENERAL", "Walkthroughs", '\u{e53e}', &[]),
    ("PROJECT SETUP", "Collaboration", '\u{e1a4}', &["team", "invite"]),
    ("PROJECT SETUP", "Languages", '\u{e0fe}', &["translation"]),
    ("PROJECT SETUP", "Platforms", '\u{e3a2}', &["web"]),
    ("PROJECT SETUP", "Permissions", '\u{e10b}', &[]),
    ("PROJECT SETUP", "Project Dependencies", '\u{e0ff}', &["dependency"]),
    ("PROJECT SETUP", "Dev Environments", '\u{e1b1}', &["environment"]),
    ("PROJECT SETUP", "Best practices", '\u{e240}', &["ai agent"]),
    ("APP SETTINGS", "Backend", '\u{e0ad}', &["firebase", "supabase", "appwrite", "sqlite", "database", "backend", "self-hosted", "app check", "crashlytics", "performance", "remote config", "storage", "users", "secrets", "functions"]),
    ("APP SETTINGS", "Authentication", '\u{e19f}', &["login", "sign in"]),
    ("APP SETTINGS", "Push Notifications", '\u{e1f1}', &["push", "notifications", "fcm", "apns"]),
    ("APP SETTINGS", "Live Activities", '\u{e038}', &[]),
    ("APP SETTINGS", "Mobile Deployment", '\u{e163}', &["app store", "app stores", "play store", "apns"]),
    ("APP SETTINGS", "Web Deployment", '\u{e11d}', &["custom domain", "hosting"]),
    ("APP SETTINGS", "Publish as Library", '\u{e0e8}', &["dependency"]),
    ("APP SETTINGS", "In App Purchases", '\u{e0aa}', &["payment", "stripe", "braintree", "revenuecat", "razorpay", "in app purchase", "subscription"]),
    ("DYNAMIC LINKS", "Setup", '\u{e154}', &["ios team id", "app deep link domain"]),
    ("DYNAMIC LINKS", "Links", '\u{e102}', &["firebase dynamic links", "app invite", "deep link"]),
    ("DYNAMIC LINKS", "Analytics", '\u{e2a5}', &["deep link analytics"]),
    ("INTEGRATIONS", "GitHub", '\u{e0e2}', &[]),
    ("INTEGRATIONS", "Algolia", '\u{e151}', &["search"]),
    ("INTEGRATIONS", "Google Analytics", '\u{e2a3}', &[]),
    ("INTEGRATIONS", "Google Maps", '\u{e110}', &[]),
    ("INTEGRATIONS", "AdMob", '\u{e235}', &["ads"]),
    ("INTEGRATIONS", "Mux Livestream", '\u{e142}', &["video"]),
    ("INTEGRATIONS", "OneSignal", '\u{e224}', &["email"]),
];

const LUCIDE_SEARCH: char = '\u{e151}';

fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

pub fn page_key(name: &str) -> String {
    format!("build-setting-page-{}", slug(name))
}

pub fn group_key(group: &str) -> String {
    format!("build-setting-group-{}", slug(group))
}

pub fn page_name(name: &str) -> String {
    fullapp_i18n::tr(&crate::LOCALE, &page_key(name))
}

pub fn group_name(group: &str) -> String {
    fullapp_i18n::tr(&crate::LOCALE, &group_key(group))
}

fn lucide(size: f32) -> FontId { FontId::new(size, FontFamily::Name("lucide-light".into())) }
fn lucide_regular(size: f32) -> FontId { FontId::new(size, FontFamily::Name("widget-lucide".into())) }
fn regular(size: f32) -> FontId { FontId::new(size, FontFamily::Proportional) }
fn semibold(size: f32) -> FontId { fullapp_ui::semibold(size) }

fn place(section: &Section) -> Option<(usize, &'static str, char, &'static [&'static str])> {
    PAGES.iter().position(|(g, n, ..)| *n == section.name && *g == section.group)
        .map(|i| (i, PAGES[i].0, PAGES[i].2, PAGES[i].3))
}

pub fn name_match(name: &str, query: &str) -> Option<std::ops::Range<usize>> {
    if query.is_empty() { return None; }
    let lower = name.to_lowercase();
    lower.find(&query.to_lowercase()).filter(|_| lower.len() == name.len()).map(|start| start..start + query.len())
}

pub fn matches(name: &str, keywords: &[&str], query: &str) -> bool {
    let q = query.to_lowercase();
    q.is_empty() || name.to_lowercase().contains(&q) || keywords.iter().any(|k| k.contains(&q))
}

pub fn listed(query: &str) -> Vec<(usize, &'static str)> {
    let mut out: Vec<(usize, usize, &'static str)> = SECTIONS.iter().enumerate()
        .filter_map(|(i, s)| place(s).map(|(order, group, _, keywords)| (order, i, group, s, keywords)))
        .filter(|(_, _, _, s, keywords)| matches(s.name, keywords, query) || matches(&page_name(s.name), &[], query))
        .map(|(order, i, group, ..)| (order, i, group)).collect();
    out.sort();
    out.into_iter().map(|(_, i, g)| (i, g)).collect()
}

fn fold_id(group: &str) -> egui::Id { egui::Id::new(("settings_group_folded", group)) }

pub fn folded(ctx: &egui::Context, group: &str) -> bool {
    ctx.data_mut(|d| d.get_persisted::<bool>(fold_id(group)).unwrap_or(false))
}

pub fn set_folded(ctx: &egui::Context, group: &str, on: bool) {
    ctx.data_mut(|d| d.insert_persisted(fold_id(group), on));
}

fn search(app: &mut FlowApp, ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    let id = egui::Id::new("app_settings_search");
    let focused = ui.memory(|m| m.has_focus(id));
    let hovered = ui.rect_contains_pointer(rect);
    let fill = color(ui, if hovered || focused { SEARCH_HOVER } else { COLUMN_FILL });
    ui.painter().rect(rect, 6.0, fill, Stroke::new(1.0, color(ui, if focused { SEARCH_FOCUS } else { SEARCH_BORDER })), egui::StrokeKind::Inside);
    ui.painter().text(pos2(rect.left() + 17.0, rect.center().y), Align2::CENTER_CENTER, LUCIDE_SEARCH.to_string(), lucide_regular(14.0), color(ui, if focused { BRIGHT } else { MUTED }));
    let (bright, muted) = (color(ui, BRIGHT), color(ui, MUTED));
    let clear = !app.schema.settings_search.is_empty();
    let text_rect = Rect::from_min_max(pos2(rect.left() + 31.0, rect.top() + 1.0), pos2(rect.right() - if clear { 30.0 } else { 8.0 }, rect.bottom() - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let edit = egui::TextEdit::singleline(&mut app.schema.settings_search).id(id).frame(false)
        .font(regular(13.0)).text_color(bright)
        .hint_text(egui::RichText::new(t!("build-setting-search-app-settings")).font(regular(13.0)).color(muted))
        .margin(egui::Margin::ZERO).vertical_align(egui::Align::Center).desired_width(text_rect.width());
    child.add_sized(text_rect.size(), edit);
    if clear {
        let x = Rect::from_center_size(pos2(rect.right() - 20.0, rect.center().y), vec2(20.0, 20.0));
        let response = ui.interact(x, id.with("clear"), Sense::click());
        ui.painter().text(x.center(), Align2::CENTER_CENTER, LUCIDE_X.to_string(), lucide_regular(15.0), if response.hovered() || focused { bright } else { muted });
        if response.clicked() {
            app.schema.settings_search.clear();
            if focused { ui.memory_mut(|m| m.request_focus(id)); }
        }
    }
}

fn group_title(ui: &mut Ui, group: &str, title: &str) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    let folded = folded(ui.ctx(), group);
    let muted = color(ui, MUTED);
    let mut job = LayoutJob::default();
    job.append(title, 0.0, TextFormat { font_id: semibold(11.0), color: muted, extra_letter_spacing: 1.0, ..Default::default() });
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let y = rect.top() + 20.0;
    ui.painter().galley(pos2(rect.left(), y - galley.size().y / 2.0), galley, muted);
    ui.painter().text(pos2(rect.right() - 3.0, y), Align2::CENTER_CENTER,
        (if folded { LUCIDE_CHEVRON_RIGHT } else { LUCIDE_CHEVRON_DOWN }).to_string(), lucide_regular(14.0), muted);
    if response.clicked() { set_folded(ui.ctx(), group, !folded); }
}

fn page_row(app: &mut FlowApp, ui: &mut Ui, index: usize, icon: char, query: &str) {
    let s = &SECTIONS[index];
    let (slot, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    let rect = Rect::from_min_max(pos2(slot.left() - 4.0, slot.top() + 1.0), pos2(slot.right() + 4.0, slot.bottom() - 1.0));
    let response = ui.interact(rect, egui::Id::new(("settings_page_row", index)), Sense::click());
    let on = app.schema.settings_sel == index;
    if on || response.hovered() { ui.painter().rect_filled(rect, 6.0, color(ui, ROW_FILL)); }
    let (bright, muted) = (color(ui, BRIGHT), color(ui, MUTED));
    let y = rect.center().y;
    let shift = if s.name == "Firebase" { 2.0 } else { 0.0 };
    ui.painter().text(pos2(slot.left() + 11.0 + shift / 2.0, y), Align2::CENTER_CENTER, icon.to_string(), lucide(15.0), if on { bright } else { muted });
    let mut job = LayoutJob::default();
    let plain = TextFormat { font_id: if on { semibold(13.0) } else { regular(13.0) }, color: if on { bright } else { muted }, ..Default::default() };
    let found = TextFormat { font_id: semibold(13.0), color: bright, ..Default::default() };
    let name = page_name(s.name);
    match name_match(&name, query) {
        Some(r) => {
            job.append(&name[..r.start], 0.0, plain.clone());
            job.append(&name[r.clone()], 0.0, found);
            job.append(&name[r.end..], 0.0, plain);
        }
        None => job.append(&name, 0.0, plain),
    }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter().galley(pos2(slot.left() + 26.0 + shift, y - galley.size().y / 2.0), galley, muted);
    if response.clicked() { app.schema.settings_sel = index; }
}

pub fn nav(app: &mut FlowApp, ui: &mut Ui) {
    let light = app.dashboard.light;
    crate::setting::look::zone(ui, light, |ui| column(app, ui));
}

fn column(app: &mut FlowApp, ui: &mut Ui) {
    let top = ui.max_rect().top();
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    let (title, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().text(pos2(title.left(), top + 16.0), Align2::LEFT_CENTER, t!("build-setting-app-settings"), semibold(14.0), color(ui, BRIGHT));
    ui.add_space(12.0);
    search(app, ui);
    ui.add_space(9.0);
    let query = app.schema.settings_search.clone();
    let pages = listed(&query);
    if pages.is_empty() {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        ui.painter().text(pos2(r.center().x, r.top() + 21.0), Align2::CENTER_CENTER, t!("build-setting-no-results-found"), regular(13.0), color(ui, MUTED));
        return;
    }
    let list = ui.available_rect_before_wrap();
    let output = egui::ScrollArea::vertical().id_salt("settings_column").auto_shrink([false, false])
        .scroll_bar_rect(Rect::from_min_max(pos2(list.right() + 11.0, list.top()), pos2(list.right() + 16.0, list.bottom())))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let mut last = "";
            let mut shown_folded = false;
            for (index, group) in pages {
                if group != last {
                    if !last.is_empty() { ui.add_space(if shown_folded { 0.0 } else { 1.0 }); }
                    let title = group_name(GROUPS.iter().find(|(g, _)| *g == group).map(|(g, _)| *g).unwrap_or(group));
                    group_title(ui, group, &title);
                    shown_folded = folded(ui.ctx(), group);
                    if !shown_folded { ui.add_space(3.0); }
                    last = group;
                }
                if shown_folded { continue; }
                let icon = place(&SECTIONS[index]).map(|p| p.2).unwrap_or(' ');
                page_row(app, ui, index, icon, &query);
            }
            ui.add_space(32.0);
        });
    let (offset, content, view) = (output.state.offset.y, output.content_size.y, output.inner_rect.height());
    let fade = |ui: &Ui, rect: Rect, down: bool| {
        let mut mesh = egui::Mesh::default();
        let (clear, solid) = (Color32::TRANSPARENT, color(ui, COLUMN_FILL));
        let (a, b) = if down { (clear, solid) } else { (solid, clear) };
        mesh.colored_vertex(rect.left_top(), a);
        mesh.colored_vertex(rect.right_top(), a);
        mesh.colored_vertex(rect.left_bottom(), b);
        mesh.colored_vertex(rect.right_bottom(), b);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(1, 2, 3);
        ui.painter().add(egui::Shape::mesh(mesh));
    };
    let inner = output.inner_rect.expand2(vec2(4.0, 0.0));
    if offset > 0.5 { fade(ui, Rect::from_min_size(inner.left_top(), vec2(inner.width(), 28.0)), false); }
    if offset + view < content - 0.5 { fade(ui, Rect::from_min_max(pos2(inner.left(), inner.bottom() - 28.0), inner.right_bottom()), true); }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(query: &str) -> Vec<&'static str> {
        listed(query).into_iter().map(|(i, _)| SECTIONS[i].name).collect()
    }

    #[test]
    fn the_column_lists_the_originals_pages_in_its_order() {
        let shown: Vec<&str> = names("");
        let expected: Vec<&str> = PAGES.iter().map(|p| p.1).filter(|n| SECTIONS.iter().any(|s| s.name == *n)).collect();
        assert_eq!(shown, expected);
        assert_eq!(&shown[..5], ["App Details", "App Assets", "Nav Bar & App Bar", "Walkthroughs", "Collaboration"]);
        assert!(!shown.contains(&"Gemini") && !shown.contains(&"AI Skills"));
        assert_eq!(listed("").iter().find(|(i, _)| SECTIONS[*i].name == "Backend").unwrap().1, "APP SETTINGS");
        let auth_pos = shown.iter().position(|n| *n == "Authentication").unwrap();
        assert_eq!(shown[auth_pos + 1], "Push Notifications");
    }

    #[test]
    fn search_finds_names_and_hidden_keywords_like_the_original() {
        assert_eq!(names("push"), ["Push Notifications"]);
        assert_eq!(names("Push"), ["Push Notifications"]);
        assert_eq!(names("fcm"), ["Push Notifications"]);
        assert_eq!(names("apns"), ["Push Notifications", "Mobile Deployment"]);
        assert_eq!(names("fire"), ["Backend", "Links"]);
        assert_eq!(names("google"), ["Google Analytics", "Google Maps"]);
        assert_eq!(names("deploy"), ["Mobile Deployment", "Web Deployment"]);
        assert_eq!(names("app stores"), ["Mobile Deployment"]);
        assert_eq!(names("app"), ["App Details", "App Assets", "Nav Bar & App Bar", "Backend", "Mobile Deployment", "In App Purchases", "Setup", "Links"]);
        assert_eq!(names("firebase"), ["Backend", "Links"]);
        for q in ["appwrite", "self-hosted", "supabase", "sqlite", "tab"] {
            assert_eq!(names(q), ["Backend"], "{q}");
        }
        assert_eq!(names("team"), ["Collaboration", "Setup"]);
        assert_eq!(names("domain"), ["Web Deployment", "Setup"]);
        assert_eq!(names("ios"), ["Setup"]);
        assert_eq!(names("purchase"), ["In App Purchases"]);
        assert_eq!(names("pay"), ["In App Purchases"]);
        assert_eq!(names("deep"), ["App Details", "Setup", "Links", "Analytics"]);
        assert_eq!(names("analytics"), ["Analytics", "Google Analytics"]);
        assert_eq!(names("dependency"), ["Project Dependencies", "Publish as Library"]);
        let live = names("live");
        assert!(live.contains(&"Mux Livestream"));
        assert_eq!(live.contains(&"Live Activities"), SECTIONS.iter().any(|s| s.name == "Live Activities"));
        let space = names(" ");
        for n in ["App Details", "Backend", "Project Dependencies", "Authentication", "Push Notifications", "Mobile Deployment", "Setup", "Links", "Analytics", "In App Purchases", "Google Analytics"] {
            assert!(space.contains(&n), "{n}");
        }
        for n in ["Collaboration", "Languages", "Platforms", "Permissions", "Stripe", "Braintree", "Razorpay", "Supabase", "SQLite", "GitHub", "Algolia"] {
            assert!(!space.contains(&n), "{n}");
        }
        for q in ["key", "zzz", "theme", "api", "android", "camera", "location", "pubspec", "lint", "member", "locale", "onboarding", "tour",
            "testflight", "apple", "paypal", "widget", "dart", "flutter", "branch", "general", "setting", &"a".repeat(110)] {
            assert!(names(q).is_empty(), "{q}: {:?}", names(q));
        }
        assert_eq!(names("ai"), ["App Details", "Best practices", "Web Deployment", "In App Purchases", "Setup", "OneSignal"]);
        assert_eq!(names("agent"), ["Best practices"]);
        for q in ["crashlytics", "app check", "performance", "remote config"] {
            assert_eq!(names(q), ["Backend"], "{q}");
        }
        assert_eq!(names("mux"), ["Mux Livestream"]);
        for q in ["gemini", "openai", "llm", "mapbox", "custom code"] {
            assert!(names(q).is_empty(), "{q}: {:?}", names(q));
        }
    }

    #[test]
    fn the_found_part_of_the_name_is_located() {
        assert_eq!(name_match("Push Notifications", "push"), Some(0..4));
        assert_eq!(name_match("Nav Bar & App Bar", "app"), Some(10..13));
        assert_eq!(name_match("Firebase", "app"), None);
    }

    #[test]
    fn a_fold_belongs_to_its_group_while_searching() {
        let ctx = egui::Context::default();
        set_folded(&ctx, "GENERAL", true);
        assert!(!folded(&ctx, "APP SETTINGS"));
        assert_eq!(listed("push"), vec![(SECTIONS.iter().position(|s| s.name == "Push Notifications").unwrap(), "APP SETTINGS")]);
        assert!(folded(&ctx, "GENERAL"));
    }
}
