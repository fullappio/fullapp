//! General settings transcribed from official FlutterFlow screenshots and Arcade captures.
//! Reference material is kept in evidence/general-reference.
use crate::{
    app::*,
    model::*,
    settings::{self, get, Field, Section, F},
    settings_visual::{self, Tour, TourStep},
};
use egui::{vec2, RichText, Ui};

const DOCS: &str = "https://docs.flutterflow.io/resources/projects/settings/general-settings/";

fn note(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).color(MUTED).size(12.0)).wrap());
}
fn primary(ui: &mut Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(egui::Color32::WHITE))
            .fill(ACCENT)
            .min_size(vec2(0.0, 34.0)),
    )
}
fn section(ui: &mut Ui, label: &str, content: impl FnOnce(&mut Ui)) {
    ui.add_space(16.0);
    ui.separator();
    egui::CollapsingHeader::new(RichText::new(label).strong().size(17.0))
        .id_salt(("general-section", label))
        .default_open(true)
        .show(ui, |ui| {
            ui.add_space(10.0);
            content(ui);
            ui.add_space(10.0);
        });
}
fn field(
    app: &mut FlowApp,
    ui: &mut Ui,
    key: &'static str,
    label: &'static str,
    kind: F,
    default: &'static str,
) {
    ui.push_id((key, label), |ui| match kind {
        F::Text | F::Number | F::Multi => {
            if !label.is_empty() {
                ui.label(RichText::new(label).color(MUTED).size(12.0));
            }
            let mut value = get(&app.project, key, default);
            let edit = if matches!(kind, F::Multi) {
                egui::TextEdit::multiline(&mut value)
            } else {
                egui::TextEdit::singleline(&mut value)
            };
            if ui
                .add_sized(
                    [
                        ui.available_width(),
                        if matches!(kind, F::Multi) { 80.0 } else { 34.0 },
                    ],
                    edit,
                )
                .changed()
            {
                if matches!(kind, F::Number) {
                    value.retain(|c| c.is_ascii_digit());
                }
                app.project.settings.insert(key.into(), value);
            }
        }
        F::Special("name") => {
            ui.label(RichText::new(label).color(MUTED).size(12.0));
            ui.add_sized(
                [ui.available_width(), 34.0],
                egui::TextEdit::singleline(&mut app.project.name),
            );
        }
        _ => settings::field(
            app,
            ui,
            &Field {
                key,
                label,
                kind,
                default,
                help: "",
            },
        ),
    });
    ui.add_space(10.0);
}
fn saved_field(app: &mut FlowApp, ui: &mut Ui, s: &Section, key: &str) {
    if let Some(f) = s.fields.iter().find(|f| f.key == key) {
        ui.push_id(key, |ui| settings::field(app, ui, f));
        ui.add_space(10.0);
    }
}
fn toggle(p: &mut Project, ui: &mut Ui, key: &str, label: &str, default: bool) -> bool {
    let mut value = get(p, key, if default { "true" } else { "false" }) == "true";
    let before = value;
    ui.horizontal(|ui| {
        if ui
            .add(egui::Label::new(label).sense(egui::Sense::click()))
            .clicked()
        {
            value = !value;
        }
        crate::setup_pages::switch(ui, &mut value, label);
    });
    if value != before {
        p.settings.insert(key.into(), value.to_string());
    }
    ui.add_space(8.0);
    value
}

pub fn page(app: &mut FlowApp, ui: &mut Ui, s: &Section) -> bool {
    let description = match s.name {
        "App Details" => "Edit your package name, initial page, and deep linking settings.",
        "App Assets" => "Manage your app's assets.",
        "Nav Bar & App Bar" => "Customize your app's Nav Bar and App Bar styling.",
        "Walkthroughs" => "Guide your users by creating app walkthroughs.",
        _ => return false,
    };
    if s.name == "App Details" { crate::app_details::page(app, ui); return true; }
    if s.name == "App Assets" { crate::app_assets::page(app, ui); return true; }
    if s.name == "Nav Bar & App Bar" { crate::nav_bar_settings::page(app, ui); return true; }
    if s.name == "Walkthroughs" { crate::walkthroughs::page(app, ui); return true; }
    crate::settings_ui::page(ui, ("general-settings", s.name), |ui| {
        if s.name == "Walkthroughs" && editing_walkthrough(ui.ctx()) {
            walkthrough_editor(app, ui);
            return;
        }
        let _ = description;
        crate::settings_ui::header(ui, s.name, s.group);
        match s.name {
            "App Details" => details(app, ui, s),
            "App Assets" => assets(app, ui),
            "Nav Bar & App Bar" => bars(app, ui),
            _ => walkthrough_list(app, ui),
        }
    });
    true
}

/// A column of App Details: label (with a red asterisk when required) and a 32-high field.
fn labelled(ui: &mut Ui, width: f32, label: &str, required: bool, value: &mut String, hint: &str) -> bool {
    let mut changed = false;
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            ui.label(RichText::new(label).size(13.0).color(MUTED));
            if required { ui.label(RichText::new("*").size(13.0).color(RED)); }
        });
        ui.add_space(2.0);
        changed = ui.add_sized([width, 32.0], egui::TextEdit::singleline(value).hint_text(hint).vertical_align(egui::Align::Center)).changed();
    });
    changed
}

/// A section of App Details: a rule, then "Title ⌄" (folds it) with optional chips.
fn details_section(ui: &mut Ui, title: &str, foldable: bool, open_default: bool, chips: &[(char, &str, &str)], content: impl FnOnce(&mut Ui)) {
    ui.add_space(20.0);
    let r = ui.available_rect_before_wrap();
    ui.painter().line_segment([egui::pos2(r.left() - 20.0, r.top()), egui::pos2(r.right() + 20.0, r.top())], egui::Stroke::new(1.0, BORDER));
    ui.add_space(12.0);
    let id = ui.make_persistent_id(("app-details-section", title));
    let mut open = !foldable || ui.data(|d| d.get_temp::<bool>(id).unwrap_or(open_default));
    ui.horizontal(|ui| {
        let title_resp = ui.add(egui::Label::new(RichText::new(title).font(egui::FontId::new(15.0, crate::render::bold_family())).color(TEXT)).sense(egui::Sense::click()));
        if foldable {
            let chevron = ui.add(egui::Label::new(RichText::new(if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }.to_string())
                .font(egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into()))).color(MUTED)).sense(egui::Sense::click()));
            if title_resp.clicked() || chevron.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(id, open)); }
        }
        for (glyph, label, url) in chips {
            let galley = ui.painter().layout_no_wrap(label.to_string(), egui::FontId::new(12.5, crate::render::bold_family()), TEXT);
            let (cr, resp) = ui.allocate_exact_size(vec2(galley.size().x + 34.0, 24.0), egui::Sense::click());
            ui.painter().rect(cr, 12, if resp.hovered() { PANEL2 } else { egui::Color32::TRANSPARENT }, egui::Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
            ui.painter().text(cr.left_center() + vec2(13.0, 0.0), egui::Align2::CENTER_CENTER, glyph.to_string(), egui::FontId::new(11.5, egui::FontFamily::Name("lucide-light".into())), TEXT);
            ui.painter().galley(cr.left_center() + vec2(22.0, -galley.size().y / 2.0), galley, TEXT);
            if !url.is_empty() && resp.clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(*url)); }
        }
    });
    if open {
        ui.add_space(6.0);
        content(ui);
    }
}

/// A switch left of its label (the original's App Details toggles).
fn switch_row(p: &mut Project, ui: &mut Ui, key: &str, label: &str, default: bool) -> bool {
    let mut value = get(p, key, if default { "true" } else { "false" }) == "true";
    let before = value;
    ui.horizontal(|ui| {
        crate::setup_pages::switch(ui, &mut value, label);
        if ui.add(egui::Label::new(RichText::new(label).size(14.0)).sense(egui::Sense::click())).clicked() { value = !value; }
    });
    if value != before { p.settings.insert(key.into(), value.to_string()); }
    ui.add_space(8.0);
    value
}

const COLUMN: f32 = 327.0;

