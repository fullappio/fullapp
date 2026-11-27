//! GENERAL › App Assets as FlutterFlow Studio 7.2.44 draws it (evidence/settings-parite-20261121/flutterflow/
//! 01-general/02-app-assets): four folding cards, Splash, Launcher Icon, Android Adaptive Icon and Error Image, each
//! with its « Select asset » picker; the splash's image reveals its fit, size, minimum duration, colours and a phone
//! preview; the adaptive icon's foreground reveals the warning, its background type and preview.
//!
//! The settings (`project.settings`): assets.splash_image, assets.splash_fit (Cover), assets.splash_width /
//! assets.splash_height (a number, « inf », or empty) with assets.splash_width_unit / …_height_unit (PX or %),
//! assets.splash_duration (ms, empty = 1000), assets.splash_color (Transparent), assets.preloading_color (Unset),
//! assets.launcher_icon, assets.adaptive_icon, assets.adaptive_background_type (Unset, Color, Image),
//! assets.adaptive_background, assets.adaptive_background_image, assets.error_image. Their effect on the exported
//! code is in codegen::app_assets (launcher icons, splash, error image).
use crate::setting::control::color_of;
use crate::core::project_setting as setting;
pub use crate::widget::image::error_image_path;
use ecolor::Color32;

pub const DOCS: &str = "https://docs.flutterflow.io/resources/projects/settings/general-settings/#app-assets";

/// The seven Image Fit choices, their glyph (Lucide) and the original's tooltips.
pub const FITS: [(&str, char, &str); 7] = [
    ("Fill", '\u{e121}', "Fill. Take up the entire space."),
    ("Contain", '\u{e167}', "Contain. As large as possible while still containing the widget entirely within the available space."),
    ("Cover", '\u{e112}', "Cover. As small as possible while still covering the entire available space."),
    ("Fit Width", '\u{e1c6}', "Fit Width. Make sure the full width of the widget is shown, regardless of whether this means it overflows the available space vertically."),
    ("Fit Height", '\u{e1c7}', "Fit Height. Make sure the full height of the widget is shown, regardless of whether this means it overflows the available space horizontally."),
    ("None", '\u{e1b2}', "None. Center the widget and crop any part of it that overflows the available space."),
    ("Scale Down", '\u{e220}', "Scale Down. Center the widget and scale it down until it fits within the available space."),
];
pub const TIP_MIN_DURATION: &str = "Set the minimum duration for which the splash screen will be displayed (defaults to 1000ms).";
pub const TIP_ADAPTIVE_COLOR: &str = "The color to use in the background of the adaptive icon.";
pub const ADAPTIVE_HELP: &str = "Android 8.0 and later use adaptive icons, made of a background and a foreground layer. Run flutter pub run flutter_launcher_icons:main before running the app for it to appear.";
pub const FOREGROUND_WARNING: &str = "The foreground image will be used as the launcher icon for iOS and web deployment.";
pub const BACKGROUND_TYPES: [&str; 3] = ["Unset", "Color", "Image"];

pub fn fit(p: &crate::core::model::Project) -> &'static str {
    let v = setting::assets::SPLASH_FIT.str(p);
    FITS.iter().map(|f| f.0).find(|f| *f == v).unwrap_or("Cover")
}

/// A splash dimension: Some(points) in PX, Some(% of the screen as a negative-free share) in %, `f32::INFINITY` for
/// « inf », None when unset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dim { Px(f32), Percent(f32), Infinite }

/// The PX value lives in `key`, the % value in `key`_pct; the unit picks one. An empty % falls back on the PX value,
/// as the original's preview does (20-width-pourcent).
pub fn dim(p: &crate::core::model::Project, key: &setting::Key, pct_key: &setting::Key, unit_key: &setting::Key) -> Option<Dim> {
    let px = || {
        let v = key.or(p, "");
        let v = v.trim();
        if v == "inf" { return Some(Dim::Infinite); }
        v.parse::<f32>().ok().filter(|n| n.is_finite() && *n >= 0.0).map(Dim::Px)
    };
    if unit_key.or(p, "PX") == "%" {
        if let Some(n) = pct_key.str(p).trim().parse::<f32>().ok().filter(|n| n.is_finite() && *n >= 0.0) { return Some(Dim::Percent(n)); }
    }
    px()
}

