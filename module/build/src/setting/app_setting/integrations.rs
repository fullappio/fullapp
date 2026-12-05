use crate::core::project_setting::{self as setting, Flag};
use crate::setting::nav;
use crate::studio::FlowApp;
use egui::{pos2, vec2, Id, Rect, Sense, Stroke, StrokeKind, Ui};
use fullapp_theme::{color, Role};
use fullapp_ui::control as kit;

pub const NAME: &str = "Integrations";

const TAB_ID: &str = "settings-integrations-tab";
const BAR_HEIGHT: f32 = 56.0;
const PILL_HEIGHT: f32 = 32.0;
const PILL_GAP: f32 = 8.0;
const DOT_RADIUS: f32 = 3.5;

struct Item {
    name: &'static str,
    icon: char,
    flag: Option<Flag>,
    page: fn(&mut FlowApp, &mut Ui),
}

const ITEMS: [Item; 6] = [
    Item { name: "GitHub", icon: '\u{e0e2}', flag: None, page: crate::setting::integration::github::page },
    Item { name: "Algolia", icon: '\u{e151}', flag: Some(setting::algolia::ENABLED), page: crate::setting::integration::algolia::page },
    Item { name: "Google Analytics", icon: '\u{e2a3}', flag: Some(setting::ga::ENABLED), page: crate::setting::integration::analytics::page },
    Item { name: "Google Maps", icon: '\u{e110}', flag: None, page: crate::setting::integration::maps::page },
    Item { name: "AdMob", icon: '\u{e235}', flag: Some(setting::admob::ENABLED), page: crate::setting::integration::admob::page },
    Item { name: "OneSignal", icon: '\u{e224}', flag: Some(setting::onesignal::ENABLED), page: crate::setting::integration::onesignal::page },
];

pub fn shown_in(name: &str) -> &str {
    let trimmed = name.trim();
    if ITEMS.iter().any(|item| item.name.eq_ignore_ascii_case(trimmed)) { NAME } else { name }
}

