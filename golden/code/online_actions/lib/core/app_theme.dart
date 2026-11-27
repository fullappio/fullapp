import 'package:flutter/material.dart';
import 'package:google_fonts/google_fonts.dart';

/// The app's light and dark themes (Theme in the editor), given to MaterialApp in main.dart.
///
/// Material's colour scheme and text theme are Flutter's defaults, which the Material widgets use where the app
/// sets no colour or style of its own. The project's colours and text styles are theme extensions, read from the
/// theme of the mode the app is in: `context.appColors.primary`, `context.appTextStyles.bodyMedium`.
abstract final class AppTheme {
  static ThemeData get light => ThemeData(brightness: Brightness.light, extensions: [AppColors.light, AppTextStyles.light]);
  static ThemeData get dark => ThemeData(brightness: Brightness.dark, extensions: [AppColors.dark, AppTextStyles.dark]);
}

/// The project's colours and text styles in the theme around a widget.
extension AppThemeContext on BuildContext {
  /// The project's colours (Theme › Colors) in the app's mode: `context.appColors.primary`.
  AppColors get appColors => Theme.of(this).extension<AppColors>()!;

  /// The project's text styles (Theme › Typography) in the app's mode: `context.appTextStyles.bodyMedium`.
  AppTextStyles get appTextStyles => Theme.of(this).extension<AppTextStyles>()!;
}

/// The project's colours (Theme › Colors), light and dark: `context.appColors.primary`.
@immutable
class AppColors extends ThemeExtension<AppColors> {
  const AppColors({
    required this.primary,
    required this.secondary,
    required this.tertiary,
    required this.alternate,
    required this.primaryText,
    required this.secondaryText,
    required this.primaryBackground,
    required this.secondaryBackground,
    required this.accent1,
    required this.accent2,
    required this.accent3,
    required this.accent4,
    required this.success,
    required this.error,
    required this.warning,
    required this.info,
  });

  final Color primary;
  final Color secondary;
  final Color tertiary;
  final Color alternate;
  final Color primaryText;
  final Color secondaryText;
  final Color primaryBackground;
  final Color secondaryBackground;
  final Color accent1;
  final Color accent2;
  final Color accent3;
  final Color accent4;
  final Color success;
  final Color error;
  final Color warning;
  final Color info;

  static const light = AppColors(
    primary: Color(0xFF4B39EF),
    secondary: Color(0xFF39D2C0),
    tertiary: Color(0xFFEE8B60),
    alternate: Color(0xFFE0E3E7),
    primaryText: Color(0xFF14181B),
    secondaryText: Color(0xFF57636C),
    primaryBackground: Color(0xFFF1F4F8),
    secondaryBackground: Color(0xFFFFFFFF),
    accent1: Color(0x4C4B39EF),
    accent2: Color(0x4D39D2C0),
    accent3: Color(0x4DEE8B60),
    accent4: Color(0xCCFFFFFF),
    success: Color(0xFF249689),
    error: Color(0xFFFF5963),
    warning: Color(0xFFF9CF58),
    info: Color(0xFFFFFFFF),
  );

  static const dark = AppColors(
    primary: Color(0xFF4B39EF),
    secondary: Color(0xFF39D2C0),
    tertiary: Color(0xFFEE8B60),
    alternate: Color(0xFF262D34),
    primaryText: Color(0xFFFFFFFF),
    secondaryText: Color(0xFF95A1AC),
    primaryBackground: Color(0xFF1D2428),
    secondaryBackground: Color(0xFF14181B),
    accent1: Color(0x4C4B39EF),
    accent2: Color(0x4D39D2C0),
    accent3: Color(0x4DEE8B60),
    accent4: Color(0xB3262D34),
    success: Color(0xFF249689),
    error: Color(0xFFFF5963),
    warning: Color(0xFFF9CF58),
    info: Color(0xFFFFFFFF),
  );

  @override
  AppColors copyWith({Color? primary, Color? secondary, Color? tertiary, Color? alternate, Color? primaryText, Color? secondaryText, Color? primaryBackground, Color? secondaryBackground, Color? accent1, Color? accent2, Color? accent3, Color? accent4, Color? success, Color? error, Color? warning, Color? info}) => AppColors(
        primary: primary ?? this.primary,
        secondary: secondary ?? this.secondary,
        tertiary: tertiary ?? this.tertiary,
        alternate: alternate ?? this.alternate,
        primaryText: primaryText ?? this.primaryText,
        secondaryText: secondaryText ?? this.secondaryText,
        primaryBackground: primaryBackground ?? this.primaryBackground,
        secondaryBackground: secondaryBackground ?? this.secondaryBackground,
        accent1: accent1 ?? this.accent1,
        accent2: accent2 ?? this.accent2,
        accent3: accent3 ?? this.accent3,
        accent4: accent4 ?? this.accent4,
        success: success ?? this.success,
        error: error ?? this.error,
        warning: warning ?? this.warning,
        info: info ?? this.info,
      );

