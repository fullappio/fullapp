use egui::{Color32, Context, Style, Ui, Visuals};
use fullapp_theme::{recolour, Role};
use std::sync::Arc;

pub fn zone<R>(ui: &mut Ui, light: bool, add: impl FnOnce(&mut Ui) -> R) -> R {
    let ctx = ui.ctx().clone();
    fullapp_theme::themed(&ctx, || {
        if !light || !ui.visuals().dark_mode {
            return add(ui);
        }
        let shared = lit(&ctx);
        let kept = ui.style().clone();
        ui.set_style(lightened(&kept));
        let out = add(ui);
        ui.set_style(kept);
        ctx.set_style_of(ctx.theme(), shared);
        out
    })
}

pub fn zone_ctx<R>(ctx: &Context, light: bool, add: impl FnOnce() -> R) -> R {
    fullapp_theme::themed(ctx, || {
        if !light || !ctx.style().visuals.dark_mode {
            return add();
        }
        let shared = lit(ctx);
        let out = add();
        ctx.set_style_of(ctx.theme(), shared);
        out
    })
}

fn lit(ctx: &Context) -> Arc<Style> {
    let shared = ctx.style();
    ctx.set_style_of(ctx.theme(), lightened(&shared));
    shared
}

fn lightened(style: &Style) -> Style {
    let mut out = style.clone();
    out.visuals = lighten(&style.visuals);
    out
}

pub fn lighten(dark: &Visuals) -> Visuals {
    let mut v = dark.clone();
    v.dark_mode = false;
    let text = |c: Color32| {
        if c.a() > 0 && c.r() >= 0xF6 && c.g() >= 0xF6 && c.b() >= 0xF6 {
            fullapp_theme::light().get(Role::BuildSettingBright)
        } else {
            recolour(c)
        }
    };
    v.override_text_color = v.override_text_color.map(text);
    v.weak_text_color = v.weak_text_color.map(text);
    v.text_edit_bg_color = v.text_edit_bg_color.map(recolour);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.bg_fill = recolour(w.bg_fill);
        w.weak_bg_fill = recolour(w.weak_bg_fill);
        w.bg_stroke.color = recolour(w.bg_stroke.color);
        w.fg_stroke.color = recolour(w.fg_stroke.color);
    }
    v.selection.bg_fill = recolour(v.selection.bg_fill);
    v.selection.stroke.color = recolour(v.selection.stroke.color);
    v.hyperlink_color = recolour(v.hyperlink_color);
    v.faint_bg_color = recolour(v.faint_bg_color);
    v.extreme_bg_color = recolour(v.extreme_bg_color);
    v.code_bg_color = recolour(v.code_bg_color);
    v.warn_fg_color = recolour(v.warn_fg_color);
    v.error_fg_color = recolour(v.error_fg_color);
    v.window_fill = recolour(v.window_fill);
    v.window_stroke.color = recolour(v.window_stroke.color);
    v.panel_fill = recolour(v.panel_fill);
    v.window_shadow.color = recolour(v.window_shadow.color);
    v.popup_shadow.color = recolour(v.popup_shadow.color);
    v.text_cursor.stroke.color = recolour(v.text_cursor.stroke.color);
    v
}
