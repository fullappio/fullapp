//! The template page: a full page laid out like the marketplace listing it was captured from
//! (photos and screenshots on the left; title, price, description, actions and tabbed details on the right).
use super::*;
use egui::{pos2, Align, Color32, Layout, Rect, RichText};

/// Where the template page sends the person next.
pub(super) enum Nav {
    Stay,
    /// Back to the catalogue as it was left (Escape, the logo).
    Back,
    Home,
    Apps,
    Libraries,
    Search(String),
    Projects,
}

const HEADER_WIDTH: f32 = 1368.0;
const BODY_WIDTH: f32 = 1248.0;
const GAP: f32 = 48.0;

/// Lays `add` out in a column at most `width` wide, centred in the available space.
fn centered<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let full = ui.available_width();
    let w = width.min(full - 32.0).max(120.0);
    let side = ((full - w) / 2.0).max(0.0);
    ui.horizontal_top(|ui| {
        ui.add_space(side);
        ui.allocate_ui_with_layout(vec2(w, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(w);
            add(ui)
        })
        .inner
    })
    .inner
}

pub(super) fn draw(
    state: &mut State,
    ui: &mut Ui,
    p: Palette,
    catalog: &Catalog,
    item: &Listing,
) -> Nav {
    let mut nav = Nav::Stay;
    ui.style_mut().interaction.selectable_labels = false;
    ui.add_space(14.0);
    centered(ui, HEADER_WIDTH, |ui| header(ui, p, &mut nav));
    ui.add_space(34.0);
    centered(ui, BODY_WIDTH, |ui| {
        let width = ui.available_width();
        if width >= 900.0 {
            let column = (width - GAP) / 2.0;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.allocate_ui_with_layout(vec2(column, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(column);
                    media(ui, catalog, item, p, &mut nav);
                });
                ui.add_space(GAP);
                ui.allocate_ui_with_layout(vec2(column, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(column);
                    info(ui, state, catalog, item, p);
                });
            });
        } else {
            info(ui, state, catalog, item, p);
            ui.add_space(24.0);
            media(ui, catalog, item, p, &mut nav);
        }
    });
    ui.add_space(60.0);
    if state.importing.is_some() {
        return Nav::Stay;
    }
    if matches!(nav, Nav::Stay) && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        nav = Nav::Back;
    }
    nav
}

fn header(ui: &mut Ui, p: Palette, nav: &mut Nav) {
    ui.horizontal(|ui| {
        ui.set_min_height(40.0);
        // The window's traffic lights sit over the top-left corner when the page has no margin.
        if cfg!(target_os = "macos") && ui.min_rect().left() < 80.0 {
            ui.add_space(64.0);
        }
        let (rect, logo) = ui.allocate_exact_size(vec2(150.0, 36.0), Sense::click());
        let mark = Rect::from_min_size(rect.min + vec2(0.0, 5.0), vec2(26.0, 28.0));
        crate::brand::paint_mark(ui.painter(), mark, p.text, crate::studio::ACCENT);
        ui.painter().text(
            pos2(mark.right() + 9.0, rect.top() + 12.0),
            Align2::LEFT_CENTER,
            "FullApp",
            crate::dashboard::bold(16.0),
            p.text,
        );
        ui.painter().text(
            pos2(mark.right() + 9.0, rect.top() + 28.0),
            Align2::LEFT_CENTER,
            "Marketplace",
            FontId::proportional(11.0),
            p.text,
        );
        logo.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "FullApp Marketplace")
        });
        if logo
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            *nav = Nav::Back;
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 24.0;
            let projects = egui::Button::new(
                RichText::new("My projects")
                    .size(15.0)
                    .color(Color32::WHITE),
            )
            .fill(crate::studio::ACCENT)
            .corner_radius(6)
            .min_size(vec2(84.0, 32.0));
            if ui.add(projects).clicked() {
                *nav = Nav::Projects;
            }
            for (label, target) in [
                ("Libraries", Nav::Libraries),
                ("Template Apps", Nav::Apps),
                ("Home", Nav::Home),
            ] {
                let link =
                    egui::Button::new(RichText::new(label).size(15.0).color(p.text)).frame(false);
                if ui
                    .add(link)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    *nav = target;
                }
            }
        });
    });
}

// ---------------------------------------------------------------- left column

fn media_path(catalog: &Catalog, path: &Path) -> Option<PathBuf> {
    (path.starts_with("media")
        && path
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_))))
    .then(|| catalog.root.join(path))
}

