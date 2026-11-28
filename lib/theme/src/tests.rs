use super::*;
use egui::Color32;

#[test]
fn both_presets_name_every_role() {
    let parsed = [Theme::parse(include_str!("../preset/dark.toml")), Theme::parse(include_str!("../preset/light.toml"))];
    for theme in parsed {
        let theme = theme.unwrap();
        for role in Role::ALL {
            let _ = theme.get(*role);
        }
    }
    assert!(dark().is_dark() && !light().is_dark());
    assert_eq!((dark().name(), light().name()), ("Dark", "Light"));
}

#[test]
fn the_dark_theme_gives_back_the_old_colours_exactly() {
    for (name, old, role) in legacy::PAIRS {
        assert_eq!(dark().get(*role), *old, "{name} → {}", role.name());
    }
    for (name, old, role) in legacy::LIGHT_PAIRS {
        assert_eq!(light().get(*role), *old, "{name} → {}", role.name());
    }
}

#[test]
fn the_light_theme_is_the_light_builders_table() {
    for role in Role::ALL {
        if legacy::LIGHT_OWN.contains(role) {
            continue;
        }
        assert_eq!(light().get(*role), recolour(dark().get(*role)), "{}", role.name());
    }
    assert_eq!(light().get(Role::SegmentChip), Color32::WHITE);
}

#[test]
fn a_theme_with_a_missing_or_unknown_role_is_refused() {
    let error = Theme::parse("name = \"Odd\"\ndark = true\n[color]\n\"text\" = \"#FFFFFF\"\n\"nope\" = \"#000000\"\n").unwrap_err();
    assert!(error.contains("unknown role nope") && error.contains("missing role bg.window"), "{error}");
    assert!(Theme::parse("name = \"Bad\"\ndark = true\n[color]\n\"text\" = \"red\"\n").unwrap_err().contains("text: not a colour"));
}

#[test]
fn a_colour_follows_the_dark_mode_of_what_it_is_painted_on() {
    let visuals = egui::Visuals::dark();
    assert_eq!(color(&visuals, Role::Text), legacy::chrome::TEXT);
    assert_eq!(color(&false, Role::Text), recolour(legacy::chrome::TEXT));
    assert_eq!(Paint::Faded(Role::Accent, 0.5).on(&true), legacy::chrome::ACCENT.gamma_multiply(0.5));
    assert_eq!(Paint::Fixed(Color32::RED).on(&false), Color32::RED);
    assert_eq!(colors(&true, [Role::Text, Role::TextMuted]), [legacy::chrome::TEXT, legacy::chrome::MUTED]);
}

#[test]
fn appearance_keys_and_the_system_choice() {
    for appearance in Appearance::ALL {
        assert_eq!(Appearance::from_key(appearance.key()), Some(appearance));
    }
    assert!(Appearance::System.light(Some(egui::Theme::Light)));
    assert!(!Appearance::System.light(None));
    assert!(Appearance::Light.light(Some(egui::Theme::Dark)));
}

#[test]
fn shapes_painted_with_the_theme_are_exempt_from_the_recolouring() {
    let ctx = egui::Context::default();
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.painter().rect_filled(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(10.0, 10.0)), 0, Color32::RED);
            let layer = ui.layer_id();
            let first = ctx.graphics(|g| g.get(layer).map_or(0, |l| l.next_idx().0));
            themed(ctx, || {
                ui.painter().rect_filled(egui::Rect::from_min_size(egui::pos2(20.0, 0.0), egui::vec2(10.0, 10.0)), 0, Color32::RED);
                plain(ctx, || ui.painter().rect_filled(egui::Rect::from_min_size(egui::pos2(40.0, 0.0), egui::vec2(10.0, 10.0)), 0, Color32::RED));
                ui.painter().rect_filled(egui::Rect::from_min_size(egui::pos2(60.0, 0.0), egui::vec2(10.0, 10.0)), 0, Color32::RED);
            });
            let exempt = exempt(ctx);
            assert!(!exempt.covers(layer, first - 1));
            assert!(exempt.covers(layer, first));
            assert!(!exempt.covers(layer, first + 1));
            assert!(exempt.covers(layer, first + 2));
            assert!(exempt.covers_rect(egui::Rect::from_min_size(egui::pos2(60.0, 0.0), egui::vec2(10.0, 10.0))));
        });
    });
    assert!(!exempt_of_last_pass(&ctx).is_empty());
    assert!(exempt(&ctx).is_empty());
}

#[test]
fn no_colour_literal_outside_the_theme_in_this_crate() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let found = guard::literal_colours(&here);
    assert!(found.iter().all(|line| line.contains("legacy.rs") || line.contains("recolour.rs")), "{found:#?}");
}