/// Minimum splash duration in ms: the field's value, else 1000.
pub fn min_duration(p: &crate::core::model::Project) -> u32 {
    setting::assets::SPLASH_DURATION.parse::<u32>(p).unwrap_or(1000)
}

pub fn background_type(p: &crate::core::model::Project) -> &'static str {
    match setting::assets::ADAPTIVE_BACKGROUND_TYPE.str(p) { "Color" => "Color", "Image" => "Image", _ => "Unset" }
}

// ------------------------------------------------------------------------------------------------ the exported app


/// The icon iOS and the web use: the adaptive icon's foreground when there is one (the original's warning), else the
/// launcher icon. Android's legacy icon: the launcher icon, else the foreground.
pub fn ios_icon(p: &crate::core::model::Project) -> Option<String> {
    [setting::assets::ADAPTIVE_ICON.get(p), setting::assets::LAUNCHER_ICON.get(p)].into_iter().find(|s| !s.trim().is_empty())
}
pub fn android_icon(p: &crate::core::model::Project) -> Option<String> {
    [setting::assets::LAUNCHER_ICON.get(p), setting::assets::ADAPTIVE_ICON.get(p)].into_iter().find(|s| !s.trim().is_empty())
}

/// A colour setting as Android's and Flutter's « #RRGGBB » (alpha dropped), if it has one.
pub fn hex6(p: &crate::core::model::Project, key: &setting::Key) -> Option<String> {
    let c = color_of(p, &key.or(p, ""))?;
    let [r, g, b, _] = c.to_srgba_unmultiplied();
    Some(format!("#{r:02X}{g:02X}{b:02X}"))
}

/// The Dart colour of a colour setting (`Color(0xAARRGGBB)`), if it has one.
pub fn dart_color(p: &crate::core::model::Project, key: &setting::Key) -> Option<String> {
    let c = color_of(p, &key.or(p, ""))?;
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    Some(format!("Color(0x{a:02X}{r:02X}{g:02X}{b:02X})"))
}

pub fn read_image(source: &str) -> Option<image::RgbaImage> {
    let bytes = std::fs::read(crate::render::media::local_path(source)).ok()?;
    image::load_from_memory(&bytes).ok().map(|i| i.to_rgba8())
}

pub fn png(img: &image::RgbaImage) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    let _ = image::DynamicImage::ImageRgba8(img.clone()).write_to(&mut out, image::ImageFormat::Png);
    out.into_inner()
}

pub fn resized(img: &image::RgbaImage, size: u32, opaque: bool) -> Vec<u8> {
    let mut r = image::imageops::resize(img, size, size, image::imageops::FilterType::Lanczos3);
    if opaque {
        // The App Store refuses an icon with transparency: over white.
        for p in r.pixels_mut() { let a = p.0[3] as u32; for i in 0..3 { p.0[i] = ((p.0[i] as u32 * a + 255 * (255 - a)) / 255) as u8; } p.0[3] = 255; }
    }
    png(&r)
}