/// Height over width of the picture at `path`, read once.
fn ratio(ui: &Ui, path: &Path) -> f32 {
    let id = egui::Id::new(("template-photo-ratio", path));
    ui.ctx()
        .data_mut(|d| {
            *d.get_temp_mut_or_insert_with(id, || {
                image::image_dimensions(path)
                    .map(|(w, h)| h as f32 / w.max(1) as f32)
                    .unwrap_or(0.67)
            })
        })
        .clamp(0.25, 2.5)
}

fn picture(ui: &mut Ui, path: &Path, size: egui::Vec2) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        crate::render::media::paint(
            ui.painter(),
            &path.to_string_lossy(),
            rect,
            ImageFit::Contain,
            0.0,
        );
    }
}

fn bordered(p: Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.5, p.border))
        .corner_radius(12)
}

fn section_title(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(19.0));
}

fn media(ui: &mut Ui, catalog: &Catalog, item: &Listing, p: Palette, nav: &mut Nav) {
    let split = item.gallery.min(item.images.len());
    let (photos, screenshots) = item.images.split_at(split);
    let photos: Vec<_> = photos
        .iter()
        .filter_map(|i| media_path(catalog, i))
        .collect();
    let screenshots: Vec<_> = screenshots
        .iter()
        .filter_map(|i| media_path(catalog, i))
        .collect();
    if !photos.is_empty() {
        bordered(p).inner_margin(12).show(ui, |ui| {
            let w = ui.available_width();
            ui.set_width(w);
            for (i, path) in photos.iter().enumerate() {
                if i > 0 {
                    ui.add_space(30.0);
                }
                picture(ui, path, vec2(w, w * ratio(ui, path)));
            }
        });
    }
    if !item.tags.is_empty() {
        ui.add_space(26.0);
        section_title(ui, "Tags");
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(12.0, 8.0);
            for tag in &item.tags {
                let chip = egui::Button::new(RichText::new(tag).size(14.0).color(p.text))
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::new(1.5, p.border))
                    .corner_radius(15)
                    .min_size(vec2(0.0, 30.0));
                if ui
                    .add(chip)
                    .on_hover_text(format!("Templates tagged {tag}"))
                    .clicked()
                {
                    *nav = Nav::Search(tag.clone());
                }
            }
        });
    }
    if !screenshots.is_empty() {
        ui.add_space(26.0);
        ui.horizontal(|ui| {
            section_title(ui, "Screenshots");
            ui.add_space(6.0);
            let (rect, response) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                crate::render::nav_icons::glyph("info_outline"),
                crate::render::nav_icons::font(16.0),
                p.text,
            );
            response.on_hover_text("Screens of the app this template builds.");
        });
        ui.add_space(10.0);
        bordered(p).inner_margin(12).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let height = 352.0;
            egui::ScrollArea::horizontal()
                .id_salt(("template-screenshots", &item.id))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        for path in &screenshots {
                            let w = height / ratio(ui, path);
                            picture(ui, path, vec2(w, height));
                        }
                    });
                });
        });
    }
}

// ---------------------------------------------------------------- right column

fn kind_title(item: &Listing) -> &'static str {
    match item.kind.as_str() {
        "SAMPLE_APP" => "Template App",
        "LIBRARY" => "Library",
        _ => "Template",
    }
}

fn stars(ui: &mut Ui, rating: f64, size: f32, color: Color32) {
    for i in 0..5 {
        let fill = rating - i as f64;
        let name = if fill >= 0.75 {
            "star"
        } else if fill >= 0.25 {
            "star_half"
        } else {
            "star_border"
        };
        let (rect, _) = ui.allocate_exact_size(vec2(size + 6.0, size), Sense::hover());
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            crate::render::nav_icons::glyph(name),
            crate::render::nav_icons::font(size),
            color,
        );
    }
}

fn reviews_line(item: &Listing) -> String {
    match item.ratings.total_count {
        0 => "No reviews yet".into(),
        n => format!(
            "({:.1} stars) · {n} review{}",
            item.ratings.avg_rating,
            if n == 1 { "" } else { "s" }
        ),
    }
}

fn primary(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text).size(15.0).color(Color32::WHITE))
        .fill(crate::studio::ACCENT)
        .corner_radius(6)
        .min_size(vec2(180.0, 40.0))
}

fn outlined(text: &str, p: Palette) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text).size(15.0).color(p.text))
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(6)
        .min_size(vec2(140.0, 40.0))
}

fn listing_url(item: &Listing) -> String {
    format!("https://marketplace.flutterflow.io/item/{}", item.id)
}

