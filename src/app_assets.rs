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
use crate::app::FlowApp;
use crate::general_controls::*;
use crate::project_setting as setting;
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};

pub const DOCS: &str = "https://docs.flutterflow.io/resources/projects/settings/general-settings/#app-assets";

/// The seven Image Fit choices, their glyph (Lucide) and the original's tooltips.
pub const FITS: [(&str, char, &str); 7] = [
    ("Fill", '\u{e121}', "Fill. Take up the entire space."),
    ("Contain", '\u{e167}', "Contain. As large as possible while still containing the widget entirely within the available space."),
    ("Cover", '\u{e112}', "Cover. As small as possible while still covering the entire available space."),
    ("Fit Width", '\u{e1c6}', "Fit Width. Make sure the full width of the widget is shown, regardless of whether this means it overflows the available space vertically."),
    ("Fit Height", '\u{e1c7}', "Fit Height. Make sure the full height of the widget is shown, regardless of whether this means it overflows the available space horizontally."),
    ("None", '\u{e1b2}', "None. Center the widget and crop any part of it that overflows the available space."),
    ("Scale Down", '\u{e220}', "Scale Down. Center the widget and scale it down until it fits within the available space."),
];
pub const TIP_MIN_DURATION: &str = "Set the minimum duration for which the splash screen will be displayed (defaults to 1000ms).";
pub const TIP_ADAPTIVE_COLOR: &str = "The color to use in the background of the adaptive icon.";
pub const ADAPTIVE_HELP: &str = "Android 8.0 and later use adaptive icons, made of a background and a foreground layer. Run flutter pub run flutter_launcher_icons:main before running the app for it to appear.";
pub const FOREGROUND_WARNING: &str = "The foreground image will be used as the launcher icon for iOS and web deployment.";
pub const BACKGROUND_TYPES: [&str; 3] = ["Unset", "Color", "Image"];

/// The phone the preview stands for: 375 × 812 points.
pub const PHONE: egui::Vec2 = egui::Vec2::new(375.0, 812.0);

pub fn fit(p: &crate::model::Project) -> &'static str {
    let v = setting::assets::SPLASH_FIT.str(p);
    FITS.iter().map(|f| f.0).find(|f| *f == v).unwrap_or("Cover")
}

/// A splash dimension: Some(points) in PX, Some(% of the screen as a negative-free share) in %, `f32::INFINITY` for
/// « inf », None when unset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dim { Px(f32), Percent(f32), Infinite }

/// The PX value lives in `key`, the % value in `key`_pct; the unit picks one. An empty % falls back on the PX value,
/// as the original's preview does (20-width-pourcent).
pub fn dim(p: &crate::model::Project, key: &setting::Key, pct_key: &setting::Key, unit_key: &setting::Key) -> Option<Dim> {
    let px = || {
        let v = key.or(p, "");
        let v = v.trim();
        if v == "inf" { return Some(Dim::Infinite); }
        v.parse::<f32>().ok().filter(|n| n.is_finite() && *n >= 0.0).map(Dim::Px)
    };
    if unit_key.or(p, "PX") == "%" {
        if let Some(n) = pct_key.str(p).trim().parse::<f32>().ok().filter(|n| n.is_finite() && *n >= 0.0) { return Some(Dim::Percent(n)); }
    }
    px()
}

/// Minimum splash duration in ms: the field's value, else 1000.
pub fn min_duration(p: &crate::model::Project) -> u32 {
    setting::assets::SPLASH_DURATION.parse::<u32>(p).unwrap_or(1000)
}

pub fn background_type(p: &crate::model::Project) -> &'static str {
    match setting::assets::ADAPTIVE_BACKGROUND_TYPE.str(p) { "Color" => "Color", "Image" => "Image", _ => "Unset" }
}

// ------------------------------------------------------------------------------------------------ the page

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let card = ui.ctx().data(|d| d.get_temp::<Rect>(Id::new("settings_card_rect"))).unwrap_or_else(|| ui.max_rect());
    let inner = card.shrink(1.0);
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        egui::ScrollArea::vertical().id_salt("app-assets-scroll").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_width(inner.width());
            let x = inner.left() + crate::app_details::INSET;
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(x, ui.cursor().top()), pos2(inner.right() - crate::app_details::INSET, f32::INFINITY)))
                .layout(egui::Layout::top_down(egui::Align::Min)));
            child.spacing_mut().item_spacing = vec2(0.0, 0.0);
            content(app, &mut child);
            let h = child.min_rect().height();
            ui.allocate_space(vec2(inner.width(), h));
        });
    });
}

