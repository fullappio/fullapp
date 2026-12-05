pub mod backdrop;
pub mod chrome;
pub mod control;
pub mod render;

pub use fullapp_i18n as i18n;
pub use fullapp_theme as theme;

use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Rect,
    Response, Sense, Stroke, StrokeKind, TextStyle, Ui, Visuals,
};
use fullapp_theme::{color, Role};
use std::sync::Arc;

pub static LOCALE: fullapp_i18n::Catalog = fullapp_i18n::catalog!("ui");

pub const TITLE_TEXT_SIZE: f32 = chrome::TITLE_TEXT_SIZE;
pub const BODY_SIZE: f32 = 12.0;
pub const LABEL_SIZE: f32 = 12.0;
pub const SECTION_SIZE: f32 = 12.0;
pub const HEADING_SIZE: f32 = 15.0;
pub const SMALL_SIZE: f32 = 11.0;
pub const FIELD_HEIGHT: f32 = 30.0;
pub const FIELD_RADIUS: u8 = 8;

pub const LUCIDE_CHEVRON_DOWN: char = '\u{e06d}';
pub const LUCIDE_CHEVRON_RIGHT: char = '\u{e06f}';
const MATERIAL_SEARCH: &str = "\u{f34b}";

pub static INTER_REGULAR: &[u8] = include_bytes!("../../../asset/Inter-Regular.ttf");
pub static INTER_SEMIBOLD: &[u8] = include_bytes!("../../../asset/Inter-SemiBold.ttf");
pub static INTER_BOLD: &[u8] = include_bytes!("../../../asset/Inter-Bold.ttf");
pub static LUCIDE_LIGHT: &[u8] = include_bytes!("../../../asset/Lucide300.ttf");
pub static MATERIAL_ICONS: &[u8] = include_bytes!("../../../asset/MaterialIcons-Regular.otf");
pub static PRODUCT_SANS_MEDIUM: &[u8] = include_bytes!("../../../asset/Product-Sans-Medium.ttf");

pub fn body_family() -> FontFamily {
    FontFamily::Name("storyboard".into())
}

pub fn inter_tight_family() -> FontFamily {
    FontFamily::Name("inter-tight".into())
}

pub fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn semibold_family() -> FontFamily {
    FontFamily::Name("storyboard-bold".into())
}

pub fn lucide_family() -> FontFamily {
    FontFamily::Name("lucide-light".into())
}

pub fn body(size: f32) -> FontId {
    FontId::new(size, body_family())
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, bold_family())
}

pub fn lucide(size: f32) -> FontId {
    FontId::new(size, lucide_family())
}

pub fn register_fonts(fonts: &mut FontDefinitions) {
    let data = |bytes: &'static [u8]| Arc::new(FontData::from_static(bytes));
    fonts.font_data.insert("ui".into(), data(INTER_REGULAR));
    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    if !proportional.iter().any(|name| name == "ui") {
        proportional.insert(0, "ui".into());
    }
    let proportional = fonts.families[&FontFamily::Proportional].clone();
    let behind = |first: &str| {
        let mut names = vec![first.to_owned()];
        names.extend(proportional.iter().filter(|name| *name != first).cloned());
        names
    };
    fonts.font_data.insert("ui-bold".into(), data(INTER_BOLD));
    fonts.families.insert(bold_family(), behind("ui-bold"));
    fonts.font_data.insert("storyboard".into(), data(INTER_REGULAR));
    fonts.families.insert(body_family(), behind("storyboard"));
    fonts.font_data.insert("storyboard-bold".into(), data(INTER_SEMIBOLD));
    fonts.families.insert(semibold_family(), behind("storyboard-bold"));
    fonts.font_data.insert("lucide-light".into(), data(LUCIDE_LIGHT));
    fonts.families.insert(lucide_family(), vec!["lucide-light".into()]);
    fonts.font_data.insert("material".into(), data(MATERIAL_ICONS));
    fonts.families.insert(FontFamily::Name("material".into()), vec!["material".into()]);
    fonts.font_data.insert("product-sans".into(), data(PRODUCT_SANS_MEDIUM));
    fonts.families.insert(FontFamily::Name("product-sans".into()), vec!["product-sans".into()]);
}

