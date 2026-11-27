//! FullApp's interface: the fonts, the egui style and the controls of Build, shared by the three
//! studios so that Build, Design and Screen look like one application.
//!
//! The controls take their colours from the dark palette of [`crate::chrome`] and follow
//! `ui.visuals().dark_mode`: in a light studio they use the light counterparts given by
//! [`crate::chrome::recolour`]. Build always draws dark and recolours its whole frame afterwards, so
//! there they paint exactly the dark values.

pub mod backdrop;
pub mod chrome;
pub mod control;
pub mod render;

use crate::chrome::{self, ACCENT, ACCENT_HI, BG, BORDER, HOVER, MUTED, PANEL, PANEL2, TEXT};
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Rect,
    Response, Sense, Stroke, StrokeKind, TextStyle, Ui, Visuals,
};
use std::sync::Arc;

/// Every label and button of the title bar.
pub const TITLE_TEXT_SIZE: f32 = chrome::TITLE_TEXT_SIZE;
/// Body text and the value inside a field.
pub const BODY_SIZE: f32 = 13.0;
/// The muted caption above a field or beside a switch ("Background Color", "Safe Area").
pub const LABEL_SIZE: f32 = 12.5;
/// A section head of a panel ("Visibility", "Page (Scaffold) Properties").
pub const SECTION_SIZE: f32 = 13.5;
/// The title of a panel or a dialog ("Screenshots", "Properties").
pub const HEADING_SIZE: f32 = 15.0;
/// Hints and secondary lines.
pub const SMALL_SIZE: f32 = 11.5;
/// Height of a field, a dropdown and a segmented control.
pub const FIELD_HEIGHT: f32 = 32.0;
/// Corner radius of a field, a dropdown, a segmented control and a wide button.
pub const FIELD_RADIUS: u8 = 8;
/// The switch's track when off.
pub const SWITCH_OFF: Color32 = Color32::from_rgb(0x3A, 0x3C, 0x42);
/// Outline of a dropdown, and when hovered.
pub const FIELD_EDGE: Color32 = Color32::from_rgb(0x33, 0x3C, 0x43);
pub const FIELD_EDGE_HOVER: Color32 = Color32::from_rgb(0x45, 0x4D, 0x55);
/// A segmented control's well and edge, and its selected chip.
pub const SEGMENT_WELL: Color32 = Color32::from_rgb(0x1C, 0x20, 0x26);
pub const SEGMENT_EDGE: Color32 = Color32::from_rgb(0x26, 0x2C, 0x32);
pub const SEGMENT_CHIP: Color32 = Color32::from_rgb(0x11, 0x12, 0x15);
pub const SEGMENT_CHIP_EDGE: Color32 = Color32::from_rgb(0x22, 0x27, 0x2D);
pub const SEGMENT_TEXT_CHIP: Color32 = Color32::from_rgb(0x14, 0x15, 0x18);

pub const LUCIDE_CHEVRON_DOWN: char = '\u{e06d}';
pub const LUCIDE_CHEVRON_RIGHT: char = '\u{e06f}';
const MATERIAL_SEARCH: &str = "\u{f34b}";

pub static INTER_REGULAR: &[u8] = include_bytes!("../../../assets/Inter-Regular.ttf");
pub static INTER_SEMIBOLD: &[u8] = include_bytes!("../../../assets/Inter-SemiBold.ttf");
pub static INTER_BOLD: &[u8] = include_bytes!("../../../assets/Inter-Bold.ttf");
pub static LUCIDE_LIGHT: &[u8] = include_bytes!("../../../assets/Lucide300.ttf");
pub static MATERIAL_ICONS: &[u8] = include_bytes!("../../../assets/MaterialIcons-Regular.otf");
/// Product Sans Medium: the original's headings (the run menu's "Test, Run & Publish", its dialogs).
/// Copied byte for byte from its bundle (`flutter_assets/assets/fonts/Product-Sans-Medium.ttf`,
/// SHA-256 54021008b8cb8f6e8c7da9dc22408ddff27dbb0c2d71b5d7d34ce08d064022b0), as Inter and Lucide are.
pub static PRODUCT_SANS_MEDIUM: &[u8] = include_bytes!("../../../assets/Product-Sans-Medium.ttf");

/// Inter, regular: the text of the whole interface.
pub fn body_family() -> FontFamily {
    FontFamily::Name("storyboard".into())
}

/// Inter, bold: section heads, selected tabs, buttons.
pub fn inter_tight_family() -> FontFamily {
    FontFamily::Name("inter-tight".into())
}