fn details(app: &mut FlowApp, ui: &mut Ui, s: &Section) {
    ui.spacing_mut().item_spacing.y = 4.0;
    ui.spacing_mut().interact_size.y = 20.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        // As FlutterFlow (7.2.41, shots/chasse-bugs/ff/C9): the name typed is checked as it is typed and kept only
        // while valid (an invalid one shows its message, and the field gets the last valid name back when left); the
        // pubspec's name follows it (`model::package_for`: "FullApp chasse bugs" → full_app_chasse_bugs).
        let draft_id = egui::Id::new("app-details-project-name");
        let mut name = ui.data(|d| d.get_temp::<String>(draft_id)).unwrap_or_else(|| app.project.name.clone());
        let mut error = crate::model::project_name_error(&name);
        ui.vertical(|ui| {
            if labelled(ui, COLUMN, "Project Name", true, &mut name, "") {
                error = crate::model::project_name_error(&name);
                if error.is_none() {
                    app.project.name = name.clone();
                    app.project.package_name = crate::model::package_for(&name);
                }
            }
            if let Some(error) = error { ui.label(RichText::new(error).size(12.0).color(RED)); }
        });
        // Kept while it is typed into: the field has the focus or the text differs from the project's name.
        if name != app.project.name && ui.memory(|m| m.focused().is_some()) { ui.data_mut(|d| d.insert_temp(draft_id, name)); } else { ui.data_mut(|d| d.remove::<String>(draft_id)); }
        let mut description = get(&app.project, "app.description", "");
        let rest = (ui.available_width()).max(120.0);
        if labelled(ui, rest, "Project Description", false, &mut description, "") { app.project.settings.insert("app.description".into(), description); }
    });
    details_section(ui, "App Names", false, true, &[], |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            let mut package = crate::model::bundle_id(&app.project);
            if labelled(ui, COLUMN, "Package Name", true, &mut package, "") { app.project.settings.insert("app.package_id".into(), package); }
            let mut display = get(&app.project, "app.display_name", "");
            if labelled(ui, COLUMN, "Display Name", false, &mut display, "") { app.project.settings.insert("app.display_name".into(), display); }
        });
        ui.add_space(12.0);
        if switch_row(&mut app.project, ui, "app.platform_names", "Use different names per platform", false) {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                for (key, label) in [("app.android_name", "Android Display Name"), ("app.ios_name", "iOS Display Name"), ("app.web_name", "Web Display Name")] {
                    let mut value = get(&app.project, key, "");
                    if labelled(ui, COLUMN, label, false, &mut value, "") { app.project.settings.insert(key.into(), value); }
                }
            });
        }
    });
    details_section(ui, "Pinned FullApp Version", true, true, &[('\u{e05f}', "Docs", "https://docs.flutterflow.io/")], |ui| {
        ui.label(RichText::new("Pin project to specific version").size(13.0).color(MUTED));
        // The versions come from FlutterFlow's version service; unpinned is the local state.
        egui::ComboBox::from_id_salt("pinned-version").width(284.0).selected_text("Latest Version (Unpinned)").show_ui(ui, |ui| {
            let _ = ui.selectable_label(true, "Latest Version (Unpinned)");
        });
        ui.add_space(4.0);
        ui.label(RichText::new("Upgrading a pinned project can break things. Reverting discards edits made after the upgrade.").size(13.0).color(MUTED));
    });
    details_section(ui, "Initial Page", true, true, &[], |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            ui.vertical(|ui| {
                ui.set_width(COLUMN);
                field(app, ui, "", "Entry Page", F::Special("initial_page"), "");
            });
            if get(&app.project, "auth.enabled", "false") == "true" {
                ui.vertical(|ui| { ui.set_width(COLUMN); saved_field(app, ui, s, "app.logged_in_page"); });
            }
        });
    });
    details_section(ui, "Download Settings", true, true, &[], |ui| {
        switch_row(&mut app.project, ui, "download.dart_fix", "Run \"dart fix\"", false);
        switch_row(&mut app.project, ui, "download.unused_assets", "Download Unused Project Assets", false);
    });
    details_section(ui, "Routing & Deep Linking", true, true, &[('\u{e13c}', "Tutorial", "")], |ui| {
        if switch_row(&mut app.project, ui, "routing.override_transition", "Override Default Transition", false) {
            saved_field(app, ui, s, "routing.transition");
            saved_field(app, ui, s, "routing.transition_ms");
        }
        switch_row(&mut app.project, ui, "routing.observers", "Enable Route Observers", false);
        ui.add_space(6.0);
        ui.label(RichText::new("Links that open your app on the right page, and fall back to the store or your web app when it is not installed.").size(13.0).color(MUTED));
        ui.add_space(4.0);
        let label = "Set up Dynamic Links";
        let galley = ui.painter().layout_no_wrap(label.into(), egui::FontId::proportional(14.0), TEXT);
        let (br, bresp) = ui.allocate_exact_size(vec2(galley.size().x + 50.0, 32.0), egui::Sense::click());
        ui.painter().rect(br, 8, if bresp.hovered() { PANEL2 } else { egui::Color32::TRANSPARENT }, egui::Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
        ui.painter().text(br.left_center() + vec2(22.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e102}'.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), TEXT);
        ui.painter().galley(br.left_center() + vec2(38.0, -galley.size().y / 2.0), galley, TEXT);
        if bresp.clicked() {
            app.schema.settings_sel = crate::settings::SECTIONS.iter().position(|x| x.name == "Setup" && x.group == "DYNAMIC LINKS").unwrap_or(0);
        }
        ui.add_space(12.0);
        ui.label(RichText::new("URL Scheme").size(13.0).color(MUTED));
        ui.horizontal(|ui| {
            let mut scheme = get(&app.project, "routing.scheme", "");
            if ui.add_sized([229.0, 32.0], egui::TextEdit::singleline(&mut scheme).hint_text("myapp")).changed() { app.project.settings.insert("routing.scheme".into(), scheme); }
            ui.label(RichText::new("://").color(MUTED));
            let mut host = get(&app.project, "routing.host", "");
            if ui.add_sized([229.0, 32.0], egui::TextEdit::singleline(&mut host).hint_text("myapp.com")).changed() { app.project.settings.insert("routing.host".into(), host); }
        });
        ui.add_space(12.0);
        egui::Frame::new().stroke(egui::Stroke::new(1.0, BORDER)).corner_radius(10).inner_margin(egui::Margin::symmetric(22, 14)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::CollapsingHeader::new(RichText::new("Advanced Route Settings").font(egui::FontId::new(14.0, crate::render::bold_family())))
                .id_salt("advanced-route-settings").default_open(false).show(ui, |ui| {
                    switch_row(&mut app.project, ui, "routing.auth_default", "Pages Require Authentication by Default", false);
                });
        });
    });
    details_section(ui, "Display Settings", true, true, &[], |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            let mut min = get(&app.project, "display.min_text_scale", "");
            if labelled(ui, COLUMN, "Min Text Scaling Factor", false, &mut min, "") { app.project.settings.insert("display.min_text_scale".into(), min); }
            let mut max = get(&app.project, "display.max_text_scale_factor", "");
            if labelled(ui, COLUMN, "Max Text Scaling Factor", false, &mut max, "") { app.project.settings.insert("display.max_text_scale_factor".into(), max); }
        });
        ui.add_space(14.0);
        switch_row(&mut app.project, ui, "display.persist_text_scale", "Persist Text Scaling Factor", false);
        switch_row(&mut app.project, ui, "app.text_selection", "Enable Text Selection", false);
    });
    details_section(ui, "UI Settings", true, false, &[], |ui| {
        switch_row(&mut app.project, ui, "app.component_preview", "Show Component Preview in Palette", true);
    });
    ui.add_space(12.0);
}

/// "Label" over "▣ Select asset ⌄" (275 wide) and an upload button, as the App Assets capture.
fn asset_row(app: &mut FlowApp, ui: &mut Ui, key: &str, label: &str) {
    ui.label(RichText::new(label).size(13.0).color(MUTED));
    ui.add_space(2.0);
    let current = get(&app.project, key, "");
    let mut selected = current.clone();
    let sources = crate::media::sources(&app.project);
    crate::settings_ui::row(ui, 30.0, |ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let shown = if current.is_empty() { "Select asset".to_string() } else { crate::media::name(&current) };
        let picker = crate::settings_ui::select_box(ui, 275.0, Some('\u{e0f6}'), &shown, current.is_empty());
        egui::Popup::menu(&picker).show(|ui| {
            ui.set_min_width(260.0);
            ui.selectable_value(&mut selected, String::new(), "None");
            for source in &sources { ui.selectable_value(&mut selected, source.clone(), crate::media::name(source)); }
        });
        let (rect, upload) = ui.allocate_exact_size(vec2(18.0, 30.0), egui::Sense::click());
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, '\u{e19e}'.to_string(),
            egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        if upload.on_hover_text("Upload Image").clicked() {
            if let Some(path) = crate::file_dialog::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif", "svg", "bmp"]).pick_file() {
                match crate::media::import_file(&path, &crate::media::storage_dir(app.path.as_deref())) {
                    Ok(source) => {
                        if !app.project.assets.contains(&source) { app.project.assets.push(source.clone()); }
                        selected = source;
                    }
                    Err(error) => app.toast(error),
                }
            }
        }
    });
    if selected != current { app.project.settings.insert(key.into(), selected); }
    // The cards on the capture end 23 below the picker.
    ui.add_space(5.0);
}

