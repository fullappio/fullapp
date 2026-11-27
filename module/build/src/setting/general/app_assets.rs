//! GENERAL › App Assets as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
//! 01-general/02-app-assets): four folding cards, Splash, Launcher Icon, Android Adaptive Icon and Error Image, each
//! with its « Select asset » picker; the splash's image reveals its fit, size, minimum duration, colours and a phone
//! preview; the adaptive icon's foreground reveals the warning, its background type and preview.
//!
//! The settings (`project.settings`): assets.splash_image, assets.splash_fit (Cover), assets.splash_width /
//! assets.splash_height (a number, « inf », or empty) with assets.splash_width_unit / …_height_unit (PX or %),
//! assets.splash_duration (ms, empty = 1000), assets.splash_color (Transparent), assets.preloading_color (Unset),
//! assets.launcher_icon, assets.adaptive_icon, assets.adaptive_background_type (Unset, Color, Image),
//! assets.adaptive_background, assets.adaptive_background_image, assets.error_image. Their effect on the exported
//! code is in codegen::app_assets (launcher icons, splash, error image).
pub use fullapp_build_core::setting::general::app_assets::*;
pub use fullapp_build_core::setting::general::app_assets::{dim};
use crate::studio::FlowApp;
use fullapp_ui::control::*;
use crate::setting::control::{asset_row, color_field, color_field_at, color_name, color_of, number_field};
use crate::core::project_setting as setting;
pub use crate::widget::image::error_image_path;
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};

/// The phone the preview stands for: 375 × 812 points.
pub const PHONE: egui::Vec2 = egui::Vec2::new(375.0, 812.0);

// ------------------------------------------------------------------------------------------------ the page

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let card = ui.ctx().data(|d| d.get_temp::<Rect>(Id::new("settings_card_rect"))).unwrap_or_else(|| ui.max_rect());
    let inner = card.shrink(1.0);
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        egui::ScrollArea::vertical().id_salt("app-assets-scroll").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_width(inner.width());
            let x = inner.left() + fullapp_ui::control::INSET;
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(x, ui.cursor().top()), pos2(inner.right() - fullapp_ui::control::INSET, f32::INFINITY)))
                .layout(egui::Layout::top_down(egui::Align::Min)));
            child.spacing_mut().item_spacing = vec2(0.0, 0.0);
            content(app, &mut child);
            let h = child.min_rect().height();
            ui.allocate_space(vec2(inner.width(), h));
        });
    });
}

pub fn header(ui: &mut Ui, title: &str, subtitle: &str, chips: &[(char, &str, &str)]) {
    block(ui, ui.available_width(), 28.5);
    let r = block(ui, ui.available_width(), 25.0);
    let t = text(ui, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, title, bold(TITLE), TEXT);
    let mut x = t.right() + 10.5;
    for (glyph_char, name, url) in chips {
        let (rect, clicked) = chip(ui, x, r.center().y, *glyph_char, name, Id::new(("ff_chip", title, *name)));
        if clicked && !url.is_empty() { ui.ctx().open_url(egui::OpenUrl::new_tab(*url)); }
        x = rect.right() + 8.0;
    }
    block(ui, ui.available_width(), 4.0);
    let r = block(ui, ui.available_width(), 17.0);
    text(ui, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, subtitle, regular(SUBTITLE), MUTED);
}

fn content(app: &mut FlowApp, ui: &mut Ui) {
    header(ui, "App Assets", "Add your initial splash and launcher icon assets.", &[(fullapp_ui::control::icon::BOOK_OPEN, "Docs", DOCS)]);
    block(ui, ui.available_width(), 18.0);
    general_card(ui, "assets-splash", "Splash", "", |ui| splash(app, ui));
    block(ui, ui.available_width(), 16.5);
    general_card(ui, "assets-launcher", "Launcher Icon", "", |ui| { asset_row(app, ui, &setting::assets::LAUNCHER_ICON, "App Launcher Icon", 321.0); });
    block(ui, ui.available_width(), 16.5);
    general_card(ui, "assets-adaptive", "Android Adaptive Icon", ADAPTIVE_HELP, |ui| adaptive(app, ui));
    block(ui, ui.available_width(), 16.5);
    general_card(ui, "assets-error", "Error Image", "", |ui| { asset_row(app, ui, &setting::assets::ERROR_IMAGE, "Error placeholder image", 321.0); });
    block(ui, ui.available_width(), 38.0);
}