pub fn product_sans(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("product-sans".into()))
}

pub fn visuals(light: bool) -> Visuals {
    let theme = fullapp_theme::of(!light);
    let c = |role: Role| theme.get(role);
    let mut v = Visuals::dark();
    v.dark_mode = !light;
    v.panel_fill = c(Role::BgWindow);
    v.window_fill = c(Role::SurfacePanel);
    v.extreme_bg_color = c(Role::SurfaceRaised);
    v.faint_bg_color = c(Role::SurfaceRaised);
    v.code_bg_color = c(Role::SurfaceRaised);
    v.window_stroke = Stroke::new(1.0, c(Role::Line));
    v.override_text_color = Some(c(Role::Text));
    v.selection.bg_fill = c(Role::Accent);
    v.selection.stroke.color = c(Role::SelectionEdge);
    v.hyperlink_color = c(Role::AccentHover);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = c(Role::WidgetFill);
    w.noninteractive.weak_bg_fill = c(Role::WidgetFill);
    w.noninteractive.bg_stroke = Stroke::new(1.0, c(Role::Line));
    w.noninteractive.fg_stroke.color = c(Role::WidgetText);
    w.inactive.bg_fill = c(Role::SurfaceRaised);
    w.inactive.weak_bg_fill = c(Role::SurfaceRaised);
    w.inactive.fg_stroke.color = c(Role::WidgetInactiveText);
    w.hovered.bg_fill = c(Role::WidgetHoverFill);
    w.hovered.weak_bg_fill = c(Role::Hover);
    w.hovered.bg_stroke.color = c(Role::WidgetHoverEdge);
    w.hovered.fg_stroke.color = c(Role::WidgetHoverText);
    w.active.bg_fill = c(Role::WidgetActiveFill);
    w.active.weak_bg_fill = c(Role::Accent);
    w.active.bg_stroke.color = c(Role::WidgetActiveText);
    w.active.fg_stroke.color = c(Role::WidgetActiveText);
    w.open.bg_fill = c(Role::WidgetFill);
    w.open.weak_bg_fill = c(Role::WidgetOpenFill);
    w.open.bg_stroke.color = c(Role::WidgetOpenEdge);
    w.open.fg_stroke.color = c(Role::WidgetOpenText);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = CornerRadius::same(chrome::CONTROL_RADIUS);
    }
    v.window_corner_radius = CornerRadius::same(chrome::PANEL_RADIUS);
    v.menu_corner_radius = CornerRadius::same(FIELD_RADIUS);
    if light {
        let light_shadows = Visuals::light();
        v.window_shadow = light_shadows.window_shadow;
        v.popup_shadow = light_shadows.popup_shadow;
    }
    v
}

pub fn style(light: bool) -> egui::Style {
    let mut style = egui::Style {
        visuals: visuals(light),
        ..Default::default()
    };
    style.spacing.item_spacing = vec2(8.0, 6.0);
    style.spacing.button_padding = vec2(8.0, 4.0);
    style.spacing.interact_size.y = 24.0;
    for (text_style, font) in [
        (TextStyle::Body, body(BODY_SIZE)),
        (TextStyle::Button, body(BODY_SIZE)),
        (TextStyle::Small, body(SMALL_SIZE)),
        (TextStyle::Heading, bold(HEADING_SIZE)),
        (TextStyle::Monospace, FontId::monospace(11.5)),
    ] {
        style.text_styles.insert(text_style, font);
    }
    style
}

pub fn card(ui: &Ui) -> Rect {
    chrome::side_card(ui, !ui.visuals().dark_mode)
}

pub fn heading(ui: &mut Ui, text: &str) -> Response {
    ui.label(egui::RichText::new(text).font(bold(HEADING_SIZE)).color(color(ui, Role::Text)))
}

pub fn field_label(ui: &mut Ui, text: &str) -> Response {
    ui.label(egui::RichText::new(text).size(LABEL_SIZE).color(color(ui, Role::TextMuted)))
}

pub fn row<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.vertical(|ui| {
        field_label(ui, label);
        ui.horizontal_wrapped(add).inner
    })
    .inner
}