/// The launcher icons the exported app ships, as `flutter_launcher_icons` makes them from the App Assets images:
/// Android's mipmaps (and its adaptive icon), iOS's AppIcon set, the web's icons. Written over the platform folders'
/// default icons. Nothing when no icon is chosen.
pub fn icon_files(p: &crate::core::model::Project) -> Vec<(String, Vec<u8>)> {
    let mut out = vec![];
    let platforms = crate::setting::platform_settings::enabled(p);
    if platforms.contains(&"android") {
        if let Some(img) = android_icon(p).and_then(|s| read_image(&s)) {
            for (dir, size) in [("mdpi", 48), ("hdpi", 72), ("xhdpi", 96), ("xxhdpi", 144), ("xxxhdpi", 192)] {
                out.push((format!("android/app/src/main/res/mipmap-{dir}/ic_launcher.png"), resized(&img, size, false)));
            }
        }
        if let Some(fg) = Some(setting::assets::ADAPTIVE_ICON.get(p)).filter(|s| !s.is_empty()).and_then(|s| read_image(&s)) {
            for (dir, size) in [("mdpi", 108), ("hdpi", 162), ("xhdpi", 216), ("xxhdpi", 324), ("xxxhdpi", 432)] {
                out.push((format!("android/app/src/main/res/drawable-{dir}/ic_launcher_foreground.png"), resized(&fg, size, false)));
            }
            let background = match background_type(p) {
                "Image" => match Some(setting::assets::ADAPTIVE_BACKGROUND_IMAGE.get(p)).filter(|s| !s.is_empty()).and_then(|s| read_image(&s)) {
                    Some(bg) => {
                        for (dir, size) in [("mdpi", 108), ("hdpi", 162), ("xhdpi", 216), ("xxhdpi", 324), ("xxxhdpi", 432)] {
                            out.push((format!("android/app/src/main/res/drawable-{dir}/ic_launcher_background.png"), resized(&bg, size, false)));
                        }
                        "@drawable/ic_launcher_background".to_string()
                    }
                    None => "@color/ic_launcher_background".to_string(),
                },
                _ => "@color/ic_launcher_background".to_string(),
            };
            let color = (background_type(p) == "Color").then(|| hex6(p, &setting::assets::ADAPTIVE_BACKGROUND)).flatten().unwrap_or_else(|| "#FFFFFF".into());
            out.push(("android/app/src/main/res/values/ic_launcher_background.xml".into(),
                format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n    <color name=\"ic_launcher_background\">{color}</color>\n</resources>\n").into_bytes()));
            out.push(("android/app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml".into(),
                format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<adaptive-icon xmlns:android=\"http://schemas.android.com/apk/res/android\">\n  <background android:drawable=\"{background}\"/>\n  <foreground>\n      <inset\n          android:drawable=\"@drawable/ic_launcher_foreground\"\n          android:inset=\"16%\" />\n  </foreground>\n</adaptive-icon>\n").into_bytes()));
        }
    }
    if let Some(img) = ios_icon(p).and_then(|s| read_image(&s)) {
        if platforms.contains(&"ios") {
            for (path, _) in crate::export::platform_scaffold_files::FILES.iter().filter(|(path, _)| path.starts_with("ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-")) {
                // « Icon-App-83.5x83.5@2x.png » → 167.
                let name = path.rsplit('/').next().unwrap_or("").trim_start_matches("Icon-App-").trim_end_matches(".png");
                let Some((side, scale)) = name.split_once('x').and_then(|(s, rest)| Some((s.parse::<f32>().ok()?, rest.rsplit_once('@')?.1.trim_end_matches('x').parse::<f32>().ok()?))) else { continue };
                out.push((path.to_string(), resized(&img, (side * scale).round() as u32, true)));
            }
        }
        if platforms.contains(&"web") {
            for (path, size) in [("web/icons/Icon-192.png", 192), ("web/icons/Icon-512.png", 512), ("web/icons/Icon-maskable-192.png", 192), ("web/icons/Icon-maskable-512.png", 512)] {
                out.push((path.into(), resized(&img, size, false)));
            }
            if setting::assets::FAVICON.str(p).trim().is_empty() { out.push(("web/favicon.png".into(), resized(&img, 32, false))); }
        }
    }
    // Pre-loading Color: the native launch screen's colour, shown before Flutter draws its first frame.
    if let Some(color) = hex6(p, &setting::assets::PRELOADING_COLOR) {
        if platforms.contains(&"android") {
            out.push(("android/app/src/main/res/values/launch_background.xml".into(),
                format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n    <color name=\"launch_background\">{color}</color>\n</resources>\n").into_bytes()));
            for dir in ["drawable", "drawable-v21"] {
                out.push((format!("android/app/src/main/res/{dir}/launch_background.xml"),
                    "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<layer-list xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <item android:drawable=\"@color/launch_background\" />\n</layer-list>\n".as_bytes().to_vec()));
            }
        }
        if platforms.contains(&"ios") {
            let c = color_of(p, &setting::assets::PRELOADING_COLOR.get(p)).unwrap_or(Color32::WHITE).to_srgba_unmultiplied();
            if let Some((_, bytes)) = crate::export::platform_scaffold_files::FILES.iter().find(|(path, _)| *path == "ios/Runner/Base.lproj/LaunchScreen.storyboard") {
                let text = String::from_utf8_lossy(bytes).replace("<color key=\"backgroundColor\" red=\"1\" green=\"1\" blue=\"1\" alpha=\"1\"",
                    &format!("<color key=\"backgroundColor\" red=\"{:.3}\" green=\"{:.3}\" blue=\"{:.3}\" alpha=\"1\"", c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0));
                out.push(("ios/Runner/Base.lproj/LaunchScreen.storyboard".into(), text.into_bytes()));
            }
        }
    }
    out
}