fn assets(app: &mut FlowApp, ui: &mut Ui) {
    crate::settings_ui::card(ui, "assets-splash", "Splash", Some(true), "", |_| {}, |ui| {
        ui.add_space(6.0);
        asset_row(app, ui, "assets.splash_image", "Initial Splash Image");
        if get(&app.project, "assets.splash_image", "").is_empty() { return; }
        ui.add_space(12.0);
        ui.columns(2, |cols| {
            let ui = &mut cols[0];
            field(
                app,
                ui,
                "assets.splash_fit",
                "Image Fit",
                F::Choice(&[
                    "Fill",
                    "Contain",
                    "Cover",
                    "Fit Width",
                    "Fit Height",
                    "None",
                    "Scale Down",
                ]),
                "Contain",
            );
            dimension(
                app,
                ui,
                "assets.splash_width",
                "assets.splash_width_unit",
                "Width",
            );
            dimension(
                app,
                ui,
                "assets.splash_height",
                "assets.splash_height_unit",
                "Height",
            );
            field(
                app,
                ui,
                "assets.splash_duration",
                "Min Duration (ms)",
                F::Number,
                settings_visual::DEFAULT_MIN_SPLASH_DURATION,
            );
        });
        ui.columns(3, |cols| {
            field(
                app,
                &mut cols[0],
                "assets.splash_color",
                "Background Color",
                F::Color,
                "#FFFFFF",
            );
            field(
                app,
                &mut cols[1],
                "assets.preloading_color",
                "Pre-loading Color",
                F::Color,
                "#FFFFFF",
            );
            toggle(
                &mut app.project,
                &mut cols[2],
                "assets.splash_disable_web",
                "Disable for Web",
                false,
            );
        });
        let (rect, _) = ui.allocate_exact_size(vec2(120.0, 190.0), egui::Sense::hover());
        ui.painter().rect_filled(
            rect,
            4,
            settings_visual::color(&app.project, "assets.splash_color", "#FFFFFF"),
        );
        let width =
            settings_visual::number(&app.project, "assets.splash_width", 200.0, 1.0, 2000.0);
        let height =
            settings_visual::number(&app.project, "assets.splash_height", 200.0, 1.0, 2000.0);
        let mut size = vec2(
            if get(&app.project, "assets.splash_width_unit", "PX") == "%" {
                rect.width() * width / 100.0
            } else {
                width * 0.3
            },
            if get(&app.project, "assets.splash_height_unit", "PX") == "%" {
                rect.height() * height / 100.0
            } else {
                height * 0.3
            },
        );
        let source = get(&app.project, "assets.splash_image", "");
        let fit_name = get(&app.project, "assets.splash_fit", "Contain");
        if let crate::media::ImageState::Ready(_, dimensions) =
            crate::media::load(ui.ctx(), &source)
        {
            let intrinsic = vec2(dimensions[0] as f32, dimensions[1] as f32) * 0.3;
            let ratio = intrinsic.x / intrinsic.y.max(1.0);
            size = match fit_name.as_str() {
                "Fit Width" => vec2(size.x, size.x / ratio),
                "Fit Height" => vec2(size.y * ratio, size.y),
                "None" => intrinsic,
                "Scale Down" => {
                    intrinsic * (size.x / intrinsic.x).min(size.y / intrinsic.y).min(1.0)
                }
                _ => size,
            };
        }
        let fit = match fit_name.as_str() {
            "Fill" => ImageFit::Fill,
            "Cover" => ImageFit::Cover,
            _ => ImageFit::Contain,
        };
        crate::media::paint(
            &ui.painter().with_clip_rect(rect),
            &source,
            egui::Rect::from_center_size(rect.center(), size),
            fit,
            0.0,
        );
    });
    crate::settings_ui::card(ui, "assets-launcher", "Launcher Icon", Some(true), "", |_| {}, |ui| {
        ui.add_space(6.0);
        asset_row(app, ui, "assets.launcher_icon", "App Launcher Icon");
    });
    crate::settings_ui::card(ui, "assets-adaptive", "Android Adaptive Icon", Some(true),
        "Android 8.0 and later use adaptive icons, made of a background and a foreground layer. Run flutter pub run flutter_launcher_icons:main before running the app for it to appear.", |_| {}, |ui| {
        asset_row(app, ui, "assets.adaptive_icon", "Foreground Icon");
        if get(&app.project, "assets.adaptive_icon", "").is_empty() { return; }
        ui.add_space(12.0);
        ui.columns(2, |cols| {
            field(app, &mut cols[0], "assets.adaptive_background_type", "Background Type", F::Choice(&["Color", "Image"]), "Color");
            if get(&app.project, "assets.adaptive_background_type", "Color") == "Image" {
                settings_visual::asset_picker(app, &mut cols[1], "assets.adaptive_background_image", "Background Image", "");
            } else {
                field(app, &mut cols[1], "assets.adaptive_background", "Background Color", F::Color, "#FFFFFF");
            }
        });
        ui.label("Preview");
        ui.horizontal(|ui| {
            for radius in [8.0, 40.0] {
                let (rect, _) = ui.allocate_exact_size(vec2(80.0, 80.0), egui::Sense::hover());
                let painter = ui.painter().with_clip_rect(ui.clip_rect());
                painter.rect_filled(rect, radius as u8, settings_visual::color(&app.project, "assets.adaptive_background", "#FFFFFF"));
                if get(&app.project, "assets.adaptive_background_type", "Color") == "Image" {
                    crate::media::paint(&painter, &get(&app.project, "assets.adaptive_background_image", ""), rect, ImageFit::Cover, radius);
                }
                crate::media::paint(&painter, &get(&app.project, "assets.adaptive_icon", ""), rect.shrink(16.0), ImageFit::Contain, 0.0);
            }
        });
    });
    crate::settings_ui::card(ui, "assets-error", "Error Image", Some(true), "", |_| {}, |ui| {
        ui.add_space(6.0);
        asset_row(app, ui, "assets.error_image", "Error placeholder image");
    });
}

fn dimension(
    app: &mut FlowApp,
    ui: &mut Ui,
    key: &'static str,
    unit_key: &str,
    label: &'static str,
) {
    ui.horizontal(|ui| {
        ui.label(label);
        let mut unit = get(&app.project, unit_key, "PX");
        ui.selectable_value(&mut unit, "PX".into(), "PX");
        ui.selectable_value(&mut unit, "%".into(), "%");
        if unit != get(&app.project, unit_key, "PX") {
            app.project.settings.insert(unit_key.into(), unit);
        }
    });
    field(app, ui, key, "", F::Number, "200");
}

/// The Nav Bar's responsive visibility: all four sizes unless set (the original's default).
pub fn nav_visibility(p: &Project) -> crate::responsive::Visibility { crate::nav_bar_settings::nav_visibility(p) }

/// The App Bar types the original offers (settings/nav-bar-app-bar.png).
const APP_BAR_TYPES: [&str; 4] = ["Large Header", "Large Header \u{2192} Back Button", "Back Button \u{2192} Center Title", "Back Button \u{2192} Left Title"];

/// A colour value's name as the original shows it: the theme colour it matches, "White",
/// "Black", or the hex itself.
fn color_name(p: &Project, value: &str) -> String {
    let rgb = settings_visual::hex_color(value, egui::Color32::TRANSPARENT);
    if let Some(theme) = p.theme.colors.iter().find(|c| c.light[0] == rgb.r() && c.light[1] == rgb.g() && c.light[2] == rgb.b()) {
        let mut name = theme.name.clone();
        if let Some(first) = name.get_mut(0..1) { first.make_ascii_uppercase(); }
        return name;
    }
    match value.trim_start_matches('#').to_ascii_uppercase().as_str() {
        "FFFFFF" | "FFFFFFFF" => "White".into(),
        "000000" | "FF000000" => "Black".into(),
        _ => value.to_string(),
    }
}

/// A field showing a swatch and the colour's name; the hex is edited in its menu.
fn named_color(app: &mut FlowApp, ui: &mut Ui, key: &str, label: &str, default: &str) {
    ui.label(RichText::new(label).size(13.0).color(MUTED));
    ui.add_space(2.0);
    let value = get(&app.project, key, default);
    let name = color_name(&app.project, &value);
    let swatch = settings_visual::hex_color(&value, egui::Color32::WHITE);
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 30.0), egui::Sense::click());
    ui.painter().rect(rect, 6, egui::Color32::TRANSPARENT, egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), egui::StrokeKind::Inside);
    let chip = egui::Rect::from_center_size(rect.left_center() + vec2(16.0, 0.0), vec2(15.0, 15.0));
    ui.painter().rect(chip, 3, swatch, egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), egui::StrokeKind::Inside);
    ui.painter().text(rect.left_center() + vec2(32.0, 0.0), egui::Align2::LEFT_CENTER, &name, egui::FontId::proportional(14.0), TEXT);
    egui::Popup::menu(&response).show(|ui| {
        let mut hex = get(&app.project, key, default);
        ui.label(RichText::new("Hex").size(12.0).color(MUTED));
        if ui.add(egui::TextEdit::singleline(&mut hex).desired_width(140.0)).changed() { app.project.settings.insert(key.into(), hex); }
    });
}

/// A number field with the original's "PX %" unit chips (App Bar height).
fn unit_number(app: &mut FlowApp, ui: &mut Ui, key: &str, unit_key: &str, label: &str, default: &str, hint: &str) {
    let mut unit = get(&app.project, unit_key, "PX");
    crate::settings_ui::row(ui, 16.0, |ui| {
        ui.label(RichText::new(label).size(13.0).color(MUTED));
        if !unit_key.is_empty() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for option in ["%", "PX"] {
                    let on = unit == option;
                    let galley = ui.painter().layout_no_wrap(option.into(), crate::settings_ui::bold(11.0), if on { TEXT } else { MUTED });
                    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 10.0, 16.0), egui::Sense::click());
                    if on { ui.painter().rect_filled(rect, 3, PANEL2); }
                    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, if on { TEXT } else { MUTED });
                    if response.clicked() { unit = option.into(); }
                }
            });
        }
    });
    if !unit_key.is_empty() && unit != get(&app.project, unit_key, "PX") { app.project.settings.insert(unit_key.into(), unit); }
    ui.add_space(2.0);
    let mut value = get(&app.project, key, default);
    if ui.add_sized([ui.available_width(), 30.0], egui::TextEdit::singleline(&mut value).hint_text(hint).vertical_align(egui::Align::Center)).changed() {
        app.project.settings.insert(key.into(), value);
    }
}

/// A list field (Default Icon, Font Family, Theme Text Style).
fn list_field(app: &mut FlowApp, ui: &mut Ui, key: &str, label: &str, default: &str, options: &[(&str, &str)], glyph: Option<char>) {
    ui.label(RichText::new(label).size(13.0).color(MUTED));
    ui.add_space(2.0);
    let mut value = get(&app.project, key, default);
    let shown = options.iter().find(|(stored, _)| *stored == value).map(|(_, shown)| *shown).unwrap_or(value.as_str()).to_string();
    let text = match glyph { Some(g) => format!("{g}  {shown}"), None => shown };
    egui::ComboBox::from_id_salt(key).width(ui.available_width() - 8.0).selected_text(text).show_ui(ui, |ui| {
        for (stored, shown) in options { ui.selectable_value(&mut value, stored.to_string(), *shown); }
    });
    if value != get(&app.project, key, default) { app.project.settings.insert(key.into(), value); }
}

