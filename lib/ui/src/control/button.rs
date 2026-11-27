use super::{bold, glyph, icon, lucide, lucide_light, pointer_tip, regular, semibold, text, tip, BODY};
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui};
use fullapp_theme::{color, Paint, Role};

pub fn chip(ui: &mut Ui, x: f32, cy: f32, glyph_char: char, label_text: &str, id: Id) -> (Rect, bool) {
    let hover = color(ui, Role::FormHover);
    chip_with(ui, x, cy, glyph_char, label_text, id, hover)
}

#[allow(clippy::too_many_arguments)]
pub fn chip_with(ui: &mut Ui, x: f32, cy: f32, glyph_char: char, label_text: &str, id: Id, hover: Color32) -> (Rect, bool) {
    let ink = color(ui, Role::FormText);
    let galley = ui.painter().layout_no_wrap(label_text.to_string(), bold(11.6), ink);
    let rect = Rect::from_min_size(pos2(x, cy - 12.0), vec2(galley.size().x + 34.0, 24.0));
    let resp = ui.interact(rect, id, Sense::click());
    let p = ui.painter();
    p.rect(rect, 12, if resp.hovered() { hover } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::FormChipEdge)), StrokeKind::Inside);
    p.text(pos2(rect.left() + 14.0, cy), Align2::CENTER_CENTER, glyph_char.to_string(), lucide(11.5), ink);
    p.galley(pos2(rect.left() + 24.0, cy - galley.size().y / 2.0), galley, ink);
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    (rect, resp.clicked())
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ButtonLook {
    pub edge: Option<Paint>,
    pub fill: Paint,
    pub hover_fill: Paint,
    pub disabled_fill: Paint,
    pub text: Paint,
    pub disabled_text: Paint,
    pub glyph_gap: f32,
    pub glyph_dx: f32,
    pub glyph_size: f32,
    pub pointer: bool,
}