  @override
  AppColors lerp(AppColors? other, double t) {
    if (other is! AppColors) return this;
    return AppColors(
      primary: Color.lerp(primary, other.primary, t)!,
      secondary: Color.lerp(secondary, other.secondary, t)!,
      tertiary: Color.lerp(tertiary, other.tertiary, t)!,
      alternate: Color.lerp(alternate, other.alternate, t)!,
      primaryText: Color.lerp(primaryText, other.primaryText, t)!,
      secondaryText: Color.lerp(secondaryText, other.secondaryText, t)!,
      primaryBackground: Color.lerp(primaryBackground, other.primaryBackground, t)!,
      secondaryBackground: Color.lerp(secondaryBackground, other.secondaryBackground, t)!,
      accent1: Color.lerp(accent1, other.accent1, t)!,
      accent2: Color.lerp(accent2, other.accent2, t)!,
      accent3: Color.lerp(accent3, other.accent3, t)!,
      accent4: Color.lerp(accent4, other.accent4, t)!,
      success: Color.lerp(success, other.success, t)!,
      error: Color.lerp(error, other.error, t)!,
      warning: Color.lerp(warning, other.warning, t)!,
      info: Color.lerp(info, other.info, t)!,
    );
  }
}

/// The project's text styles (Theme › Typography), in the Primary Text of the app's mode:
/// `context.appTextStyles.bodyMedium`.
@immutable
class AppTextStyles extends ThemeExtension<AppTextStyles> {
  const AppTextStyles({
    required this.displayLarge,
    required this.displayMedium,
    required this.displaySmall,
    required this.headlineLarge,
    required this.headlineMedium,
    required this.headlineSmall,
    required this.titleLarge,
    required this.titleMedium,
    required this.titleSmall,
    required this.labelLarge,
    required this.labelMedium,
    required this.labelSmall,
    required this.bodyLarge,
    required this.bodyMedium,
    required this.bodySmall,
  });

  final TextStyle displayLarge;
  final TextStyle displayMedium;
  final TextStyle displaySmall;
  final TextStyle headlineLarge;
  final TextStyle headlineMedium;
  final TextStyle headlineSmall;
  final TextStyle titleLarge;
  final TextStyle titleMedium;
  final TextStyle titleSmall;
  final TextStyle labelLarge;
  final TextStyle labelMedium;
  final TextStyle labelSmall;
  final TextStyle bodyLarge;
  final TextStyle bodyMedium;
  final TextStyle bodySmall;

  /// The styles in the colours of a mode.
  factory AppTextStyles.inColors(AppColors colors) => AppTextStyles(
        displayLarge: GoogleFonts.interTight(color: colors.primaryText, fontSize: 64.0, fontWeight: FontWeight.w600),
        displayMedium: GoogleFonts.interTight(color: colors.primaryText, fontSize: 44.0, fontWeight: FontWeight.w600),
        displaySmall: GoogleFonts.interTight(color: colors.primaryText, fontSize: 36.0, fontWeight: FontWeight.w600),
        headlineLarge: GoogleFonts.interTight(color: colors.primaryText, fontSize: 32.0, fontWeight: FontWeight.w600),
        headlineMedium: GoogleFonts.interTight(color: colors.primaryText, fontSize: 28.0, fontWeight: FontWeight.w600),
        headlineSmall: GoogleFonts.interTight(color: colors.primaryText, fontSize: 24.0, fontWeight: FontWeight.w600),
        titleLarge: GoogleFonts.interTight(color: colors.primaryText, fontSize: 20.0, fontWeight: FontWeight.w600),
        titleMedium: GoogleFonts.interTight(color: colors.primaryText, fontSize: 18.0, fontWeight: FontWeight.w600),
        titleSmall: GoogleFonts.interTight(color: colors.primaryText, fontSize: 16.0, fontWeight: FontWeight.w600),
        labelLarge: GoogleFonts.inter(color: colors.primaryText, fontSize: 16.0, fontWeight: FontWeight.normal),
        labelMedium: GoogleFonts.inter(color: colors.primaryText, fontSize: 14.0, fontWeight: FontWeight.normal),
        labelSmall: GoogleFonts.inter(color: colors.primaryText, fontSize: 12.0, fontWeight: FontWeight.normal),
        bodyLarge: GoogleFonts.inter(color: colors.primaryText, fontSize: 16.0, fontWeight: FontWeight.normal),
        bodyMedium: GoogleFonts.inter(color: colors.primaryText, fontSize: 14.0, fontWeight: FontWeight.normal),
        bodySmall: GoogleFonts.inter(color: colors.primaryText, fontSize: 12.0, fontWeight: FontWeight.normal),
      );

