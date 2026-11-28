use crate::core::{model::*, project_setting as setting};
use ecolor::Color32;
use serde::{Deserialize, Serialize};

pub const DEFAULT_MIN_SPLASH_DURATION: &str = "1000";

pub fn number(p: &Project, key: &crate::core::project_setting::Key, default: f32, min: f32, max: f32) -> f32 {
    key.or(p, "")
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite())
        .unwrap_or(default)
        .clamp(min, max)
}

pub fn color(p: &Project, key: &crate::core::project_setting::Key, default: &str) -> Color32 {
    let value = key.or(p, default);
    if let Some(c) = p.theme.colors.iter().find(|c| c.name == value.trim()) {
        return Color32::from_rgba_unmultiplied(c.light[0], c.light[1], c.light[2], c.light[3]);
    }
    hex_color(&value, Color32::from_rgb(0x4B, 0x39, 0xEF))
}

pub fn hex_color(value: &str, fallback: Color32) -> Color32 {
    let hex = value.trim_start_matches('#');
    let Ok(n) = u32::from_str_radix(hex, 16) else {
        return fallback;
    };
    Color32::from_rgba_unmultiplied(
        (n >> 16) as u8,
        (n >> 8) as u8,
        n as u8,
        if hex.len() == 8 { (n >> 24) as u8 } else { 255 },
    )
}

pub fn nav_pages(p: &Project) -> Vec<&Page> {
    let order: Vec<u64> = setting::navbar::ORDER.load(p);
    let mut pages: Vec<_> = p.pages.iter().filter(|pg| pg.nav_item.is_some()).collect();
    pages.sort_by_key(|pg| {
        order
            .iter()
            .position(|id| *id == pg.id)
            .unwrap_or(order.len())
    });
    pages
}

pub fn nav_bar_height(p: &Project) -> f32 {
    if matches!(setting::navbar::STYLE.str(p), "Flutter Default Nav Bar" | "Custom Nav Bar Component") {
        let icon = number(p, &setting::navbar::ICON_SIZE, 24.0, 10.0, 48.0);
        let font = number(p, &setting::navbar::LABEL_SIZE, 12.0, 8.0, 24.0);
        return (icon + font + font * 1.17).max(56.0);
    }
    number(p, &setting::navbar::HEIGHT, 60.0, 48.0, 120.0)
}