/// One App Bar type with its small preview; the selected one is outlined and ticked.
fn app_bar_type(ui: &mut Ui, name: &str, selected: bool) -> egui::Response {
    let tall = name == APP_BAR_TYPES[1];
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, if tall { 98.0 } else { 74.0 }), egui::Sense::click());
    let painter = ui.painter();
    painter.rect(rect, 8, if selected { ACCENT.gamma_multiply(0.06) } else { egui::Color32::TRANSPARENT },
        egui::Stroke::new(if selected { 1.5 } else { 1.0 }, if selected { ACCENT_HI } else { crate::settings_ui::CARD_BORDER }), egui::StrokeKind::Inside);
    painter.text(rect.left_top() + vec2(11.0, 18.0), egui::Align2::LEFT_CENTER, name, egui::FontId::proportional(12.5), if selected { TEXT } else { MUTED });
    let lucide = |size| egui::FontId::new(size, egui::FontFamily::Name("lucide-light".into()));
    if selected { painter.text(egui::pos2(rect.right() - 18.0, rect.top() + 18.0), egui::Align2::CENTER_CENTER, '\u{e06c}'.to_string(), lucide(12.0), TEXT); }
    let bar = egui::Rect::from_min_max(rect.left_top() + vec2(11.0, 33.0), egui::pos2(rect.right() - 11.0, rect.bottom() - if tall { 11.0 } else { 10.0 }));
    painter.rect_filled(bar, 3, ACCENT);
    let white = egui::Color32::WHITE;
    let title = egui::FontId::new(12.0, crate::render::bold_family());
    if name == APP_BAR_TYPES[0] {
        painter.text(bar.left_center() + vec2(9.0, 0.0), egui::Align2::LEFT_CENTER, "Page Title", title, white);
    } else if tall {
        painter.text(bar.left_top() + vec2(15.0, 13.0), egui::Align2::CENTER_CENTER, '\u{e048}'.to_string(), lucide(12.0), white);
        painter.text(bar.left_top() + vec2(28.0, 13.0), egui::Align2::LEFT_CENTER, "Back", egui::FontId::new(9.0, crate::render::bold_family()), white);
        painter.text(bar.left_bottom() + vec2(13.0, -14.0), egui::Align2::LEFT_CENTER, "Page Title", title, white);
    } else {
        painter.text(bar.left_center() + vec2(15.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e048}'.to_string(), lucide(12.0), white);
        if name == APP_BAR_TYPES[2] { painter.text(bar.center(), egui::Align2::CENTER_CENTER, "Page Title", title, white); }
        else { painter.text(bar.left_center() + vec2(40.0, 0.0), egui::Align2::LEFT_CENTER, "Page Title", title, white); }
    }
    response
}

/// The four device buttons beside "Responsive Visibility" (32×32, outlined).
fn device_buttons(ui: &mut Ui, visibility: &mut crate::responsive::Visibility) {
    ui.spacing_mut().item_spacing.x = 7.0;
    for (glyph, tip, value) in [('\u{e163}', "Mobile", &mut visibility.mobile), ('\u{e17e}', "Tablet", &mut visibility.tablet),
        ('\u{e1cd}', "Tablet Landscape", &mut visibility.tablet_landscape), ('\u{e11d}', "Desktop", &mut visibility.desktop)] {
        let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), egui::Sense::click());
        ui.painter().rect(rect, 7, if *value { PANEL2 } else { egui::Color32::TRANSPARENT }, egui::Stroke::new(1.0, crate::settings_ui::FIELD_BORDER), egui::StrokeKind::Inside);
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, glyph.to_string(), egui::FontId::new(14.0, egui::FontFamily::Name("lucide-light".into())), if *value { TEXT } else { MUTED });
        if response.on_hover_text(tip).clicked() { *value = !*value; }
    }
}

fn app_bar_visibility(p: &Project) -> crate::responsive::Visibility {
    serde_json::from_str(&get(p, "appbar.visibility", "")).unwrap_or(crate::responsive::Visibility { mobile: true, tablet: true, tablet_landscape: true, desktop: true })
}

fn app_bar_settings(app: &mut FlowApp, ui: &mut Ui) {
    crate::settings_ui::row(ui, 32.0, |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.label(RichText::new("Add App Bar on new pages").size(14.0).color(MUTED));
        crate::settings_ui::info(ui, "New pages start with an App Bar.");
        let mut show = get(&app.project, "appbar.show", "true") == "true";
        if crate::settings_ui::switch(ui, &mut show, "Add App Bar on new pages").changed() {
            app.project.settings.insert("appbar.show".into(), show.to_string());
        }
        ui.add_space(40.0);
        ui.label(RichText::new("Responsive Visibility").size(14.0).color(MUTED));
        ui.add_space(4.0);
        let mut visibility = app_bar_visibility(&app.project);
        device_buttons(ui, &mut visibility);
        if visibility != app_bar_visibility(&app.project) {
            app.project.settings.insert("appbar.visibility".into(), serde_json::to_string(&visibility).unwrap());
        }
    });
    ui.add_space(12.0);
    crate::settings_ui::card(ui, "appbar-styling", "Styling", Some(true), "The default type and styling for your App Bar. You can override it on any page in the UI builder.", |_| {}, |ui| {
        crate::settings_ui::caps(ui, "TYPE");
        ui.add_space(4.0);
        let current = get(&app.project, "appbar.type", APP_BAR_TYPES[0]);
        let mut chosen = None;
        crate::settings_ui::columns(ui, 4, |cols| {
            for (col, name) in APP_BAR_TYPES.iter().enumerate() {
                if app_bar_type(&mut cols[col], name, current == *name).clicked() { chosen = Some(*name); }
            }
        });
        if let Some(name) = chosen {
            app.project.settings.insert("appbar.type".into(), name.into());
            app.project.settings.insert("appbar.center_title".into(), (name == APP_BAR_TYPES[2]).to_string());
        }
        for (caps, row) in [("STYLE", 0), ("ICON", 1), ("TEXT", 2)] {
            ui.add_space(22.0);
            crate::settings_ui::caps(ui, caps);
            ui.add_space(4.0);
            crate::settings_ui::columns(ui, 4, |cols| match row {
                0 => {
                    unit_number(app, &mut cols[0], "appbar.height", "appbar.height_unit", "Height", "", "");
                    unit_number(app, &mut cols[1], "appbar.elevation", "", "Elevation", "2.0", "");
                    named_color(app, &mut cols[2], "appbar.background", "Background Color", "#4B39EF");
                }
                1 => {
                    list_field(app, &mut cols[0], "appbar.back", "Default Icon", "Arrow", &[("Arrow", "Arrow Back Rounded"), ("Chevron", "Chevron Left Rounded"), ("Hidden", "None")], Some('\u{2190}'));
                    unit_number(app, &mut cols[1], "appbar.icon_size", "", "Icon Size", "30.0", "");
                    named_color(app, &mut cols[2], "appbar.icon_color", "Icon Color", "#FFFFFF");
                }
                _ => {
                    list_field(app, &mut cols[0], "appbar.font_family", "Font Family", "Primary Family", &[("Primary Family", "Primary Family"), ("Secondary Family", "Secondary Family")], None);
                    unit_number(app, &mut cols[1], "appbar.title_size", "", "Font Size", "22.0", "");
                    named_color(app, &mut cols[2], "appbar.title_color", "Text Color", "#FFFFFF");
                    let styles: Vec<String> = app.project.theme.styles.iter().map(|s| s.name.clone()).collect();
                    let options: Vec<(&str, &str)> = styles.iter().map(|s| (s.as_str(), s.as_str())).collect();
                    list_field(app, &mut cols[3], "appbar.text_style", "Theme Text Style", "Headline Medium", &options, None);
                }
            });
        }
        ui.add_space(4.0);
    });
}

/// "Title ⌄" heading of the Nav Bar & App Bar page; folds what follows.
fn bar_heading(ui: &mut Ui, id: &str, title: &str) -> bool {
    let key = ui.make_persistent_id(("bar-heading", id));
    let mut open = ui.data(|d| d.get_temp::<bool>(key).unwrap_or(true));
    crate::settings_ui::row(ui, 22.0, |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let title = ui.add(egui::Label::new(RichText::new(title).font(crate::settings_ui::bold(15.0)).color(TEXT)).sense(egui::Sense::click()));
        let (rect, chevron) = ui.allocate_exact_size(vec2(12.0, 20.0), egui::Sense::click());
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT }.to_string(),
            egui::FontId::new(12.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        if title.clicked() || chevron.clicked() { open = !open; ui.data_mut(|d| d.insert_temp(key, open)); }
    });
    open
}

/// The nav bar component contract (App pool strings): an Integer `selectedIndex`, non-nullable; an
/// Action `onItemTapped` taking exactly one non-nullable Integer; no other required parameter and
/// no required child slot. Each problem is one of the original's messages.
pub fn nav_bar_contract(c: &Component) -> Vec<String> {
    let params = &c.root.inspector.component_parameters;
    let mut problems = Vec::new();
    match params.iter().find(|v| v.name == "selectedIndex") {
        None => problems.push("missing parameter `selectedIndex`".to_string()),
        Some(v) => {
            if v.ty != VarType::Integer || v.is_list { problems.push("parameter `selectedIndex` must be Integer".into()); }
            if !v.required { problems.push("parameter `selectedIndex` must be non-nullable".into()); }
        }
    }
    match params.iter().find(|v| v.name == "onItemTapped") {
        None => problems.push("missing parameter `onItemTapped`".to_string()),
        Some(v) if v.ty != VarType::Action => problems.push("parameter `onItemTapped` must be an Action".into()),
        Some(v) => {
            if !v.required { problems.push("parameter `onItemTapped` must be non-nullable".into()); }
            match v.action_args.as_slice() {
                [arg] => {
                    if arg.ty != VarType::Integer || arg.is_list { problems.push("parameter `onItemTapped`'s argument must be Integer".into()); }
                    if !arg.required { problems.push("parameter `onItemTapped`'s argument must be non-nullable".into()); }
                }
                _ => problems.push("parameter `onItemTapped` must take exactly one Integer argument".into()),
            }
        }
    }
    let extra: Vec<&str> = params.iter()
        .filter(|v| v.required && v.ty != VarType::ChildWidget && !matches!(v.name.as_str(), "selectedIndex" | "onItemTapped"))
        .map(|v| v.name.as_str()).collect();
    if !extra.is_empty() { problems.push(format!("extra required parameters not allowed: {}", extra.join(", "))); }
    let slots: Vec<&str> = params.iter().filter(|v| v.required && v.ty == VarType::ChildWidget).map(|v| v.name.as_str()).collect();
    if !slots.is_empty() { problems.push(format!("required child slots not allowed: {}", slots.join(", "))); }
    problems
}

/// The chosen nav bar component when the style is "Custom Nav Bar Component" and it satisfies the
/// contract.
pub fn nav_bar_component(project: &Project) -> Option<&Component> {
    if get(project, "navbar.style", "Flutter Default Nav Bar") != "Custom Nav Bar Component" { return None; }
    let id: u64 = get(project, "navbar.component", "").parse().ok()?;
    project.components.iter().find(|c| c.id == id).filter(|c| nav_bar_contract(c).is_empty())
}