fn info(ui: &mut Ui, state: &mut State, catalog: &Catalog, item: &Listing, p: Palette) {
    ui.spacing_mut().item_spacing.y = 4.0;
    ui.add_space(20.0);
    ui.label(
        RichText::new(kind_title(item))
            .size(15.0)
            .color(crate::studio::ACCENT),
    );
    ui.add(egui::Label::new(RichText::new(&item.name).size(36.0).color(p.text)).wrap());
    ui.add_space(20.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(item.price_label())
                .size(24.0)
                .color(crate::studio::ACCENT),
        );
        ui.add_space(10.0);
        let (line, _) = ui.allocate_exact_size(vec2(1.0, 38.0), Sense::hover());
        ui.painter().rect_filled(line, 0, p.border);
        ui.add_space(12.0);
        stars(ui, item.ratings.avg_rating, 19.0, p.text);
        ui.add_space(6.0);
        ui.label(RichText::new(reviews_line(item)).size(12.0).color(p.muted));
    });
    ui.add_space(22.0);
    prose(ui, &item.description, p);
    ui.add_space(20.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        if item.available {
            let clone = ui
                .add_enabled(state.importing.is_none(), primary("+   Clone for Free"))
                .on_hover_text("Creates a FullApp project from this template.");
            if clone.clicked() {
                start_import(state, catalog, item);
            }
        } else if ui
            .add(primary(&format!("{}  ↗", item.price_label())))
            .on_hover_text(
                "This template isn't free: it is sold on its original marketplace listing.",
            )
            .clicked()
        {
            ui.ctx().open_url(egui::OpenUrl::new_tab(listing_url(item)));
        }
        if item.available {
            // Run on this computer: a FullApp window of its own imports the template, compiles it and opens it.
            let running = test_live_running(state, item);
            let test = ui
                .add_enabled(!running, outlined("▶   Test Live", p))
                .on_hover_text("Runs this template on this computer, in a new FullApp window.")
                .on_disabled_hover_text("This template's Test Live window is open.");
            if test.clicked() {
                start_test_live(state, catalog, item);
            }
        } else if item.demo.starts_with("https://")
            && ui
                .add(outlined("▶   Test Live", p))
                .on_hover_text("Opens the creator's live demo in your browser.")
                .clicked()
        {
            ui.ctx().open_url(egui::OpenUrl::new_tab(&item.demo));
        }
    });
    if test_live_running(state, item) {
        ui.add_space(8.0);
        ui.label(
            RichText::new("Test Live is running in its own window.")
                .size(13.0)
                .color(p.muted),
        );
        ui.ctx().request_repaint_after(Duration::from_millis(500));
    }
    if state.importing.is_some() {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label("Creating the project…");
        });
        ui.ctx().request_repaint_after(Duration::from_millis(80));
    }
    if !state.error.is_empty() {
        ui.add_space(8.0);
        ui.colored_label(ui.visuals().error_fg_color, &state.error);
    }
    ui.add_space(30.0);
    let (rule, _) = ui.allocate_exact_size(vec2(ui.available_width(), 2.0), Sense::hover());
    ui.painter().rect_filled(rule, 0, p.border);
    ui.add_space(30.0);
    tabs(ui, state, item, p);
    ui.add_space(22.0);
    match state.detail_tab {
        1 => reviews_tab(ui, item, p),
        2 => instructions_tab(ui, item, p),
        3 => license_tab(ui, item, p),
        _ => details_tab(ui, state, item, p),
    }
    if item.available {
        ui.add_space(12.0);
        let mut label = egui::text::LayoutJob::default();
        label.append(
            &crate::render::nav_icons::glyph("download").to_string(),
            0.0,
            egui::TextFormat::simple(crate::render::nav_icons::font(16.0), p.text),
        );
        label.append(
            "Save original template…",
            10.0,
            egui::TextFormat::simple(FontId::proportional(15.0), p.text),
        );
        let save = egui::Button::new(label)
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(6)
            .min_size(vec2(ui.available_width(), 40.0));
        if ui
            .add(save)
            .on_hover_text("Saves the template exactly as it was published (.pbtxt).")
            .clicked()
        {
            save_original(state, catalog, item);
        }
    }
}

