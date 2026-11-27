//! APP SETTINGS › Live Activities as FlutterFlow Studio 7.2.44 draws it
//! (evidence/settings-parite-20261121/flutterflow/03-app-settings/03-live-activities, 1600×1000): « Enable Live
//! Activities », the « What you need » banner, one folding card per activity (its template among four drawn
//! previews, Name, Android Channel Name, Description, Accent Color with its picker, Icon), the confirmation before a
//! delete, and the duplicate name warning (also an error of the issues panel, `issues`).
//!
//! The activities are the project's (`project.settings`: « live_activities.enabled » and the list
//! « live_activities.list », JSON); turning the switch off puts the defaults back, as the original's « Live
//! Activity Settings: reset to default ». Their effect on the exported code is in `export` (live_activities_export.rs):
//! the Dart service that starts, updates and ends a card, the iOS widget extension (ActivityKit) and Android's
//! ongoing notification. The accent colour picker is in `picker` (live_activities_picker.rs).
use crate::core::project_setting as setting;
use ecolor::Color32;
use serde::{Deserialize, Serialize};

pub mod export;

/// The name of an added activity, and the one a name emptied goes back to.
pub const DEFAULT_NAME: &str = "Live Activity";

pub const SUBTITLE: &str = "Show a live card for something in progress, such as an order or a match. Covers iOS Live Activities and Android Live Updates.";
pub const NEED_TITLE: &str = "What you need";
pub const NEED_TEXT: &str = "iOS 16.2 or later. Android shows the card as an ongoing notification, which Android 16 can also show as a Live Update. Cards are updated with the Start, Update and End Live Activity actions.";
pub const EMPTY_TITLE: &str = "No live activities yet";
pub const EMPTY_TEXT: &str = "Add one for each kind of card your app shows, then pick its template.";
pub const DUPLICATE_WARNING: &str = "Another live activity has this name. Give each one its own name so actions can tell them apart.";

// Colours sampled on the captures (04-add-live-activity-dialogue, 17-accent-ff0000-entree, 29-hover-corbeille).
pub const BANNER_FILL: Color32 = Color32::from_rgb(0x1B, 0x1D, 0x27);
pub const BANNER_EDGE: Color32 = Color32::from_rgb(0x28, 0x27, 0x40);
pub const LAVENDER: Color32 = Color32::from_rgb(0xAD, 0xA5, 0xFA);
pub const PREVIEW_FILL: Color32 = Color32::from_rgb(0x1A, 0x1A, 0x1C);
pub const PREVIEW_EDGE: Color32 = Color32::from_rgb(0x2C, 0x2C, 0x2F);
pub const TRACK: Color32 = Color32::from_rgb(0x33, 0x33, 0x36);
pub const BADGE: Color32 = Color32::from_rgb(0x23, 0x28, 0x2E);
pub const TIP_FILL: Color32 = Color32::from_rgb(0x22, 0x26, 0x2B);
pub const TIP_EDGE: Color32 = Color32::from_rgb(0x2D, 0x33, 0x3A);
pub const DANGER_BUTTON: Color32 = Color32::from_rgb(0xD0, 0x4A, 0x38);
/// The previews' colour while Accent Color is unset.
pub const DEFAULT_ACCENT: [u8; 4] = [0x53, 0x8F, 0xFA, 0xFF];

// ------------------------------------------------------------------------------------------------ the settings

/// A card's template: the four the original offers, with their description (the card's help while it has none).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Template { #[default] Progress, Countdown, Score, Queue }

impl Template {
    pub const ALL: [Template; 4] = [Template::Progress, Template::Countdown, Template::Score, Template::Queue];
    pub fn name(self) -> &'static str {
        match self { Template::Progress => "Progress", Template::Countdown => "Countdown", Template::Score => "Score", Template::Queue => "Queue" }
    }
    pub fn description(self) -> &'static str {
        match self {
            Template::Progress => "A title, a status line and a progress bar.",
            Template::Countdown => "A title and a countdown to an end time.",
            Template::Score => "Two sides with a score each, and a status line.",
            Template::Queue => "A place in a queue with an estimated wait.",
        }
    }
}