/// "Create Nav Bar Component": one tab per Nav Bar page with its icon and label, `selectedIndex`
/// colouring the current tab and each tab calling `onItemTapped` with its index. The component's
/// name and the tab layout are estimated (the original's generated tree isn't captured).
pub fn create_nav_bar_component(project: &mut Project) -> Result<u64, String> {
    use crate::bindings::{Binding, Input, Source};
    let pages: Vec<(String, String)> = settings_visual::nav_pages(project).iter()
        .filter_map(|p| p.nav_item.as_ref().map(|i| (i.icon.clone(), i.label.clone()))).collect();
    if pages.is_empty() { return Err("no Nav Bar pages".into()); }
    let id = new_id();
    let mut name = "NavBar".to_string();
    let mut n = 1;
    while project.components.iter().any(|c| c.name == name) { n += 1; name = format!("NavBar{n}"); }
    let selected = settings_visual::color(project, "navbar.selected", "#4B39EF").to_srgba_unmultiplied();
    let unselected = settings_visual::color(project, "navbar.unselected", "#57636C").to_srgba_unmultiplied();
    let hex = |c: [u8; 4]| format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]);
    let tint = |i: usize| {
        let mut parameter = Binding::new(Source::ComponentParameter, "selectedIndex");
        parameter.page = Some(id);
        let mut comparison = Binding::new(Source::CustomExpression, "__comparison");
        comparison.args.insert("left".into(), Input { ty: VarType::Integer, value: "0".into(), variable: Some(Box::new(parameter)) });
        comparison.args.insert("operator".into(), Input::literal(VarType::String, "=="));
        comparison.args.insert("right".into(), Input::literal(VarType::Integer, i.to_string()));
        let mut conditional = Binding::new(Source::Conditional, "Conditional Value");
        conditional.ty = Some(VarType::Color);
        conditional.args.insert("if0".into(), Input { ty: VarType::Boolean, value: "false".into(), variable: Some(Box::new(comparison)) });
        conditional.args.insert("then0".into(), Input::literal(VarType::Color, hex(selected)));
        conditional.args.insert("else".into(), Input::literal(VarType::Color, hex(unselected)));
        conditional
    };
    let tabs: Vec<Node> = pages.iter().enumerate().map(|(i, (icon, label))| {
        let mut call = crate::actions::new_call(crate::actions::def("execute_callback").expect("execute_callback"));
        call.params.insert("name".into(), "onItemTapped".into());
        call.params.insert("arg:index".into(), i.to_string());
        let mut icon_node = Node::new(Kind::Icon).with(|p| { *p.icon_mut() = icon.clone(); *p.icon_size_mut() = 24.0; });
        icon_node.props.bindings.insert("color".into(), tint(i));
        let mut text = Node::new(Kind::Text).with(|p| { *p.text_mut() = label.clone(); *p.style_mut() = "Label Small".into(); *p.font_size_mut() = 12.0; });
        text.props.bindings.insert("color".into(), tint(i));
        // round17/navbar-tab-column.png: padding 12 / 8, not expanded, minimum size, centred.
        let mut tab = Node::new(Kind::Column).with(|p| { p.flex = 0; p.padding = [12.0, 8.0, 12.0, 8.0]; *p.main_axis_mut() = MainAxis::Center; *p.cross_axis_mut() = CrossAxis::Center; }).kids(vec![icon_node, text]);
        tab.inspector.widget_fields.insert("mainAxisSize".into(), crate::bindings::Input::literal(VarType::String, "min"));
        tab.on_tap(Action::Do(call))
    }).collect();
    // round17/navbar-row.png: the Row spaces its tabs around, centred.
    let row = Node::new(Kind::Row).with(|p| { *p.main_axis_mut() = MainAxis::SpaceAround; *p.cross_axis_mut() = CrossAxis::Center; }).kids(tabs);
    let root = Node::new(Kind::Container).with(|p| { *p.fill_mut() = ColorRef::theme("Secondary Background"); p.width_mode = SizeMode::Fill; p.height_mode = SizeMode::Auto; }).kids(vec![row]);
    let mut component = Component { id, name, root };
    let mut index = Variable::new("selectedIndex", VarType::Integer, "0");
    index.required = true;
    let mut tapped = Variable::new("onItemTapped", VarType::Action, "");
    tapped.required = true;
    let mut arg = Variable::new("index", VarType::Integer, "");
    arg.required = true;
    tapped.action_args.push(arg);
    component.root.inspector.component_parameters = vec![index, tapped];
    let problems = nav_bar_contract(&component);
    if !problems.is_empty() { return Err(problems.join(", ")); }
    project.components.push(component);
    project.settings.insert("navbar.component".into(), id.to_string());
    Ok(id)
}

/// The "Custom Nav Bar Component" block of the nav bar Layout card (App pool strings).
fn nav_component_section(app: &mut FlowApp, ui: &mut Ui) {
    ui.add_space(6.0);
    ui.label(RichText::new("Nav Bar Component").color(MUTED).size(12.0));
    let chosen: Option<u64> = get(&app.project, "navbar.component", "").parse().ok();
    let current = chosen.and_then(|id| app.project.components.iter().find(|c| c.id == id))
        .map(|c| (c.id, c.name.clone(), nav_bar_contract(c)));
    let shown = current.as_ref().map(|c| c.1.clone()).unwrap_or_else(|| "Choose a component".into());
    let search_id = ui.id().with("nav-component-search");
    let mut picked = None;
    egui::ComboBox::from_id_salt("nav-bar-component").width(ui.available_width()).selected_text(shown).show_ui(ui, |ui| {
        let mut query: String = ui.data(|d| d.get_temp(search_id)).unwrap_or_default();
        if ui.add(egui::TextEdit::singleline(&mut query).hint_text("Search components...")).changed() {
            ui.data_mut(|d| d.insert_temp(search_id, query.clone()));
        }
        if app.project.components.is_empty() {
            note(ui, "No components available");
            return;
        }
        let needle = query.to_lowercase();
        let matching: Vec<_> = app.project.components.iter().filter(|c| c.name.to_lowercase().contains(&needle)).collect();
        if matching.is_empty() { note(ui, "No matching components"); }
        for c in matching {
            if ui.selectable_label(chosen == Some(c.id), &c.name).clicked() { picked = Some(c.id); }
        }
    });
    if let Some(id) = picked { app.project.settings.insert("navbar.component".into(), id.to_string()); }
    match (chosen, &current) {
        (None, _) => note(ui, "Pick a compatible component, or create one pre-wired to your Nav Bar pages."),
        (Some(_), None) => note(ui, "The selected component no longer exists. Pick another."),
        (Some(_), Some((_, _, problems))) => {
            if !problems.is_empty() {
                ui.add(egui::Label::new(RichText::new(format!("The selected component does not satisfy the nav bar contract: {}", problems.join(", "))).color(egui::Color32::from_rgb(0xFF, 0x59, 0x63)).size(12.0)).wrap());
            }
        }
    }
    ui.add_space(4.0);
    match current.as_ref().map(|c| c.0) {
        None => {
            let create = primary(ui, "+ Create Nav Bar Component")
                .on_hover_text("Creates a component with one tab per Nav Bar page, using each page's icon and label, with selectedIndex and onItemTapped already wired.");
            if create.clicked() {
                if let Err(error) = create_nav_bar_component(&mut app.project) {
                    app.toast(format!("Could not create a nav bar component: {error}"));
                }
            }
        }
        Some(id) => {
            if ui.add(egui::Button::new(RichText::new("✎  Edit Component").color(crate::app::TEXT)).min_size(vec2(0.0, 32.0))).clicked() {
                app.editing = Editing::Component(id);
                app.left = LeftTab::Pages;
            }
            ui.add_space(14.0);
            ui.label(RichText::new("CONTAINER STYLING").size(12.0).color(MUTED).strong());
            note(ui, "Margin, padding, background, and border radius around the component. The component floats over the page body at runtime.");
            for (key, label) in [("navbar.component_margin", "Margin"), ("navbar.component_padding", "Padding")] {
                ui.label(RichText::new(label).color(MUTED).size(12.0));
                let mut sides = nav_component_sides(&app.project, key);
                let before = sides;
                ui.horizontal(|ui| {
                    for (i, side) in ["L", "T", "R", "B"].iter().enumerate() {
                        ui.label(RichText::new(*side).color(MUTED).size(11.0));
                        ui.add(egui::DragValue::new(&mut sides[i]).range(0.0..=200.0).speed(0.5));
                    }
                });
                if sides != before {
                    app.project.settings.insert(key.into(), sides.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(","));
                }
            }
            ui.columns(2, |cols| {
                field(app, &mut cols[0], "navbar.component_background", "Background Color", F::Color, "");
                field(app, &mut cols[1], "navbar.component_radius", "Border Radius", F::Number, "");
            });
        }
    }
}

/// Margin or padding around the nav bar component: start, top, end, bottom.
pub fn nav_component_sides(project: &Project, key: &str) -> [f32; 4] {
    let mut sides = [0.0; 4];
    for (i, v) in get(project, key, "").split(',').take(4).enumerate() {
        sides[i] = v.trim().parse::<f32>().ok().filter(|v| v.is_finite()).unwrap_or(0.0);
    }
    sides
}

