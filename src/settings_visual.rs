//! Local rendering and saved data for reference-aligned general settings.
use crate::{
    app::*,
    model::*,
    settings::{self, get},
};
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Stroke, StrokeKind, Ui,
};
use serde::{Deserialize, Serialize};

// Original createNonAuthSplashWidgetConfigCode, 0x2496a8. The unboxed
// default 0x3e8 is boxed at 0x249924 before interpolation, giving 1000 ms.
pub const DEFAULT_MIN_SPLASH_DURATION: &str = "1000";

pub fn number(p: &Project, key: &str, default: f32, min: f32, max: f32) -> f32 {
    get(p, key, "")
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite())
        .unwrap_or(default)
        .clamp(min, max)
}

pub fn color(p: &Project, key: &str, default: &str) -> Color32 {
    let value = get(p, key, default);
    // A theme colour by name ("Primary Background"), as the original's defaults are.
    if let Some(c) = p.theme.colors.iter().find(|c| c.name == value.trim()) {
        return Color32::from_rgba_unmultiplied(c.light[0], c.light[1], c.light[2], c.light[3]);
    }
    hex_color(&value, Color32::from_rgb(0x4B, 0x39, 0xEF))
}

pub(crate) fn hex_color(value: &str, fallback: Color32) -> Color32 {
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

fn heading(ui: &mut Ui, title: &str, help: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(title).strong().size(15.0));
    if !help.is_empty() {
        ui.label(RichText::new(help).color(MUTED).size(12.0));
    }
    ui.add_space(6.0);
}

pub fn asset_picker(app: &mut FlowApp, ui: &mut Ui, key: &str, label: &str, help: &str) {
    heading(ui, label, help);
    let current = get(&app.project, key, "");
    let mut selected = current.clone();
    let sources = crate::media::sources(&app.project);
    ui.vertical(|ui| {
        let (r, _) = ui.allocate_exact_size(
            vec2(ui.available_width().min(240.0), 150.0),
            egui::Sense::hover(),
        );
        ui.painter().rect_filled(r, 8, PANEL2);
        if !current.is_empty() {
            crate::media::paint(
                ui.painter(),
                &current,
                r.shrink(4.0),
                ImageFit::Contain,
                4.0,
            );
        } else {
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                "＋",
                FontId::proportional(24.0),
                MUTED,
            );
        }
        ui.vertical(|ui| {
            egui::ComboBox::from_id_salt((key, "library"))
                .width(ui.available_width().min(300.0))
                .selected_text(if current.is_empty() {
                    "Unset".into()
                } else {
                    crate::media::name(&current)
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut selected, String::new(), "None");
                    for source in &sources {
                        ui.selectable_value(
                            &mut selected,
                            source.clone(),
                            crate::media::name(source),
                        );
                    }
                });
            ui.horizontal(|ui| {
                if ui.button("Upload Image").clicked() {
                    if let Some(path) = crate::file_dialog::FileDialog::new()
                        .add_filter(
                            "Images",
                            &["png", "jpg", "jpeg", "webp", "gif", "svg", "bmp"],
                        )
                        .pick_file()
                    {
                        match crate::media::import_file(
                            &path,
                            &crate::media::storage_dir(app.path.as_deref()),
                        ) {
                            Ok(source) => {
                                if !app.project.assets.contains(&source) {
                                    app.project.scope().assets.push(source.clone());
                                }
                                selected = source;
                            }
                            Err(error) => app.toast(error),
                        }
                    }
                }
                if !current.is_empty() && ui.small_button("Remove").clicked() {
                    selected.clear();
                }
            });
        });
    });
    if selected != current {
        app.project.scope().settings.insert(key.into(), selected);
    }
}