/// The page's header: the title with its chips, the subtitle under it (as App Details draws it).
pub fn header(ui: &mut Ui, title: &str, subtitle: &str, chips: &[(char, &str, &str)]) {
    space(ui, ui.available_width(), 28.5);
    let r = space(ui, ui.available_width(), 25.0);
    let t = text(ui, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, title, bold(TITLE), BRIGHT);
    let mut x = t.right() + 10.5;
    for (glyph_char, name, url) in chips {
        let galley = ui.painter().layout_no_wrap(name.to_string(), bold(11.6), BRIGHT);
        let rect = Rect::from_min_size(pos2(x, r.center().y - 12.0), vec2(galley.size().x + 34.0, 24.0));
        let resp = ui.interact(rect, Id::new(("ff_chip", title, *name)), Sense::click());
        ui.painter().rect(rect, 12, if resp.hovered() { HOVER } else { Color32::TRANSPARENT }, Stroke::new(1.0, crate::app_details::CHIP_BORDER), StrokeKind::Inside);
        ui.painter().text(pos2(rect.left() + 14.0, r.center().y), Align2::CENTER_CENTER, glyph_char.to_string(), lucide(11.5), BRIGHT);
        ui.painter().galley(pos2(rect.left() + 24.0, r.center().y - galley.size().y / 2.0), galley, BRIGHT);
        if resp.clicked() && !url.is_empty() { ui.ctx().open_url(egui::OpenUrl::new_tab(*url)); }
        x = rect.right() + 8.0;
    }
    space(ui, ui.available_width(), 4.0);
    let r = space(ui, ui.available_width(), 17.0);
    text(ui, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, subtitle, regular(SUBTITLE), MUTED);
}

fn content(app: &mut FlowApp, ui: &mut Ui) {
    header(ui, "App Assets", "Add your initial splash and launcher icon assets.", &[(crate::app_details::LUCIDE_BOOK_OPEN, "Docs", DOCS)]);
    space(ui, ui.available_width(), 18.0);
    card(ui, "assets-splash", "Splash", "", |ui| splash(app, ui));
    space(ui, ui.available_width(), 16.5);
    card(ui, "assets-launcher", "Launcher Icon", "", |ui| { asset_row(app, ui, &setting::assets::LAUNCHER_ICON, "App Launcher Icon", 321.0); });
    space(ui, ui.available_width(), 16.5);
    card(ui, "assets-adaptive", "Android Adaptive Icon", ADAPTIVE_HELP, |ui| adaptive(app, ui));
    space(ui, ui.available_width(), 16.5);
    card(ui, "assets-error", "Error Image", "", |ui| { asset_row(app, ui, &setting::assets::ERROR_IMAGE, "Error placeholder image", 321.0); });
    space(ui, ui.available_width(), 38.0);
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
        if on { ui.painter().rect(cell, 5.0, PAGE, Stroke::new(1.0, Color32::from_rgb(0x1C, 0x1F, 0x24)), StrokeKind::Inside); }
        else if r.hovered() { ui.painter().rect_filled(cell, 5.0, Color32::from_rgb(0x2B, 0x30, 0x36)); }
        glyph(ui, cell.center() + vec2(0.0, 1.0), *ch, 14.0, if on { BRIGHT } else { MUTED });
        tip(ui, &r, tooltip);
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
        let inf = if unit == "%" { None } else { Some((INFINITY, "")) };
        let field_key = if unit == "%" { &pct_key } else { key.key() };
        let out = number_field(ui, p, field_key, rect, dec, "", inf);
        if out.suffix_clicked { key.set(p, "inf"); }
    }
    let mx = x + 360.0;
    let lr = text(ui, pos2(mx, top + 81.0), Align2::LEFT_CENTER, "Min Duration (ms)", regular(BODY), MUTED);
    label_tip(ui, Id::new("splash-min-duration-label"), lr, TIP_MIN_DURATION);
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
pub fn preview(ui: &Ui, p: &crate::model::Project, phone: Rect) {
    let painter = ui.painter().with_clip_rect(phone);
    let bg = color_of(p, &setting::assets::SPLASH_COLOR.or(p, "#00000000")).unwrap_or(Color32::TRANSPARENT);
    painter.rect_filled(phone, 10.0, Color32::from_rgb(0xFC, 0xF8, 0xFC));
    painter.rect_filled(phone, 10.0, bg);
    let source = setting::assets::SPLASH_IMAGE.get(p);
    let scale = phone.width() / PHONE.x;
    let (w, h) = splash_box(p, PHONE, match crate::media::load(ui.ctx(), &source) { crate::media::ImageState::Ready(_, s) => Some(vec2(s[0] as f32, s[1] as f32)), _ => None });
    let r = Rect::from_center_size(phone.center(), vec2(w, h) * scale);
    let image_fit = match fit(p) {
        "Fill" => crate::model::ImageFit::Fill, "Contain" => crate::model::ImageFit::Contain, "Fit Width" => crate::model::ImageFit::FitWidth,
        "Fit Height" => crate::model::ImageFit::FitHeight, "None" => crate::model::ImageFit::None, "Scale Down" => crate::model::ImageFit::ScaleDown,
        _ => crate::model::ImageFit::Cover,
    };
    let clip = painter.with_clip_rect(r.intersect(phone));
    crate::media::paint(&clip, &source, r, image_fit, 0.0);
    // The phone's rounded corners over the image.
    ui.painter().rect_stroke(phone.expand(5.0), 15.0, Stroke::new(10.0, PAGE), StrokeKind::Middle);
}