  static final light = AppTextStyles.inColors(AppColors.light);
  static final dark = AppTextStyles.inColors(AppColors.dark);

  @override
  AppTextStyles copyWith({TextStyle? displayLarge, TextStyle? displayMedium, TextStyle? displaySmall, TextStyle? headlineLarge, TextStyle? headlineMedium, TextStyle? headlineSmall, TextStyle? titleLarge, TextStyle? titleMedium, TextStyle? titleSmall, TextStyle? labelLarge, TextStyle? labelMedium, TextStyle? labelSmall, TextStyle? bodyLarge, TextStyle? bodyMedium, TextStyle? bodySmall}) => AppTextStyles(
        displayLarge: displayLarge ?? this.displayLarge,
        displayMedium: displayMedium ?? this.displayMedium,
        displaySmall: displaySmall ?? this.displaySmall,
        headlineLarge: headlineLarge ?? this.headlineLarge,
        headlineMedium: headlineMedium ?? this.headlineMedium,
        headlineSmall: headlineSmall ?? this.headlineSmall,
        titleLarge: titleLarge ?? this.titleLarge,
        titleMedium: titleMedium ?? this.titleMedium,
        titleSmall: titleSmall ?? this.titleSmall,
        labelLarge: labelLarge ?? this.labelLarge,
        labelMedium: labelMedium ?? this.labelMedium,
        labelSmall: labelSmall ?? this.labelSmall,
        bodyLarge: bodyLarge ?? this.bodyLarge,
        bodyMedium: bodyMedium ?? this.bodyMedium,
        bodySmall: bodySmall ?? this.bodySmall,
      );

  @override
  AppTextStyles lerp(AppTextStyles? other, double t) {
    if (other is! AppTextStyles) return this;
    return AppTextStyles(
      displayLarge: TextStyle.lerp(displayLarge, other.displayLarge, t)!,
      displayMedium: TextStyle.lerp(displayMedium, other.displayMedium, t)!,
      displaySmall: TextStyle.lerp(displaySmall, other.displaySmall, t)!,
      headlineLarge: TextStyle.lerp(headlineLarge, other.headlineLarge, t)!,
      headlineMedium: TextStyle.lerp(headlineMedium, other.headlineMedium, t)!,
      headlineSmall: TextStyle.lerp(headlineSmall, other.headlineSmall, t)!,
      titleLarge: TextStyle.lerp(titleLarge, other.titleLarge, t)!,
      titleMedium: TextStyle.lerp(titleMedium, other.titleMedium, t)!,
      titleSmall: TextStyle.lerp(titleSmall, other.titleSmall, t)!,
      labelLarge: TextStyle.lerp(labelLarge, other.labelLarge, t)!,
      labelMedium: TextStyle.lerp(labelMedium, other.labelMedium, t)!,
      labelSmall: TextStyle.lerp(labelSmall, other.labelSmall, t)!,
      bodyLarge: TextStyle.lerp(bodyLarge, other.bodyLarge, t)!,
      bodyMedium: TextStyle.lerp(bodyMedium, other.bodyMedium, t)!,
      bodySmall: TextStyle.lerp(bodySmall, other.bodySmall, t)!,
    );
  }
}

/// The Google Fonts families by the name google_fonts gives their fonts ('InterTight' for 'Inter Tight').
final Map<String, String> _googleFontsFamilies = {for (final name in GoogleFonts.asMap().keys) name.replaceAll(' ', ''): name};

/// A text style changed (`context.appTextStyles.bodyMedium.override(color: …, fontSize: 16)`): `copyWith`, and a
/// Google font of another weight, style or family loaded through google_fonts (a Google font holds one weight and
/// style: `copyWith(fontWeight: FontWeight.w600)` alone would keep drawing the regular one).
extension TextStyleHelper on TextStyle {
  TextStyle override({TextStyle? font, Color? color, String? fontFamily, double? fontSize, FontWeight? fontWeight, FontStyle? fontStyle, TextDecoration? decoration, double? letterSpacing, double? lineHeight, List<Shadow>? shadows, String? package, bool useGoogleFonts = true}) {
    // A font given as a style (`font: GoogleFonts.inter(…)`): that style with these values.
    if (font != null) return font.copyWith(color: color ?? this.color, fontSize: fontSize ?? this.fontSize, fontWeight: fontWeight ?? this.fontWeight, fontStyle: fontStyle ?? this.fontStyle, decoration: decoration ?? this.decoration, letterSpacing: letterSpacing ?? this.letterSpacing, height: lineHeight ?? height, shadows: shadows ?? this.shadows);
    final style = copyWith(color: color, fontFamily: fontFamily, package: package, fontSize: fontSize, fontWeight: fontWeight, fontStyle: fontStyle, decoration: decoration, letterSpacing: letterSpacing, height: lineHeight, shadows: shadows);
    // A Google font holds one weight and style ('Inter_regular', 'InterTight_600'): another weight, style or family
    // is loaded through google_fonts.
    if (!useGoogleFonts || (fontFamily == null && fontWeight == null && fontStyle == null)) return style;
    final current = this.fontFamily ?? '';
    final variant = current.lastIndexOf('_');
    final family = fontFamily ?? (variant > 0 ? _googleFontsFamilies[current.substring(0, variant)] : null);
    return family != null && GoogleFonts.asMap().containsKey(family) ? GoogleFonts.getFont(family, textStyle: style) : style;
  }
}