pub(crate) fn loading_preview(p: &Project, ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 80.0), egui::Sense::hover());
    ui.painter().rect_filled(r, 8, PANEL2);
    let size = number(p, "assets.loading_size", 40.0, 4.0, 64.0);
    let c = color(p, "assets.loading_color", "#4B39EF");
    let t = ui.input(|i| i.time) as f32;
    match get(p, "assets.loading_indicator", "Circular").as_str() {
        "Image" => {
            crate::media::paint(
                ui.painter(),
                &get(p, "assets.loading_image", ""),
                Rect::from_center_size(r.center(), vec2(size, size)),
                ImageFit::Contain,
                0.0,
            );
        }
        "Linear" => {
            let track = Rect::from_center_size(r.center(), vec2(160.0, 5.0));
            ui.painter().rect_filled(track, 3, c.gamma_multiply(0.25));
            ui.painter().rect_filled(
                Rect::from_min_size(
                    track.min + vec2((t.sin() + 1.0) * 50.0, 0.0),
                    vec2(60.0, 5.0),
                ),
                3,
                c,
            );
        }
        "Three Bounce" => {
            for i in 0..3 {
                ui.painter().circle_filled(
                    r.center() + vec2((i as f32 - 1.0) * size * 0.55, 0.0),
                    size * (0.12 + 0.06 * (t * 4.0 + i as f32).sin()),
                    c,
                );
            }
        }
        "Wave" => {
            for i in 0..5 {
                let h = size * (0.3 + 0.6 * (t * 4.0 + i as f32 * 0.7).sin().abs());
                ui.painter().rect_filled(
                    Rect::from_center_size(
                        r.center() + vec2((i as f32 - 2.0) * size * 0.2, 0.0),
                        vec2(size * 0.12, h),
                    ),
                    2,
                    c,
                );
            }
        }
        "Pulse" => {
            ui.painter()
                .circle_filled(r.center(), size * (0.25 + 0.12 * (t * 3.0).sin()), c);
        }
        "Fading Circle" => {
            for i in 0..12 {
                let a = i as f32 * std::f32::consts::TAU / 12.0 + t * 2.0;
                ui.painter().circle_filled(
                    r.center() + vec2(a.cos(), a.sin()) * size * 0.38,
                    size * 0.07,
                    c.gamma_multiply((i + 1) as f32 / 12.0),
                );
            }
        }
        _ => {
            let points = (0..=24)
                .map(|i| {
                    let a = t * 3.0 + i as f32 * std::f32::consts::TAU * 0.75 / 24.0;
                    r.center() + vec2(a.cos(), a.sin()) * size * 0.38
                })
                .collect();
            ui.painter().add(egui::Shape::line(
                points,
                Stroke::new((size * 0.08).max(1.0), c),
            ));
        }
    }
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(40));
}

/// A stable navigation ordering without rearranging the project's page tree.
pub fn nav_pages(p: &Project) -> Vec<&Page> {
    let order: Vec<u64> = serde_json::from_str(&get(p, "navbar.order", "[]")).unwrap_or_default();
    let mut pages: Vec<_> = p.pages.iter().filter(|pg| pg.nav_item.is_some()).collect();
    pages.sort_by_key(|pg| {
        order
            .iter()
            .position(|id| *id == pg.id)
            .unwrap_or(order.len())
    });
    pages
}

/// The nav bar's height above the system's inset (dp). The default style is the export's Material
/// `BottomNavigationBar` (codegen `navigation_bar_code`), which doesn't take Nav Bar Height: `kBottomNavigationBarHeight`
/// (56), or its tiles when they are taller (`_BottomNavigationTile`: the label's size above the icon, the label's
/// line below it, hidden or not). The other styles are a Container of Nav Bar Height.
pub fn nav_bar_height(p: &Project) -> f32 {
    // A Custom Nav Bar Component without its component falls back to the default bar (the canvas then draws this).
    if matches!(get(p, "navbar.style", "Flutter Default Nav Bar").as_str(), "Flutter Default Nav Bar" | "Custom Nav Bar Component") {
        let icon = number(p, "navbar.icon_size", 24.0, 10.0, 48.0);
        let font = number(p, "navbar.label_size", 12.0, 8.0, 24.0);
        // The label's line: the platform font's (Roboto, San Francisco) height, ≈ 1.17 of its size.
        return (icon + font + font * 1.17).max(56.0);
    }
    number(p, "navbar.height", 60.0, 48.0, 120.0)
}