/// The splash image's box on a screen (as Flutter lays out `Center(child: Image(width, height))`): both unset fill
/// the screen; one set takes the other from the image's proportions; PX and % are bounded by the screen.
pub fn splash_box(p: &crate::model::Project, screen: egui::Vec2, image: Option<egui::Vec2>) -> (f32, f32) {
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
    ui.painter().rect(warn, 6.0, WARN_FILL, Stroke::new(1.0, WARN_BORDER), StrokeKind::Inside);
    glyph(ui, pos2(warn.left() + 20.0, warn.top() + 20.0), WARNING, 14.0, WARN);
    let galley = wrapped(ui, FOREGROUND_WARNING, regular(BODY), BRIGHT, warn.width() - 52.0);
    ui.painter().galley(pos2(warn.left() + 38.0, warn.top() + 11.0), galley, BRIGHT);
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
            label_tip(ui, Id::new("adaptive-color-label"), l, TIP_ADAPTIVE_COLOR);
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
                _ => { crate::media::paint(painter, setting::assets::ADAPTIVE_BACKGROUND_IMAGE.str(p), r, crate::model::ImageFit::Cover, radius); }
            }
            crate::media::paint(painter, setting::assets::ADAPTIVE_ICON.str(p), r, crate::model::ImageFit::Cover, radius);
        }
        bottom = bottom.max(pv.bottom());
    }
    ui.allocate_rect(Rect::from_min_max(pos2(left, top), pos2(left + 10.0, bottom)), Sense::hover());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(settings: &[(&setting::Key, &str)]) -> crate::model::Project {
        let mut p = crate::model::project_from_template("Blank", "mytesta");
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

// ------------------------------------------------------------------------------------------------ the exported app

/// The error placeholder's path in the exported app (`Image.asset`), when one is chosen.
pub fn error_image_path(p: &crate::model::Project) -> Option<String> {
    let s = setting::assets::ERROR_IMAGE.get(p);
    (!s.trim().is_empty() && !crate::media::is_remote(&s)).then(|| crate::media::export_path(&s))
}

/// The icon iOS and the web use: the adaptive icon's foreground when there is one (the original's warning), else the
/// launcher icon. Android's legacy icon: the launcher icon, else the foreground.
pub fn ios_icon(p: &crate::model::Project) -> Option<String> {
    [setting::assets::ADAPTIVE_ICON.get(p), setting::assets::LAUNCHER_ICON.get(p)].into_iter().find(|s| !s.trim().is_empty())
}
pub fn android_icon(p: &crate::model::Project) -> Option<String> {
    [setting::assets::LAUNCHER_ICON.get(p), setting::assets::ADAPTIVE_ICON.get(p)].into_iter().find(|s| !s.trim().is_empty())
}

/// A colour setting as Android's and Flutter's « #RRGGBB » (alpha dropped), if it has one.
pub fn hex6(p: &crate::model::Project, key: &setting::Key) -> Option<String> {
    let c = color_of(p, &key.or(p, ""))?;
    let [r, g, b, _] = c.to_srgba_unmultiplied();
    Some(format!("#{r:02X}{g:02X}{b:02X}"))
}

/// The Dart colour of a colour setting (`Color(0xAARRGGBB)`), if it has one.
pub fn dart_color(p: &crate::model::Project, key: &setting::Key) -> Option<String> {
    let c = color_of(p, &key.or(p, ""))?;
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    Some(format!("Color(0x{a:02X}{r:02X}{g:02X}{b:02X})"))
}

fn read_image(source: &str) -> Option<image::RgbaImage> {
    let bytes = std::fs::read(crate::media::local_path(source)).ok()?;
    image::load_from_memory(&bytes).ok().map(|i| i.to_rgba8())
}

fn png(img: &image::RgbaImage) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    let _ = image::DynamicImage::ImageRgba8(img.clone()).write_to(&mut out, image::ImageFormat::Png);
    out.into_inner()
}