pub fn section_head(ui: &mut Ui, title: &str, open: bool) -> (Response, Rect, f32) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
    let galley = ui.painter().text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        title,
        bold(SECTION_SIZE),
        color(ui, Role::Text),
    );
    let chevron = if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT };
    ui.painter().text(
        rect.right_center() - vec2(8.0, 0.0),
        Align2::CENTER_CENTER,
        chevron.to_string(),
        lucide(13.5),
        color(ui, Role::TextMuted),
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::CollapsingHeader, true, open, title)
    });
    (response, rect, galley.width())
}

pub fn section<R>(
    ui: &mut Ui,
    title: &str,
    default_open: bool,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    ui.add_space(6.0);
    let id = ui.make_persistent_id(("fullapp-section", title));
    let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(default_open);
    let (head, _, _) = section_head(ui, title, open);
    if head.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(id, open));
    }
    let inner = open.then(|| {
        ui.spacing_mut().item_spacing.y = 6.0;
        add(ui)
    });
    ui.add_space(2.0);
    separator(ui);
    inner
}

pub fn separator(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 7.0), Sense::hover());
    ui.painter().hline(rect.x_range(), rect.center().y, Stroke::new(1.0, color(ui, Role::Line)));
}

pub fn dropdown<R>(ui: &mut Ui, text: &str, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let (rect, response) = dropdown_button(ui, text);
    egui::Popup::menu(&response)
        .style(popup_style(ui))
        .show(|ui| {
            ui.set_min_width(rect.width() - 12.0);
            add(ui)
        })
        .map(|r| r.inner)
}

pub fn popup_style(ui: &Ui) -> egui::style::StyleModifier {
    let mut style = ui.style().as_ref().clone();
    egui::containers::menu::menu_style(&mut style);
    style.into()
}

pub fn dropdown_button(ui: &mut Ui, text: &str) -> (Rect, Response) {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), FIELD_HEIGHT), Sense::click());
    let edge = if response.hovered() { Role::FieldEdgeHover } else { Role::FieldEdge };
    ui.painter().rect(
        rect,
        FIELD_RADIUS,
        Color32::TRANSPARENT,
        Stroke::new(1.0, color(ui, edge)),
        StrokeKind::Inside,
    );
    let clip = Rect::from_min_max(rect.min, pos2(rect.right() - 28.0, rect.bottom()));
    ui.painter().with_clip_rect(clip).text(
        rect.left_center() + vec2(10.0, 0.0),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(SECTION_SIZE),
        color(ui, Role::Text),
    );
    ui.painter().text(
        rect.right_center() - vec2(16.0, 0.0),
        Align2::CENTER_CENTER,
        LUCIDE_CHEVRON_DOWN.to_string(),
        lucide(14.0),
        color(ui, Role::TextMuted),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, text));
    (rect, response)
}

pub fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    let accent = color(ui, Role::Accent);
    toggle_with_color(ui, on, accent)
}

pub fn toggle_with_color(ui: &mut Ui, on: &mut bool, on_color: Color32) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(34.0, 20.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool(response.id, *on);
    let fill = lerp_color(color(ui, Role::SwitchOff), on_color, t);
    ui.painter().rect_filled(rect, CornerRadius::same(10), fill);
    let x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, t);
    ui.painter().circle_filled(pos2(x, rect.center().y), 7.0, color(ui, Role::Knob));
    response
}

pub fn switch_line(ui: &mut Ui, label: &str, bold_label: bool, value: &mut bool) -> Response {
    let before = ui.spacing().interact_size.y;
    ui.spacing_mut().interact_size.y = 34.0;
    let response = ui
        .horizontal(|ui| {
            ui.spacing_mut().interact_size.y = before;
            let text = if bold_label {
                egui::RichText::new(label).font(bold(SECTION_SIZE)).color(color(ui, Role::Text))
            } else {
                egui::RichText::new(label).size(LABEL_SIZE).color(color(ui, Role::TextMuted))
            };
            ui.label(text);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                toggle(ui, value)
            })
            .inner
        })
        .inner;
    ui.spacing_mut().interact_size.y = before;
    response
}