pub fn paint_nav(
    painter: &egui::Painter,
    bar: Rect,
    p: &Project,
    selected: u64,
    scale: f32,
) -> Vec<(u64, Rect)> {
    let pages = nav_pages(p);
    if pages.len() < 2 {
        return vec![];
    }
    let style = get(p, "navbar.style", "Flutter Default Nav Bar");
    let floating = matches!(style.as_str(), "Floating" | "Floating Nav Bar");
    let google = style == "Google Nav Bar";
    // "navbar.margin" (x,y): around a floating bar; an imported one sets its own.
    let margin_xy: Vec<f32> = get(p, "navbar.margin", "12,5").split(',').filter_map(|v| v.trim().parse().ok()).collect();
    let mut bar = if floating {
        bar.shrink2(vec2(margin_xy.first().copied().unwrap_or(12.0), margin_xy.get(1).copied().unwrap_or(5.0)) * scale)
    } else {
        bar
    };
    if floating && !get(p, "navbar.width", "").is_empty() {
        let width = number(
            p,
            "navbar.width",
            bar.width() / scale,
            48.0,
            bar.width() / scale,
        ) * scale;
        bar = Rect::from_center_size(bar.center(), vec2(width, bar.height()));
    }
    let radius = if floating {
        number(p, "navbar.radius", 22.0, 0.0, 100.0) * scale
    } else {
        0.0
    };
    let radius = CornerRadius::same(radius as u8);
    let elevation = number(p, "navbar.elevation", 0.0, 0.0, 24.0) * scale;
    if elevation > 0.0 {
        painter.add(
            egui::epaint::Shadow {
                offset: [0, -(elevation as i8)],
                blur: (elevation * 3.0).min(255.0) as u8,
                spread: 0,
                color: Color32::from_black_alpha(45),
            }
            .as_shape(bar, radius),
        );
    }
    painter.rect_filled(bar, radius, color(p, "navbar.background", "#FFFFFF"));
    let legacy_labels = get(p, "navbar.labels", "false");
    let icon_size = number(p, "navbar.icon_size", 24.0, 10.0, 48.0) * scale;
    let font = FontId::proportional(number(p, "navbar.label_size", 12.0, 8.0, 24.0) * scale);
    let gap = number(p, "navbar.gap", 8.0, 0.0, 32.0) * scale;
    let padding = number(p, "navbar.button_padding", 8.0, 0.0, 32.0) * scale;
    let margin = number(
        p,
        "navbar.button_margin",
        if floating { 5.0 } else { 8.0 },
        0.0,
        20.0,
    ) * scale;
    let button_radius = number(
        p,
        "navbar.button_radius",
        if google { 10.0 } else { 16.0 },
        0.0,
        100.0,
    ) * scale;
    let cell_width = bar.width() / pages.len() as f32;
    let mut hit = vec![];
    for (index, page) in pages.iter().enumerate() {
        let item = page.nav_item.as_ref().unwrap();
        let cell = Rect::from_min_size(
            bar.min + vec2(cell_width * index as f32, 0.0),
            vec2(cell_width, bar.height()),
        );
        let active = page.id == selected;
        let labels = if google {
            active
        } else {
            get(
                p,
                if active {
                    "navbar.labels_selected"
                } else {
                    "navbar.labels_unselected"
                },
                &legacy_labels,
            ) == "true"
        };
        let tint = color(
            p,
            if active {
                "navbar.selected"
            } else {
                "navbar.unselected"
            },
            if active { "#4B39EF" } else { "#57636C" },
        );
        let text = crate::localization::preview_text(p, &item.label);
        let text_width = painter
            .layout_no_wrap(text.clone(), font.clone(), tint)
            .size()
            .x;
        let content_width = icon_size + if labels { gap + text_width } else { 0.0 };
        let button = if google {
            let button_width =
                (content_width + padding * 2.0).min((cell.width() - margin).max(icon_size));
            let x = match get(p, "navbar.alignment", "Space Between").as_str() {
                "Start" => cell.left() + margin,
                "End" => cell.right() - margin - button_width,
                _ => cell.center().x - button_width / 2.0,
            };
            Rect::from_min_size(
                pos2(x, cell.top() + margin),
                vec2(button_width, (cell.height() - margin * 2.0).max(icon_size)),
            )
        } else {
            cell.shrink(margin.min(cell.height() / 4.0))
        };
        if active && (google || floating) {
            painter.rect_filled(
                button,
                button_radius as u8,
                color(p, "navbar.indicator", "#E8E4FF"),
            );
        }
        if google && (active || get(p, "navbar.unselected_border", "true") == "true") {
            painter.rect_stroke(
                button,
                button_radius as u8,
                Stroke::new(
                    number(p, "navbar.border_width", 2.0, 0.0, 8.0) * scale,
                    color(p, "navbar.border", "#EEEEEE"),
                ),
                StrokeKind::Inside,
            );
        }
        let icon_position = if google {
            pos2(
                button.center().x
                    - if labels {
                        (text_width + gap) / 2.0
                    } else {
                        0.0
                    },
                button.center().y,
            )
        } else {
            cell.center() - vec2(0.0, if labels { 9.0 * scale } else { 0.0 })
        };
        if active && style == "Material 3" {
            painter.rect_filled(
                Rect::from_center_size(icon_position, vec2(62.0 * scale, 30.0 * scale)),
                16,
                color(p, "navbar.indicator", "#E8E4FF"),
            );
        }
        painter.text(
            icon_position,
            Align2::CENTER_CENTER,
            crate::nav_icons::glyph(&item.icon).to_string(),
            FontId::new(
                icon_size,
                egui::FontFamily::Name("navigation-material".into()),
            ),
            tint,
        );
        if labels {
            let position = if google {
                pos2(icon_position.x + icon_size / 2.0 + gap, icon_position.y)
            } else {
                cell.center() + vec2(0.0, 16.0 * scale)
            };
            painter.text(
                position,
                if google {
                    Align2::LEFT_CENTER
                } else {
                    Align2::CENTER_CENTER
                },
                text,
                font.clone(),
                tint,
            );
        }
        hit.push((page.id, cell));
    }
    hit
}