fn tabs(ui: &mut Ui, state: &mut State, item: &Listing, p: Palette) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        for (i, name) in ["Details", "Reviews", "Instructions", "License"]
            .into_iter()
            .enumerate()
        {
            let text = ui.painter().layout_no_wrap(
                name.into(),
                FontId::proportional(17.0),
                if state.detail_tab == i {
                    p.text
                } else {
                    p.muted
                },
            );
            let badge = (i == 1 && item.ratings.total_count > 0)
                .then(|| item.ratings.total_count.to_string());
            let extra = if badge.is_some() { 26.0 } else { 0.0 };
            let (rect, response) =
                ui.allocate_exact_size(vec2(text.size().x + extra, 34.0), Sense::click());
            let underline = text.size().x;
            ui.painter().galley(
                pos2(rect.left(), rect.center().y - text.size().y / 2.0),
                text,
                p.text,
            );
            if let Some(count) = badge {
                let centre = pos2(rect.right() - 9.0, rect.center().y - 1.0);
                ui.painter().circle_filled(centre, 9.0, p.selected);
                ui.painter().text(
                    centre,
                    Align2::CENTER_CENTER,
                    count,
                    FontId::proportional(11.0),
                    p.muted,
                );
            }
            if state.detail_tab == i {
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        pos2(rect.left(), rect.bottom() - 2.0),
                        vec2(underline, 2.5),
                    ),
                    0,
                    p.text,
                );
            }
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::Button,
                    true,
                    state.detail_tab == i,
                    name,
                )
            });
            if response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                state.detail_tab = i;
            }
        }
    });
}

/// A bordered card with a title and an optional caption.
fn card(ui: &mut Ui, p: Palette, title: &str, caption: &str, add: impl FnOnce(&mut Ui)) {
    bordered(p)
        .corner_radius(10)
        .inner_margin(egui::Margin {
            left: 21,
            right: 21,
            top: 20,
            bottom: 20,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new(title).size(17.0).color(p.text));
            if !caption.is_empty() {
                ui.label(RichText::new(caption).size(12.0).color(p.muted));
            }
            ui.add_space(12.0);
            add(ui);
        });
    ui.add_space(12.0);
}

fn object_label(key: &str) -> (&'static str, String) {
    let (icon, label) = match key {
        "APP_STATE" => ("inventory_2_outlined", "App State"),
        "APP_CONSTANT" => ("format_list_bulleted", "App Constants"),
        "APP_ACTION_BLOCK" => ("schema", "Action Blocks"),
        "API_CALL" => ("api", "API Calls"),
        "CLOUD_FUNCTION" => ("cloud_outlined", "Cloud Functions"),
        "COMPONENT" => ("diamond_outlined", "Components"),
        "CUSTOM_ACTION" => ("bolt", "Custom Actions"),
        "CUSTOM_FUNCTION" => ("functions", "Custom Functions"),
        "CUSTOM_WIDGET" => ("widgets_outlined", "Custom Widgets"),
        "DATA_TYPE" => ("data_object", "Data Types"),
        "ENUM" => ("table_chart_outlined", "Enums"),
        "LANGUAGE" => ("translate", "Languages"),
        "LIBRARY_DEPENDENCY" => ("extension_outlined", "Library Dependencies"),
        "LIBRARY_PARAMETER" => ("tune", "Library Values"),
        "PAGE" => ("article_outlined", "Pages"),
        "PUB_PACKAGE" => ("extension_outlined", "Pub Packages"),
        _ => ("code", ""),
    };
    let label = if label.is_empty() {
        title_case(key)
    } else {
        label.to_owned()
    };
    (icon, label)
}

fn service_label(key: &str) -> (&'static str, String) {
    let (icon, label) = match key {
        "FIRESTORE" => ("local_fire_department", "Firestore"),
        "FIREBASE_AUTH" => ("person", "Firebase Auth"),
        "FIREBASE_PERFORMANCE_MONITORING" => ("insights", "Firebase Performance"),
        "FIREBASE_STORAGE" => ("storage", "Firebase Storage"),
        "FIREBASE_REMOTE_CONFIG" => ("tune", "Remote Config"),
        "FIREBASE_APP_CHECK" => ("verified", "App Check"),
        "GOOGLE_MAPS" => ("map_outlined", "Google Maps"),
        "SUPABASE" => ("bolt", "Supabase"),
        "SQLITE" => ("storage", "SQLite"),
        "ALGOLIA" => ("search", "Algolia"),
        "MUX_LIVESTREAM" => ("videocam_outlined", "Mux Livestream"),
        "ADMOB" => ("attach_money", "AdMob"),
        _ => ("extension_outlined", ""),
    };
    (
        icon,
        if label.is_empty() {
            title_case(key)
        } else {
            label.to_owned()
        },
    )
}