pub fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

/// Inter, semibold.
pub fn semibold_family() -> FontFamily {
    FontFamily::Name("storyboard-bold".into())
}

/// Lucide at its light weight, the chevrons and most icons of the panels.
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

/// Register Inter (regular, semibold, bold), Lucide and the Material icons under the families the
/// controls use. Call it after any fallback was added to the proportional family.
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

/// Product Sans Medium, the original's heading face.
pub fn product_sans(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("product-sans".into()))
}

/// A colour of the dark palette, or its light counterpart in a light `ui`.
pub fn tone(ui: &Ui, dark: Color32) -> Color32 {
    chrome::color(dark, !ui.visuals().dark_mode)
}

/// Build's visuals; the light ones are the same colours recoloured.
pub fn visuals(light: bool) -> Visuals {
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
    if !light {
        return v;
    }
    let light_shadows = Visuals::light();
    v.dark_mode = false;
    v.window_shadow = light_shadows.window_shadow;
    v.popup_shadow = light_shadows.popup_shadow;
    let c = chrome::recolour;
    for color in [
        &mut v.panel_fill,
        &mut v.window_fill,
        &mut v.extreme_bg_color,
        &mut v.faint_bg_color,
        &mut v.code_bg_color,
        &mut v.window_stroke.color,
        &mut v.selection.stroke.color,
    ] {
        *color = c(*color);
    }
    v.override_text_color = v.override_text_color.map(c);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.bg_fill = c(w.bg_fill);
        w.weak_bg_fill = c(w.weak_bg_fill);
        w.bg_stroke.color = c(w.bg_stroke.color);
        w.fg_stroke.color = c(w.fg_stroke.color);
    }
    v
}

/// The style of a studio: Build's visuals and spacing, Inter for every text style.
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
        (TextStyle::Monospace, FontId::monospace(12.0)),
    ] {
        style.text_styles.insert(text_style, font);
    }
    style
}

/// A panel's card: the inset surface with its border (Build's left and right panels).
pub fn card(ui: &Ui) -> Rect {
    chrome::side_card(ui, !ui.visuals().dark_mode)
}

/// A panel's title ("Widget Tree", "Screenshots", "Properties").
pub fn heading(ui: &mut Ui, text: &str) -> Response {
    ui.label(egui::RichText::new(text).font(bold(HEADING_SIZE)).color(tone(ui, TEXT)))
}

/// The muted caption above a field.
pub fn field_label(ui: &mut Ui, text: &str) -> Response {
    ui.label(egui::RichText::new(text).size(LABEL_SIZE).color(tone(ui, MUTED)))
}

/// A caption above its controls.
pub fn row<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.vertical(|ui| {
        field_label(ui, label);
        ui.horizontal_wrapped(add).inner
    })
    .inner
}

/// A section head: bold title, chevron on the right. Returns the head's response, its rect and the
/// title's width (for a control placed beside the title).
pub fn section_head(ui: &mut Ui, title: &str, open: bool) -> (Response, Rect, f32) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
    let galley = ui.painter().text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        title,
        bold(SECTION_SIZE),
        tone(ui, TEXT),
    );
    let chevron = if open { LUCIDE_CHEVRON_DOWN } else { LUCIDE_CHEVRON_RIGHT };
    ui.painter().text(
        rect.right_center() - vec2(8.0, 0.0),
        Align2::CENTER_CENTER,
        chevron.to_string(),
        lucide(15.0),
        tone(ui, MUTED),
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::CollapsingHeader, true, open, title)
    });
    (response, rect, galley.width())
}

/// A folding section as in Build's properties panel: head, unindented body, separator. The open
/// state is kept in the `ui`'s memory under `title`.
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

/// A full-width hairline in the panel's border colour.
pub fn separator(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 7.0), Sense::hover());
    ui.painter().hline(rect.x_range(), rect.center().y, Stroke::new(1.0, tone(ui, BORDER)));
}

/// The outlined button that opens a menu below it, as wide as the panel.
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

/// The style of a menu opened from `ui`: the studio's own (light or dark), not the host's.
pub fn popup_style(ui: &Ui) -> egui::style::StyleModifier {
    let mut style = ui.style().as_ref().clone();
    egui::containers::menu::menu_style(&mut style);
    style.into()
}