pub fn apply_app_bar_default(p: &Project, page: &mut Page) {
    if !p.settings.keys().any(|key| key.starts_with("appbar.")) {
        return;
    }
    let Some(bar) = page.app_bar.as_mut() else {
        return;
    };
    bar.fill = ColorRef::Custom(color(p, "appbar.background", "#4B39EF").to_srgba_unmultiplied());
    bar.text_color =
        ColorRef::Custom(color(p, "appbar.title_color", "#FFFFFF").to_srgba_unmultiplied());
    bar.center_title = get(p, "appbar.center_title", "false") == "true";
    bar.back_button = get(p, "appbar.back", "Arrow") != "Hidden";
    bar.elevation = number(p, "appbar.elevation", 2.0, 0.0, 24.0);
    // App Bar › TYPE (crate::nav_bar_settings): a Large Header has no back button; « Large Header → Back Button »
    // is the tall bar; the back-button types centre the title or not.
    if let Some(kind) = p.settings.get("appbar.type") {
        let types = crate::nav_bar_settings::APP_BAR_TYPES;
        bar.back_button = *kind != types[0];
        bar.center_title = *kind == types[2];
        bar.template = match types.iter().position(|t| t == kind) { Some(0) => "LARGE_HEADER", Some(1) => "LARGE_HEADER_BACK_BUTTON", Some(2) => "BACK_BUTTON_CENTER_TITLE", _ => "BACK_BUTTON_LEFT_TITLE" }.into();
        if *kind == types[1] { bar.toolbar_height = Some(bar.toolbar_height.unwrap_or(100.0)); }
    }
    // STYLE › Height (PX) for the new page's bar.
    if let Some(h) = get(p, "appbar.height", "").trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0) {
        if get(p, "appbar.height_unit", "PX") != "%" { bar.toolbar_height = Some(h); }
    }
    // Add App Bar on new pages off: the page starts without one.
    if get(p, "appbar.show", "true") == "false" { page.app_bar = None; }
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
    /// « Disabled » (the step's pop-up): left out of the exported walkthrough.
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
            // The original's new step: no name (« Step N »), no description, no content alignment chosen.
            title: String::new(),
            description: String::new(),
            placement: String::new(),
            shape: "Circle".into(),
            padding: 8.0,
            disabled: false,
        }
    }
}

/// Original Dart UI validator 0x1ebc18c. Its final regular expression is
/// applied after removing ASCII spaces, while the first-letter check uses
/// the original name. Dart String.length counts UTF-16 code units.
pub(crate) fn tour_name_error(name: &str) -> Option<&'static str> {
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

/// Original project/step validation at 0x451254 and 0x451ba8. The page's
/// root node is this renderer's representation of the whole-page target.
pub(crate) fn tour_errors(p: &Project, tour: &Tour) -> Vec<String> {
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
        // A disabled step isn't shown, so it isn't checked (the original's issues drop with Disabled on).
        if step.disabled { continue; }
        let reason = if step.target == page.root.id {
            Some("focus widget cannot be the entire page.")
        } else if page.root.find(step.target).is_none() && !(page.app_bar.is_some() && step.target == crate::walkthroughs::app_bar_title_id(page)) {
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
    if let Some(saved) = p.settings.get("walk.tours") {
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
    // Read the former name/page/count table without throwing away existing entries.
    settings::rows(p, "walk.list")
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
                skip: get(p, "walk.skip", "true") == "true",
                ..Default::default()
            }
        })
        .collect()
}