fn resized(img: &image::RgbaImage, size: u32, opaque: bool) -> Vec<u8> {
    let mut r = image::imageops::resize(img, size, size, image::imageops::FilterType::Lanczos3);
    if opaque {
        // The App Store refuses an icon with transparency: over white.
        for p in r.pixels_mut() { let a = p.0[3] as u32; for i in 0..3 { p.0[i] = ((p.0[i] as u32 * a + 255 * (255 - a)) / 255) as u8; } p.0[3] = 255; }
    }
    png(&r)
}

/// The launcher icons the exported app ships, as `flutter_launcher_icons` makes them from the App Assets images:
/// Android's mipmaps (and its adaptive icon), iOS's AppIcon set, the web's icons. Written over the platform folders'
/// default icons. Nothing when no icon is chosen.
pub fn icon_files(p: &crate::model::Project) -> Vec<(String, Vec<u8>)> {
    let mut out = vec![];
    let platforms = crate::platform_settings::enabled(p);
    if platforms.contains(&"android") {
        if let Some(img) = android_icon(p).and_then(|s| read_image(&s)) {
            for (dir, size) in [("mdpi", 48), ("hdpi", 72), ("xhdpi", 96), ("xxhdpi", 144), ("xxxhdpi", 192)] {
                out.push((format!("android/app/src/main/res/mipmap-{dir}/ic_launcher.png"), resized(&img, size, false)));
            }
        }
        if let Some(fg) = Some(setting::assets::ADAPTIVE_ICON.get(p)).filter(|s| !s.is_empty()).and_then(|s| read_image(&s)) {
            for (dir, size) in [("mdpi", 108), ("hdpi", 162), ("xhdpi", 216), ("xxhdpi", 324), ("xxxhdpi", 432)] {
                out.push((format!("android/app/src/main/res/drawable-{dir}/ic_launcher_foreground.png"), resized(&fg, size, false)));
            }
            let background = match background_type(p) {
                "Image" => match Some(setting::assets::ADAPTIVE_BACKGROUND_IMAGE.get(p)).filter(|s| !s.is_empty()).and_then(|s| read_image(&s)) {
                    Some(bg) => {
                        for (dir, size) in [("mdpi", 108), ("hdpi", 162), ("xhdpi", 216), ("xxhdpi", 324), ("xxxhdpi", 432)] {
                            out.push((format!("android/app/src/main/res/drawable-{dir}/ic_launcher_background.png"), resized(&bg, size, false)));
                        }
                        "@drawable/ic_launcher_background".to_string()
                    }
                    None => "@color/ic_launcher_background".to_string(),
                },
                _ => "@color/ic_launcher_background".to_string(),
            };
            let color = (background_type(p) == "Color").then(|| hex6(p, &setting::assets::ADAPTIVE_BACKGROUND)).flatten().unwrap_or_else(|| "#FFFFFF".into());
            out.push(("android/app/src/main/res/values/ic_launcher_background.xml".into(),
                format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n    <color name=\"ic_launcher_background\">{color}</color>\n</resources>\n").into_bytes()));
            out.push(("android/app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml".into(),
                format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<adaptive-icon xmlns:android=\"http://schemas.android.com/apk/res/android\">\n  <background android:drawable=\"{background}\"/>\n  <foreground>\n      <inset\n          android:drawable=\"@drawable/ic_launcher_foreground\"\n          android:inset=\"16%\" />\n  </foreground>\n</adaptive-icon>\n").into_bytes()));
        }
    }
    if let Some(img) = ios_icon(p).and_then(|s| read_image(&s)) {
        if platforms.contains(&"ios") {
            for (path, _) in crate::platform_scaffold_files::FILES.iter().filter(|(path, _)| path.starts_with("ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-")) {
                // « Icon-App-83.5x83.5@2x.png » → 167.
                let name = path.rsplit('/').next().unwrap_or("").trim_start_matches("Icon-App-").trim_end_matches(".png");
                let Some((side, scale)) = name.split_once('x').and_then(|(s, rest)| Some((s.parse::<f32>().ok()?, rest.rsplit_once('@')?.1.trim_end_matches('x').parse::<f32>().ok()?))) else { continue };
                out.push((path.to_string(), resized(&img, (side * scale).round() as u32, true)));
            }
        }
        if platforms.contains(&"web") {
            for (path, size) in [("web/icons/Icon-192.png", 192), ("web/icons/Icon-512.png", 512), ("web/icons/Icon-maskable-192.png", 192), ("web/icons/Icon-maskable-512.png", 512)] {
                out.push((path.into(), resized(&img, size, false)));
            }
            if setting::assets::FAVICON.str(p).trim().is_empty() { out.push(("web/favicon.png".into(), resized(&img, 32, false))); }
        }
    }
    // Pre-loading Color: the native launch screen's colour, shown before Flutter draws its first frame.
    if let Some(color) = hex6(p, &setting::assets::PRELOADING_COLOR) {
        if platforms.contains(&"android") {
            out.push(("android/app/src/main/res/values/launch_background.xml".into(),
                format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n    <color name=\"launch_background\">{color}</color>\n</resources>\n").into_bytes()));
            for dir in ["drawable", "drawable-v21"] {
                out.push((format!("android/app/src/main/res/{dir}/launch_background.xml"),
                    "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<layer-list xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <item android:drawable=\"@color/launch_background\" />\n</layer-list>\n".as_bytes().to_vec()));
            }
        }
        if platforms.contains(&"ios") {
            let c = color_of(p, &setting::assets::PRELOADING_COLOR.get(p)).unwrap_or(Color32::WHITE).to_srgba_unmultiplied();
            if let Some((_, bytes)) = crate::platform_scaffold_files::FILES.iter().find(|(path, _)| *path == "ios/Runner/Base.lproj/LaunchScreen.storyboard") {
                let text = String::from_utf8_lossy(bytes).replace("<color key=\"backgroundColor\" red=\"1\" green=\"1\" blue=\"1\" alpha=\"1\"",
                    &format!("<color key=\"backgroundColor\" red=\"{:.3}\" green=\"{:.3}\" blue=\"{:.3}\" alpha=\"1\"", c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0));
                out.push(("ios/Runner/Base.lproj/LaunchScreen.storyboard".into(), text.into_bytes()));
            }
        }
    }
    out
}

