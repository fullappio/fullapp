//! Optional service compatibility checks; no AI requests or credentials are used.
#[test]
#[ignore = "requires internet access; run with an isolated APPSCREEN_DATA_DIR"]
fn google_fonts_and_lucide_contracts() {
    assert!(
        std::env::var_os("APPSCREEN_DATA_DIR").is_some(),
        "Use an isolated data directory"
    );
    let fonts = fullapp_screens::services::font_catalog().unwrap();
    assert!(fonts.iter().any(|f| f == "Inter"));
    assert!(fonts.len() > 1000);
    let family = fullapp_screens::services::install_google_font("Inter").unwrap();
    assert_eq!(family, "Inter");
    let names = fullapp_screens::render::text::Typography::default().families();
    assert!(names.iter().any(|f| f == "Inter"));
    let svg = fullapp_screens::services::fetch_icon("star").unwrap();
    assert!(
        String::from_utf8(fullapp_screens::storage::decode_url(&svg).unwrap())
            .unwrap()
            .contains("<svg")
    );
}