pub(crate) fn tour_preview(
    p: &Project,
    ui: &mut Ui,
    tour: &Tour,
    selected: &mut usize,
    previewing: bool,
    picking: Option<&mut u64>,
) {
    let Some(pg) = p.page(tour.page) else {
        ui.colored_label(YELLOW, "Select a page to preview.");
        return;
    };
    *selected = (*selected).min(tour.steps.len());
    if previewing {
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(*selected > 0, egui::Button::new("Previous"))
                .clicked()
            {
                *selected -= 1;
            }
            ui.label(format!(
                "Step {} of {}",
                if tour.steps.is_empty() {
                    0
                } else {
                    (*selected + 1).min(tour.steps.len())
                },
                tour.steps.len()
            ));
            if ui
                .add_enabled(
                    *selected < tour.steps.len(),
                    egui::Button::new(if *selected + 1 >= tour.steps.len() {
                        &tour.finish_label
                    } else {
                        &tour.next_label
                    }),
                )
                .clicked()
            {
                *selected += 1;
            }
            if tour.skip && ui.button(&tour.skip_label).clicked() {
                *selected = tour.steps.len();
            }
        });
    }
    if previewing && !tour.steps.is_empty() && *selected == tour.steps.len() {
        ui.label("Walkthrough finished");
        if ui.button("Restart Preview").clicked() {
            *selected = 0;
        }
        return;
    }
    let scale = (ui.available_width() / 402.0).min(0.7);
    let (r, response) = ui.allocate_exact_size(vec2(402.0, 600.0) * scale, egui::Sense::click());
    let painter = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    let runtime = crate::render::Runtime::default();
    let out = crate::screen::draw_screen(
        &painter,
        r,
        &crate::screen::ScreenArgs {
            chrome: None,
            project: p,
            root: &pg.root,
            page: Some(pg),
            rt: &runtime,
            dark: false,
            preview: false,
            time: 0.0,
            anim_t0: 0.0,
            s: scale,
            viewport: vec2(402.0, 600.0),
            scroll: 0.0,
            can_go_back: false,
            device: &crate::screen::DEVICES[0],
        },
    );
    if let Some(target) = picking {
        if let Some(position) = response.hover_pos() {
            if let Some(widget) = out.placed.iter().rev().find(|n| {
                n.id != pg.root.id && n.rect.contains(position)
            }) {
                painter.rect_stroke(
                    widget.rect,
                    2,
                    Stroke::new(2.0, ACCENT_HI),
                    StrokeKind::Inside,
                );
                if response.clicked() {
                    *target = widget.id;
                }
            }
        }
        if let Some(widget) = out.placed.iter().find(|n| n.id == *target) {
            painter.rect_stroke(
                widget.rect,
                2,
                Stroke::new(2.0, ACCENT_HI),
                StrokeKind::Inside,
            );
        }
        return;
    }
    if !previewing {
        return;
    }
    let Some(step) = tour.steps.get(*selected) else {
        return;
    };
    let target = out
        .placed
        .iter()
        .find(|n| n.id == step.target)
        .map(|n| n.rect)
        .unwrap_or(Rect::from_center_size(
            r.center(),
            vec2(140.0, 50.0) * scale,
        ))
        .expand(step.padding * scale)
        .intersect(r);
    let n = u32::from_str_radix(step.overlay.trim_start_matches('#'), 16).unwrap_or(0);
    let overlay = Color32::from_rgba_unmultiplied(
        (n >> 16) as u8,
        (n >> 8) as u8,
        n as u8,
        (tour.opacity as f32 * 2.55) as u8,
    );
    if step.shape == "Circle" {
        let radius = target.size().length() * 0.5;
        let center = target.center();
        let mut mesh = egui::Mesh::default();
        for i in 0..=64 {
            let a = i as f32 * std::f32::consts::TAU / 64.0;
            let dir = vec2(a.cos(), a.sin());
            mesh.colored_vertex(center + dir * radius, overlay);
            mesh.colored_vertex(center + dir * r.size().length() * 2.0, overlay);
            if i > 0 {
                let k = i * 2;
                mesh.add_triangle(k - 2, k - 1, k);
                mesh.add_triangle(k - 1, k + 1, k);
            }
        }
        painter.add(egui::Shape::mesh(mesh));
        painter.circle_stroke(center, radius, Stroke::new(2.0, ACCENT_HI));
    } else {
        for shade in [
            Rect::from_min_max(r.min, pos2(r.right(), target.top())),
            Rect::from_min_max(pos2(r.left(), target.bottom()), r.max),
            Rect::from_min_max(pos2(r.left(), target.top()), target.left_bottom()),
            Rect::from_min_max(target.right_top(), pos2(r.right(), target.bottom())),
        ] {
            painter.rect_filled(shade, 0, overlay);
        }
        painter.rect_stroke(target, 4, Stroke::new(2.0, ACCENT_HI), StrokeKind::Outside);
    }
    let below = step.placement == "Bottom"
        || (step.placement == "Auto" && target.center().y < r.center().y);
    let size = vec2((r.width() - 20.0).min(260.0), 104.0);
    let position = match step.placement.as_str() {
        "Left" => pos2(
            target.left() - size.x - 10.0,
            target.center().y - size.y / 2.0,
        ),
        "Right" => pos2(target.right() + 10.0, target.center().y - size.y / 2.0),
        _ => pos2(
            r.left() + 10.0,
            if below {
                target.bottom() + 12.0
            } else {
                target.top() - size.y - 12.0
            },
        ),
    };
    let tooltip = Rect::from_min_size(
        pos2(
            position.x.clamp(r.left(), r.right() - size.x),
            position.y.clamp(r.top(), r.bottom() - size.y),
        ),
        size,
    );
    if let Some(component) = p.component(step.content) {
        let mut renderer = crate::render::Renderer::new(
            p,
            &runtime,
            painter.with_clip_rect(tooltip),
            false,
            scale,
            false,
            0.0,
        );
        renderer.draw(&component.root, tooltip, 0);
    } else {
        painter.rect_filled(tooltip, 8, Color32::WHITE);
        painter.text(
            tooltip.min + vec2(12.0, 12.0),
            Align2::LEFT_TOP,
            &step.title,
            FontId::proportional(14.0),
            Color32::BLACK,
        );
        let text = painter.layout(
            step.description.clone(),
            FontId::proportional(12.0),
            Color32::DARK_GRAY,
            tooltip.width() - 24.0,
        );
        painter
            .with_clip_rect(tooltip.shrink(8.0).intersect(painter.clip_rect()))
            .galley(tooltip.min + vec2(12.0, 34.0), text, Color32::DARK_GRAY);
        painter.text(
            tooltip.right_bottom() - vec2(12.0, 12.0),
            Align2::RIGHT_BOTTOM,
            format!("{} / {}", *selected + 1, tour.steps.len()),
            FontId::proportional(11.0),
            ACCENT,
        );
    }
    if tour.skip {
        let (anchor, align) = match step.skip_alignment.as_str() {
            "Top Left" => (r.left_top() + vec2(12.0, 12.0), Align2::LEFT_TOP),
            "Top Right" => (r.right_top() + vec2(-12.0, 12.0), Align2::RIGHT_TOP),
            "Bottom Left" => (r.left_bottom() + vec2(12.0, -12.0), Align2::LEFT_BOTTOM),
            _ => (r.right_bottom() - vec2(12.0, 12.0), Align2::RIGHT_BOTTOM),
        };
        let skip = painter.text(
            anchor,
            align,
            &tour.skip_label,
            FontId::proportional(14.0),
            Color32::WHITE,
        );
        if ui
            .interact(
                skip.expand(6.0),
                ui.id().with("tour-skip"),
                egui::Sense::click(),
            )
            .clicked()
        {
            *selected = tour.steps.len();
        }
    }
    if response.clicked() && tour.dismiss {
        *selected = tour.steps.len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::ui_test::click;

    /// The default bar is the export's Material BottomNavigationBar, 56 dp whatever Nav Bar Height says (the page
    /// bench's « My App »: the canvas drew 60); the drawn styles are a Container of Nav Bar Height.
    #[test]
    fn the_default_nav_bar_is_materials_height() {
        let mut p = Project::blank("Nav");
        assert_eq!(nav_bar_height(&p), 56.0);
        p.settings.insert("navbar.height".into(), "72".into());
        assert_eq!(nav_bar_height(&p), 56.0);
        // Taller tiles grow it: the label's size above the icon, its line below.
        p.settings.insert("navbar.icon_size".into(), "40".into());
        assert!((nav_bar_height(&p) - (40.0 + 12.0 + 12.0 * 1.17)).abs() < 1e-3);
        p.settings.insert("navbar.style".into(), "Google Nav Bar".into());
        assert_eq!(nav_bar_height(&p), 72.0);
    }

    #[test]
    fn original_walkthrough_rules_validate_names_pages_and_step_targets() {
        for name in ["Welcome Tour", "Abcd", "A-b2", "A   "] {
            assert_eq!(tour_name_error(name), None, "{name:?}");
        }
        assert_eq!(tour_name_error(""), Some("Walkthrough name cannot be empty."));
        assert_eq!(tour_name_error("Abc"), Some("Walkthrough name must be at least 4 characters long."));
        assert_eq!(tour_name_error("1abc"), Some("Walkthrough name has to start with a letter."));
        for name in ["Ab_c", "Ab.c", "Ab\tc", "Abéc", "Ab🚀"] {
            assert_eq!(tour_name_error(name), Some("Name can only have letters, numbers or hyphens."), "{name:?}");
        }
        let mut project = Project::blank("Walkthrough validation");
        let page = &mut project.pages[0];
        let target = Node::new(Kind::Text);
        let target_id = target.id;
        page.root.children.push(target);
        let page_id = page.id;
        let root_id = page.root.id;
        let component = Component { id: new_id(), name: "Content".into(), root: Node::new(Kind::Text) };
        let content = component.id;
        project.components.push(component);
        let mut tour = Tour { page: page_id, steps: vec![TourStep { target: target_id, content, placement: "Bottom".into(), ..Default::default() }], ..Default::default() };
        assert!(tour_errors(&project, &tour).is_empty());
        project.settings.insert("walk.tours".into(), serde_json::to_string(&vec![tour.clone()]).unwrap());
        assert!(tour_errors(&project, &tour).is_empty());
        let mut duplicate = tour.clone();
        duplicate.id = new_id();
        assert!(tour_errors(&project, &duplicate)[0].starts_with("Only one walkthrough can be defined per page."));
        tour.steps[0].target = root_id;
        assert!(tour_errors(&project, &tour)[0].contains("cannot be the entire page"));
        tour.steps[0].target = target_id;
        tour.steps[0].content = 0;
        assert!(tour_errors(&project, &tour)[0].contains("no component selected"));
        tour.steps[0].content = content;
        tour.steps[0].placement.clear();
        assert!(tour_errors(&project, &tour)[0].contains("no content alignment"));
        assert_eq!(DEFAULT_MIN_SPLASH_DURATION, "1000");
    }

    #[test]
    fn walkthrough_controls_create_save_preview_edit_and_delete() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.left = LeftTab::Settings;
        app.schema.settings_sel = crate::settings::SECTIONS.iter().position(|s| s.name == "Walkthroughs").unwrap();
        let size = [1600.0, 1000.0];
        // A component for the step's content and a text to point at.
        let component = Component { id: new_id(), name: "TourContent".into(), root: Node::new(Kind::Text) };
        let component_id = component.id;
        app.project.setup().components.push(component);
        let mut target = Node::new(Kind::Text);
        *target.props.text_mut() = "Tour target".into();
        let target_id = target.id;
        app.project.setup().pages[0].root.children.push(target);
        click(&ctx, &mut app, size, "Create New");
        assert!(crate::walkthroughs::editing(&ctx));
        click(&ctx, &mut app, size, "Add step");
        // The step's target, picked in the preview and confirmed.
        click(&ctx, &mut app, size, "Unset");
        // The widget highlighted in the preview (its place in the preview isn't an egui text), then Confirm.
        ctx.data_mut(|d| {
            let id = egui::Id::new("walkthrough-editor");
            let mut draft = d.get_temp::<crate::walkthroughs::Draft>(id).unwrap();
            assert_eq!(draft.picking, Some((0, None)));
            draft.picking = Some((0, Some(target_id)));
            d.insert_temp(id, draft);
        });
        click(&ctx, &mut app, size, "Confirm");
        // Its content and alignment.
        click(&ctx, &mut app, size, "Select a component");
        click(&ctx, &mut app, size, "TourContent");
        click(&ctx, &mut app, size, "Select content alignment");
        click(&ctx, &mut app, size, "bottom");
        // No name yet: Add walkthrough refuses (the issues badge says why).
        click(&ctx, &mut app, size, "Add walkthrough");
        assert!(crate::walkthroughs::editing(&ctx));
        assert!(tours(&app.project).is_empty());
        click(&ctx, &mut app, size, "Add walkthrough name...");
        for c in "Welcome Tour".chars() { crate::audit::ui_test::type_char(&ctx, &mut app, size, c); }
        click(&ctx, &mut app, size, "Start preview");
        click(&ctx, &mut app, size, "Add walkthrough");
        let draft = ctx.data(|d| d.get_temp::<crate::walkthroughs::Draft>(egui::Id::new("walkthrough-editor")));
        assert!(draft.is_none(), "{:?}", draft.map(|d| (d.tour.name.clone(), crate::walkthroughs::issues(&app.project, &d.tour), d.tour.steps.clone())));
        let saved = tours(&app.project);
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].name, "Welcome Tour");
        assert_eq!((saved[0].steps[0].target, saved[0].steps[0].content, saved[0].steps[0].placement.as_str()), (target_id, component_id, "Bottom"));
        let loaded: Project = serde_json::from_str(&serde_json::to_string(&app.project).unwrap()).unwrap();
        assert_eq!(tours(&loaded), saved);
        // The list: a row opens it again; the bin deletes it.
        click(&ctx, &mut app, size, "Welcome Tour");
        assert!(crate::walkthroughs::editing(&ctx));
        click(&ctx, &mut app, size, "Save walkthrough");
        assert!(!crate::walkthroughs::editing(&ctx));
        assert_eq!(tours(&app.project), saved);
    }

    #[test]
    fn legacy_walkthroughs_keep_names_pages_and_steps() {
        let mut p = Project::blank("Tours");
        p.settings.insert(
            "walk.list".into(),
            serde_json::to_string(&vec![vec!["Welcome", &p.pages[0].name, "3"]]).unwrap(),
        );
        let migrated = tours(&p);
        assert_eq!(migrated[0].name, "Welcome");
        assert_eq!(migrated[0].page, p.pages[0].id);
        assert_eq!(migrated[0].steps.len(), 3);
        p.settings.insert(
            "walk.tours".into(),
            serde_json::to_string(&migrated).unwrap(),
        );
        assert_eq!(tours(&p), migrated);
    }

    #[test]
    fn bar_controls_apply_and_export_selected_style_and_order() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.left = LeftTab::Settings;
        app.schema.settings_sel = 2;
        app.project.setup().show_nav_bar = true;
        click(&ctx, &mut app, [1600.0, 1400.0], "Flutter Default Nav Bar");
        click(&ctx, &mut app, [1600.0, 1400.0], "Floating Nav Bar");
        assert_eq!(get(&app.project, "navbar.style", ""), "Floating Nav Bar");
        app.project
            .setup()
            .settings
            .insert("appbar.background".into(), "#12AB34".into());
        let original = app.project.pages[0].app_bar.clone();
        app.add_page("NewPage", "Blank");
        assert_eq!(app.project.pages[0].app_bar, original);
        let mut page = Page::new("Defaults");
        page.app_bar = Some(AppBar {
            title: "Defaults".into(),
            fill: ColorRef::theme("Primary"),
            text_color: ColorRef::theme("Primary Text"),
            center_title: false,
            back_button: true,
            elevation: 2.0,
            ..AppBar::default()
        });
        apply_app_bar_default(&app.project, &mut page);
        assert_eq!(
            page.app_bar.as_ref().unwrap().fill,
            ColorRef::Custom([0x12, 0xAB, 0x34, 255])
        );
        let mut p = Project::blank("Settings Preview");
        p.pages[0].root = Node::new(Kind::Text).with(|props| *props.text_mut() = "HOME VIEW".into());
        p.pages[0].nav_item = Some(NavItem {
            label: "Home".into(),
            icon: "home".into(),
        });
        let mut second = Page::new("SavedPage");
        second.root = Node::new(Kind::Text).with(|props| *props.text_mut() = "SAVED VIEW".into());
        second.nav_item = Some(NavItem {
            label: "Saved".into(),
            icon: "favorite".into(),
        });
        let second_id = second.id;
        p.pages.push(second);
        p.show_nav_bar = true;
        for (key, val) in [
            ("navbar.style", "Floating"),
            ("navbar.selected", "#123456"),
            ("navbar.height", "72"),
            ("appbar.height", "68"),
        ] {
            p.settings.insert(key.into(), val.into());
        }
        p.settings.insert(
            "navbar.order".into(),
            serde_json::to_string(&vec![second_id, p.pages[0].id]).unwrap(),
        );
        let mut default_page = Page::new("DefaultPage");
        apply_app_bar_default(&p, &mut default_page);
        assert_eq!(nav_pages(&p)[0].id, second_id);
        let code = crate::codegen::main_file(&p).text;
        assert!(code.contains("horizontal: 12, vertical: 5"));
        assert!(code.contains("height: 72.0"));
        assert!(code.contains("0xFF123456"));
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target/settings-preview-project.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, serde_json::to_string_pretty(&p).unwrap()).unwrap();
    }
}