/// A dropdown's button alone, for a caller that opens its own popup.
pub fn dropdown_button(ui: &mut Ui, text: &str) -> (Rect, Response) {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), FIELD_HEIGHT), Sense::click());
    let edge = if response.hovered() { FIELD_EDGE_HOVER } else { FIELD_EDGE };
    ui.painter().rect(
        rect,
        FIELD_RADIUS,
        Color32::TRANSPARENT,
        Stroke::new(1.0, tone(ui, edge)),
        StrokeKind::Inside,
    );
    let clip = Rect::from_min_max(rect.min, pos2(rect.right() - 28.0, rect.bottom()));
    ui.painter().with_clip_rect(clip).text(
        rect.left_center() + vec2(10.0, 0.0),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(SECTION_SIZE),
        tone(ui, TEXT),
    );
    ui.painter().text(
        rect.right_center() - vec2(16.0, 0.0),
        Align2::CENTER_CENTER,
        LUCIDE_CHEVRON_DOWN.to_string(),
        lucide(14.0),
        tone(ui, MUTED),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, text));
    (rect, response)
}

/// Build's switch in the accent colour.
pub fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    toggle_with_color(ui, on, ACCENT)
}

/// Build's switch: a 34 × 20 track, a white knob.
pub fn toggle_with_color(ui: &mut Ui, on: &mut bool, on_color: Color32) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(34.0, 20.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool(response.id, *on);
    let fill = lerp_color(tone(ui, SWITCH_OFF), on_color, t);
    ui.painter().rect_filled(rect, CornerRadius::same(10), fill);
    let x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, t);
    ui.painter().circle_filled(pos2(x, rect.center().y), 7.0, Color32::WHITE);
    response
}

