//! The « App Settings » column, as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
//! 00-colonne): the title, the « Search App Settings... » field with its clear button, then the pages grouped under
//! GENERAL, PROJECT SETUP, APP SETTINGS, DYNAMIC LINKS, IN APP PURCHASES & SUBSCRIPTIONS and INTEGRATIONS, each group
//! folded by a click on its title. Only the list scrolls, with a fade where it runs under an edge.
//!
//! The search keeps the original's rules: case-insensitive substring of the page name (the part found in bold) or of
//! one of the page's hidden keywords (« fire » finds Firebase and Links); group titles are not searched; a space is
//! a character like the others. The fold of a group belongs to the group: the original attached it to the position
//! of the group in the list shown, so a search could show another group folded (a defect not kept).
use crate::app::*;
use crate::settings::{Section, SECTIONS};
use egui::{pos2, text::LayoutJob, vec2, Align2, Color32, FontFamily, FontId, Rect, Sense, Stroke, TextFormat, Ui};

/// Colours sampled on the original's column (26-etat-final): page names, icons, group titles and the search's
/// hint share one grey; the open page is near white on a lighter row, as is a row under the pointer.
pub const MUTED: Color32 = Color32::from_rgb(0x92, 0x9B, 0xA4);
pub const BRIGHT: Color32 = Color32::from_rgb(0xF4, 0xF5, 0xF7);
pub const ROW_FILL: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);
pub const COLUMN_FILL: Color32 = Color32::from_rgb(0x15, 0x18, 0x1B);
pub const SEARCH_BORDER: Color32 = Color32::from_rgb(0x21, 0x25, 0x29);
pub const SEARCH_FOCUS: Color32 = Color32::from_rgb(0x5B, 0x4C, 0xF0);
pub const SEARCH_HOVER: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22);

/// The groups, in the column's order, with the title the column shows.
pub const GROUPS: [(&str, &str); 6] = [
    ("GENERAL", "GENERAL"),
    ("PROJECT SETUP", "PROJECT SETUP"),
    ("APP SETTINGS", "APP SETTINGS"),
    ("DYNAMIC LINKS", "DYNAMIC LINKS"),
    ("IN APP PURCHASE", "IN APP PURCHASES & SUBSCRIPTIONS"),
    ("INTEGRATIONS", "INTEGRATIONS"),
];

/// Every page of the column in the original's order (« Best practices » and « Live Activities » take their place
/// as soon as their section exists), with its Lucide icon (Lucide300.ttf codepoints, matched on the captures) and
/// the hidden keywords the original's search also looks in (inventory.json, mots_cles_caches; « No results found »
/// for key, theme, api, android, camera, location, pubspec, lint, member, locale, onboarding, tour, fcm, apns,
/// testflight, apple, paypal, widget, dart, flutter, branch, general, setting; verification-finale.json: also for gemini,
/// openai, llm, mapbox and custom code, while « ai » also finds Best practices and OneSignal, « agent » Best practices,
/// and crashlytics, app check, performance and remote config find Firebase).
pub const PAGES: &[(&str, &str, char, &[&str])] = &[
    ("GENERAL", "App Details", '\u{e426}', &["package name", "version", "deep link"]),
    ("GENERAL", "App Assets", '\u{e0f6}', &["icon", "splash"]),
    ("GENERAL", "Nav Bar & App Bar", '\u{e42c}', &[]),
    ("GENERAL", "Walkthroughs", '\u{e53e}', &[]),
    ("PROJECT SETUP", "Collaboration", '\u{e1a4}', &["team", "invite"]),
    ("PROJECT SETUP", "Firebase", '\u{e0d2}', &["database", "app check", "crashlytics", "performance", "remote config"]),
    ("PROJECT SETUP", "Languages", '\u{e0fe}', &["translation"]),
    ("PROJECT SETUP", "Platforms", '\u{e3a2}', &["web"]),
    ("PROJECT SETUP", "Permissions", '\u{e10b}', &[]),
    ("PROJECT SETUP", "Project Dependencies", '\u{e0ff}', &["dependency"]),
    ("PROJECT SETUP", "Dev Environments", '\u{e1b1}', &["environment"]),
    ("PROJECT SETUP", "Best practices", '\u{e240}', &["ai agent"]),
    ("APP SETTINGS", "Authentication", '\u{e19f}', &["login", "sign in"]),
    ("APP SETTINGS", "Push Notifications", '\u{e1f1}', &[]),
    ("APP SETTINGS", "Live Activities", '\u{e038}', &[]),
    ("APP SETTINGS", "Mobile Deployment", '\u{e163}', &["app store", "play store"]),
    ("APP SETTINGS", "Web Deployment", '\u{e11d}', &["custom domain", "hosting"]),
    ("APP SETTINGS", "Publish as Library", '\u{e0e8}', &["dependency"]),
    ("DYNAMIC LINKS", "Setup", '\u{e154}', &["ios team id", "app deep link domain"]),
    ("DYNAMIC LINKS", "Links", '\u{e102}', &["firebase dynamic links", "app invite", "deep link"]),
    ("DYNAMIC LINKS", "Analytics", '\u{e2a5}', &["deep link analytics"]),
    ("IN APP PURCHASE", "Stripe", '\u{e0aa}', &["payment"]),
    ("IN APP PURCHASE", "Braintree", '\u{e0aa}', &["payment"]),
    ("IN APP PURCHASE", "RevenueCat", '\u{e0aa}', &["payment", "in app purchase", "subscription"]),
    ("IN APP PURCHASE", "Razorpay", '\u{e0aa}', &["payment"]),
    ("INTEGRATIONS", "Supabase", '\u{e1b4}', &["database"]),
    ("INTEGRATIONS", "SQLite", '\u{e0ad}', &[]),
    ("INTEGRATIONS", "GitHub", '\u{e0e2}', &[]),
    ("INTEGRATIONS", "Algolia", '\u{e151}', &["search"]),
    ("INTEGRATIONS", "Google Analytics", '\u{e2a3}', &[]),
    ("INTEGRATIONS", "Google Maps", '\u{e110}', &[]),
    ("INTEGRATIONS", "AdMob", '\u{e235}', &["ads"]),
    ("INTEGRATIONS", "Mux Livestream", '\u{e142}', &["video"]),
    ("INTEGRATIONS", "OneSignal", '\u{e224}', &["email"]),
];