/// The `flutter_launcher_icons` block of pubspec.yaml (the command the Android Adaptive Icon's help names), empty
/// when no icon is chosen.
pub fn launcher_icons_yaml(p: &crate::core::model::Project) -> String {
    let (Some(android), Some(ios)) = (android_icon(p), ios_icon(p)) else { return String::new() };
    let path = |s: &str| crate::render::media::export_path(s);
    let mut t = format!("\nflutter_launcher_icons:\n  android: true\n  ios: true\n  remove_alpha_ios: true\n  image_path: \"{}\"\n", path(&android));
    if ios != android { t.push_str(&format!("  image_path_ios: \"{}\"\n", path(&ios))); }
    let fg = setting::assets::ADAPTIVE_ICON.get(p);
    if !fg.is_empty() {
        t.push_str(&format!("  adaptive_icon_foreground: \"{}\"\n", path(&fg)));
        let bg = match background_type(p) {
            "Image" if !setting::assets::ADAPTIVE_BACKGROUND_IMAGE.str(p).is_empty() => path(setting::assets::ADAPTIVE_BACKGROUND_IMAGE.str(p)),
            "Color" => hex6(p, &setting::assets::ADAPTIVE_BACKGROUND).unwrap_or_else(|| "#FFFFFF".into()),
            _ => "#FFFFFF".into(),
        };
        t.push_str(&format!("  adaptive_icon_background: \"{bg}\"\n"));
    }
    t.push_str(&format!("  web:\n    generate: true\n    image_path: \"{}\"\n", path(&ios)));
    t
}