impl ButtonLook {
    pub fn outlined() -> Self {
        Self { edge: Some(Paint::Role(Role::FormFieldEdge)), fill: Paint::TRANSPARENT, hover_fill: Paint::Role(Role::FormHover), disabled_fill: Paint::TRANSPARENT,
            text: Paint::Role(Role::FormText), disabled_text: Paint::Faded(Role::FormTextMuted, 0.6), glyph_gap: 22.0, glyph_dx: 7.0, glyph_size: 13.0, pointer: true }
    }
    pub fn project_setup_filled() -> Self {
        Self { edge: None, fill: Paint::Role(Role::FormAccent), hover_fill: Paint::Faded(Role::FormAccent, 0.9), disabled_fill: Paint::Role(Role::FormAccent),
            text: Paint::Role(Role::AccentText), disabled_text: Paint::Faded(Role::FormTextMuted, 0.6), glyph_gap: 22.0, glyph_dx: 7.0, glyph_size: 13.0, pointer: true }
    }
    pub fn app_settings_filled() -> Self {
        Self { edge: None, fill: Paint::Role(Role::FormAccent), hover_fill: Paint::Role(Role::FormAccentHover), disabled_fill: Paint::Faded(Role::FormAccent, 0.45),
            text: Paint::Role(Role::AccentText), disabled_text: Paint::Faded(Role::AccentText, 0.6), glyph_gap: 22.0, glyph_dx: 7.0, glyph_size: 13.0, pointer: true }
    }
    pub fn integrations_filled() -> Self {
        Self { edge: None, fill: Paint::Role(Role::FormAccent), hover_fill: Paint::Role(Role::FormAccentHover), disabled_fill: Paint::Role(Role::FormAccentDisabled),
            text: Paint::Role(Role::AccentText), disabled_text: Paint::Role(Role::FormAccentDisabledText), glyph_gap: 20.0, glyph_dx: 6.5, glyph_size: 12.5, pointer: true }
    }
    pub fn languages_filled() -> Self {
        Self { edge: None, fill: Paint::Role(Role::FormAccent), hover_fill: Paint::Role(Role::FormAccentHover), disabled_fill: Paint::Role(Role::ButtonDisabledFill),
            text: Paint::Role(Role::AccentText), disabled_text: Paint::Role(Role::ButtonDisabledText), glyph_gap: 21.0, glyph_dx: 7.0, glyph_size: 13.0, pointer: false }
    }
    pub fn filled_with(fill: Color32, hover_fill: Color32) -> Self { Self { fill: fill.into(), hover_fill: hover_fill.into(), ..Self::project_setup_filled() } }
    pub fn web_deployment_filled() -> Self { Self { fill: Paint::Role(Role::FormAccent), hover_fill: Paint::Role(Role::ButtonPressed), ..Self::project_setup_filled() } }
    pub fn walkthroughs_filled() -> Self {
        Self { edge: None, fill: Paint::Role(Role::FormAccent), hover_fill: Paint::Role(Role::ButtonHoverBright), disabled_fill: Paint::Role(Role::ButtonDisabledFillDim),
            text: Paint::Role(Role::AccentText), disabled_text: Paint::Role(Role::ButtonDisabledTextDim), glyph_gap: 20.0, glyph_dx: 6.0, glyph_size: 13.0, pointer: false }
    }
    pub fn walkthroughs_outlined() -> Self {
        Self { edge: Some(Paint::Role(Role::FormFieldEdge)), fill: Paint::Role(Role::FormSurface), hover_fill: Paint::Role(Role::FormHover), disabled_fill: Paint::Role(Role::FormSurface),
            text: Paint::Role(Role::FormText), disabled_text: Paint::Role(Role::TextFaint), glyph_gap: 20.0, glyph_dx: 6.0, glyph_size: 13.0, pointer: false }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn button_look(ui: &mut Ui, rect: Rect, glyph_char: char, label_text: &str, id: Id, enabled: bool, font: FontId, look: ButtonLook) -> Response {
    let resp = ui.interact(rect, id, if enabled { Sense::click() } else { Sense::hover() });
    let hovered = enabled && resp.hovered();
    let fill = if !enabled { look.disabled_fill } else if hovered { look.hover_fill } else { look.fill }.on(ui);
    let color = if enabled { look.text } else { look.disabled_text }.on(ui);
    let edge = look.edge.map(|edge| edge.on(ui));
    let p = ui.painter();
    match edge {
        Some(edge) => { p.rect(rect, 6, fill, Stroke::new(1.0, edge), StrokeKind::Inside); }
        None => { p.rect_filled(rect, 6, fill); }
    }
    let galley = p.layout_no_wrap(label_text.to_string(), font, color);
    let gw = if glyph_char == '\0' { 0.0 } else { look.glyph_gap };
    let x = rect.center().x - (gw + galley.size().x) / 2.0;
    if glyph_char != '\0' { p.text(pos2(x + look.glyph_dx, rect.center().y), Align2::CENTER_CENTER, glyph_char.to_string(), lucide(look.glyph_size), color); }
    p.galley(pos2(x + gw, rect.center().y - galley.size().y / 2.0), galley, color);
    if look.pointer && hovered { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}

pub fn button(ui: &mut Ui, rect: Rect, glyph_char: char, label_text: &str, id: Id) -> bool {
    button_styled(ui, rect, glyph_char, label_text, id, false, true)
}

pub fn button_styled(ui: &mut Ui, rect: Rect, glyph_char: char, label_text: &str, id: Id, primary: bool, enabled: bool) -> bool {
    let look = if primary { ButtonLook::project_setup_filled() } else { ButtonLook::outlined() };
    let resp = button_look(ui, rect, glyph_char, label_text, id, enabled, regular(BODY), look);
    enabled && resp.clicked()
}

pub fn button_response(ui: &mut Ui, rect: Rect, glyph_char: char, label_text: &str, id: Id) -> Response {
    button_look(ui, rect, glyph_char, label_text, id, true, regular(BODY), ButtonLook::outlined())
}

pub fn primary_button(ui: &mut Ui, rect: Rect, glyph_char: char, label_text: &str, id: Id, enabled: bool) -> Response {
    button_look(ui, rect, glyph_char, label_text, id, enabled, regular(BODY), ButtonLook::app_settings_filled())
}

pub fn accent_button(ui: &mut Ui, rect: Rect, g: char, label_text: &str, id: Id, enabled: bool, font: FontId) -> Response {
    button_look(ui, rect, g, label_text, id, enabled, font, ButtonLook::integrations_filled())
}

pub fn primary(ui: &mut Ui, rect: Rect, glyph_char: Option<char>, label: &str, enabled: bool, id: impl std::hash::Hash) -> Response {
    primary_font(ui, rect, glyph_char, label, enabled, id, semibold(BODY))
}

pub fn primary_font(ui: &mut Ui, rect: Rect, glyph_char: Option<char>, label: &str, enabled: bool, id: impl std::hash::Hash, font: FontId) -> Response {
    let id = ui.id().with(("primary", id));
    button_look(ui, rect, glyph_char.unwrap_or('\0'), label, id, enabled, font, ButtonLook::languages_filled())
}

pub fn outlined(ui: &Ui, rect: Rect, hovered: bool, edge: Color32) {
    ui.painter().rect(rect, 6, if hovered { color(ui, Role::FormHover) } else { Color32::TRANSPARENT }, Stroke::new(1.0, edge), StrokeKind::Inside);
}

pub fn secondary(ui: &mut Ui, rect: Rect, label: &str, id: impl std::hash::Hash) -> Response {
    let response = ui.interact(rect, ui.id().with(("secondary", id)), Sense::click());
    outlined(ui, rect, response.hovered(), color(ui, Role::FormFieldEdge));
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, regular(BODY), color(ui, Role::FormText));
    response
}

pub fn outlined_button(ui: &mut Ui, glyph_char: Option<char>, label: &str, height: f32) -> Response {
    let ink = color(ui, Role::Text);
    let galley = ui.painter().layout_no_wrap(label.to_string(), bold(13.0), ink);
    let icon_w = if glyph_char.is_some() { 18.0 } else { 0.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + icon_w + 24.0, height), Sense::click());
    ui.painter().rect(rect, 8, if response.hovered() { color(ui, Role::SurfaceRaised) } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::PanelCardEdge)), StrokeKind::Inside);
    if let Some(g) = glyph_char {
        ui.painter().text(rect.left_center() + vec2(18.0, 0.0), Align2::CENTER_CENTER, g.to_string(), lucide_light(13.0), ink);
    }
    ui.painter().galley(rect.left_center() + vec2(12.0 + icon_w, -galley.size().y / 2.0), galley, ink);
    response
}

