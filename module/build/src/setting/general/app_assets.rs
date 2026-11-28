pub use fullapp_build_core::setting::general::app_assets::*;
pub use fullapp_build_core::setting::general::app_assets::{dim};
use crate::studio::FlowApp;
use fullapp_ui::control::*;
use crate::setting::control::{asset_row, color_field, color_field_at, color_of, number_field};
use crate::core::project_setting as setting;
pub use crate::widget::image::error_image_path;
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};

pub const PHONE: egui::Vec2 = egui::Vec2::new(375.0, 812.0);

fn fit_tip(name: &str) -> String {
    match name {
        "Fill" => t!("build-setting-fit-fill"),
        "Contain" => t!("build-setting-fit-contain"),
        "Cover" => t!("build-setting-fit-cover"),
        "Fit Width" => t!("build-setting-fit-width"),
        "Fit Height" => t!("build-setting-fit-height"),
        "None" => t!("build-setting-fit-none"),
        "Scale Down" => t!("build-setting-fit-scale-down"),
        other => FITS.iter().find(|f| f.0 == other).map(|f| f.2.to_string()).unwrap_or_default(),
    }
}

fn background_label(value: &str) -> String {
    match value {
        "Unset" => t!("build-setting-unset"),
        "Color" => t!("build-setting-color"),
        "Image" => t!("build-setting-image"),
        other => other.to_string(),
    }
}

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
    let t = text(ui, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, title, bold(TITLE), color(ui, Role::FormText));
    let mut x = t.right() + 10.5;
    for (glyph_char, name, url) in chips {
        let (rect, clicked) = chip(ui, x, r.center().y, *glyph_char, name, Id::new(("ff_chip", title, *name)));
        if clicked && !url.is_empty() { ui.ctx().open_url(egui::OpenUrl::new_tab(*url)); }
        x = rect.right() + 8.0;
    }
    block(ui, ui.available_width(), 4.0);
    let r = block(ui, ui.available_width(), 17.0);
    text(ui, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, subtitle, regular(SUBTITLE), color(ui, Role::FormTextMuted));
}

fn content(app: &mut FlowApp, ui: &mut Ui) {
    header(ui, &t!("build-setting-page-app-assets"), &t!("build-setting-app-assets-subtitle"), &[(fullapp_ui::control::icon::BOOK_OPEN, &*t!("build-setting-docs"), DOCS)]);
    block(ui, ui.available_width(), 18.0);
    general_card(ui, "assets-splash", &t!("build-setting-splash"), "", |ui| splash(app, ui));
    block(ui, ui.available_width(), 16.5);
    general_card(ui, "assets-launcher", &t!("build-setting-launcher-icon"), "", |ui| { asset_row(app, ui, &setting::assets::LAUNCHER_ICON, &t!("build-setting-app-launcher-icon"), 321.0); });
    block(ui, ui.available_width(), 16.5);
    general_card(ui, "assets-adaptive", &t!("build-setting-android-adaptive-icon"), &t!("build-setting-adaptive-help"), |ui| adaptive(app, ui));
    block(ui, ui.available_width(), 16.5);
    general_card(ui, "assets-error", &t!("build-setting-error-image"), "", |ui| { asset_row(app, ui, &setting::assets::ERROR_IMAGE, &t!("build-setting-error-placeholder-image"), 321.0); });
    block(ui, ui.available_width(), 38.0);
}