pub fn segmented_icons(
    ui: &mut Ui,
    id: impl std::hash::Hash,
    options: &[(char, FontId, &str)],
    selected: usize,
) -> Option<usize> {
    let id = ui.make_persistent_id(id);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), FIELD_HEIGHT), Sense::hover());
    ui.painter().rect(
        rect,
        FIELD_RADIUS,
        color(ui, Role::SegmentWell),
        Stroke::new(1.0, color(ui, Role::SegmentEdge)),
        StrokeKind::Inside,
    );
    let w = (rect.width() - 6.0) / options.len().max(1) as f32;
    let mut picked = None;
    for (i, (glyph, font, tip)) in options.iter().enumerate() {
        let r = Rect::from_min_size(rect.min + vec2(3.0 + w * i as f32, 3.0), vec2(w, rect.height() - 6.0));
        let response = ui.interact(r, id.with(i), Sense::click());
        let on = i == selected;
        if on {
            paint_chip(ui, r, Role::SegmentChip, Some(Role::SegmentChipEdge));
        }
        let tint = color(ui, if on || response.hovered() { Role::Text } else { Role::TextMuted });
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            glyph.to_string(),
            font.clone(),
            tint,
        );
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, *tip)
        });
        if response.on_hover_text(*tip).clicked() && !on {
            picked = Some(i);
        }
    }
    picked
}

pub fn segmented(
    ui: &mut Ui,
    id: impl std::hash::Hash,
    labels: &[(Option<(char, FontFamily)>, &str)],
    selected: usize,
) -> usize {
    let id = ui.make_persistent_id(id);
    let mut chosen = selected;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    ui.painter().rect_filled(rect, FIELD_RADIUS, color(ui, Role::SurfaceRaised));
    let width = (rect.width() - 6.0) / labels.len().max(1) as f32;
    for (i, (icon, label)) in labels.iter().enumerate() {
        let r = Rect::from_min_size(
            rect.min + vec2(3.0 + i as f32 * width, 3.0),
            vec2(width, rect.height() - 6.0),
        );
        let on = selected == i;
        let response = ui.interact(r, id.with(i), Sense::click());
        if on {
            paint_chip(ui, r, Role::SegmentChipPlain, None);
        }
        let font = if on { bold(LABEL_SIZE) } else { FontId::proportional(LABEL_SIZE) };
        let colour = color(ui, if on { Role::Text } else { Role::TextMuted });
        let text_w = ui.painter().layout_no_wrap(label.to_string(), font.clone(), colour).size().x;
        let icon_w = if icon.is_some() { 20.0 } else { 0.0 };
        let left = r.center().x - (text_w + icon_w) / 2.0;
        if let Some((glyph, family)) = icon {
            ui.painter().text(
                pos2(left + 7.0, r.center().y),
                Align2::CENTER_CENTER,
                glyph.to_string(),
                FontId::new(13.0, family.clone()),
                colour,
            );
        }
        ui.painter().text(pos2(left + icon_w, r.center().y), Align2::LEFT_CENTER, *label, font, colour);
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, *label)
        });
        if response.clicked() {
            chosen = i;
        }
    }
    chosen
}

pub fn accent_button(ui: &mut Ui, glyph: Option<(char, FontFamily)>, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    paint_accent_button(ui, rect, &response, glyph, label);
    response
}

pub fn paint_accent_button(
    ui: &Ui,
    rect: Rect,
    response: &Response,
    glyph: Option<(char, FontFamily)>,
    label: &str,
) {
    let enabled = ui.is_enabled();
    let fill = color(ui, if response.hovered() && enabled { Role::AccentHover } else { Role::Accent });
    let ink = color(ui, Role::AccentText);
    ui.painter().rect_filled(rect, FIELD_RADIUS, fill);
    let font = bold(BODY_SIZE);
    let text_w = ui.painter().layout_no_wrap(label.to_string(), font.clone(), ink).size().x;
    let icon_w = if glyph.is_some() { 20.0 } else { 0.0 };
    let left = rect.center().x - (text_w + icon_w) / 2.0;
    if let Some((g, family)) = glyph {
        ui.painter().text(
            pos2(left + 7.0, rect.center().y),
            Align2::CENTER_CENTER,
            g.to_string(),
            FontId::new(14.0, family),
            ink,
        );
    }
    ui.painter().text(pos2(left + icon_w, rect.center().y), Align2::LEFT_CENTER, label, font, ink);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
}