/// The splash the exported app shows on start, as the original's (createNonAuthSplashWidgetConfigCode): its image
/// centred on its background colour, sized and fitted as set, for the minimum duration; then the entry page. The
/// class goes at the end of main.dart; None without a splash image.
pub fn splash_class(p: &crate::core::model::Project) -> Option<String> {
    let source = setting::assets::SPLASH_IMAGE.get(p);
    if source.trim().is_empty() { return None; }
    let image = if crate::render::media::is_remote(&source) { format!("Image.network({}", crate::export::codegen::dart_str(&source)) } else { format!("Image.asset({}", crate::export::codegen::dart_str(&crate::render::media::export_path(&source))) };
    let side = |key: &setting::Key, pct: &setting::Key, unit: &setting::Key, axis: &str| match dim(p, key, pct, unit) {
        Some(Dim::Px(v)) => Some(crate::export::codegen::dart_f32(v)),
        Some(Dim::Percent(v)) => Some(format!("MediaQuery.sizeOf(context).{axis} * {}", crate::export::codegen::dart_f32(v / 100.0))),
        Some(Dim::Infinite) => Some("double.infinity".into()),
        None => None,
    };
    let mut args = vec![];
    if let Some(w) = side(&setting::assets::SPLASH_WIDTH, &setting::assets::SPLASH_WIDTH_PCT, &setting::assets::SPLASH_WIDTH_UNIT, "width") { args.push(format!("width: {w}")); }
    if let Some(h) = side(&setting::assets::SPLASH_HEIGHT, &setting::assets::SPLASH_HEIGHT_PCT, &setting::assets::SPLASH_HEIGHT_UNIT, "height") { args.push(format!("height: {h}")); }
    let fit = match fit(p) { "Fill" => "fill", "Contain" => "contain", "Fit Width" => "fitWidth", "Fit Height" => "fitHeight", "None" => "none", "Scale Down" => "scaleDown", _ => "cover" };
    args.push(format!("fit: BoxFit.{fit}"));
    let background = dart_color(p, &setting::assets::SPLASH_COLOR).unwrap_or_else(|| "Colors.transparent".into());
    Some(format!("\n/// The splash (App Assets): shown for {ms} ms at least, then the entry page.\nclass SplashScreen extends StatefulWidget {{\n  const SplashScreen({{super.key, required this.child}});\n  final Widget child;\n\n  @override\n  State<SplashScreen> createState() => _SplashScreenState();\n}}\n\nclass _SplashScreenState extends State<SplashScreen> {{\n  bool _showSplashImage = true;\n\n  @override\n  void initState() {{\n    super.initState();\n    Future.delayed(const Duration(milliseconds: {ms}), () {{\n      if (mounted) setState(() => _showSplashImage = false);\n    }});\n  }}\n\n  @override\n  Widget build(BuildContext context) {{\n    if (!_showSplashImage) return widget.child;\n    return Container(\n      color: {background},\n      child: Center(\n        child: {image}, {}),\n      ),\n    );\n  }}\n}}\n",
        args.join(", "), ms = min_duration(p)))
}

#[cfg(test)]
mod export_tests {
    use super::*;