fn splash(app: &mut FlowApp, ui: &mut Ui) {
    let top = ui.cursor().top();
    let left = ui.cursor().left();
    let field = asset_row(app, ui, &setting::assets::SPLASH_IMAGE, "Initial Splash Image", 321.0);
    let source = setting::assets::SPLASH_IMAGE.get(&app.project);
    if source.is_empty() { return; }
    let p = app.project.scope();
    // Image Fit.
    let x = field.right() + 68.0;
    text(ui, pos2(x, top + 6.0), Align2::LEFT_CENTER, "Image Fit", regular(BODY), MUTED);
    let group = Rect::from_min_size(pos2(x, top + 23.0), vec2(214.0, 32.0));
    ui.painter().rect_filled(group, 6.0, TRACK);
    let chosen = fit(p);
    for (i, (name, ch, tooltip)) in FITS.iter().enumerate() {
        let cell = Rect::from_center_size(pos2(group.left() + 17.0 + 30.0 * i as f32, group.center().y), vec2(28.0, 28.0));
        let r = ui.interact(cell, Id::new(("splash-fit", i)), Sense::click());
        let on = *name == chosen;
        if on { ui.painter().rect(cell, 5.0, PANEL, Stroke::new(1.0, Color32::from_rgb(0x1C, 0x1F, 0x24)), StrokeKind::Inside); }
        else if r.hovered() { ui.painter().rect_filled(cell, 5.0, Color32::from_rgb(0x2B, 0x30, 0x36)); }
        glyph(ui, cell.center() + vec2(0.0, 1.0), *ch, 14.0, if on { TEXT } else { MUTED });
        pointer_tip(ui, &r, tooltip);
        if r.clicked() { setting::assets::SPLASH_FIT.set(p, name.to_string()); }
    }
    // Width, Height (PX / %, ∞ in PX), Min Duration.
    let dec = Digits { decimal: true, max_digits: 18 };
    for (i, (name, key, pct_key, unit_key)) in [("Width", setting::assets::SPLASH_WIDTH, setting::assets::SPLASH_WIDTH_PCT, setting::assets::SPLASH_WIDTH_UNIT), ("Height", setting::assets::SPLASH_HEIGHT, setting::assets::SPLASH_HEIGHT_PCT, setting::assets::SPLASH_HEIGHT_UNIT)].into_iter().enumerate() {
        let fx = x + 178.0 * i as f32;
        text(ui, pos2(fx, top + 81.0), Align2::LEFT_CENTER, name, regular(BODY), MUTED);
        let unit = unit_key.or(p, "PX");
        let toggle = Rect::from_min_size(pos2(fx + 118.0, top + 72.0), vec2(47.0, 18.0));
        if let Some(u) = segmented(ui, Id::new(("splash-unit", key.name())), toggle, &["PX", "%"], if unit == "%" { 1 } else { 0 }, bold(10.0)) {
            unit_key.set(p, if u == 1 { "%" } else { "PX" });
        }
        let unit = unit_key.or(p, "PX");
        let rect = Rect::from_min_size(pos2(fx, top + 95.0), vec2(165.0, 32.0));
        let inf = if unit == "%" { None } else { Some((icon::INFINITY, "")) };
        let field_key = if unit == "%" { &pct_key } else { key.key() };
        let out = number_field(ui, p, field_key, rect, dec, "", inf);
        if out.suffix_clicked { key.set(p, "inf"); }
    }
    let mx = x + 360.0;
    let lr = text(ui, pos2(mx, top + 81.0), Align2::LEFT_CENTER, "Min Duration (ms)", regular(BODY), MUTED);
    tip(ui, Id::new("splash-min-duration-label"), lr, TIP_MIN_DURATION);
    number_field(ui, p, &setting::assets::SPLASH_DURATION, Rect::from_min_size(pos2(mx, top + 95.0), vec2(163.0, 32.0)), Digits { decimal: false, max_digits: 18 }, "", None);
    // Background Color, Pre-loading Color.
    text(ui, pos2(x, top + 153.0), Align2::LEFT_CENTER, "Background Color", regular(BODY), MUTED);
    text(ui, pos2(x + 270.0, top + 153.0), Align2::LEFT_CENTER, "Pre-loading Color", regular(BODY), MUTED);
    color_field(app, ui, &setting::assets::SPLASH_COLOR, Rect::from_min_size(pos2(x, top + 167.0), vec2(253.0, 32.0)), "#00000000", "Unset", false);
    color_field_at(app, ui, &setting::assets::PRELOADING_COLOR, Rect::from_min_size(pos2(x + 270.0, top + 167.0), vec2(253.0, 32.0)), "", "Unset", false, x - 7.0);
    // The preview: the phone, its background the splash colour (white where transparent), the image as the app
    // shows it.
    let right = left + ui.available_width();
    let phone = Rect::from_min_max(pos2(right - 159.0, top + 20.0), pos2(right - 1.0, top + 365.0));
    text(ui, pos2(phone.left() - 1.0, top + 6.0), Align2::LEFT_CENTER, "Preview", regular(BODY), MUTED);
    preview(ui, &app.project, phone);
    ui.allocate_rect(Rect::from_min_max(pos2(left, top), pos2(right, phone.bottom())), Sense::hover());
}