/// The `flutter_launcher_icons` block of pubspec.yaml (the command the Android Adaptive Icon's help names), empty
/// when no icon is chosen.
pub fn launcher_icons_yaml(p: &crate::model::Project) -> String {
    let (Some(android), Some(ios)) = (android_icon(p), ios_icon(p)) else { return String::new() };
    let path = |s: &str| crate::media::export_path(s);
    let mut t = format!("\nflutter_launcher_icons:\n  android: true\n  ios: true\n  remove_alpha_ios: true\n  image_path: \"{}\"\n", path(&android));
    if ios != android { t.push_str(&format!("  image_path_ios: \"{}\"\n", path(&ios))); }
    let fg = setting::assets::ADAPTIVE_ICON.get(p);
    if !fg.is_empty() {
        t.push_str(&format!("  adaptive_icon_foreground: \"{}\"\n", path(&fg)));
        let bg = match background_type(p) {
            "Image" if !setting::assets::ADAPTIVE_BACKGROUND_IMAGE.str(p).is_empty() => path(setting::assets::ADAPTIVE_BACKGROUND_IMAGE.str(p)),
            "Color" => hex6(p, &setting::assets::ADAPTIVE_BACKGROUND).unwrap_or_else(|| "#FFFFFF".into()),
            _ => "#FFFFFF".into(),
        };
        t.push_str(&format!("  adaptive_icon_background: \"{bg}\"\n"));
    }
    t.push_str(&format!("  web:\n    generate: true\n    image_path: \"{}\"\n", path(&ios)));
    t
}