pub fn apply_app_bar_default(p: &Project, page: &mut Page) {
    if !p.settings.keys().any(|key| key.starts_with(setting::appbar::PREFIX)) {
        return;
    }
    let Some(bar) = page.app_bar.as_mut() else {
        return;
    };
    bar.fill = ColorRef::Custom(color(p, &setting::appbar::BACKGROUND, "#4B39EF").to_srgba_unmultiplied());
    bar.text_color =
        ColorRef::Custom(color(p, &setting::appbar::TITLE_COLOR, "#FFFFFF").to_srgba_unmultiplied());
    bar.center_title = setting::appbar::CENTER_TITLE.on(p);
    bar.back_button = setting::appbar::BACK.str(p) != "Hidden";
    bar.elevation = number(p, &setting::appbar::ELEVATION, 2.0, 0.0, 24.0);
    if let Some(kind) = setting::appbar::TYPE.raw(p) {
        let types = crate::setting::general::nav_bar_settings::APP_BAR_TYPES;
        bar.back_button = *kind != types[0];
        bar.center_title = *kind == types[2];
        bar.template = match types.iter().position(|t| t == kind) { Some(0) => "LARGE_HEADER", Some(1) => "LARGE_HEADER_BACK_BUTTON", Some(2) => "BACK_BUTTON_CENTER_TITLE", _ => "BACK_BUTTON_LEFT_TITLE" }.into();
        if *kind == types[1] { bar.toolbar_height = Some(bar.toolbar_height.unwrap_or(100.0)); }
    }
    if let Some(h) = setting::appbar::HEIGHT.parse::<f32>(p).filter(|v| v.is_finite() && *v > 0.0) {
        if setting::appbar::HEIGHT_UNIT.str(p) != "%" { bar.toolbar_height = Some(h); }
    }
    if setting::appbar::SHOW.str(p) == "false" { page.app_bar = None; }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Tour {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub page: u64,
    pub steps: Vec<TourStep>,
    pub skip: bool,
    pub dismiss: bool,
    pub next_label: String,
    pub skip_label: String,
    pub finish_label: String,
    pub overlay: String,
    pub opacity: u8,
}

impl Default for Tour {
    fn default() -> Self {
        Self {
            id: new_id(),
            name: "New Walkthrough".into(),
            description: String::new(),
            page: 0,
            steps: vec![],
            skip: true,
            dismiss: false,
            next_label: "Next".into(),
            skip_label: "Skip".into(),
            finish_label: "Finish".into(),
            overlay: "#000000".into(),
            opacity: 70,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TourStep {
    pub id: u64,
    pub target: u64,
    pub content: u64,
    pub overlay: String,
    pub skip_alignment: String,
    pub title: String,
    pub description: String,
    pub placement: String,
    pub shape: String,
    pub padding: f32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub disabled: bool,
}

impl Default for TourStep {
    fn default() -> Self {
        Self {
            id: new_id(),
            target: 0,
            content: 0,
            overlay: "#000000".into(),
            skip_alignment: "Bottom Right".into(),
            title: String::new(),
            description: String::new(),
            placement: String::new(),
            shape: "Circle".into(),
            padding: 8.0,
            disabled: false,
        }
    }
}

pub fn tour_name_error(name: &str) -> Option<&'static str> {
    if name.is_empty() {
        return Some("Walkthrough name cannot be empty.");
    }
    if name.encode_utf16().count() < 4 {
        return Some("Walkthrough name must be at least 4 characters long.");
    }
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return Some("Walkthrough name has to start with a letter.");
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == ' ') {
        return Some("Name can only have letters, numbers or hyphens.");
    }
    None
}

pub fn tour_errors(p: &Project, tour: &Tour) -> Vec<String> {
    let mut errors = Vec::new();
    if let Some(error) = tour_name_error(&tour.name) {
        errors.push(error.into());
    }
    if tours(p).iter().any(|other| other.id != tour.id && other.page == tour.page) {
        errors.push(format!(
            "Only one walkthrough can be defined per page. \"{}\" is using the same page.",
            tour.name
        ));
    }
    let Some(page) = p.page(tour.page) else {
        errors.push(format!("Project walkthrough page doesn't exist in \"{}\"", tour.name));
        return errors;
    };
    for (index, step) in tour.steps.iter().enumerate() {
        if step.disabled { continue; }
        let reason = if step.target == page.root.id {
            Some("focus widget cannot be the entire page.")
        } else if page.root.find(step.target).is_none() && !(page.app_bar.is_some() && step.target == crate::setting::general::walkthroughs::app_bar_title_id(page)) {
            Some("has invalid widget selected.")
        } else if !p.components.iter().any(|component| component.id == step.content) {
            Some("has no component selected.")
        } else if !matches!(step.placement.as_str(), "Top" | "Bottom" | "Left" | "Right") {
            Some("has no content alignment selected.")
        } else {
            None
        };
        if let Some(reason) = reason {
            errors.push(format!("Project walkthrough step {} {reason}", index + 1));
        }
    }
    errors
}

pub fn tours(p: &Project) -> Vec<Tour> {
    if let Some(saved) = setting::walk::TOURS.raw(p) {
        let mut tours: Vec<Tour> = serde_json::from_str(saved).unwrap_or_default();
        let raw: serde_json::Value = serde_json::from_str(saved).unwrap_or_default();
        for (index, tour) in tours.iter_mut().enumerate() {
            for (step_index, step) in tour.steps.iter_mut().enumerate() {
                if raw[index]["steps"][step_index].get("overlay").is_none() {
                    step.overlay = tour.overlay.clone();
                }
            }
        }
        return tours;
    }
    setting::walk::LIST.rows(p)
        .into_iter()
        .enumerate()
        .map(|(i, row)| {
            let page = row
                .get(1)
                .and_then(|name| {
                    p.pages
                        .iter()
                        .find(|pg| pg.name == *name || pg.id.to_string() == *name)
                })
                .map(|pg| pg.id)
                .unwrap_or(p.initial_page);
            let count = row
                .get(2)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0)
                .min(100);
            Tour {
                id: i as u64 + 1,
                name: row.first().cloned().unwrap_or_else(|| "Walkthrough".into()),
                page,
                steps: (0..count)
                    .map(|j| TourStep {
                        id: j as u64 + 1,
                        ..Default::default()
                    })
                    .collect(),
                skip: setting::walk::SKIP.on(p),
                ..Default::default()
            }
        })
        .collect()
}