/// A label on the left and a switch on the right.
pub fn switch_line(ui: &mut Ui, label: &str, bold_label: bool, value: &mut bool) -> Response {
    let before = ui.spacing().interact_size.y;
    ui.spacing_mut().interact_size.y = 34.0;
    let response = ui
        .horizontal(|ui| {
            ui.spacing_mut().interact_size.y = before;
            let text = if bold_label {
                egui::RichText::new(label).font(bold(SECTION_SIZE)).color(tone(ui, TEXT))
            } else {
                egui::RichText::new(label).size(LABEL_SIZE).color(tone(ui, MUTED))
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

/// A row of icon choices in a well (Build's properties tabs). `options` are a glyph, its font and
/// the tooltip. Returns the newly picked index.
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
        tone(ui, SEGMENT_WELL),
        Stroke::new(1.0, tone(ui, SEGMENT_EDGE)),
        StrokeKind::Inside,
    );
    let w = (rect.width() - 6.0) / options.len().max(1) as f32;
    let mut picked = None;
    for (i, (glyph, font, tip)) in options.iter().enumerate() {
        let r = Rect::from_min_size(rect.min + vec2(3.0 + w * i as f32, 3.0), vec2(w, 26.0));
        let response = ui.interact(r, id.with(i), Sense::click());
        let on = i == selected;
        if on {
            paint_chip(ui, r, SEGMENT_CHIP, Stroke::new(1.0, tone(ui, SEGMENT_CHIP_EDGE)));
        }
        let color = if on || response.hovered() { TEXT } else { MUTED };
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            glyph.to_string(),
            font.clone(),
            tone(ui, color),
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

/// Text choices side by side in a well, the selected one bold on a darker chip (Build's
/// "Actions | Action Blocks"). An option may carry an icon. Returns the selected index.
pub fn segmented(
    ui: &mut Ui,
    id: impl std::hash::Hash,
    labels: &[(Option<(char, FontFamily)>, &str)],
    selected: usize,
) -> usize {
    let id = ui.make_persistent_id(id);
    let mut chosen = selected;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    ui.painter().rect_filled(rect, FIELD_RADIUS, tone(ui, PANEL2));
    let width = (rect.width() - 6.0) / labels.len().max(1) as f32;
    for (i, (icon, label)) in labels.iter().enumerate() {
        let r = Rect::from_min_size(
            rect.min + vec2(3.0 + i as f32 * width, 3.0),
            vec2(width, rect.height() - 6.0),
        );
        let on = selected == i;
        let response = ui.interact(r, id.with(i), Sense::click());
        if on {
            paint_chip(ui, r, SEGMENT_TEXT_CHIP, Stroke::NONE);
        }
        let font = if on { bold(LABEL_SIZE) } else { FontId::proportional(LABEL_SIZE) };
        let colour = tone(ui, if on { TEXT } else { MUTED });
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

/// The accent button filling the width ("+ Add Action", "Export All").
pub fn accent_button(ui: &mut Ui, glyph: Option<(char, FontFamily)>, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    paint_accent_button(ui, rect, &response, glyph, label);
    response
}

/// Paint an accent button over `rect` (also for buttons of a set width).
pub fn paint_accent_button(
    ui: &Ui,
    rect: Rect,
    response: &Response,
    glyph: Option<(char, FontFamily)>,
    label: &str,
) {
    let enabled = ui.is_enabled();
    let fill = if response.hovered() && enabled { ACCENT_HI } else { ACCENT };
    ui.painter().rect_filled(rect, FIELD_RADIUS, fill);
    let font = bold(BODY_SIZE);
    let text_w = ui.painter().layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE).size().x;
    let icon_w = if glyph.is_some() { 20.0 } else { 0.0 };
    let left = rect.center().x - (text_w + icon_w) / 2.0;
    if let Some((g, family)) = glyph {
        ui.painter().text(
            pos2(left + 7.0, rect.center().y),
            Align2::CENTER_CENTER,
            g.to_string(),
            FontId::new(14.0, family),
            Color32::WHITE,
        );
    }
    ui.painter().text(pos2(left + icon_w, rect.center().y), Align2::LEFT_CENTER, label, font, Color32::WHITE);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
}

/// The outlined secondary button filling the width.
pub fn outline_button(ui: &mut Ui, glyph: Option<(char, FontFamily)>, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    let hovered = response.hovered() && ui.is_enabled();
    ui.painter().rect(
        rect,
        FIELD_RADIUS,
        tone(ui, if hovered { HOVER } else { Color32::TRANSPARENT }),
        Stroke::new(1.0, tone(ui, if hovered { FIELD_EDGE_HOVER } else { FIELD_EDGE })),
        StrokeKind::Inside,
    );
    let colour = tone(ui, if ui.is_enabled() { TEXT } else { MUTED });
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

/// A frameless icon button with Build's hover chip.
pub fn icon_button(ui: &mut Ui, glyph: char, font: FontId, tip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
    let enabled = ui.is_enabled();
    if response.hovered() && enabled {
        ui.painter().rect_filled(rect, chrome::CONTROL_RADIUS, tone(ui, PANEL2));
    }
    let colour = tone(ui, if enabled { TEXT } else { MUTED });
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph.to_string(), font, colour);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, tip));
    if tip.is_empty() {
        response
    } else {
        response.on_hover_text(tip)
    }
}

/// Build's search field: the magnifier, the hint, an × once there is text. Returns the field's
/// frame and, inside, the text edit's response.
pub fn search_box(ui: &mut Ui, text: &mut String, hint: &str) -> egui::InnerResponse<Response> {
    let fill = tone(ui, PANEL);
    let edge = tone(ui, BORDER);
    let muted = tone(ui, MUTED);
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
                        .size(16.0)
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

/// A single-line text field, Build's 30-high box.
pub fn text_field(ui: &mut Ui, text: &mut String) -> Response {
    let width = ui.available_width();
    ui.add_sized(
        [width, 30.0],
        egui::TextEdit::singleline(text).vertical_align(egui::Align::Center),
    )
}

/// A floating group of canvas tools (Build's zoom and device pills).
pub fn pill(ui: &Ui, rect: Rect) {
    ui.painter().rect(
        rect,
        CornerRadius::same(10),
        tone(ui, PANEL),
        Stroke::new(1.0, tone(ui, BORDER)),
        StrokeKind::Inside,
    );
}

/// A tool inside a [`pill`]: hover chip, text or glyph in `font`.
pub fn pill_button(ui: &mut Ui, rect: Rect, id: egui::Id, text: &str, font: FontId) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(chrome::CONTROL_RADIUS), tone(ui, PANEL2));
    }
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, font, tone(ui, TEXT));
    response
}

/// Build's slider: a 4-high rail, accent up to the value, a white knob. `value` is 0…1.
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

/// Paint Build's slider over `rect` with the knob at `share` (0…1).
pub fn paint_slider(ui: &Ui, rect: Rect, share: f32) {
    let (left, right) = (rect.left() + 8.0, rect.right() - 8.0);
    let x = left + (right - left) * share.clamp(0.0, 1.0);
    let y = rect.center().y;
    let p = ui.painter();
    p.rect_filled(Rect::from_min_max(pos2(left, y - 2.0), pos2(right, y + 2.0)), 2, tone(ui, SLIDER_RAIL));
    p.rect_filled(Rect::from_min_max(pos2(left, y - 2.0), pos2(x, y + 2.0)), 2, ACCENT);
    p.circle_filled(pos2(x, y), 7.0, Color32::WHITE);
    if !ui.visuals().dark_mode {
        // On a white card the white knob needs an edge.
        p.circle_stroke(pos2(x, y), 7.0, Stroke::new(1.0, tone(ui, FIELD_EDGE_HOVER)));
    }
}