/// The splash as the generated app lays it out on a 375 × 812 phone, scaled into `phone`.
pub fn preview(ui: &Ui, p: &crate::core::model::Project, phone: Rect) {
    let painter = ui.painter().with_clip_rect(phone);
    let bg = color_of(p, &setting::assets::SPLASH_COLOR.or(p, "#00000000")).unwrap_or(Color32::TRANSPARENT);
    painter.rect_filled(phone, 10.0, Color32::from_rgb(0xFC, 0xF8, 0xFC));
    painter.rect_filled(phone, 10.0, bg);
    let source = setting::assets::SPLASH_IMAGE.get(p);
    let scale = phone.width() / PHONE.x;
    let (w, h) = splash_box(p, PHONE, match crate::render::media::load(ui.ctx(), &source) { crate::render::media::ImageState::Ready(_, s) => Some(vec2(s[0] as f32, s[1] as f32)), _ => None });
    let r = Rect::from_center_size(phone.center(), vec2(w, h) * scale);
    let image_fit = match fit(p) {
        "Fill" => crate::core::model::ImageFit::Fill, "Contain" => crate::core::model::ImageFit::Contain, "Fit Width" => crate::core::model::ImageFit::FitWidth,
        "Fit Height" => crate::core::model::ImageFit::FitHeight, "None" => crate::core::model::ImageFit::None, "Scale Down" => crate::core::model::ImageFit::ScaleDown,
        _ => crate::core::model::ImageFit::Cover,
    };
    let clip = painter.with_clip_rect(r.intersect(phone));
    crate::render::media::paint(&clip, &source, r, image_fit, 0.0);
    // The phone's rounded corners over the image.
    ui.painter().rect_stroke(phone.expand(5.0), 15.0, Stroke::new(10.0, PANEL), StrokeKind::Middle);
}

