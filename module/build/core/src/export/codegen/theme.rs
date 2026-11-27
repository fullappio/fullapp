//! `lib/core/app_theme.dart`: the theme's colours, text styles and fonts, light and dark (`ThemeData` with the
//! project's colours and styles as extensions, PLAN_CODE_PROPRE.md lot 4c).

use super::*;

pub fn theme_file(project: &Project) -> CodeFile {
    let n = &Names::STANDARD;
    let mut t = String::from("import 'package:flutter/material.dart';\nimport 'package:google_fonts/google_fonts.dart';\n\n");
    standard_theme(project, &mut t);
    // google_fonts names a font after its one weight and style (GoogleFonts.inter() is 'Inter_regular', only Inter
    // Regular): a copyWith of another weight keeps that font and draws Regular. A new weight, style or Google family
    // goes back through google_fonts, which loads the matching font (FlutterFlow passes `font: GoogleFonts.inter(…)`).
    t.push_str("/// The Google Fonts families by the name google_fonts gives their fonts ('InterTight' for 'Inter Tight').\nfinal Map<String, String> _googleFontsFamilies = {for (final name in GoogleFonts.asMap().keys) name.replaceAll(' ', ''): name};\n\n");
    t.push_str("/// A text style changed (`context.appTextStyles.bodyMedium.override(color: …, fontSize: 16)`): `copyWith`, and a\n/// Google font of another weight, style or family loaded through google_fonts (a Google font holds one weight and\n/// style: `copyWith(fontWeight: FontWeight.w600)` alone would keep drawing the regular one).\n");
    t.push_str("extension TextStyleHelper on TextStyle {\n  TextStyle override({TextStyle? font, Color? color, String? fontFamily, double? fontSize, FontWeight? fontWeight, FontStyle? fontStyle, TextDecoration? decoration, double? letterSpacing, double? lineHeight, List<Shadow>? shadows, String? package, bool useGoogleFonts = true}) {\n    // A font given as a style (`font: GoogleFonts.inter(…)`): that style with these values.\n    if (font != null) return font.copyWith(color: color ?? this.color, fontSize: fontSize ?? this.fontSize, fontWeight: fontWeight ?? this.fontWeight, fontStyle: fontStyle ?? this.fontStyle, decoration: decoration ?? this.decoration, letterSpacing: letterSpacing ?? this.letterSpacing, height: lineHeight ?? height, shadows: shadows ?? this.shadows);\n    final style = copyWith(color: color, fontFamily: fontFamily, package: package, fontSize: fontSize, fontWeight: fontWeight, fontStyle: fontStyle, decoration: decoration, letterSpacing: letterSpacing, height: lineHeight, shadows: shadows);\n    // A Google font holds one weight and style ('Inter_regular', 'InterTight_600'): another weight, style or family\n    // is loaded through google_fonts.\n    if (!useGoogleFonts || (fontFamily == null && fontWeight == null && fontStyle == null)) return style;\n    final current = this.fontFamily ?? '';\n    final variant = current.lastIndexOf('_');\n    final family = fontFamily ?? (variant > 0 ? _googleFontsFamilies[current.substring(0, variant)] : null);\n    return family != null && GoogleFonts.asMap().containsKey(family) ? GoogleFonts.getFont(family, textStyle: style) : style;\n  }\n}\n");
    CodeFile { path: format!("lib/{}", n.support(n.theme_file)), text: t }
}

/// The font of a theme style (its Google Fonts getter: `interTight`) and its family's name ('Inter Tight').
fn style_font<'a>(project: &'a Project, s: &TextStyleDef) -> &'a str {
    if s.heading_font { &project.theme.heading_font } else { &project.theme.body_font }
}