/// The "Pages" card: the pages the Nav Bar shows, added from a chooser and reordered by dragging.
fn nav_pages_card(app: &mut FlowApp, ui: &mut Ui, custom: bool) {
    let about = if custom {
        "Add and reorder the pages the Nav Bar switches between. Tab icons and labels are defined in the Nav Bar component."
    } else {
        "Add, reorder, and customize the pages shown in the Nav Bar."
    };
    crate::settings_ui::card(ui, "nav-pages", "Pages", Some(true), about, |_| {}, |ui| {
        let pages = settings_visual::nav_pages(&app.project);
        let mut order: Vec<u64> = pages.iter().map(|p| p.id).collect();
        let rows: Vec<(u64, String)> = pages.iter().map(|p| (p.id, p.name.clone())).collect();
        if order.len() < 2 {
            egui::Frame::new().fill(egui::Color32::from_rgb(0x2E, 0x22, 0x10)).stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0x6B, 0x4A, 0x17)))
                .corner_radius(6).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                    ui.label(RichText::new("⚠  Add at least two pages to display the Nav Bar.").color(crate::app::TEXT).size(13.0));
                });
            ui.add_space(8.0);
        }
        let chosen_id = ui.id().with("nav-page-choice");
        let mut chosen: Option<u64> = ui.data(|d| d.get_temp(chosen_id)).flatten();
        let candidates: Vec<(u64, String)> = app.project.pages.iter().filter(|p| p.nav_item.is_none()).map(|p| (p.id, p.name.clone())).collect();
        ui.horizontal(|ui| {
            let shown = chosen.and_then(|id| candidates.iter().find(|c| c.0 == id)).map(|c| c.1.clone()).unwrap_or_else(|| "Choose a page to add".into());
            egui::ComboBox::from_id_salt("nav-page-add").width(400.0).selected_text(RichText::new(format!("🔍  {shown}")).color(MUTED)).show_ui(ui, |ui| {
                for (id, name) in &candidates {
                    if ui.selectable_label(chosen == Some(*id), name).clicked() { chosen = Some(*id); }
                }
            });
            if ui.add_enabled(chosen.is_some(), egui::Button::new("+  Add Page")).clicked() {
                if let Some(page) = chosen.and_then(|id| app.project.pages.iter_mut().find(|p| p.id == id)) {
                    page.nav_item = Some(NavItem { label: page.name.clone(), icon: "home".into() });
                    order.push(page.id);
                }
                chosen = None;
            }
        });
        ui.data_mut(|d| d.insert_temp(chosen_id, chosen));
        ui.add_space(8.0);
        let mut remove = None;
        let mut open = None;
        for (id, name) in rows {
            ui.dnd_drag_source(egui::Id::new(("nav-order", id)), id, |ui| {
                egui::Frame::new().stroke(egui::Stroke::new(1.0, BORDER)).corner_radius(6).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        grip(ui);
                        page_mark(ui);
                        ui.label(RichText::new(&name).color(crate::app::TEXT).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if !custom && ui.add(egui::Button::new(crate::right::lucide_text(crate::app::LUCIDE_CHEVRON_RIGHT, 13.0).color(MUTED)).frame(false)).on_hover_text("Open page").clicked() { open = Some(id); }
                            if ui.add(egui::Button::new(crate::right::lucide_text(crate::app::LUCIDE_TRASH, 13.0).color(MUTED)).frame(false)).on_hover_text("Remove from Nav Bar").clicked() { remove = Some(id); }
                        });
                    });
                });
            })
            .response
            .dnd_release_payload::<u64>()
            .map(|source| {
                if let (Some(from), Some(to)) = (order.iter().position(|i| *i == *source), order.iter().position(|i| *i == id)) {
                    let moved = order.remove(from);
                    order.insert(to, moved);
                }
            });
            ui.add_space(6.0);
        }
        if let Some(id) = remove {
            if let Some(page) = app.project.pages.iter_mut().find(|p| p.id == id) { page.nav_item = None; }
            order.retain(|i| *i != id);
        }
        if !order.is_empty() {
            app.project.settings.insert("navbar.order".into(), serde_json::to_string(&order).unwrap());
        }
        if let Some(id) = open {
            app.editing = Editing::Page(id);
            app.left = LeftTab::Pages;
        }
    });
}

fn bars(app: &mut FlowApp, ui: &mut Ui) {
    let nav_open = bar_heading(ui, "nav-bar", "Nav Bar");
    if nav_open {
        crate::settings_ui::row(ui, 26.0, |ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            ui.label(RichText::new("Show Nav Bar").size(14.0).color(MUTED));
            crate::settings_ui::switch(ui, &mut app.project.show_nav_bar, "Show Nav Bar");
            if app.project.show_nav_bar {
                ui.add_space(40.0);
                ui.label(RichText::new("Responsive Visibility").size(14.0).color(MUTED));
                let mut visibility = nav_visibility(&app.project);
                device_buttons(ui, &mut visibility);
                if visibility != nav_visibility(&app.project) {
                    app.project.settings.insert("navbar.visibility".into(), serde_json::to_string(&visibility).unwrap());
                }
            }
        });
    }
    let enough_pages = settings_visual::nav_pages(&app.project).len() >= 2;
    let custom = get(&app.project, "navbar.style", "") == "Custom Nav Bar Component";
    if nav_open && app.project.show_nav_bar && enough_pages {
        ui.add_space(8.0);
        crate::settings_ui::card(ui, "nav-layout", "Layout", Some(true), "", |_| {}, |ui| {
            ui.columns(2, |cols| {
                let ui = &mut cols[0];
                field(
                    app,
                    ui,
                    "navbar.style",
                    "Nav Bar Style",
                    F::Choice(&[
                        "Flutter Default Nav Bar",
                        "Google Nav Bar",
                        "Floating Nav Bar",
                        "Custom Nav Bar Component",
                    ]),
                    "Flutter Default Nav Bar",
                );
                if custom {
                    nav_component_section(app, ui);
                }
                cols[1].label("Preview");
                if custom && nav_bar_component(&app.project).is_none() {
                    egui::Frame::new().fill(crate::app::PANEL2).corner_radius(6).inner_margin(egui::Margin::symmetric(16, 10)).show(&mut cols[1], |ui| {
                        ui.add(egui::Label::new(RichText::new("No nav bar component selected. Pick one in App Settings → Nav Bar.").color(MUTED).size(13.0)).wrap());
                    });
                } else {
                    nav_bar_preview(&app.project, &mut cols[1]);
                }
            });
        });
    }
    if nav_open && app.project.show_nav_bar {
        nav_pages_card(app, ui, custom);
    }
    if nav_open && app.project.show_nav_bar && enough_pages && !custom {
        crate::settings_ui::card(ui, "nav-styling", "Styling", Some(true), "", |_| {}, |ui| {
            let style = get(&app.project, "navbar.style", "Flutter Default Nav Bar");
            let standard = matches!(style.as_str(), "Flutter Default Nav Bar" | "Material 3");
            if standard {
                let legacy_labels = get(&app.project, "navbar.labels", "false") == "true";
                toggle(
                    &mut app.project,
                    ui,
                    "navbar.labels_selected",
                    "Show Labels (Selected)",
                    legacy_labels,
                );
                toggle(
                    &mut app.project,
                    ui,
                    "navbar.labels_unselected",
                    "Show Labels (Unselected)",
                    legacy_labels,
                );
            }
            ui.columns(3, |cols| {
                field(
                    app,
                    &mut cols[0],
                    "navbar.background",
                    "Nav Bar Color",
                    F::Color,
                    "Primary Background",
                );
                field(
                    app,
                    &mut cols[1],
                    "navbar.selected",
                    if standard {
                        "Selected Icon Color"
                    } else {
                        "Selected Icon & Text Color"
                    },
                    F::Color,
                    "Primary",
                );
                field(
                    app,
                    &mut cols[2],
                    "navbar.unselected",
                    if standard {
                        "Unselected Icon Color"
                    } else {
                        "Unselected Icon & Text Color"
                    },
                    F::Color,
                    "Secondary Text",
                );
            });
            if !standard {
                field(
                    app,
                    ui,
                    "navbar.indicator",
                    "Selected Background Color",
                    F::Color,
                    "#E8E4FF",
                );
                if style == "Google Nav Bar" {
                    field(
                        app,
                        ui,
                        "navbar.border_width",
                        "Border Width",
                        F::Number,
                        "2",
                    );
                    field(
                        app,
                        ui,
                        "navbar.button_radius",
                        "Border Radius",
                        F::Number,
                        "10",
                    );
                    field(
                        app,
                        ui,
                        "navbar.border",
                        "Border Color",
                        F::Color,
                        "#EEEEEE",
                    );
                    toggle(
                        &mut app.project,
                        ui,
                        "navbar.unselected_border",
                        "Show Unselected Border",
                        true,
                    );
                    field(
                        app,
                        ui,
                        "navbar.alignment",
                        "Nav Button Alignment",
                        F::Choice(&[
                            "Start",
                            "Center",
                            "End",
                            "Space Between",
                            "Space Around",
                            "Space Evenly",
                        ]),
                        "Space Between",
                    );
                    field(
                        app,
                        ui,
                        "navbar.gap",
                        "Gap Between Icon and Text",
                        F::Number,
                        "8",
                    );
                    field(
                        app,
                        ui,
                        "navbar.animation_ms",
                        "Animation Duration (ms)",
                        F::Number,
                        "50",
                    );
                    toggle(
                        &mut app.project,
                        ui,
                        "navbar.haptic",
                        "Haptic Feedback",
                        false,
                    );
                } else {
                    field(app, ui, "navbar.width", "Width", F::Number, "");
                    field(app, ui, "navbar.radius", "Border Radius", F::Number, "22");
                    field(app, ui, "navbar.elevation", "Elevation", F::Number, "0");
                    field(
                        app,
                        ui,
                        "navbar.button_radius",
                        "Button Border Radius",
                        F::Number,
                        "16",
                    );
                }
                field(
                    app,
                    ui,
                    "navbar.button_padding",
                    "Nav Button Padding",
                    F::Number,
                    "8",
                );
                field(
                    app,
                    ui,
                    "navbar.button_margin",
                    "Nav Button Margin",
                    F::Number,
                    "8",
                );
            }
        });
    }
    ui.add_space(10.0);
    let r = ui.available_rect_before_wrap();
    ui.painter().line_segment([egui::pos2(r.left() - 20.0, r.top()), egui::pos2(r.right() + 20.0, r.top())], egui::Stroke::new(1.0, crate::settings_ui::CARD_BORDER));
    ui.add_space(12.0);
    if bar_heading(ui, "app-bar", "App Bar") {
        app_bar_settings(app, ui);
    }
}