fn feature_label(key: &str) -> (&'static str, String) {
    let (icon, label) = match key {
        "AUTH" => ("person", "Authentication"),
        "DARK_MODE" => ("dark_mode", "Dark Mode"),
        "PUB_PACKAGE" => ("extension_outlined", "Pub Packages"),
        "ANIMATION" => ("animation", "Animations"),
        "API" => ("api", "API Calls"),
        "MULTI_LANGUAGE" => ("translate", "Multi-Language"),
        "CHART" => ("bar_chart", "Charts"),
        "SEARCH" => ("search", "Search"),
        "GESTURES" => ("touch_app", "Gestures"),
        _ => ("auto_awesome", ""),
    };
    (
        icon,
        if label.is_empty() {
            title_case(key)
        } else {
            label.to_owned()
        },
    )
}

fn title_case(key: &str) -> String {
    key.split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_string() + &c.as_str().to_lowercase())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Round accent badges with a caption under each, as in the integrations and features cards.
fn badges(ui: &mut Ui, p: Palette, entries: impl Iterator<Item = (&'static str, String)>) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 14.0);
        for (icon, label) in entries {
            let (rect, response) = ui.allocate_exact_size(vec2(100.0, 98.0), Sense::hover());
            let centre = pos2(rect.center().x, rect.top() + 24.0);
            ui.painter().circle_filled(centre, 24.0, crate::studio::ACCENT);
            ui.painter().text(
                centre,
                Align2::CENTER_CENTER,
                crate::render::nav_icons::glyph(icon),
                crate::render::nav_icons::font(24.0),
                Color32::WHITE,
            );
            let mut job = egui::text::LayoutJob::simple(
                label.clone(),
                FontId::proportional(14.0),
                p.text,
                rect.width(),
            );
            job.halign = Align::Center;
            let galley = ui.painter().layout_job(job);
            ui.painter()
                .galley(pos2(rect.center().x, rect.top() + 58.0), galley, p.text);
            response
                .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &label));
        }
    });
}

fn compact(n: usize) -> String {
    match n {
        0..=999 => n.to_string(),
        1_000..=999_999 => format!("{:.1}K", n as f64 / 1e3),
        _ => format!("{:.1}M", n as f64 / 1e6),
    }
}

fn long_date(iso: &str) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut parts = iso.splitn(3, '-').map(|s| s.parse::<usize>().ok());
    match (
        parts.next().flatten(),
        parts.next().flatten(),
        parts.next().flatten(),
    ) {
        (Some(y), Some(m @ 1..=12), Some(d)) => format!("{} {d}, {y}", MONTHS[m - 1]),
        _ => iso.to_owned(),
    }
}

/// One row of a details card: label on the left, `value` drawn on the right.
fn row(ui: &mut Ui, p: Palette, icon: Option<&str>, label: &str, value: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(if icon.is_some() { 30.0 } else { 38.0 });
        if let Some(icon) = icon {
            let (rect, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                crate::render::nav_icons::glyph(icon),
                crate::render::nav_icons::font(17.0),
                p.text,
            );
            ui.add_space(6.0);
        }
        ui.label(RichText::new(label).size(15.0).color(p.text));
        ui.with_layout(Layout::right_to_left(Align::Center), value);
    });
}

fn divider(ui: &mut Ui, p: Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0, p.border);
}

