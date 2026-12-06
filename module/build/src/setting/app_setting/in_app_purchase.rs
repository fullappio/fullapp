use crate::setting::integration::payment::{model as pay, model::Provider, page as payment};
use crate::studio::FlowApp;
use egui::{pos2, vec2, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use fullapp_ui::control as kit;

pub const NAME: &str = "In App Purchases";
const PROVIDERS: [Provider; 5] = [Provider::Stripe, Provider::Braintree, Provider::RevenueCat, Provider::FullRevenue, Provider::Razorpay];
const LOGO: f32 = 18.0;
const LIST_WIDTH: f32 = 276.0;
const LIST_ROW: f32 = 68.0;
const VIEW: &str = "purchase-view";

#[derive(Clone)]
struct View {
    selected: usize,
    order: Vec<Provider>,
}

impl Default for View {
    fn default() -> Self { Self { selected: 0, order: PROVIDERS.to_vec() } }
}

fn normalize(view: &mut View) {
    view.order.retain(|provider| PROVIDERS.contains(provider));
    for provider in PROVIDERS {
        if !view.order.contains(&provider) { view.order.push(provider); }
    }
    if view.selected >= view.order.len() { view.selected = 0; }
}

pub fn shown_in(name: &str) -> &str {
    if PROVIDERS.iter().any(|provider| provider.name().eq_ignore_ascii_case(name.trim())) { NAME } else { name }
}

fn subtitle(provider: Provider) -> String {
    match provider {
        Provider::Stripe => t!("build-setting-purchase-stripe"),
        Provider::Braintree => t!("build-setting-purchase-braintree"),
        Provider::RevenueCat => t!("build-setting-purchase-revenuecat"),
        Provider::FullRevenue => t!("build-setting-purchase-fullrevenue"),
        Provider::Razorpay => t!("build-setting-purchase-razorpay"),
    }
}

fn logo_svg(provider: Provider) -> &'static [u8] {
    match provider {
        Provider::Stripe => include_bytes!("../../../../../asset/payment/stripe.svg"),
        Provider::Braintree => include_bytes!("../../../../../asset/payment/braintree.svg"),
        Provider::RevenueCat => include_bytes!("../../../../../asset/payment/revenuecat.svg"),
        Provider::FullRevenue => include_bytes!("../../../../../asset/payment/fullrevenue.svg"),
        Provider::Razorpay => include_bytes!("../../../../../asset/payment/razorpay.svg"),
    }
}

fn logo(ui: &Ui, provider: Provider, rect: Rect) {
    let id = Id::new(("payment-logo", provider.prefix()));
    let texture = ui.ctx().data_mut(|d| d.get_temp::<egui::TextureHandle>(id)).unwrap_or_else(|| {
        let size = 96;
        let tree = resvg::usvg::Tree::from_data(logo_svg(provider), &resvg::usvg::Options::default()).unwrap();
        let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size).unwrap();
        resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(size as f32 / tree.size().width(), size as f32 / tree.size().height()), &mut pixmap.as_mut());
        let image = egui::ColorImage::from_rgba_premultiplied([size as usize, size as usize], pixmap.data());
        let texture = ui.ctx().load_texture(format!("payment-logo-{}", provider.prefix()), image, egui::TextureOptions::LINEAR);
        ui.ctx().data_mut(|d| d.insert_temp(id, texture.clone()));
        texture
    });
    ui.painter().image(texture.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), egui::Color32::WHITE);
}

fn enabled(app: &FlowApp, provider: Provider) -> bool { pay::enabled(&app.project, provider) }

fn turn(app: &mut FlowApp, provider: Provider, on: bool) {
    let p = app.project.scope();
    provider.enabled_key().set(p, on);
    if !on && provider == Provider::FullRevenue {
        crate::core::project_setting::fullrevenue::NATIVE_PAYWALLS.set(p, false);
    }
}