/// The Layout card's Preview: the nav bar alone (or the chosen component) in a rounded box.
fn nav_bar_preview(p: &Project, ui: &mut Ui) {
    let pages = settings_visual::nav_pages(p);
    let Some(first) = pages.first().map(|pg| pg.id) else { return };
    let width = ui.available_width().min(358.0);
    if let Some(component) = nav_bar_component(p) {
        let mut runtime = crate::render::Runtime::default();
        runtime.constants.insert(format!("component.{}.parameter.selectedIndex", component.id), "0".into());
        let probe = crate::render::Renderer::new(p, &runtime, ui.painter().clone(), false, 1.0, false, 0.0).size(&component.root, width, 240.0);
        let (rect, _) = ui.allocate_exact_size(vec2(width, probe.y.max(40.0)), egui::Sense::hover());
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        painter.rect_filled(rect, 8, egui::Color32::WHITE);
        let mut r = crate::render::Renderer::new(p, &runtime, painter, false, 1.0, false, 0.0);
        r.draw(&component.root, rect, 0);
        return;
    }
    let (rect, _) = ui.allocate_exact_size(vec2(width, 56.0), egui::Sense::hover());
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.rect_filled(rect, 8, settings_visual::color(p, "navbar.background", "Primary Background"));
    settings_visual::paint_nav(&painter, rect, p, first, 1.0);
}

/// The Pages rows' drag handle (two columns of three dots).
fn grip(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(10.0, 16.0), egui::Sense::hover());
    for row in 0..3 {
        for col in 0..2 {
            ui.painter().circle_filled(rect.min + vec2(3.0 + col as f32 * 4.0, 4.0 + row as f32 * 4.0), 1.1, MUTED);
        }
    }
}

/// The Pages rows' page mark (a page outline with two lines).
fn page_mark(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(14.0, 16.0), egui::Sense::hover());
    let page = egui::Rect::from_center_size(rect.center(), vec2(11.0, 13.0));
    ui.painter().rect_stroke(page, 2, egui::Stroke::new(1.2, MUTED), egui::StrokeKind::Inside);
    for i in 0..2 {
        let y = page.top() + 4.5 + i as f32 * 3.5;
        ui.painter().line_segment([egui::pos2(page.left() + 3.0, y), egui::pos2(page.right() - 3.0, y)], egui::Stroke::new(1.0, MUTED));
    }
}

fn page_preview(p: &Project, ui: &mut Ui, page: u64) {
    let Some(page) = p.page(page) else {
        return;
    };
    let scale = (ui.available_width() / 402.0).min(0.75);
    let (rect, _) = ui.allocate_exact_size(vec2(402.0, 640.0) * scale, egui::Sense::hover());
    crate::screen::draw_screen(
        &ui.painter().with_clip_rect(rect.intersect(ui.clip_rect())),
        rect,
        &crate::screen::ScreenArgs {
            chrome: None,
            project: p,
            root: &page.root,
            page: Some(page),
            rt: &crate::render::Runtime::default(),
            dark: false,
            preview: false,
            time: 0.0,
            anim_t0: 0.0,
            s: scale,
            viewport: vec2(402.0, 640.0),
            scroll: 0.0,
            can_go_back: false,
            device: &crate::screen::DEVICES[0],
        },
    );
}

#[derive(Clone)]
pub(crate) struct WalkDraft {
    pub tour: Tour,
    pub existing: bool,
    pub reorder: bool,
    pub previewing: bool,
    pub picking: Option<(usize, u64)>,
}
pub(crate) fn open_walkthrough(ctx: &egui::Context, tour: Tour, existing: bool) {
    ctx.data_mut(|d| {
        d.insert_temp(
            egui::Id::new("walkthrough-draft"),
            WalkDraft {
                tour,
                existing,
                reorder: false,
                previewing: false,
                picking: None,
            },
        )
    });
}
pub fn editing_walkthrough(ctx: &egui::Context) -> bool {
    ctx.data(|d| {
        d.get_temp::<WalkDraft>(egui::Id::new("walkthrough-draft"))
            .is_some()
    })
}
fn walkthrough_list(app: &mut FlowApp, ui: &mut Ui) {
    let mut list = settings_visual::tours(&app.project);
    let mut search = ui.ctx().data_mut(|d| {
        d.get_temp::<String>(egui::Id::new("walkthrough-search"))
            .unwrap_or_default()
    });
    crate::settings_ui::row(ui, 30.0, |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let field = ui.add_sized(
            [ui.available_width() - 133.0, 30.0],
            egui::TextEdit::singleline(&mut search).hint_text("Search walkthroughs...")
                .vertical_align(egui::Align::Center).margin(egui::Margin { left: 30, right: 8, top: 0, bottom: 0 }),
        );
        ui.painter().text(field.rect.left_center() + vec2(15.0, 0.0), egui::Align2::CENTER_CENTER, '\u{e151}'.to_string(),
            egui::FontId::new(13.0, egui::FontFamily::Name("lucide-light".into())), MUTED);
        if crate::settings_ui::primary(ui, Some('\u{e13d}'), "Create New").clicked() {
            open_walkthrough(
                ui.ctx(),
                Tour {
                    name: String::new(),
                    page: app.project.initial_page,
                    ..Default::default()
                },
                false,
            );
        }
    });
    ui.ctx()
        .data_mut(|d| d.insert_temp(egui::Id::new("walkthrough-search"), search.clone()));
    if list.is_empty() {
        ui.add_space(90.0);
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            // Placeholder where the original shows its illustration.
            let (rect, _) = ui.allocate_exact_size(vec2(240.0, 155.0), egui::Sense::hover());
            ui.painter().rect(rect, 10, PANEL2.gamma_multiply(0.6), egui::Stroke::new(1.0, crate::settings_ui::CARD_BORDER), egui::StrokeKind::Inside);
            for (i, w) in [120.0, 180.0, 150.0, 90.0].iter().enumerate() {
                let bar = egui::Rect::from_min_size(rect.left_top() + vec2(20.0, 26.0 + i as f32 * 28.0), vec2(*w, 10.0));
                ui.painter().rect_filled(bar, 5, crate::settings_ui::CARD_BORDER);
            }
            ui.add_space(25.0);
            ui.label(RichText::new("No Walkthroughs").font(crate::settings_ui::bold(15.0)).color(TEXT));
            ui.add_space(8.0);
            ui.allocate_ui(vec2(230.0, 40.0), |ui| {
                ui.vertical_centered(|ui| { ui.label(RichText::new("You haven't created any walkthroughs for your app yet.").size(13.5).color(MUTED)); });
            });
            ui.add_space(18.0);
            if crate::settings_ui::primary(ui, Some('\u{e13d}'), "Create New").clicked() {
                open_walkthrough(
                    ui.ctx(),
                    Tour {
                        name: String::new(),
                        page: app.project.initial_page,
                        ..Default::default()
                    },
                    false,
                );
            }
        });
        ui.add_space(100.0);
    }
    let mut remove = None;
    for (index, tour) in list
        .iter()
        .enumerate()
        .filter(|(_, t)| t.name.to_lowercase().contains(&search.to_lowercase()))
    {
        ui.push_id(tour.id, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(false, RichText::new(&tour.name).strong())
                    .clicked()
                {
                    open_walkthrough(ui.ctx(), tour.clone(), true);
                }
                ui.label(format!("{} steps", tour.steps.len()));
                if ui.button("Edit").clicked() {
                    open_walkthrough(ui.ctx(), tour.clone(), true);
                }
                if ui.small_button("Delete").clicked() {
                    remove = Some(index);
                }
            });
            note(ui, &tour.description);
            ui.separator();
        });
    }
    if let Some(index) = remove {
        list.remove(index);
        app.project
            .settings
            .insert("walk.tours".into(), serde_json::to_string(&list).unwrap());
    }
}