const LUCIDE_SEARCH: char = '\u{e151}';

fn lucide(size: f32) -> FontId { FontId::new(size, FontFamily::Name("lucide-light".into())) }
/// The original's regular-stroke Lucide, for the field's and the groups' marks (bolder than the pages' icons).
fn lucide_regular(size: f32) -> FontId { FontId::new(size, FontFamily::Name("widget-lucide".into())) }
fn regular(size: f32) -> FontId { FontId::new(size, FontFamily::Proportional) }
fn semibold(size: f32) -> FontId { fullapp_kit::ui::semibold(size) }

/// A page of the column: its place in the list (None for a page the column does not list) and its group.
fn place(section: &Section) -> Option<(usize, &'static str, char, &'static [&'static str])> {
    PAGES.iter().position(|(g, n, ..)| *n == section.name && (*g == section.group || section.name == "Supabase"))
        .map(|i| (i, PAGES[i].0, PAGES[i].2, PAGES[i].3))
}

/// Where the query sits in the page's name (a byte range of the name), if it does.
pub fn name_match(name: &str, query: &str) -> Option<std::ops::Range<usize>> {
    if query.is_empty() { return None; }
    let lower = name.to_lowercase();
    // ASCII names: the lowercase name has the same byte offsets.
    lower.find(&query.to_lowercase()).filter(|_| lower.len() == name.len()).map(|start| start..start + query.len())
}

/// Whether a page answers the query: its name or one of its hidden keywords contains it.
pub fn matches(name: &str, keywords: &[&str], query: &str) -> bool {
    let q = query.to_lowercase();
    q.is_empty() || name.to_lowercase().contains(&q) || keywords.iter().any(|k| k.contains(&q))
}

/// The pages the column lists for a query, in order: (section index, group).
pub fn listed(query: &str) -> Vec<(usize, &'static str)> {
    let mut out: Vec<(usize, usize, &'static str)> = SECTIONS.iter().enumerate()
        .filter_map(|(i, s)| place(s).map(|(order, group, _, keywords)| (order, i, group, s, keywords)))
        .filter(|(_, _, _, s, keywords)| matches(s.name, keywords, query))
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

/// The search field: 32 high with a 1-point edge (the accent while typing), the magnifier, and a clear button (×)
/// while it holds text.
fn search(app: &mut FlowApp, ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    let id = egui::Id::new("app_settings_search");
    let focused = ui.memory(|m| m.has_focus(id));
    let hovered = ui.rect_contains_pointer(rect);
    let fill = if hovered || focused { SEARCH_HOVER } else { COLUMN_FILL };
    ui.painter().rect(rect, 6.0, fill, Stroke::new(1.0, if focused { SEARCH_FOCUS } else { SEARCH_BORDER }), egui::StrokeKind::Inside);
    ui.painter().text(pos2(rect.left() + 17.0, rect.center().y), Align2::CENTER_CENTER, LUCIDE_SEARCH.to_string(), lucide_regular(14.0), if focused { BRIGHT } else { MUTED });
    let clear = !app.schema.settings_search.is_empty();
    let text_rect = Rect::from_min_max(pos2(rect.left() + 31.0, rect.top() + 1.0), pos2(rect.right() - if clear { 30.0 } else { 8.0 }, rect.bottom() - 1.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let edit = egui::TextEdit::singleline(&mut app.schema.settings_search).id(id).frame(false)
        .font(regular(13.0)).text_color(BRIGHT)
        .hint_text(egui::RichText::new("Search App Settings...").font(regular(13.0)).color(MUTED))
        .margin(egui::Margin::ZERO).vertical_align(egui::Align::Center).desired_width(text_rect.width());
    child.add_sized(text_rect.size(), edit);
    if clear {
        let x = Rect::from_center_size(pos2(rect.right() - 20.0, rect.center().y), vec2(20.0, 20.0));
        let response = ui.interact(x, id.with("clear"), Sense::click());
        ui.painter().text(x.center(), Align2::CENTER_CENTER, LUCIDE_X.to_string(), lucide_regular(15.0), if response.hovered() || focused { BRIGHT } else { MUTED });
        if response.clicked() {
            app.schema.settings_search.clear();
            // The field keeps the focus it had (the original's clear button doesn't take it).
            if focused { ui.memory_mut(|m| m.request_focus(id)); }
        }
    }
}

/// A group title: small letter-spaced caps, the chevron at the right; a click anywhere on it folds the group.
fn group_title(ui: &mut Ui, group: &str, title: &str) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    let folded = folded(ui.ctx(), group);
    let mut job = LayoutJob::default();
    job.append(title, 0.0, TextFormat { font_id: semibold(11.0), color: MUTED, extra_letter_spacing: 1.0, ..Default::default() });
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let y = rect.top() + 20.0;
    ui.painter().galley(pos2(rect.left(), y - galley.size().y / 2.0), galley, MUTED);
    ui.painter().text(pos2(rect.right() - 3.0, y), Align2::CENTER_CENTER,
        (if folded { LUCIDE_CHEVRON_RIGHT } else { LUCIDE_CHEVRON_DOWN }).to_string(), lucide_regular(14.0), MUTED);
    if response.clicked() { set_folded(ui.ctx(), group, !folded); }
}

/// A page row: 32 high in a 34 pitch, its icon and name; the open page and the row under the pointer on a lighter
/// fill, the open page's name in semibold white; the part of the name the search found in semibold white.
fn page_row(app: &mut FlowApp, ui: &mut Ui, index: usize, icon: char, query: &str) {
    let s = &SECTIONS[index];
    let (slot, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    let rect = Rect::from_min_max(pos2(slot.left() - 4.0, slot.top() + 1.0), pos2(slot.right() + 4.0, slot.bottom() - 1.0));
    let response = ui.interact(rect, egui::Id::new(("settings_page_row", index)), Sense::click());
    let on = app.schema.settings_sel == index;
    if on || response.hovered() { ui.painter().rect_filled(rect, 6.0, ROW_FILL); }
    let y = rect.center().y;
    // The Firebase mark is drawn wider in the original: its name starts 2 points further right.
    let shift = if s.name == "Firebase" { 2.0 } else { 0.0 };
    ui.painter().text(pos2(slot.left() + 11.0 + shift / 2.0, y), Align2::CENTER_CENTER, icon.to_string(), lucide(15.0), if on { BRIGHT } else { MUTED });
    let mut job = LayoutJob::default();
    let plain = TextFormat { font_id: if on { semibold(13.0) } else { regular(13.0) }, color: if on { BRIGHT } else { MUTED }, ..Default::default() };
    let found = TextFormat { font_id: semibold(13.0), color: BRIGHT, ..Default::default() };
    match name_match(s.name, query) {
        Some(r) => {
            job.append(&s.name[..r.start], 0.0, plain.clone());
            job.append(&s.name[r.clone()], 0.0, found);
            job.append(&s.name[r.end..], 0.0, plain);
        }
        None => job.append(s.name, 0.0, plain),
    }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter().galley(pos2(slot.left() + 26.0 + shift, y - galley.size().y / 2.0), galley, MUTED);
    if response.clicked() { app.schema.settings_sel = index; }
}

/// The column: title, search, and the grouped pages.
pub fn nav(app: &mut FlowApp, ui: &mut Ui) {
    let top = ui.max_rect().top();
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    let (title, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().text(pos2(title.left(), top + 16.0), Align2::LEFT_CENTER, "App Settings", semibold(14.0), BRIGHT);
    ui.add_space(12.0);
    search(app, ui);
    ui.add_space(9.0);
    let query = app.schema.settings_search.clone();
    let pages = listed(&query);
    if pages.is_empty() {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        ui.painter().text(pos2(r.center().x, r.top() + 21.0), Align2::CENTER_CENTER, "No results found", regular(13.0), MUTED);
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
                    let title = GROUPS.iter().find(|(g, _)| *g == group).map(|(_, t)| *t).unwrap_or(group);
                    group_title(ui, group, title);
                    shown_folded = folded(ui.ctx(), group);
                    if !shown_folded { ui.add_space(3.0); }
                    last = group;
                }
                if shown_folded { continue; }
                let icon = place(&SECTIONS[index]).map(|p| p.2).unwrap_or(' ');
                page_row(app, ui, index, icon, &query);
            }
            // The original leaves 32 under the last page at the end of the list (25-tout-deplie-bas).
            ui.add_space(32.0);
        });
    // The list fades out where it runs under the search or the card's bottom edge.
    let (offset, content, view) = (output.state.offset.y, output.content_size.y, output.inner_rect.height());
    let fade = |ui: &Ui, rect: Rect, down: bool| {
        let mut mesh = egui::Mesh::default();
        let (clear, solid) = (Color32::TRANSPARENT, COLUMN_FILL);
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
        assert_eq!(listed("").iter().find(|(i, _)| SECTIONS[*i].name == "Supabase").unwrap().1, "INTEGRATIONS");
    }

    #[test]
    fn search_finds_names_and_hidden_keywords_like_the_original() {
        assert_eq!(names("push"), ["Push Notifications"]);
        assert_eq!(names("Push"), ["Push Notifications"]);
        assert_eq!(names("fire"), ["Firebase", "Links"]);
        assert_eq!(names("google"), ["Google Analytics", "Google Maps"]);
        assert_eq!(names("deploy"), ["Mobile Deployment", "Web Deployment"]);
        assert_eq!(names("app"), ["App Details", "App Assets", "Nav Bar & App Bar", "Firebase", "Mobile Deployment", "Setup", "Links", "RevenueCat"]);
        assert_eq!(names("tab"), ["Firebase", "Supabase"]);
        assert_eq!(names("team"), ["Collaboration", "Setup"]);
        assert_eq!(names("domain"), ["Web Deployment", "Setup"]);
        assert_eq!(names("ios"), ["Setup"]);
        assert_eq!(names("purchase"), ["RevenueCat"]);
        assert_eq!(names("pay"), ["Stripe", "Braintree", "RevenueCat", "Razorpay"]);
        assert_eq!(names("deep"), ["App Details", "Setup", "Links", "Analytics"]);
        assert_eq!(names("analytics"), ["Analytics", "Google Analytics"]);
        assert_eq!(names("dependency"), ["Project Dependencies", "Publish as Library"]);
        let live = names("live");
        assert!(live.contains(&"Mux Livestream"));
        assert_eq!(live.contains(&"Live Activities"), SECTIONS.iter().any(|s| s.name == "Live Activities"));
        let space = names(" ");
        for n in ["App Details", "Firebase", "Project Dependencies", "Authentication", "Push Notifications", "Mobile Deployment", "Setup", "Links", "Analytics", "RevenueCat", "Google Analytics"] {
            assert!(space.contains(&n), "{n}");
        }
        for n in ["Collaboration", "Languages", "Platforms", "Permissions", "Stripe", "Braintree", "Razorpay", "Supabase", "SQLite", "GitHub", "Algolia"] {
            assert!(!space.contains(&n), "{n}");
        }
        for q in ["key", "zzz", "theme", "api", "android", "camera", "location", "pubspec", "lint", "member", "locale", "onboarding", "tour",
            "fcm", "apns", "testflight", "apple", "paypal", "widget", "dart", "flutter", "branch", "general", "setting", &"a".repeat(110)] {
            assert!(names(q).is_empty(), "{q}: {:?}", names(q));
        }
        // verification-finale.json (captures 43 to 54).
        assert_eq!(names("ai"), ["App Details", "Best practices", "Web Deployment", "Setup", "Braintree", "OneSignal"]);
        assert_eq!(names("agent"), ["Best practices"]);
        for q in ["crashlytics", "app check", "performance", "remote config"] {
            assert_eq!(names(q), ["Firebase"], "{q}");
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
        // GENERAL folded, then a search that only shows APP SETTINGS: that group stays open.
        assert!(!folded(&ctx, "APP SETTINGS"));
        assert_eq!(listed("push"), vec![(SECTIONS.iter().position(|s| s.name == "Push Notifications").unwrap(), "APP SETTINGS")]);
        assert!(folded(&ctx, "GENERAL"));
    }
}