fn list(app: &mut FlowApp, ui: &mut Ui, view: &mut View) {
    let width = ui.available_width();
    let top = ui.cursor().top() + 8.0;
    let drag_id = Id::new("purchase-drag");
    let mut dragging: Option<Provider> = ui.ctx().data(|d| d.get_temp::<String>(drag_id)).and_then(|name| PROVIDERS.iter().copied().find(|provider| provider.name() == name));
    let mut hovered: Option<usize> = None;
    let pointer = ui.input(|i| i.pointer.interact_pos());
    let order = view.order.clone();
    let mut select: Option<usize> = None;
    let mut toggle: Option<(Provider, bool)> = None;
    let mut reorder: Option<(usize, usize)> = None;
    for (index, provider) in order.iter().copied().enumerate() {
        let rect = Rect::from_min_size(pos2(ui.cursor().left() + 8.0, top + index as f32 * LIST_ROW), vec2(width - 16.0, LIST_ROW));
        let track = Rect::from_min_size(pos2(rect.right() - 12.0 - 30.0, rect.center().y - 8.5), vec2(30.0, 17.0));
        let grip = Rect::from_center_size(pos2(rect.left() + 14.0, rect.top() + 19.0), vec2(16.0, 22.0));
        // Strictly disjoint hit rects so row clicks never steal switch toggles or drag grips.
        let row_hit = Rect::from_min_max(
            pos2(grip.right() + 2.0, rect.top()),
            pos2((track.left() - 6.0).max(grip.right() + 40.0), rect.bottom()),
        );
        let row = ui.interact(row_hit, ui.id().with(("purchase-row", provider.name())), Sense::click());
        let switch = ui.interact(track.expand(3.0), Id::new(("purchase-enable", provider.name())), Sense::click());
        let drag = ui.interact(grip, Id::new(("purchase-drag-handle", provider.name())), Sense::click_and_drag());
        let on = enabled(app, provider);
        if switch.clicked() {
            toggle = Some((provider, !on));
            select = Some(index);
        } else if row.clicked() {
            select = Some(index);
        }
        if drag.drag_started() {
            dragging = Some(provider);
            select = Some(index);
            ui.ctx().data_mut(|d| d.insert_temp(drag_id, provider.name().to_string()));
        }
        if dragging.is_some() && pointer.is_some_and(|p| rect.contains(p)) { hovered = Some(index); }
        if drag.hovered() && dragging.is_none() { ui.ctx().set_cursor_icon(egui::CursorIcon::Grab); }
        if switch.hovered() || (row.hovered() && !drag.hovered()) { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if view.selected == index || row.hovered() {
            let bg = Rect::from_min_max(pos2(rect.left(), rect.top() + 2.0), pos2(rect.right(), rect.bottom() - 2.0));
            let tint = if view.selected == index { color(ui, Role::FormHover) } else { color(ui, Role::FormHover).gamma_multiply(0.55) };
            ui.painter().rect_filled(bg, 7, tint);
        }
        if index > 0 {
            ui.painter().hline((rect.left() + 8.0)..=(rect.right() - 8.0), rect.top(), Stroke::new(1.0, color(ui, Role::FormRule)));
        }
        kit::glyph(ui, grip.center(), kit::icon::GRIP_VERTICAL, 13.0, color(ui, if drag.hovered() || dragging == Some(provider) { Role::FormText } else { Role::FormTextMuted }));
        let tx = rect.left() + 26.0 + LOGO + 10.0;
        let text_width = (track.left() - 8.0 - tx).max(80.0);
        logo(ui, provider, Rect::from_center_size(pos2(rect.left() + 26.0 + LOGO / 2.0, rect.top() + 19.0), vec2(LOGO, LOGO)));
        kit::text_at(ui, tx, rect.top() + 19.0, provider.name(), kit::semibold(12.5), color(ui, Role::FormText));
        let sub = kit::wrapped(ui, &subtitle(provider), kit::regular(11.0), color(ui, Role::FormTextMuted), text_width);
        let sub_clip = Rect::from_min_size(pos2(tx, rect.top() + 31.0), vec2(text_width, 30.0));
        ui.painter().with_clip_rect(sub_clip).galley(pos2(tx, rect.top() + 31.0), sub, color(ui, Role::FormTextMuted));
        kit::switch(ui, track, on);
        if dragging.is_some() && hovered == Some(index) && dragging != Some(provider) {
            ui.painter().hline((rect.left() + 8.0)..=(rect.right() - 8.0), rect.top() + 1.0, Stroke::new(2.0, color(ui, Role::FormAccent)));
        }
    }
    if dragging.is_some() { ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing); }
    if let Some(from) = dragging {
        if ui.input(|i| i.pointer.any_released()) {
            if let Some(to) = hovered.filter(|to| order.get(*to).is_some_and(|provider| *provider != from)) {
                if let Some(from) = order.iter().position(|provider| *provider == from) {
                    reorder = Some((from, to));
                    select = Some(to);
                }
            }
            ui.ctx().data_mut(|d| d.remove::<String>(drag_id));
        }
    }
    if let Some((from, to)) = reorder {
        let moved = view.order.remove(from);
        view.order.insert(to, moved);
    }
    if let Some(index) = select { view.selected = index; }
    if let Some((provider, on)) = toggle { turn(app, provider, on); }
}