fn walkthrough_editor(app: &mut FlowApp, ui: &mut Ui) {
    let id = egui::Id::new("walkthrough-draft");
    let Some(mut draft) = ui.ctx().data_mut(|d| d.get_temp::<WalkDraft>(id)) else {
        return;
    };
    let errors = settings_visual::tour_errors(&app.project, &draft.tour);
    let mut close = false;
    ui.horizontal(|ui| {
        if ui.button("Walkthroughs").clicked() {
            close = true;
        }
        ui.label("›");
        ui.label(
            RichText::new(if draft.tour.name.is_empty() {
                "Walkthrough"
            } else {
                &draft.tour.name
            })
            .color(ACCENT_HI),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let valid = errors.is_empty() && !draft.tour.steps.is_empty();
            if ui
                .add_enabled(
                    valid,
                    egui::Button::new(if draft.existing {
                        "Save Changes"
                    } else {
                        "Add Walkthrough"
                    })
                    .fill(ACCENT),
                )
                .clicked()
            {
                let mut tours = settings_visual::tours(&app.project);
                if let Some(t) = tours.iter_mut().find(|t| t.id == draft.tour.id) {
                    *t = draft.tour.clone();
                } else {
                    tours.push(draft.tour.clone());
                }
                app.project
                    .settings
                    .insert("walk.tours".into(), serde_json::to_string(&tours).unwrap());
                close = true;
            }
        });
    });
    if let Some(error) = errors.first() {
        ui.colored_label(YELLOW, error);
    }
    ui.add_space(14.0);
    ui.columns(2, |cols| {
        let ui = &mut cols[0];
        ui.horizontal(|ui| {
            ui.label(RichText::new("Create Walkthrough").strong().size(17.0));
            if ui
                .add_enabled(
                    !draft.tour.steps.is_empty(),
                    egui::Button::new("Start Preview").fill(ACCENT),
                )
                .clicked()
            {
                draft.previewing = true;
                app.schema.walkthrough_preview = 0;
            }
        });
        note(
            ui,
            "Add the walkthrough name, description, and steps below.",
        );
        let old_page = draft.tour.page;
        ui.columns(2, |fields| {
            let ui = &mut fields[0];
            ui.label("Name");
            ui.add_sized(
                [ui.available_width(), 34.0],
                egui::TextEdit::singleline(&mut draft.tour.name)
                    .hint_text("Add walkthrough name..."),
            );
            ui.label("Page");
            egui::ComboBox::from_id_salt("tour-page")
                .width(ui.available_width())
                .selected_text(
                    app.project
                        .page(draft.tour.page)
                        .map(|p| p.name.as_str())
                        .unwrap_or("Select a page"),
                )
                .show_ui(ui, |ui| {
                    for page in &app.project.pages {
                        ui.selectable_value(&mut draft.tour.page, page.id, &page.name);
                    }
                });
            let ui = &mut fields[1];
            ui.label("Description");
            ui.add_sized(
                [ui.available_width(), 92.0],
                egui::TextEdit::multiline(&mut draft.tour.description)
                    .hint_text("Add walkthrough description..."),
            );
        });
        if old_page != draft.tour.page {
            for step in &mut draft.tour.steps {
                step.target = 0;
            }
            draft.picking = None;
        }
        ui.add_space(16.0);
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(RichText::new("Walkthrough Steps").strong().size(17.0));
            ui.checkbox(&mut draft.reorder, "Reorder");
        });
        note(
            ui,
            "Define the walkthrough steps to show on the current page.",
        );
        let mut remove = None;
        let mut movement = None;
        let count = draft.tour.steps.len();
        for (index, step) in draft.tour.steps.iter_mut().enumerate() {
            ui.push_id(step.id, |ui| {
                egui::Frame::new()
                    .stroke(egui::Stroke::new(1.0, BORDER))
                    .corner_radius(8)
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(format!("Step {}", index + 1));
                            let target = app
                                .project
                                .page(draft.tour.page)
                                .and_then(|p| p.root.find(step.target));
                            if ui
                                .button(
                                    target
                                        .map(|n| format!("Widget   {}", n.display_name()))
                                        .unwrap_or("Widget   Unset".into()),
                                )
                                .clicked()
                            {
                                draft.picking = Some((index, step.target));
                                draft.previewing = false;
                            }
                            if ui.small_button("×").on_hover_text("Delete step").clicked() {
                                remove = Some(index);
                            }
                            if draft.reorder {
                                if ui.add_enabled(index > 0, egui::Button::new("↑")).clicked() {
                                    movement = Some((index, index - 1));
                                }
                                if ui
                                    .add_enabled(index + 1 < count, egui::Button::new("↓"))
                                    .clicked()
                                {
                                    movement = Some((index, index + 1));
                                }
                            }
                        });
                        ui.columns(2, |fields| {
                            let ui = &mut fields[0];
                            ui.label("Content");
                            ui.horizontal(|ui| {
                                egui::ComboBox::from_id_salt("step-content")
                                    .width((ui.available_width() - 42.0).max(70.0))
                                    .selected_text(
                                        app.project
                                            .components
                                            .iter()
                                            .find(|c| c.id == step.content)
                                            .map(|c| c.name.as_str())
                                            .unwrap_or("Select a component"),
                                    )
                                    .show_ui(ui, |ui| {
                                        for component in &app.project.components {
                                            ui.selectable_value(
                                                &mut step.content,
                                                component.id,
                                                &component.name,
                                            );
                                        }
                                    });
                                if ui
                                    .small_button("◇")
                                    .on_hover_text("Create component")
                                    .clicked()
                                {
                                    let component = Component {
                                        id: new_id(),
                                        name: format!(
                                            "WalkthroughContent{}",
                                            app.project.components.len() + 1
                                        ),
                                        root: Node::new(Kind::Column),
                                    };
                                    step.content = component.id;
                                    app.editing = Editing::Component(component.id);
                                    app.project.components.push(component);
                                    app.left = LeftTab::Pages;
                                }
                            });
                            ui.label("Focus Shape");
                            ui.horizontal_wrapped(|ui| {
                                ui.selectable_value(&mut step.shape, "Circle".into(), "Circle");
                                ui.selectable_value(
                                    &mut step.shape,
                                    "Rectangle".into(),
                                    "Rectangle",
                                );
                            });
                            let ui = &mut fields[1];
                            ui.label("Content Alignment");
                            egui::ComboBox::from_id_salt("step-placement")
                                .width(ui.available_width())
                                .selected_text(&step.placement)
                                .show_ui(ui, |ui| {
                                    for value in ["Top", "Bottom", "Left", "Right"] {
                                        ui.selectable_value(
                                            &mut step.placement,
                                            value.into(),
                                            value,
                                        );
                                    }
                                });
                            ui.label("Overlay Color");
                            let mut overlay =
                                settings_visual::hex_color(&step.overlay, egui::Color32::BLACK);
                            if ui.color_edit_button_srgba(&mut overlay).changed() {
                                step.overlay = format!(
                                    "#{:02X}{:02X}{:02X}",
                                    overlay.r(),
                                    overlay.g(),
                                    overlay.b()
                                );
                            }
                        });
                        ui.label("Skip Alignment");
                        egui::ComboBox::from_id_salt("skip-alignment")
                            .width(ui.available_width())
                            .selected_text(&step.skip_alignment)
                            .show_ui(ui, |ui| {
                                for value in
                                    ["Top Left", "Top Right", "Bottom Left", "Bottom Right"]
                                {
                                    ui.selectable_value(
                                        &mut step.skip_alignment,
                                        value.into(),
                                        value,
                                    );
                                }
                            });
                    });
                ui.add_space(10.0);
            });
        }
        if let Some(i) = remove {
            draft.tour.steps.remove(i);
            draft.picking = None;
        }
        if let Some((from, to)) = movement {
            draft.tour.steps.swap(from, to);
            draft.picking = None;
        }
        if ui.button("+ Add Step").clicked() {
            draft.tour.steps.push(TourStep::default());
        }
        let ui = &mut cols[1];
        ui.label(
            RichText::new(if draft.picking.is_some() {
                "Selecting Target"
            } else {
                "Preview"
            })
            .strong()
            .size(19.0),
        );
        if let Some((index, mut target)) = draft.picking {
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    draft.picking = None;
                }
                let valid_target = app.project.page(draft.tour.page).is_some_and(|page| {
                    target != page.root.id && page.root.find(target).is_some()
                });
                if ui
                    .add_enabled(valid_target, egui::Button::new("Confirm").fill(ACCENT))
                    .clicked()
                {
                    draft.tour.steps[index].target = target;
                    draft.picking = None;
                }
            });
            settings_visual::tour_preview(
                &app.project,
                ui,
                &draft.tour,
                &mut app.schema.walkthrough_preview,
                false,
                Some(&mut target),
            );
            if draft.picking.is_some() {
                draft.picking = Some((index, target));
            }
        } else {
            settings_visual::tour_preview(
                &app.project,
                ui,
                &draft.tour,
                &mut app.schema.walkthrough_preview,
                draft.previewing,
                None,
            );
        }
    });
    if close {
        ui.ctx().data_mut(|d| d.remove::<WalkDraft>(id));
    } else {
        ui.ctx().data_mut(|d| d.insert_temp(id, draft));
    }
}

#[cfg(test)]
mod nav_bar_component_tests {
    use super::*;

    #[test]
    fn custom_nav_bar_component_follows_the_contract_and_exports() {
        let mut p = Project::blank("Nav Component");
        p.pages[0].nav_item = Some(NavItem { label: "Home".into(), icon: "home".into() });
        let mut second = Page::new("SavedPage");
        second.nav_item = Some(NavItem { label: "Saved".into(), icon: "favorite".into() });
        p.pages.push(second);
        p.show_nav_bar = true;
        p.settings.insert("navbar.style".into(), "Custom Nav Bar Component".into());
        // An empty component breaks every rule, in the original's words.
        let empty = Component { id: new_id(), name: "Plain".into(), root: Node::new(Kind::Column) };
        assert_eq!(nav_bar_contract(&empty), ["missing parameter `selectedIndex`", "missing parameter `onItemTapped`"]);
        let mut wrong = empty.clone();
        let mut index = Variable::new("selectedIndex", VarType::String, "");
        index.required = false;
        let mut extra = Variable::new("title", VarType::String, "");
        extra.required = true;
        let mut slot = Variable::new("body", VarType::ChildWidget, "");
        slot.required = true;
        let mut tapped = Variable::new("onItemTapped", VarType::Action, "");
        tapped.action_args = vec![Variable::new("a", VarType::Integer, ""), Variable::new("b", VarType::Integer, "")];
        wrong.root.inspector.component_parameters = vec![index, tapped, extra, slot];
        assert_eq!(nav_bar_contract(&wrong), [
            "parameter `selectedIndex` must be Integer", "parameter `selectedIndex` must be non-nullable",
            "parameter `onItemTapped` must take exactly one Integer argument",
            "extra required parameters not allowed: title", "required child slots not allowed: body",
        ]);
        let id = create_nav_bar_component(&mut p).unwrap();
        assert_eq!(get(&p, "navbar.component", ""), id.to_string());
        let component = p.components.iter().find(|c| c.id == id).unwrap().clone();
        assert!(nav_bar_contract(&component).is_empty());
        assert_eq!(component.name, "NavBar");
        assert!(nav_bar_component(&p).is_some());
        let code = crate::codegen::widgets_component_file(&p, &component).text;
        assert!(code.contains("final Future Function(int index)? onItemTapped;"), "{code}");
        assert!(code.contains("await widget.onItemTapped?.call(0);"), "{code}");
        assert!(code.contains("await widget.onItemTapped?.call(1);"), "{code}");
        assert!(code.contains("widget.selectedIndex"), "{code}");
        let main = crate::codegen::main_file(&p).text;
        assert!(main.contains("NavBar(selectedIndex: tabs.keys.toList().indexOf(_currentPageName), onItemTapped: (i) async"), "{main}");
        assert!(main.contains("if (i < 0 || i >= tabs.length) return;"));
        // Outside a component Execute Callback has nothing to call.
        let call = crate::actions::new_call(crate::actions::def("execute_callback").unwrap());
        assert!(crate::actions::dart_lines(&call, &crate::codegen::Gen::new(&p))[0].starts_with("// Execute Callback"));
        // A broken choice falls back to the standard bar.
        p.settings.insert("navbar.component".into(), empty.id.to_string());
        assert!(nav_bar_component(&p).is_none());
        assert!(crate::codegen::main_file(&p).text.contains("BottomNavigationBar("));
    }
}