/// The standard style's theme (lot 4c, PLAN_CODE_PROPRE.md): Flutter's `ThemeData`, light and dark, with the
/// project's colours and text styles as theme extensions (`AppColors`, `AppTextStyles`), read
/// `context.appColors.primary` and `context.appTextStyles.bodyMedium`. Material's colour scheme and text theme stay
/// Flutter's defaults: the Material widgets read them where the app sets nothing (a progress indicator, a data table's
/// checkbox, a field's error, Markdown, the text metrics under a button…), and the canvas draws those defaults.
fn standard_theme(project: &Project, t: &mut String) {
    let th = &project.theme;
    let n = &Names::STANDARD;
    let colors: Vec<String> = th.colors.iter().map(|c| camel(&c.name)).collect();
    let styles: Vec<String> = th.styles.iter().map(|s| camel(&s.name)).collect();
    let extensions = if styles.is_empty() { "[AppColors.MODE]" } else { "[AppColors.MODE, AppTextStyles.MODE]" };
    t.push_str(&format!("/// The app's light and dark themes (Theme in the editor), given to MaterialApp in main.dart.\n///\n/// Material's colour scheme and text theme are Flutter's defaults, which the Material widgets use where the app\n/// sets no colour or style of its own. The project's colours and text styles are theme extensions, read from the\n/// theme of the mode the app is in: `context.appColors.primary`, `context.appTextStyles.bodyMedium`.\nabstract final class {theme} {{\n", theme = n.theme));
    for (mode, brightness, dark) in [("light", "light", false), ("dark", "dark", true)] {
        let scrollbar = scrollbar_theme(project, dark).map(|s| format!("scrollbarTheme: {s}, ")).unwrap_or_default();
        // A getter, a new ThemeData each time MaterialApp is built (as FlutterFlow's style writes it in main.dart): a
        // ThemeData keeps the platform of when it was made (`ThemeData.platform`, which Switch.adaptive and the page
        // transitions read). A `static final` one kept the first platform it saw (the page bench's iPhone, then its
        // Pixel drew iOS switches).
        t.push_str(&format!("  static ThemeData get {mode} => ThemeData(brightness: Brightness.{brightness}, {scrollbar}extensions: {});\n", extensions.replace("MODE", mode)));
    }
    t.push_str("}\n\n");
    t.push_str("/// The project's colours and text styles in the theme around a widget.\nextension AppThemeContext on BuildContext {\n  /// The project's colours (Theme › Colors) in the app's mode: `context.appColors.primary`.\n  AppColors get appColors => Theme.of(this).extension<AppColors>()!;\n");
    if !styles.is_empty() {
        t.push_str("\n  /// The project's text styles (Theme › Typography) in the app's mode: `context.appTextStyles.bodyMedium`.\n  AppTextStyles get appTextStyles => Theme.of(this).extension<AppTextStyles>()!;\n");
    }
    t.push_str("}\n\n");
    // AppColors: a field per colour, light and dark, copyWith and lerp (ThemeExtension).
    t.push_str("/// The project's colours (Theme › Colors), light and dark: `context.appColors.primary`.\n@immutable\nclass AppColors extends ThemeExtension<AppColors> {\n");
    if colors.is_empty() {
        t.push_str("  const AppColors();\n\n  static const light = AppColors();\n  static const dark = AppColors();\n\n  @override\n  AppColors copyWith() => this;\n\n  @override\n  AppColors lerp(AppColors? other, double t) => this;\n}\n\n");
    } else {
        t.push_str(&format!("  const AppColors({{\n{}  }});\n\n", colors.iter().map(|c| format!("    required this.{c},\n")).collect::<String>()));
        for c in &colors { t.push_str(&format!("  final Color {c};\n")); }
        for (mode, dark) in [("light", false), ("dark", true)] {
            t.push_str(&format!("\n  static const {mode} = AppColors(\n"));
            for (c, color) in colors.iter().zip(&th.colors) {
                t.push_str(&format!("    {c}: {},\n", hex(if dark { color.dark } else { color.light })));
            }
            t.push_str("  );\n");
        }
        t.push_str(&format!("\n  @override\n  AppColors copyWith({{{}}}) => AppColors(\n{}      );\n", colors.iter().map(|c| format!("Color? {c}")).collect::<Vec<_>>().join(", "), colors.iter().map(|c| format!("        {c}: {c} ?? this.{c},\n")).collect::<String>()));
        t.push_str(&format!("\n  @override\n  AppColors lerp(AppColors? other, double t) {{\n    if (other is! AppColors) return this;\n    return AppColors(\n{}    );\n  }}\n}}\n\n", colors.iter().map(|c| format!("      {c}: Color.lerp({c}, other.{c}, t)!,\n")).collect::<String>()));
    }
    if styles.is_empty() { return; }
    // AppTextStyles: the theme's styles, in the mode's Primary Text (as FlutterFlow's getters).
    let primary_text = if colors.iter().any(|c| c == "primaryText") { "colors.primaryText" } else { "null" };
    t.push_str(&format!("/// The project's text styles (Theme › Typography), in the Primary Text of the app's mode:\n/// `context.appTextStyles.bodyMedium`.\n@immutable\nclass AppTextStyles extends ThemeExtension<AppTextStyles> {{\n  const AppTextStyles({{\n{}  }});\n\n", styles.iter().map(|s| format!("    required this.{s},\n")).collect::<String>()));
    for s in &styles { t.push_str(&format!("  final TextStyle {s};\n")); }
    t.push_str("\n  /// The styles in the colours of a mode.\n  factory AppTextStyles.inColors(AppColors colors) => AppTextStyles(\n");
    for (name, s) in styles.iter().zip(&th.styles) {
        let font = style_font(project, s);
        let weight = if s.bold { "w600" } else { "normal" };
        // A family google_fonts doesn't have (a template's own font: « SF Pro », « Brazila ») is the app's font asset
        // (codegen::pubspec, `fonts:`): `GoogleFonts.sFPRO` didn't compile.
        if crate::render::text_engine::fonts::google_family(font).is_some() || font.is_empty() {
            // The package's own method name (« DM Sans » is `dmSans`, not `dMSans`).
            let method = crate::render::text_engine::fonts::google_family(font).map(|f| f.method.to_string()).unwrap_or_else(|| camel(font));
            t.push_str(&format!("        {name}: GoogleFonts.{method}(color: {primary_text}, fontSize: {:.1}, fontWeight: FontWeight.{weight}),\n", s.size));
        } else {
            t.push_str(&format!("        {name}: TextStyle(fontFamily: {}, color: {primary_text}, fontSize: {:.1}, fontWeight: FontWeight.{weight}),\n", serde_json::to_string(font).unwrap_or_default().replace('"', "'"), s.size));
        }
    }
    t.push_str("      );\n\n  static final light = AppTextStyles.inColors(AppColors.light);\n  static final dark = AppTextStyles.inColors(AppColors.dark);\n");
    t.push_str(&format!("\n  @override\n  AppTextStyles copyWith({{{}}}) => AppTextStyles(\n{}      );\n", styles.iter().map(|s| format!("TextStyle? {s}")).collect::<Vec<_>>().join(", "), styles.iter().map(|s| format!("        {s}: {s} ?? this.{s},\n")).collect::<String>()));
    t.push_str(&format!("\n  @override\n  AppTextStyles lerp(AppTextStyles? other, double t) {{\n    if (other is! AppTextStyles) return this;\n    return AppTextStyles(\n{}    );\n  }}\n}}\n\n", styles.iter().map(|s| format!("      {s}: TextStyle.lerp({s}, other.{s}, t)!,\n")).collect::<String>()));
}