pub fn outline_button(ui: &mut Ui, glyph: Option<(char, FontFamily)>, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    let hovered = response.hovered() && ui.is_enabled();
    ui.painter().rect(
        rect,
        FIELD_RADIUS,
        if hovered { color(ui, Role::Hover) } else { Color32::TRANSPARENT },
        Stroke::new(1.0, color(ui, if hovered { Role::FieldEdgeHover } else { Role::FieldEdge })),
        StrokeKind::Inside,
    );
    let colour = color(ui, if ui.is_enabled() { Role::Text } else { Role::TextMuted });
    let font = FontId::proportional(BODY_SIZE);
    let text_w = ui.painter().layout_no_wrap(label.to_string(), font.clone(), colour).size().x;
    let icon_w = if glyph.is_some() { 20.0 } else { 0.0 };
    let left = rect.center().x - (text_w + icon_w) / 2.0;
    if let Some((g, family)) = glyph {
        ui.painter().text(
            pos2(left + 7.0, rect.center().y),
            Align2::CENTER_CENTER,
            g.to_string(),
            FontId::new(14.0, family),
            colour,
        );
    }
    ui.painter().text(pos2(left + icon_w, rect.center().y), Align2::LEFT_CENTER, label, font, colour);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label));
    response
}

pub fn icon_button(ui: &mut Ui, glyph: char, font: FontId, tip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
    let enabled = ui.is_enabled();
    if response.hovered() && enabled {
        ui.painter().rect_filled(rect, chrome::CONTROL_RADIUS, color(ui, Role::SurfaceRaised));
    }
    let colour = color(ui, if enabled { Role::Text } else { Role::TextMuted });
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph.to_string(), font, colour);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, tip));
    if tip.is_empty() {
        response
    } else {
        response.on_hover_text(tip)
    }
}

pub fn search_box(ui: &mut Ui, text: &mut String, hint: &str) -> egui::InnerResponse<Response> {
    let fill = color(ui, Role::SurfacePanel);
    let edge = color(ui, Role::Line);
    let muted = color(ui, Role::TextMuted);
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, edge))
        .corner_radius(FIELD_RADIUS)
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.spacing_mut().interact_size.y = 20.0;
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(MATERIAL_SEARCH)
                        .family(FontFamily::Name("material".into()))
                        .size(14.0)
                        .color(muted),
                );
                let clear = !text.is_empty();
                let width = ui.available_width() - if clear { 22.0 } else { 0.0 };
                let response = ui.add(
                    egui::TextEdit::singleline(text)
                        .hint_text(hint)
                        .frame(false)
                        .desired_width(width),
                );
                if clear
                    && ui
                        .add(
                            egui::Button::new(egui::RichText::new("✕").size(12.0).color(muted))
                                .frame(false),
                        )
                        .clicked()
                {
                    text.clear();
                }
                response
            })
            .inner
        })
}

pub fn text_field(ui: &mut Ui, text: &mut String) -> Response {
    let width = ui.available_width();
    ui.add_sized(
        [width, 30.0],
        egui::TextEdit::singleline(text).vertical_align(egui::Align::Center),
    )
}

pub fn pill(ui: &Ui, rect: Rect) {
    ui.painter().rect(
        rect,
        CornerRadius::same(10),
        color(ui, Role::SurfacePanel),
        Stroke::new(1.0, color(ui, Role::Line)),
        StrokeKind::Inside,
    );
}

pub fn pill_button(ui: &mut Ui, rect: Rect, id: egui::Id, text: &str, font: FontId) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(chrome::CONTROL_RADIUS), color(ui, Role::SurfaceRaised));
    }
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, font, color(ui, Role::Text));
    response
}