/// The splash image's box on a screen (as Flutter lays out `Center(child: Image(width, height))`): both unset fill
/// the screen; one set takes the other from the image's proportions; PX and % are bounded by the screen.
pub fn splash_box(p: &crate::core::model::Project, screen: egui::Vec2, image: Option<egui::Vec2>) -> (f32, f32) {
    let w = dim(p, &setting::assets::SPLASH_WIDTH, &setting::assets::SPLASH_WIDTH_PCT, &setting::assets::SPLASH_WIDTH_UNIT);
    let h = dim(p, &setting::assets::SPLASH_HEIGHT, &setting::assets::SPLASH_HEIGHT_PCT, &setting::assets::SPLASH_HEIGHT_UNIT);
    let resolve = |d: Dim, full: f32| match d { Dim::Px(v) => v.min(full), Dim::Percent(v) => (full * v / 100.0).min(full), Dim::Infinite => full };
    let ratio = image.map(|s| s.x / s.y.max(1.0)).unwrap_or(1.0);
    match (w, h) {
        (None, None) => (screen.x, screen.y),
        (Some(w), None) => { let w = resolve(w, screen.x); (w, (w / ratio).min(screen.y)) }
        (None, Some(h)) => { let h = resolve(h, screen.y); ((h * ratio).min(screen.x), h) }
        (Some(w), Some(h)) => (resolve(w, screen.x), resolve(h, screen.y)),
    }
}

