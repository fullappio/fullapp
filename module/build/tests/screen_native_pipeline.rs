use fullapp_build::screen::{
    model::*,
    render::{self, Renderer},
    storage,
};
use image::{Rgba, RgbaImage};
use std::{collections::BTreeMap, io::Read};

fn fixture() -> Project {
    let mut image = RgbaImage::from_pixel(60, 120, Rgba([240, 15, 190, 255]));
    for (x, y, p) in image.enumerate_pixels_mut() {
        if x > 30 && y > 30 && y < 90 {
            *p = Rgba([10, 230, 70, 255])
        }
    }
    let asset = Asset {
        name: "screen_en.png".into(),
        src: storage::data_url(&render::png_bytes(&image).unwrap(), "image/png"),
    };
    let mut project = Project {
        output_device: "custom".into(),
        custom_width: 240,
        custom_height: 480,
        project_languages: vec!["en".into(), "fr".into()],
        ..Default::default()
    };
    project.add_blank();
    let s = project.current_mut().unwrap();
    s.name = "A / screenshot".into();
    s.localized_images.insert("en".into(), asset);
    s.text.headlines.insert("en".into(), "Hello world".into());
    s.text.headlines.insert("fr".into(), "Bonjour".into());
    s.text.headline_size = 24.;
    s.screenshot.shadow.enabled = false;
    project
}
#[test]
fn localized_filenames_and_fallback() {
    for (name, base, lang) in [
        ("screen_pt_BR.png", "screen", "pt-br"),
        ("screen-de-DE.PNG", "screen", "de"),
        ("my-screen.png", "my-screen", "en"),
        ("screen_zh-tw.png", "screen", "zh-tw"),
        ("İ-é_fr_FR.png", "İ-é", "fr"),
        ("日本語-fr-FR.png", "日本語", "fr"),
    ] {
        assert_eq!(filename_language(name), (base.into(), lang.into()));
    }
    let p = fixture();
    assert!(
        p.current()
            .unwrap()
            .asset("ja", &p.project_languages)
            .is_some()
    );
}
#[test]
fn browser_backup_import_preserves_languages_and_styles() {
    let mut p = fixture();
    p.project_languages = vec!["en".into(), "fr".into(), "en".into(), "fr".into()];
    let mut value = serde_json::to_value(&p).unwrap();
    value["formatVersion"] = 2.into();
    value.as_object_mut().unwrap().remove("name");
    let old_id = value["id"].clone();
    let raw = serde_json::json!({"projects":[value],"meta":[{"id":"projects","projects":[{"id":old_id,"name":"Browser project"}]}]});
    let imported = storage::parse_projects(&serde_json::to_vec(&raw).unwrap()).unwrap();
    assert_eq!(imported[0].project_languages, vec!["en", "fr"]);
    let actual = &imported[0];
    assert_eq!(actual.name, "Browser project");
    assert_eq!(actual.current().unwrap().text.headlines["fr"], "Bonjour");
    assert_eq!(
        actual.current().unwrap().localized_images["en"].src,
        p.current().unwrap().localized_images["en"].src
    );
    assert_ne!(actual.id, p.id);
}
#[test]
fn legacy_single_image_import() {
    let p = fixture();
    let a = &p.current().unwrap().localized_images["en"];
    let raw = serde_json::json!({"screenshots":[{"name":"Old screenshot","src":a.src}],"selectedIndex":99,"projectLanguages":[]});
    let p = storage::parse_projects(&serde_json::to_vec(&raw).unwrap())
        .unwrap()
        .remove(0);
    assert_eq!(p.selected_index, 0);
    assert_eq!(p.project_languages, vec!["en"]);
    assert!(
        p.current()
            .unwrap()
            .asset("en", &p.project_languages)
            .is_some()
    );
}
#[test]
fn project_roundtrip_keeps_assets_and_excludes_credentials() {
    let p = fixture();
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("backup.json");
    storage::export_projects(&file, std::slice::from_ref(&p)).unwrap();
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(!text.contains("api_key"));
    let imported = storage::import_projects(&file).unwrap();
    assert_eq!(imported[0].screenshots.len(), 1);
    assert_eq!(
        imported[0].current().unwrap().localized_images["en"].src,
        p.current().unwrap().localized_images["en"].src
    );
}
#[test]
fn style_transfer_preserves_localized_copy() {
    let p = fixture();
    let source = p.current().unwrap();
    let mut target = Screenshot::default();
    target.text.headlines = BTreeMap::from([("en".into(), "Keep my headline".into())]);
    target.apply_style(&source.style());
    assert_eq!(target.text.headlines["en"], "Keep my headline");
    assert_eq!(
        target.background.gradient.stops[0].color,
        source.background.gradient.stops[0].color
    );
}
#[test]
fn render_layers_crops_and_localized_text() {
    let mut p = fixture();
    let mut renderer = Renderer::default();
    let en = renderer.render(&p, 0, "en", None).unwrap();
    let fr = renderer.render(&p, 0, "fr", None).unwrap();
    assert_eq!(en.dimensions(), (240, 480));
    assert_ne!(en.as_raw(), fr.as_raw());
    assert!(
        en.pixels()
            .filter(|c| c[0] > 200 && c[1] < 40 && c[2] > 150)
            .count()
            > 5000
    );
    let s = p.current_mut().unwrap();
    s.popouts.push(Popout {
        crop_x: 60.,
        crop_y: 40.,
        crop_width: 30.,
        crop_height: 30.,
        x: 20.,
        y: 30.,
        shadow: Shadow {
            enabled: false,
            ..Default::default()
        },
        ..Default::default()
    });
    s.elements.push(Element {
        text: "Native".into(),
        x: 50.,
        y: 50.,
        font_size: 20.,
        ..Default::default()
    });
    let composed = renderer.render(&p, 0, "en", None).unwrap();
    assert_ne!(en.as_raw(), composed.as_raw());
    let preview = renderer.render(&p, 0, "en", Some(120)).unwrap();
    assert_eq!(preview.dimensions(), (60, 120));
}
#[test]
fn actual_glb_models_render_screen_and_rotation() {
    let mut p = fixture();
    let mut renderer = Renderer::default();
    for kind in ["iphone", "samsung"] {
        let s = p.current_mut().unwrap();
        s.screenshot.use_3d = true;
        s.screenshot.device_3d = kind.into();
        let front = renderer.render(&p, 0, "en", None).unwrap();
        let colored = front
            .pixels()
            .filter(|c| c[0] > 200 && c[1] < 60 && c[2] > 140)
            .count();
        assert!(
            colored > 2000,
            "{kind}: screenshot missing from 3D display ({colored} pixels)"
        );
        p.current_mut().unwrap().screenshot.rotation_3d.y = 35.;
        let turned = renderer.render(&p, 0, "en", None).unwrap();
        assert_ne!(front.as_raw(), turned.as_raw());
        p.current_mut().unwrap().screenshot.rotation_3d.y = 0.;
    }
}
#[test]
fn zip_exports_all_languages_and_exact_output_dimensions() {
    let p = fixture();
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("screens.zip");
    let mut progress = vec![];
    render::export_zip(&p, &path, None, |p| progress.push(p)).unwrap();
    assert_eq!(progress.last(), Some(&1.));
    let mut archive = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    assert_eq!(archive.len(), 2);
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).unwrap();
        assert!(file.enclosed_name().is_some());
        assert!(file.name().starts_with("en/") || file.name().starts_with("fr/"));
        let mut bytes = vec![];
        file.read_to_end(&mut bytes).unwrap();
        assert_eq!(
            image::load_from_memory(&bytes)
                .unwrap()
                .into_rgba8()
                .dimensions(),
            (240, 480)
        );
    }
}
#[test]
fn image_and_svg_import_and_atomic_replace() {
    let temp = tempfile::tempdir().unwrap();
    let p = fixture();
    let image = temp.path().join("sample.png");
    std::fs::write(
        &image,
        storage::decode_url(&p.current().unwrap().localized_images["en"].src).unwrap(),
    )
    .unwrap();
    assert!(
        storage::read_asset(&image)
            .unwrap()
            .src
            .starts_with("data:image/png")
    );
    let svg = temp.path().join("shape.svg");
    std::fs::write(&svg,r##"<svg xmlns="http://www.w3.org/2000/svg" width="50" height="50"><rect width="50" height="50" fill="#ff0000"/></svg>"##).unwrap();
    let asset = storage::read_asset(&svg).unwrap();
    let mut renderer = Renderer::default();
    let img = renderer.image(&asset.src).unwrap();
    assert_eq!(img.get_pixel(10, 10)[0], 255);
    let path = temp.path().join("atomic.json");
    fullapp_store::atomic_write(&path, b"first").unwrap();
    fullapp_store::atomic_write(&path, b"second").unwrap();
    assert_eq!(std::fs::read(path).unwrap(), b"second");
}
#[test]
fn rejects_bad_backups_and_unknown_export_languages() {
    for malformed in [
        br#"{"projects":[42]}"#.as_slice(),
        br#"{"projects":[{"screenshots":[42]}]}"#,
    ] {
        assert!(storage::parse_projects(malformed).is_err());
    }
    assert!(storage::parse_projects(br#"{"version":99,"projects":[]}"#).is_err());
    assert!(storage::parse_projects(br#"{"projects":[{"screenshots":[{"localizedImages":{"en":{"src":"https://invalid"}}}]}]}"#).is_err());
    let p = fixture();
    let tmp = tempfile::tempdir().unwrap();
    assert!(
        render::export_zip(&p, &tmp.path().join("bad.zip"), Some("../escape"), |_| {}).is_err()
    );
}
#[test]
fn alpha_quad_has_no_diagonal_seam() {
    use fullapp_build::screen::render::raster;
    let mut out = RgbaImage::new(16, 16);
    let src = RgbaImage::from_pixel(16, 16, Rgba([255, 0, 0, 128]));
    raster::layer(
        &mut out,
        &src,
        glam::Vec2::splat(8.),
        glam::Vec2::splat(16.),
        0.,
        0.,
        100.,
    );
    for p in out.pixels() {
        assert_eq!(p[3], 128)
    }
}

#[test]
fn headless_export_accepts_original_appscreen_backups() {
    let project = fixture();
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("project.json");
    let output = tmp.path().join("export.zip");
    storage::export_projects(&source, &[project]).unwrap();
    fullapp_build::screen::export(&source, &output, Some("all")).unwrap();
    let mut archive = zip::ZipArchive::new(std::fs::File::open(output).unwrap()).unwrap();
    assert_eq!(archive.len(), 2);
    for lang in ["en", "fr"] {
        assert!(
            archive
                .by_name(&format!("{lang}/01_A___screenshot.png"))
                .is_ok()
        );
    }
}

#[test]
fn screens_sidecar_roundtrips_assets_and_exports_from_fullapp_project_path() {
    let mut document = storage::Document::default();
    document.project = fixture();
    document.tab = "Elements".into();
    document.zoom = 1.25;
    let asset = document.project.current().unwrap().localized_images["en"].clone();
    let vector = storage::data_url(
        br#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20"><rect width="20" height="20"/></svg>"#,
        "image/svg+xml",
    );
    let graphic = Element {
        kind: "graphic".into(),
        src: Some(vector),
        ..Default::default()
    };
    let screen = document.project.current_mut().unwrap();
    screen.background.image_src = Some(asset.src.clone());
    screen.elements.push(graphic.clone());
    screen.localized_images.insert("fr".into(), asset.clone());
    document.project.defaults.background.image_src = Some(asset.src);
    document.project.defaults.elements.push(graphic);

    let tmp = tempfile::tempdir().unwrap();
    let project_json = tmp.path().join("app.id.json");
    std::fs::write(&project_json, b"{}").unwrap();
    let dirs = fullapp_module::ProjectDirs::new(&project_json);
    storage::save_document(&dirs.screens, &document).unwrap();

    let manifest = std::fs::read_to_string(dirs.screens.join("screens.json")).unwrap();
    assert!(!manifest.contains("data:image"));
    let assets: Vec<_> = std::fs::read_dir(dirs.screens.join("assets"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(assets.len(), 2);
    assert!(assets.iter().all(|asset| asset.is_file()));

    let reopened = storage::load_document(&dirs.screens).unwrap().unwrap();
    assert_eq!(reopened.tab, document.tab);
    assert_eq!(reopened.zoom, document.zoom);
    assert_eq!(
        serde_json::to_value(reopened.project).unwrap(),
        serde_json::to_value(&document.project).unwrap()
    );
    let output = tmp.path().join("french.zip");
    fullapp_build::screen::export(&project_json, &output, Some("fr")).unwrap();
    let mut archive = zip::ZipArchive::new(std::fs::File::open(output).unwrap()).unwrap();
    assert_eq!(archive.len(), 1);
    assert!(archive.by_name("fr/01_A___screenshot.png").is_ok());

    document.project.current_mut().unwrap().background.image_src = Some("invalid asset".into());
    assert!(storage::save_document(&dirs.screens, &document).is_err());
    assert_eq!(
        manifest,
        std::fs::read_to_string(dirs.screens.join("screens.json")).unwrap()
    );
}

#[test]
fn legacy_appscreen_sidecar_is_loaded_and_rewritten_with_relative_assets() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let manifest = dir.join("screens.json");
    let project = fixture();
    let original_asset = project.current().unwrap().localized_images["en"]
        .src
        .clone();
    let legacy = serde_json::json!({
        "version": 3,
        "projects": [Project::default(), project],
        "selected": 1,
        "settings": {"tab": "Device", "api_key": "legacy-private-key"}
    });
    std::fs::write(&manifest, serde_json::to_vec(&legacy).unwrap()).unwrap();
    let imported = storage::load_document(dir).unwrap().unwrap();
    assert_eq!(imported.tab, "Device");
    assert_eq!(
        imported.project.current().unwrap().localized_images["en"].src,
        original_asset
    );
    storage::save_document(dir, &imported).unwrap();
    let bytes = std::fs::read_to_string(&manifest).unwrap();
    assert!(bytes.contains("assets/"));
    assert!(!bytes.contains("legacy-private-key"));
    assert_eq!(
        storage::load_document(dir)
            .unwrap()
            .unwrap()
            .project
            .current()
            .unwrap()
            .localized_images["en"]
            .src,
        original_asset
    );
}