fn splash(app: &mut FlowApp, ui: &mut Ui) {
    let top = ui.cursor().top();
    let left = ui.cursor().left();
    let field = asset_row(app, ui, &setting::assets::SPLASH_IMAGE, &t!("build-setting-initial-splash-image"), 321.0);
    let source = setting::assets::SPLASH_IMAGE.get(&app.project);
    if source.is_empty() { return; }
    let p = app.project.scope();
    let x = field.right() + 68.0;
    let [ink, muted, track, panel, chosen_edge, hover] = fullapp_theme::colors(ui, [Role::FormText, Role::FormTextMuted, Role::FormTrack, Role::FormSurface, Role::FormSegmentEdge, Role::BuildSettingGeneralFitHover]);
    text(ui, pos2(x, top + 6.0), Align2::LEFT_CENTER, &t!("build-setting-image-fit"), regular(BODY), muted);
    let group = Rect::from_min_size(pos2(x, top + 23.0), vec2(214.0, 32.0));
    ui.painter().rect_filled(group, 6.0, track);
    let chosen = fit(p);
    for (i, (name, ch, _)) in FITS.iter().enumerate() {
        let cell = Rect::from_center_size(pos2(group.left() + 17.0 + 30.0 * i as f32, group.center().y), vec2(28.0, 28.0));
        let r = ui.interact(cell, Id::new(("splash-fit", i)), Sense::click());
        let on = *name == chosen;
        if on { ui.painter().rect(cell, 5.0, panel, Stroke::new(1.0, chosen_edge), StrokeKind::Inside); }
        else if r.hovered() { ui.painter().rect_filled(cell, 5.0, hover); }
        glyph(ui, cell.center() + vec2(0.0, 1.0), *ch, 14.0, if on { ink } else { muted });
        pointer_tip(ui, &r, &fit_tip(name));
        if r.clicked() { setting::assets::SPLASH_FIT.set(p, name.to_string()); }
    }
    let dec = Digits { decimal: true, max_digits: 18 };
    for (i, (name, key, pct_key, unit_key)) in [(t!("build-setting-width"), setting::assets::SPLASH_WIDTH, setting::assets::SPLASH_WIDTH_PCT, setting::assets::SPLASH_WIDTH_UNIT), (t!("build-setting-height"), setting::assets::SPLASH_HEIGHT, setting::assets::SPLASH_HEIGHT_PCT, setting::assets::SPLASH_HEIGHT_UNIT)].into_iter().enumerate() {
        let fx = x + 178.0 * i as f32;
        text(ui, pos2(fx, top + 81.0), Align2::LEFT_CENTER, &name, regular(BODY), muted);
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
    let lr = text(ui, pos2(mx, top + 81.0), Align2::LEFT_CENTER, &t!("build-setting-min-duration-ms"), regular(BODY), muted);
    tip(ui, Id::new("splash-min-duration-label"), lr, &t!("build-setting-tip-min-duration"));
    number_field(ui, p, &setting::assets::SPLASH_DURATION, Rect::from_min_size(pos2(mx, top + 95.0), vec2(163.0, 32.0)), Digits { decimal: false, max_digits: 18 }, "", None);
    text(ui, pos2(x, top + 153.0), Align2::LEFT_CENTER, &t!("build-setting-background-color"), regular(BODY), muted);
    text(ui, pos2(x + 270.0, top + 153.0), Align2::LEFT_CENTER, &t!("build-setting-pre-loading-color"), regular(BODY), muted);
    color_field(app, ui, &setting::assets::SPLASH_COLOR, Rect::from_min_size(pos2(x, top + 167.0), vec2(253.0, 32.0)), "#00000000", &t!("build-setting-unset"), false);
    color_field_at(app, ui, &setting::assets::PRELOADING_COLOR, Rect::from_min_size(pos2(x + 270.0, top + 167.0), vec2(253.0, 32.0)), "", &t!("build-setting-unset"), false, x - 7.0);
    let right = left + ui.available_width();
    let phone = Rect::from_min_max(pos2(right - 159.0, top + 20.0), pos2(right - 1.0, top + 365.0));
    text(ui, pos2(phone.left() - 1.0, top + 6.0), Align2::LEFT_CENTER, &t!("build-setting-preview"), regular(BODY), muted);
    preview(ui, &app.project, phone);
    ui.allocate_rect(Rect::from_min_max(pos2(left, top), pos2(right, phone.bottom())), Sense::hover());
}

pub fn preview(ui: &Ui, p: &crate::core::model::Project, phone: Rect) {
    let painter = ui.painter().with_clip_rect(phone);
    let bg = color_of(p, &setting::assets::SPLASH_COLOR.or(p, "#00000000")).unwrap_or(Color32::TRANSPARENT);
    painter.rect_filled(phone, 10.0, color(ui, Role::BuildSettingGeneralSplashPhone));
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
    ui.painter().rect_stroke(phone.expand(5.0), 15.0, Stroke::new(10.0, color(ui, Role::FormSurface)), StrokeKind::Middle);
}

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
    let field = asset_row(app, ui, &setting::assets::ADAPTIVE_ICON, &t!("build-setting-foreground-icon"), 321.0);
    if setting::assets::ADAPTIVE_ICON.str(&app.project).is_empty() {
        if had { setting::assets::ADAPTIVE_BACKGROUND_TYPE.clear(app.project.scope()); }
        return;
    }
    let warn = Rect::from_min_size(pos2(left, field.bottom() + 12.0), vec2(357.0, 60.0));
    let [ink, muted] = fullapp_theme::colors(ui, [Role::FormText, Role::FormTextMuted]);
    ui.painter().rect(warn, 6.0, color(ui, Role::CautionFill), Stroke::new(1.0, color(ui, Role::CautionEdge)), StrokeKind::Inside);
    glyph(ui, pos2(warn.left() + 20.0, warn.top() + 20.0), icon::TRIANGLE_ALERT, 14.0, color(ui, Role::Caution));
    let galley = wrapped(ui, &t!("build-setting-foreground-warning"), regular(BODY), ink, warn.width() - 52.0);
    ui.painter().galley(pos2(warn.left() + 38.0, warn.top() + 11.0), galley, ink);
    let x = left + 373.0;
    text(ui, pos2(x, top + 6.0), Align2::LEFT_CENTER, &t!("build-setting-background-type"), regular(BODY), muted);
    let kind = background_type(&app.project);
    let values: Vec<&str> = BACKGROUND_TYPES.iter().copied().filter(|t| kind != "Unset" || *t != "Unset").collect();
    let choices: Vec<String> = values.iter().map(|v| background_label(v)).collect();
    let unset = background_label("Unset");
    if let Some(c) = dropdown(ui, Id::new("adaptive-background-type"), Rect::from_min_size(pos2(x, top + 19.0), vec2(357.0, 32.0)), &background_label(kind), &unset, &choices, None) {
        let value = choices.iter().position(|label| *label == c).map(|i| values[i]).unwrap_or("Unset");
        setting::assets::ADAPTIVE_BACKGROUND_TYPE.set(app.project.scope(), if value == "Unset" { String::new() } else { value.to_string() });
    }
    let kind = background_type(&app.project);
    let mut bottom = warn.bottom();
    match kind {
        "Color" => {
            let l = text(ui, pos2(x, top + 77.0), Align2::LEFT_CENTER, &t!("build-setting-background-color"), regular(BODY), muted);
            tip(ui, Id::new("adaptive-color-label"), l, &t!("build-setting-tip-adaptive-color"));
            color_field(app, ui, &setting::assets::ADAPTIVE_BACKGROUND, Rect::from_min_size(pos2(x, top + 90.0), vec2(357.0, 32.0)), "", &t!("build-setting-unset"), false);
        }
        "Image" => {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(x, top + 71.0), pos2(x + 400.0, top + 200.0))).layout(egui::Layout::top_down(egui::Align::Min)));
            child.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let f = asset_row(app, &mut child, &setting::assets::ADAPTIVE_BACKGROUND_IMAGE, &t!("build-setting-background-icon"), 357.0);
            bottom = bottom.max(f.bottom());
        }
        _ => {}
    }
    if kind == "Color" {
        let pv = Rect::from_min_size(pos2(x + 374.0, top + 19.0), vec2(204.0, 110.0));
        text(ui, pos2(pv.left(), top + 6.0), Align2::LEFT_CENTER, &t!("build-setting-preview"), regular(BODY), muted);
        ui.painter().rect_filled(pv, 6.0, color(ui, Role::FormTrack));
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
    use crate::setting::control::color_name;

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