pub fn page(app: &mut FlowApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let tab_id = Id::new(TAB_ID);
    let mut selected = ctx.data(|d| d.get_temp::<usize>(tab_id)).unwrap_or(0).min(ITEMS.len() - 1);
    if let Some(focus) = app.schema.settings_focus.take() {
        let trimmed = focus.trim();
        if let Some(index) = ITEMS.iter().position(|item| item.name.eq_ignore_ascii_case(trimmed)) {
            selected = index;
        }
    }

    let card_id = Id::new("settings_card_rect");
    let prev_card = ctx.data(|d| d.get_temp::<Rect>(card_id));
    let card = prev_card.unwrap_or_else(|| ui.max_rect());
    let bar_bottom = (card.top() + BAR_HEIGHT).min(card.bottom());
    let bar_rect = Rect::from_min_max(card.min, pos2(card.right(), bar_bottom));

    ui.scope_builder(egui::UiBuilder::new().max_rect(bar_rect), |ui| {
        ui.set_clip_rect(bar_rect);
        let cy = bar_rect.center().y;
        let mut tx = card.left() + 1.0 + kit::INSET;

        for (index, item) in ITEMS.iter().enumerate() {
            let active = index == selected;
            let label = nav::page_name(item.name);
            let font = if active { kit::semibold(kit::BODY) } else { kit::regular(kit::BODY) };
            let enabled = item.flag.as_ref().is_some_and(|flag| flag.on(&app.project));
            let text_w = kit::width(ui, &label, font.clone());
            let dot_w = if enabled { 7.0 + DOT_RADIUS * 2.0 } else { 0.0 };
            let pill_w = 12.0 + 15.0 + 7.0 + text_w + dot_w + 12.0;
            let pill = Rect::from_min_size(pos2(tx, cy - PILL_HEIGHT / 2.0), vec2(pill_w, PILL_HEIGHT));
            let resp = ui.interact(pill, Id::new(("settings-integrations-tab-btn", item.name)), Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                selected = index;
            }
            if active {
                ui.painter().rect(
                    pill,
                    8,
                    color(ui, Role::FormHover),
                    Stroke::new(1.0, color(ui, Role::FormAccent)),
                    StrokeKind::Inside,
                );
            } else if resp.hovered() {
                ui.painter().rect_filled(pill, 8, color(ui, Role::FormHover).gamma_multiply(0.55));
            }
            let ink = color(ui, if active || resp.hovered() { Role::FormText } else { Role::FormTextMuted });
            kit::glyph(ui, pos2(pill.left() + 19.5, cy), item.icon, 14.0, ink);
            kit::text_at(ui, pill.left() + 34.0, cy, &label, font, ink);
            if enabled {
                ui.painter().circle_filled(pos2(pill.right() - 12.0 - DOT_RADIUS, cy), DOT_RADIUS, color(ui, Role::Success));
            }
            tx = pill.right() + PILL_GAP;
        }

        ui.painter().hline((card.left() + 1.0)..=(card.right() - 1.0), bar_bottom - 0.5, Stroke::new(1.0, color(ui, Role::FormRule)));
    });

    ctx.data_mut(|d| d.insert_temp(tab_id, selected));

    let detail_rect = Rect::from_min_max(pos2(card.left(), bar_bottom), card.max);
    ctx.data_mut(|d| d.insert_temp(card_id, detail_rect));
    (ITEMS[selected].page)(app, ui);
    ctx.data_mut(|d| match prev_card {
        Some(rect) => d.insert_temp(card_id, rect),
        None => d.remove::<Rect>(card_id),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::audit::ui_test::{click, frame};
    use crate::studio::*;

    const SIZE: [f32; 2] = [1600.0, 1400.0];

    fn app(ctx: &egui::Context) -> FlowApp {
        let mut app = FlowApp::for_test_sample(ctx);
        app.left = LeftTab::Settings;
        app.schema.settings_sel = crate::setting::index_of(NAME).unwrap();
        app
    }

    fn shown(ctx: &egui::Context, app: &mut FlowApp) -> Vec<(Rect, String)> {
        for _ in 0..3 { frame(ctx, app, SIZE, vec![]); }
        let output = frame(ctx, app, SIZE, vec![]);
        crate::gate::settings_parity::texts(&output.shapes)
    }

    #[test]
    fn shown_in_routes_only_the_six_integrations() {
        for name in ["GitHub", "github", " Algolia ", "Google Analytics", "Google Maps", "AdMob", "OneSignal"] {
            assert_eq!(shown_in(name), NAME, "{name}");
        }
        for other in ["Mux Livestream", "Firebase", "Stripe", "Integrations", "Dynamic Links"] {
            assert_eq!(shown_in(other), other, "{other}");
        }
    }

    #[test]
    fn tabs_switch_between_all_six_integrations() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);

        let texts = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "Repository"), "GitHub is selected initially: {texts:?}");

        click(&ctx, &mut app, SIZE, "Algolia");
        let texts = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "No Collections Created" || t == "Enable Algolia"), "Algolia tab: {texts:?}");

        click(&ctx, &mut app, SIZE, "Google Analytics");
        let texts = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "Enable Google Analytics"), "Google Analytics tab: {texts:?}");

        click(&ctx, &mut app, SIZE, "Google Maps");
        let texts = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "Android API Key"), "Google Maps tab: {texts:?}");

        click(&ctx, &mut app, SIZE, "AdMob");
        let texts = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "Enable AdMob"), "AdMob tab: {texts:?}");

        click(&ctx, &mut app, SIZE, "OneSignal");
        let texts = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "Enable OneSignal"), "OneSignal tab: {texts:?}");
    }

    #[test]
    fn go_to_focuses_the_requested_integration_tab() {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test_sample(&ctx);
        app.left = LeftTab::Settings;
        assert!(crate::setting::go_to(&mut app.schema, "AdMob"));
        assert_eq!(crate::setting::SECTIONS[app.schema.settings_sel].name, NAME);
        assert_eq!(app.schema.settings_focus.as_deref(), Some("AdMob"));
        let texts = shown(&ctx, &mut app);
        assert!(texts.iter().any(|(_, t)| t == "Enable AdMob"), "{texts:?}");
    }
}