/// The splash the exported app shows on start, as the original's (createNonAuthSplashWidgetConfigCode): its image
/// centred on its background colour, sized and fitted as set, for the minimum duration; then the entry page. The
/// class goes at the end of main.dart; None without a splash image.
pub fn splash_class(p: &crate::model::Project) -> Option<String> {
    let source = setting::assets::SPLASH_IMAGE.get(p);
    if source.trim().is_empty() { return None; }
    let image = if crate::media::is_remote(&source) { format!("Image.network({}", crate::codegen::dart_str(&source)) } else { format!("Image.asset({}", crate::codegen::dart_str(&crate::media::export_path(&source))) };
    let side = |key: &setting::Key, pct: &setting::Key, unit: &setting::Key, axis: &str| match dim(p, key, pct, unit) {
        Some(Dim::Px(v)) => Some(crate::codegen::dart_f32(v)),
        Some(Dim::Percent(v)) => Some(format!("MediaQuery.sizeOf(context).{axis} * {}", crate::codegen::dart_f32(v / 100.0))),
        Some(Dim::Infinite) => Some("double.infinity".into()),
        None => None,
    };
    let mut args = vec![];
    if let Some(w) = side(&setting::assets::SPLASH_WIDTH, &setting::assets::SPLASH_WIDTH_PCT, &setting::assets::SPLASH_WIDTH_UNIT, "width") { args.push(format!("width: {w}")); }
    if let Some(h) = side(&setting::assets::SPLASH_HEIGHT, &setting::assets::SPLASH_HEIGHT_PCT, &setting::assets::SPLASH_HEIGHT_UNIT, "height") { args.push(format!("height: {h}")); }
    let fit = match fit(p) { "Fill" => "fill", "Contain" => "contain", "Fit Width" => "fitWidth", "Fit Height" => "fitHeight", "None" => "none", "Scale Down" => "scaleDown", _ => "cover" };
    args.push(format!("fit: BoxFit.{fit}"));
    let background = dart_color(p, &setting::assets::SPLASH_COLOR).unwrap_or_else(|| "Colors.transparent".into());
    Some(format!("\n/// The splash (App Assets): shown for {ms} ms at least, then the entry page.\nclass SplashScreen extends StatefulWidget {{\n  const SplashScreen({{super.key, required this.child}});\n  final Widget child;\n\n  @override\n  State<SplashScreen> createState() => _SplashScreenState();\n}}\n\nclass _SplashScreenState extends State<SplashScreen> {{\n  bool _showSplashImage = true;\n\n  @override\n  void initState() {{\n    super.initState();\n    Future.delayed(const Duration(milliseconds: {ms}), () {{\n      if (mounted) setState(() => _showSplashImage = false);\n    }});\n  }}\n\n  @override\n  Widget build(BuildContext context) {{\n    if (!_showSplashImage) return widget.child;\n    return Container(\n      color: {background},\n      child: Center(\n        child: {image}, {}),\n      ),\n    );\n  }}\n}}\n",
        args.join(", "), ms = min_duration(p)))
}

#[cfg(test)]
mod export_tests {
    use super::*;