/// The standard theme's `AppTheme.of(context)`, for the code that still says FlutterFlow's theme by its names
/// (`final theme = AppTheme.of(context); theme.primaryText`, `bodyMediumFamily`: VocoStar's custom widgets): the
/// project's colours and styles by their names, read from the theme extensions. Added to the theme file by
/// `standard::finish` only when some code uses it.
/// The getters of `BuildContext` that read the project's colours and text styles (`context.appColors.primary`).
pub(crate) const COLORS_GETTER: &str = "appColors";
pub(crate) const STYLES_GETTER: &str = "appTextStyles";

pub(crate) fn standard_theme_by_name(project: &Project) -> String {
    let th = &project.theme;
    let n = &Names::STANDARD;
    let mut t = format!("/// The project's colours and text styles by their names in the editor (`{theme}Names.of(context).primaryText`),\n/// for code that keeps the theme in a variable or reads a style's font. The app's code reads `context.appColors`\n/// and `context.appTextStyles`.\nclass {theme}Names {{\n  {theme}Names.of(BuildContext context) : _context = context;\n  final BuildContext _context;\n\n", theme = n.theme);
    for c in &th.colors { t.push_str(&format!("  Color get {c} => _context.appColors.{c};\n", c = camel(&c.name))); }
    for s in &th.styles {
        t.push_str(&format!("  TextStyle get {c} => _context.appTextStyles.{c};\n  String get {c}Family => '{}';\n", style_font(project, s).replace('\'', ""), c = camel(&s.name)));
    }
    // FlutterFlow's earlier names of the text styles, which its theme keeps (deprecated) and older custom code reads
    // (SpaceConcertEvent's marquee: `title2`): the style each became.
    let own: Vec<String> = th.colors.iter().map(|c| camel(&c.name)).chain(th.styles.iter().map(|s| camel(&s.name))).collect();
    for (old, now) in [("title1", "Display Small"), ("title2", "Headline Medium"), ("title3", "Headline Small"), ("subtitle1", "Title Large"), ("subtitle2", "Title Medium"), ("bodyText1", "Body Medium"), ("bodyText2", "Body Small")] {
        if own.iter().any(|o| o == old) || !th.styles.iter().any(|s| s.name == now) { continue; }
        t.push_str(&format!("  TextStyle get {old} => {now};\n  String get {old}Family => {now}Family;\n", now = camel(now)));
    }
    for (old, now) in [("primaryColor", "Primary"), ("secondaryColor", "Secondary"), ("tertiaryColor", "Tertiary")] {
        if own.iter().any(|o| o == old) || !th.colors.iter().any(|c| c.name == now) { continue; }
        t.push_str(&format!("  Color get {old} => {};\n", camel(now)));
    }
    t.push_str("}\n");
    t
}