pub fn add_animated(ui: &mut Ui, label: &str, enabled: bool) -> Response {
    let colour = color(ui, if enabled { Role::Text } else { Role::PanelAddDisabled });
    let galley = ui.painter().layout_no_wrap(label.to_string(), FontId::proportional(13.0), colour);
    let (rect, response) = ui.allocate_exact_size(vec2((galley.size().x + 39.0 + 21.0).round(), 32.0), if enabled { Sense::click() } else { Sense::hover() });
    ui.painter().rect(rect, 8, if enabled && response.hovered() { color(ui, Role::SurfaceRaised) } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::PanelAddEdge)), StrokeKind::Inside);
    ui.painter().text(rect.left_center() + vec2(24.0, 0.0), Align2::CENTER_CENTER, icon::PLUS.to_string(), lucide_light(13.0), colour);
    ui.painter().galley(rect.left_center() + vec2(39.0, -galley.size().y / 2.0), galley, colour);
    response
}

pub fn filled_button(ui: &mut Ui, glyph_char: Option<char>, label: &str) -> Response {
    let ink = color(ui, Role::AccentText);
    let galley = ui.painter().layout_no_wrap(label.to_string(), bold(13.0), ink);
    let icon_w = if glyph_char.is_some() { 18.0 } else { 0.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + icon_w + 24.0, 30.0), Sense::click());
    let fill = if !ui.is_enabled() { Paint::Faded(Role::Accent, 0.5) } else if response.hovered() { Paint::Role(Role::AccentHover) } else { Paint::Role(Role::Accent) }.on(ui);
    ui.painter().rect_filled(rect, 8, fill);
    if let Some(g) = glyph_char {
        ui.painter().text(rect.left_center() + vec2(18.0, 0.0), Align2::CENTER_CENTER, g.to_string(), lucide_light(13.0), ink);
    }
    ui.painter().galley(rect.left_center() + vec2(12.0 + icon_w, -galley.size().y / 2.0), galley, ink);
    response
}