fn details_tab(ui: &mut Ui, state: &mut State, item: &Listing, p: Palette) {
    if !item.objects.is_empty() {
        card(ui, p, "Item Details", "", |ui| {
            let mut objects: Vec<_> = item.objects.iter().collect();
            objects.sort_by_key(|(k, _)| (k.as_str() == "LANGUAGE", k.as_str()));
            for (key, count) in objects {
                let (icon, label) = object_label(key);
                row(ui, p, Some(icon), &label, |ui| {
                    ui.label(
                        RichText::new(count.to_string())
                            .size(15.0)
                            .color(crate::studio::ACCENT),
                    );
                });
            }
        });
    }
    if !item.services.is_empty() {
        card(
            ui,
            p,
            "Integrations",
            "This template uses the following third-party integrations.",
            |ui| badges(ui, p, item.services.iter().map(|s| service_label(s))),
        );
    }
    if !item.features.is_empty() {
        card(
            ui,
            p,
            "FullApp Features",
            "This template uses the following FullApp features.",
            |ui| badges(ui, p, item.features.iter().map(|s| feature_label(s))),
        );
    }
    let title = if item.kind == "LIBRARY" {
        "Library Details"
    } else {
        "Template Details"
    };
    card(ui, p, title, "", |ui| {
        let small = |text: String| RichText::new(text).size(12.5).color(p.text);
        row(ui, p, None, "Downloads", |ui| {
            ui.label(small(compact(item.downloads)));
        });
        if !item.platforms.is_empty() {
            divider(ui, p);
            row(ui, p, None, "Supported Platforms", |ui| {
                const ORDER: [&str; 6] = ["IOS", "ANDROID", "WEB", "MACOS", "WINDOWS", "LINUX"];
                let mut platforms: Vec<_> = item.platforms.iter().collect();
                platforms.sort_by_key(|p| ORDER.iter().position(|o| o == p).unwrap_or(ORDER.len()));
                // Laid out right to left: the last platform is added first.
                for platform in platforms.into_iter().rev() {
                    let icon = match platform.as_str() {
                        "IOS" => "apple",
                        "ANDROID" => "android",
                        "WEB" => "language",
                        "MACOS" => "laptop",
                        "WINDOWS" => "desktop_windows",
                        "LINUX" => "monitor",
                        _ => "phone_iphone",
                    };
                    ui.label(
                        RichText::new(crate::render::nav_icons::glyph(icon).to_string())
                            .font(crate::render::nav_icons::font(16.0))
                            .color(p.muted),
                    )
                    .on_hover_text(title_case(platform));
                }
            });
        }
        divider(ui, p);
        row(ui, p, None, "Reviews", |ui| {
            if item.ratings.total_count == 0 {
                ui.label(small("No reviews yet".into()));
            } else {
                let link = egui::Button::new(
                    RichText::new(format!(
                        "{} review{}  ({:.1} stars)",
                        item.ratings.total_count,
                        if item.ratings.total_count == 1 {
                            ""
                        } else {
                            "s"
                        },
                        item.ratings.avg_rating
                    ))
                    .size(12.5)
                    .color(crate::studio::ACCENT),
                )
                .frame(false);
                if ui
                    .add(link)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    state.detail_tab = 1;
                }
            }
        });
        if !item.updated.is_empty() {
            divider(ui, p);
            row(ui, p, None, "Last updated", |ui| {
                ui.label(small(long_date(&item.updated)));
            });
        }
        if let Some(version) = item.version {
            divider(ui, p);
            row(ui, p, None, "Current version", |ui| {
                ui.label(small(version.to_string()));
            });
        }
    });
}

fn reviews_tab(ui: &mut Ui, item: &Listing, p: Palette) {
    let r = &item.ratings;
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            crate::render::nav_icons::glyph("star"),
            crate::render::nav_icons::font(40.0),
            p.text,
        );
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(
                RichText::new(if r.total_count == 0 {
                    "No ratings yet".to_owned()
                } else {
                    format!("{:.1} stars", r.avg_rating)
                })
                .size(16.0)
                .color(p.text),
            );
            ui.label(
                RichText::new(format!(
                    "{} review{}",
                    r.total_count,
                    if r.total_count == 1 { "" } else { "s" }
                ))
                .size(14.0)
                .color(p.muted),
            );
        });
    });
    ui.add_space(18.0);
    card(ui, p, "Ratings", "", |ui| {
        for (n, count) in [
            (5, r.five_count),
            (4, r.four_count),
            (3, r.three_count),
            (2, r.two_count),
            (1, r.one_count),
        ] {
            ui.horizontal(|ui| {
                ui.set_min_height(26.0);
                ui.label(RichText::new(format!("{n} ★")).size(14.0).color(p.text));
                ui.add_space(10.0);
                let width = ui.available_width() - 40.0;
                let (bar, _) = ui.allocate_exact_size(vec2(width.max(40.0), 8.0), Sense::hover());
                ui.painter().rect_filled(bar, 4, p.selected);
                if r.total_count > 0 {
                    let share = count as f32 / r.total_count as f32;
                    ui.painter().rect_filled(
                        Rect::from_min_size(bar.min, vec2(bar.width() * share, bar.height())),
                        4,
                        crate::studio::ACCENT,
                    );
                }
                ui.add_space(10.0);
                ui.label(RichText::new(count.to_string()).size(13.0).color(p.muted));
            });
        }
    });
    if r.total_count > 0 {
        ui.hyperlink_to(
            RichText::new("Read the written reviews on the original listing ↗")
                .size(14.0)
                .color(crate::studio::ACCENT),
            listing_url(item),
        );
    }
}