/// The project's colours and text styles by their names in the editor (`AppThemeNames.of(context).primaryText`),
/// for code that keeps the theme in a variable or reads a style's font. The app's code reads `context.appColors`
/// and `context.appTextStyles`.
class AppThemeNames {
  AppThemeNames.of(BuildContext context) : _context = context;
  final BuildContext _context;

  Color get primary => _context.appColors.primary;
  Color get secondary => _context.appColors.secondary;
  Color get tertiary => _context.appColors.tertiary;
  Color get alternate => _context.appColors.alternate;
  Color get primaryText => _context.appColors.primaryText;
  Color get secondaryText => _context.appColors.secondaryText;
  Color get primaryBackground => _context.appColors.primaryBackground;
  Color get secondaryBackground => _context.appColors.secondaryBackground;
  Color get accent1 => _context.appColors.accent1;
  Color get accent2 => _context.appColors.accent2;
  Color get accent3 => _context.appColors.accent3;
  Color get accent4 => _context.appColors.accent4;
  Color get success => _context.appColors.success;
  Color get error => _context.appColors.error;
  Color get warning => _context.appColors.warning;
  Color get info => _context.appColors.info;
  TextStyle get displayLarge => _context.appTextStyles.displayLarge;
  String get displayLargeFamily => 'Inter Tight';
  TextStyle get displayMedium => _context.appTextStyles.displayMedium;
  String get displayMediumFamily => 'Inter Tight';
  TextStyle get displaySmall => _context.appTextStyles.displaySmall;
  String get displaySmallFamily => 'Inter Tight';
  TextStyle get headlineLarge => _context.appTextStyles.headlineLarge;
  String get headlineLargeFamily => 'Inter Tight';
  TextStyle get headlineMedium => _context.appTextStyles.headlineMedium;
  String get headlineMediumFamily => 'Inter Tight';
  TextStyle get headlineSmall => _context.appTextStyles.headlineSmall;
  String get headlineSmallFamily => 'Inter Tight';
  TextStyle get titleLarge => _context.appTextStyles.titleLarge;
  String get titleLargeFamily => 'Inter Tight';
  TextStyle get titleMedium => _context.appTextStyles.titleMedium;
  String get titleMediumFamily => 'Inter Tight';
  TextStyle get titleSmall => _context.appTextStyles.titleSmall;
  String get titleSmallFamily => 'Inter Tight';
  TextStyle get labelLarge => _context.appTextStyles.labelLarge;
  String get labelLargeFamily => 'Inter';
  TextStyle get labelMedium => _context.appTextStyles.labelMedium;
  String get labelMediumFamily => 'Inter';
  TextStyle get labelSmall => _context.appTextStyles.labelSmall;
  String get labelSmallFamily => 'Inter';
  TextStyle get bodyLarge => _context.appTextStyles.bodyLarge;
  String get bodyLargeFamily => 'Inter';
  TextStyle get bodyMedium => _context.appTextStyles.bodyMedium;
  String get bodyMediumFamily => 'Inter';
  TextStyle get bodySmall => _context.appTextStyles.bodySmall;
  String get bodySmallFamily => 'Inter';
  TextStyle get title1 => displaySmall;
  String get title1Family => displaySmallFamily;
  TextStyle get title2 => headlineMedium;
  String get title2Family => headlineMediumFamily;
  TextStyle get title3 => headlineSmall;
  String get title3Family => headlineSmallFamily;
  TextStyle get subtitle1 => titleLarge;
  String get subtitle1Family => titleLargeFamily;
  TextStyle get subtitle2 => titleMedium;
  String get subtitle2Family => titleMediumFamily;
  TextStyle get bodyText1 => bodyMedium;
  String get bodyText1Family => bodyMediumFamily;
  TextStyle get bodyText2 => bodySmall;
  String get bodyText2Family => bodySmallFamily;
  Color get primaryColor => primary;
  Color get secondaryColor => secondary;
  Color get tertiaryColor => tertiary;
}