pub fn square_icon_button(ui: &mut Ui, glyph_char: char, tooltip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    ui.painter().rect(rect, 8, if response.hovered() { color(ui, Role::SurfaceRaised) } else { Color32::TRANSPARENT }, Stroke::new(1.0, color(ui, Role::PanelFieldEdge)), StrokeKind::Inside);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph_char.to_string(), lucide_light(14.0), color(ui, Role::Text));
    response.on_hover_text(tooltip)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct IconLook {
    pub size: f32,
    pub radius: u8,
    pub glyph: f32,
    pub fill: Paint,
    pub color: Paint,
    pub hover_color: Paint,
    pub danger_fill: Paint,
    pub danger_color: Paint,
    pub pointer: bool,
}

impl IconLook {
    pub const SETTINGS: Self = Self { size: 22.0, radius: 4, glyph: 13.0, fill: Paint::Role(Role::FormHover), color: Paint::Role(Role::FormTextMuted), hover_color: Paint::Role(Role::FormText),
        danger_fill: Paint::Role(Role::IconDangerFill), danger_color: Paint::Role(Role::ErrorText), pointer: true };
    pub const ENVIRONMENTS: Self = Self { size: 26.0, radius: 5, ..Self::SETTINGS };
    pub const LIVE_ACTIVITIES: Self = Self { size: 30.0, radius: 6, fill: Paint::Role(Role::IconFill), hover_color: Paint::Role(Role::IconHoverText), ..Self::SETTINGS };
    pub const COLOR_PICKER: Self = Self { size: 26.0, radius: 6, fill: Paint::Role(Role::IconFill), ..Self::SETTINGS };
    pub const DEPENDENCIES: Self = Self { size: 28.0, radius: 6, glyph: 13.5, danger_fill: Paint::Role(Role::IconDangerFillDim), danger_color: Paint::Role(Role::IconDanger),
        ..Self::SETTINGS };
    pub const fn sized(self, size: f32, glyph: f32) -> Self { Self { size, glyph, ..self } }
}