/// One live activity of the list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LiveActivity {
    pub name: String,
    #[serde(default)]
    pub template: Template,
    /// Android's notification channel name; empty: the activity's name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub channel: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// "" unset, `#RRGGBB` (or `#AARRGGBB`), or the name of a theme colour (« Error »).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub accent: String,
    /// The icon's media source (an imported image), "" without one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
}

impl Default for LiveActivity {
    fn default() -> Self {
        LiveActivity { name: DEFAULT_NAME.into(), template: Template::Progress, channel: String::new(), description: String::new(), accent: String::new(), icon: String::new() }
    }
}

impl LiveActivity {
    /// The channel Android shows: the one given, else the name.
    pub fn channel_name(&self) -> &str { if self.channel.trim().is_empty() { &self.name } else { &self.channel } }
    /// The text under the card's title: the description, else the template's.
    pub fn help(&self) -> &str { if self.description.trim().is_empty() { self.template.description() } else { &self.description } }
}

pub fn enabled(p: &crate::core::model::Project) -> bool { setting::live_activities::ENABLED.on(p) }

/// The activities of the project, in the list's order (none while the page is off).
pub fn activities(p: &crate::core::model::Project) -> Vec<LiveActivity> {
    if !enabled(p) { return vec![]; }
    stored(p)
}
pub fn stored(p: &crate::core::model::Project) -> Vec<LiveActivity> {
    setting::live_activities::LIST.parse(p).unwrap_or_default()
}
pub fn store(p: &mut crate::core::model::Project, list: &[LiveActivity]) {
    if list.is_empty() { setting::live_activities::LIST.clear(p); } else { setting::live_activities::LIST.store(p, list); }
}
/// « Live Activity Settings: reset to default »: the switch off and no activity.
pub fn reset(p: &mut crate::core::model::Project) {
    setting::live_activities::LIST.clear(p);
    setting::live_activities::ENABLED.clear(p);
}

/// The names given to more than one activity, with how many have each (in the list's order).
pub fn duplicates(list: &[LiveActivity]) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = vec![];
    for a in list {
        let n = list.iter().filter(|b| b.name == a.name).count();
        if n > 1 && !out.iter().any(|(name, _)| *name == a.name) { out.push((a.name.clone(), n)); }
    }
    out
}

/// The problems this page's settings make (severity 2 error, 1 warning; message): the original's « Live Activities
/// Config » error for each name two activities share.
pub fn issues(p: &crate::core::model::Project) -> Vec<(u8, String)> {
    duplicates(&activities(p)).into_iter()
        .map(|(name, n)| (2, format!("Live Activities Config — {n} live activities are named \"{name}\". Give each one its own name in Settings > Live Activities.")))
        .collect()
}