    fn project_with_image() -> (crate::model::Project, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("fullapp-app-assets-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("logo.png");
        image::RgbaImage::from_pixel(64, 64, image::Rgba([0x36, 0x6A, 0xD2, 0xFF])).save(&file).unwrap();
        let mut p = crate::model::project_from_template("Blank", "mytesta");
        let source = file.to_string_lossy().into_owned();
        p.assets.push(source.clone());
        setting::assets::SPLASH_IMAGE.set(&mut p, source.clone());
        (p, file)
    }

    #[test]
    fn the_splash_is_exported_with_its_settings() {
        let (mut p, _) = project_with_image();
        let class = splash_class(&p).unwrap();
        assert!(class.contains("Duration(milliseconds: 1000)") && class.contains("fit: BoxFit.cover") && class.contains("color: Colors.transparent"), "{class}");
        setting::assets::SPLASH_WIDTH.set(&mut p, "200.0");
        setting::assets::SPLASH_HEIGHT_UNIT.set(&mut p, "%");
        setting::assets::SPLASH_HEIGHT_PCT.set(&mut p, "50");
        setting::assets::SPLASH_DURATION.set(&mut p, "1500");
        setting::assets::SPLASH_FIT.set(&mut p, "Contain");
        setting::assets::SPLASH_COLOR.set(&mut p, "Primary");
        let class = splash_class(&p).unwrap();
        assert!(class.contains("width: 200.0, height: MediaQuery.sizeOf(context).height * 0.5, fit: BoxFit.contain"), "{class}");
        assert!(class.contains("Duration(milliseconds: 1500)") && class.contains("color: Color(0xFF4B39EF)"), "{class}");
        let main = crate::codegen::main_file(&p).text;
        assert!(main.contains("builder: (context, child) => SplashScreen(child: child!),"), "{main}");
        assert!(main.contains("class SplashScreen extends StatefulWidget"), "{main}");
        setting::assets::SPLASH_IMAGE.clear(&mut p);
        assert!(splash_class(&p).is_none());
        assert!(!crate::codegen::main_file(&p).text.contains("SplashScreen"));
    }

    #[test]
    fn launcher_and_adaptive_icons_are_exported() {
        let (mut p, file) = project_with_image();
        assert!(icon_files(&p).is_empty() && launcher_icons_yaml(&p).is_empty());
        let source = file.to_string_lossy().into_owned();
        setting::assets::LAUNCHER_ICON.set(&mut p, source.clone());
        let files = icon_files(&p);
        let paths: Vec<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
        assert!(paths.contains(&"android/app/src/main/res/mipmap-xxxhdpi/ic_launcher.png"), "{paths:?}");
        assert!(paths.contains(&"ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-1024x1024@1x.png"), "{paths:?}");
        let ios = &files.iter().find(|(p, _)| p.ends_with("Icon-App-83.5x83.5@2x.png")).unwrap().1;
        let img = image::load_from_memory(ios).unwrap();
        assert_eq!((img.width(), img.height()), (167, 167));
        assert!(launcher_icons_yaml(&p).contains("image_path: \"assets/images/"));
        // The adaptive icon: foreground, colour background.
        setting::assets::ADAPTIVE_ICON.set(&mut p, source.clone());
        setting::assets::ADAPTIVE_BACKGROUND_TYPE.set(&mut p, "Color");
        setting::assets::ADAPTIVE_BACKGROUND.set(&mut p, "#FFFF0000");
        let files = icon_files(&p);
        let xml = |name: &str| String::from_utf8(files.iter().find(|(p, _)| p.ends_with(name)).unwrap().1.clone()).unwrap();
        assert!(xml("mipmap-anydpi-v26/ic_launcher.xml").contains("@color/ic_launcher_background"));
        assert!(xml("values/ic_launcher_background.xml").contains("#FF0000"));
        assert!(launcher_icons_yaml(&p).contains("adaptive_icon_background: \"#FF0000\""));
        // Pre-loading colour: the launch screens.
        setting::assets::PRELOADING_COLOR.set(&mut p, "Primary");
        let files = icon_files(&p);
        assert!(String::from_utf8(files.iter().find(|(p, _)| p.ends_with("values/launch_background.xml")).unwrap().1.clone()).unwrap().contains("#4B39EF"));
        assert!(String::from_utf8(files.iter().find(|(p, _)| p.ends_with("LaunchScreen.storyboard")).unwrap().1.clone()).unwrap().contains("red=\"0.294\""));
    }

    #[test]
    fn app_assets_media_count_as_used() {
        // Download Unused Project Assets off: the images App Assets names are still exported.
        let (mut p, file) = project_with_image();
        let source = file.to_string_lossy().into_owned();
        setting::assets::LAUNCHER_ICON.set(&mut p, source.clone());
        assert_eq!(setting::download::UNUSED_ASSETS.or(&p, "false"), "false");
        assert!(crate::media::export_sources(&p).contains(&source));
        setting::assets::SPLASH_IMAGE.clear(&mut p);
        setting::assets::LAUNCHER_ICON.clear(&mut p);
        assert!(!crate::media::export_sources(&p).contains(&source));
    }

    #[test]
    fn the_error_image_replaces_the_broken_image_icon() {
        let (mut p, file) = project_with_image();
        assert!(error_image_path(&p).is_none());
        setting::assets::ERROR_IMAGE.set(&mut p, file.to_string_lossy().into_owned());
        assert!(error_image_path(&p).unwrap().starts_with("assets/images/"));
    }
}