fn instructions_tab(ui: &mut Ui, item: &Listing, p: Palette) {
    bordered(p)
        .corner_radius(10)
        .inner_margin(egui::Margin {
            left: 21,
            right: 21,
            top: 20,
            bottom: 20,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("Instructions").size(15.0).color(p.text));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let copy = egui::Button::new(
                        RichText::new(crate::render::nav_icons::glyph("content_copy").to_string())
                            .font(crate::render::nav_icons::font(15.0))
                            .color(p.muted),
                    )
                    .frame(false);
                    if !item.instructions.is_empty()
                        && ui
                            .add(copy)
                            .on_hover_text("Copy the instructions")
                            .clicked()
                    {
                        ui.ctx().copy_text(item.instructions.clone());
                    }
                });
            });
            ui.add_space(22.0);
            if item.instructions.trim().is_empty() {
                ui.label(
                    RichText::new("No instructions provided.")
                        .size(15.0)
                        .color(p.muted),
                );
            } else {
                prose(ui, &item.instructions, p);
            }
            if item.documentation.starts_with("https://") {
                ui.add_space(8.0);
                ui.hyperlink_to(
                    RichText::new("Documentation ↗")
                        .size(15.0)
                        .color(crate::studio::ACCENT),
                    &item.documentation,
                );
            }
        });
    ui.add_space(12.0);
}

fn license_tab(ui: &mut Ui, item: &Listing, p: Palette) {
    card(ui, p, "License", "", |ui| {
        ui.label(
            RichText::new(
                "This template is published by its creator under the marketplace's standard \
                 license. Projects you create from it are yours to change and build on.",
            )
            .size(15.0)
            .color(p.text),
        );
        ui.add_space(8.0);
        ui.hyperlink_to(
            RichText::new("Original listing ↗")
                .size(14.0)
                .color(crate::studio::ACCENT),
            listing_url(item),
        );
    });
}

// ---------------------------------------------------------------- actions

fn start_import(state: &mut State, catalog: &Catalog, item: &Listing) {
    let (root, id) = (catalog.root.clone(), item.id.clone());
    state.error.clear();
    match std::thread::Builder::new()
        .name("marketplace-import".into())
        .stack_size(16 * 1024 * 1024)
        .spawn(move || import(&root, &id))
    {
        Ok(job) => state.importing = Some(job),
        Err(e) => state.error = e.to_string(),
    }
}

/// Whether this template's Test Live window is open. One that stopped on its own says why here.
fn test_live_running(state: &mut State, item: &Listing) -> bool {
    let Some(instance) = state.test_live.get(&item.id) else { return false };
    if let Some(failure) = instance.take_failure() {
        state.error = failure;
    }
    instance.running()
}

fn start_test_live(state: &mut State, catalog: &Catalog, item: &Listing) {
    state.error.clear();
    match crate::marketplace::test_live::launch(&item.id, &catalog.root, &state.flutter_sdk) {
        Ok(running) => {
            state.test_live.insert(item.id.clone(), running);
        }
        Err(error) => state.error = error,
    }
}

fn save_original(state: &mut State, catalog: &Catalog, item: &Listing) {
    let Some(path) = crate::studio::file_dialog::FileDialog::new()
        .set_file_name(&format!("{}.pbtxt", item.id))
        .save_file()
    else {
        return;
    };
    let src = catalog
        .root
        .join("templates")
        .join(format!("{}.pbtxt", item.id));
    if path
        .canonicalize()
        .ok()
        .is_some_and(|p| src.canonicalize().ok().as_ref() == Some(&p))
    {
        return;
    }
    state.error = match std::fs::read(src).and_then(|bytes| std::fs::write(path, bytes)) {
        Ok(()) => String::new(),
        Err(e) => e.to_string(),
    };
}

// ---------------------------------------------------------------- Markdown

enum Span {
    Text(RichText),
    Link(RichText, String),
}

#[derive(Default)]
struct Block {
    spans: Vec<Span>,
    heading: bool,
    bullet: Option<String>,
    depth: usize,
}