/// A hex colour as typed: `RGB`, `RRGGBB` or `AARRGGBB`, with or without `#`. Its RGBA.
pub fn parse_hex(s: &str) -> Option<[u8; 4]> {
    let h = s.trim().trim_start_matches('#');
    if !h.chars().all(|c| c.is_ascii_hexdigit()) { return None; }
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    match h.len() {
        3 => {
            let d = |i: usize| u8::from_str_radix(&h[i..i + 1], 16).ok().map(|v| v * 17);
            Some([d(0)?, d(1)?, d(2)?, 255])
        }
        6 => Some([byte(0)?, byte(2)?, byte(4)?, 255]),
        8 => Some([byte(2)?, byte(4)?, byte(6)?, byte(0)?]),
        _ => None,
    }
}
/// `#RRGGBB`, or `#AARRGGBB` when not opaque.
pub fn hex_text(c: [u8; 4]) -> String {
    if c[3] == 255 { format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]) } else { format!("#{:02X}{:02X}{:02X}{:02X}", c[3], c[0], c[1], c[2]) }
}
/// The theme colours as the picker lists them (the original's order: its Semantic Colors after the accents), then
/// the project's own.
pub fn theme_colors(p: &crate::core::model::Project) -> Vec<(String, [u8; 4])> {
    const ORDER: [&str; 16] = ["Primary", "Secondary", "Tertiary", "Alternate", "Primary Text", "Secondary Text", "Primary Background",
        "Secondary Background", "Accent 1", "Accent 2", "Accent 3", "Accent 4", "Success", "Warning", "Error", "Info"];
    let mut out: Vec<(String, [u8; 4])> = vec![];
    for name in ORDER {
        if let Some(c) = p.theme.colors.iter().find(|c| c.name == name) { out.push((c.name.clone(), c.light)); }
    }
    for c in &p.theme.colors {
        if !out.iter().any(|(n, _)| *n == c.name) { out.push((c.name.clone(), c.light)); }
    }
    out
}
/// An activity's accent as RGBA (a theme colour's light value), None when unset or unknown.
pub fn accent_rgba(p: &crate::core::model::Project, accent: &str) -> Option<[u8; 4]> {
    if accent.trim().is_empty() { return None; }
    if accent.starts_with('#') { return parse_hex(accent); }
    p.theme.colors.iter().find(|c| c.name == accent).map(|c| c.light)
}
pub fn color(c: [u8; 4]) -> Color32 { Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]) }

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> crate::core::model::Project { crate::core::model::project_from_template("Blank", "mytesta") }

    #[test]
    fn hex_colours_are_read_and_written() {
        assert_eq!(parse_hex("FF0000"), Some([255, 0, 0, 255]));
        assert_eq!(parse_hex("#4b39ef"), Some([0x4B, 0x39, 0xEF, 255]));
        assert_eq!(parse_hex("#f00"), Some([255, 0, 0, 255]));
        assert_eq!(parse_hex("80FF0000"), Some([255, 0, 0, 0x80]));
        for bad in ["zzz", "", "#12345", "GG0000"] { assert_eq!(parse_hex(bad), None, "{bad}"); }
        assert_eq!(hex_text([255, 89, 99, 255]), "#FF5963");
        assert_eq!(hex_text([255, 0, 0, 0x80]), "#80FF0000");
    }

    #[test]
    fn the_list_is_saved_read_back_and_reset() {
        let mut p = project();
        assert!(activities(&p).is_empty() && !enabled(&p));
        setting::live_activities::ENABLED.set(&mut p, true);
        let list = vec![
            LiveActivity { name: "Order".into(), template: Template::Countdown, channel: "Orders".into(), description: "Food".into(), accent: "#FF0000".into(), icon: "/tmp/i.png".into() },
            LiveActivity { accent: "Error".into(), template: Template::Queue, ..Default::default() },
        ];
        store(&mut p, &list);
        let back = crate::core::model::project_from_json(&crate::core::model::project_to_json(&p)).unwrap();
        assert_eq!(activities(&back), list);
        assert_eq!(accent_rgba(&back, "Error"), Some([0xFF, 0x59, 0x63, 0xFF]));
        assert_eq!(accent_rgba(&back, "#FF0000"), Some([255, 0, 0, 255]));
        assert_eq!(accent_rgba(&back, ""), None);
        assert_eq!(list[1].channel_name(), DEFAULT_NAME);
        assert_eq!(list[1].help(), Template::Queue.description());
        assert_eq!(list[0].help(), "Food");
        reset(&mut p);
        assert!(!setting::live_activities::LIST.is_set(&p) && !setting::live_activities::ENABLED.is_set(&p));
    }

    #[test]
    fn two_activities_of_one_name_are_an_error() {
        let mut p = project();
        setting::live_activities::ENABLED.set(&mut p, true);
        store(&mut p, &[LiveActivity::default(), LiveActivity { name: "Score".into(), ..Default::default() }]);
        assert!(issues(&p).is_empty());
        store(&mut p, &[LiveActivity::default(), LiveActivity::default()]);
        assert_eq!(issues(&p), vec![(2, "Live Activities Config — 2 live activities are named \"Live Activity\". Give each one its own name in Settings > Live Activities.".to_string())]);
        setting::live_activities::ENABLED.set(&mut p, false);
        assert!(issues(&p).is_empty(), "off, the page has no problem");
    }

    #[test]
    fn theme_colours_follow_the_originals_order() {
        let names: Vec<String> = theme_colors(&project()).into_iter().map(|(n, _)| n).collect();
        assert_eq!(&names[12..16], &["Success", "Warning", "Error", "Info"]);
        assert_eq!(names[0], "Primary");
    }
}