    fn project_with_image() -> (crate::core::model::Project, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("fullapp-app-assets-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("logo.png");
        image::RgbaImage::from_pixel(64, 64, image::Rgba([0x36, 0x6A, 0xD2, 0xFF])).save(&file).unwrap();
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        let source = file.to_string_lossy().into_owned();
        p.assets.push(source.clone());
        setting::assets::SPLASH_IMAGE.set(&mut p, source.clone());
        (p, file)
    }

    #[test]
    fn the_splash_is_exported_with_its_settings() {
        let (mut p, _) = project_with_image();
        let class = splash_class(&p).unwrap();
        assert!(class.contains("Duration(milliseconds: 1000)") && class.contains("fit: BoxFit.cover") && class.contains("color: Colors.transparent"), "{class}");
        setting::assets::SPLASH_WIDTH.set(&mut p, "200.0");
        setting::assets::SPLASH_HEIGHT_UNIT.set(&mut p, "%");
        setting::assets::SPLASH_HEIGHT_PCT.set(&mut p, "50");
        setting::assets::SPLASH_DURATION.set(&mut p, "1500");
        setting::assets::SPLASH_FIT.set(&mut p, "Contain");
        setting::assets::SPLASH_COLOR.set(&mut p, "Primary");
        let class = splash_class(&p).unwrap();
        assert!(class.contains("width: 200.0, height: MediaQuery.sizeOf(context).height * 0.5, fit: BoxFit.contain"), "{class}");
        assert!(class.contains("Duration(milliseconds: 1500)") && class.contains("color: Color(0xFF4B39EF)"), "{class}");
        let main = crate::export::codegen::main_file(&p).text;
        assert!(main.contains("builder: (context, child) => SplashScreen(child: child!),"), "{main}");
        assert!(main.contains("class SplashScreen extends StatefulWidget"), "{main}");
        setting::assets::SPLASH_IMAGE.clear(&mut p);
        assert!(splash_class(&p).is_none());
        assert!(!crate::export::codegen::main_file(&p).text.contains("SplashScreen"));
    }

    #[test]
    fn launcher_and_adaptive_icons_are_exported() {
        let (mut p, file) = project_with_image();
        assert!(icon_files(&p).is_empty() && launcher_icons_yaml(&p).is_empty());
        let source = file.to_string_lossy().into_owned();
        setting::assets::LAUNCHER_ICON.set(&mut p, source.clone());
        let files = icon_files(&p);
        let paths: Vec<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
        assert!(paths.contains(&"android/app/src/main/res/mipmap-xxxhdpi/ic_launcher.png"), "{paths:?}");
        assert!(paths.contains(&"ios/Runner/Assets.xcassets/AppIcon.appiconset/Icon-App-1024x1024@1x.png"), "{paths:?}");
        let ios = &files.iter().find(|(p, _)| p.ends_with("Icon-App-83.5x83.5@2x.png")).unwrap().1;
        let img = image::load_from_memory(ios).unwrap();
        assert_eq!((img.width(), img.height()), (167, 167));
        assert!(launcher_icons_yaml(&p).contains("image_path: \"assets/images/"));
        // The adaptive icon: foreground, colour background.
        setting::assets::ADAPTIVE_ICON.set(&mut p, source.clone());
        setting::assets::ADAPTIVE_BACKGROUND_TYPE.set(&mut p, "Color");
        setting::assets::ADAPTIVE_BACKGROUND.set(&mut p, "#FFFF0000");
        let files = icon_files(&p);
        let xml = |name: &str| String::from_utf8(files.iter().find(|(p, _)| p.ends_with(name)).unwrap().1.clone()).unwrap();
        assert!(xml("mipmap-anydpi-v26/ic_launcher.xml").contains("@color/ic_launcher_background"));
        assert!(xml("values/ic_launcher_background.xml").contains("#FF0000"));
        assert!(launcher_icons_yaml(&p).contains("adaptive_icon_background: \"#FF0000\""));
        // Pre-loading colour: the launch screens.
        setting::assets::PRELOADING_COLOR.set(&mut p, "Primary");
        let files = icon_files(&p);
        assert!(String::from_utf8(files.iter().find(|(p, _)| p.ends_with("values/launch_background.xml")).unwrap().1.clone()).unwrap().contains("#4B39EF"));
        assert!(String::from_utf8(files.iter().find(|(p, _)| p.ends_with("LaunchScreen.storyboard")).unwrap().1.clone()).unwrap().contains("red=\"0.294\""));
    }

    #[test]
    fn app_assets_media_count_as_used() {
        // Download Unused Project Assets off: the images App Assets names are still exported.
        let (mut p, file) = project_with_image();
        let source = file.to_string_lossy().into_owned();
        setting::assets::LAUNCHER_ICON.set(&mut p, source.clone());
        assert_eq!(setting::download::UNUSED_ASSETS.or(&p, "false"), "false");
        assert!(crate::render::media::export_sources(&p).contains(&source));
        setting::assets::SPLASH_IMAGE.clear(&mut p);
        setting::assets::LAUNCHER_ICON.clear(&mut p);
        assert!(!crate::render::media::export_sources(&p).contains(&source));
    }

    #[test]
    fn the_error_image_replaces_the_broken_image_icon() {
        let (mut p, file) = project_with_image();
        assert!(error_image_path(&p).is_none());
        setting::assets::ERROR_IMAGE.set(&mut p, file.to_string_lossy().into_owned());
        assert!(error_image_path(&p).unwrap().starts_with("assets/images/"));
    }
}