/// Renders the listing's Markdown: paragraphs, headings, nested lists, bold, italics, code and
/// links (written or bare URLs). Images inside the text are left out, as on the listing page.
fn prose(ui: &mut Ui, source: &str, p: Palette) {
    use pulldown_cmark::{Event, Parser, Tag, TagEnd};
    let mut blocks: Vec<Block> = Vec::new();
    let mut current = Block::default();
    let (mut strong, mut italic, mut image) = (0u32, 0u32, 0u32);
    let mut link: Option<String> = None;
    let mut lists: Vec<Option<u64>> = Vec::new();
    let flush = |current: &mut Block, blocks: &mut Vec<Block>| {
        if !current.spans.is_empty() || current.bullet.is_some() {
            blocks.push(std::mem::take(current));
        }
    };
    let style = |text: &str, strong: u32, italic: u32, heading: bool, code: bool| {
        let size = if heading { 17.0 } else { 15.0 };
        let mut rich = RichText::new(text).color(p.text);
        rich = if strong > 0 {
            rich.font(crate::dashboard::bold(size))
        } else {
            rich.size(size)
        };
        if italic > 0 {
            rich = rich.italics();
        }
        if code {
            rich = rich.code();
        }
        rich
    };
    for event in Parser::new(source) {
        let code = matches!(event, Event::Code(_));
        match event {
            Event::Start(Tag::Strong) => strong += 1,
            Event::End(TagEnd::Strong) => strong = strong.saturating_sub(1),
            Event::Start(Tag::Emphasis) => italic += 1,
            Event::End(TagEnd::Emphasis) => italic = italic.saturating_sub(1),
            Event::Start(Tag::Image { .. }) => image += 1,
            Event::End(TagEnd::Image) => image = image.saturating_sub(1),
            Event::Start(Tag::Link { dest_url, .. }) => link = Some(dest_url.into_string()),
            Event::End(TagEnd::Link) => link = None,
            Event::Start(Tag::Heading { .. }) => {
                flush(&mut current, &mut blocks);
                current.heading = true;
            }
            Event::Start(Tag::Paragraph) => {
                // A list item's first paragraph continues the item's line.
                if !current.spans.is_empty() {
                    flush(&mut current, &mut blocks);
                }
            }
            Event::End(TagEnd::Heading { .. }) | Event::End(TagEnd::Paragraph) => {
                flush(&mut current, &mut blocks)
            }
            Event::Start(Tag::List(start)) => {
                flush(&mut current, &mut blocks);
                lists.push(start);
            }
            Event::End(TagEnd::List(_)) => {
                lists.pop();
            }
            Event::Start(Tag::Item) => {
                flush(&mut current, &mut blocks);
                current.depth = lists.len().saturating_sub(1);
                current.bullet = Some(match lists.last_mut() {
                    Some(Some(n)) => {
                        *n += 1;
                        format!("{}.", *n - 1)
                    }
                    _ => "•".into(),
                });
            }
            Event::End(TagEnd::Item) => flush(&mut current, &mut blocks),
            Event::SoftBreak => current
                .spans
                .push(Span::Text(style(" ", 0, 0, false, false))),
            Event::HardBreak => flush(&mut current, &mut blocks),
            Event::Rule => flush(&mut current, &mut blocks),
            Event::Text(t) | Event::Code(t) if image == 0 => {
                let heading = current.heading;
                if let Some(url) = &link {
                    current.spans.push(Span::Link(
                        style(&t, strong, italic, heading, code).color(crate::studio::ACCENT),
                        url.clone(),
                    ));
                    continue;
                }
                // Bare URLs become links too.
                let mut rest: &str = &t;
                while let Some(at) = rest.find("https://").or_else(|| rest.find("http://")) {
                    if at > 0 {
                        current.spans.push(Span::Text(style(
                            &rest[..at],
                            strong,
                            italic,
                            heading,
                            code,
                        )));
                    }
                    let tail = &rest[at..];
                    let end = tail
                        .find(|c: char| c.is_whitespace() || c == ')' || c == '>' || c == '"')
                        .unwrap_or(tail.len());
                    let url = tail[..end].trim_end_matches(['.', ',', ';', ':']);
                    current.spans.push(Span::Link(
                        style(url, strong, italic, heading, code).color(crate::studio::ACCENT),
                        url.to_owned(),
                    ));
                    rest = &tail[url.len()..];
                }
                if !rest.is_empty() {
                    current
                        .spans
                        .push(Span::Text(style(rest, strong, italic, heading, code)));
                }
            }
            _ => {}
        }
    }
    flush(&mut current, &mut blocks);
    let spans = |ui: &mut Ui, block: Block| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
            for span in block.spans {
                match span {
                    Span::Text(text) => {
                        ui.label(text);
                    }
                    Span::Link(text, url) => {
                        if url.starts_with("https://") || url.starts_with("http://") {
                            ui.hyperlink_to(text, url);
                        } else {
                            ui.label(text);
                        }
                    }
                }
            }
        });
    };
    let mut previous_item = false;
    for block in blocks {
        match block.bullet.clone() {
            Some(bullet) => {
                ui.add_space(if previous_item { 0.0 } else { 2.0 });
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(10.0 + block.depth as f32 * 20.0);
                    let (rect, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
                    ui.painter().text(
                        pos2(rect.left(), rect.center().y),
                        Align2::LEFT_CENTER,
                        bullet,
                        FontId::proportional(15.0),
                        p.text,
                    );
                    ui.vertical(|ui| spans(ui, block));
                });
                previous_item = true;
            }
            None => {
                let heading = block.heading;
                if heading || previous_item {
                    ui.add_space(6.0);
                }
                spans(ui, block);
                ui.add_space(if heading { 2.0 } else { 8.0 });
                previous_item = false;
            }
        }
    }
}