fn page_panel(app: &mut FlowApp, ui: &mut Ui, view: &mut View, x: f32, right: f32, top: f32, bottom: f32) {
    ui.painter().rect(Rect::from_min_max(pos2(x, top), pos2(right, bottom)), 10, color(ui, Role::FormCard), Stroke::new(1.0, color(ui, Role::FormChipEdge)), StrokeKind::Inside);
    let divider = x + LIST_WIDTH.min(((right - x) * 0.38).max(210.0));
    ui.painter().vline(divider, pos2(x, top).y..=pos2(x, bottom).y, Stroke::new(1.0, color(ui, Role::FormCardEdge)));
    let list_rect = Rect::from_min_max(pos2(x, top), pos2(divider, bottom));
    ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect), |ui| {
        ui.set_clip_rect(list_rect);
        list(app, ui, view);
    });
    let provider = view.order[view.selected];
    if enabled(app, provider) {
        let detail_x = divider + 24.0;
        let detail_right = right - 24.0;
        let detail_rect = Rect::from_min_max(pos2(detail_x, top), pos2(detail_right, bottom));
        ui.scope_builder(egui::UiBuilder::new().max_rect(detail_rect), |ui| {
            ui.set_clip_rect(detail_rect);
            egui::ScrollArea::vertical().id_salt(("purchase-detail", provider.prefix())).auto_shrink([false, false]).show(ui, |ui| {
                ui.set_width(detail_rect.width());
                payment::body(app, ui, provider, detail_x, detail_right);
            });
        });
    }
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let focus = app.schema.settings_focus.take();
    let mut view: View = kit::get(&ctx, VIEW);
    normalize(&mut view);
    if let Some(focus) = focus {
        if let Some(index) = view.order.iter().position(|provider| provider.name().eq_ignore_ascii_case(focus.trim())) { view.selected = index; }
    }
    crate::setting::integration::payment::model::migrate_stripe_keys(app.project.scope());
    let card = ctx.data(|d| d.get_temp::<Rect>(Id::new("settings_card_rect"))).unwrap_or_else(|| ui.max_rect());
    let inner = card.shrink(1.0);
    let x = inner.left() + kit::INSET;
    let right = card.right() - (x - card.left());
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        ui.set_width(inner.width());
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        kit::header(ui, x, &t!("build-setting-page-in-app-purchases"), None, &t!("build-setting-purchase-subtitle"));
        kit::space(ui, 18.0);
        let top = ui.cursor().top();
        let bottom = inner.bottom() - 16.0;
        page_panel(app, ui, &mut view, x, right, top, bottom);
    });
    kit::set(&ctx, VIEW, view);
    kit::toasts(&ctx);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::audit::ui_test::{click, click_at, frame};
    use crate::studio::*;

    const SIZE: [f32; 2] = [1600.0, 1400.0];

    fn app(ctx: &egui::Context) -> FlowApp {
        let mut app = FlowApp::for_test_sample(ctx);
        app.left = LeftTab::Settings;
        app.schema.settings_sel = crate::setting::index_of(NAME).unwrap();
        app
    }

    fn shown(ctx: &egui::Context, app: &mut FlowApp) -> (Vec<(Rect, String)>, Vec<Rect>) {
        for _ in 0..3 { frame(ctx, app, SIZE, vec![]); }
        let output = frame(ctx, app, SIZE, vec![]);
        fn tracks(shape: &egui::Shape, out: &mut Vec<Rect>) {
            match shape {
                egui::Shape::Rect(r) if (r.rect.width() - 30.0).abs() < 0.5 && (r.rect.height() - 17.0).abs() < 0.5 => out.push(r.rect),
                egui::Shape::Vec(v) => v.iter().for_each(|s| tracks(s, out)),
                _ => {}
            }
        }
        let mut found = vec![];
        output.shapes.iter().for_each(|s| tracks(&s.shape, &mut found));
        (crate::gate::settings_parity::texts(&output.shapes), found)
    }

    fn switch(ctx: &egui::Context, app: &mut FlowApp, provider: &str) {
        let (texts, tracks) = shown(ctx, app);
        let title = texts.iter().find(|(_, t)| t == provider).unwrap_or_else(|| panic!("{provider}")).0;
        let track = tracks.into_iter().find(|r| r.center().y > title.top() && r.center().y < title.bottom() + 24.0).unwrap_or_else(|| panic!("the switch of {provider}"));
        click_at(ctx, app, SIZE, track.center());
    }

    #[test]
    fn the_four_providers_share_one_page() {
        let names: Vec<&str> = crate::setting::nav::listed("").iter().map(|(i, _)| crate::setting::SECTIONS[*i].name).collect();
        assert!(names.contains(&NAME));
        for provider in PROVIDERS { assert!(!names.contains(&provider.name())); }
        let ctx = egui::Context::default();
        let (shown, _) = shown(&ctx, &mut app(&ctx));
        for provider in PROVIDERS { assert!(shown.iter().any(|(_, t)| t == provider.name()), "{}: {shown:?}", provider.name()); }
        let grip = kit::icon::GRIP_VERTICAL.to_string();
        assert_eq!(shown.iter().filter(|(_, t)| *t == grip).count(), PROVIDERS.len());
    }

    #[test]
    fn configuration_appears_only_when_the_provider_is_enabled() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        click(&ctx, &mut app, SIZE, "Stripe");
        let (texts, _) = shown(&ctx, &mut app);
        assert!(!texts.iter().any(|(_, t)| t == "Test credentials"), "{texts:?}");
        switch(&ctx, &mut app, "Stripe");
        let (texts, _) = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "Test credentials"), "{texts:?}");
        click(&ctx, &mut app, SIZE, "Braintree");
        let (texts, _) = shown(&ctx, &mut app);
        assert!(!texts.iter().any(|(_, t)| t == "Sandbox credentials"), "{texts:?}");
        switch(&ctx, &mut app, "Braintree");
        let (texts, _) = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "Sandbox credentials"), "{texts:?}");
    }
}