pub fn icon_box(ui: &mut Ui, center: Pos2, glyph_char: char, id: Id, look: IconLook, danger: bool) -> Response {
    let rect = Rect::from_center_size(center, vec2(look.size, look.size));
    let resp = ui.interact(rect, id, Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.painter().rect_filled(rect, look.radius, if danger { look.danger_fill } else { look.fill }.on(ui));
        if look.pointer { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    }
    let color = if hovered && danger { look.danger_color } else if hovered { look.hover_color } else { look.color }.on(ui);
    ui.painter().text(center, Align2::CENTER_CENTER, glyph_char.to_string(), lucide(look.glyph), color);
    resp
}

#[allow(clippy::too_many_arguments)]
pub fn icon_button(ui: &mut Ui, center: Pos2, size: f32, glyph_char: char, glyph_size: f32, id: Id, tooltip: Option<&str>) -> bool {
    let resp = icon_box(ui, center, glyph_char, id, IconLook::SETTINGS.sized(size, glyph_size), false);
    if let Some(t) = tooltip { tip(ui, id, Rect::from_center_size(center, vec2(size, size)), t); }
    resp.clicked()
}

pub fn glyph_button(ui: &mut Ui, center: Pos2, glyph_char: char, size: f32, id: Id, tooltip: Option<&str>) -> Response {
    let rect = Rect::from_center_size(center, vec2(size + 8.0, size + 8.0));
    let resp = ui.interact(rect, id, Sense::click());
    ui.painter().text(center, Align2::CENTER_CENTER, glyph_char.to_string(), lucide(size), color(ui, if resp.hovered() { Role::FormText } else { Role::FormTextMuted }));
    if let Some(t) = tooltip { tip(ui, id, rect, t); }
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}

pub fn tool_button(ui: &mut Ui, center: Pos2, ch: char, id: Id, tooltip: &str) -> Response {
    let rect = Rect::from_center_size(center, vec2(28.0, 28.0));
    let response = ui.interact(rect, id, Sense::click());
    let danger = ch == icon::BIN;
    if response.hovered() { ui.painter().rect_filled(rect, 6.0, color(ui, Role::FormHover)); }
    let role = match (response.hovered(), danger) { (true, true) => Role::DangerIcon, (true, false) => Role::FormText, _ => Role::FormTextMuted };
    glyph(ui, center + vec2(0.0, 0.5), ch, 14.0, color(ui, role));
    pointer_tip(ui, &response, tooltip);
    response
}

pub fn tabs(ui: &mut Ui, cy: f32, id: Id, labels: &[(f32, &str)], chosen: usize) -> Option<usize> {
    let mut clicked = None;
    let ink = color(ui, Role::FormText);
    for (i, (at, l)) in labels.iter().enumerate() {
        let at = *at;
        let font = if i == chosen { semibold(BODY) } else { regular(BODY) };
        let w = ui.fonts_mut(|f| f.layout_no_wrap(l.to_string(), font.clone(), ink)).size().x;
        let hit = Rect::from_min_max(pos2(at - 6.0, cy - 16.0), pos2(at + w + 6.0, cy + 24.0));
        let resp = ui.interact(hit, id.with(i), Sense::click());
        let tint = color(ui, if i == chosen || resp.hovered() { Role::FormText } else { Role::FormTextMuted });
        text(ui, pos2(at, cy), Align2::LEFT_CENTER, l, font, tint);
        if i == chosen { ui.painter().rect_filled(Rect::from_min_max(pos2(at - 0.5, cy + 23.0), pos2(at + w + 0.5, cy + 25.0)), 1, color(ui, Role::FormAccent)); }
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if resp.clicked() && i != chosen { clicked = Some(i); }
    }
    clicked
}

pub fn segmented(ui: &mut Ui, id: Id, rect: Rect, choices: &[&str], chosen: usize, font: FontId) -> Option<usize> {
    ui.painter().rect_filled(rect, 4.0, color(ui, Role::FormTrack));
    let w = rect.width() / choices.len() as f32;
    let mut out = None;
    for (i, c) in choices.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(rect.left() + w * i as f32, rect.top()), vec2(w, rect.height())).shrink(2.0);
        let r = ui.interact(cell, id.with(i), Sense::click());
        if i == chosen { ui.painter().rect(cell, 3.0, color(ui, Role::FormSurface), Stroke::new(1.0, color(ui, Role::FormSegmentEdge)), StrokeKind::Inside); }
        text(ui, cell.center(), Align2::CENTER_CENTER, c, font.clone(), color(ui, if i == chosen { Role::FormText } else { Role::FormTextMuted }));
        if r.clicked() && i != chosen { out = Some(i); }
    }
    out
}