/// Theme › Scrollbar as ScrollbarThemeData (None when nothing is set); a theme colour is written in
/// the mode's own value.
pub(super) fn scrollbar_theme(project: &Project, dark: bool) -> Option<String> {
    let get = |k: &str| crate::core::project_setting::theme::scrollbar(k).get(project);
    let keys = ["thumb", "thickness", "radius", "min_thumb", "main_margin", "cross_margin", "always", "interactive"];
    if keys.iter().all(|k| get(k).is_empty() || get(k) == "false") { return None; }
    let mut parts = Vec::new();
    let thumb = get("thumb");
    if let Some(c) = project.theme.colors.iter().find(|c| c.name == thumb) {
        parts.push(format!("thumbColor: WidgetStatePropertyAll({})", hex(if dark { c.dark } else { c.light })));
    }
    let number = |k: &str| get(k).trim().parse::<f64>().ok().filter(|v| v.is_finite());
    if let Some(v) = number("thickness") { parts.push(format!("thickness: WidgetStatePropertyAll({v:?})")); }
    if let Some(v) = number("radius") { parts.push(format!("radius: Radius.circular({v:?})")); }
    if let Some(v) = number("min_thumb") { parts.push(format!("minThumbLength: {v:?}")); }
    if let Some(v) = number("main_margin") { parts.push(format!("mainAxisMargin: {v:?}")); }
    if let Some(v) = number("cross_margin") { parts.push(format!("crossAxisMargin: {v:?}")); }
    if get("always") == "true" { parts.push("thumbVisibility: WidgetStatePropertyAll(true)".into()); }
    if get("interactive") == "true" { parts.push("interactive: true".into()); }
    Some(format!("ScrollbarThemeData({})", parts.join(", ")))
}

pub(super) fn hex(c: [u8; 4]) -> String {
    format!("Color(0x{:02X}{:02X}{:02X}{:02X})", c[3], c[0], c[1], c[2])
}