fn adaptive(app: &mut FlowApp, ui: &mut Ui) {
    let top = ui.cursor().top();
    let left = ui.cursor().left();
    let had = !setting::assets::ADAPTIVE_ICON.str(&app.project).is_empty();
    let field = asset_row(app, ui, &setting::assets::ADAPTIVE_ICON, "Foreground Icon", 321.0);
    if setting::assets::ADAPTIVE_ICON.str(&app.project).is_empty() {
        // The foreground removed: its background type goes back to Unset (the original kept it hidden, and showed it
        // again with the next image).
        if had { setting::assets::ADAPTIVE_BACKGROUND_TYPE.clear(app.project.scope()); }
        return;
    }
    // The warning under the picker.
    let warn = Rect::from_min_size(pos2(left, field.bottom() + 12.0), vec2(357.0, 60.0));
    ui.painter().rect(warn, 6.0, CAUTION_FILL, Stroke::new(1.0, CAUTION_EDGE), StrokeKind::Inside);
    glyph(ui, pos2(warn.left() + 20.0, warn.top() + 20.0), icon::TRIANGLE_ALERT, 14.0, CAUTION);
    let galley = wrapped(ui, FOREGROUND_WARNING, regular(BODY), TEXT, warn.width() - 52.0);
    ui.painter().galley(pos2(warn.left() + 38.0, warn.top() + 11.0), galley, TEXT);
    // Background Type, then its colour or image.
    let x = left + 373.0;
    text(ui, pos2(x, top + 6.0), Align2::LEFT_CENTER, "Background Type", regular(BODY), MUTED);
    let kind = background_type(&app.project);
    // The original lists Color and Image only, so a type once chosen can't go back to Unset (a defect): FullApp
    // offers Unset as well once a type is set.
    let choices: Vec<String> = BACKGROUND_TYPES.iter().filter(|t| kind != "Unset" || **t != "Unset").map(|s| s.to_string()).collect();
    if let Some(c) = dropdown(ui, Id::new("adaptive-background-type"), Rect::from_min_size(pos2(x, top + 19.0), vec2(357.0, 32.0)), if kind == "Unset" { "Unset" } else { kind }, "Unset", &choices, None) {
        setting::assets::ADAPTIVE_BACKGROUND_TYPE.set(app.project.scope(), if c == "Unset" { String::new() } else { c });
    }
    let kind = background_type(&app.project);
    let mut bottom = warn.bottom();
    match kind {
        "Color" => {
            let l = text(ui, pos2(x, top + 77.0), Align2::LEFT_CENTER, "Background Color", regular(BODY), MUTED);
            tip(ui, Id::new("adaptive-color-label"), l, TIP_ADAPTIVE_COLOR);
            color_field(app, ui, &setting::assets::ADAPTIVE_BACKGROUND, Rect::from_min_size(pos2(x, top + 90.0), vec2(357.0, 32.0)), "", "Unset", false);
        }
        "Image" => {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(x, top + 71.0), pos2(x + 400.0, top + 200.0))).layout(egui::Layout::top_down(egui::Align::Min)));
            child.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let f = asset_row(app, &mut child, &setting::assets::ADAPTIVE_BACKGROUND_IMAGE, "Background Icon", 357.0);
            bottom = bottom.max(f.bottom());
        }
        _ => {}
    }
    if kind == "Color" {
        // The preview: the icon square and round (the original shows it for a colour background only).
        let pv = Rect::from_min_size(pos2(x + 374.0, top + 19.0), vec2(204.0, 110.0));
        text(ui, pos2(pv.left(), top + 6.0), Align2::LEFT_CENTER, "Preview", regular(BODY), MUTED);
        ui.painter().rect_filled(pv, 6.0, Color32::from_rgb(0x23, 0x27, 0x2E));
        let p = &app.project;
        for (i, radius) in [12.0f32, 39.0].into_iter().enumerate() {
            let r = Rect::from_min_size(pos2(pv.left() + 16.0 + 94.0 * i as f32, pv.top() + 16.0), vec2(78.0, 78.0));
            let painter = ui.painter();
            match kind {
                "Color" => if let Some(c) = color_of(p, &setting::assets::ADAPTIVE_BACKGROUND.get(p)) { painter.rect_filled(r, radius, c); },
                _ => { crate::render::media::paint(painter, setting::assets::ADAPTIVE_BACKGROUND_IMAGE.str(p), r, crate::core::model::ImageFit::Cover, radius); }
            }
            crate::render::media::paint(painter, setting::assets::ADAPTIVE_ICON.str(p), r, crate::core::model::ImageFit::Cover, radius);
        }
        bottom = bottom.max(pv.bottom());
    }
    ui.allocate_rect(Rect::from_min_max(pos2(left, top), pos2(left + 10.0, bottom)), Sense::hover());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(settings: &[(&setting::Key, &str)]) -> crate::core::model::Project {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        for (k, v) in settings { k.set(&mut p, *v); }
        p
    }

    #[test]
    fn the_splash_box_follows_flutters_layout() {
        let img = Some(vec2(512.0, 512.0));
        assert_eq!(splash_box(&project(&[]), PHONE, img), (375.0, 812.0));
        assert_eq!(splash_box(&project(&[(setting::assets::SPLASH_WIDTH.key(), "200")]), PHONE, img), (200.0, 200.0));
        assert_eq!(splash_box(&project(&[(setting::assets::SPLASH_WIDTH.key(), "inf")]), PHONE, img), (375.0, 375.0));
        assert_eq!(splash_box(&project(&[(&setting::assets::SPLASH_WIDTH_PCT, "150"), (&setting::assets::SPLASH_WIDTH_UNIT, "%")]), PHONE, img), (375.0, 375.0));
        assert_eq!(splash_box(&project(&[(&setting::assets::SPLASH_WIDTH_PCT, "50"), (&setting::assets::SPLASH_WIDTH_UNIT, "%")]), PHONE, img), (187.5, 187.5));
        // % chosen but empty: the pixels still apply (20-width-pourcent).
        assert_eq!(splash_box(&project(&[(setting::assets::SPLASH_WIDTH.key(), "200"), (&setting::assets::SPLASH_WIDTH_UNIT, "%")]), PHONE, img), (200.0, 200.0));
    }

    #[test]
    fn defaults_are_the_originals() {
        let p = project(&[]);
        assert_eq!(fit(&p), "Cover");
        assert_eq!(min_duration(&p), 1000);
        assert_eq!(background_type(&p), "Unset");
        assert_eq!(color_name(&p, &setting::assets::SPLASH_COLOR.or(&p, "#00000000"), "Unset"), "Transparent");
    }
}