pub fn slider(ui: &mut Ui, value: &mut f64, name: &str) -> Response {
    let width = ui.spacing().slider_width;
    let (rect, mut response) = ui.allocate_exact_size(vec2(width, 20.0), Sense::click_and_drag());
    let (left, right) = (rect.left() + 8.0, rect.right() - 8.0);
    if let Some(pos) = response
        .interact_pointer_pos()
        .filter(|_| response.dragged() || response.clicked())
    {
        let v = (((pos.x - left) / (right - left)) as f64).clamp(0.0, 1.0);
        let v = (v * 100.0).round() / 100.0;
        if v != *value {
            *value = v;
            response.mark_changed();
        }
    }
    paint_slider(ui, rect, *value as f32);
    response.widget_info(|| egui::WidgetInfo::slider(true, *value, name));
    response
}

pub fn paint_slider(ui: &Ui, rect: Rect, share: f32) {
    let (left, right) = (rect.left() + 8.0, rect.right() - 8.0);
    let x = left + (right - left) * share.clamp(0.0, 1.0);
    let y = rect.center().y;
    let p = ui.painter();
    p.rect_filled(Rect::from_min_max(pos2(left, y - 2.0), pos2(right, y + 2.0)), 2, color(ui, Role::SliderRail));
    p.rect_filled(Rect::from_min_max(pos2(left, y - 2.0), pos2(x, y + 2.0)), 2, color(ui, Role::Accent));
    p.circle_filled(pos2(x, y), 7.0, color(ui, Role::Knob));
    if !ui.visuals().dark_mode {
        p.circle_stroke(pos2(x, y), 7.0, Stroke::new(1.0, color(ui, Role::FieldEdgeHover)));
    }
}

fn paint_chip(ui: &Ui, rect: Rect, fill: Role, dark_edge: Option<Role>) {
    let edge = if ui.visuals().dark_mode {
        dark_edge.map_or(Stroke::NONE, |edge| Stroke::new(1.0, color(ui, edge)))
    } else {
        Stroke::new(1.0, color(ui, Role::Line))
    };
    let fill = color(ui, fill);
    ui.painter().rect(rect, chrome::CONTROL_RADIUS, fill, edge, StrokeKind::Inside);
}


pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let [ar, ag, ab, aa] = a.to_array();
    let [br, bg, bb, ba] = b.to_array();
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgba_premultiplied(mix(ar, br), mix(ag, bg), mix(ab, bb), mix(aa, ba))
}

pub const ROW_SIZE: f32 = 12.0;

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, semibold_family())
}

pub fn field_frame(ui: &Ui, rect: Rect, hovered: bool) {
    ui.painter().rect(
        rect,
        FIELD_RADIUS,
        color(ui, Role::FieldFill),
        Stroke::new(1.0, color(ui, if hovered { Role::FieldEdgeHover } else { Role::FieldEdge })),
        StrokeKind::Inside,
    );
}

pub fn pill_divider(ui: &Ui, pill: Rect, x: f32) {
    ui.painter().line_segment(
        [pos2(x, pill.top() + 10.0), pos2(x, pill.bottom() - 10.0)],
        Stroke::new(1.0, color(ui, Role::Line)),
    );
}

pub fn pill_toggle(ui: &mut Ui, rect: Rect, id: egui::Id, glyph: &str, font: FontId, on: bool, tip: &str) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    if on || response.hovered() {
        ui.painter().rect_filled(rect, chrome::CONTROL_RADIUS, color(ui, Role::SurfaceRaised));
    }
    let colour = color(ui, if on { Role::Text } else { Role::TextMuted });
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph, font, colour);
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, tip));
    if tip.is_empty() {
        response
    } else {
        response.on_hover_text(tip)
    }
}


