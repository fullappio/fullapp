use fullapp_build::screen::{
    model::*,
    render::{
        self,
        text::{TextSpec, Typography},
    },
};
use image::{Rgba, RgbaImage};
#[test]
fn text_opacity_applies_to_glyph_coverage() {
    let mut renderer = Typography::default();
    let spec = TextSpec {
        text: "Opaque and transparent",
        family: "Arial",
        size: 32.,
        weight: "400",
        italic: false,
        color: Rgba([255, 255, 255, 0]),
        width: 400,
        line_height: 1.4,
        underline: false,
        strike: false,
    };
    assert!(
        renderer.render(&spec).pixels().all(|p| p[3] == 0),
        "Zero opacity must hide the text, including the antialiased edges"
    );
    let spec = TextSpec {
        color: Rgba([255, 255, 255, 90]),
        ..spec
    };
    assert!(renderer.render(&spec).pixels().all(|p| p[3] <= 90));
}
#[test]
fn style_transfer_keeps_the_target_popout_crop() {
    let mut target = Screenshot::default();
    target.popouts.push(Popout {
        crop_x: 42.,
        ..Default::default()
    });
    let original = target.popouts[0].id.clone();
    let mut source = Screenshot::default();
    source.popouts.push(Popout {
        crop_x: 5.,
        ..Default::default()
    });
    target.apply_style(&source.style());
    assert_eq!(target.popouts[0].id, original);
    assert_eq!(target.popouts[0].crop_x, 42.);
}
#[test]
fn switching_ai_providers_restores_each_key_and_model() {
    use fullapp_agent::provider::{ALL_PROVIDERS, AiConfig, ProviderId, Transport};
    assert_eq!(ALL_PROVIDERS.len(), 4);
    let mut cfg = AiConfig::default();
    cfg.set_model(ProviderId::Claude, "claude-sonnet-4-5-20250929");
    cfg.set_model(ProviderId::Codex, "gpt-5-mini");
    cfg.set_model(ProviderId::Gemini, "gemini-2.5-pro");
    cfg.set_model(ProviderId::Antigravity, "gemini-3.8-flash");
    cfg.set_transport(ProviderId::Codex, Transport::Api);

    cfg.active = ProviderId::Codex;
    assert_eq!(cfg.active_model(), "gpt-5-mini");
    assert_eq!(cfg.transport_for(ProviderId::Codex), Transport::Api);
    assert_eq!(cfg.active_label(), "Codex · gpt-5-mini");

    cfg.active = ProviderId::Claude;
    assert_eq!(cfg.active_model(), "claude-sonnet-4-5-20250929");
    assert_eq!(cfg.transport_for(ProviderId::Claude), Transport::Auto);

    cfg.active = ProviderId::Gemini;
    assert_eq!(cfg.active_model(), "gemini-2.5-pro");

    cfg.active = ProviderId::Antigravity;
    assert_eq!(cfg.active_model(), "gemini-3.8-flash");

    let legacy: Settings = serde_json::from_str(
        r#"{"provider":"openai","api_key":"sk-legacy","model":"gpt-5","source_language":"fr","title_context":"Fitness app"}"#,
    )
    .unwrap();
    assert_eq!(legacy.source_language, "fr");
    assert_eq!(legacy.title_context, "Fitness app");
}
#[test]
fn crop_source_and_thumbnails_preserve_the_original_aspect_ratio() {
    let image = RgbaImage::new(1080, 2340);
    let preview = render::thumbnail(&image, 900, 700);
    assert_eq!(preview.dimensions(), (323, 700));
}
#[test]
fn front_facing_phone_surfaces_receive_the_front_lights() {
    use fullapp_build::screen::render::raster::{self, Surface, Vertex};
    use glam::{Vec2, Vec3};
    let mut out = RgbaImage::new(10, 10);
    let mut depth = vec![f32::INFINITY; 100];
    let points = [
        Vec3::new(0., 0., 6.),
        Vec3::new(0., 10., 6.),
        Vec3::new(10., 0., 6.),
    ];
    raster::triangle_pbr(
        &mut out,
        &mut depth,
        points.map(|p| Vertex { p, uv: Vec2::ZERO }),
        None,
        255,
        Surface {
            color: Vec3::ONE,
            metallic: 0.,
            roughness: 0.5,
            normals: [Vec3::Z; 3],
            positions: [Vec3::ZERO; 3],
            emissive: Vec3::ZERO,
            emissive_texture: None,
        },
    );
    assert!(
        out.get_pixel(2, 2)[0] > 250,
        "The front face must receive the key and fill lights"
    );
}
#[test]
fn background_gradient_matches_canvas_samples() {
    let mut p = Project {
        output_device: "custom".into(),
        custom_width: 240,
        custom_height: 480,
        ..Default::default()
    };
    p.add_blank();
    let image = render::Renderer::default()
        .render(&p, 0, "en", None)
        .unwrap();
    for (x, y, expected) in [
        (0, 0, [106, 111, 213]),
        (120, 0, [105, 114, 218]),
        (239, 0, [105, 119, 224]),
        (0, 240, [111, 96, 192]),
        (120, 240, [110, 100, 197]),
        (239, 479, [113, 90, 183]),
    ] {
        let pixel = image.get_pixel(x, y);
        assert!(
            (0..3).all(|c| pixel[c].abs_diff(expected[c]) <= 1),
            "Canvas sample ({x},{y}): {pixel:?}, expected {expected:?}"
        );
    }
}
#[test]
fn native_exports_match_the_upstream_browser_compositions() {
    use image::imageops::{self, FilterType};
    let scenes: std::collections::BTreeMap<String, Project> =
        serde_json::from_str(include_str!("fixture/parity-scenes.json")).unwrap();
    let mut renderer = render::Renderer::default();
    for (name, mut project) in scenes {
        project
            .current_mut()
            .unwrap()
            .localized_images
            .get_mut("en")
            .unwrap()
            .src = fullapp_build::screen::storage::data_url(
            include_bytes!("fixture/parity-image.png"),
            "image/png",
        );
        let image = renderer.render(&project, 0, "en", Some(900)).unwrap();
        let reference = image::open(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("tests/fixture/web-{name}.png")),
        )
        .unwrap()
        .into_rgba8();
        let reference = imageops::resize(
            &reference,
            image.width(),
            image.height(),
            FilterType::Lanczos3,
        );
        let error = |top: u32, bottom: u32| {
            let mut sum = 0_u64;
            for y in top..bottom {
                for x in 0..image.width() {
                    let a = image.get_pixel(x, y);
                    let b = reference.get_pixel(x, y);
                    for c in 0..3 {
                        sum += a[c].abs_diff(b[c]) as u64;
                    }
                }
            }
            sum as f64 / (image.width() as f64 * (bottom - top) as f64 * 3.)
        };
        let all = error(0, image.height());
        assert!(
            all < 3.,
            "{name}: whole export RGB MAE {all:.3}/255 exceeds 3"
        );
        if name != "bottom" {
            let text = error(0, image.height() / 5);
            assert!(
                text < 6.,
                "{name}: text region RGB MAE {text:.3}/255 exceeds 6"
            );
        }
        if name == "elements" {
            let decorations = error(image.height() * 7 / 10, image.height());
            assert!(
                decorations < 2.,
                "Text decoration geometry differs: RGB MAE {decorations:.3}/255"
            );
        }
    }
}
#[test]
fn imported_device_labels_survive_style_changes_and_backup_roundtrips() {
    let mut project = Project::default();
    project.add_blank();
    project.current_mut().unwrap().device_type = "iPad".into();
    let data = serde_json::to_vec(&project).unwrap();
    let mut imported: Project = serde_json::from_slice(&data).unwrap();
    imported
        .current_mut()
        .unwrap()
        .apply_style(&Screenshot::default().style());
    assert_eq!(imported.current().unwrap().device_type, "iPad");
}
#[test]
fn newly_added_elements_and_popouts_use_the_original_defaults() {
    let popout = Popout::default();
    assert_eq!(
        (popout.shadow.blur, popout.shadow.opacity, popout.shadow.y),
        (30., 40., 15.)
    );
    let element = Element::default();
    assert_eq!(
        element.font,
        "-apple-system, BlinkMacSystemFont, 'SF Pro Display'"
    );
    assert_eq!(
        (
            element.icon_shadow.blur,
            element.icon_shadow.opacity,
            element.icon_shadow.y
        ),
        (20., 40., 10.)
    );
}
#[test]
fn noise_strength_matches_the_active_canvas_renderer() {
    let mut p = Project {
        output_device: "custom".into(),
        custom_width: 240,
        custom_height: 480,
        ..Default::default()
    };
    p.add_blank();
    let b = &mut p.current_mut().unwrap().background;
    b.kind = "solid".into();
    b.solid = "#808080".into();
    b.noise = true;
    b.noise_intensity = 100.;
    let image = render::Renderer::default()
        .render(&p, 0, "en", None)
        .unwrap();
    assert!(
        image.pixels().all(|p| (103..=153).contains(&p[0])),
        "The original active canvas adds noise with a maximum amplitude of 25 at 100%"
    );
}