/// The selected chip of a segmented control. Dark, Build's darker chip in its well; light, the
/// recoloured chip would barely differ from the well, so it is white with an edge.
fn paint_chip(ui: &Ui, rect: Rect, dark_fill: Color32, dark_edge: Stroke) {
    let (fill, edge) = if ui.visuals().dark_mode {
        (dark_fill, dark_edge)
    } else {
        (Color32::WHITE, Stroke::new(1.0, tone(ui, BORDER)))
    };
    ui.painter().rect(rect, chrome::CONTROL_RADIUS, fill, edge, StrokeKind::Inside);
}

/// The slider's rail behind the value.
pub const SLIDER_RAIL: Color32 = Color32::from_rgb(0x33, 0x3b, 0x44);

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let [ar, ag, ab, aa] = a.to_array();
    let [br, bg, bb, ba] = b.to_array();
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgba_premultiplied(mix(ar, br), mix(ag, bg), mix(ab, bb), mix(aa, ba))
}

// --- ajouté pour Design

/// The rows of a tree or a list (Build's widget tree and file explorer).
pub const ROW_SIZE: f32 = 12.0;
/// A field's fill in a panel (Build's properties panel).
pub const FIELD_FILL: Color32 = Color32::from_rgb(0x16, 0x19, 0x1D);

/// Inter, semibold.
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, semibold_family())
}

/// A field's box painted over `rect`, as Build's panel fields: dark fill, thin edge, radius 8.
pub fn field_frame(ui: &Ui, rect: Rect, hovered: bool) {
    ui.painter().rect(
        rect,
        FIELD_RADIUS,
        tone(ui, FIELD_FILL),
        Stroke::new(1.0, tone(ui, if hovered { FIELD_EDGE_HOVER } else { FIELD_EDGE })),
        StrokeKind::Inside,
    );
}

/// The thin line between two groups of tools in a [`pill`] (Build's capsule divider), at `x`.
pub fn pill_divider(ui: &Ui, pill: Rect, x: f32) {
    ui.painter().line_segment(
        [pos2(x, pill.top() + 10.0), pos2(x, pill.bottom() - 10.0)],
        Stroke::new(1.0, tone(ui, BORDER)),
    );
}

/// A tool inside a [`pill`] that is on or off (Build's device frame, safe area, keyboard): a
/// chip while on, the glyph bright when on and muted otherwise.
pub fn pill_toggle(ui: &mut Ui, rect: Rect, id: egui::Id, glyph: &str, font: FontId, on: bool, tip: &str) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    if on || response.hovered() {
        ui.painter().rect_filled(rect, chrome::CONTROL_RADIUS, tone(ui, PANEL2));
    }
    let colour = tone(ui, if on { TEXT } else { MUTED });
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph, font, colour);
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, tip));
    if tip.is_empty() {
        response
    } else {
        response.on_hover_text(tip)
    }
}

// --- ajouté pour Screen

/// The outline of Build's square icon button.
pub const ICON_BUTTON_EDGE: Color32 = Color32::from_rgb(0x25, 0x2a, 0x30);

/// Build's square icon button of the settings pages ("Setup wizard", "Filter";
/// `src/settings_ui.rs` `icon_button`): 32 × 32, outlined, filled while hovered, a Lucide glyph.
pub fn outlined_icon_button(ui: &mut Ui, glyph: char, tip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    ui.painter().rect(
        rect,
        8,
        tone(ui, if response.hovered() { PANEL2 } else { Color32::TRANSPARENT }),
        Stroke::new(1.0, tone(ui, ICON_BUTTON_EDGE)),
        StrokeKind::Inside,
    );
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph.to_string(), lucide(14.0), tone(ui, TEXT));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), tip));
    response.on_hover_text(tip)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_visuals_recolour_the_dark_greys() {
        let dark = visuals(false);
        let light = visuals(true);
        assert!(dark.dark_mode && !light.dark_mode);
        assert_eq!(dark.panel_fill, BG);
        assert_eq!(light.panel_fill, chrome::recolour(BG));
        assert_eq!(light.override_text_color, Some(chrome::recolour(TEXT)));
        assert_eq!(light.selection.bg_fill, ACCENT);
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