pub fn outlined_icon_button(ui: &mut Ui, glyph: char, tip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    ui.painter().rect(
        rect,
        8,
        if response.hovered() { color(ui, Role::SurfaceRaised) } else { Color32::TRANSPARENT },
        Stroke::new(1.0, color(ui, Role::IconButtonEdge)),
        StrokeKind::Inside,
    );
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), color(ui, Role::Text));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), tip));
    response.on_hover_text(tip)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn old_visuals(light: bool) -> Visuals {
        const BG: Color32 = Color32::from_rgb(0x13, 0x14, 0x16);
        const PANEL: Color32 = Color32::from_rgb(0x17, 0x18, 0x1C);
        const PANEL2: Color32 = Color32::from_rgb(0x1E, 0x20, 0x24);
        const BORDER: Color32 = Color32::from_rgb(0x2A, 0x2C, 0x31);
        const TEXT: Color32 = Color32::from_rgb(0xE6, 0xE7, 0xEA);
        const ACCENT: Color32 = Color32::from_rgb(0x00, 0xBF, 0x9C);
        const ACCENT_HI: Color32 = Color32::from_rgb(0x48, 0xCA, 0xB1);
        const HOVER: Color32 = Color32::from_rgb(0x2A, 0x2C, 0x33);
        let mut v = Visuals::dark();
        v.panel_fill = BG;
        v.window_fill = PANEL;
        v.extreme_bg_color = PANEL2;
        v.faint_bg_color = PANEL2;
        v.code_bg_color = PANEL2;
        v.window_stroke = Stroke::new(1.0, BORDER);
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = ACCENT;
        v.hyperlink_color = ACCENT_HI;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        v.widgets.inactive.weak_bg_fill = PANEL2;
        v.widgets.inactive.bg_fill = PANEL2;
        v.widgets.hovered.weak_bg_fill = HOVER;
        v.widgets.active.weak_bg_fill = ACCENT;
        for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = CornerRadius::same(chrome::CONTROL_RADIUS);
        }
        v.window_corner_radius = CornerRadius::same(chrome::PANEL_RADIUS);
        v.menu_corner_radius = CornerRadius::same(FIELD_RADIUS);
        if !light {
            return v;
        }
        let light_shadows = Visuals::light();
        v.dark_mode = false;
        v.window_shadow = light_shadows.window_shadow;
        v.popup_shadow = light_shadows.popup_shadow;
        let c = fullapp_theme::recolour;
        for color in [&mut v.panel_fill, &mut v.window_fill, &mut v.extreme_bg_color, &mut v.faint_bg_color, &mut v.code_bg_color, &mut v.window_stroke.color, &mut v.selection.stroke.color] {
            *color = c(*color);
        }
        v.override_text_color = v.override_text_color.map(c);
        for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.bg_fill = c(w.bg_fill);
            w.weak_bg_fill = c(w.weak_bg_fill);
            w.bg_stroke.color = c(w.bg_stroke.color);
            w.fg_stroke.color = c(w.fg_stroke.color);
        }
        v
    }

    #[test]
    fn the_themed_visuals_are_the_old_ones_dark_and_light() {
        assert_eq!(visuals(false), old_visuals(false));
        assert_eq!(visuals(true), old_visuals(true));
    }

    #[test]
    fn every_key_exists_in_every_language_and_every_used_key_exists() {
        assert_eq!(fullapp_i18n::check::problems(&LOCALE), Vec::<String>::new());
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        assert_eq!(fullapp_i18n::check::unknown_keys(&LOCALE, &src), Vec::<String>::new());
    }

    #[test]
    fn no_hardcoded_label_and_no_colour_literal_in_the_interface_code() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        assert_eq!(fullapp_i18n::check::hardcoded_labels(&src), Vec::<String>::new());
        assert_eq!(fullapp_theme::guard::literal_colours(&src), Vec::<String>::new());
    }

    #[test]
    fn every_family_the_controls_use_is_registered() {
        let mut fonts = FontDefinitions::default();
        register_fonts(&mut fonts);
        for family in [body_family(), bold_family(), semibold_family(), lucide_family()] {
            assert!(fonts.families.contains_key(&family), "{family:?}");
        }
        let ctx = egui::Context::default();
        ctx.set_fonts(fonts);
        let _ = ctx.run(Default::default(), |ctx| {
            ctx.set_style(style(true));
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut on = true;
                let mut text = String::new();
                section(ui, "Visibility", true, |ui| {
                    switch_line(ui, "Safe Area", false, &mut on);
                    search_box(ui, &mut text, "Search").inner;
                    dropdown(ui, "Gradient Presets", |_| ());
                    segmented(ui, "kind", &[(None, "Gradient"), (None, "Solid")], 0);
                    accent_button(ui, None, "Export All");
                });
            });
        });
    }
}
