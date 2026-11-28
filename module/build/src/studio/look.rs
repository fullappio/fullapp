use egui::{Context, Id, Ui, Visuals};

fn light_key() -> Id {
    Id::new("fullapp_build_light")
}

pub fn set_light(ctx: &Context, light: bool) {
    ctx.data_mut(|data| data.insert_temp(light_key(), light));
}

pub fn light(ctx: &Context) -> bool {
    ctx.data(|data| data.get_temp::<bool>(light_key())).unwrap_or(false)
}

fn with_ctx_visuals<R>(ctx: &Context, visuals: Visuals, paint: impl FnOnce() -> R) -> R {
    let theme = ctx.theme();
    let before = ctx.style_of(theme).visuals.clone();
    ctx.set_visuals_of(theme, visuals);
    let out = paint();
    ctx.set_visuals_of(theme, before);
    out
}

fn lit(ctx: &Context) -> Option<Visuals> {
    if !light(ctx) {
        return None;
    }
    let mut visuals = fullapp_ui::visuals(true);
    visuals.widgets.active.fg_stroke.color = fullapp_theme::light().get(fullapp_theme::Role::BuildStudioTextBright);
    Some(visuals)
}

pub fn zone<R>(ui: &mut Ui, paint: impl FnOnce(&mut Ui) -> R) -> R {
    let ctx = ui.ctx().clone();
    let Some(visuals) = (ui.visuals().dark_mode || !ctx.style().visuals.dark_mode).then(|| lit(&ctx)).flatten() else { return paint(ui) };
    let before = ui.visuals().clone();
    *ui.visuals_mut() = visuals.clone();
    let out = with_ctx_visuals(&ctx, visuals, || paint(ui));
    *ui.visuals_mut() = before;
    out
}

pub fn over<R>(ctx: &Context, paint: impl FnOnce() -> R) -> R {
    match lit(ctx) {
        Some(visuals) => with_ctx_visuals(ctx, visuals, paint),
        None => paint(),
    }
}
