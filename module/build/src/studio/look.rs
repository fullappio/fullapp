use egui::{Context, Id, Ui, Visuals};

fn light_key() -> Id {
    Id::new("fullapp_build_light")
}

fn outer_key() -> Id {
    Id::new("fullapp_build_outer_visuals")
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
    let theme = ctx.theme();
    let outer = ctx.style_of(theme).visuals.clone();
    if !light(ctx) || !outer.dark_mode {
        return None;
    }
    ctx.data_mut(|data| data.insert_temp(outer_key(), outer));
    let mut visuals = fullapp_ui::visuals(true);
    visuals.widgets.active.fg_stroke.color = fullapp_theme::light().get(fullapp_theme::Role::BuildStudioTextBright);
    Some(visuals)
}

fn dark(ctx: &Context) -> Visuals {
    ctx.data(|data| data.get_temp::<Visuals>(outer_key())).unwrap_or_else(|| fullapp_ui::visuals(false))
}

pub fn zone<R>(ui: &mut Ui, paint: impl FnOnce(&mut Ui) -> R) -> R {
    let ctx = ui.ctx().clone();
    fullapp_theme::themed(&ctx, || {
        let Some(visuals) = ui.visuals().dark_mode.then(|| lit(&ctx)).flatten() else { return paint(ui) };
        let before = ui.visuals().clone();
        *ui.visuals_mut() = visuals.clone();
        let out = with_ctx_visuals(&ctx, visuals, || paint(ui));
        *ui.visuals_mut() = before;
        out
    })
}

pub fn over<R>(ctx: &Context, paint: impl FnOnce() -> R) -> R {
    fullapp_theme::themed(ctx, || match lit(ctx) {
        Some(visuals) => with_ctx_visuals(ctx, visuals, paint),
        None => paint(),
    })
}

pub fn legacy<R>(ui: &mut Ui, paint: impl FnOnce(&mut Ui) -> R) -> R {
    let ctx = ui.ctx().clone();
    fullapp_theme::plain(&ctx, || {
        if ui.visuals().dark_mode {
            return paint(ui);
        }
        let visuals = dark(&ctx);
        let before = ui.visuals().clone();
        *ui.visuals_mut() = visuals.clone();
        let out = with_ctx_visuals(&ctx, visuals, || paint(ui));
        *ui.visuals_mut() = before;
        out
    })
}

pub fn legacy_over<R>(ctx: &Context, paint: impl FnOnce() -> R) -> R {
    fullapp_theme::plain(ctx, || {
        if ctx.style().visuals.dark_mode {
            return paint();
        }
        with_ctx_visuals(ctx, dark(ctx), paint)
    })
}

pub fn recolour_frame(ctx: &Context) {
    let keep = ctx.data(|data| data.get_temp::<egui::Rect>(Id::new(crate::studio::light_editor::KEEP_RECT)));
    crate::studio::light_editor::apply(ctx, keep);
}

pub fn recolour_shapes(ctx: &Context, shapes: &mut [egui::epaint::ClippedShape]) {
    let keep = ctx.data(|data| data.get_temp::<egui::Rect>(Id::new(crate::studio::light_editor::KEEP_RECT)));
    crate::studio::light_editor::apply_to_shapes(shapes, keep, &fullapp_theme::exempt_of_last_pass(ctx));
}

pub fn forget_kept(ctx: &Context) {
    ctx.data_mut(|data| data.remove::<egui::Rect>(Id::new(crate::studio::light_editor::KEEP_RECT)));
}
