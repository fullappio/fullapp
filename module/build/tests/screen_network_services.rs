#[test]
#[ignore = "requires internet access; run with an isolated APPSCREEN_DATA_DIR"]
fn google_fonts_and_lucide_contracts() {
    assert!(
        std::env::var_os("APPSCREEN_DATA_DIR").is_some(),
        "Use an isolated data directory"
    );
    let fonts = fullapp_build::screen::services::font_catalog().unwrap();
    assert!(fonts.iter().any(|f| f == "Inter"));
    assert!(fonts.len() > 1000);
    let family = fullapp_build::screen::services::install_google_font("Inter").unwrap();
    assert_eq!(family, "Inter");
    let names = fullapp_build::screen::render::text::Typography::default().families();
    assert!(names.iter().any(|f| f == "Inter"));
    let svg = fullapp_build::screen::services::fetch_icon("star").unwrap();
    assert!(
        String::from_utf8(fullapp_build::screen::storage::decode_url(&svg).unwrap())
            .unwrap()
            .contains("<svg")
    );
}
