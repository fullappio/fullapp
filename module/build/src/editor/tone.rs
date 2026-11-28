use egui::{Color32, Context, Id, Shadow, Stroke, Ui, Visuals};
use fullapp_ui::chrome::recolour;

fn key() -> Id {
    Id::new("fullapp_build_editor_light")
}

pub fn set_light(ctx: &Context, light: bool) {
    if ctx.data(|data| data.get_temp::<bool>(key())) != Some(light) {
        ctx.data_mut(|data| data.insert_temp(key(), light));
        ctx.request_repaint();
    }
}

pub fn light(ctx: &Context) -> bool {
    ctx.data(|data| data.get_temp::<bool>(key())).unwrap_or(false)
}

pub fn region<R>(ui: &mut Ui, paint: impl FnOnce(&mut Ui) -> R) -> R {
    let ctx = ui.ctx().clone();
    if light(&ctx) && ui.visuals().dark_mode {
        let visuals = light_visuals(ui.visuals());
        ui.style_mut().visuals = visuals;
    }
    let layer = ui.layer_id();
    fullapp_theme::themed_on(&ctx, layer, || paint(ui))
}

fn stroke(stroke: Stroke) -> Stroke {
    Stroke::new(stroke.width, recolour(stroke.color))
}

fn shadow(shadow: Shadow) -> Shadow {
    Shadow { color: recolour(shadow.color), ..shadow }
}

fn option(colour: Option<Color32>) -> Option<Color32> {
    colour.map(recolour)
}

pub fn light_visuals(dark: &Visuals) -> Visuals {
    let mut v = dark.clone();
    v.dark_mode = false;
    v.override_text_color = option(v.override_text_color);
    v.weak_text_color = option(v.weak_text_color);
    v.text_edit_bg_color = option(v.text_edit_bg_color);
    v.hyperlink_color = recolour(v.hyperlink_color);
    v.faint_bg_color = recolour(v.faint_bg_color);
    v.extreme_bg_color = recolour(v.extreme_bg_color);
    v.code_bg_color = recolour(v.code_bg_color);
    v.warn_fg_color = recolour(v.warn_fg_color);
    v.error_fg_color = recolour(v.error_fg_color);
    v.window_shadow = shadow(v.window_shadow);
    v.popup_shadow = shadow(v.popup_shadow);
    v.window_fill = recolour(v.window_fill);
    v.window_stroke = stroke(v.window_stroke);
    v.panel_fill = recolour(v.panel_fill);
    v.selection.bg_fill = recolour(v.selection.bg_fill);
    v.selection.stroke = stroke(v.selection.stroke);
    v.text_cursor.stroke = stroke(v.text_cursor.stroke);
    for widget in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        widget.bg_fill = recolour(widget.bg_fill);
        widget.weak_bg_fill = recolour(widget.weak_bg_fill);
        widget.bg_stroke = stroke(widget.bg_stroke);
        widget.fg_stroke = stroke(widget.fg_stroke);
    }
    v
}

pub fn ff_key(name: &str) -> String {
    let mut words = String::new();
    let mut last: Option<char> = None;
    for c in name.chars() {
        if c.is_alphanumeric() {
            let boundary = last.is_some_and(|last| !last.is_alphanumeric() || (last.is_lowercase() && c.is_uppercase()));
            if boundary && !words.is_empty() {
                words.push('-');
            }
            words.extend(c.to_lowercase());
        }
        last = Some(c);
    }
    format!("ff-{words}")
}

pub fn ff(name: &str) -> String {
    let language = fullapp_i18n::language();
    let key = ff_key(name);
    if language != fullapp_i18n::Language::English && crate::LOCALE.has(language, &key) {
        fullapp_i18n::tr_in(&crate::LOCALE, language, &key, Vec::new())
    } else {
        name.to_string()
    }
}
